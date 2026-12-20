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
    Lookup { call: String },
}

/// Wynik udanego działania.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Uploaded { sent: usize, present: usize, rejected: usize, skipped: usize },
    Downloaded { records: usize, confirmed: u64 },
    Lookup { found: bool },
}

/// Wpis Dziennika przygotowany przez czystą funkcję; [`log`] dodaje go do Dziennika.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub level: Level,
    pub text: String,
}

impl LogEntry {
    fn new(level: Level, text: String) -> Self {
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
        Action::Upload { qsos } => tr!("service-upload-start", service = name, count = *qsos as i64),
        Action::Download => tr!("service-download-start", service = name),
        Action::Lookup { call } => tr!("service-lookup-start", service = name, call = call.as_str()),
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

/// Jedyny klient HTTP serwisów: tylko HTTPS z domyślnym sprawdzaniem certyfikatów, limit czasu
/// i `User-Agent` z nazwą i wersją programu, bez danych użytkownika.
pub fn client() -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder()
        .https_only(true)
        .timeout(TIMEOUT)
        .user_agent(format!("OxiLog/{}", env!("CARGO_PKG_VERSION")))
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
    &["password", "pass", "passwd", "pwd", "api", "apikey", "api_key", "key", "token", "session", "s", "secret", "auth"];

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
}

/// Odpowiedź serwisu na wysyłkę: wynik dla każdego QSO.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UploadOutcome {
    pub results: Vec<(Uuid, QsoResult)>,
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
    /// Znak stacji konta (dla serwisów przyjmujących QSO).
    pub station_call: String,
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
}

impl UploadReport {
    pub fn outcome(&self) -> Outcome {
        Outcome::Uploaded { sent: self.sent, present: self.present, rejected: self.rejected.len(), skipped: self.skipped }
    }

    /// Wiersze okna raportu.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![
            tr!("report-upload-sent", count = self.sent),
            tr!("report-upload-present", count = self.present),
            tr!("report-upload-rejected", count = self.rejected.len()),
        ];
        lines.extend(self.rejected.iter().map(|r| format!("  {} {} UTC: {}", r.call, r.time, r.reason)));
        lines.push(tr!("report-upload-skipped", count = self.skipped));
        lines
    }

    /// Wpisy WARN dla odrzuconych QSO (spec „Wpisy wysyłki i pobierania w Dzienniku”).
    pub fn warnings(&self, service: ServiceId) -> Vec<LogEntry> {
        self.rejected
            .iter()
            .map(|r| {
                LogEntry::new(
                    Level::Warn,
                    tr!("service-upload-rejected", service = service.name(), call = r.call.as_str(), time = r.time.as_str(), reason = r.reason.as_str()),
                )
            })
            .collect()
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
    let mut report = UploadReport { skipped: pending.other_station, ..Default::default() };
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
            None => report.rejected.push(Rejected { call: q.call.clone(), time: qso_time(q), reason: tr!("service-no-result") }),
        }
    }
    (report, uploaded)
}

/// Wynik pobrania potwierdzeń do wpisu i paska stanu.
pub fn download_outcome(r: &ImportReport) -> Outcome {
    Outcome::Downloaded { records: r.records, confirmed: r.confirmed as u64 }
}

/// Wynik kroku działania serwisu z kolejki rdzenia, obsługiwany w `App`.
#[derive(Debug, Clone)]
pub enum ServiceEvent {
    Pending(ServiceId, PendingUploads),
    LastDownload(ServiceId, Option<String>),
    Downloaded(ServiceId, ImportReport),
    /// Błąd rdzenia (opis dla operatora).
    Failed(ServiceId, String),
}

/// Stan serwisów w tej kopii programu i działania w toku.
#[derive(Default)]
pub struct Runtime {
    pub states: BTreeMap<ServiceId, ServiceState>,
    /// QSO wysyłane teraz, do raportu po odpowiedzi serwisu.
    pub uploading: BTreeMap<ServiceId, PendingUploads>,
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

/// Polecenie podmenu Log → Serwisy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuCommand {
    pub label: String,
    pub command: Command,
    pub enabled: bool,
}

/// Polecenia włączonych serwisów: dostępne przy otwartym logu i gdy nie trwa inne działanie
/// tego samego serwisu (spec „Polecenia serwisów w menu Log”).
pub fn menu_commands(accounts: &[(ServiceId, Account)], runtime: &Runtime, has_log: bool) -> Vec<MenuCommand> {
    let mut out = Vec::new();
    for (id, account) in accounts.iter().filter(|(_, a)| a.config.enabled) {
        let enabled = has_log && runtime.state(*id, &account.config) != ServiceState::Busy;
        let name = id.name();
        if account.upload.is_some() {
            out.push(MenuCommand { label: tr!("menu-service-upload", service = name), command: Command::ServiceUpload(*id), enabled });
        }
        if account.confirmations.is_some() {
            out.push(MenuCommand { label: tr!("menu-service-download", service = name), command: Command::ServiceDownload(*id), enabled });
        }
    }
    out
}

/// Serwis internetowy. Kolejne zmiany dodają warianty (eQSL, Club Log, LoTW, QRZ.com, HamQTH).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ServiceId {
    /// Atrapa serwisu do testów szkieletu.
    #[cfg(test)]
    Test,
}

impl ServiceId {
    /// Wszystkie serwisy w kolejności menu.
    pub const ALL: &'static [ServiceId] = &[
        #[cfg(test)]
        ServiceId::Test,
    ];

    /// Nazwa serwisu dla operatora (wpisy Dziennika, menu, raporty).
    pub fn name(self) -> &'static str {
        match self {
            #[cfg(test)]
            ServiceId::Test => "Serwis testowy",
        }
    }

    /// Klucz serwisu w tabeli `service_sync` logu.
    pub fn key(self) -> &'static str {
        match self {
            #[cfg(test)]
            ServiceId::Test => "test",
        }
    }

    pub fn from_key(key: &str) -> Option<ServiceId> {
        Self::ALL.iter().copied().find(|s| s.key() == key)
    }

    /// Konto serwisu z ustawień programu.
    pub fn account(self, _settings: &crate::settings::Settings) -> Account {
        match self {
            #[cfg(test)]
            ServiceId::Test => test_service::account(),
        }
    }
}

/// Konta wszystkich serwisów z ustawień, w kolejności menu.
pub fn accounts(settings: &crate::settings::Settings) -> Vec<(ServiceId, Account)> {
    ServiceId::ALL.iter().map(|id| (*id, id.account(settings))).collect()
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
                station_call: call.clone(),
                upload: Some((UploadService::Eqsl, fake.clone() as Arc<dyn Uploader>)),
                confirmations: Some(fake.clone() as Arc<dyn ConfirmationSource>),
            },
            None => Account {
                config: ServiceConfig { enabled: false, has_credentials: false },
                station_call: String::new(),
                upload: None,
                confirmations: None,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
