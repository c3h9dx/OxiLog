//! Klient DX Cluster (zmiana `add-dx-cluster`, design.md D1): telnet po TCP jako zadanie tokio.
//!
//! Zadanie usuwa sekwencje sterujące telnet, dzieli tekst na linie, loguje się znakiem po
//! zachęcie serwera (albo po 3 s bez niej), rozpoznaje spoty i wysyła je do aplikacji razem
//! z liniami konsoli, po jednej paczce na odczyt z gniazda. Po zerwaniu połączenia łączy się
//! ponownie z rosnącym odstępem; rozłączenie przez użytkownika kończy zadanie.

use std::time::Duration;

use oxilog_core::cluster_json::JsonReader;
use oxilog_core::spot::{Spot, SpotFormat, SpotSource, parse_line};
use iced::futures::{SinkExt, Stream};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc;

/// Format spotów, o który program prosi po zalogowaniu (add-cluster-json D1). Ten, który
/// przychodzi, mówi [`SpotFormat`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FormatChoice {
    /// Zwykły tekst; od niego zaczyna się każde połączenie.
    Dx,
    #[default]
    Cc11,
    Json,
}

impl FormatChoice {
    pub const ALL: [Self; 3] = [Self::Dx, Self::Cc11, Self::Json];

    pub fn name(self) -> &'static str {
        match self {
            Self::Dx => "DX",
            Self::Cc11 => "CC11",
            Self::Json => "JSON",
        }
    }

    /// Polecenie, które włącza format.
    pub fn command(self) -> Option<&'static str> {
        match self {
            Self::Dx => None,
            Self::Cc11 => Some("set/ve7cc"),
            // Z numerem wersji: nowszy serwer nie włączy układu, którego program nie zna.
            Self::Json => Some("SET JSON ON VERSION 1"),
        }
    }
}

/// Serwer z karty Cluster.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct ClusterServer {
    /// Stały numer serwera (nie indeks na liście); 0 w zapisie sprzed numerów.
    pub id: u32,
    pub name: String,
    pub host: String,
    pub port: u16,
    /// Znak logowania; pusty: znak stacji aktywnego Profilu QSO.
    pub login: String,
    pub connect_on_start: bool,
    /// „Nie wysyłaj spotów”: serwer tylko do odbioru (add-cluster-spotting D2).
    pub no_spots: bool,
    pub spot_format: FormatChoice,
    /// Polecenia po zalogowaniu, rozdzielone dosłownym `\n` (add-cluster-cc11 D2).
    pub login_commands: String,
}

/// Domyślne polecenia: pięć ostatnich spotów.
pub const LOGIN_COMMANDS: &str = "sh/dx 5";

impl ClusterServer {
    /// Niepuste polecenia po zalogowaniu, w kolejności, bez znaków sterujących.
    pub fn commands(&self) -> Vec<String> {
        let text = self.login_commands.replace(r"\n", "\n");
        let clean = |line: &str| line.chars().filter(|c| !c.is_control()).collect::<String>().trim().to_owned();
        text.split('\n').map(clean).filter(|c| !c.is_empty()).collect()
    }

    /// Nazwa w komunikatach; bez nazwy adres.
    pub fn label(&self) -> &str {
        Some(self.name.trim()).filter(|n| !n.is_empty()).unwrap_or(&self.host)
    }
}

impl Default for ClusterServer {
    fn default() -> Self {
        Self { id: 0, name: String::new(), host: String::new(), port: 7300, login: String::new(), connect_on_start: false, no_spots: false, spot_format: FormatChoice::default(), login_commands: LOGIN_COMMANDS.into() }
    }
}

/// Filtr pasm listy spotów (dx-cluster, „Filtr pasm”).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BandFilter {
    #[default]
    All,
    /// Pasmo ustawione w New QSO.
    Current,
    /// Wybrane pasma (nazwy ADIF, np. `20M`).
    Selected(std::collections::BTreeSet<String>),
}

impl BandFilter {
    /// Czy spot z pasma `band` jest widoczny; `current`: pasmo z New QSO.
    pub fn shows(&self, band: Option<&str>, current: &str) -> bool {
        match self {
            BandFilter::All => true,
            BandFilter::Current => band.is_some_and(|b| b.eq_ignore_ascii_case(current.trim())),
            BandFilter::Selected(set) => band.is_some_and(|b| set.contains(b)),
        }
    }
}

/// Pasma do wyboru w filtrze.
pub const FILTER_BANDS: [&str; 12] = ["160M", "80M", "60M", "40M", "30M", "20M", "17M", "15M", "12M", "10M", "6M", "2M"];

/// Karta Cluster w Ustawieniach (D5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClusterSettings {
    pub servers: Vec<ClusterServer>,
    pub band_filter: BandFilter,
    /// Widoczność spotów z WSJT-X w oknie Cluster (add-wsjt-x-udp D3).
    pub show_wsjtx: bool,
    /// Serwer do spotów wskazany ręcznie; zostaje po rozłączeniu (add-cluster-spotting D2).
    pub spot_server: Option<u32>,
}

impl Default for ClusterSettings {
    fn default() -> Self {
        // Adresy sprawdzone 2026-12-18 połączeniem bez logowania (D5).
        let server = |id: u32, name: &str, host: &str| ClusterServer { id, name: name.into(), host: host.into(), ..Default::default() };
        Self {
            // Serwer SOTA nie przyjmuje spotów.
            servers: vec![ClusterServer { no_spots: true, ..server(1, "SOTA", "cluster.sota.org.uk") }, server(2, "GB7DJK (DXSpider)", "gb7djk.dxcluster.net")],
            band_filter: BandFilter::All,
            show_wsjtx: true,
            spot_server: None,
        }
    }
}

impl ClusterSettings {
    pub fn server(&self, id: u32) -> Option<&ClusterServer> {
        self.servers.iter().find(|s| s.id == id)
    }

    /// Czy źródło jest widoczne w oknie Cluster; serwery nie mają przełącznika widoczności.
    pub fn source_visible(&self, source: SpotSource) -> bool {
        match source {
            SpotSource::Server(_) => true,
            SpotSource::Wsjtx => self.show_wsjtx,
        }
    }

    /// Czy spot ma choć jedno widoczne źródło (add-wsjt-x-udp D3).
    pub fn shows(&self, spot: &Spot) -> bool {
        spot.sources.iter().any(|s| self.source_visible(*s))
    }

    /// Nazwy widocznych źródeł spotu do kolumny Serwer; usunięte serwery pomijane.
    pub fn source_names(&self, spot: &Spot) -> Vec<String> {
        spot.sources
            .iter()
            .filter(|s| self.source_visible(**s))
            .filter_map(|s| match s {
                SpotSource::Server(id) => self.server(*id).map(|sv| sv.name.clone()),
                SpotSource::Wsjtx => Some("WSJT-X".to_owned()),
            })
            .collect()
    }

    pub fn server_mut(&mut self, id: u32) -> Option<&mut ClusterServer> {
        self.servers.iter_mut().find(|s| s.id == id)
    }

    /// Nadaje numery serwerom bez numeru albo z powtórzonym numerem (stary zapis, ręczna edycja).
    pub fn assign_ids(&mut self) {
        let mut seen = std::collections::BTreeSet::new();
        let mut next = self.servers.iter().map(|s| s.id).max().unwrap_or(0);
        for s in &mut self.servers {
            if s.id == 0 || !seen.insert(s.id) {
                next += 1;
                s.id = next;
                seen.insert(next);
            }
        }
    }

    /// Dodaje serwer z nowym numerem i zwraca ten numer.
    pub fn add(&mut self, name: String) -> u32 {
        let id = self.servers.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        self.servers.push(ClusterServer { id, name, ..Default::default() });
        id
    }
}

/// Połączenie z jednym serwerem w stanie aplikacji: cel (klucz subskrypcji), kanał poleceń
/// zadania (po `Ready`) i stan.
#[derive(Debug)]
pub struct ClusterConn {
    pub target: ClusterTarget,
    pub cmd: Option<mpsc::UnboundedSender<ClusterCommand>>,
    pub status: ClusterStatus,
    /// Program wysłał znak logowania w tym połączeniu, więc serwer może przyjąć spot
    /// (add-cluster-spotting D1).
    pub logged_in: bool,
    /// Format ostatniego spotu z tego połączenia (add-cluster-cc11 D5).
    pub format: Option<SpotFormat>,
    /// Spoty przekazane zadaniu, na których wynik program czeka (add-cluster-spotting D3).
    pub pending: Vec<PendingSpot>,
    /// Stan wpisów w Dzienniku: wpis o łączeniu, połączenie, wpis o nieudanym łączeniu.
    pub announced: bool,
    pub was_connected: bool,
    pub fail_logged: bool,
}

impl ClusterConn {
    pub fn new(target: ClusterTarget) -> Self {
        Self { target, cmd: None, status: ClusterStatus::Connecting, logged_in: false, format: None, pending: Vec::new(), announced: false, was_connected: false, fail_logged: false }
    }

    /// Serwer we wpisach Dziennika: nazwa (bez niej adres) i cel połączenia.
    pub fn log_name(&self, server: Option<&ClusterServer>) -> String {
        let ClusterTarget { host, port, .. } = &self.target;
        let name = server.map(|s| s.name.trim()).filter(|n| !n.is_empty()).unwrap_or(host);
        format!("{name} ({host}:{port})")
    }
}

/// Spot przekazany zadaniu połączenia: numer próby i dane do komunikatu o wyniku.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSpot {
    pub attempt: u64,
    pub call: String,
    pub freq_hz: i64,
    pub server: String,
    pub line: String,
}

/// Dokąd i z jakim znakiem się łączyć; zmiana to nowe połączenie.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ClusterTarget {
    pub host: String,
    pub port: u16,
    pub login: String,
}

/// Brak znaku do logowania (dx-cluster, „Brak znaku do logowania”).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoLoginCall;

impl ClusterTarget {
    /// Cel połączenia: znak logowania serwera, a gdy pusty, znak stacji aktywnego profilu.
    pub fn new(server: &ClusterServer, station_call: Option<&str>) -> Result<Self, NoLoginCall> {
        let login = Some(server.login.trim()).filter(|c| !c.is_empty()).or(station_call.map(str::trim)).filter(|c| !c.is_empty());
        let login = login.ok_or(NoLoginCall)?.to_uppercase();
        Ok(Self { host: server.host.trim().to_owned(), port: server.port, login })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClusterCommand {
    /// Polecenie tekstowe do serwera (np. `sh/dx 30`).
    Send(String),
    /// Spot: linia trafia do serwera tylko po zalogowaniu, a wynik wraca z numerem próby
    /// (add-cluster-spotting D3).
    Spot { attempt: u64, line: String },
    /// Rozłączenie przez użytkownika: koniec zadania bez ponownego łączenia.
    Disconnect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClusterStatus {
    Connecting,
    Connected,
    Disconnected,
}

#[derive(Debug, Clone)]
pub enum ClusterEvent {
    /// Zadanie gotowe; kanał poleceń.
    Ready(mpsc::UnboundedSender<ClusterCommand>),
    Status(ClusterStatus),
    /// Znak logowania wysłany (add-cluster-spotting D1).
    LoggedIn,
    /// Serwer odpowiedział na znak i o nic nie pyta, więc można wysłać polecenia po zalogowaniu;
    /// raz na połączenie (add-cluster-cc11 D3).
    AcceptsCommands,
    /// Linia spotu zapisana do połączenia albo spot, który nie dotarł do serwera.
    SpotSent(u64),
    SpotFailed(u64),
    /// Linie z jednego odczytu: wszystkie do konsoli, rozpoznane spoty do listy.
    /// `format`: format ostatniego z tych spotów.
    Received { lines: Vec<String>, spots: Vec<Spot>, format: Option<SpotFormat> },
}

/// Czasy zadania (w testach krótsze).
#[derive(Debug, Clone, Copy)]
struct Timing {
    /// Odstępy kolejnych prób łączenia; ostatni powtarzany (D1).
    backoff: &'static [Duration],
    /// Czas oczekiwania na zachętę do logowania.
    login_wait: Duration,
    /// Czas oczekiwania na odpowiedź serwera na znak (add-cluster-cc11 D3).
    reply_wait: Duration,
    connect_timeout: Duration,
    /// TCP keepalive: cisza przed pierwszą sondą, odstęp sond i ich liczba. Bez tego zerwanie
    /// sieci (odłączenie kabla, Wi‑Fi) nie daje błędu odczytu i połączenie wisi jako „połączony”.
    keepalive: (Duration, Duration, u32),
}

/// Włącza TCP keepalive na gnieździe; system zamyka martwe połączenie po ciszy i sondach
/// bez odpowiedzi, a odczyt kończy się błędem jak przy zamknięciu przez serwer.
fn set_keepalive(stream: &TcpStream, (time, interval, retries): (Duration, Duration, u32)) -> std::io::Result<()> {
    let ka = socket2::TcpKeepalive::new().with_time(time).with_interval(interval).with_retries(retries);
    socket2::SockRef::from(stream).set_tcp_keepalive(&ka)
}

const TIMING: Timing = Timing {
    backoff: &[
        Duration::from_secs(5),
        Duration::from_secs(10),
        Duration::from_secs(20),
        Duration::from_secs(40),
        Duration::from_secs(60),
    ],
    login_wait: Duration::from_secs(3),
    reply_wait: Duration::from_secs(3),
    connect_timeout: Duration::from_secs(10),
    // Martwe połączenie wykryte najpóźniej 20 s + 4 × 5 s = 40 s po ostatnich danych.
    keepalive: (Duration::from_secs(20), Duration::from_secs(5), 4),
};

/// Strumień zdarzeń jednego serwera (numer, cel) dla subskrypcji iced; usunięcie
/// subskrypcji kończy połączenie. Zdarzenia niosą numer serwera (D1, kilka serwerów naraz).
pub fn events(key: &(u32, ClusterTarget)) -> impl Stream<Item = (u32, ClusterEvent)> + use<> {
    use iced::futures::StreamExt;
    let id = key.0;
    events_of(key.1.clone()).map(move |e| (id, e))
}

fn events_of(target: ClusterTarget) -> impl Stream<Item = ClusterEvent> {
    iced::stream::channel(64, async move |mut out: iced::futures::channel::mpsc::Sender<ClusterEvent>| {
        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (ev_tx, mut ev_rx) = mpsc::unbounded_channel();
        let _ = out.send(ClusterEvent::Ready(cmd_tx)).await;
        let worker = run(target, TIMING, cmd_rx, ev_tx);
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

/// Podgląd konsoli: ostatnie [`Console::MAX`] linii serwera i wysłanych poleceń (D1).
#[derive(Debug, Default)]
pub struct Console {
    lines: std::collections::VecDeque<String>,
}

impl Console {
    pub const MAX: usize = 500;

    pub fn push(&mut self, line: String) {
        if self.lines.len() == Self::MAX {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
    }

    pub fn lines(&self) -> impl DoubleEndedIterator<Item = &str> + ExactSizeIterator {
        self.lines.iter().map(String::as_str)
    }
}

/// Historie konsoli wszystkich serwerów i serwer wybrany przy polu poleceń
/// (`improve-cluster-window`, D3). Historia zostaje po rozłączeniu serwera i znika dopiero
/// z jego usunięciem w Ustawieniach.
#[derive(Debug, Default)]
pub struct Consoles {
    histories: std::collections::BTreeMap<u32, Console>,
    target: Option<u32>,
}

impl Consoles {
    /// Dopisuje linię do historii serwera.
    pub fn push(&mut self, id: u32, line: String) {
        self.histories.entry(id).or_default().push(line);
    }

    /// Połączenie z serwerem: gdy nic nie jest wybrane, wybiera ten serwer.
    pub fn connected(&mut self, id: u32) {
        self.histories.entry(id).or_default();
        if self.target.is_none() {
            self.target = Some(id);
        }
    }

    pub fn select(&mut self, id: u32) {
        self.target = Some(id);
    }

    pub fn target(&self) -> Option<u32> {
        self.target
    }

    /// Serwery z historią, które można wybrać przy polu poleceń.
    pub fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.histories.keys().copied()
    }

    /// Historia wybranego serwera.
    pub fn shown(&self) -> impl Iterator<Item = &str> {
        self.target.and_then(|id| self.histories.get(&id)).into_iter().flat_map(Console::lines)
    }

    /// Usunięcie serwera: usuwa jego historię; wybór przechodzi na pierwszy z pozostałych.
    pub fn remove(&mut self, id: u32) {
        self.histories.remove(&id);
        if self.target == Some(id) {
            self.target = self.histories.keys().next().copied();
        }
    }
}

/// Czy tekst kończy się zachętą do podania znaku (`login:`, `call:`, `callsign:`).
fn is_login_prompt(text: &str) -> bool {
    let t = text.trim_end().to_ascii_lowercase();
    ["login:", "call:", "callsign:"].iter().any(|p| t.ends_with(p))
}

/// Odpowiedź serwera na znak logowania (add-cluster-cc11 D3).
struct Reply {
    login: String,
    /// Początek linii, który był już przed wysłaniem znaku: zwykle samo pytanie o znak.
    asked: String,
    /// Kiedy przestać czekać na odpowiedź; `None`: czas minął.
    deadline: Option<tokio::time::Instant>,
    /// Ostatni niepusty tekst serwera po wysłaniu znaku.
    last: String,
}

impl Reply {
    /// Czy serwer czeka na znak albo hasło.
    fn is_question(text: &str) -> bool {
        is_login_prompt(text) || text.trim_end().to_ascii_lowercase().ends_with("password:")
    }

    /// Nowe linie i niezakończony fragment; zwraca, czy serwer przyjmuje polecenia.
    fn feed(&mut self, lines: &[String], pending: &str) -> bool {
        let mut answered = false;
        for line in lines {
            let asked = std::mem::take(&mut self.asked);
            let line = line.strip_prefix(asked.as_str()).unwrap_or(line).trim();
            if line.is_empty() {
                continue;
            }
            answered |= !line.eq_ignore_ascii_case(&self.login) && !Self::is_question(line);
            self.last = line.to_owned();
        }
        let pending = pending.strip_prefix(self.asked.as_str()).unwrap_or(pending).trim();
        if !pending.is_empty() {
            self.last = pending.to_owned();
        }
        answered && !Self::is_question(&self.last)
    }
}

/// Dekoder strumienia telnet: usuwa sekwencje IAC i dzieli tekst na linie.
#[derive(Debug, Default)]
struct Telnet {
    state: Iac,
    line: Vec<u8>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Iac {
    #[default]
    Data,
    /// Po bajcie IAC.
    Command,
    /// Po WILL, WONT, DO albo DONT: jeszcze bajt opcji.
    Option,
    /// W podnegocjacji (SB … IAC SE).
    Sub,
    SubEnd,
}

const IAC: u8 = 255;
const SB: u8 = 250;
const SE: u8 = 240;

impl Telnet {
    /// Dokłada bajty i zwraca pełne linie (bez `\r`, `\n` i znaków sterujących).
    fn feed(&mut self, bytes: &[u8]) -> Vec<String> {
        let mut lines = Vec::new();
        for &b in bytes {
            self.state = match (self.state, b) {
                (Iac::Data, IAC) => Iac::Command,
                (Iac::Data, b'\n') => {
                    lines.push(decode(&std::mem::take(&mut self.line)));
                    Iac::Data
                }
                (Iac::Data, b) => {
                    if b == b'\t' || b >= 0x20 {
                        self.line.push(b);
                    }
                    Iac::Data
                }
                (Iac::Command, IAC) => {
                    self.line.push(IAC);
                    Iac::Data
                }
                (Iac::Command, 251..=254) => Iac::Option,
                (Iac::Command, SB) => Iac::Sub,
                (Iac::Command | Iac::Option, _) => Iac::Data,
                (Iac::Sub, IAC) => Iac::SubEnd,
                (Iac::Sub, _) => Iac::Sub,
                (Iac::SubEnd, SE) => Iac::Data,
                (Iac::SubEnd, _) => Iac::Sub,
            };
        }
        lines
    }

    /// Niezakończony fragment (np. zachęta `login: ` bez końca linii).
    fn pending(&self) -> String {
        decode(&self.line)
    }
}

/// Tekst jako UTF-8 ze stratną zamianą (stare serwery wysyłają Latin-1).
fn decode(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).trim_end().to_owned()
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// Jak skończyło się połączenie.
enum End {
    /// Serwer zamknął połączenie albo błąd sieci: łączymy się ponownie.
    Lost,
    /// Użytkownik się rozłączył albo aplikacja przestała odbierać zdarzenia.
    Stop,
}

async fn session(stream: TcpStream, target: &ClusterTarget, timing: Timing, cmds: &mut mpsc::UnboundedReceiver<ClusterCommand>, events: &mpsc::UnboundedSender<ClusterEvent>) -> End {
    let (mut r, mut w) = stream.into_split();
    let mut telnet = Telnet::default();
    // Układ rekordów JSON serwer opisuje w każdym połączeniu od nowa.
    let mut json = JsonReader::default();
    let mut logged_in = false;
    let login_deadline = tokio::time::Instant::now() + timing.login_wait;
    // Od wysłania znaku do zgłoszenia `AcceptsCommands`.
    let mut reply: Option<Reply> = None;
    let mut buf = vec![0u8; 4096];
    loop {
        let login_timer = async {
            if logged_in {
                std::future::pending::<()>().await;
            }
            tokio::time::sleep_until(login_deadline).await;
        };
        let reply_deadline = reply.as_ref().and_then(|r| r.deadline);
        let reply_timer = async {
            match reply_deadline {
                Some(at) => tokio::time::sleep_until(at).await,
                None => std::future::pending().await,
            }
        };
        let mut send_login = false;
        let mut accepts = false;
        tokio::select! {
            // Najpierw odczyt: spot nie może pójść do połączenia, które serwer już zamknął.
            biased;
            n = r.read(&mut buf) => {
                let n = match n {
                    Ok(0) | Err(_) => return End::Lost,
                    Ok(n) => n,
                };
                let lines = telnet.feed(&buf[..n]);
                if !logged_in && (lines.iter().any(|l| is_login_prompt(l)) || is_login_prompt(&telnet.pending())) {
                    send_login = true;
                }
                accepts = reply.as_mut().is_some_and(|r| r.feed(&lines, &telnet.pending()));
                if !lines.is_empty() {
                    let t = now();
                    let (mut shown, mut spots, mut format) = (Vec::new(), Vec::new(), None);
                    for line in lines {
                        let spot = if let Some(record) = json.read(&line) {
                            shown.extend(record.lines);
                            record.spot.map(|spot| (spot, SpotFormat::Json))
                        } else {
                            let spot = parse_line(&line, t);
                            shown.push(line);
                            spot
                        };
                        if let Some((spot, of)) = spot {
                            spots.push(spot);
                            format = Some(of);
                        }
                    }
                    if events.send(ClusterEvent::Received { lines: shown, spots, format }).is_err() {
                        return End::Stop;
                    }
                }
            }
            () = login_timer => send_login = true,
            () = reply_timer => {
                if let Some(r) = &mut reply {
                    r.deadline = None;
                    accepts = !Reply::is_question(&r.last);
                }
            }
            cmd = cmds.recv() => match cmd {
                None | Some(ClusterCommand::Disconnect) => return End::Stop,
                Some(ClusterCommand::Send(text)) => {
                    if w.write_all(format!("{}\r\n", text.trim()).as_bytes()).await.is_err() {
                        return End::Lost;
                    }
                }
                // Przed zalogowaniem serwer wziąłby spot za odpowiedź na pytanie o znak.
                Some(ClusterCommand::Spot { attempt, .. }) if !logged_in => {
                    let _ = events.send(ClusterEvent::SpotFailed(attempt));
                }
                Some(ClusterCommand::Spot { attempt, line }) => {
                    if w.write_all(format!("{line}\r\n").as_bytes()).await.is_err() {
                        let _ = events.send(ClusterEvent::SpotFailed(attempt));
                        return End::Lost;
                    }
                    let _ = events.send(ClusterEvent::SpotSent(attempt));
                }
            },
        }
        if send_login {
            logged_in = true;
            if w.write_all(format!("{}\r\n", target.login).as_bytes()).await.is_err() {
                return End::Lost;
            }
            let _ = events.send(ClusterEvent::LoggedIn);
            let deadline = Some(tokio::time::Instant::now() + timing.reply_wait);
            reply = Some(Reply { login: target.login.clone(), asked: telnet.pending(), deadline, last: String::new() });
        }
        if accepts {
            reply = None;
            let _ = events.send(ClusterEvent::AcceptsCommands);
        }
    }
}

/// Pętla połączenia z ponownym łączeniem (D1). Kończy się po rozłączeniu przez użytkownika
/// albo gdy aplikacja przestaje odbierać zdarzenia.
async fn run(target: ClusterTarget, timing: Timing, mut cmds: mpsc::UnboundedReceiver<ClusterCommand>, events: mpsc::UnboundedSender<ClusterEvent>) {
    let mut attempt = 0usize;
    loop {
        if events.send(ClusterEvent::Status(ClusterStatus::Connecting)).is_err() {
            return;
        }
        let connect = tokio::time::timeout(timing.connect_timeout, TcpStream::connect((target.host.as_str(), target.port)));
        tokio::pin!(connect);
        let connected = loop {
            tokio::select! {
                r = &mut connect => break r.ok().and_then(Result::ok),
                cmd = cmds.recv() => match cmd {
                    None | Some(ClusterCommand::Disconnect) => return,
                    // Polecenie przed połączeniem przepada.
                    Some(ClusterCommand::Send(_)) => break None,
                    Some(ClusterCommand::Spot { attempt, .. }) => {
                        let _ = events.send(ClusterEvent::SpotFailed(attempt));
                    }
                },
            }
        };
        if let Some(stream) = connected {
            attempt = 0;
            // Bez keepalive połączenie i tak działa; zerwanie sieci wykryje się dopiero później.
            let _ = set_keepalive(&stream, timing.keepalive);
            if events.send(ClusterEvent::Status(ClusterStatus::Connected)).is_err() {
                return;
            }
            if let End::Stop = session(stream, &target, timing, &mut cmds, &events).await {
                return;
            }
        }
        if events.send(ClusterEvent::Status(ClusterStatus::Disconnected)).is_err() {
            return;
        }
        let wait = timing.backoff[attempt.min(timing.backoff.len() - 1)];
        attempt += 1;
        let deadline = tokio::time::Instant::now() + wait;
        loop {
            tokio::select! {
                () = tokio::time::sleep_until(deadline) => break,
                cmd = cmds.recv() => match cmd {
                    None | Some(ClusterCommand::Disconnect) => return,
                    Some(ClusterCommand::Send(_)) => {}
                    Some(ClusterCommand::Spot { attempt, .. }) => {
                        let _ = events.send(ClusterEvent::SpotFailed(attempt));
                    }
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncBufReadExt, BufReader};
    use tokio::net::TcpListener;

    const FAST: Timing = Timing {
        backoff: &[Duration::from_millis(50), Duration::from_millis(100)],
        login_wait: Duration::from_millis(300),
        reply_wait: Duration::from_millis(300),
        connect_timeout: Duration::from_secs(1),
        keepalive: (Duration::from_secs(20), Duration::from_secs(5), 4),
    };

    #[tokio::test]
    async fn keepalive_na_gniezdzie() {
        let srv = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let stream = TcpStream::connect(srv.local_addr().unwrap()).await.unwrap();
        set_keepalive(&stream, TIMING.keepalive).unwrap();
        let sock = socket2::SockRef::from(&stream);
        assert!(sock.keepalive().unwrap(), "keepalive włączony");
        // socket2 na Windows nie odczytuje czasu i odstępu keepalive (tylko je ustawia).
        #[cfg(not(windows))]
        {
            assert_eq!(sock.tcp_keepalive_time().unwrap(), Duration::from_secs(20));
            assert_eq!(sock.tcp_keepalive_interval().unwrap(), Duration::from_secs(5));
        }
        assert_eq!(sock.tcp_keepalive_retries().unwrap(), 4);
    }

    fn target(port: u16) -> ClusterTarget {
        ClusterTarget { host: "127.0.0.1".into(), port, login: "SP9XYZ".into() }
    }

    struct Client {
        cmds: mpsc::UnboundedSender<ClusterCommand>,
        events: mpsc::UnboundedReceiver<ClusterEvent>,
        console: Vec<String>,
        spots: Vec<Spot>,
    }

    impl Client {
        fn start(port: u16) -> Client {
            let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
            let (ev_tx, ev_rx) = mpsc::unbounded_channel();
            tokio::spawn(run(target(port), FAST, cmd_rx, ev_tx));
            Client { cmds: cmd_tx, events: ev_rx, console: Vec::new(), spots: Vec::new() }
        }

        /// Czeka na status, zbierając po drodze linie i spoty.
        async fn until(&mut self, want: ClusterStatus) {
            let wait = async {
                loop {
                    match self.events.recv().await.expect("zadanie działa") {
                        ClusterEvent::Status(s) if s == want => return,
                        ClusterEvent::Received { lines, spots, .. } => {
                            self.console.extend(lines);
                            self.spots.extend(spots);
                        }
                        _ => {}
                    }
                }
            };
            tokio::time::timeout(Duration::from_secs(3), wait).await.unwrap_or_else(|_| panic!("brak statusu {want:?}"));
        }

        fn spot(&self, attempt: u64) {
            self.cmds.send(ClusterCommand::Spot { attempt, line: format!("dx 14062.0 OK1ABC/P próba {attempt}") }).unwrap();
        }

        /// Następne zdarzenie o zalogowaniu albo wyniku spotu.
        async fn result(&mut self) -> ClusterEvent {
            let wait = async {
                loop {
                    let ev = self.events.recv().await.expect("zadanie działa");
                    if matches!(ev, ClusterEvent::LoggedIn | ClusterEvent::SpotSent(_) | ClusterEvent::SpotFailed(_)) {
                        return ev;
                    }
                }
            };
            tokio::time::timeout(Duration::from_secs(3), wait).await.expect("brak wyniku")
        }

        /// Czas od teraz do zgody serwera na polecenia; `None`, gdy nie przyszła przez `limit`.
        async fn accepts(&mut self, limit: Duration) -> Option<Duration> {
            let started = tokio::time::Instant::now();
            let wait = async { while !matches!(self.events.recv().await.expect("zadanie działa"), ClusterEvent::AcceptsCommands) {} };
            tokio::time::timeout(limit, wait).await.ok().map(|()| started.elapsed())
        }

        async fn until_spot(&mut self) {
            let wait = async {
                while self.spots.is_empty() {
                    if let Some(ClusterEvent::Received { lines, spots, .. }) = self.events.recv().await {
                        self.console.extend(lines);
                        self.spots.extend(spots);
                    }
                }
            };
            tokio::time::timeout(Duration::from_secs(3), wait).await.expect("brak spotu");
        }
    }

    async fn read_line(r: &mut BufReader<tokio::net::tcp::OwnedReadHalf>) -> String {
        let mut l = String::new();
        tokio::time::timeout(Duration::from_secs(2), r.read_line(&mut l)).await.expect("brak linii").unwrap();
        l
    }

    #[tokio::test]
    async fn logowanie_po_zachecie_i_spot() {
        let srv = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut c = Client::start(srv.local_addr().unwrap().port());
        let (sock, _) = srv.accept().await.unwrap();
        let (r, mut w) = sock.into_split();
        let mut r = BufReader::new(r);
        let started = tokio::time::Instant::now();
        // Negocjacja telnet przed powitaniem (IAC DO ECHO, IAC SB … IAC SE) i zachęta bez końca linii.
        w.write_all(b"\xff\xfd\x01\xff\xfa\x18\x01\xff\xf0Welcome to the test node\r\nPlease enter your call: ").await.unwrap();
        assert_eq!(read_line(&mut r).await, "SP9XYZ\r\n");
        assert!(started.elapsed() < FAST.login_wait, "znak wysłany po zachęcie, bez czekania");
        w.write_all(b"Hello SP9XYZ\r\nDX de SP5ABC:    14025.0  DL1ABC       CW up 1          1234Z\r\n").await.unwrap();
        c.until_spot().await;
        assert_eq!(c.spots[0].dx_call, "DL1ABC");
        assert!(c.console.contains(&"Welcome to the test node".to_owned()), "{:?}", c.console);
        assert!(c.console.iter().any(|l| l.starts_with("DX de SP5ABC")), "spot jest też w konsoli");
        // Polecenie z pola poleceń.
        c.cmds.send(ClusterCommand::Send("sh/dx 30".into())).unwrap();
        assert_eq!(read_line(&mut r).await, "sh/dx 30\r\n");
    }

    #[tokio::test]
    async fn logowanie_bez_zachety() {
        let srv = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let _c = Client::start(srv.local_addr().unwrap().port());
        let (sock, _) = srv.accept().await.unwrap();
        let (r, mut w) = sock.into_split();
        let mut r = BufReader::new(r);
        let started = tokio::time::Instant::now();
        w.write_all(b"Welcome\r\n").await.unwrap();
        assert_eq!(read_line(&mut r).await, "SP9XYZ\r\n");
        assert!(started.elapsed() >= FAST.login_wait - Duration::from_millis(20), "znak dopiero po czasie oczekiwania");
    }

    #[tokio::test]
    async fn zamkniecie_przez_serwer_i_ponowne_polaczenie() {
        let srv = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut c = Client::start(srv.local_addr().unwrap().port());
        let (sock, _) = srv.accept().await.unwrap();
        c.until(ClusterStatus::Connected).await;
        drop(sock);
        c.until(ClusterStatus::Disconnected).await;
        let (sock, _) = tokio::time::timeout(Duration::from_secs(2), srv.accept()).await.expect("brak ponownego połączenia").unwrap();
        c.until(ClusterStatus::Connected).await;
        drop(sock);
    }

    #[tokio::test]
    async fn rozlaczenie_przez_uzytkownika() {
        let srv = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut c = Client::start(srv.local_addr().unwrap().port());
        let (sock, _) = srv.accept().await.unwrap();
        c.until(ClusterStatus::Connected).await;
        c.cmds.send(ClusterCommand::Disconnect).unwrap();
        // Serwer widzi zamknięcie, a zadanie się kończy (kanał zdarzeń zamknięty).
        let mut r = BufReader::new(sock);
        let mut l = String::new();
        assert_eq!(tokio::time::timeout(Duration::from_secs(2), r.read_line(&mut l)).await.unwrap().unwrap(), 0);
        let rest = tokio::time::timeout(Duration::from_secs(2), async { while c.events.recv().await.is_some() {} }).await;
        assert!(rest.is_ok(), "zadanie zakończone");
        assert!(tokio::time::timeout(Duration::from_millis(300), srv.accept()).await.is_err(), "brak ponownego łączenia");
    }

    #[tokio::test]
    async fn brak_serwera_i_ponawianie() {
        let srv = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = srv.local_addr().unwrap().port();
        drop(srv);
        let mut c = Client::start(port);
        c.until(ClusterStatus::Disconnected).await;
        // Serwer wstaje na tym samym porcie: zadanie samo się łączy.
        let srv = TcpListener::bind(("127.0.0.1", port)).await.unwrap();
        tokio::time::timeout(Duration::from_secs(2), srv.accept()).await.expect("brak ponownego połączenia").unwrap();
        c.until(ClusterStatus::Connected).await;
    }

    /// add-cluster-spotting 1.2: spot przed zalogowaniem nie dociera, a po zalogowaniu to jedna linia.
    #[tokio::test]
    async fn spot_dopiero_po_zalogowaniu() {
        let srv = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut c = Client::start(srv.local_addr().unwrap().port());
        let (sock, _) = srv.accept().await.unwrap();
        c.until(ClusterStatus::Connected).await;
        c.spot(1);
        assert!(matches!(c.result().await, ClusterEvent::SpotFailed(1)));
        let (r, mut w) = sock.into_split();
        let mut r = BufReader::new(r);
        w.write_all(b"login: ").await.unwrap();
        assert!(matches!(c.result().await, ClusterEvent::LoggedIn));
        assert_eq!(read_line(&mut r).await, "SP9XYZ\r\n", "bez spotu przed znakiem");
        c.spot(2);
        assert!(matches!(c.result().await, ClusterEvent::SpotSent(2)));
        assert_eq!(read_line(&mut r).await, "dx 14062.0 OK1ABC/P próba 2\r\n");
        c.cmds.send(ClusterCommand::Send("sh/dx".into())).unwrap();
        assert_eq!(read_line(&mut r).await, "sh/dx\r\n", "tylko jedna linia spotu");
    }

    /// add-cluster-spotting 1.2: spot w przerwie między próbami i w trakcie łączenia kończy się
    /// niepowodzeniem od razu, a po połączeniu serwer go nie dostaje.
    #[tokio::test]
    async fn spot_bez_polaczenia() {
        let srv = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut c = Client::start(srv.local_addr().unwrap().port());
        // Polecenie czeka w kanale, zanim zadanie zacznie się łączyć.
        c.spot(1);
        assert!(matches!(c.result().await, ClusterEvent::SpotFailed(1)));
        let (sock, _) = srv.accept().await.unwrap();
        c.until(ClusterStatus::Connected).await;
        drop(sock);
        c.until(ClusterStatus::Disconnected).await;
        c.spot(2);
        assert!(matches!(c.result().await, ClusterEvent::SpotFailed(2)));
        let (sock, _) = tokio::time::timeout(Duration::from_secs(2), srv.accept()).await.expect("dalej się łączy").unwrap();
        let (r, _w) = sock.into_split();
        let mut r = BufReader::new(r);
        assert_eq!(read_line(&mut r).await, "SP9XYZ\r\n", "serwer dostaje tylko znak");
    }

    /// Spot czekający w chwili zamknięcia połączenia przez serwer nie jest zgłoszony jako wysłany.
    #[tokio::test]
    async fn spot_po_zamknieciu_przez_serwer() {
        let srv = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut c = Client::start(srv.local_addr().unwrap().port());
        let (mut sock, _) = srv.accept().await.unwrap();
        sock.write_all(b"login: ").await.unwrap();
        assert!(matches!(c.result().await, ClusterEvent::LoggedIn));
        // Zadanie działa w tym samym wątku, więc zobaczy zamknięcie i spot naraz.
        drop(sock);
        std::thread::sleep(Duration::from_millis(50));
        c.spot(1);
        assert!(matches!(c.result().await, ClusterEvent::SpotFailed(1)));
    }

    /// Serwer, który zapytał o znak i go dostał.
    async fn logged_in(srv: &TcpListener) -> (Client, BufReader<tokio::net::tcp::OwnedReadHalf>, tokio::net::tcp::OwnedWriteHalf) {
        let c = Client::start(srv.local_addr().unwrap().port());
        let (r, mut w) = srv.accept().await.unwrap().0.into_split();
        let mut r = BufReader::new(r);
        w.write_all(b"login: ").await.unwrap();
        assert_eq!(read_line(&mut r).await, "SP9XYZ\r\n");
        (c, r, w)
    }

    const SOON: Duration = Duration::from_millis(150);
    const LONG: Duration = Duration::from_millis(600);

    /// add-cluster-cc11 D3: zgoda po odpowiedzi serwera, raz na połączenie, a echo znaku się nie liczy.
    #[tokio::test]
    async fn polecenia_po_odpowiedzi() {
        let srv = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (mut c, _r, mut w) = logged_in(&srv).await;
        w.write_all(b"SP9XYZ\r\n\r\n").await.unwrap();
        assert_eq!(c.accepts(SOON).await, None, "samo echo");
        w.write_all(b"Hello SP9XYZ\r\n").await.unwrap();
        assert!(c.accepts(SOON).await.is_some());
        w.write_all(b"More\r\n").await.unwrap();
        assert_eq!(c.accepts(LONG).await, None, "tylko raz");
    }

    #[tokio::test]
    async fn polecenia_bez_odpowiedzi() {
        let srv = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (mut c, _r, _w) = logged_in(&srv).await;
        let after = c.accepts(LONG).await.expect("po czasie oczekiwania");
        assert!(after >= FAST.reply_wait - Duration::from_millis(50), "{after:?}");
    }

    /// „Pytanie o hasło”: także po zwykłej linii, po czasie oczekiwania i przy ponownym pytaniu o znak.
    #[tokio::test]
    async fn polecenia_nie_trafiaja_w_pytanie() {
        for question in ["\r\npassword: ", "Hello SP9XYZ\r\nPassword:", "\r\nlogin: ", "password:\r\n"] {
            let srv = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let (mut c, mut r, mut w) = logged_in(&srv).await;
            w.write_all(question.as_bytes()).await.unwrap();
            assert_eq!(c.accepts(LONG).await, None, "{question:?}");
            c.cmds.send(ClusterCommand::Send("tajne".into())).unwrap();
            assert_eq!(read_line(&mut r).await, "tajne\r\n");
            w.write_all(b"\r\n").await.unwrap();
            assert_eq!(c.accepts(SOON).await, None, "{question:?}: sam koniec linii");
            w.write_all(b"Welcome\r\n").await.unwrap();
            assert!(c.accepts(SOON).await.is_some(), "{question:?}");
        }
    }

    /// Format z ostatniego spotu odczytu, w obu formatach w jednym połączeniu.
    #[tokio::test]
    async fn format_spotow() {
        let srv = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (mut c, _r, mut w) = logged_in(&srv).await;
        let text = "DX de SP5ABC:    14025.0  DL1ABC       CW up 1          1234Z\r\n";
        let cc11 = "CC11^14025.0^DL1ABC^18-Dec-2026^1234Z^CW^SP5ABC^230^269\r\n";
        // Pierwsza linia zaczyna się od pytania `login: `, więc spoty są od następnej.
        for (sent, expected) in [("\r\n".into(), None), (text.to_owned(), Some(SpotFormat::Text)), (format!("{text}{cc11}Hello\r\n"), Some(SpotFormat::Cc11)), ("CC11^14025.0^DL1ABC\r\n".into(), None)] {
            w.write_all(sent.as_bytes()).await.unwrap();
            let format = loop {
                if let ClusterEvent::Received { format, .. } = c.events.recv().await.unwrap() {
                    break format;
                }
            };
            assert_eq!(format, expected, "{sent}");
        }
    }

    /// JSON w sesji: przejście z tekstu w jednym odczycie, rekord w dwóch odczytach, układ od
    /// serwera i tekst zamiast rekordów w konsoli.
    #[tokio::test]
    async fn spoty_json() {
        async fn received(c: &mut Client) -> (Vec<String>, Vec<Spot>, Option<SpotFormat>) {
            loop {
                if let ClusterEvent::Received { lines, spots, format } = c.events.recv().await.unwrap() {
                    return (lines, spots, format);
                }
            }
        }
        let calls = |spots: &[Spot]| spots.iter().map(|s| s.dx_call.clone()).collect::<Vec<_>>();
        let srv = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (mut c, _r, mut w) = logged_in(&srv).await;
        w.write_all(b"\r\n").await.unwrap();
        received(&mut c).await;
        let spot = r#"["s",1,"1700000000000000000",14025.00,null,"20m","CW",null,18,"CQ",[],[],"RBN",null,false,false,null,null,["W1AW"],["K1ABC"]]"#;
        let shown = "DX de K1ABC:  14025.0  W1AW  CW 18 dB CQ  2213Z";
        w.write_all(format!("DX de SP5ABC: 14025.0 DL1ABC CW 1234Z\r\nJSON ON 1\r\n[\"hello\",1,{{}}]\n{spot}\n[\"text\",\"OK\"]\n").as_bytes()).await.unwrap();
        let (lines, spots, format) = received(&mut c).await;
        assert_eq!(lines, ["DX de SP5ABC: 14025.0 DL1ABC CW 1234Z", "JSON ON 1", shown, "OK"]);
        assert_eq!((calls(&spots), format), (vec!["DL1ABC".to_owned(), "W1AW".into()], Some(SpotFormat::Json)));

        let (head, tail) = spot.split_at(40);
        w.write_all(format!("{}\n", r#"["text","cz. 1"]"#).as_bytes()).await.unwrap();
        w.write_all(head.as_bytes()).await.unwrap();
        w.flush().await.unwrap();
        assert_eq!(received(&mut c).await.0, ["cz. 1"]);
        tokio::time::sleep(Duration::from_millis(20)).await;
        w.write_all(format!("{tail}\n").as_bytes()).await.unwrap();
        assert_eq!(calls(&received(&mut c).await.1), ["W1AW"]);

        // Układ ze zgłaszającym i DX zamienionymi miejscami obowiązuje do końca połączenia.
        let swapped = r#"["schema","s",3,["type","id","time","freq","obsFreq","band","mode","modeProv","report","comment","cwSpeeds","events","source","node","human","beacon","conf","confPct","de","dx"]]"#;
        w.write_all(format!("{swapped}\n{spot}\n").as_bytes()).await.unwrap();
        assert_eq!(calls(&received(&mut c).await.1), ["K1ABC"]);
        drop((_r, w));
        let (sock, _) = srv.accept().await.unwrap();
        let (_r, mut w) = sock.into_split();
        w.write_all(format!("{spot}\n").as_bytes()).await.unwrap();
        assert_eq!(calls(&received(&mut c).await.1), ["W1AW"], "nowe połączenie zaczyna od układu domyślnego");
    }

    #[test]
    fn podzial_polecen() {
        let of = |text: &str| ClusterServer { login_commands: text.into(), ..Default::default() }.commands();
        assert_eq!(ClusterServer::default().commands(), ["sh/dx 5"]);
        assert_eq!(of(" a b \\n\\n \\nc\r\nd\u{7}\\t"), ["a b", "c", r"d\t"], "dosłowny i prawdziwy koniec linii, puste części");
        assert!(of("").is_empty() && of(r"\n \n").is_empty());
    }

    /// „Serwer z wcześniejszych ustawień” i „Wyczyszczone pole”.
    #[test]
    fn polecenia_w_ustawieniach() {
        let old: ClusterSettings = ron::from_str(r#"(servers:[(id:1,name:"A",host:"a.example.org",port:7300)])"#).unwrap();
        assert_eq!((old.servers[0].login_commands.as_str(), old.servers[0].spot_format), ("sh/dx 5", FormatChoice::Cc11));
        assert!(ClusterSettings::default().servers.iter().all(|s| s.login_commands == LOGIN_COMMANDS));
        for (text, format) in ["", LOGIN_COMMANDS, r"set/ve7cc\nsh/dx 5"].into_iter().zip(FormatChoice::ALL) {
            let mut c = ClusterSettings::default();
            c.servers[0].login_commands = text.into();
            c.servers[0].spot_format = format;
            let saved: ClusterSettings = ron::from_str(&ron::to_string(&c).unwrap()).unwrap();
            assert_eq!((saved.servers[0].login_commands.as_str(), saved.servers[0].spot_format), (text, format));
        }
    }

    #[test]
    fn odmowa_polaczenia_bez_znaku() {
        let mut s = ClusterServer { host: "dxc.example.org".into(), ..Default::default() };
        assert_eq!(ClusterTarget::new(&s, None), Err(NoLoginCall));
        assert_eq!(ClusterTarget::new(&s, Some("  ")), Err(NoLoginCall));
        assert_eq!(ClusterTarget::new(&s, Some("sp9xyz")).unwrap().login, "SP9XYZ", "znak stacji profilu");
        s.login = "sp9abc".into();
        assert_eq!(ClusterTarget::new(&s, Some("SP9XYZ")).unwrap().login, "SP9ABC", "znak logowania serwera ma pierwszeństwo");
    }

    #[test]
    fn numery_serwerow() {
        let mut c = ClusterSettings::default();
        assert_eq!(c.servers.iter().map(|s| s.id).collect::<Vec<_>>(), [1, 2]);
        // Zapis sprzed numerów: wszystkie 0, a powtórzony numer też dostaje nowy.
        c.servers.push(ClusterServer { name: "A".into(), ..Default::default() });
        c.servers.push(ClusterServer { id: 2, name: "B".into(), ..Default::default() });
        c.assign_ids();
        assert_eq!(c.servers.iter().map(|s| s.id).collect::<Vec<_>>(), [1, 2, 3, 4]);
        let id = c.add("Nowy".into());
        assert_eq!(id, 5);
        c.servers.retain(|s| s.id != 2);
        assert_eq!(c.server(5).map(|s| s.name.as_str()), Some("Nowy"), "numer nie zmienia się po usunięciu innego serwera");
        assert_eq!(c.add("Drugi".into()), 6);
    }

    #[test]
    fn widocznosc_zrodel() {
        let mut c = ClusterSettings::default();
        let spot = |sources: Vec<SpotSource>| Spot {
            mode_source: Default::default(),
            outside: false,
            id: 0, time: 0, dx_call: "JA1ABC".into(), freq_hz: 14_075_250, band: Some("20M"), mode: Some("FT8"),
            spotter: "SP9XYZ".into(), comment: String::new(), sota_ref: None, info: Default::default(), sources,
        };
        let wsjtx = spot(vec![SpotSource::Wsjtx]);
        let both = spot(vec![SpotSource::Server(1), SpotSource::Wsjtx]);
        let tcp = spot(vec![SpotSource::Server(2)]);
        assert!(c.shows(&wsjtx));
        assert_eq!(c.source_names(&both), ["SOTA", "WSJT-X"]);
        c.show_wsjtx = false;
        assert!(!c.shows(&wsjtx), "spot tylko z WSJT-X znika");
        assert!(c.shows(&both) && c.shows(&tcp), "wiersz z widocznym serwerem zostaje");
        assert_eq!(c.source_names(&both), ["SOTA"], "z nazwami widocznych źródeł");
        let old: ClusterSettings = ron::from_str("(band_filter:All)").unwrap();
        assert!(old.show_wsjtx, "stary zapis: spoty WSJT-X widoczne");
    }

    #[test]
    fn filtr_pasm() {
        assert!(BandFilter::All.shows(None, ""));
        assert!(BandFilter::Current.shows(Some("20M"), "20m"));
        assert!(!BandFilter::Current.shows(Some("20M"), "40M"), "po przestrojeniu na 40M spoty z 20M znikają");
        assert!(!BandFilter::Current.shows(Some("20M"), ""));
        let f = BandFilter::Selected(["20M".to_owned(), "40M".to_owned()].into());
        assert!(f.shows(Some("40M"), "") && !f.shows(Some("15M"), "") && !f.shows(None, ""));
    }

    /// Powitania prawdziwych serwerów z listy domyślnej (odczytane 2026-12-18, bez logowania).
    #[test]
    fn zacheta_serwerow_domyslnych() {
        for banner in [
            &b"Welcome to the GM4LLD SOTA Cluster\r\nThis is version 10.0 built 24th November 2026\r\n\r\n\r\n\r\nSet your keepalive pings to no less than 5mins\r\n\r\nlogin: "[..],
            &b"This is GB7DJK located on a computer somewhere or other.\r\nPlease treat this as your own.\r\nHave fun.\r\nlogin: "[..],
        ] {
            let mut t = Telnet::default();
            let lines = t.feed(banner);
            assert!(!lines.iter().any(|l| is_login_prompt(l)));
            assert!(is_login_prompt(&t.pending()), "zachęta bez końca linii");
        }
    }

    #[test]
    fn bufor_konsoli() {
        let mut c = Console::default();
        for i in 0..520 {
            c.push(format!("linia {i}"));
        }
        assert_eq!(c.lines().len(), Console::MAX);
        assert_eq!(c.lines().next(), Some("linia 20"));
        assert_eq!(c.lines().last(), Some("linia 519"));
    }

    #[test]
    fn historie_konsoli() {
        let mut c = Consoles::default();
        c.connected(2);
        c.connected(1);
        assert_eq!(c.target(), Some(2), "pierwszy połączony serwer jest wybrany");
        c.push(2, "> sh/dx 5".into());
        c.push(1, "linia SOTA".into());
        assert_eq!(c.shown().collect::<Vec<_>>(), ["> sh/dx 5"]);
        c.select(1);
        assert_eq!(c.shown().collect::<Vec<_>>(), ["linia SOTA"], "wybór przełącza historię");
        for i in 0..520 {
            c.push(1, format!("linia {i}"));
        }
        assert_eq!(c.shown().count(), Console::MAX, "limit dla każdej historii osobno");
        c.select(2);
        assert_eq!(c.shown().collect::<Vec<_>>(), ["> sh/dx 5"], "szybki serwer nie wypycha historii innego");
        // Rozłączenie niczego tu nie zmienia: historia i wybór zostają (D3).
        c.connected(1);
        assert_eq!(c.target(), Some(2), "ponowne połączenie nie zmienia wyboru");
        c.remove(2);
        assert_eq!(c.ids().collect::<Vec<_>>(), [1], "usunięcie serwera usuwa historię");
        assert_eq!(c.target(), Some(1), "wybór przechodzi na pozostały serwer");
        c.remove(1);
        assert_eq!(c.target(), None);
        assert_eq!(c.shown().count(), 0);
    }

    #[test]
    fn dekoder_telnet() {
        let mut t = Telnet::default();
        // IAC rozdzielony między odczyty, IAC IAC to bajt 255, \r i znak dzwonka znikają.
        assert_eq!(t.feed(b"ab\xff"), Vec::<String>::new());
        assert_eq!(t.feed(b"\xfb\x03cd\x07\r\n"), ["abcd"]);
        assert_eq!(t.feed(b"x\xff\xff\n")[0], "x\u{fffd}", "bajt 255 poza UTF-8 zamieniony");
        assert_eq!(t.feed(b"login: "), Vec::<String>::new());
        assert!(is_login_prompt(&t.pending()));
        assert!(is_login_prompt("Please enter your CALLSIGN:"));
        assert!(!is_login_prompt("login: SP9XYZ"));
        // Latin-1 z polskiego serwera nie psuje linii.
        assert_eq!(t.feed(b"\n\xb3\xf3d\xbc\n"), ["login:", "\u{fffd}\u{fffd}d\u{fffd}"]);
    }
}
