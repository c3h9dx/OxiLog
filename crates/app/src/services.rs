//! Wspólny szkielet serwisów internetowych z danymi użytkownika (add-online-services D1, D2).
//!
//! Serwisy (eQSL, Club Log, LoTW, callbooki) dodają kolejne zmiany: wariant [`ServiceId`],
//! sekcję Ustawień i protokół. Ten moduł daje im wspólne zasady: sprawdzenie przed każdym
//! połączeniem ([`guard`]), przejścia stanu po wyniku z wpisami Dziennika ([`on_result`]),
//! jedynego klienta HTTP ([`client`]) i adresy bez sekretów we wpisach ([`redact_url`]).
//! Funkcje stanu są czyste i dają się testować bez sieci, tak jak `online::attempt`.

// Do czasu pierwszego serwisu większość szkieletu używają tylko testy.
#![cfg_attr(not(test), allow(dead_code))]

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use oxilog_core::PendingUploads;
use oxilog_core::model::UploadService;
use oxilog_core::qsl::{ImportReport, QslSource};
use uuid::Uuid;

use crate::applog::Level;
use crate::state::Command;

/// Stan serwisu w tej kopii programu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ServiceState {
    /// Serwis wyłączony w Ustawieniach.
    #[default]
    Disabled,
    Ready,
    /// Trwa działanie; drugie działanie tego samego serwisu jest zablokowane.
    Busy,
    /// Serwis odrzucił dane logowania (chwila w sekundach od 1970-01-01 UTC). Stan trwały:
    /// czyści go tylko zmiana danych logowania albo przełącznika serwisu ([`settings_changed`]).
    AuthRejected { at: i64 },
}

/// Błąd działania serwisu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    /// Wyłączone „Łącz się z internetem”.
    Offline,
    /// Serwis wyłączony w Ustawieniach.
    Disabled,
    /// Trwa inne działanie tego serwisu.
    Busy,
    /// Dane logowania zostały wcześniej odrzucone i nie zmieniły się od tego czasu.
    AuthBlocked,
    /// Brak loginu albo hasła (także hasła, którego nie da się odszyfrować).
    NoCredentials,
    Network(String),
    Timeout,
    Server(u16),
    /// Serwis odrzucił dane logowania teraz.
    AuthRejected,
    Tls(String),
    Protocol(String),
    /// Serwis odmówił z powodu limitu zapytań; czas oczekiwania w sekundach, gdy go podał.
    RateLimited(Option<u64>),
    /// Brak albo błąd hasła klucza prywatnego certyfikatu (LoTW, add-lotw-sync).
    KeyPassword,
    /// Błąd podpisu w TQSL (LoTW), z opisem TQSL po angielsku.
    Signing(String),
}

impl ServiceError {
    /// Przyczyna dla operatora (pasek stanu i Dziennik), bez danych logowania.
    pub fn reason(&self) -> String {
        match self {
            ServiceError::Offline => tr!("service-offline"),
            ServiceError::Disabled => tr!("service-disabled"),
            ServiceError::Busy => tr!("service-busy"),
            ServiceError::AuthBlocked | ServiceError::AuthRejected => tr!("service-auth-rejected"),
            ServiceError::NoCredentials => tr!("service-no-credentials"),
            ServiceError::Network(e) => tr!("service-network", error = e.as_str()),
            ServiceError::Timeout => tr!("service-timeout"),
            ServiceError::Server(code) => tr!("service-server", code = *code as i64),
            ServiceError::Tls(e) => tr!("service-tls", error = e.as_str()),
            ServiceError::Protocol(e) => tr!("service-protocol", error = e.as_str()),
            ServiceError::RateLimited(Some(s)) => tr!("service-rate-limited", seconds = *s as i64),
            ServiceError::RateLimited(None) => tr!("service-rate-limited-later"),
            ServiceError::KeyPassword => tr!("service-key-password"),
            ServiceError::Signing(e) => tr!("service-signing", error = e.as_str()),
        }
    }
}

/// Przyczyna po angielsku do wpisów tylko do Dziennika (english-app-log D3), bez danych
/// logowania. Pasek stanu używa [`ServiceError::reason`].
impl std::fmt::Display for ServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServiceError::Offline => f.write_str("internet connections are disabled"),
            ServiceError::Disabled => f.write_str("the service is disabled"),
            ServiceError::Busy => f.write_str("another action of this service is in progress"),
            ServiceError::AuthBlocked => f.write_str("the login details were rejected earlier"),
            ServiceError::AuthRejected => f.write_str("the service rejected the login details"),
            ServiceError::NoCredentials => f.write_str("no login details"),
            ServiceError::Network(e) => write!(f, "network error: {e}"),
            ServiceError::Timeout => f.write_str("timeout"),
            ServiceError::Server(code) => write!(f, "server error {code}"),
            ServiceError::Tls(e) => write!(f, "TLS error: {e}"),
            ServiceError::Protocol(e) => write!(f, "unreadable response: {e}"),
            ServiceError::RateLimited(Some(s)) => write!(f, "rate limit reached; retry after {s} s"),
            ServiceError::RateLimited(None) => f.write_str("rate limit reached"),
            ServiceError::KeyPassword => f.write_str("the private key password is missing or wrong"),
            ServiceError::Signing(e) => write!(f, "TQSL signing failed: {e}"),
        }
    }
}

/// Ustawienia serwisu potrzebne do sprawdzenia przed połączeniem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceConfig {
    pub enabled: bool,
    /// Wszystkie dane logowania są wpisane i dają się odszyfrować.
    pub has_credentials: bool,
}

/// Sprawdzenie przed każdym połączeniem z serwisem: wyłącznik internetu, przełącznik serwisu,
/// działanie w toku, odrzucone dane logowania i wpisane hasło. Wyłączony internet ma
/// pierwszeństwo, żeby komunikat wskazywał wspólny wyłącznik.
pub fn guard(internet: bool, cfg: &ServiceConfig, state: ServiceState) -> Result<(), ServiceError> {
    if !internet {
        return Err(ServiceError::Offline);
    }
    if !cfg.enabled {
        return Err(ServiceError::Disabled);
    }
    match state {
        ServiceState::Busy => return Err(ServiceError::Busy),
        ServiceState::AuthRejected { .. } => return Err(ServiceError::AuthBlocked),
        ServiceState::Disabled | ServiceState::Ready => {}
    }
    if !cfg.has_credentials {
        return Err(ServiceError::NoCredentials);
    }
    Ok(())
}

/// Stan po zmianie danych logowania albo przełącznika serwisu: jedyne miejsce, które czyści
/// [`ServiceState::AuthRejected`].
pub fn settings_changed(state: ServiceState, enabled: bool) -> ServiceState {
    match (enabled, state) {
        (false, _) => ServiceState::Disabled,
        (true, ServiceState::Busy) => ServiceState::Busy,
        (true, _) => ServiceState::Ready,
    }
}

/// Działanie serwisu wywołane przez operatora.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Upload { qsos: usize },
    Download,
    /// Karty zamówione przez OQRS.
    Orders,
    Lookup { call: String },
}

/// Wynik udanego działania.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Uploaded { sent: usize, present: usize, rejected: usize, skipped: usize },
    Downloaded { records: usize, confirmed: u64 },
    Orders { orders: usize, marked: usize },
    Lookup { found: bool },
}

/// Wpis Dziennika przygotowany przez czystą funkcję; [`log`] dodaje go do Dziennika.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub level: Level,
    pub text: String,
}

impl LogEntry {
    pub fn new(level: Level, text: String) -> Self {
        Self { level, text }
    }
}

/// Dodaje wpisy do Dziennika programu (źródło `services`).
pub fn log(entries: &[LogEntry]) {
    for e in entries {
        crate::applog::add(e.level, "services", e.text.clone());
    }
}

/// Wpis INFO przed działaniem: nazwa serwisu, rodzaj działania i liczba QSO.
pub fn start_entry(service: ServiceId, action: &Action) -> LogEntry {
    let name = service.name();
    let text = match action {
        Action::Upload { qsos } => format!("{name}: uploading {qsos} QSO(s)"),
        Action::Download => format!("{name}: downloading confirmations"),
        Action::Orders => format!("{name}: downloading OQRS orders"),
        Action::Lookup { call } => format!("{name}: looking up {call}"),
    };
    LogEntry::new(Level::Info, text)
}

/// Wpis DEBUG z zapytaniem: metoda i adres bez parametrów z sekretami.
pub fn request_entry(service: ServiceId, method: &str, url: &str) -> LogEntry {
    LogEntry::new(Level::Debug, format!("{}: {method} {}", service.name(), redact_url(url)))
}

/// Wynik działania: nowy stan, wpisy Dziennika i komunikat na pasek stanu (tekst, błąd).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Done {
    pub state: ServiceState,
    pub entries: Vec<LogEntry>,
    pub status: (String, bool),
}

/// Przejście stanu po wyniku działania. Odrzucone dane logowania dają trwały stan
/// [`ServiceState::AuthRejected`]; pozostałe błędy zostawiają serwis gotowy (bez automatycznego
/// ponawiania: każde działanie wywołuje operator). Błędy trafiają na pasek stanu i do
/// Dziennika jako ERROR, nigdy do okna z komunikatem.
pub fn on_result(service: ServiceId, result: &Result<Outcome, ServiceError>, now: i64) -> Done {
    let name = service.name();
    match result {
        Ok(outcome) => {
            let text = match outcome {
                Outcome::Uploaded { sent, present, rejected, skipped } => tr!(
                    "service-upload-done",
                    service = name,
                    sent = *sent as i64,
                    present = *present as i64,
                    rejected = *rejected as i64,
                    skipped = *skipped as i64
                ),
                Outcome::Downloaded { records, confirmed } => {
                    tr!("service-download-done", service = name, records = *records as i64, confirmed = *confirmed as i64)
                }
                Outcome::Orders { orders, marked } => {
                    tr!("service-orders-done", service = name, orders = *orders as i64, marked = *marked as i64)
                }
                Outcome::Lookup { found } => tr!(if *found { "service-lookup-found" } else { "service-lookup-missing" }, service = name),
            };
            Done { state: ServiceState::Ready, entries: vec![LogEntry::new(Level::Info, text.clone())], status: (text, false) }
        }
        Err(e) => {
            let state = if *e == ServiceError::AuthRejected { ServiceState::AuthRejected { at: now } } else { ServiceState::Ready };
            let text = tr!("service-failed", service = name, reason = e.reason());
            Done { state, entries: vec![LogEntry::new(Level::Error, text.clone())], status: (text, true) }
        }
    }
}

/// Limit czasu zapytania do serwisu (D2).
pub const TIMEOUT: Duration = Duration::from_secs(30);

/// `User-Agent` zapytań serwisów: nazwa i wersja programu, bez danych użytkownika.
pub fn user_agent() -> String {
    format!("OxiLog/{}", env!("CARGO_PKG_VERSION"))
}

/// Jedyny klient HTTP serwisów: tylko HTTPS z domyślnym sprawdzaniem certyfikatów, limit czasu
/// i `User-Agent` z nazwą i wersją programu, bez danych użytkownika.
pub fn client() -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder()
        .https_only(true)
        .timeout(TIMEOUT)
        .user_agent(user_agent())
        .build()
}

/// Błąd `reqwest` jako błąd serwisu (bez adresu: może zawierać parametry z sekretami).
pub fn from_reqwest(e: reqwest::Error) -> ServiceError {
    if e.is_timeout() {
        return ServiceError::Timeout;
    }
    if let Some(status) = e.status() {
        return match status.as_u16() {
            401 | 403 => ServiceError::AuthRejected,
            code => ServiceError::Server(code),
        };
    }
    let text = e.without_url().to_string();
    if text.to_ascii_lowercase().contains("certificate") || text.contains("tls") || text.contains("TLS") {
        ServiceError::Tls(text)
    } else {
        ServiceError::Network(text)
    }
}

/// Nazwy parametrów zapytania z sekretami (porównanie bez wielkości liter).
const SECRET_PARAMS: &[&str] =
    &["password", "pass", "passwd", "pwd", "p", "api", "apikey", "api_key", "key", "token", "session", "s", "id", "secret", "auth"];

/// Adres do wpisów Dziennika: wartości parametrów z sekretami zastąpione `***`. Adres, którego
/// nie da się odczytać, traci całe zapytanie.
pub fn redact_url(url: &str) -> String {
    let Ok(mut parsed) = reqwest::Url::parse(url) else {
        return url.split(['?', '#']).next().unwrap_or_default().to_owned();
    };
    let _ = parsed.set_password(None);
    if parsed.query().is_none() {
        return parsed.to_string();
    }
    let pairs: Vec<(String, String)> = parsed
        .query_pairs()
        .map(|(k, v)| {
            let secret = SECRET_PARAMS.iter().any(|p| k.eq_ignore_ascii_case(p));
            (k.into_owned(), if secret { "***".to_owned() } else { v.into_owned() })
        })
        .collect();
    parsed.query_pairs_mut().clear().extend_pairs(pairs);
    parsed.to_string()
}

/// Przyszły wynik działania serwisu (protokół działa w zadaniu iced, poza wątkiem UI).
pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;

/// QSO przekazywane protokołowi serwisu: pełny rekord z wartościami efektywnymi.
pub type QsoForUpload = oxilog_core::Qso;

/// Wynik serwisu dla jednego QSO.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QsoResult {
    Accepted,
    /// Serwis już ma to QSO.
    Present,
    /// Przyczyna podana przez serwis.
    Rejected(String),
    /// Brak pasującego profilu stacji w serwisie dla tej kombinacji danych stacji (opis
    /// kombinacji); raport grupuje takie QSO z liczbą (add-lotw-sync D8).
    Unmatched(String),
}

/// Odpowiedź serwisu na wysyłkę: wynik dla każdego QSO.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UploadOutcome {
    pub results: Vec<(Uuid, QsoResult)>,
    /// Wysyłka przerwana tym błędem po części QSO (add-clublog-upload D4): wyniki w `results`
    /// są ważne, a QSO bez wyniku nie zostały wysłane.
    pub interrupted: Option<ServiceError>,
}

/// Protokół wysyłki QSO; dostarczają go zmiany poszczególnych serwisów (D8).
pub trait Uploader: Send + Sync {
    fn upload(&self, qsos: Vec<QsoForUpload>) -> BoxFuture<Result<UploadOutcome, ServiceError>>;
}

/// Protokół pobierania potwierdzeń w ADIF (D8).
pub trait ConfirmationSource: Send + Sync {
    /// Rodzaj potwierdzeń (zasady dopasowania jak przy imporcie z pliku).
    fn source(&self) -> QslSource;
    /// Potwierdzenia otrzymane od `since` (`YYYYMMDD`, data ostatniego udanego pobrania);
    /// `None` przy pierwszym pobraniu: wszystkie.
    fn download(&self, since: Option<String>) -> BoxFuture<Result<Vec<u8>, ServiceError>>;
}

/// Konto serwisu w tej kopii programu: ustawienia, znak stacji i protokoły.
#[derive(Clone)]
pub struct Account {
    pub config: ServiceConfig,
    /// Znak stacji konta (dla serwisów przyjmujących QSO); `None`: QSO wszystkich znaków stacji,
    /// każde do logu swojego znaku (Club Log, add-clublog-upload D8).
    pub station_call: Option<String>,
    pub upload: Option<(UploadService, Arc<dyn Uploader>)>,
    pub confirmations: Option<Arc<dyn ConfirmationSource>>,
}

/// QSO odrzucone przez serwis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejected {
    pub call: String,
    /// `RRRR-MM-DD GG:MM` UTC.
    pub time: String,
    pub reason: String,
}

/// Raport wysyłki (spec „Raport wysyłki”).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UploadReport {
    pub sent: usize,
    pub present: usize,
    pub rejected: Vec<Rejected>,
    /// Pominięte z powodu innego znaku stacji.
    pub skipped: usize,
    /// Pominięte, bo QSO nie ma znaku stacji (add-clublog-upload D8).
    pub no_station: usize,
    /// Niewysłane, bo wysyłka została przerwana (add-clublog-upload D4).
    pub not_sent: usize,
    /// Kombinacje danych stacji bez pasującego profilu w serwisie, z liczbą QSO.
    pub unmatched: BTreeMap<String, usize>,
}

impl UploadReport {
    pub fn outcome(&self) -> Outcome {
        Outcome::Uploaded { sent: self.sent, present: self.present, rejected: self.rejected_count(), skipped: self.skipped }
    }

    /// Odrzucone z przyczyną i bez pasującego profilu stacji.
    pub fn rejected_count(&self) -> usize {
        self.rejected.len() + self.unmatched.values().sum::<usize>()
    }

    /// Wiersze okna raportu.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![
            tr!("report-upload-sent", count = self.sent),
            tr!("report-upload-present", count = self.present),
            tr!("report-upload-rejected", count = self.rejected_count()),
        ];
        lines.extend(self.rejected.iter().map(|r| format!("  {} {} UTC: {}", r.call, r.time, r.reason)));
        if !self.unmatched.is_empty() {
            lines.push(tr!("report-upload-unmatched"));
            lines.extend(self.unmatched.iter().map(|(c, n)| tr!("report-upload-unmatched-item", combination = c.clone(), count = *n)));
        }
        lines.push(tr!("report-upload-skipped", count = self.skipped));
        if self.no_station > 0 {
            lines.push(tr!("report-upload-no-station", count = self.no_station));
        }
        if self.not_sent > 0 {
            lines.push(tr!("report-upload-not-sent", count = self.not_sent));
        }
        lines
    }

    /// Wpisy WARN dla odrzuconych QSO (spec „Wpisy wysyłki i pobierania w Dzienniku”).
    /// Dla QSO bez pasującego profilu jeden wpis na kombinację danych stacji (add-lotw-sync D8).
    pub fn warnings(&self, service: ServiceId) -> Vec<LogEntry> {
        let rejected = self.rejected.iter().map(|r| {
            LogEntry::new(Level::Warn, format!("{}: rejected QSO with {} at {} UTC: {}", service.name(), r.call, r.time, r.reason))
        });
        let unmatched = self.unmatched.iter().map(|(c, n)| {
            LogEntry::new(Level::Warn, format!("{}: no station location for {c}: {n} QSO(s) not uploaded", service.name()))
        });
        rejected.chain(unmatched).collect()
    }
}

/// Czas QSO do raportu i wpisów: `RRRR-MM-DD GG:MM`.
fn qso_time(q: &QsoForUpload) -> String {
    q.qso_time.get(..16).unwrap_or(&q.qso_time).replace('T', " ")
}

/// Raport wysyłki i QSO do oznaczenia jako „wysłane” (przyjęte i już obecne). QSO bez
/// wyniku w odpowiedzi serwisu zachowuje stan i jest liczone jako odrzucone.
pub fn upload_report(pending: &PendingUploads, outcome: &UploadOutcome) -> (UploadReport, Vec<Uuid>) {
    let results: BTreeMap<Uuid, &QsoResult> = outcome.results.iter().map(|(id, r)| (*id, r)).collect();
    let mut report = UploadReport { skipped: pending.other_station, no_station: pending.no_station, ..Default::default() };
    let mut uploaded = Vec::new();
    for q in &pending.qsos {
        match results.get(&q.id) {
            Some(QsoResult::Accepted) => {
                report.sent += 1;
                uploaded.push(q.id);
            }
            Some(QsoResult::Present) => {
                report.present += 1;
                uploaded.push(q.id);
            }
            Some(QsoResult::Rejected(reason)) => {
                report.rejected.push(Rejected { call: q.call.clone(), time: qso_time(q), reason: reason.clone() })
            }
            Some(QsoResult::Unmatched(combination)) => *report.unmatched.entry(combination.clone()).or_default() += 1,
            None if outcome.interrupted.is_some() => report.not_sent += 1,
            None => report.rejected.push(Rejected { call: q.call.clone(), time: qso_time(q), reason: tr!("service-no-result") }),
        }
    }
    (report, uploaded)
}

/// Wynik pobrania potwierdzeń do wpisu i paska stanu.
pub fn download_outcome(r: &ImportReport) -> Outcome {
    Outcome::Downloaded { records: r.records, confirmed: r.confirmed as u64 }
}

/// Wpisy WARN o wartościach QSO zastąpionych danymi z LoTW (add-lotw-qso-details D3) i o
/// lokatorach QSO, których LoTW nie potwierdza (add-vucc-award D5), po angielsku i tylko do
/// Dziennika, przy pobraniu i przy imporcie z pliku.
pub fn confirmation_warnings(r: &ImportReport) -> Vec<LogEntry> {
    let overwritten = r.overwritten.iter().map(|o| format!("LoTW: {} {} UTC: {} {} -> {}", o.call, o.time, o.field, o.old, o.new));
    let grids = r.grid_mismatches.iter().map(|g| format!("LoTW: {} {} UTC: grid {} in the log, {} in LoTW", g.call, g.time, g.log, g.lotw));
    overwritten.chain(grids).map(|text| LogEntry::new(Level::Warn, text)).collect()
}

/// Wynik kroku działania serwisu z kolejki rdzenia, obsługiwany w `App`.
#[derive(Debug, Clone)]
pub enum ServiceEvent {
    Pending(ServiceId, PendingUploads),
    LastDownload(ServiceId, Option<String>),
    Downloaded(ServiceId, ImportReport),
    /// Oznaczone karty zamówione przez OQRS w Club Log.
    Orders(oxilog_core::qsl::CardOrderReport),
    /// Błąd rdzenia (opis dla operatora).
    Failed(ServiceId, String),
}

/// Stan serwisów w tej kopii programu i działania w toku.
#[derive(Default)]
pub struct Runtime {
    pub states: BTreeMap<ServiceId, ServiceState>,
    /// QSO wysyłane teraz, do raportu po odpowiedzi serwisu.
    pub uploading: BTreeMap<ServiceId, PendingUploads>,
    /// Pobrane zamówienia OQRS w trakcie zapisu, do raportu; bez rekordów.
    pub orders: crate::clublog::Orders,
}

impl Runtime {
    pub fn state(&self, id: ServiceId, cfg: &ServiceConfig) -> ServiceState {
        match self.states.get(&id).copied() {
            Some(s) => s,
            None if cfg.enabled => ServiceState::Ready,
            None => ServiceState::Disabled,
        }
    }

    pub fn set(&mut self, id: ServiceId, state: ServiceState) {
        self.states.insert(id, state);
    }
}

const UPLOAD_KEY: &str = "menu-service-upload";
const DOWNLOAD_KEY: &str = "menu-service-download";
const ORDERS_KEY: &str = "menu-service-orders";

/// Polecenie serwisu w menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuCommand {
    pub service: ServiceId,
    pub label: String,
    pub command: Command,
    pub enabled: bool,
}

/// Polecenia serwisów w menu: zawsze te same i w tej samej kolejności, także przy wyłączonym
/// serwisie; stan programu zmienia tylko dostępność (spec „Polecenia serwisów w menu”).
pub fn menu_commands(accounts: &[(ServiceId, Account)], runtime: &Runtime, has_log: bool) -> Vec<MenuCommand> {
    let mut out = Vec::new();
    for service in ServiceId::MENU {
        let account = accounts.iter().find(|(id, _)| *id == service).map(|(_, a)| a);
        // Brak danych logowania też blokuje polecenie (spec club-log „Brak tokenu”).
        let ready = has_log
            && account.is_some_and(|a| a.config.enabled && a.config.has_credentials && runtime.state(service, &a.config) != ServiceState::Busy);
        for (command, key) in service.menu_items() {
            let possible = account.is_some_and(|a| match command {
                Command::ServiceDownload(_) => a.confirmations.is_some(),
                _ => a.upload.is_some(),
            });
            out.push(MenuCommand { service, label: tr!(key, service = service.name()), command: *command, enabled: ready && possible });
        }
    }
    out
}

/// Serwis internetowy. Kolejne zmiany dodają warianty (eQSL, Club Log, LoTW, QRZ.com, HamQTH).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ServiceId {
    /// Callbook QRZ.com XML (add-callbook-lookup).
    Qrz,
    /// Callbook HamQTH XML (add-callbook-lookup).
    HamQth,
    /// Wysyłka QSO do Club Log (add-clublog-upload).
    ClubLog,
    /// Wysyłka QSO i pobieranie potwierdzeń eQSL (add-eqsl-sync).
    Eqsl,
    /// Podpis przez TQSL, wysyłka QSO i raport potwierdzeń LoTW (add-lotw-sync).
    Lotw,
    /// Atrapa serwisu do testów szkieletu.
    #[cfg(test)]
    Test,
}

impl ServiceId {
    /// Wszystkie serwisy.
    pub const ALL: &'static [ServiceId] = &[
        ServiceId::Qrz,
        ServiceId::HamQth,
        ServiceId::ClubLog,
        ServiceId::Eqsl,
        ServiceId::Lotw,
        #[cfg(test)]
        ServiceId::Test,
    ];

    /// Serwisy z poleceniami w menu: LoTW i eQSL w menu QSL, Club Log w menu Synchronizacja.
    pub const MENU: [ServiceId; 3] = [ServiceId::Lotw, ServiceId::Eqsl, ServiceId::ClubLog];

    /// Polecenia serwisu w menu z kluczami nazw.
    pub fn menu_items(self) -> &'static [(Command, &'static str)] {
        match self {
            ServiceId::Lotw => {
                &[(Command::ServiceUpload(ServiceId::Lotw), UPLOAD_KEY), (Command::ServiceDownload(ServiceId::Lotw), DOWNLOAD_KEY)]
            }
            ServiceId::Eqsl => {
                &[(Command::ServiceUpload(ServiceId::Eqsl), UPLOAD_KEY), (Command::ServiceDownload(ServiceId::Eqsl), DOWNLOAD_KEY)]
            }
            ServiceId::ClubLog => &[(Command::ServiceUpload(ServiceId::ClubLog), UPLOAD_KEY), (Command::ClubLogOrders, ORDERS_KEY)],
            _ => &[],
        }
    }

    /// Nazwa serwisu dla operatora (wpisy Dziennika, menu, raporty).
    pub fn name(self) -> &'static str {
        match self {
            ServiceId::Qrz => "QRZ.com",
            ServiceId::HamQth => "HamQTH",
            ServiceId::ClubLog => "Club Log",
            ServiceId::Eqsl => "eQSL",
            ServiceId::Lotw => "LoTW",
            #[cfg(test)]
            ServiceId::Test => "Serwis testowy",
        }
    }

    /// Klucz serwisu w tabeli `service_sync` logu.
    pub fn key(self) -> &'static str {
        match self {
            ServiceId::Qrz => "qrz",
            ServiceId::HamQth => "hamqth",
            ServiceId::ClubLog => "clublog",
            ServiceId::Eqsl => "eqsl",
            ServiceId::Lotw => "lotw",
            #[cfg(test)]
            ServiceId::Test => "test",
        }
    }

    pub fn from_key(key: &str) -> Option<ServiceId> {
        Self::ALL.iter().copied().find(|s| s.key() == key)
    }

    /// Konto serwisu z ustawień programu.
    /// Dane logowania serwisu w ustawieniach; `None` dla serwisu bez nich.
    pub fn login(self, settings: &crate::settings::Settings) -> Option<&crate::settings::ServiceLogin> {
        match self {
            ServiceId::Qrz => Some(&settings.services.qrz),
            ServiceId::HamQth => Some(&settings.services.hamqth),
            ServiceId::Eqsl => Some(&settings.services.eqsl.login),
            ServiceId::Lotw => Some(&settings.services.lotw.login),
            ServiceId::ClubLog => None,
            #[cfg(test)]
            ServiceId::Test => None,
        }
    }

    pub fn login_mut(self, settings: &mut crate::settings::Settings) -> Option<&mut crate::settings::ServiceLogin> {
        match self {
            ServiceId::Qrz => Some(&mut settings.services.qrz),
            ServiceId::HamQth => Some(&mut settings.services.hamqth),
            ServiceId::Eqsl => Some(&mut settings.services.eqsl.login),
            ServiceId::Lotw => Some(&mut settings.services.lotw.login),
            ServiceId::ClubLog => None,
            #[cfg(test)]
            ServiceId::Test => None,
        }
    }

    /// Czy serwis jest callbookiem (sprawdzanie znaku w New QSO).
    pub fn is_callbook(self) -> bool {
        matches!(self, ServiceId::Qrz | ServiceId::HamQth)
    }

    pub fn account(self, settings: &crate::settings::Settings) -> Account {
        self.account_with(settings, None)
    }

    /// Konto serwisu z ustawień i ostatniego sprawdzenia TQSL (LoTW).
    pub fn account_with(self, settings: &crate::settings::Settings, tqsl: Option<&crate::lotw::TqslProbe>) -> Account {
        match self {
            ServiceId::Qrz | ServiceId::HamQth => {
                let login = self.login(settings).expect("callbook ma dane logowania");
                Account {
                    config: ServiceConfig { enabled: login.enabled, has_credentials: login.has_credentials() },
                    station_call: None,
                    upload: None,
                    confirmations: None,
                }
            }
            ServiceId::ClubLog => {
                let c = &settings.services.clublog;
                Account {
                    config: ServiceConfig { enabled: c.enabled, has_credentials: c.has_token() },
                    station_call: None,
                    upload: Some((UploadService::ClubLog, Arc::new(crate::clublog::ClubLogUploader::new(c)))),
                    confirmations: None,
                }
            }
            ServiceId::Eqsl => {
                let e = &settings.services.eqsl;
                let station = e.station_call();
                Account {
                    config: ServiceConfig { enabled: e.login.enabled, has_credentials: e.login.has_credentials() },
                    station_call: (!station.is_empty()).then_some(station),
                    upload: Some((UploadService::Eqsl, Arc::new(crate::eqsl::EqslUploader::new(e)))),
                    confirmations: Some(Arc::new(crate::eqsl::EqslInbox::new(e))),
                }
            }
            ServiceId::Lotw => {
                let l = &settings.services.lotw;
                Account {
                    config: ServiceConfig { enabled: l.login.enabled, has_credentials: l.login.has_credentials() },
                    // QSO wszystkich znaków stacji; lokalizację dobiera wysyłka (add-lotw-sync D8).
                    station_call: None,
                    // Wysyłka tylko z TQSL i lokalizacją z ważnym certyfikatem (spec „Zainstalowany
                    // TQSL”, „Brak certyfikatu albo lokalizacji”).
                    upload: tqsl.and_then(|p| Some((p.ready()?, &p.locations))).map(|(t, locations)| {
                        (UploadService::Lotw, Arc::new(crate::lotw::LotwUploader::new(t, locations, l)) as Arc<dyn Uploader>)
                    }),
                    // Raport potwierdzeń nie wymaga TQSL.
                    confirmations: Some(Arc::new(crate::lotw::LotwReport::new(l))),
                }
            }
            #[cfg(test)]
            ServiceId::Test => test_service::account(),
        }
    }
}

/// Konta wszystkich serwisów z ustawień.
pub fn accounts(settings: &crate::settings::Settings, tqsl: Option<&crate::lotw::TqslProbe>) -> Vec<(ServiceId, Account)> {
    ServiceId::ALL.iter().map(|id| (*id, id.account_with(settings, tqsl))).collect()
}

/// Atrapa serwisu do testów: konto i odpowiedzi ustawiane przez test (w wątku testu).
#[cfg(test)]
pub mod test_service {
    use std::cell::RefCell;
    use std::sync::{Arc, Mutex};

    use super::*;

    /// Odpowiedzi atrapy i zapis zapytań.
    #[derive(Default)]
    pub struct Fake {
        pub upload: Mutex<Option<Result<UploadOutcome, ServiceError>>>,
        pub download: Mutex<Option<Result<Vec<u8>, ServiceError>>>,
        /// QSO z każdego wywołania wysyłki.
        pub uploaded: Mutex<Vec<Vec<Uuid>>>,
        /// `since` z każdego wywołania pobierania.
        pub since: Mutex<Vec<Option<String>>>,
    }

    impl Uploader for Fake {
        fn upload(&self, qsos: Vec<QsoForUpload>) -> BoxFuture<Result<UploadOutcome, ServiceError>> {
            self.uploaded.lock().unwrap().push(qsos.iter().map(|q| q.id).collect());
            let r = self.upload.lock().unwrap().clone().unwrap_or(Ok(UploadOutcome::default()));
            Box::pin(async move { r })
        }
    }

    impl ConfirmationSource for Fake {
        fn source(&self) -> QslSource {
            QslSource::Eqsl
        }
        fn download(&self, since: Option<String>) -> BoxFuture<Result<Vec<u8>, ServiceError>> {
            self.since.lock().unwrap().push(since);
            let r = self.download.lock().unwrap().clone().unwrap_or(Ok(b"<EOH>".to_vec()));
            Box::pin(async move { r })
        }
    }

    thread_local! {
        static FAKE: RefCell<Option<(ServiceConfig, String, Arc<Fake>)>> = const { RefCell::new(None) };
    }

    /// Włącza atrapę w tym wątku z kontem o podanym znaku stacji.
    pub fn install(station_call: &str) -> Arc<Fake> {
        let fake = Arc::new(Fake::default());
        let cfg = ServiceConfig { enabled: true, has_credentials: true };
        FAKE.with(|f| *f.borrow_mut() = Some((cfg, station_call.to_owned(), fake.clone())));
        fake
    }

    pub fn account() -> Account {
        FAKE.with(|f| match f.borrow().as_ref() {
            Some((config, call, fake)) => Account {
                config: *config,
                station_call: Some(call.clone()),
                upload: Some((UploadService::Eqsl, fake.clone() as Arc<dyn Uploader>)),
                confirmations: Some(fake.clone() as Arc<dyn ConfirmationSource>),
            },
            None => Account {
                config: ServiceConfig { enabled: false, has_credentials: false },
                station_call: None,
                upload: None,
                confirmations: None,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// accept-dxcc-zero D4: zastąpienie kraju zerem i zera krajem ma wpis WARN.
    #[test]
    fn wpisy_o_dxcc_zero_z_lotw() {
        let o = |call: &str, old, new| oxilog_core::qsl::Overwrite { call: call.into(), time: "2026-02-15 09:14".into(), field: "DXCC", old, new };
        let r = ImportReport { overwritten: vec![o("SP9ABC/MM", 269, 0), o("EA5HRT/P", 0, 281)], ..Default::default() };
        let expected = ["LoTW: SP9ABC/MM 2026-02-15 09:14 UTC: DXCC 269 -> 0", "LoTW: EA5HRT/P 2026-02-15 09:14 UTC: DXCC 0 -> 281"];
        assert_eq!(confirmation_warnings(&r), expected.map(|t| LogEntry::new(Level::Warn, t.to_owned())));
    }

    /// english-app-log 1.1 (design D3): przyczyna do Dziennika po angielsku przy polskim
    /// interfejsie, bez danych logowania.
    #[test]
    fn przyczyna_bledu_po_angielsku() {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let cases = [
            (ServiceError::Offline, "internet connections are disabled"),
            (ServiceError::Disabled, "the service is disabled"),
            (ServiceError::Busy, "another action of this service is in progress"),
            (ServiceError::AuthBlocked, "the login details were rejected earlier"),
            (ServiceError::AuthRejected, "the service rejected the login details"),
            (ServiceError::NoCredentials, "no login details"),
            (ServiceError::Network("dns error".into()), "network error: dns error"),
            (ServiceError::Timeout, "timeout"),
            (ServiceError::Server(503), "server error 503"),
            (ServiceError::Tls("bad certificate".into()), "TLS error: bad certificate"),
            (ServiceError::Protocol("no <Session>".into()), "unreadable response: no <Session>"),
            (ServiceError::RateLimited(Some(300)), "rate limit reached; retry after 300 s"),
            (ServiceError::RateLimited(None), "rate limit reached"),
            (ServiceError::KeyPassword, "the private key password is missing or wrong"),
            (ServiceError::Signing("TQSL error 29".into()), "TQSL signing failed: TQSL error 29"),
        ];
        for (e, text) in cases {
            assert_eq!(e.to_string(), text);
            assert_ne!(e.to_string(), e.reason(), "pasek stanu zostaje przetłumaczony");
        }
    }

    /// add-clublog-upload 2.4 (design D8): raport podaje QSO pominięte bez znaku stacji,
    /// tylko gdy takie są.
    #[test]
    fn raport_qso_bez_znaku_stacji() {
        let pending = PendingUploads { qsos: Vec::new(), other_station: 0, no_station: 2 };
        let (report, _) = upload_report(&pending, &UploadOutcome::default());
        let lines = report.lines();
        assert_eq!(lines.last().map(String::as_str), Some(tr!("report-upload-no-station", count = 2).as_str()), "{lines:?}");
        let (report, _) = upload_report(&PendingUploads::default(), &UploadOutcome::default());
        assert_eq!(report.lines().len(), lines.len() - 1);
    }

    const ON: ServiceConfig = ServiceConfig { enabled: true, has_credentials: true };

    #[test]
    fn serwis_i_internet_wylaczone() {
        let off = ServiceConfig { enabled: false, has_credentials: true };
        assert_eq!(guard(false, &off, ServiceState::Disabled), Err(ServiceError::Offline), "komunikat o wyłączonym internecie");
        assert_eq!(guard(false, &ON, ServiceState::Ready), Err(ServiceError::Offline));
        assert_eq!(guard(true, &off, ServiceState::Disabled), Err(ServiceError::Disabled));
        assert_eq!(guard(true, &ON, ServiceState::Ready), Ok(()));
        let no_password = ServiceConfig { enabled: true, has_credentials: false };
        assert_eq!(guard(true, &no_password, ServiceState::Ready), Err(ServiceError::NoCredentials));
        assert!(ServiceError::Offline.reason().to_lowercase().contains("internet"));
    }

    #[test]
    fn odrzucone_logowanie_jest_trwale() {
        let done = on_result(ServiceId::Test, &Err(ServiceError::AuthRejected), 1000);
        assert_eq!(done.state, ServiceState::AuthRejected { at: 1000 });
        assert_eq!(done.entries.len(), 1);
        assert_eq!(done.entries[0].level, Level::Error);
        assert!(done.entries[0].text.contains("Serwis testowy"));
        assert!(done.status.1, "błąd na pasku stanu");
        // Bez zmiany danych logowania kolejne działanie jest blokowane.
        assert_eq!(guard(true, &ON, done.state), Err(ServiceError::AuthBlocked));
        assert_eq!(guard(true, &ON, done.state), Err(ServiceError::AuthBlocked));
        // Zmiana danych logowania albo przełącznika czyści stan.
        assert_eq!(settings_changed(done.state, true), ServiceState::Ready);
        assert_eq!(settings_changed(done.state, false), ServiceState::Disabled);
        assert_eq!(guard(true, &ON, settings_changed(done.state, true)), Ok(()));
    }

    #[test]
    fn dzialanie_w_toku_blokuje_drugie() {
        assert_eq!(guard(true, &ON, ServiceState::Busy), Err(ServiceError::Busy));
        assert_eq!(settings_changed(ServiceState::Busy, true), ServiceState::Busy, "zapis ustawień nie przerywa działania");
    }

    #[test]
    fn blad_serwera_bez_okna() {
        let done = on_result(ServiceId::Test, &Err(ServiceError::Server(503)), 0);
        assert_eq!(done.state, ServiceState::Ready, "bez blokady, bez automatycznego ponawiania");
        assert_eq!(done.entries[0].level, Level::Error);
        assert!(done.entries[0].text.contains("503") && done.entries[0].text.contains("Serwis testowy"));
        assert_eq!(done.status, (done.entries[0].text.clone(), true));
    }

    #[test]
    fn udane_dzialanie_dwa_wpisy_info() {
        let start = start_entry(ServiceId::Test, &Action::Upload { qsos: 3 });
        let done = on_result(ServiceId::Test, &Ok(Outcome::Uploaded { sent: 3, present: 0, rejected: 0, skipped: 0 }), 0);
        let entries: Vec<_> = std::iter::once(start).chain(done.entries).collect();
        assert_eq!(entries.iter().map(|e| e.level).collect::<Vec<_>>(), [Level::Info, Level::Info]);
        assert!(entries.iter().all(|e| e.text.contains("Serwis testowy") && e.text.contains('3')), "{entries:?}");
        assert_eq!(done.state, ServiceState::Ready);
        assert!(!done.status.1);
    }

    /// english-app-log 2.4: wpisy tylko do Dziennika (start działania, odrzucone QSO) są po
    /// angielsku przy polskim interfejsie; wynik działania zostaje w języku interfejsu (D1).
    #[test]
    fn wpisy_serwisow_po_angielsku() {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let texts: Vec<String> = [Action::Upload { qsos: 3 }, Action::Download, Action::Lookup { call: "SP9ABC".into() }]
            .iter()
            .map(|a| start_entry(ServiceId::Qrz, a).text)
            .collect();
        assert_eq!(texts, ["QRZ.com: uploading 3 QSO(s)", "QRZ.com: downloading confirmations", "QRZ.com: looking up SP9ABC"]);
        let report = UploadReport {
            rejected: vec![Rejected { call: "DL1ABC".into(), time: "2026-12-01 12:34".into(), reason: "That callsign is not on this account.".into() }],
            ..Default::default()
        };
        let w = report.warnings(ServiceId::ClubLog);
        assert_eq!((w[0].level, w[0].text.as_str()), (Level::Warn, "Club Log: rejected QSO with DL1ABC at 2026-12-01 12:34 UTC: That callsign is not on this account."));
        let done = on_result(ServiceId::Qrz, &Err(ServiceError::Timeout), 0);
        assert_eq!(done.entries[0].text, done.status.0, "wspólny komunikat z paskiem stanu");
        assert_eq!(done.status.0, tr!("service-failed", service = "QRZ.com", reason = tr!("service-timeout")));
    }

    /// Każdy błąd i każde działanie ma tekst z nazwą serwisu.
    #[test]
    fn teksty_bledow_i_dzialan() {
        let errors = [
            ServiceError::Offline, ServiceError::Disabled, ServiceError::Busy, ServiceError::AuthBlocked,
            ServiceError::NoCredentials, ServiceError::Network("brak trasy".into()), ServiceError::Timeout,
            ServiceError::Server(500), ServiceError::AuthRejected, ServiceError::Tls("zły certyfikat".into()),
            ServiceError::Protocol("x".into()),
        ];
        for e in errors {
            assert!(!e.reason().is_empty(), "{e:?}");
            assert!(on_result(ServiceId::Test, &Err(e), 0).status.1);
        }
        for a in [Action::Upload { qsos: 1 }, Action::Download, Action::Lookup { call: "SP9ABC".into() }] {
            assert!(start_entry(ServiceId::Test, &a).text.contains("Serwis testowy"));
        }
        for o in [Outcome::Downloaded { records: 2, confirmed: 1 }, Outcome::Lookup { found: true }, Outcome::Lookup { found: false }] {
            assert!(on_result(ServiceId::Test, &Ok(o), 0).entries[0].text.contains("Serwis testowy"));
        }
    }

    #[tokio::test]
    async fn klient_odrzuca_http() {
        let c = client().unwrap();
        let err = c.get("http://127.0.0.1:9/login?password=tajne123").send().await.unwrap_err();
        assert!(err.is_builder() || err.to_string().contains("scheme"), "{err}");
        // Błąd dla operatora bez adresu, więc bez parametrów z hasłem.
        let e = from_reqwest(err);
        assert!(matches!(e, ServiceError::Network(_)), "{e:?}");
        assert!(!e.reason().contains("tajne123"), "{}", e.reason());
    }

    #[test]
    fn adres_bez_sekretow() {
        let url = "https://example.org/api?callsign=SP9ABC&password=tajne123&API=klucz&s=sesja&key=k&ok=1";
        let r = redact_url(url);
        for secret in ["tajne123", "klucz", "sesja", "key=k&"] {
            assert!(!r.contains(secret), "{r}");
        }
        assert!(r.contains("callsign=SP9ABC") && r.contains("ok=1") && r.contains("password=***"), "{r}");
        assert_eq!(redact_url("https://user:tajne123@example.org/x"), "https://user@example.org/x");
        assert_eq!(redact_url("nie adres?password=tajne123"), "nie adres");
        // HamQTH: hasło w `p`, sesja w `id` (add-callbook-lookup 3.2).
        let r = redact_url("https://www.hamqth.com/xml.php?u=sp9abc&p=tajne123");
        assert!(!r.contains("tajne123") && r.contains("u=sp9abc"), "{r}");
        let r = redact_url("https://www.hamqth.com/xml.php?id=sesja123&callsign=DL1ABC&prg=OxiLog");
        assert!(!r.contains("sesja123") && r.contains("callsign=DL1ABC"), "{r}");
    }

    /// Scenariusz „Diagnostyka zapytania”: wpis DEBUG z adresem i wynik bez hasła.
    #[test]
    fn diagnostyka_zapytania() {
        let e = request_entry(ServiceId::Test, "GET", "https://example.org/login?username=sp9abc&password=tajne123");
        assert_eq!(e.level, Level::Debug);
        assert!(!e.text.contains("tajne123") && e.text.contains("username=sp9abc"), "{}", e.text);
        let done = on_result(ServiceId::Test, &Err(ServiceError::Protocol("odpowiedź bez wyniku".into())), 0);
        assert!(done.entries.iter().all(|e| !e.text.contains("tajne123")));
    }
}
