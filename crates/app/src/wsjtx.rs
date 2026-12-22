//! Lokalny odbiornik UDP WSJT-X (zmiana `add-wsjt-x-udp`, design.md D1, D4).
//!
//! Zadanie tokio nasłuchuje na `127.0.0.1` i skonfigurowanym porcie, prowadzi osobny stan
//! każdej instancji WSJT-X (adres nadawcy i identyfikator), odpowiada na `Heartbeat`
//! i przekazuje aplikacji dekody oraz rekordy `LoggedADIF`. Odpowiedzi `HighlightCallsign`
//! wychodzą z tego samego gniazda do instancji, która przysłała dekod.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use oxilog_core::dxcc::CtyList;
use oxilog_core::spot::Spot;
use oxilog_core::wsjtx::{self as proto, Body, Status};
use iced::futures::{SinkExt, Stream};
use serde::{Deserialize, Serialize};
use tokio::net::UdpSocket;
use tokio::sync::mpsc;

use crate::dxcc_state::DxccState;

/// Ustawienia integracji (domyślnie wyłączona, port 2237).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct WsjtxSettings {
    pub enabled: bool,
    pub port: u16,
}

impl Default for WsjtxSettings {
    fn default() -> Self {
        Self { enabled: false, port: 2237 }
    }
}

/// Instancja WSJT-X: adres nadawcy i identyfikator z nagłówka (D1).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Instance {
    pub addr: SocketAddr,
    pub id: String,
}

#[derive(Debug, Clone)]
pub enum WsjtxEvent {
    /// Nasłuch działa; kanał poleceń zadania.
    Listening(mpsc::UnboundedSender<WsjtxCommand>),
    /// Nie udało się otworzyć gniazda (np. port zajęty przez inny program).
    Failed(String),
    /// Dekod: spot (gdy jest znak, częstotliwość i dekod na żywo) i dane do wyróżnienia.
    Decode {
        from: Instance,
        /// Czas dekodu (ms od północy): okres dekodowania do ograniczenia powtórzeń (D4).
        period: u32,
        call: Option<String>,
        /// Dekod na żywo: nie odtworzenie historii i nie plik audio.
        live: bool,
        low_confidence: bool,
        spot: Option<Box<Spot>>,
    },
    /// Rekord `LoggedADIF` do zapisu.
    LoggedAdif { adif: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WsjtxCommand {
    /// Wyróżnienie znaku nowego podmiotu DXCC w instancji `to`.
    Highlight { to: Instance, call: String },
}

/// Kolory wyróżnienia nowego podmiotu DXCC: tło i tekst.
pub const HIGHLIGHT_BG: [u8; 3] = [200, 40, 40];
pub const HIGHLIGHT_FG: [u8; 3] = [255, 255, 255];

/// Instancja bez żadnego komunikatu przez ten czas jest zapominana razem ze stanem
/// (WSJT-X wysyła `Heartbeat` co 15 s).
const SESSION_TIMEOUT: Duration = Duration::from_secs(60);

struct Session {
    schema: u32,
    status: Option<Status>,
    seen: Instant,
}

/// Otwiera gniazdo na `127.0.0.1:port` (D1).
pub fn bind(port: u16) -> std::io::Result<UdpSocket> {
    let socket = std::net::UdpSocket::bind(("127.0.0.1", port))?;
    socket.set_nonblocking(true)?;
    UdpSocket::from_std(socket)
}

/// Strumień zdarzeń dla subskrypcji iced; nowy port to nowe zadanie, a usunięcie
/// subskrypcji (wyłączenie integracji) zamyka gniazdo.
pub fn events(port: &u16) -> impl Stream<Item = WsjtxEvent> + use<> {
    let port = *port;
    iced::stream::channel(64, async move |mut out: iced::futures::channel::mpsc::Sender<WsjtxEvent>| {
        let socket = match bind(port) {
            Ok(s) => s,
            Err(e) => {
                let _ = out.send(WsjtxEvent::Failed(e.to_string())).await;
                return;
            }
        };
        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (ev_tx, mut ev_rx) = mpsc::unbounded_channel();
        let _ = out.send(WsjtxEvent::Listening(cmd_tx)).await;
        let worker = serve(socket, cmd_rx, ev_tx);
        let forward = async move {
            while let Some(ev) = ev_rx.recv().await {
                if out.send(ev).await.is_err() {
                    break;
                }
            }
        };
        tokio::select! {
            () = worker => {}
            () = forward => {}
        }
    })
}

/// Obsługa gniazda do zamknięcia kanału poleceń albo zdarzeń.
pub async fn serve(socket: UdpSocket, mut cmds: mpsc::UnboundedReceiver<WsjtxCommand>, events: mpsc::UnboundedSender<WsjtxEvent>) {
    let version = format!("OxiLog {}", env!("CARGO_PKG_VERSION"));
    let mut sessions: HashMap<Instance, Session> = HashMap::new();
    // Największy datagram UDP; komunikat jest czytany tylko w granicach odebranych bajtów.
    let mut buf = vec![0u8; 65_536];
    loop {
        tokio::select! {
            r = socket.recv_from(&mut buf) => {
                let Ok((n, addr)) = r else { continue };
                let Ok(msg) = proto::decode(&buf[..n]) else { continue };
                let now = Instant::now();
                sessions.retain(|_, s| now.duration_since(s.seen) < SESSION_TIMEOUT);
                let from = Instance { addr, id: msg.id };
                let session = sessions.entry(from.clone()).or_insert(Session { schema: msg.schema, status: None, seen: now });
                session.seen = now;
                session.schema = msg.schema;
                let event = match msg.body {
                    Body::Heartbeat { max_schema, .. } => {
                        session.schema = max_schema.clamp(1, proto::MAX_SCHEMA);
                        let _ = socket.send_to(&proto::heartbeat(session.schema, &from.id, &version), addr).await;
                        None
                    }
                    Body::Status(s) => {
                        session.status = Some(s);
                        None
                    }
                    Body::Decode(d) => {
                        let spot = proto::decode_spot(&d, session.status.as_ref(), &from.id, crate::app::unix_now()).map(Box::new);
                        Some(WsjtxEvent::Decode {
                            call: proto::sender_call(&d.message),
                            period: d.time_ms,
                            live: d.new && !d.off_air,
                            low_confidence: d.low_confidence,
                            spot,
                            from,
                        })
                    }
                    Body::Close => {
                        sessions.remove(&from);
                        None
                    }
                    Body::LoggedAdif(adif) => Some(WsjtxEvent::LoggedAdif { adif }),
                    Body::QsoLogged | Body::Other(_) => None,
                };
                if let Some(e) = event && events.send(e).is_err() {
                    return;
                }
            }
            cmd = cmds.recv() => match cmd {
                None => return,
                Some(WsjtxCommand::Highlight { to, call }) => {
                    // Instancja zamknięta albo zapomniana: wyróżnienie przepada.
                    if let Some(s) = sessions.get(&to) {
                        let msg = proto::highlight(s.schema, &to.id, &call, Some(HIGHLIGHT_BG), Some(HIGHLIGHT_FG), true);
                        let _ = socket.send_to(&msg, to.addr).await;
                    }
                }
            },
        }
    }
}

/// Stan integracji w aplikacji.
#[derive(Debug, Default)]
pub struct WsjtxState {
    pub cmd: Option<mpsc::UnboundedSender<WsjtxCommand>>,
    /// Błąd nasłuchu pokazywany w Ustawieniach.
    pub error: Option<String>,
    highlights: Highlights,
}

impl WsjtxState {
    /// Wysyła wyróżnienie, gdy dekod wskazuje nowy podmiot DXCC i nie wysłano go już
    /// w tym okresie; zwraca, czy wysłano.
    pub fn offer_highlight(&mut self, from: &Instance, call: &str, period: u32, dxcc: Option<&DxccState>, cty: Option<&CtyList>) -> bool {
        if !is_new_entity(dxcc, cty, call) || !self.highlights.offer(from, call, period) {
            return false;
        }
        match &self.cmd {
            Some(tx) => tx.send(WsjtxCommand::Highlight { to: from.clone(), call: call.to_owned() }).is_ok(),
            None => false,
        }
    }
}

/// Czy znak należy do podmiotu DXCC bez QSO w otwartym logu (D4). Bez listy krajów albo
/// przed wczytaniem stanu DXCC logu odpowiedź brzmi „nie”.
pub fn is_new_entity(dxcc: Option<&DxccState>, cty: Option<&CtyList>, call: &str) -> bool {
    let (Some(state), Some(cty)) = (dxcc, cty) else { return false };
    if !state.is_loaded() {
        return false;
    }
    cty.lookup(call).is_some_and(|info| state.entity(info.dxcc).is_none())
}

/// Ostatni okres, w którym wyróżniono znak w danej instancji.
#[derive(Debug, Default)]
struct Highlights {
    last: HashMap<(Instance, String), u32>,
}

impl Highlights {
    const MAX: usize = 5000;

    fn offer(&mut self, from: &Instance, call: &str, period: u32) -> bool {
        let key = (from.clone(), call.to_owned());
        if self.last.get(&key) == Some(&period) {
            return false;
        }
        if self.last.len() >= Self::MAX {
            self.last.clear();
        }
        self.last.insert(key, period);
        true
    }
}

/// Treść ostrzeżenia o danych stacji z WSJT-X różnych od profilu QSO
/// (wsjtx-inherit-profile-fields D5, enforce-qso-profile-fields): osobno pola chronione, w
/// których zachowano wartość profilu, i zastosowane nadpisania pozostałych pól. `None` bez
/// profilu albo bez różnic.
pub fn override_warning(
    qso: &oxilog_core::Qso,
    profile: Option<&oxilog_core::QsoProfile>,
    kept_profile: &[oxilog_core::model::StationDiff],
) -> Option<String> {
    let profile = profile.filter(|p| Some(p.id) == qso.profile_id)?;
    let fields = oxilog_core::station_fields::STATION_FIELDS;
    let value = |v: Option<&oxilog_core::Value>| v.map_or_else(|| "none".to_owned(), |v| crate::fields::format_value(Some(v)));
    let kept: Vec<String> = fields
        .iter()
        .filter_map(|f| kept_profile.iter().find(|d| d.column == f.column).map(|d| (f, d)))
        .map(|(f, d)| format!("{}={} (received {})", f.adif, value(d.profile.as_ref()), value(Some(&d.received))))
        .collect();
    let applied: Vec<String> = fields
        .iter()
        .filter(|f| qso.overridden.contains(f.column))
        .map(|f| format!("{}={} (profile: {})", f.adif, value(qso.station.get(f.column)), value(profile.station.get(f.column))))
        .collect();
    if kept.is_empty() && applied.is_empty() {
        return None;
    }
    let mut text = format!("WSJT-X station data differs from profile \"{}\" for QSO with {} {}", profile.name, qso.call, qso.qso_time);
    if !kept.is_empty() {
        text.push_str(&format!("; kept profile {}", kept.join(", ")));
    }
    if !applied.is_empty() {
        text.push_str(&format!("; applied {}", applied.join(", ")));
    }
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxilog_core::wsjtx::{Decode, sender};

    struct Peer {
        socket: UdpSocket,
        server: SocketAddr,
    }

    impl Peer {
        async fn new(server: SocketAddr) -> Peer {
            Peer { socket: UdpSocket::bind("127.0.0.1:0").await.unwrap(), server }
        }

        async fn send(&self, data: &[u8]) {
            self.socket.send_to(data, self.server).await.unwrap();
        }

        async fn recv(&self) -> proto::Message {
            let mut buf = vec![0u8; 2048];
            let (n, _) = tokio::time::timeout(Duration::from_secs(2), self.socket.recv_from(&mut buf)).await.expect("brak odpowiedzi").unwrap();
            proto::decode(&buf[..n]).unwrap()
        }

        async fn nothing(&self) {
            let mut buf = vec![0u8; 2048];
            assert!(tokio::time::timeout(Duration::from_millis(200), self.socket.recv_from(&mut buf)).await.is_err(), "nieoczekiwana odpowiedź");
        }

        fn addr(&self) -> SocketAddr {
            self.socket.local_addr().unwrap()
        }
    }

    struct Server {
        addr: SocketAddr,
        cmds: mpsc::UnboundedSender<WsjtxCommand>,
        events: mpsc::UnboundedReceiver<WsjtxEvent>,
    }

    impl Server {
        fn start() -> Server {
            let socket = bind(0).unwrap();
            let addr = socket.local_addr().unwrap();
            let (cmds, cmd_rx) = mpsc::unbounded_channel();
            let (ev_tx, events) = mpsc::unbounded_channel();
            tokio::spawn(serve(socket, cmd_rx, ev_tx));
            Server { addr, cmds, events }
        }

        async fn next(&mut self) -> WsjtxEvent {
            tokio::time::timeout(Duration::from_secs(2), self.events.recv()).await.expect("brak zdarzenia").unwrap()
        }
    }

    fn status(dial_hz: u64, mode: &str) -> Status {
        Status { dial_hz, mode: mode.into(), dx_call: String::new(), de_call: "SP9XYZ".into() }
    }

    fn cq(call: &str, df: u32) -> Decode {
        Decode { new: true, time_ms: 45_285_000, snr: -12, df_hz: df, mode: "~".into(), message: format!("CQ {call} PM95"), ..Default::default() }
    }

    fn spot_of(e: WsjtxEvent) -> Option<Spot> {
        match e {
            WsjtxEvent::Decode { spot, .. } => spot.map(|s| *s),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn domyslne_ustawienia_i_stary_zapis() {
        assert_eq!(WsjtxSettings::default(), WsjtxSettings { enabled: false, port: 2237 });
        let s: crate::settings::Settings = ron::from_str("(multi_op:true)").unwrap();
        assert_eq!(s.wsjtx, WsjtxSettings::default());
        let s: crate::settings::Settings = ron::from_str("(wsjtx:(enabled:true,port:2238))").unwrap();
        assert_eq!(s.wsjtx, WsjtxSettings { enabled: true, port: 2238 });
    }

    #[tokio::test]
    async fn zajety_port_i_ponowne_otwarcie() {
        let first = bind(0).unwrap();
        let port = first.local_addr().unwrap().port();
        assert!(bind(port).is_err(), "druga kopia OxiLog nie przejmuje portu");
        drop(first);
        assert!(bind(port).is_ok(), "po zwolnieniu portu nasłuch rusza ponownie");
    }

    #[tokio::test]
    async fn heartbeat_status_dekody_i_zmiana_czestotliwosci() {
        let mut srv = Server::start();
        let wsjtx = Peer::new(srv.addr).await;
        wsjtx.send(&sender::heartbeat(2, "WSJT-X", 3)).await;
        let hb = wsjtx.recv().await;
        assert_eq!((hb.schema, hb.id.as_str()), (3, "WSJT-X"));
        assert!(matches!(hb.body, Body::Heartbeat { max_schema: 3, .. }));
        let Body::Heartbeat { version, .. } = &hb.body else { panic!() };
        assert_eq!(version, &format!("OxiLog {}", env!("CARGO_PKG_VERSION")), "wersja w odpowiedzi heartbeat");

        // Dekod przed pierwszym Status: bez spotu, ale z danymi do wyróżnienia.
        wsjtx.send(&sender::decode(3, "WSJT-X", &cq("JA1ABC", 1250))).await;
        let WsjtxEvent::Decode { call, live, spot, .. } = srv.next().await else { panic!() };
        assert_eq!((call.as_deref(), live, spot.is_none()), (Some("JA1ABC"), true, true));

        wsjtx.send(&sender::status(3, "WSJT-X", &status(14_074_000, "FT8"))).await;
        wsjtx.send(&sender::decode(3, "WSJT-X", &cq("JA1ABC", 1250))).await;
        let s = spot_of(srv.next().await).expect("spot");
        assert_eq!((s.freq_hz, s.mode), (14_075_250, Some("FT8")));
        wsjtx.send(&sender::status(3, "WSJT-X", &status(7_047_500, "FT4"))).await;
        wsjtx.send(&sender::decode(3, "WSJT-X", &Decode { mode: "+".into(), ..cq("K1ABC", 600) })).await;
        let s = spot_of(srv.next().await).expect("spot");
        assert_eq!((s.freq_hz, s.band, s.mode), (7_048_100, Some("40M"), Some("FT4")));

        // Odtworzenie historii i plik audio: bez spotu i nie na żywo.
        wsjtx.send(&sender::decode(3, "WSJT-X", &Decode { new: false, ..cq("JA1ABC", 1250) })).await;
        let WsjtxEvent::Decode { live, spot, .. } = srv.next().await else { panic!() };
        assert!(!live && spot.is_none());
        // Śmieci i obcy schemat nie przerywają pracy.
        wsjtx.send(b"xyz").await;
        let mut foreign = sender::close(3, "WSJT-X");
        foreign[4..8].copy_from_slice(&9u32.to_be_bytes());
        wsjtx.send(&foreign).await;
        // Close zapomina Status: kolejny dekod znów bez spotu.
        wsjtx.send(&sender::close(3, "WSJT-X")).await;
        wsjtx.send(&sender::decode(3, "WSJT-X", &cq("JA1ABC", 1250))).await;
        assert!(spot_of(srv.next().await).is_none());
    }

    #[tokio::test]
    async fn dwie_instancje_i_wyroznienie_dla_wlasciwej() {
        let mut srv = Server::start();
        let a = Peer::new(srv.addr).await;
        let b = Peer::new(srv.addr).await;
        a.send(&sender::status(2, "WSJT-X", &status(14_074_000, "FT8"))).await;
        // Druga instancja ma ten sam identyfikator, ale inny adres: osobny stan.
        b.send(&sender::status(3, "WSJT-X", &status(7_074_000, "FT8"))).await;
        a.send(&sender::decode(2, "WSJT-X", &cq("JA1ABC", 1000))).await;
        let WsjtxEvent::Decode { from, spot, .. } = srv.next().await else { panic!() };
        assert_eq!((from.addr, spot.unwrap().freq_hz), (a.addr(), 14_075_000));
        b.send(&sender::decode(3, "WSJT-X", &cq("K1ABC", 1000))).await;
        let WsjtxEvent::Decode { from: from_b, spot, .. } = srv.next().await else { panic!() };
        assert_eq!((from_b.addr, spot.unwrap().freq_hz), (b.addr(), 7_075_000));

        srv.cmds.send(WsjtxCommand::Highlight { to: from.clone(), call: "JA1ABC".into() }).unwrap();
        let h = a.recv().await;
        assert_eq!((h.schema, h.id.as_str()), (2, "WSJT-X"), "schemat nadawcy");
        assert!(matches!(h.body, Body::Other(13)));
        b.nothing().await;

        // LoggedADIF trafia do aplikacji.
        a.send(&sender::logged_adif(2, "WSJT-X", "<call:6>JA1ABC<eor>")).await;
        let WsjtxEvent::LoggedAdif { adif, .. } = srv.next().await else { panic!() };
        assert_eq!(adif, "<call:6>JA1ABC<eor>");
        // Po Close wyróżnienie dla tej instancji przepada.
        a.send(&sender::close(2, "WSJT-X")).await;
        a.send(&sender::decode(2, "WSJT-X", &cq("JA1ABC", 1000))).await;
        srv.next().await;
        let mut gone = from.clone();
        gone.id = "inna".into();
        srv.cmds.send(WsjtxCommand::Highlight { to: gone, call: "JA1ABC".into() }).unwrap();
        a.nothing().await;
    }

    fn cty() -> CtyList {
        CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()
    }

    #[test]
    fn nowy_podmiot_i_powtorzenia() {
        let cty = cty();
        let from = Instance { addr: "127.0.0.1:5000".parse().unwrap(), id: "WSJT-X".into() };
        let loaded = DxccState::from_rows(Vec::new(), false);
        let (tx, mut rx) = mpsc::unbounded_channel();
        let mut st = WsjtxState { cmd: Some(tx), ..Default::default() };

        // Brak listy krajów albo stanu DXCC logu: bez wyróżnienia.
        assert!(!st.offer_highlight(&from, "JA1ABC", 1, Some(&loaded), None));
        assert!(!st.offer_highlight(&from, "JA1ABC", 1, None, Some(&cty)));
        assert!(!st.offer_highlight(&from, "JA1ABC", 1, Some(&DxccState::default()), Some(&cty)), "stan DXCC jeszcze się wczytuje");
        // Nowy podmiot: jedno wyróżnienie na okres.
        assert!(st.offer_highlight(&from, "JA1ABC", 1, Some(&loaded), Some(&cty)));
        assert!(!st.offer_highlight(&from, "JA1ABC", 1, Some(&loaded), Some(&cty)), "ten sam okres");
        assert!(st.offer_highlight(&from, "JA1ABC", 2, Some(&loaded), Some(&cty)), "kolejny okres");
        assert_eq!(rx.try_recv().unwrap(), WsjtxCommand::Highlight { to: from.clone(), call: "JA1ABC".into() });
        assert!(!st.offer_highlight(&from, "Q0ABC", 3, Some(&loaded), Some(&cty)), "znak spoza listy krajów");

        // Po zapisie QSO z Japonią kolejne dekody nie są wyróżniane.
        let mut worked = loaded.clone();
        let q = oxilog_core::Qso { call: "JA1XYZ".into(), dxcc: oxilog_core::model::DxccFields { dxcc: Some(339), ..Default::default() }, ..test_qso() };
        worked.add_qso(&q);
        assert!(!st.offer_highlight(&from, "JA1ABC", 4, Some(&worked), Some(&cty)));
        assert!(st.offer_highlight(&from, "SP9ABC", 4, Some(&loaded), Some(&cty)));
    }

    pub(super) fn test_qso() -> oxilog_core::Qso {
        oxilog_core::Qso {
            id: uuid::Uuid::nil(),
            profile_id: None,
            call: String::new(),
            qso_time: "2026-12-18T12:00:00Z".into(),
            freq_hz: Some(14_075_000),
            band: Some("20M".into()),
            mode: "FT8".into(),
            rst_sent: None,
            rst_rcvd: None,
            stx_string: None,
            srx_string: None,
            stx: None,
            srx: None,
            state: None,
            cnty: None,
            grid: None,
            name: None,
            qth: None,
            comment: None,
            solar: Default::default(),
            prop: Default::default(),
            refs: Default::default(),
            dxcc: Default::default(),
            qsl: Default::default(),
            upload: Default::default(),
            operator: None,
            station: Default::default(),
            overridden: Default::default(),
        }
    }
}

#[cfg(test)]
mod warning_tests {
    use super::override_warning;
    use oxilog_core::{QsoProfile, StationValues};
    use uuid::Uuid;

    fn profile() -> QsoProfile {
        let station = StationValues::new().with("station_call", "SP9XYZ").unwrap().with("my_grid", "JO90").unwrap();
        QsoProfile { id: Uuid::max(), name: "Dom".into(), locked: false, station }
    }

    fn qso(overrides: &[(&'static str, &str)]) -> oxilog_core::Qso {
        let mut q = super::tests::test_qso();
        q.call = "JA1ABC".into();
        q.qso_time = "2026-12-18T12:34:45Z".into();
        q.profile_id = Some(Uuid::max());
        q.station = profile().station;
        for (column, value) in overrides {
            q.station.set(column, *value).unwrap();
            q.overridden.insert(column);
        }
        q
    }

    #[test]
    fn tresc_ostrzezenia_o_nadpisaniu_profilu() {
        // Tylko do Dziennika: po angielsku także przy polskim interfejsie (english-app-log).
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let p = profile();
        let grid = oxilog_core::model::StationDiff { column: "my_grid", profile: p.station.get("my_grid").cloned(), received: "JO90AB".into() };
        let one = override_warning(&qso(&[]), Some(&p), std::slice::from_ref(&grid)).expect("ostrzeżenie");
        assert_eq!(
            one,
            "WSJT-X station data differs from profile \"Dom\" for QSO with JA1ABC 2026-12-18T12:34:45Z; kept profile MY_GRIDSQUARE=JO90 (received JO90AB)"
        );
        assert!(!one.contains("STATION_CALLSIGN"), "tylko różne pola: {one}");

        // Zachowane pole chronione i zastosowane nadpisanie pola spoza profilu, osobno.
        let many = override_warning(&qso(&[("my_rig", "IC7300")]), Some(&p), std::slice::from_ref(&grid)).unwrap();
        assert!(many.ends_with("; kept profile MY_GRIDSQUARE=JO90 (received JO90AB); applied MY_RIG=IC7300 (profile: none)"), "{many}");
        // Pusta wartość profilu.
        let empty = oxilog_core::model::StationDiff { column: "my_city", profile: None, received: "Kraków".into() };
        assert!(override_warning(&qso(&[]), Some(&p), &[empty]).unwrap().contains("MY_CITY=none (received Kraków)"));

        // Bez różnic, bez profilu albo z profilem innym niż w QSO: brak ostrzeżenia.
        assert_eq!(override_warning(&qso(&[]), Some(&p), &[]), None);
        assert_eq!(override_warning(&qso(&[]), None, std::slice::from_ref(&grid)), None);
        let mut none = qso(&[]);
        none.profile_id = None;
        assert_eq!(override_warning(&none, Some(&p), std::slice::from_ref(&grid)), None);
    }
}
