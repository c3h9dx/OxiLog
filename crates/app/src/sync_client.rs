//! Klient udostępnionego logu (add-log-sync-network D7) i lista logów w sieci (D1).

use std::collections::BTreeMap;
use std::net::Ipv4Addr;
use std::time::Duration;

use iced::futures::{SinkExt, Stream};
use oxilog_core::QsoProfile;
use oxilog_core::sync::{LogSnapshot, ProfileDiff, ProfileQuestion};
use tokio::task::JoinSet;
use tokio::time::Instant;

use crate::mdns::Change;
use crate::sync_api::{self as api, Info, Problem, ProblemType};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
/// Najdłuższa przerwa bez nowych danych.
const READ_TIMEOUT: Duration = Duration::from_secs(30);
/// Najdłuższe sprawdzenie, czy log z listy nadal odpowiada.
const CHECK_TIMEOUT: Duration = Duration::from_secs(5);
/// Odstęp ponownego sprawdzania logów z listy (D1).
const RECHECK: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncError {
    /// Brak połączenia albo zerwane połączenie.
    Connection(String),
    /// Dane o innej budowie; wersja drugiego programu, gdy ją podał.
    Incompatible { theirs: Option<String>, detail: String },
    /// Log nie jest już udostępniony.
    LogClosed,
    /// Drugi program odrzucił dane albo zgłosił błąd.
    Rejected(String),
}

impl SyncError {
    /// Komunikat dla użytkownika.
    pub fn message(&self) -> String {
        match self {
            SyncError::Connection(e) => tr!("sync-error-connection", error = e.as_str()),
            SyncError::Incompatible { theirs, .. } => {
                let theirs = theirs.clone().unwrap_or_else(|| tr!("sync-version-unknown"));
                tr!("sync-error-version", ours = api::VERSION, theirs = theirs)
            }
            SyncError::LogClosed => tr!("sync-error-closed"),
            SyncError::Rejected(e) => tr!("sync-error-rejected", error = e.as_str()),
        }
    }
}

/// Opis do Dziennika, po angielsku.
impl std::fmt::Display for SyncError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncError::Connection(e) => write!(f, "connection failed: {e}"),
            SyncError::Incompatible { theirs, detail } => {
                write!(f, "incompatible data (this version {}, other version {}): {detail}", api::VERSION, theirs.as_deref().unwrap_or("unknown"))
            }
            SyncError::LogClosed => f.write_str("the log is no longer shared"),
            SyncError::Rejected(e) => write!(f, "rejected by the other program: {e}"),
        }
    }
}

/// Wynik wysyłki profili.
#[derive(Debug, Clone, PartialEq)]
pub enum Sent {
    Done { created: u64, already_present: u64 },
    NeedsApproval(Vec<ProfileQuestion>),
    Differ(Vec<ProfileDiff>),
}

/// Adres `host:port` z pola; `None`, gdy jest niepoprawny albo bez portu.
pub fn parse_address(text: &str) -> Option<String> {
    let text = text.trim();
    let text = text.strip_prefix("http://").unwrap_or(text).trim_end_matches('/');
    let (host, port) = text.rsplit_once(':')?;
    let port: u16 = port.parse().ok().filter(|p| *p > 0)?;
    let ok = !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    ok.then(|| format!("{host}:{port}"))
}

/// Klient tylko do sieci lokalnej: bez proxy i przekierowań, niezależny od „Pobieraj dane z internetu”.
fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(CONNECT_TIMEOUT)
        .read_timeout(READ_TIMEOUT)
        .build()
        .expect("klient HTTP sieci lokalnej")
}

/// Opis błędu połączenia z przyczyną systemową zamiast samego „error sending request”.
fn connection(e: reqwest::Error) -> SyncError {
    let e = e.without_url();
    let mut cause: &dyn std::error::Error = &e;
    while let Some(next) = cause.source() {
        cause = next;
    }
    SyncError::Connection(cause.to_string())
}

fn incompatible(e: api::FormatError) -> SyncError {
    SyncError::Incompatible { theirs: e.version, detail: e.detail }
}

/// Treść odpowiedzi `200` albo opis błędu.
async fn send(request: reqwest::RequestBuilder) -> Result<Result<Vec<u8>, Problem>, SyncError> {
    let response = request.send().await.map_err(connection)?;
    let status = response.status();
    let body = response.bytes().await.map_err(connection)?;
    if status.as_u16() == 200 {
        return Ok(Ok(body.to_vec()));
    }
    api::decode::<Problem>(&body).map(Err).map_err(incompatible)
}

fn rejected(p: Problem) -> SyncError {
    match p.problem_type() {
        Some(ProblemType::LogClosed) => SyncError::LogClosed,
        // Drugi program nie zna budowy naszych danych.
        Some(ProblemType::FormatMismatch) | None => SyncError::Incompatible { theirs: Some(p.version), detail: p.detail },
        Some(_) => SyncError::Rejected(p.detail),
    }
}

async fn fetch<T: serde::de::DeserializeOwned>(address: &str, path: &str) -> Result<T, SyncError> {
    let body = send(client().get(format!("http://{address}{path}"))).await?.map_err(rejected)?;
    api::decode(&body).map_err(incompatible)
}

pub async fn info(address: String) -> Result<Info, SyncError> {
    fetch(&address, "/v1/info").await
}

/// Cały log. Zwracany dopiero po odebraniu i sprawdzeniu całości.
pub async fn snapshot(address: String) -> Result<LogSnapshot, SyncError> {
    fetch::<api::Snapshot>(&address, "/v1/snapshot").await.map(Into::into)
}

/// Wysyła profile razem z pytaniami, na które zgodził się użytkownik.
pub async fn send_profiles(address: String, profiles: Vec<QsoProfile>, approved: Vec<ProfileQuestion>) -> Result<Sent, SyncError> {
    let body = api::encode(&api::SendProfiles {
        version: api::VERSION.into(),
        profiles: profiles.iter().map(Into::into).collect(),
        approved: approved.iter().map(Into::into).collect(),
    });
    let request = client().post(format!("http://{address}/v1/profiles")).header(reqwest::header::CONTENT_TYPE, "application/json").body(body);
    match send(request).await? {
        Ok(body) => {
            let api::ProfilesReceived { version: _, created, already_present } = api::decode(&body).map_err(incompatible)?;
            Ok(Sent::Done { created, already_present })
        }
        Err(p) => match p.problem_type() {
            Some(ProblemType::ApprovalRequired) => Ok(Sent::NeedsApproval(p.questions.into_iter().map(Into::into).collect())),
            Some(ProblemType::ProfilesDiffer) => Ok(Sent::Differ(p.profiles.into_iter().map(Into::into).collect())),
            _ => Err(rejected(p)),
        },
    }
}

// ---- Lista logów w sieci --------------------------------------------------

/// Log widoczny na liście.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundLog {
    pub address: String,
    pub station: String,
    pub log: String,
    /// Wersja drugiego programu, gdy jego danych nie da się odczytać; pusta, gdy jej nie podał.
    pub incompatible: Option<String>,
}

impl FoundLog {
    pub fn new(address: String, info: Info) -> Self {
        Self { address, station: info.station, log: info.log, incompatible: None }
    }
}

#[derive(Debug, Clone)]
pub enum BrowseEvent {
    /// Pełna lista logów, które odpowiedziały.
    Logs(Vec<FoundLog>),
    /// Wykrywanie nie działa.
    Failed(String),
}

/// Usługa ogłoszona w sieci.
#[derive(Debug)]
struct Peer {
    addrs: Vec<Ipv4Addr>,
    port: u16,
    log: Option<FoundLog>,
    checking: bool,
    next_check: Instant,
}

/// Usługi z mDNS i ostatnie wyniki ich sprawdzenia.
#[derive(Debug, Default)]
struct Peers {
    /// Końcówka nazwy instancji tej kopii programu: własny log nie trafia na listę.
    own: String,
    peers: BTreeMap<String, Peer>,
}

/// Sprawdzenie do wykonania: instancja, adresy i port.
type Check = (String, Vec<Ipv4Addr>, u16);

impl Peers {
    fn new(copy: &str) -> Self {
        Self { own: format!("-{copy}"), peers: BTreeMap::new() }
    }

    fn change(&mut self, change: Change, now: Instant) {
        match change {
            Change::Gone { instance } => {
                self.peers.remove(&instance);
            }
            Change::Found { instance, .. } if instance.ends_with(&self.own) => {}
            Change::Found { addrs, .. } if addrs.is_empty() => {}
            Change::Found { instance, addrs, port } => match self.peers.get_mut(&instance) {
                Some(p) if p.addrs == addrs && p.port == port => {}
                Some(p) => (p.addrs, p.port, p.next_check) = (addrs, port, now),
                None => {
                    self.peers.insert(instance, Peer { addrs, port, log: None, checking: false, next_check: now });
                }
            },
        }
    }

    /// Usługi do sprawdzenia teraz. Nieodpowiadająca zostaje i jest sprawdzana ponownie:
    /// zapora na drugim komputerze może dopiero czekać na zgodę użytkownika (D1).
    fn due(&mut self, now: Instant) -> Vec<Check> {
        self.peers
            .iter_mut()
            .filter(|(_, p)| !p.checking && p.next_check <= now)
            .map(|(name, p)| {
                (p.checking, p.next_check) = (true, now + RECHECK);
                (name.clone(), p.addrs.clone(), p.port)
            })
            .collect()
    }

    fn checked(&mut self, instance: &str, log: Option<FoundLog>) {
        if let Some(p) = self.peers.get_mut(instance) {
            (p.checking, p.log) = (false, log);
        }
    }

    fn next_check(&self) -> Option<Instant> {
        self.peers.values().filter(|p| !p.checking).map(|p| p.next_check).min()
    }

    fn logs(&self) -> Vec<FoundLog> {
        self.peers.values().filter_map(|p| p.log.clone()).collect()
    }
}

/// Pyta o log pod wszystkimi adresami naraz; wygrywa pierwszy, który odpowie. Odpowiedź musi
/// pochodzić od tej kopii programu, bo port mógł przejąć inny.
async fn check(instance: String, addrs: Vec<Ipv4Addr>, port: u16) -> (String, Option<FoundLog>) {
    let lan = addrs.iter().any(|a| !a.is_loopback());
    let mut tries = JoinSet::new();
    for ip in addrs.into_iter().filter(|a| !lan || !a.is_loopback()) {
        let address = format!("{ip}:{port}");
        tries.spawn(async move { (address.clone(), tokio::time::timeout(CHECK_TIMEOUT, info(address)).await) });
    }
    while let Some(result) = tries.join_next().await {
        let Ok((address, Ok(result))) = result else { continue };
        let log = match result {
            Ok(info) if info.copy == instance => FoundLog::new(address, info),
            Err(SyncError::Incompatible { theirs, .. }) => {
                let station = instance.rsplit_once('-').map_or(instance.as_str(), |(s, _)| s).to_owned();
                FoundLog { address, station, log: String::new(), incompatible: Some(theirs.unwrap_or_default()) }
            }
            _ => continue,
        };
        return (instance, Some(log));
    }
    (instance, None)
}

/// Logi w sieci, dopóki trwa subskrypcja (otwarte okno „Logi w sieci”).
pub fn browse(copy: &str) -> impl Stream<Item = BrowseEvent> + use<> {
    let mut peers = Peers::new(copy);
    iced::stream::channel(16, async move |mut out: iced::futures::channel::mpsc::Sender<BrowseEvent>| {
        let browser = match crate::mdns::browse(crate::sync_server::SERVICE) {
            Ok(b) => b,
            Err(e) => {
                let _ = out.send(BrowseEvent::Failed(e)).await;
                return;
            }
        };
        let mut checks = JoinSet::new();
        let mut shown = Vec::new();
        loop {
            for (instance, addrs, port) in peers.due(Instant::now()) {
                checks.spawn(check(instance, addrs, port));
            }
            let logs = peers.logs();
            if logs != shown {
                shown = logs.clone();
                if out.send(BrowseEvent::Logs(logs)).await.is_err() {
                    return;
                }
            }
            let wake = peers.next_check().unwrap_or_else(|| Instant::now() + RECHECK);
            tokio::select! {
                change = browser.next() => match change {
                    Some(change) => peers.change(change, Instant::now()),
                    None => {
                        let _ = out.send(BrowseEvent::Failed("the discovery service has stopped".into())).await;
                        return;
                    }
                },
                Some(done) = checks.join_next() => if let Ok((instance, log)) = done {
                    peers.checked(&instance, log);
                },
                () = tokio::time::sleep_until(wake) => {}
            }
        }
    })
}

#[cfg(test)]
#[path = "sync_client_tests.rs"]
mod tests;
