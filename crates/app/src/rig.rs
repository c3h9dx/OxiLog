//! Sterowanie radiem przez Hamlib: `rigctld` (zmiana `add-rig-control`, design.md D1, D2)
//! albo bezpośrednio przez bibliotekę (zmiana `add-hamlib-direct`, D3, D4).
//!
//! Protokół `rigctld` po TCP: `f` (częstotliwość w Hz), `m` (emisja i szerokość),
//! `F <Hz>` i `M <emisja> 0` (przestrojenie). Połączenie bezpośrednie trzyma radio w osobnym
//! wątku ([`crate::hamlib`]). Wspólna pętla odczytuje radio co `poll_ms` i wysyła do aplikacji
//! zdarzenie tylko przy zmianie wartości, więc stały odczyt nie budzi pętli interfejsu.

use std::future::Future;
use std::time::Duration;

use iced::futures::{SinkExt, Stream};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::{mpsc, oneshot};

/// Sposób połączenia z radiem (add-hamlib-direct D5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RigConnection {
    #[default]
    Rigctld,
    Direct,
}

/// Ustawienia karty CAT (add-rig-control D5, add-hamlib-direct D5).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct RigSettings {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub poll_ms: u64,
    pub connection: RigConnection,
    /// Numer modelu Hamlib (połączenie bezpośrednie).
    pub model: Option<u32>,
    /// Port szeregowy albo `host:port` radia sieciowego (połączenie bezpośrednie).
    pub device: String,
    /// Prędkość portu szeregowego; `None`: domyślna prędkość modelu.
    pub speed: Option<u32>,
    /// `\set_cache 0` po połączeniu z `rigctld` (D4).
    pub rigctld_no_cache: bool,
}

impl Default for RigSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            host: "localhost".into(),
            port: 4532,
            poll_ms: 500,
            connection: RigConnection::Rigctld,
            model: None,
            device: String::new(),
            speed: None,
            rigctld_no_cache: false,
        }
    }
}

impl RigSettings {
    /// Najkrótszy odstęp odczytu: radio sieciowe odpowiada w kilka ms, a Hamlib nie obsługuje
    /// zmian wysyłanych przez radio (np. Auto Info Kenwood i Elecraft), więc o szybkości reakcji
    /// na gałkę decyduje odpytywanie (add-hamlib-direct).
    pub const POLL_MIN: u64 = 50;
    pub const POLL_MAX: u64 = 2000;
    /// Prędkości portu szeregowego na karcie CAT (D5).
    pub const SPEEDS: [u32; 6] = [4800, 9600, 19200, 38400, 57600, 115200];

    /// Wartość wpisana w polu odstępu odczytu, przycięta do zakresu; `None`: to nie liczba.
    pub fn poll_from_text(text: &str) -> Option<u64> {
        text.trim().parse::<u64>().ok().map(|ms| ms.clamp(Self::POLL_MIN, Self::POLL_MAX))
    }

    /// Połączenie bezpośrednie bez wybranego modelu: nie ma czego otwierać
    /// (simplify-cat-and-services-settings D2).
    pub fn waits_for_model(&self) -> bool {
        self.connection == RigConnection::Direct && self.model.is_none()
    }

    fn poll(&self) -> Duration {
        Duration::from_millis(self.poll_ms.clamp(Self::POLL_MIN, Self::POLL_MAX))
    }
}

/// Stan radia: częstotliwość w Hz i emisja w nazwach Hamlib (np. `USB`, `PKTUSB`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RigState {
    pub freq_hz: i64,
    pub mode: String,
}

/// Przestrojenie radia; emisja w nazwach Hamlib, `None`: bez zmiany emisji.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RigCommand {
    Tune { freq_hz: i64, mode: Option<String> },
    /// Sama emisja w nazwie Hamlib, bez częstotliwości (improve-contest-entry-mode D7).
    Mode(String),
    SendMorse(MorseText),
    StopMorse,
    KeySpeed(u8),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MorseText(String);

impl MorseText {
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim().to_ascii_uppercase();
        (!text.is_empty() && text.bytes().all(|c| {
            c.is_ascii_uppercase() || c.is_ascii_digit() || b" .,-/?=+@'():".contains(&c)
        })).then_some(Self(text))
    }

    pub fn duration(&self, wpm: u8) -> Duration {
        Duration::from_secs_f64(self.0.len() as f64 * 1.44 / f64::from(wpm.clamp(10, 50)) * 10.0)
    }
}

#[derive(Debug, Clone)]
pub enum RigEvent {
    /// Zadanie gotowe; kanał poleceń przestrojenia.
    Ready(mpsc::UnboundedSender<RigCommand>),
    /// Nowy stan radia (tylko przy zmianie, także pierwszy odczyt po połączeniu).
    State(RigState),
    /// Utrata połączenia (albo brak odpowiedzi); dalej próby ponownego łączenia.
    Disconnected,
    MorseRejected,
}

/// Polecenie przestrojenia, gdy sterowanie jest włączone i radio połączone; `mode`: emisja
/// w logu, zamieniana na nazwę Hamlib.
pub fn tune_command(enabled: bool, connected: bool, freq_hz: i64, mode: Option<&str>) -> Option<RigCommand> {
    (enabled && connected).then(|| RigCommand::Tune {
        freq_hz,
        mode: mode.map(|m| oxilog_core::band::hamlib_mode_for_log(m, freq_hz).to_owned()),
    })
}

/// Polecenie zmiany samej emisji na `mode` (emisja w logu); `None`, gdy radio nie jest
/// połączone albo pracuje już w tej emisji. Wybór SSB nie zmienia więc wstęgi ustawionej
/// w radiu (improve-contest-entry-mode D7).
pub fn mode_command(enabled: bool, state: Option<&RigState>, mode: &str) -> Option<RigCommand> {
    use oxilog_core::band::{hamlib_mode_for_log, log_mode_for_hamlib, mode_matches};
    let state = state.filter(|_| enabled)?;
    let target = hamlib_mode_for_log(mode, state.freq_hz);
    let already = state.mode.eq_ignore_ascii_case(target) || log_mode_for_hamlib(&state.mode).is_some_and(|now| mode_matches(mode, now));
    (!already).then(|| RigCommand::Mode(target.to_owned()))
}

/// Limit odpowiedzi na jedno polecenie (D1).
const REPLY_TIMEOUT: Duration = Duration::from_secs(1);
/// Odstępy kolejnych prób łączenia (D2); ostatni powtarzany.
const BACKOFF: [Duration; 4] = [Duration::from_secs(2), Duration::from_secs(4), Duration::from_secs(8), Duration::from_secs(10)];

/// Strumień zdarzeń radia dla subskrypcji iced; nowe ustawienia to nowy strumień.
pub fn events(settings: &RigSettings) -> impl Stream<Item = RigEvent> + use<> {
    let settings = settings.clone();
    iced::stream::channel(16, async move |mut out: iced::futures::channel::mpsc::Sender<RigEvent>| {
        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (ev_tx, mut ev_rx) = mpsc::unbounded_channel();
        let _ = out.send(RigEvent::Ready(cmd_tx)).await;
        let worker = async move {
            match settings.connection {
                RigConnection::Rigctld => run(settings, &BACKOFF, cmd_rx, ev_tx).await,
                RigConnection::Direct => run_direct(settings, &BACKOFF, cmd_rx, ev_tx).await,
            }
        };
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

/// Błąd połączenia: zerwanie, brak odpowiedzi albo `RPRT` z błędem przy odczycie.
#[derive(Debug)]
struct Lost;

impl From<std::io::Error> for Lost {
    fn from(_: std::io::Error) -> Self {
        Lost
    }
}

struct Conn {
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
}

impl Conn {
    async fn connect(s: &RigSettings) -> Result<Conn, Lost> {
        let stream = tokio::time::timeout(REPLY_TIMEOUT, TcpStream::connect((s.host.as_str(), s.port))).await.map_err(|_| Lost)??;
        stream.set_nodelay(true)?;
        let (r, w) = stream.into_split();
        let mut conn = Conn { reader: BufReader::new(r), writer: w };
        // Pamięć podręczna `rigctld` tylko na prośbę użytkownika (D4): ustawienie dotyczy
        // wszystkich klientów tego `rigctld` i trwa do jego restartu. Odrzucenie (np. starsza
        // wersja bez polecenia) nie przerywa połączenia.
        if s.rigctld_no_cache {
            if conn.set("\\set_cache 0").await? {
                crate::applog::info("rig", "rigctld cache disabled");
            } else {
                crate::applog::warn("rig", "rigctld rejected \\set_cache 0");
            }
        }
        Ok(conn)
    }

    async fn line(&mut self) -> Result<String, Lost> {
        let mut buf = String::new();
        let n = tokio::time::timeout(REPLY_TIMEOUT, self.reader.read_line(&mut buf)).await.map_err(|_| Lost)??;
        if n == 0 {
            return Err(Lost);
        }
        Ok(buf.trim().to_owned())
    }

    /// Polecenie i `lines` linii odpowiedzi; `RPRT -n` zamiast odpowiedzi to błąd.
    async fn query(&mut self, cmd: &str, lines: usize) -> Result<Vec<String>, Lost> {
        self.writer.write_all(format!("{cmd}\n").as_bytes()).await?;
        let mut out = Vec::with_capacity(lines);
        for _ in 0..lines {
            let l = self.line().await?;
            if l.starts_with("RPRT ") {
                return Err(Lost);
            }
            out.push(l);
        }
        Ok(out)
    }

    /// Polecenie ustawiające; odpowiedź `RPRT n` (błąd radia nie zrywa połączenia).
    async fn set(&mut self, cmd: &str) -> Result<bool, Lost> {
        self.writer.write_all(format!("{cmd}\n").as_bytes()).await?;
        self.line().await.map(|line| line == "RPRT 0")
    }

}

/// Łącze z radiem dla wspólnej pętli (D3): otwiera je funkcja przekazana do [`run_loop`],
/// zamyka `Drop` (koniec połączenia albo nowe ustawienia).
trait RigLink {
    /// Odczyt częstotliwości i emisji; błąd to utrata połączenia.
    fn read_state(&mut self) -> impl Future<Output = Result<RigState, Lost>> + Send;
    /// Polecenie aplikacji; błąd radia (np. odrzucone przestrojenie) nie zrywa połączenia.
    fn apply(&mut self, cmd: RigCommand, events: &mpsc::UnboundedSender<RigEvent>) -> impl Future<Output = Result<(), Lost>> + Send;
}

impl RigLink for Conn {
    /// Odczyt częstotliwości i emisji: oba polecenia w jednym zapisie, odpowiedzi po kolei
    /// (`rigctld` obsługuje polecenia jednego klienta w kolejności), czyli jedna podróż w obie
    /// strony zamiast dwóch.
    async fn read_state(&mut self) -> Result<RigState, Lost> {
        let r = self.query("f\nm", 3).await?;
        let freq_hz = r[0].parse::<f64>().map_err(|_| Lost)?.round() as i64;
        Ok(RigState { freq_hz, mode: r[1].clone() })
    }

    async fn apply(&mut self, cmd: RigCommand, events: &mpsc::UnboundedSender<RigEvent>) -> Result<(), Lost> {
        match cmd {
            RigCommand::Tune { freq_hz, mode } => {
                self.set(&format!("F {freq_hz}")).await?;
                if let Some(m) = mode {
                    self.set(&format!("M {m} 0")).await?;
                }
                Ok(())
            }
            RigCommand::Mode(m) => self.set(&format!("M {m} 0")).await.map(drop),
            RigCommand::SendMorse(text) => self.morse_command(&format!("b {}", text.0), events).await,
            RigCommand::StopMorse => self.morse_command("\\stop_morse", events).await,
            RigCommand::KeySpeed(wpm) => self.morse_command(&format!("L KEYSPD {wpm}"), events).await,
        }
    }
}

impl Conn {
    async fn morse_command(&mut self, command: &str, events: &mpsc::UnboundedSender<RigEvent>) -> Result<(), Lost> {
        if !self.set(command).await? {
            let _ = events.send(RigEvent::MorseRejected);
        }
        Ok(())
    }
}

/// Połączenie przez `rigctld`.
async fn run(
    settings: RigSettings,
    backoff: &[Duration],
    cmds: mpsc::UnboundedReceiver<RigCommand>,
    events: mpsc::UnboundedSender<RigEvent>,
) {
    let s = &settings;
    run_loop(|| Conn::connect(s), settings.poll(), backoff, cmds, events).await;
}

/// Wspólna pętla połączenia (D3): odczyt co `poll`, polecenia przed kolejnym odczytem,
/// zdarzenie tylko przy zmianie, ponowne łączenie z rosnącym odstępem i jedno `Disconnected`
/// na utratę. Kończy się, gdy aplikacja przestaje odbierać zdarzenia.
async fn run_loop<L, F, Fut>(
    mut open: F,
    poll: Duration,
    backoff: &[Duration],
    mut cmds: mpsc::UnboundedReceiver<RigCommand>,
    events: mpsc::UnboundedSender<RigEvent>,
) where
    L: RigLink,
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<L, Lost>>,
{
    let mut attempt = 0usize;
    let mut connected = false;
    let mut cmds_open = true;
    loop {
        if let Ok(mut link) = open().await {
            let mut last: Option<RigState> = None;
            // Stały rytm odczytu: okres to `poll_ms`, a nie `poll_ms` plus czas odpowiedzi radia;
            // gdy radio odpowiada wolniej niż rytm, kolejny odczyt idzie od razu (bez nadrabiania).
            let mut tick = tokio::time::interval(poll);
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            let result: Result<(), Lost> = async {
                loop {
                    while let Ok(cmd) = cmds.try_recv() {
                        link.apply(cmd, &events).await?;
                    }
                    // Bez wpisu Dziennika przy odczycie: przy odstępie 50 ms to 20 wpisów na sekundę.
                    let state = link.read_state().await?;
                    connected = true;
                    attempt = 0;
                    if last.as_ref() != Some(&state) {
                        last = Some(state.clone());
                        if events.send(RigEvent::State(state)).is_err() {
                            return Ok(());
                        }
                    }
                    tokio::select! {
                        _ = tick.tick() => {}
                        Some(cmd) = cmds.recv() => link.apply(cmd, &events).await?,
                    }
                }
            }
            .await;
            if result.is_ok() {
                return;
            }
        }
        if connected || attempt == 0 {
            connected = false;
            if events.send(RigEvent::Disconnected).is_err() {
                return;
            }
        }
        let wait = backoff[attempt.min(backoff.len() - 1)];
        attempt += 1;
        // W czasie oczekiwania polecenia przestrojenia przepadają: radio nie jest połączone.
        let deadline = tokio::time::Instant::now() + wait;
        loop {
            tokio::select! {
                () = tokio::time::sleep_until(deadline) => break,
                () = events.closed() => return,
                cmd = cmds.recv(), if cmds_open => cmds_open = cmd.is_some(),
            }
        }
    }
}

/// Połączenie bezpośrednie przez Hamlib (add-hamlib-direct D3).
async fn run_direct(
    settings: RigSettings,
    backoff: &[Duration],
    cmds: mpsc::UnboundedReceiver<RigCommand>,
    events: mpsc::UnboundedSender<RigEvent>,
) {
    let s = &settings;
    run_loop(|| HamlibLink::open(s), settings.poll(), backoff, cmds, events).await;
}

/// Zlecenie dla wątku radia z kanałem odpowiedzi.
enum Request {
    Read(oneshot::Sender<Result<RigState, Lost>>),
    /// Odpowiedź: `false`, gdy radio odrzuciło polecenie CW.
    Apply(RigCommand, oneshot::Sender<bool>),
}

/// Łącze z wątkiem radia: wywołania Hamlib są blokujące, więc uchwyt radia żyje w osobnym
/// wątku przez całe połączenie. Upuszczenie łącza zamyka kanał zleceń: wątek kończy bieżące
/// wywołanie, zamyka radio i kończy się sam, bez czekania aplikacji.
struct HamlibLink {
    requests: std::sync::mpsc::Sender<Request>,
    #[cfg_attr(not(test), allow(dead_code))]
    thread: std::thread::JoinHandle<()>,
}

impl HamlibLink {
    async fn open(s: &RigSettings) -> Result<HamlibLink, Lost> {
        let lib = crate::hamlib::library().map_err(|_| Lost)?;
        let model = s.model.ok_or(Lost)?;
        let (device, speed) = (s.device.clone(), s.speed);
        let (requests, rx) = std::sync::mpsc::channel::<Request>();
        let (ready_tx, ready_rx) = oneshot::channel::<bool>();
        let thread = std::thread::Builder::new()
            .name("hamlib".into())
            .spawn(move || {
                let rig = crate::hamlib::Rig::open(lib, model, &device, speed);
                let opened = rig.is_ok();
                // Nikt nie czeka (nowe ustawienia w czasie otwierania): radio zamyka `Drop`.
                if ready_tx.send(opened).is_err() {
                    return;
                }
                let Ok(rig) = rig else { return };
                while let Ok(req) = rx.recv() {
                    match req {
                        Request::Read(reply) => {
                            let state = rig.state().map(|(freq_hz, mode)| RigState { freq_hz, mode }).map_err(|_| Lost);
                            let _ = reply.send(state);
                        }
                        Request::Apply(cmd, reply) => {
                            // Błąd przestrojenia ignorowany jak `RPRT -n` w `rigctld` (D2).
                            let accepted = match cmd {
                                RigCommand::Tune { freq_hz, mode } => {
                                    let _ = rig.set_freq(freq_hz);
                                    if let Some(m) = mode {
                                        let _ = rig.set_mode(&m);
                                    }
                                    true
                                }
                                RigCommand::Mode(m) => {
                                    let _ = rig.set_mode(&m);
                                    true
                                }
                                RigCommand::SendMorse(text) => rig.send_morse(&text.0).is_ok(),
                                RigCommand::StopMorse => rig.stop_morse().is_ok(),
                                RigCommand::KeySpeed(wpm) => rig.key_speed(wpm).is_ok(),
                            };
                            let _ = reply.send(accepted);
                        }
                    }
                }
            })
            .map_err(|_| Lost)?;
        if ready_rx.await.unwrap_or(false) { Ok(HamlibLink { requests, thread }) } else { Err(Lost) }
    }
}

impl RigLink for HamlibLink {
    async fn read_state(&mut self) -> Result<RigState, Lost> {
        let (tx, rx) = oneshot::channel();
        self.requests.send(Request::Read(tx)).map_err(|_| Lost)?;
        rx.await.map_err(|_| Lost)?
    }

    async fn apply(&mut self, cmd: RigCommand, events: &mpsc::UnboundedSender<RigEvent>) -> Result<(), Lost> {
        let morse = !matches!(cmd, RigCommand::Tune { .. } | RigCommand::Mode(_));
        let (tx, rx) = oneshot::channel();
        self.requests.send(Request::Apply(cmd, tx)).map_err(|_| Lost)?;
        if !rx.await.map_err(|_| Lost)? && morse {
            let _ = events.send(RigEvent::MorseRejected);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    #[test]
    fn przestrojenie_tylko_przy_polaczonym_radiu() {
        use super::{RigCommand, tune_command};
        let tune = |f: i64, m: Option<&str>| Some(RigCommand::Tune { freq_hz: f, mode: m.map(str::to_owned) });
        assert_eq!(tune_command(true, true, 14_062_000, Some("CW")), tune(14_062_000, Some("CW")));
        assert_eq!(tune_command(true, true, 7_118_000, Some("SSB")), tune(7_118_000, Some("LSB")));
        assert_eq!(tune_command(true, true, 7_100_000, Some("USB")), tune(7_100_000, Some("USB")), "jawna wstęga");
        assert_eq!(tune_command(true, true, 14_200_000, Some("LSB")), tune(14_200_000, Some("LSB")));
        assert_eq!(tune_command(true, true, 5_357_000, Some("SSB")), tune(5_357_000, Some("USB")), "60 m");
        assert_eq!(tune_command(true, true, 14_074_000, None), tune(14_074_000, None));
        assert_eq!(tune_command(true, false, 14_062_000, Some("CW")), None, "radio niepołączone");
        assert_eq!(tune_command(false, true, 14_062_000, Some("CW")), None, "sterowanie wyłączone");
    }

    #[test]
    fn sama_emisja_tylko_gdy_radio_ma_inna() {
        use super::{RigCommand, RigState, mode_command};
        let cmd = |freq_hz: i64, now: &str, mode: &str| mode_command(true, Some(&RigState { freq_hz, mode: now.into() }), mode);
        let set = |m: &str| Some(RigCommand::Mode(m.into()));
        assert_eq!(cmd(7_012_500, "CW", "SSB"), set("LSB"));
        assert_eq!(cmd(14_025_000, "CW", "SSB"), set("USB"));
        assert_eq!(cmd(14_200_000, "LSB", "SSB"), None, "wstęga operatora zostaje");
        assert_eq!(cmd(14_200_000, "LSB", "USB"), set("USB"));
        assert_eq!(cmd(14_025_000, "CWR", "CW"), None);
        assert_eq!(cmd(3_580_000, "LSB", "PSK"), set("PKTUSB"));
        assert_eq!(cmd(3_580_000, "PKTUSB", "PSK"), None);
        assert_eq!(mode_command(true, None, "CW"), None, "radio niepołączone");
        assert_eq!(mode_command(false, Some(&RigState { freq_hz: 1, mode: "USB".into() }), "CW"), None, "sterowanie wyłączone");
    }

    use tokio::net::TcpListener;
    use tokio::task::JoinHandle;

    use super::*;

    /// Udawany `rigctld`: stan radia, zapis otrzymanych poleceń ustawiających.
    #[derive(Default)]
    struct Fake {
        freq: i64,
        mode: String,
        sets: Vec<String>,
        /// Wszystkie otrzymane linie (polecenia), w kolejności.
        all: Vec<String>,
        /// `\\set_cache 0` odrzucane (`RPRT -11`), jak w starszym `rigctld`.
        reject_cache: bool,
        /// Zatrzymany `rigctld`: otwarte połączenia zamykają się przy następnym poleceniu.
        kill: bool,
    }

    async fn serve(listener: TcpListener, fake: Arc<Mutex<Fake>>) {
        loop {
            let Ok((sock, _)) = listener.accept().await else { return };
            let fake = fake.clone();
            tokio::spawn(async move {
                let (r, mut w) = sock.into_split();
                let mut lines = BufReader::new(r).lines();
                while let Ok(Some(l)) = lines.next_line().await {
                    let reply = {
                        let mut f = fake.lock().unwrap();
                        if f.kill {
                            return;
                        }
                        f.all.push(l.clone());
                        match l.split_whitespace().collect::<Vec<_>>().as_slice() {
                            ["f"] => format!("{}\n", f.freq),
                            ["m"] => format!("{}\n2400\n", f.mode),
                            ["F", hz] => {
                                f.freq = hz.parse().unwrap();
                                f.sets.push(l.clone());
                                "RPRT 0\n".into()
                            }
                            ["M", m, _] => {
                                f.mode = (*m).to_owned();
                                f.sets.push(l.clone());
                                "RPRT 0\n".into()
                            }
                            ["b", ..] | ["L", "KEYSPD", _] => {
                                f.sets.push(l.clone());
                                "RPRT 0\n".into()
                            }
                            ["\\set_cache", "0"] => if f.reject_cache { "RPRT -11\n".into() } else { "RPRT 0\n".into() },
                            ["\\stop_morse"] => {
                                f.sets.push(l.clone());
                                "RPRT -1\n".into()
                            }
                            _ => "RPRT -1\n".into(),
                        }
                    };
                    if w.write_all(reply.as_bytes()).await.is_err() {
                        return;
                    }
                }
            });
        }
    }

    async fn start_fake(port: u16, fake: Arc<Mutex<Fake>>) -> (u16, JoinHandle<()>) {
        let listener = TcpListener::bind(("127.0.0.1", port)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        (port, tokio::spawn(serve(listener, fake)))
    }

    fn settings(port: u16) -> RigSettings {
        RigSettings { enabled: true, host: "127.0.0.1".into(), port, poll_ms: 250, ..RigSettings::default() }
    }

    const FAST: [Duration; 1] = [Duration::from_millis(100)];

    async fn next(rx: &mut mpsc::UnboundedReceiver<RigEvent>) -> RigEvent {
        tokio::time::timeout(Duration::from_secs(5), rx.recv()).await.expect("zdarzenie w 5 s").expect("kanał otwarty")
    }

    fn state(freq_hz: i64, mode: &str) -> RigState {
        RigState { freq_hz, mode: mode.into() }
    }

    #[test]
    fn tekst_morsea_odrzuca_niedozwolone_znaki() {
        assert_eq!(MorseText::parse("cq sp9xyz/p").unwrap().0, "CQ SP9XYZ/P");
        for text in ["CQ {NR}", "CQ Ł", "CQ\nF 7000000", ""] {
            assert!(MorseText::parse(text).is_none());
        }
    }

    #[tokio::test]
    async fn polecenia_cw_i_odpowiedz_radia() {
        let fake = Arc::new(Mutex::new(Fake::default()));
        let (port, _server) = start_fake(0, fake.clone()).await;
        let mut connection = Conn::connect(&settings(port)).await.unwrap();
        let (events, mut replies) = mpsc::unbounded_channel();
        connection.apply(RigCommand::KeySpeed(28), &events).await.unwrap();
        connection.apply(RigCommand::SendMorse(MorseText::parse("CQ SP9ABC").unwrap()), &events).await.unwrap();
        connection.apply(RigCommand::StopMorse, &events).await.unwrap();
        assert_eq!(fake.lock().unwrap().sets, ["L KEYSPD 28", "b CQ SP9ABC", "\\stop_morse"]);
        // Sama emisja: bez polecenia częstotliwości.
        connection.apply(RigCommand::Mode("LSB".into()), &events).await.unwrap();
        assert_eq!(fake.lock().unwrap().sets[3..], ["M LSB 0"]);
        assert!(matches!(next(&mut replies).await, RigEvent::MorseRejected));
    }

    #[tokio::test]
    async fn odczyt_zmiana_i_przestrojenie() {
        let fake = Arc::new(Mutex::new(Fake { freq: 14_025_000, mode: "CW".into(), ..Fake::default() }));
        let (port, _srv) = start_fake(0, fake.clone()).await;
        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (ev_tx, mut ev_rx) = mpsc::unbounded_channel();
        let task = tokio::spawn(async move { run(settings(port), &FAST, cmd_rx, ev_tx).await });

        // Odczyt wartości.
        assert!(matches!(next(&mut ev_rx).await, RigEvent::State(s) if s == state(14_025_000, "CW")));
        // Brak zdarzeń bez zmiany (kilka odczytów co 250 ms).
        tokio::time::sleep(Duration::from_millis(800)).await;
        assert!(ev_rx.try_recv().is_err(), "zdarzenie bez zmiany w radiu");
        // Zmiana częstotliwości: jedno zdarzenie.
        fake.lock().unwrap().freq = 7_012_500;
        assert!(matches!(next(&mut ev_rx).await, RigEvent::State(s) if s == state(7_012_500, "CW")));
        tokio::time::sleep(Duration::from_millis(600)).await;
        assert!(ev_rx.try_recv().is_err(), "drugie zdarzenie po jednej zmianie");
        // Tune wysyła F i M.
        cmd_tx.send(RigCommand::Tune { freq_hz: 21_074_000, mode: Some("PKTUSB".into()) }).unwrap();
        assert!(matches!(next(&mut ev_rx).await, RigEvent::State(s) if s == state(21_074_000, "PKTUSB")));
        assert_eq!(fake.lock().unwrap().sets, ["F 21074000", "M PKTUSB 0"]);
        task.abort();
    }

    #[tokio::test]
    async fn zerwanie_i_wznowienie() {
        let fake = Arc::new(Mutex::new(Fake { freq: 14_025_000, mode: "USB".into(), ..Fake::default() }));
        let (port, srv) = start_fake(0, fake.clone()).await;
        let (_cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (ev_tx, mut ev_rx) = mpsc::unbounded_channel();
        let task = tokio::spawn(async move { run(settings(port), &FAST, cmd_rx, ev_tx).await });
        assert!(matches!(next(&mut ev_rx).await, RigEvent::State(_)));

        // Zatrzymanie serwera (nasłuch i otwarte połączenia): Disconnected.
        srv.abort();
        let _ = srv.await;
        fake.lock().unwrap().kill = true;
        assert!(matches!(next(&mut ev_rx).await, RigEvent::Disconnected));

        // Ponowne uruchomienie na tym samym porcie: odczyt wznawia się sam.
        fake.lock().unwrap().kill = false;
        let (_, _srv2) = start_fake(port, fake.clone()).await;
        assert!(matches!(next(&mut ev_rx).await, RigEvent::State(s) if s == state(14_025_000, "USB")));
        task.abort();
    }

    /// Prawdziwy `rigctld` (tylko odczyt, bez przestrajania): `OXILOG_RIGCTLD=host:port cargo test
    /// -p oxilog-app prawdziwy_rigctld -- --ignored --nocapture`.
    #[tokio::test]
    #[ignore = "wymaga działającego rigctld (OXILOG_RIGCTLD=host:port)"]
    async fn prawdziwy_rigctld() {
        let addr = std::env::var("OXILOG_RIGCTLD").expect("OXILOG_RIGCTLD=host:port");
        let (host, port) = addr.rsplit_once(':').expect("host:port");
        let s = RigSettings { enabled: true, host: host.into(), port: port.parse().unwrap(), poll_ms: 250, ..RigSettings::default() };
        let (_cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (ev_tx, mut ev_rx) = mpsc::unbounded_channel();
        let task = tokio::spawn(async move { run(s, &FAST, cmd_rx, ev_tx).await });
        let RigEvent::State(first) = next(&mut ev_rx).await else { panic!("pierwsze zdarzenie to nie stan radia") };
        println!("rigctld: {} Hz, {}", first.freq_hz, first.mode);
        assert!(first.freq_hz > 0);
        // Przez 2 s: tylko zdarzenia stanu (zmiany), bez utraty połączenia.
        tokio::time::sleep(Duration::from_secs(2)).await;
        while let Ok(ev) = ev_rx.try_recv() {
            assert!(matches!(ev, RigEvent::State(_)), "nieoczekiwane zdarzenie {ev:?}");
        }
        task.abort();
    }

    #[tokio::test]
    async fn rigctld_bez_pamieci_podrecznej_na_prosbe() {
        for reject in [false, true] {
            let fake = Arc::new(Mutex::new(Fake { freq: 14_025_000, mode: "CW".into(), reject_cache: reject, ..Fake::default() }));
            let (port, _srv) = start_fake(0, fake.clone()).await;
            let (_cmd_tx, cmd_rx) = mpsc::unbounded_channel();
            let (ev_tx, mut ev_rx) = mpsc::unbounded_channel();
            let s = RigSettings { rigctld_no_cache: true, ..settings(port) };
            let task = tokio::spawn(async move { run(s, &FAST, cmd_rx, ev_tx).await });
            assert!(matches!(next(&mut ev_rx).await, RigEvent::State(s) if s == state(14_025_000, "CW")), "odrzucenie nie zrywa połączenia");
            assert_eq!(fake.lock().unwrap().all[0], "\\set_cache 0");
            task.abort();
        }
        use crate::applog::Level::{Info, Warn};
        let count = |level, text: &str| crate::applog::with(|l| l.shown(crate::applog::Level::Debug).filter(|e| e.level == level && e.source == "rig" && e.text == text).count());
        assert!(count(Info, "rigctld cache disabled") >= 1);
        assert!(count(Warn, "rigctld rejected \\set_cache 0") >= 1);
    }

    #[tokio::test]
    async fn rigctld_domyslnie_bez_zmian() {
        let fake = Arc::new(Mutex::new(Fake { freq: 14_025_000, mode: "CW".into(), ..Fake::default() }));
        let (port, _srv) = start_fake(0, fake.clone()).await;
        let (_cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (ev_tx, mut ev_rx) = mpsc::unbounded_channel();
        let task = tokio::spawn(async move { run(settings(port), &FAST, cmd_rx, ev_tx).await });
        assert!(matches!(next(&mut ev_rx).await, RigEvent::State(_)));
        tokio::time::sleep(Duration::from_millis(600)).await;
        let all = fake.lock().unwrap().all.clone();
        assert!(all.len() >= 4);
        assert!(all.iter().all(|l| l == "f" || l == "m"), "tylko f i m: {all:?}");
        task.abort();
    }

    /// Udawane łącze, którego nie da się otworzyć.
    struct NoLink;

    impl RigLink for NoLink {
        async fn read_state(&mut self) -> Result<RigState, Lost> {
            Err(Lost)
        }
        async fn apply(&mut self, _: RigCommand, _: &mpsc::UnboundedSender<RigEvent>) -> Result<(), Lost> {
            Ok(())
        }
    }

    #[tokio::test(start_paused = true)]
    async fn petla_kolejne_odstepy_laczenia() {
        let opens = Arc::new(Mutex::new(Vec::new()));
        let o = opens.clone();
        let (_cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (ev_tx, mut ev_rx) = mpsc::unbounded_channel();
        let open = move || {
            o.lock().unwrap().push(tokio::time::Instant::now());
            async { Err::<NoLink, Lost>(Lost) }
        };
        let task = tokio::spawn(async move { run_loop(open, Duration::from_millis(250), &BACKOFF, cmd_rx, ev_tx).await });
        tokio::time::sleep(Duration::from_secs(35)).await;
        let opens = opens.lock().unwrap().clone();
        let gaps: Vec<u64> = opens.windows(2).map(|w| (w[1] - w[0]).as_secs()).collect();
        assert_eq!(gaps, [2, 4, 8, 10, 10]);
        assert!(matches!(ev_rx.try_recv(), Ok(RigEvent::Disconnected)));
        assert!(ev_rx.try_recv().is_err(), "jedno Disconnected bez połączenia w międzyczasie");
        task.abort();
    }

    fn dummy() -> Option<RigSettings> {
        if let Err(e) = crate::hamlib::library() {
            eprintln!("pominięte: brak biblioteki Hamlib ({e:?})");
            return None;
        }
        Some(RigSettings { enabled: true, connection: RigConnection::Direct, model: Some(1), poll_ms: 250, ..RigSettings::default() })
    }

    #[tokio::test]
    async fn hamlib_dummy_odczyt_przestrojenie_i_zamkniecie() {
        let Some(s) = dummy() else { return };
        let mut link = HamlibLink::open(&s).await.expect("model Dummy otwarty");
        let (ev_tx, mut ev_rx) = mpsc::unbounded_channel();
        link.apply(RigCommand::Tune { freq_hz: 14_025_000, mode: Some("CW".into()) }, &ev_tx).await.unwrap();
        assert_eq!(link.read_state().await.unwrap(), state(14_025_000, "CW"));
        link.apply(RigCommand::Tune { freq_hz: 7_074_000, mode: Some("PKTUSB".into()) }, &ev_tx).await.unwrap();
        assert_eq!(link.read_state().await.unwrap(), state(7_074_000, "PKTUSB"));
        link.apply(RigCommand::Mode("LSB".into()), &ev_tx).await.unwrap();
        assert_eq!(link.read_state().await.unwrap(), state(7_074_000, "LSB"));
        // Hamlib odrzuca nadawanie CW poza emisją CW: MorseRejected jak `RPRT -n` w `rigctld`.
        link.apply(RigCommand::SendMorse(MorseText::parse("CQ TEST").unwrap()), &ev_tx).await.unwrap();
        assert!(matches!(ev_rx.try_recv(), Ok(RigEvent::MorseRejected)));
        link.apply(RigCommand::Tune { freq_hz: 14_025_000, mode: Some("CW".into()) }, &ev_tx).await.unwrap();
        link.apply(RigCommand::KeySpeed(25), &ev_tx).await.unwrap();
        link.apply(RigCommand::SendMorse(MorseText::parse("CQ TEST").unwrap()), &ev_tx).await.unwrap();
        link.apply(RigCommand::StopMorse, &ev_tx).await.unwrap();
        assert!(ev_rx.try_recv().is_err(), "Dummy w CW przyjmuje polecenia CW");
        // Koniec łącza (nowe ustawienia): wątek zamyka radio i kończy się sam.
        let HamlibLink { requests, thread } = link;
        drop(requests);
        let joined = tokio::time::timeout(Duration::from_secs(5), tokio::task::spawn_blocking(move || thread.join())).await;
        assert!(matches!(joined, Ok(Ok(Ok(())))), "wątek radia zakończony");
    }

    #[tokio::test]
    async fn hamlib_dummy_w_petli() {
        let Some(s) = dummy() else { return };
        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (ev_tx, mut ev_rx) = mpsc::unbounded_channel();
        let task = tokio::spawn(async move { run_direct(s, &FAST, cmd_rx, ev_tx).await });
        assert!(matches!(next(&mut ev_rx).await, RigEvent::State(_)));
        cmd_tx.send(RigCommand::Tune { freq_hz: 21_074_000, mode: Some("PKTUSB".into()) }).unwrap();
        assert!(matches!(next(&mut ev_rx).await, RigEvent::State(s) if s == state(21_074_000, "PKTUSB")));
        task.abort();
    }

    #[tokio::test]
    async fn hamlib_bez_modelu_to_brak_polaczenia() {
        let s = RigSettings { connection: RigConnection::Direct, model: None, ..RigSettings::default() };
        assert!(HamlibLink::open(&s).await.is_err());
    }

    #[tokio::test]
    async fn brak_serwera() {
        // Port bez serwera: od razu Disconnected, bez paniki i bez zdarzeń stanu.
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let (_cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (ev_tx, mut ev_rx) = mpsc::unbounded_channel();
        let task = tokio::spawn(async move { run(settings(port), &FAST, cmd_rx, ev_tx).await });
        assert!(matches!(next(&mut ev_rx).await, RigEvent::Disconnected));
        tokio::time::sleep(Duration::from_millis(350)).await;
        assert!(ev_rx.try_recv().is_err(), "kolejne Disconnected bez połączenia w międzyczasie");
        task.abort();
    }
}
