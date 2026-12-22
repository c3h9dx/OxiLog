//! LoTW: zainstalowany TQSL, jego lokalizacje stacji i certyfikaty (add-lotw-sync D1, D7).
//!
//! Stan TQSL ([`TqslProbe`]) program sprawdza w tle: przy starcie z włączonym LoTW, przy
//! otwarciu karty Serwisy, przy włączeniu LoTW i przy zmianie pola „Katalog TQSL”.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use oxilog_tqsl::{Certificate, Date, Location, OpenError, Tqsl, data};

/// Otwiera TQSL z katalogu z ustawień (`None`: typowe miejsca). W testach atrapa.
pub type Opener = Arc<dyn Fn(Option<&Path>) -> Result<Tqsl, OpenError> + Send + Sync>;

/// Skąd program bierze TQSL i jego pliki danych.
#[derive(Clone)]
pub struct TqslEnv {
    pub open: Opener,
    /// Katalog danych TQSL; `None`: `TQSLDIR`, `~/.tqsl` albo `%APPDATA%\TrustedQSL`.
    pub data_dir: Option<PathBuf>,
}

impl Default for TqslEnv {
    fn default() -> Self {
        TqslEnv { open: Arc::new(Tqsl::open), data_dir: None }
    }
}

/// Lokalizacja stacji TQSL z certyfikatami jej znaku i DXCC z kluczem, ważnymi dziś (D7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LotwLocation {
    pub location: Location,
    pub certificates: Vec<Certificate>,
}

impl LotwLocation {
    pub fn has_certificate(&self) -> bool {
        !self.certificates.is_empty()
    }

    /// Certyfikat, którego okres QSO obejmuje `date`; przy kilku ten najdłużej ważny (D7).
    pub fn certificate_on(&self, date: Date) -> Option<&Certificate> {
        self.certificates.iter().filter(|c| c.qso_from <= date && date <= c.qso_to).max_by_key(|c| c.valid_to)
    }
}

/// Dlaczego nie ma TQSL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Missing {
    /// Nie znaleziono w typowych miejscach (`in_dir: false`) albo we wskazanym katalogu.
    NotFound { in_dir: bool },
    /// Znaleziony, ale nie da się go użyć (np. inna biblioteka załadowana wcześniej).
    Unusable { path: PathBuf, message: String },
}

/// Wynik sprawdzenia TQSL dla katalogu z ustawień.
#[derive(Debug, Clone)]
pub struct TqslProbe {
    /// Wartość pola „Katalog TQSL”, dla której sprawdzono.
    pub dir: Option<PathBuf>,
    pub tqsl: Result<Tqsl, Missing>,
    pub locations: Vec<LotwLocation>,
    /// Błąd odczytu plików danych TQSL (po angielsku, do Dziennika i sekcji).
    pub data_error: Option<String>,
}

/// Stan sekcji LoTW.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LotwStatus {
    /// TQSL i choć jedna lokalizacja z ważnym certyfikatem: wysyłka możliwa.
    Ready,
    NoTqsl,
    NotInDir,
    Unusable(String),
    /// TQSL bez lokalizacji stacji.
    NoLocations,
    /// Lokalizacje są, ale żadna nie ma ważnego certyfikatu.
    NoCertificate,
}

/// Sprawdza TQSL: otwarcie (biblioteka albo `tqsl`), lokalizacje i certyfikaty z plików.
/// Blokuje (ładowanie biblioteki, `tqsl -v`), więc w programie idzie w tle.
pub fn probe(env: &TqslEnv, dir: Option<PathBuf>) -> TqslProbe {
    let tqsl = (env.open)(dir.as_deref()).map_err(|e| match e {
        OpenError::NotFound { .. } => Missing::NotFound { in_dir: dir.is_some() },
        OpenError::Unusable { path, message } => Missing::Unusable { path, message },
    });
    let (locations, data_error) = match env.data_dir.clone().or_else(data::data_dir) {
        Some(d) => read(&d),
        None => (Vec::new(), Some("TQSL data directory not found".to_owned())),
    };
    TqslProbe { dir, tqsl, locations, data_error }
}

fn read(dir: &Path) -> (Vec<LotwLocation>, Option<String>) {
    let mut error = None;
    let locations = data::read_locations(dir).unwrap_or_else(|e| {
        error = Some(e.to_string());
        Vec::new()
    });
    let certs = data::read_certificates(dir).unwrap_or_else(|e| {
        error.get_or_insert(e.to_string());
        Vec::new()
    });
    let today = Date::today_utc();
    let out = locations
        .into_iter()
        .map(|l| LotwLocation { certificates: data::certificates_for(&certs, &l, today).cloned().collect(), location: l })
        .collect();
    (out, error)
}

impl TqslProbe {
    /// Wynik, gdy samo sprawdzenie się nie udało (np. panika w wątku).
    pub fn failed(dir: Option<PathBuf>, message: String) -> TqslProbe {
        TqslProbe { dir, tqsl: Err(Missing::Unusable { path: PathBuf::new(), message }), locations: Vec::new(), data_error: None }
    }

    /// Stan sekcji LoTW.
    pub fn status(&self) -> LotwStatus {
        match &self.tqsl {
            Err(Missing::NotFound { in_dir: false }) => return LotwStatus::NoTqsl,
            Err(Missing::NotFound { in_dir: true }) => return LotwStatus::NotInDir,
            Err(Missing::Unusable { message, .. }) => return LotwStatus::Unusable(message.clone()),
            Ok(_) => {}
        }
        if self.locations.is_empty() {
            return LotwStatus::NoLocations;
        }
        if !self.locations.iter().any(LotwLocation::has_certificate) {
            return LotwStatus::NoCertificate;
        }
        LotwStatus::Ready
    }

    /// TQSL gotowy do podpisu (stan „gotowe”).
    pub fn ready(&self) -> Option<&Tqsl> {
        match (self.status(), &self.tqsl) {
            (LotwStatus::Ready, Ok(t)) => Some(t),
            _ => None,
        }
    }
}

impl TqslProbe {
    /// Wpisy Dziennika o stanie TQSL (spec „Wpisy LoTW w Dzienniku”): INFO z wersją, sposobem
    /// użycia i liczbą lokalizacji albo ERROR z przyczyną, gdy TQSL nie da się użyć.
    pub fn log_entries(&self) -> Vec<LogEntry> {
        use crate::applog::Level;
        let mut out = vec![match &self.tqsl {
            Ok(t) => {
                let how = match t.method() {
                    oxilog_tqsl::Method::Library => "its library",
                    oxilog_tqsl::Method::Cli => "the tqsl program",
                };
                let certified = self.locations.iter().filter(|l| l.has_certificate()).count();
                LogEntry::new(
                    Level::Info,
                    format!(
                        "LoTW: using TQSL {} through {how} ({}); {} station location(s), {certified} with a valid certificate",
                        t.version(),
                        t.path().display(),
                        self.locations.len()
                    ),
                )
            }
            Err(Missing::NotFound { in_dir: false }) => {
                LogEntry::new(Level::Error, "LoTW: TQSL is not installed in the usual locations; uploading to LoTW is not available".to_owned())
            }
            Err(Missing::NotFound { in_dir: true }) => {
                let dir = self.dir.as_deref().map(|d| d.display().to_string()).unwrap_or_default();
                LogEntry::new(Level::Error, format!("LoTW: TQSL not found in {dir}; uploading to LoTW is not available"))
            }
            Err(Missing::Unusable { path, message }) => {
                LogEntry::new(Level::Error, format!("LoTW: cannot use TQSL ({}): {message}; uploading to LoTW is not available", path.display()))
            }
        }];
        if let Some(e) = &self.data_error {
            out.push(LogEntry::new(Level::Error, format!("LoTW: cannot read the TQSL data files: {e}")));
        }
        out
    }
}

impl LotwStatus {
    /// Komunikat sekcji LoTW; `None` przy gotowości.
    pub fn describe(&self) -> Option<String> {
        Some(match self {
            LotwStatus::Ready => return None,
            LotwStatus::NoTqsl => tr!("lotw-no-tqsl"),
            LotwStatus::NotInDir => tr!("lotw-tqsl-not-in-dir"),
            LotwStatus::Unusable(why) => tr!("lotw-tqsl-unusable", error = why.clone()),
            LotwStatus::NoLocations => tr!("lotw-no-locations"),
            LotwStatus::NoCertificate => tr!("lotw-no-certificate"),
        })
    }
}

// ---------------------------------------------------------------------------------------------
// Dobór lokalizacji stacji do QSO (add-lotw-sync 4.3, design D8).

use crate::services::{BoxFuture, LogEntry, QsoForUpload, QsoResult, ServiceError, UploadOutcome, Uploader};

/// Efektywne dane stacji QSO porównywane z lokalizacją TQSL; `None` i pusty tekst to brak.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StationData {
    pub call: String,
    pub grid: String,
    pub dxcc: Option<u32>,
    pub cqz: Option<u32>,
    pub ituz: Option<u32>,
    pub iota: String,
    pub state: String,
    /// Powiat bez prefiksu stanu (`MY_CNTY` „VA,Fairfax” → „FAIRFAX”), jak w TQSL.
    pub county: String,
}

impl StationData {
    pub fn of(q: &QsoForUpload) -> StationData {
        let text = |c: &str| q.station.text(c).map(|t| t.trim().to_uppercase()).unwrap_or_default();
        let int = |c: &str| match q.station.get(c) {
            Some(oxilog_core::Value::Integer(i)) => u32::try_from(*i).ok(),
            Some(oxilog_core::Value::Text(t)) => t.trim().parse().ok(),
            _ => None,
        };
        let county = text("my_cnty");
        StationData {
            call: text("station_call"),
            grid: text("my_grid"),
            dxcc: int("my_dxcc"),
            cqz: int("my_cq_zone"),
            ituz: int("my_itu_zone"),
            iota: text("my_iota"),
            state: text("my_state"),
            county: county.split_once(',').map_or(county.as_str(), |(_, c)| c).trim().to_owned(),
        }
    }

    /// Dane lokalizacji TQSL w tym samym zapisie (lista w sekcji LoTW).
    pub fn of_location(l: &Location) -> StationData {
        StationData {
            call: l.call.clone(),
            grid: l.grid.clone(),
            dxcc: (l.dxcc != 0).then_some(l.dxcc),
            cqz: l.cqz,
            ituz: l.ituz,
            iota: l.iota.clone(),
            state: l.state.clone(),
            county: l.county.clone(),
        }
    }

    /// Kombinacja do raportu i Dziennika, nazwami pól lokalizacji TQSL, puste jako „—”.
    /// Stan i powiat tylko dla DXCC, w których sprawdza je TQSL.
    pub fn describe(&self) -> String {
        let t = |v: &str| if v.is_empty() { "—".to_owned() } else { v.to_owned() };
        let n = |v: Option<u32>| v.map_or_else(|| "—".to_owned(), |v| v.to_string());
        let mut out = format!(
            "CALL {}, GRIDSQUARE {}, DXCC {}, CQZ {}, ITUZ {}, IOTA {}",
            t(&self.call),
            t(&self.grid),
            n(self.dxcc),
            n(self.cqz),
            n(self.ituz),
            t(&self.iota)
        );
        if let Some((state, county)) = self.dxcc.and_then(data::state_fields) {
            out += &format!(", {state} {}", t(&self.state));
            if let Some(county) = county {
                out += &format!(", {county} {}", t(&self.county));
            }
        }
        out
    }
}

/// Kod stanu z QSO w zapisie TQSL (`check_station`): QC→PQ, NL→NF w Kanadzie, YR→JA, YN→JN w Rosji.
fn tqsl_state(field: &str, state: &str) -> String {
    match (field, state) {
        ("CA_PROVINCE", "QC") => "PQ".into(),
        ("CA_PROVINCE", "NL") => "NF".into(),
        ("RU_OBLAST", "YR") => "JA".into(),
        ("RU_OBLAST", "YN") => "JN".into(),
        _ => state.to_owned(),
    }
}

/// Lokator: równy, albo lokalizacja dokładniejsza niż 4-znakowy lokator QSO (FT8 w TQSL).
fn grid_matches(location: &str, qso: &str) -> bool {
    location.eq_ignore_ascii_case(qso)
        || (qso.len() == 4 && location.len() > 4 && location.get(..4).is_some_and(|l| l.eq_ignore_ascii_case(qso)))
}

/// Zgodność lokalizacji z danymi stacji QSO (D8): pole ustawione w lokalizacji musi mieć
/// w QSO tę samą wartość; pole puste w lokalizacji pasuje do każdej wartości.
pub fn matches(loc: &Location, st: &StationData) -> bool {
    let text = |l: &str, q: &str| l.is_empty() || l.eq_ignore_ascii_case(q);
    let num = |l: Option<u32>, q: Option<u32>| l.is_none() || l == q;
    let state = match data::state_fields(loc.dxcc) {
        Some((field, _)) => text(&loc.state, &tqsl_state(field, &st.state)) && text(&loc.county, &st.county),
        None => true,
    };
    !st.call.is_empty()
        && loc.call.eq_ignore_ascii_case(&st.call)
        && (loc.grid.is_empty() || grid_matches(&loc.grid, &st.grid))
        && num((loc.dxcc != 0).then_some(loc.dxcc), st.dxcc)
        && num(loc.cqz, st.cqz)
        && num(loc.ituz, st.ituz)
        && text(&loc.iota, &st.iota)
        && state
}

/// Lokalizacja dla QSO: indeks na liście albo wynik odrzucenia z przyczyną (D8, D7).
pub fn assign(locations: &[LotwLocation], q: &QsoForUpload) -> Result<usize, QsoResult> {
    let st = StationData::of(q);
    let found: Vec<usize> = (0..locations.len()).filter(|&i| matches(&locations[i].location, &st)).collect();
    let i = match found[..] {
        [] => return Err(QsoResult::Unmatched(st.describe())),
        [i] => i,
        _ => {
            let names: Vec<_> = found.iter().map(|&i| locations[i].location.name.as_str()).collect();
            return Err(QsoResult::Rejected(tr!("lotw-reject-ambiguous", names = names.join(", "))));
        }
    };
    let Some(date) = q.qso_time.get(..10).and_then(Date::parse_iso) else {
        return Err(QsoResult::Rejected(tr!("lotw-reject-bad-date")));
    };
    let loc = &locations[i];
    if loc.certificate_on(date).is_none() {
        let ranges: Vec<_> = loc.certificates.iter().map(|c| format!("{} – {}", c.qso_from, c.qso_to)).collect();
        let reason = match ranges.is_empty() {
            true => tr!("lotw-reject-no-certificate", name = loc.location.name.clone()),
            false => tr!("lotw-reject-date", ranges = ranges.join(", ")),
        };
        return Err(QsoResult::Rejected(reason));
    }
    Ok(i)
}

// ---------------------------------------------------------------------------------------------
// Wysyłka (add-lotw-sync 4.2, 4.4, design D2, D3, D4, D6).

/// Adres wysyłki podpisanego pliku (TQSL: `DEFAULT_UPL_URL`).
pub const UPLOAD_URL: &str = "https://lotw.arrl.org/lotw/upload";

/// Pola ADIF przekazywane do TQSL: te, z których TQSL buduje podpisany rekord QSO, oraz dane
/// stacji, które TQSL w trybie „zgłaszaj” porównuje z lokalizacją (D2).
const FIELDS: &[&str] = &[
    "CALL", "QSO_DATE", "TIME_ON", "BAND", "BAND_RX", "FREQ", "FREQ_RX", "MODE", "SUBMODE", "PROP_MODE", "SAT_NAME",
    "STATION_CALLSIGN", "MY_GRIDSQUARE", "MY_DXCC", "MY_CQ_ZONE", "MY_ITU_ZONE", "MY_IOTA", "MY_STATE", "MY_CNTY",
];

/// Rekord ADIF jednego QSO dla TQSL, bez `<EOR>`.
pub fn record(q: &QsoForUpload) -> String {
    let fields: Vec<_> = oxilog_core::adif::from_qso(q).into_iter().filter(|f| FIELDS.contains(&f.name.as_str())).collect();
    let mut out = String::new();
    oxilog_core::adif::write_record(&mut out, &fields);
    let trimmed = out.trim_end();
    trimmed.strip_suffix("<EOR>").or_else(|| trimmed.strip_suffix("<eor>")).unwrap_or(trimmed).trim_end().to_owned()
}

/// Odpowiedź HTTP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Wymiana z LoTW: HTTPS w programie, atrapa w testach.
pub trait Transport: Send + Sync {
    /// `POST` `multipart/form-data` z plikiem `.tq8` w polu `upfile`.
    fn post_file(&self, url: String, file: Vec<u8>) -> BoxFuture<Result<Response, ServiceError>>;
    /// `GET` raportu potwierdzeń.
    fn get(&self, url: String) -> BoxFuture<Result<Response, ServiceError>>;
}

/// Transport HTTPS przez wspólny klient serwisów.
pub struct Https;

/// Zapytanie wysyłki: plik w polu `upfile` (design D4), bez loginu i hasła.
pub fn post_request(client: &reqwest::Client, url: &str, file: Vec<u8>) -> reqwest::RequestBuilder {
    let part = reqwest::multipart::Part::bytes(file).file_name("oxilog.tq8").mime_str("application/octet-stream").expect("poprawny typ MIME");
    client.post(url).multipart(reqwest::multipart::Form::new().part("upfile", part))
}

async fn response(resp: reqwest::Response) -> Result<Response, ServiceError> {
    let status = resp.status().as_u16();
    let body = resp.bytes().await.map_err(crate::services::from_reqwest)?.to_vec();
    Ok(Response { status, body })
}

impl Transport for Https {
    fn post_file(&self, url: String, file: Vec<u8>) -> BoxFuture<Result<Response, ServiceError>> {
        Box::pin(async move {
            let client = crate::services::client().map_err(crate::services::from_reqwest)?;
            let resp = post_request(&client, &url, file).send().await.map_err(crate::services::from_reqwest)?;
            response(resp).await
        })
    }

    fn get(&self, url: String) -> BoxFuture<Result<Response, ServiceError>> {
        Box::pin(async move {
            let client = crate::services::client().map_err(crate::services::from_reqwest)?;
            let resp = client.get(&url).timeout(REPORT_TIMEOUT).send().await.map_err(crate::services::from_reqwest)?;
            response(resp).await
        })
    }
}

/// Odpowiedź LoTW na plik: przyjęty albo odrzucony, z komunikatem LoTW.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadReply {
    pub accepted: bool,
    pub message: String,
}

/// Odczyt znaczników `<!-- .UPL. accepted|rejected -->` i `<!-- .UPLMESSAGE. … -->` (design D4).
pub fn parse_reply(resp: &Response) -> Result<UploadReply, ServiceError> {
    if resp.status != 200 {
        return Err(ServiceError::Server(resp.status));
    }
    let text = String::from_utf8_lossy(&resp.body);
    let marker = |name: &str| {
        let start = text.find(&format!("<!-- .{name}."))? + name.len() + 7;
        let end = text[start..].find("-->")? + start;
        Some(text[start..end].trim().to_owned())
    };
    let status = marker("UPL").ok_or_else(|| ServiceError::Protocol("no .UPL. marker in the LoTW response".into()))?;
    let message = marker("UPLMESSAGE").map(|m| m.split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default();
    match status.to_ascii_lowercase().as_str() {
        "accepted" => Ok(UploadReply { accepted: true, message }),
        "rejected" => Ok(UploadReply { accepted: false, message }),
        other => Err(ServiceError::Protocol(format!("unknown .UPL. status: {other}"))),
    }
}

/// Ujście wpisów Dziennika: `services::log` w programie, zbieranie wpisów w testach.
pub type Sink = Arc<dyn Fn(&[LogEntry]) + Send + Sync>;

/// Protokół wysyłki LoTW: TQSL gotowy do podpisu i lokalizacje stacji z certyfikatami.
pub struct LotwUploader {
    pub tqsl: Tqsl,
    /// Lokalizacje stacji TQSL; dobór dla każdego QSO (D8). Lokalizacja bez certyfikatu
    /// zostaje, żeby QSO do niej pasujące dostało przyczynę „brak certyfikatu”.
    pub locations: Vec<LotwLocation>,
    pub key_password: crate::secret::Secret,
    pub transport: Arc<dyn Transport>,
    pub log: Sink,
}

impl LotwUploader {
    pub fn new(tqsl: &Tqsl, locations: &[LotwLocation], settings: &crate::settings::LotwSettings) -> Self {
        Self {
            tqsl: tqsl.clone(),
            locations: locations.to_vec(),
            key_password: settings.key_password.clone(),
            transport: transport(),
            log: Arc::new(crate::services::log),
        }
    }
}

impl Uploader for LotwUploader {
    fn upload(&self, qsos: Vec<QsoForUpload>) -> BoxFuture<Result<UploadOutcome, ServiceError>> {
        let job = Job {
            tqsl: self.tqsl.clone(),
            locations: self.locations.clone(),
            password: self.key_password.expose().filter(|p| !p.is_empty()).map(str::to_owned),
            transport: self.transport.clone(),
            log: self.log.clone(),
        };
        Box::pin(upload(job, qsos))
    }
}

struct Job {
    tqsl: Tqsl,
    locations: Vec<LotwLocation>,
    password: Option<String>,
    transport: Arc<dyn Transport>,
    log: Sink,
}

type Results = Vec<(uuid::Uuid, QsoResult)>;

fn info(text: String) -> LogEntry {
    LogEntry::new(crate::applog::Level::Info, text)
}

fn is_satellite(q: &QsoForUpload) -> bool {
    q.prop.prop_mode.as_deref() == Some("SAT")
}

/// QSO satelitarne z niepełnymi danymi: TQSL ich nie podpisze, a na macOS i Linuksie przerwałby
/// podpis całej lokalizacji (add-vucc-award D10).
fn incomplete_satellite(q: &QsoForUpload) -> Option<QsoResult> {
    match (is_satellite(q), q.prop.sat_name.is_some()) {
        (true, false) => Some(QsoResult::Rejected(tr!("lotw-reject-sat-no-name"))),
        (false, true) => Some(QsoResult::Rejected(tr!("lotw-reject-sat-no-mode"))),
        _ => None,
    }
}

/// Dobór lokalizacji, potem jeden podpis i jeden plik na lokalizację (D8). Błąd pliku po
/// wynikach innych QSO przerywa wysyłkę (`interrupted`), a te wyniki zostają.
async fn upload(job: Job, qsos: Vec<QsoForUpload>) -> Result<UploadOutcome, ServiceError> {
    let mut out = UploadOutcome::default();
    let mut groups: Vec<Vec<QsoForUpload>> = vec![Vec::new(); job.locations.len()];
    for q in qsos {
        match incomplete_satellite(&q).map_or_else(|| assign(&job.locations, &q), Err) {
            Ok(i) => groups[i].push(q),
            Err(r) => out.results.push((q.id, r)),
        }
    }
    let method = job.tqsl.method();
    for (loc, group) in job.locations.iter().zip(groups).filter(|(_, g)| !g.is_empty()) {
        let loc = &loc.location;
        (job.log)(&[info(format!(
            "LoTW: signing {} QSO(s) with TQSL {} ({:?}), station location {:?} ({})",
            group.len(),
            job.tqsl.version(),
            method,
            loc.name,
            loc.call
        ))]);
        let done = match method {
            oxilog_tqsl::Method::Library => upload_library(&job, loc, group).await,
            oxilog_tqsl::Method::Cli => upload_cli(&job, loc, group).await,
        };
        match done {
            Ok(results) => out.results.extend(results),
            Err(e) if out.results.is_empty() => return Err(e),
            Err(e) => {
                out.interrupted = Some(e);
                break;
            }
        }
    }
    Ok(out)
}

fn sign_error(e: oxilog_tqsl::SignError) -> ServiceError {
    match e {
        oxilog_tqsl::SignError::KeyPassword => ServiceError::KeyPassword,
        other => ServiceError::Signing(other.to_string()),
    }
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, ServiceError> {
    tokio::task::spawn_blocking(f).await.map_err(|e| ServiceError::Signing(format!("TQSL task failed: {e}")))
}

/// macOS i Linux: podpis tqsllib, wysyłka przez OxiLog, potem `commit` albo `rollback` (D3).
/// QSO satelitarne, którego danych tqsllib nie przyjmuje, np. nieznany satelita, odpada z
/// przyczyną, a reszta jest podpisywana od nowa (add-vucc-award D10).
async fn upload_library(job: &Job, loc: &Location, mut qsos: Vec<QsoForUpload>) -> Result<Results, ServiceError> {
    let mut results = Results::new();
    let signed = loop {
        let records: Vec<String> = qsos.iter().map(record).collect();
        let (tqsl, name, password) = (job.tqsl.clone(), loc.name.clone(), job.password.clone());
        match blocking(move || tqsl.sign(&name, password.as_deref(), records)).await? {
            Ok(signed) => break signed,
            Err(oxilog_tqsl::SignError::Tqsl { message, qso: Some(i), .. }) if is_satellite(&qsos[i]) => {
                results.push((qsos.remove(i).id, QsoResult::Rejected(tr!("lotw-reject-tqsl", reason = message))));
                if qsos.is_empty() {
                    return Ok(results);
                }
            }
            Err(e) => return Err(sign_error(e)),
        }
    };
    let finish = |commit: bool| {
        let tqsl = job.tqsl.clone();
        blocking(move || if commit { tqsl.commit() } else { tqsl.rollback() })
    };
    let duplicates = signed.duplicate_count();
    if signed.signed_count() == 0 {
        finish(false).await?.map_err(sign_error)?;
        (job.log)(&[info(format!("LoTW: all {duplicates} QSO(s) were already uploaded (TQSL duplicate database)"))]);
        results.extend(qsos.iter().map(|q| (q.id, QsoResult::Present)));
        return Ok(results);
    }
    (job.log)(&[
        info(format!("LoTW: signed {} QSO(s), {duplicates} already uploaded", signed.signed_count())),
        crate::services::request_entry(crate::services::ServiceId::Lotw, "POST", UPLOAD_URL),
    ]);
    let reply = match job.transport.post_file(UPLOAD_URL.to_owned(), signed.tq8).await.and_then(|r| parse_reply(&r)) {
        Ok(reply) => reply,
        Err(e) => {
            finish(false).await?.map_err(sign_error)?;
            return Err(e);
        }
    };
    finish(reply.accepted).await?.map_err(sign_error)?;
    let rejected = (!reply.accepted).then(|| tr!("lotw-file-rejected", message = reply.message.clone()));
    results.extend(qsos.iter().zip(&signed.results).map(|(q, r)| {
        let result = match (r, &rejected) {
            (oxilog_tqsl::QsoResult::Duplicate, _) => QsoResult::Present,
            (oxilog_tqsl::QsoResult::Signed, None) => QsoResult::Accepted,
            (oxilog_tqsl::QsoResult::Signed, Some(why)) => QsoResult::Rejected(why.clone()),
        };
        (q.id, result)
    }));
    let verdict = if reply.accepted { "accepted" } else { "rejected" };
    (job.log)(&[LogEntry::new(
        if reply.accepted { crate::applog::Level::Info } else { crate::applog::Level::Warn },
        format!("LoTW: upload {verdict}: {}", reply.message),
    )]);
    Ok(results)
}

/// Windows: `tqsl` podpisuje i wysyła sam (D6); wynik według kodu wyjścia dla wszystkich QSO.
async fn upload_cli(job: &Job, loc: &Location, qsos: Vec<QsoForUpload>) -> Result<Results, ServiceError> {
    use oxilog_tqsl::cli::CliOutcome;
    let records: Vec<String> = qsos.iter().map(record).collect();
    let (tqsl, name, password) = (job.tqsl.clone(), loc.name.clone(), job.password.clone());
    let run = blocking(move || tqsl.upload_cli(&name, password.as_deref(), &records)).await?.map_err(sign_error)?;
    let meaning = oxilog_tqsl::cli::code_description(run.code);
    let code = run.code.map_or_else(|| "none".to_owned(), |c| c.to_string());
    let code = if run.message == meaning { format!("{code} ({meaning})") } else { format!("{code} ({meaning}): {}", run.message) };
    let level = match run.outcome {
        CliOutcome::Uploaded | CliOutcome::PartlySkipped | CliOutcome::NothingToUpload | CliOutcome::AlreadyUploaded => crate::applog::Level::Info,
        CliOutcome::Rejected => crate::applog::Level::Warn,
        CliOutcome::KeyPassword | CliOutcome::Network | CliOutcome::Failed => crate::applog::Level::Error,
    };
    (job.log)(&[LogEntry::new(crate::applog::Level::Debug, format!("LoTW: {}", run.command)), LogEntry::new(level, format!("LoTW: tqsl exit code {code}"))]);
    let all = |r: QsoResult| qsos.iter().map(move |q| (q.id, r.clone())).collect::<Results>();
    Ok(match run.outcome {
        // Kod dotyczy całego pliku; stan każdego QSO pochodzi z wyjścia TQSL (D6).
        CliOutcome::Uploaded | CliOutcome::PartlySkipped | CliOutcome::NothingToUpload => qsos
            .iter()
            .map(|q| {
                let r = match skipped_for(q, &run.skipped) {
                    Some(s) if s.duplicate => QsoResult::Present,
                    Some(s) => QsoResult::Rejected(tr!("lotw-reject-tqsl", reason = s.reason.clone())),
                    // Nic nie podpisane, a TQSL nie opisał tego QSO: zostaje do wysłania.
                    None if run.outcome == CliOutcome::NothingToUpload => QsoResult::Rejected(tr!("lotw-reject-tqsl-unknown")),
                    None => QsoResult::Accepted,
                };
                (q.id, r)
            })
            .collect(),
        CliOutcome::AlreadyUploaded => all(QsoResult::Present),
        CliOutcome::Rejected => all(QsoResult::Rejected(tr!("lotw-file-rejected", message = run.message.clone()))),
        CliOutcome::KeyPassword => return Err(ServiceError::KeyPassword),
        CliOutcome::Network => return Err(ServiceError::Network(run.message)),
        CliOutcome::Failed => return Err(ServiceError::Signing(format!("tqsl exit code {code}"))),
    })
}

/// Rekord pominięty przez TQSL, który opisuje to QSO: ten sam znak, data i czas, a pasmo, gdy
/// TQSL je podał.
fn skipped_for<'a>(q: &QsoForUpload, skipped: &'a [oxilog_tqsl::cli::SkippedQso]) -> Option<&'a oxilog_tqsl::cli::SkippedQso> {
    use oxilog_tqsl::cli::adif_time;
    let fields = oxilog_core::adif::from_qso(q);
    let get = |name: &str| fields.iter().find(|f| f.name == name).map(|f| f.value.to_string());
    let (call, date, time, band) = (get("CALL")?, get("QSO_DATE")?, get("TIME_ON")?, get("BAND"));
    skipped.iter().find(|s| {
        s.field("CALL").is_some_and(|c| c.eq_ignore_ascii_case(&call))
            && s.field("QSO_DATE") == Some(date.as_str())
            && s.field("TIME_ON").is_some_and(|t| adif_time(t) == adif_time(&time))
            && match (s.field("BAND"), &band) {
                (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
                _ => true,
            }
    })
}

// ---------------------------------------------------------------------------------------------
// Raport potwierdzeń (add-lotw-sync 5.1, design D5).

/// Adres raportu potwierdzeń.
pub const REPORT_URL: &str = "https://lotw.arrl.org/lotwuser/lotwreport.adi";

/// Limit czasu raportu zamiast wspólnego limitu serwisów: LoTW składa raport przed wysłaniem
/// pierwszego bajtu, a pełny raport (pierwsze pobranie) dużego konta trwa minuty.
pub const REPORT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(600);

/// Adres raportu: potwierdzenia ze szczegółami QSL, otrzymane od `since` (`YYYYMMDD`, ostatnie
/// udane pobranie); przy pierwszym pobraniu od `1900-01-01`, bo bez parametru LoTW bierze datę
/// zapamiętaną po swojej stronie. Bez `qso_owncall`: wszystkie znaki konta LoTW (D5, D8).
pub fn report_url(login: &str, password: &str, since: Option<&str>) -> String {
    let since = match since.filter(|s| s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit())) {
        Some(s) => format!("{}-{}-{}", &s[..4], &s[4..6], &s[6..]),
        None => "1900-01-01".to_owned(),
    };
    let mut url = reqwest::Url::parse(REPORT_URL).expect("stały adres");
    url.query_pairs_mut()
        .append_pair("login", login)
        .append_pair("password", password)
        .append_pair("qso_query", "1")
        .append_pair("qso_qsl", "yes")
        .append_pair("qso_qsldetail", "yes")
        .append_pair("qso_qslsince", &since);
    url.to_string()
}

/// Odpowiedź raportu: ADIF (z `<eoh>`), strona z błędnym loginem albo inna strona (D5).
pub fn parse_report(resp: &Response) -> Result<Vec<u8>, ServiceError> {
    if resp.status != 200 {
        return Err(ServiceError::Server(resp.status));
    }
    let text = String::from_utf8_lossy(&resp.body).to_ascii_lowercase();
    if text.contains("<eoh>") {
        Ok(resp.body.clone())
    } else if text.contains("username/password incorrect") {
        Err(ServiceError::AuthRejected)
    } else {
        Err(ServiceError::Protocol("the LoTW reply is not an ADIF report".into()))
    }
}

/// Pobieranie raportu potwierdzeń LoTW; działa bez TQSL, bo nie wymaga podpisu.
pub struct LotwReport {
    pub login: String,
    pub password: crate::secret::Secret,
    pub transport: Arc<dyn Transport>,
    pub log: Sink,
}

impl LotwReport {
    pub fn new(settings: &crate::settings::LotwSettings) -> Self {
        Self {
            login: settings.login.login.trim().to_owned(),
            password: settings.login.password.clone(),
            transport: transport(),
            log: Arc::new(crate::services::log),
        }
    }
}

impl crate::services::ConfirmationSource for LotwReport {
    fn source(&self) -> oxilog_core::qsl::QslSource {
        oxilog_core::qsl::QslSource::Lotw
    }

    fn download(&self, since: Option<String>) -> BoxFuture<Result<Vec<u8>, ServiceError>> {
        let url = report_url(&self.login, self.password.expose().unwrap_or_default(), since.as_deref());
        let (transport, log) = (self.transport.clone(), self.log.clone());
        Box::pin(async move {
            log(&[crate::services::request_entry(crate::services::ServiceId::Lotw, "GET", &url)]);
            let data = parse_report(&transport.get(url).await?)?;
            let records = String::from_utf8_lossy(&data).to_ascii_lowercase().matches("<eor>").count();
            log(&[LogEntry::new(crate::applog::Level::Debug, format!("LoTW: report has {records} record(s)"))]);
            Ok(data)
        })
    }
}

/// Transport programu; w testach atrapa włączona w tym wątku przez `upload_tests::install`.
fn transport() -> Arc<dyn Transport> {
    #[cfg(test)]
    if let Some(t) = upload_tests::FAKE.with(|f| f.borrow().clone()) {
        return t;
    }
    Arc::new(Https)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use oxilog_tqsl::fake::FakeEngine;

    /// Kopia próbek plików TQSL z crate `tqsl`: „Dom” (SP9ABC), „Działka” (SP9ABC/P) i „Wyspa”
    /// (SP9ABC, IOTA) z ważnym certyfikatem i plikiem klucza (w próbkach SP9ABC/P celowo nie ma
    /// klucza) oraz „Bez certyfikatu” (SP9ZZZ).
    pub fn sample_data() -> PathBuf {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tqsl/tests/data/tqsldir");
        let dir = std::env::temp_dir().join(format!("oxilog-tqsl-sample-{}-{n}", std::process::id()));
        std::fs::create_dir_all(dir.join("certs")).unwrap();
        std::fs::create_dir_all(dir.join("keys")).unwrap();
        for f in ["station_data", "certs/user", "keys/SP9ABC"] {
            std::fs::copy(src.join(f), dir.join(f)).unwrap();
        }
        std::fs::write(dir.join("keys/SP9ABC_P"), "placeholder, not a key").unwrap();
        dir
    }

    /// TQSL na atrapie (podpisuje jedno QSO): „zainstalowany” w typowym miejscu (`installed_in: None`) albo tylko we
    /// wskazanym katalogu.
    pub fn fake_env(installed_in: Option<PathBuf>, data_dir: PathBuf) -> TqslEnv {
        let open: Opener = Arc::new(move |dir: Option<&Path>| {
            if dir.map(Path::to_path_buf) == installed_in {
                let path = dir.map_or_else(|| PathBuf::from("/fake/libtqsllib"), |d| d.join("libtqsllib"));
                Ok(Tqsl::with_engine(path, Box::new(FakeEngine::new([oxilog_tqsl::fake::FakeEvent::Signed]))))
            } else {
                Err(OpenError::NotFound { searched: Vec::new() })
            }
        });
        TqslEnv { open, data_dir: Some(data_dir) }
    }

    #[test]
    fn stany_sekcji() {
        let p = probe(&fake_env(None, sample_data()), None);
        let found: Vec<_> = p.locations.iter().map(|l| (l.location.name.as_str(), l.has_certificate())).collect();
        assert_eq!(found, [("Dom", true), ("Działka", true), ("Bez certyfikatu", false), ("Wyspa", true)]);
        assert_eq!(p.status(), LotwStatus::Ready);
        assert!(p.ready().is_some());

        let none = probe(&fake_env(Some("/inny".into()), sample_data()), None);
        assert_eq!(none.status(), LotwStatus::NoTqsl);
        let in_dir = probe(&fake_env(None, sample_data()), Some("/pusty".into()));
        assert_eq!(in_dir.status(), LotwStatus::NotInDir);
        let mut no_cert = p.clone();
        no_cert.locations.retain(|l| !l.has_certificate());
        assert_eq!(no_cert.status(), LotwStatus::NoCertificate);
        assert!(no_cert.ready().is_none());
        no_cert.locations.clear();
        assert_eq!(no_cert.status(), LotwStatus::NoLocations);
    }

    /// Wpisy Dziennika o stanie TQSL: INFO z wersją, sposobem użycia i liczbą lokalizacji albo
    /// ERROR z przyczyną (scenariusz „Brak TQSL”).
    #[test]
    fn wpisy_stanu_tqsl() {
        use crate::applog::Level;
        let entries = |p: &TqslProbe| p.log_entries().into_iter().map(|e| (e.level, e.text)).collect::<Vec<_>>();
        let ok = probe(&fake_env(None, sample_data()), None);
        assert_eq!(
            entries(&ok),
            [(Level::Info, "LoTW: using TQSL 2.8.8 through its library (/fake/libtqsllib); 4 station location(s), 3 with a valid certificate".to_owned())]
        );
        let none = probe(&fake_env(Some("/inny".into()), sample_data()), None);
        assert_eq!(entries(&none), [(Level::Error, "LoTW: TQSL is not installed in the usual locations; uploading to LoTW is not available".to_owned())]);
        let in_dir = probe(&fake_env(None, sample_data()), Some("/pusty".into()));
        assert_eq!(entries(&in_dir)[0], (Level::Error, "LoTW: TQSL not found in /pusty; uploading to LoTW is not available".to_owned()));
        let data = sample_data();
        std::fs::write(data.join("station_data"), "<StationDataFile><StationData").unwrap();
        let broken = entries(&probe(&fake_env(None, data), None));
        assert_eq!(broken.len(), 2);
        assert!(broken[1].0 == Level::Error && broken[1].1.starts_with("LoTW: cannot read the TQSL data files: invalid station locations"), "{broken:?}");
    }

    /// Scenariusz „Lista lokalizacji”: dane lokalizacji w zapisie pól TQSL.
    #[test]
    fn opis_lokalizacji() {
        let p = probe(&fake_env(None, sample_data()), None);
        let text: Vec<_> = p.locations.iter().map(|l| StationData::of_location(&l.location).describe()).collect();
        assert_eq!(text[0], "CALL SP9ABC, GRIDSQUARE KN09ab, DXCC 269, CQZ 15, ITUZ 28, IOTA —");
        assert_eq!(text[3], "CALL SP9ABC, GRIDSQUARE JO94, DXCC 269, CQZ 15, ITUZ 28, IOTA EU-024");
        let usa = Location { call: "W1AW".into(), dxcc: 291, state: "CT".into(), ..Location::default() };
        assert_eq!(StationData::of_location(&usa).describe(), "CALL W1AW, GRIDSQUARE —, DXCC 291, CQZ —, ITUZ —, IOTA —, US_STATE CT, US_COUNTY —");
    }
}

#[cfg(test)]
pub mod upload_tests {
    use std::cell::RefCell;
    use std::sync::Mutex;

    use oxilog_tqsl::fake::{FakeEngine, FakeEvent};

    use super::*;
    use crate::secret::Secret;

    thread_local! {
        pub static FAKE: RefCell<Option<Arc<dyn Transport>>> = const { RefCell::new(None) };
    }

    /// Atrapa LoTW: kolejne odpowiedzi i zapis wysłanych plików.
    #[derive(Default)]
    pub struct FakeTransport {
        pub replies: Mutex<Vec<Result<Response, ServiceError>>>,
        pub sent: Mutex<Vec<(String, Vec<u8>)>>,
        pub gets: Mutex<Vec<String>>,
    }

    impl Transport for FakeTransport {
        fn post_file(&self, url: String, file: Vec<u8>) -> BoxFuture<Result<Response, ServiceError>> {
            self.sent.lock().unwrap().push((url, file));
            let r = self.replies.lock().unwrap().remove(0);
            Box::pin(async move { r })
        }

        fn get(&self, url: String) -> BoxFuture<Result<Response, ServiceError>> {
            self.gets.lock().unwrap().push(url);
            let r = self.replies.lock().unwrap().remove(0);
            Box::pin(async move { r })
        }
    }

    /// Włącza atrapę LoTW w tym wątku (konto z ustawień programu używa jej zamiast HTTPS).
    pub fn install(replies: Vec<Result<Response, ServiceError>>) -> Arc<FakeTransport> {
        let fake = Arc::new(FakeTransport { replies: Mutex::new(replies), ..Default::default() });
        FAKE.with(|f| *f.borrow_mut() = Some(fake.clone() as Arc<dyn Transport>));
        fake
    }

    pub fn sample(name: &str) -> Response {
        let body = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/lotw").join(name)).unwrap();
        Response { status: 200, body }
    }

    fn date(y: u16, m: u8, d: u8) -> Date {
        Date::new(y, m, d).unwrap()
    }

    /// Lokalizacja z DXCC 269 i strefami CQ 15, ITU 28.
    pub fn loc(name: &str, call: &str, grid: &str) -> Location {
        Location { name: name.into(), call: call.into(), grid: grid.into(), dxcc: 269, cqz: Some(15), ituz: Some(28), ..Location::default() }
    }

    pub fn location() -> Location {
        loc("Dom", "SP9ABC", "KN09ab")
    }

    pub fn certificate(call: &str) -> Certificate {
        Certificate {
            call: call.into(),
            dxcc: 269,
            qso_from: date(2020, 1, 1),
            qso_to: date(2035, 12, 31),
            valid_from: date(2023, 1, 1),
            valid_to: date(2035, 12, 31),
            has_key: true,
        }
    }

    /// Lokalizacja z certyfikatem jej znaku.
    pub fn with_cert(l: Location) -> LotwLocation {
        LotwLocation { certificates: vec![certificate(&l.call)], location: l }
    }

    /// „Dom” (SP9ABC, KN09ab) i „Działka” (SP9ABC/P, KO00cd), obie z certyfikatem.
    pub fn two_locations() -> Vec<LotwLocation> {
        vec![with_cert(location()), with_cert(loc("Działka", "SP9ABC/P", "KO00cd"))]
    }

    /// QSO stacji SP9ABC z DXCC 269 i strefami CQ 15, ITU 28 (dane lokalizacji „Dom” bez lokatora).
    pub fn qso(call: &str, time: &str, grid: Option<&str>) -> QsoForUpload {
        let mut q = crate::clublog::tests::qso(call);
        q.qso_time = time.to_owned();
        q.station = oxilog_core::values::StationValues::new();
        for (c, v) in [("station_call", oxilog_core::Value::from("SP9ABC")), ("my_dxcc", 269i64.into()), ("my_cq_zone", 15i64.into()), ("my_itu_zone", 28i64.into())] {
            q.station.set(c, v).unwrap();
        }
        if let Some(g) = grid {
            q.station.set("my_grid", g).unwrap();
        }
        q
    }

    /// Zmiana pola stacji QSO (pusty tekst usuwa wartość).
    pub fn set(mut q: QsoForUpload, column: &str, value: impl Into<oxilog_core::Value>) -> QsoForUpload {
        q.station.set(column, value).unwrap();
        q
    }

    type Logged = Arc<Mutex<Vec<LogEntry>>>;

    fn uploader_at(tqsl: Tqsl, locations: Vec<LotwLocation>, password: &str, transport: Arc<FakeTransport>) -> (LotwUploader, Logged) {
        let logged: Logged = Arc::default();
        let sink = logged.clone();
        let u = LotwUploader {
            tqsl,
            locations,
            key_password: Secret::new(password),
            transport,
            log: Arc::new(move |e: &[LogEntry]| sink.lock().unwrap().extend_from_slice(e)),
        };
        (u, logged)
    }

    fn uploader(tqsl: Tqsl, password: &str, transport: Arc<FakeTransport>) -> (LotwUploader, Logged) {
        uploader_at(tqsl, vec![with_cert(location())], password, transport)
    }

    fn results(o: &UploadOutcome) -> Vec<QsoResult> {
        o.results.iter().map(|(_, r)| r.clone()).collect()
    }

    fn texts(logged: &Logged) -> Vec<String> {
        logged.lock().unwrap().iter().map(|e| e.text.clone()).collect()
    }

    /// Wynik doboru: nazwa lokalizacji albo odrzucenie.
    fn pick(locations: &[LotwLocation], q: &QsoForUpload) -> Result<String, QsoResult> {
        assign(locations, q).map(|i| locations[i].location.name.clone())
    }

    const T: &str = "2026-12-20T10:00:00Z";

    /// Scenariusze „Dwie lokalizacje”, „Lokator 4-znakowy w QSO” i „Lokator 6-znakowy w QSO przy
    /// 4-znakowym w lokalizacji”.
    #[test]
    fn dobor_lokalizacji_i_lokator() {
        let two = two_locations();
        assert_eq!(pick(&two, &qso("DL1ABC", T, Some("KN09ab"))), Ok("Dom".into()));
        let portable = set(qso("DL1ABC", T, Some("KO00cd")), "station_call", "sp9abc/p");
        assert_eq!(pick(&two, &portable), Ok("Działka".into()));
        assert_eq!(pick(&two, &qso("DL1ABC", T, Some("KN09"))), Ok("Dom".into()), "FT8: 4 znaki w QSO");
        assert_eq!(pick(&two, &qso("DL1ABC", T, Some("kn09AB"))), Ok("Dom".into()), "wielkość liter");
        assert!(matches!(pick(&two, &qso("DL1ABC", T, Some("KN09ac"))), Err(QsoResult::Unmatched(_))));
        assert!(matches!(pick(&two, &qso("DL1ABC", T, None)), Err(QsoResult::Unmatched(_))), "QSO bez lokatora");

        let short = [with_cert(loc("Krótki", "SP9ABC", "KN09"))];
        assert_eq!(
            pick(&short, &qso("DL1ABC", T, Some("KN09ab"))),
            Err(QsoResult::Unmatched("CALL SP9ABC, GRIDSQUARE KN09AB, DXCC 269, CQZ 15, ITUZ 28, IOTA —".into()))
        );
        assert_eq!(pick(&short, &qso("DL1ABC", T, Some("KN09"))), Ok("Krótki".into()));
    }

    /// Scenariusze „Pole lokalizacji puste w QSO” i „Pole puste w lokalizacji”.
    #[test]
    fn puste_pola() {
        let island = [with_cert(Location { iota: "EU-024".into(), ..loc("Wyspa", "SP9ABC", "JO94") })];
        let q = qso("DL1ABC", T, Some("JO94"));
        assert_eq!(pick(&island, &q), Err(QsoResult::Unmatched("CALL SP9ABC, GRIDSQUARE JO94, DXCC 269, CQZ 15, ITUZ 28, IOTA —".into())));
        assert_eq!(pick(&island, &set(q.clone(), "my_iota", "eu-024")), Ok("Wyspa".into()));
        assert!(matches!(pick(&island, &set(q, "my_iota", "EU-001")), Err(QsoResult::Unmatched(_))));

        let bare = [with_cert(Location { cqz: None, ituz: None, dxcc: 0, ..location() })];
        assert_eq!(pick(&bare, &qso("DL1ABC", T, Some("KN09ab"))), Ok("Dom".into()), "strefy i DXCC tylko w QSO");
        let mut q = qso("DL1ABC", T, Some("KN09ab"));
        q.station.remove("my_cq_zone");
        assert!(matches!(pick(&[with_cert(location())], &q), Err(QsoResult::Unmatched(_))), "strefa CQ ustawiona tylko w lokalizacji");
        q.station.remove("station_call");
        assert!(matches!(pick(&bare, &q), Err(QsoResult::Unmatched(_))), "znak stacji zawsze wymagany");
    }

    /// Scenariusz „Kilka pasujących lokalizacji”, certyfikat lokalizacji i okres QSO certyfikatu.
    #[test]
    fn kilka_lokalizacji_i_certyfikat() {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let twins = [with_cert(location()), with_cert(Location { name: "Dom 2".into(), ..location() })];
        match pick(&twins, &qso("DL1ABC", T, Some("KN09ab"))) {
            Err(QsoResult::Rejected(why)) => assert!(why.contains("Dom, Dom 2"), "{why}"),
            other => panic!("{other:?}"),
        }
        let no_cert = [LotwLocation { location: location(), certificates: Vec::new() }];
        match pick(&no_cert, &qso("DL1ABC", T, Some("KN09ab"))) {
            Err(QsoResult::Rejected(why)) => assert!(why.contains("„Dom”") && why.contains("certyfikatu"), "{why}"),
            other => panic!("{other:?}"),
        }
        let one = [with_cert(location())];
        let at = |time: &str| pick(&one, &qso("DL1ABC", time, Some("KN09ab")));
        match at("2019-06-01T10:00:00Z") {
            Err(QsoResult::Rejected(why)) => assert!(why.contains("2020-01-01 – 2035-12-31"), "{why}"),
            other => panic!("{other:?}"),
        }
        assert_eq!(at("2020-01-01T00:00:00Z"), Ok("Dom".into()), "pierwszy dzień okresu");
        assert_eq!(at("2035-12-31T23:59:00Z"), Ok("Dom".into()), "ostatni dzień okresu");
        assert!(at("2036-01-01T00:00:00Z").is_err(), "dzień po okresie");
        assert!(matches!(at("bez daty"), Err(QsoResult::Rejected(_))));

        // Dwa certyfikaty tego samego znaku: wybór według daty QSO.
        let old = Certificate { qso_from: date(2010, 1, 1), qso_to: date(2019, 12, 31), ..certificate("SP9ABC") };
        let both = [LotwLocation { location: location(), certificates: vec![old, certificate("SP9ABC")] }];
        assert_eq!(pick(&both, &qso("DL1ABC", "2015-03-01T10:00:00Z", Some("KN09ab"))), Ok("Dom".into()));
        assert_eq!(both[0].certificate_on(date(2015, 3, 1)).unwrap().qso_to, date(2019, 12, 31));
    }

    /// Stan i powiat w podmiotach DXCC, w których sprawdza je TQSL, i zamiany kodów TQSL.
    #[test]
    fn stan_i_powiat() {
        let us = Location { dxcc: 291, state: "CT".into(), county: "Hartford".into(), cqz: None, ituz: None, ..loc("USA", "W1AW", "") };
        let q = set(set(set(qso("K1ABC", T, None), "station_call", "W1AW"), "my_dxcc", 291i64), "my_state", "CT");
        assert!(matches!(pick(&[with_cert(us.clone())], &q), Err(QsoResult::Unmatched(c)) if c.ends_with("US_STATE CT, US_COUNTY —")));
        assert_eq!(pick(&[with_cert(us.clone())], &set(q.clone(), "my_cnty", "CT,Hartford")), Ok("USA".into()));
        assert!(pick(&[with_cert(us)], &set(q, "my_cnty", "CT,Fairfield")).is_err());

        for (dxcc, field, qso_code, tqsl_code) in [(1, "CA", "QC", "PQ"), (1, "CA", "NL", "NF"), (15, "RU", "YR", "JA"), (54, "RU", "YN", "JN")] {
            let l = Location { dxcc, state: tqsl_code.into(), cqz: None, ituz: None, ..loc(field, "XX1XX", "") };
            let q = set(set(set(qso("K1ABC", T, None), "station_call", "XX1XX"), "my_dxcc", dxcc as i64), "my_state", qso_code);
            let mut q = q;
            q.station.remove("my_cq_zone");
            assert_eq!(pick(&[with_cert(l)], &q), Ok(field.into()), "{qso_code} → {tqsl_code}");
        }

        // Polska: TQSL nie sprawdza województwa, więc `my_state` nie ma znaczenia.
        assert_eq!(pick(&[with_cert(location())], &set(qso("DL1ABC", T, Some("KN09ab")), "my_state", "MA")), Ok("Dom".into()));
    }

    /// Scenariusze „Brak pasującej lokalizacji” i „Brakująca kombinacja w Dzienniku”: raport
    /// grupuje QSO według kombinacji, a Dziennik ma jeden wpis WARN na kombinację.
    #[tokio::test]
    async fn brakujace_kombinacje() {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let transport = Arc::new(FakeTransport::default());
        let (u, _) = uploader(Tqsl::with_engine("/fake", Box::new(FakeEngine::new([]))), "", transport.clone());
        let qsos: Vec<_> = (0..7).map(|i| qso(&format!("DL{i}ABC"), T, Some("JO90aa"))).collect();
        let out = u.upload(qsos.clone()).await.unwrap();
        assert!(transport.sent.lock().unwrap().is_empty());
        let pending = oxilog_core::PendingUploads { qsos, ..Default::default() };
        let (report, uploaded) = crate::services::upload_report(&pending, &out);
        assert!(uploaded.is_empty(), "QSO zostają „do wysłania”");
        let combo = "CALL SP9ABC, GRIDSQUARE JO90AA, DXCC 269, CQZ 15, ITUZ 28, IOTA —";
        assert_eq!(report.unmatched.iter().map(|(c, n)| (c.as_str(), *n)).collect::<Vec<_>>(), [(combo, 7)]);
        let lines = report.lines();
        assert!(lines.contains(&tr!("report-upload-rejected", count = 7)), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains(combo) && l.ends_with("7 QSO")), "{lines:?}");
        let warn = report.warnings(crate::services::ServiceId::Lotw);
        assert_eq!(warn.len(), 1);
        assert_eq!(warn[0].level, crate::applog::Level::Warn);
        assert_eq!(warn[0].text, format!("LoTW: no station location for {combo}: 7 QSO(s) not uploaded"));
    }

    /// QSO dwóch lokalizacji: dwa podpisy i dwa pliki, wszystkie QSO „wysłane”.
    #[tokio::test]
    async fn dwie_lokalizacje_dwa_pliki() {
        let fake = FakeEngine::new(vec![FakeEvent::Signed; 2]);
        let log = fake.log_handle();
        let ok = || Ok(sample("upload-accepted.html"));
        let transport = Arc::new(FakeTransport { replies: Mutex::new(vec![ok(), ok()]), ..Default::default() });
        let (u, logged) = uploader_at(Tqsl::with_engine("/fake", Box::new(fake)), two_locations(), "", transport.clone());
        let qsos = vec![
            qso("DL1ABC", T, Some("KN09ab")),
            set(qso("DL2ABC", T, Some("KO00cd")), "station_call", "SP9ABC/P"),
            qso("DL3ABC", T, Some("KN09")),
        ];
        let out = u.upload(qsos.clone()).await.unwrap();
        assert_eq!(out.interrupted, None);
        let by_id: std::collections::HashMap<_, _> = out.results.iter().cloned().collect();
        assert!(qsos.iter().all(|q| by_id.get(&q.id) == Some(&QsoResult::Accepted)), "{out:?}");
        assert_eq!(transport.sent.lock().unwrap().len(), 2);
        let calls = log.lock().unwrap().clone();
        let begins: Vec<_> = calls.iter().filter(|c| c.starts_with("begin ")).collect();
        assert_eq!(begins, ["begin Dom", "begin Działka"]);
        assert_eq!(calls.iter().filter(|c| *c == "commit").count(), 2, "{calls:?}");
        let text = texts(&logged);
        assert!(text.iter().any(|t| t.contains("signing 2 QSO(s)") && t.contains("\"Dom\"")), "{text:?}");
        assert!(text.iter().any(|t| t.contains("signing 1 QSO(s)") && t.contains("\"Działka\" (SP9ABC/P)")), "{text:?}");
    }

    /// Scenariusz „Błąd sieci przy drugim pliku”: QSO pierwszej lokalizacji „wysłane”, drugiej
    /// bez zmian, podpis drugiego pliku wycofany.
    #[tokio::test]
    async fn blad_drugiego_pliku() {
        let fake = FakeEngine::new([FakeEvent::Signed]);
        let log = fake.log_handle();
        let replies = vec![Ok(sample("upload-accepted.html")), Err(ServiceError::Timeout)];
        let transport = Arc::new(FakeTransport { replies: Mutex::new(replies), ..Default::default() });
        let (u, _) = uploader_at(Tqsl::with_engine("/fake", Box::new(fake)), two_locations(), "", transport);
        let qsos = vec![qso("DL1ABC", T, Some("KN09ab")), set(qso("DL2ABC", T, Some("KO00cd")), "station_call", "SP9ABC/P")];
        let out = u.upload(qsos.clone()).await.unwrap();
        assert_eq!(out.interrupted, Some(ServiceError::Timeout));
        assert_eq!(out.results, vec![(qsos[0].id, QsoResult::Accepted)]);
        let calls = log.lock().unwrap().clone();
        assert_eq!(calls.iter().filter(|c| *c == "commit" || *c == "rollback").collect::<Vec<_>>(), ["commit", "rollback"]);
        let pending = oxilog_core::PendingUploads { qsos: qsos.clone(), ..Default::default() };
        let (report, uploaded) = crate::services::upload_report(&pending, &out);
        assert_eq!((uploaded, report.not_sent), (vec![qsos[0].id], 1));
    }

    #[test]
    fn odpowiedzi_lotw() {
        assert_eq!(parse_reply(&sample("upload-accepted.html")), Ok(UploadReply { accepted: true, message: "File queued for processing".into() }));
        assert_eq!(
            parse_reply(&sample("upload-rejected.html")),
            Ok(UploadReply { accepted: false, message: "File does not appear to be a TrustedQSL file".into() })
        );
        assert_eq!(parse_reply(&Response { status: 503, body: Vec::new() }), Err(ServiceError::Server(503)));
        assert!(matches!(parse_reply(&Response { status: 200, body: b"<html>?</html>".to_vec() }), Err(ServiceError::Protocol(_))));
        let multi = Response { status: 200, body: b"<!-- .UPL.  accepted -->\n<!-- .UPLMESSAGE. Line one\nline two -->".to_vec() };
        assert_eq!(parse_reply(&multi).unwrap().message, "Line one line two");
    }

    /// Rekord dla TQSL: pola QSO i dane stacji do sprawdzenia w trybie „zgłaszaj” (D2).
    #[test]
    fn rekord_dla_tqsl() {
        let q = set(set(qso("DL1ABC", "2024-06-01T10:02:00Z", Some("KN09ab")), "my_iota", "EU-024"), "my_cnty", "Krakow");
        let r = record(&q);
        assert!(r.starts_with("<CALL:6>DL1ABC") && r.contains("<QSO_DATE:8>20240601") && r.contains("<MODE:2>CW"), "{r}");
        for field in ["<STATION_CALLSIGN:6>SP9ABC", "<MY_GRIDSQUARE:6>KN09AB", "<MY_DXCC:3>269", "<MY_CQ_ZONE:2>15", "<MY_ITU_ZONE:2>28", "<MY_IOTA:6>EU-024", "<MY_CNTY:6>Krakow"] {
            assert!(r.contains(field), "{field}: {r}");
        }
        assert!(!r.contains("EOR") && !r.contains("NAME") && !r.contains("<GRIDSQUARE"), "{r}");
    }

    /// QSO satelitarne na 2M z pasmem odbioru 70CM.
    fn sat(call: &str, name: Option<&str>) -> QsoForUpload {
        let mut q = qso(call, T, Some("KN09ab"));
        q.band = Some("2M".into());
        q.freq_hz = None;
        q.prop.prop_mode = Some("SAT".into());
        q.prop.sat_name = name.map(str::to_owned);
        q.prop.band_rx = Some("70CM".into());
        q
    }

    /// add-vucc-award, scenariusz „Wysłanie łączności satelitarnej”.
    #[test]
    fn rekord_satelitarny() {
        let mut q = sat("DL1ABC", Some("RS-44"));
        q.prop.freq_rx = Some(435_650_000);
        q.prop.vucc_grids = Some("JO90,JO91".into());
        let r = record(&q);
        for field in ["<PROP_MODE:3>SAT", "<SAT_NAME:5>RS-44", "<BAND:2>2m", "<BAND_RX:4>70cm", "<FREQ_RX:6>435.65"] {
            assert!(r.contains(field), "{field}: {r}");
        }
        assert!(!r.contains("VUCC_GRIDS"), "{r}");
    }

    /// add-vucc-award D10: raport wysyłki z atrapą tqsllib, która nie zna satelity „XYZ”.
    async fn upload_sat(qsos: &[QsoForUpload], replies: usize) -> (Result<UploadOutcome, ServiceError>, Vec<String>, usize) {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let fake = FakeEngine::new(vec![FakeEvent::Signed; 3]).with_refused("XYZ", "Unknown satellite: XYZ");
        let log = fake.log_handle();
        let replies = (0..replies).map(|_| Ok(sample("upload-accepted.html"))).collect();
        let transport = Arc::new(FakeTransport { replies: Mutex::new(replies), ..Default::default() });
        let (u, _) = uploader(Tqsl::with_engine("/fake", Box::new(fake)), "", transport.clone());
        let out = u.upload(qsos.to_vec()).await;
        let calls = log.lock().unwrap().clone();
        let sent = transport.sent.lock().unwrap().len();
        (out, calls, sent)
    }

    fn by_qso(qsos: &[QsoForUpload], out: &UploadOutcome) -> Vec<QsoResult> {
        assert_eq!(out.results.len(), qsos.len(), "jeden wynik na QSO");
        qsos.iter().map(|q| out.results.iter().find(|(id, _)| *id == q.id).unwrap().1.clone()).collect()
    }

    /// Scenariusz „Brak nazwy satelity” i nazwa satelity bez propagacji SAT: bez podpisu.
    #[tokio::test]
    async fn niepelne_qso_satelitarne() {
        let mut named = qso("DL3ABC", T, Some("KN09ab"));
        named.prop.sat_name = Some("RS-44".into());
        let qsos = [qso("DL1ABC", T, Some("KN09ab")), sat("DL2ABC", None), named, sat("DL4ABC", Some("RS-44"))];
        let (out, calls, sent) = upload_sat(&qsos, 1).await;
        let out = out.unwrap();
        let rejected = |key: &str| QsoResult::Rejected(tr!(key));
        let want = [QsoResult::Accepted, rejected("lotw-reject-sat-no-name"), rejected("lotw-reject-sat-no-mode"), QsoResult::Accepted];
        assert_eq!(by_qso(&qsos, &out), want);
        assert_eq!((calls.iter().filter(|c| c.starts_with("begin ")).count(), sent), (1, 1), "jeden podpis: {calls:?}");
        let pending = oxilog_core::PendingUploads { qsos: qsos.to_vec(), ..Default::default() };
        let (report, uploaded) = crate::services::upload_report(&pending, &out);
        assert_eq!(uploaded, [qsos[0].id, qsos[3].id]);
        assert!(report.lines().iter().any(|l| l.contains("DL2ABC") && l.contains(&tr!("lotw-reject-sat-no-name"))), "{:?}", report.lines());
    }

    /// Scenariusz „Satelita nieznany TQSL”: odpada jedno QSO, reszta podpisana od nowa.
    #[tokio::test]
    async fn nieznany_satelita() {
        let qsos = [qso("DL1ABC", T, Some("KN09ab")), sat("DL2ABC", Some("XYZ")), qso("DL3ABC", T, Some("KN09ab"))];
        let refused = QsoResult::Rejected("TQSL nie podpisał QSO: Unknown satellite: XYZ".into());
        let (out, calls, sent) = upload_sat(&qsos, 1).await;
        assert_eq!(by_qso(&qsos, &out.unwrap()), [QsoResult::Accepted, refused.clone(), QsoResult::Accepted]);
        assert_eq!(sent, 1);
        let ends: Vec<_> = calls.iter().filter(|c| *c == "commit" || *c == "rollback").collect();
        assert_eq!(ends, ["rollback", "commit"], "{calls:?}");
        // Nie zostało żadne QSO: bez kolejnego podpisu i bez wysyłki.
        let qsos = [sat("DL1ABC", Some("XYZ")), sat("DL2ABC", Some("XYZ-2"))];
        let (out, calls, sent) = upload_sat(&qsos, 0).await;
        assert_eq!(by_qso(&qsos, &out.unwrap()), [refused.clone(), refused]);
        assert_eq!((calls.iter().filter(|c| c.starts_with("begin ")).count(), sent), (2, 0), "{calls:?}");
    }

    /// Błąd tqsllib przy zwykłym QSO przerywa wysyłkę jak dotąd.
    #[tokio::test]
    async fn blad_zwyklego_qso_bez_zmian() {
        let qsos = [sat("DL1ABC", Some("RS-44")), qso("XYZ1A", T, Some("KN09ab"))];
        let (out, calls, sent) = upload_sat(&qsos, 0).await;
        assert!(matches!(&out, Err(ServiceError::Signing(m)) if m.contains("Unknown satellite")), "{out:?}");
        assert_eq!((calls.iter().filter(|c| c.starts_with("begin ")).count(), sent), (1, 0));
    }

    /// Windows: QSO bez nazwy satelity nie trafia do `tqsl`, a satelitę nieznanego TQSL opisuje
    /// wyjście programu; pozostałe QSO są wysłane.
    #[cfg(unix)]
    #[tokio::test]
    async fn windows_qso_satelitarne() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("oxilog-fake-tqsl-sat-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("tqsl");
        // Atrapa zachowuje przekazany plik ADIF.
        std::fs::write(&exe, "#!/bin/sh\nd=$(dirname \"$0\")\nfor a in \"$@\"; do case \"$a\" in *.adi) cat \"$a\" > \"$d/adif\";; esac; done\ncat \"$d/stderr\" >&2\nexit 9\n").unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        let stderr = "TQSL Version 2.8.8 [v2.8.8]\r\n\
            Unknown satellite on line 4\r\nCALL: DL2ABC\r\nBAND: 2M\r\nMODE: CW\r\nQSO_DATE: 20261220\r\nTIME_ON: 100000\r\n\r\n\
            Final Status: Some QSOs suppressed(9)\r\n";
        std::fs::write(dir.join("stderr"), stderr).unwrap();
        let qsos = [qso("DL1ABC", T, Some("KN09ab")), sat("DL2ABC", Some("XYZ")), sat("DL3ABC", None)];
        let (u, _) = uploader(Tqsl::with_cli(&exe, "2.8.8"), "", Arc::new(FakeTransport::default()));
        let r = by_qso(&qsos, &u.upload(qsos.to_vec()).await.unwrap());
        assert_eq!(r[0], QsoResult::Accepted);
        assert!(matches!(&r[1], QsoResult::Rejected(m) if m.contains("Unknown satellite")), "{r:?}");
        assert_eq!(r[2], QsoResult::Rejected(tr!("lotw-reject-sat-no-name")));
        let adif = std::fs::read_to_string(dir.join("adif")).unwrap();
        assert!(adif.contains("DL1ABC") && adif.contains("<SAT_NAME:3>XYZ") && !adif.contains("DL3ABC"), "{adif}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Scenariusz „Przyjęty plik”: 12 QSO podpisanych, plik przyjęty, baza duplikatów zatwierdzona.
    #[tokio::test]
    async fn przyjety_plik() {
        let fake = FakeEngine::new(vec![FakeEvent::Signed; 12]);
        let log = fake.log_handle();
        let transport = Arc::new(FakeTransport { replies: Mutex::new(vec![Ok(sample("upload-accepted.html"))]), ..Default::default() });
        let (u, logged) = uploader(Tqsl::with_engine("/fake", Box::new(fake)), "", transport.clone());
        let qsos: Vec<_> = (0..12).map(|i| qso(&format!("DL{i}ABC"), T, Some("KN09ab"))).collect();
        let out = u.upload(qsos).await.unwrap();
        assert_eq!(results(&out), vec![QsoResult::Accepted; 12]);
        let sent = transport.sent.lock().unwrap();
        assert_eq!(sent[0].0, UPLOAD_URL);
        assert_eq!(&sent[0].1[..2], &[0x1f, 0x8b], "plik .tq8 w gzip");
        let calls = log.lock().unwrap().clone();
        assert!(calls.contains(&"commit".to_owned()) && !calls.contains(&"rollback".to_owned()), "{calls:?}");
        let text: Vec<_> = logged.lock().unwrap().iter().map(|e| e.text.clone()).collect();
        assert!(text.iter().any(|t| t.contains("TQSL 2.8.8") && t.contains("\"Dom\"")), "{text:?}");
        assert!(text.iter().any(|t| t == "LoTW: upload accepted: File queued for processing"), "{text:?}");
    }

    /// Plik odrzucony: QSO z przyczyną LoTW, bez stanu „wysłane”, podpis wycofany z bazy TQSL.
    #[tokio::test]
    async fn odrzucony_plik() {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let fake = FakeEngine::new([FakeEvent::Signed, FakeEvent::Duplicate]);
        let log = fake.log_handle();
        let transport = Arc::new(FakeTransport { replies: Mutex::new(vec![Ok(sample("upload-rejected.html"))]), ..Default::default() });
        let (u, _) = uploader(Tqsl::with_engine("/fake", Box::new(fake)), "", transport);
        let qsos = vec![qso("DL1ABC", T, Some("KN09ab")), qso("DL2ABC", "2026-12-20T10:01:00Z", Some("KN09ab"))];
        let out = u.upload(qsos.clone()).await.unwrap();
        let r = results(&out);
        assert!(matches!(&r[0], QsoResult::Rejected(m) if m.contains("File does not appear to be a TrustedQSL file")), "{r:?}");
        assert_eq!(r[1], QsoResult::Present, "duplikat TQSL jest już w LoTW");
        let calls = log.lock().unwrap().clone();
        assert!(calls.contains(&"rollback".to_owned()) && !calls.contains(&"commit".to_owned()), "{calls:?}");
        let pending = oxilog_core::PendingUploads { qsos: qsos.clone(), ..Default::default() };
        let (_, uploaded) = crate::services::upload_report(&pending, &out);
        assert_eq!(uploaded, vec![qsos[1].id], "odrzucone QSO zostaje „do wysłania”");
    }

    /// Błąd sieci po podpisie: podpis wycofany, błąd serwisu.
    #[tokio::test]
    async fn blad_sieci_wycofuje() {
        let fake = FakeEngine::new([FakeEvent::Signed]);
        let log = fake.log_handle();
        let transport = Arc::new(FakeTransport { replies: Mutex::new(vec![Err(ServiceError::Timeout)]), ..Default::default() });
        let (u, _) = uploader(Tqsl::with_engine("/fake", Box::new(fake)), "", transport);
        assert_eq!(u.upload(vec![qso("DL1ABC", T, Some("KN09ab"))]).await, Err(ServiceError::Timeout));
        assert!(log.lock().unwrap().contains(&"rollback".to_owned()));
    }

    /// Scenariusz „Błędne hasło klucza”: nic nie jest wysyłane, błąd hasła klucza.
    #[tokio::test]
    async fn bledne_haslo_klucza() {
        let transport = Arc::new(FakeTransport::default());
        for password in ["zle", ""] {
            let fake = FakeEngine::new([FakeEvent::Signed]).with_password("tajne");
            let (u, logged) = uploader(Tqsl::with_engine("/fake", Box::new(fake)), password, transport.clone());
            assert_eq!(u.upload(vec![qso("DL1ABC", T, Some("KN09ab"))]).await, Err(ServiceError::KeyPassword));
            assert!(logged.lock().unwrap().iter().all(|e| !e.text.contains("zle")));
        }
        assert!(transport.sent.lock().unwrap().is_empty());
    }

    /// QSO odrzucone przed podpisem nie trafiają do TQSL; same duplikaty: nic nie jest wysyłane.
    #[tokio::test]
    async fn odrzucone_przed_podpisem_i_duplikaty() {
        let fake = FakeEngine::new([FakeEvent::Duplicate]);
        let transport = Arc::new(FakeTransport::default());
        let (u, _) = uploader(Tqsl::with_engine("/fake", Box::new(fake)), "", transport.clone());
        let qsos = vec![qso("DL1ABC", "2019-06-01T10:00:00Z", Some("KN09ab")), qso("DL2ABC", T, Some("KN09"))];
        let out = u.upload(qsos).await.unwrap();
        let r = results(&out);
        assert!(matches!(r[0], QsoResult::Rejected(_)));
        assert_eq!(r[1], QsoResult::Present);
        assert!(transport.sent.lock().unwrap().is_empty());
    }

    /// Windows: wynik `tqsl` według kodu wyjścia, gdy TQSL nie opisał żadnego QSO (atrapa programu `tqsl`).
    #[cfg(unix)]
    #[tokio::test]
    async fn windows_kody_tqsl() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("oxilog-fake-tqsl-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("tqsl");
        std::fs::write(&exe, "#!/bin/sh\nd=$(dirname \"$0\")\nprintf '%s\\n' \"$@\" > \"$d/args\"\necho \"message $(cat \"$d/code\")\" >&2\nexit $(cat \"$d/code\")\n").unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        let qsos = vec![qso("DL1ABC", T, Some("KN09ab")), qso("DL2ABC", "2026-12-20T10:01:00Z", Some("KN09ab"))];
        for (code, expect) in [
            (0, Ok(Some(QsoResult::Accepted))),
            (9, Ok(Some(QsoResult::Accepted))),
            // Kod 8 bez opisu QSO w wyjściu TQSL: QSO zostaje do wysłania (D6).
            (8, Ok(Some(QsoResult::Rejected(tr!("lotw-reject-tqsl-unknown"))))),
            (14, Ok(Some(QsoResult::Present))),
            (2, Ok(None)),
            (15, Err(ServiceError::KeyPassword)),
            (11, Err(ServiceError::Network("message 11".into()))),
            (10, Err(ServiceError::Signing("tqsl exit code 10 (command error (e.g. station location not found)): message 10".into()))),
        ] {
            std::fs::write(dir.join("code"), code.to_string()).unwrap();
            let (u, logged) = uploader(Tqsl::with_cli(&exe, "2.8.8"), "tajne", Arc::new(FakeTransport::default()));
            let out = u.upload(qsos.clone()).await;
            match (out, expect) {
                (Ok(o), Ok(Some(r))) => assert_eq!(results(&o), vec![r; 2], "kod {code}"),
                (Ok(o), Ok(None)) => assert!(results(&o).iter().all(|r| matches!(r, QsoResult::Rejected(m) if m.contains("message 2")))),
                (got, want) => assert_eq!(got.map(|_| ()), want.map(|_| ()), "kod {code}"),
            }
            let exit = logged.lock().unwrap().iter().find(|e| e.text.starts_with("LoTW: tqsl exit code")).cloned().unwrap();
            let meaning = oxilog_tqsl::cli::code_description(Some(code));
            assert!(exit.text.contains(&format!("{code} ({meaning})")), "kod i znaczenie: {}", exit.text);
            let level = if matches!(code, 10 | 11 | 15) { crate::applog::Level::Error } else if code == 2 { crate::applog::Level::Warn } else { crate::applog::Level::Info };
            assert_eq!(exit.level, level, "kod {code}");
            let args = std::fs::read_to_string(dir.join("args")).unwrap();
            assert!(args.contains("tajne"), "tqsl dostaje hasło klucza");
            assert!(args.contains("-f\nreport\n-l\nDom\n"), "tryb „zgłaszaj” i lokalizacja: {args}");
            let text: Vec<_> = logged.lock().unwrap().iter().map(|e| e.text.clone()).collect();
            assert!(text.iter().any(|t| t.contains("-p ***")), "{text:?}");
            assert!(text.iter().all(|t| !t.contains("tajne")), "{text:?}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Windows: stan każdego QSO z wyjścia `tqsl` (D6): duplikat „już obecne”, odrzucone przez
    /// TQSL zostaje do wysłania z przyczyną, reszta „wysłane”; przy kodzie 8 QSO bez opisu
    /// zostaje do wysłania. Wyjście jak z TQSL 2.8.8 w spike'u 1.5.
    #[cfg(unix)]
    #[tokio::test]
    async fn windows_pominiete_qso() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("oxilog-fake-tqsl-skip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("tqsl");
        std::fs::write(&exe, "#!/bin/sh\nd=$(dirname \"$0\")\ndiag=$(printf '%s\\n' \"$@\" | sed -n '/^-t$/{n;p;}')\ncat \"$d/diag\" > \"$diag\"\ncat \"$d/stderr\" >&2\nexit $(cat \"$d/code\")\n").unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        let (new, dup, bad) = (qso("DL1ABC", T, Some("KN09ab")), qso("DL2ABC", "2026-12-20T10:01:00Z", Some("KN09ab")), qso("DL3ABC", "2026-12-20T10:02:30Z", Some("KN09ab")));
        let stderr = "TQSL Version 2.8.8 [v2.8.8]\r\n\
            Wykryto wcześniej podpisane QSO w linii 4\r\nCALL: DL2ABC\r\nBAND: 20M\r\nMODE: CW\r\nQSO_DATE: 20261220\r\nTIME_ON: 100100\r\n\r\n\
            Nieprawidłowa emisja w linii 5\r\nCALL: DL3ABC\r\nBAND: 20M\r\nMODE: CW\r\nQSO_DATE: 20261220\r\nTIME_ON: 100230\r\n\r\n\
            Final Status: Some QSOs suppressed(9)\r\n";
        std::fs::write(dir.join("stderr"), stderr).unwrap();
        std::fs::write(dir.join("diag"), "x tqsl_getConverterGABBI: Duplicate QSO dupekey=SP9ABC20MDL2ABCCW2026-12-2010:01:00Z\n").unwrap();
        let ids = [new.id, dup.id, bad.id];
        for (code, want) in [
            (9, [QsoResult::Accepted, QsoResult::Present, QsoResult::Rejected(tr!("lotw-reject-tqsl", reason = "Nieprawidłowa emisja"))]),
            (8, [QsoResult::Rejected(tr!("lotw-reject-tqsl-unknown")), QsoResult::Present, QsoResult::Rejected(tr!("lotw-reject-tqsl", reason = "Nieprawidłowa emisja"))]),
        ] {
            std::fs::write(dir.join("code"), code.to_string()).unwrap();
            let (u, _) = uploader(Tqsl::with_cli(&exe, "2.8.8"), "", Arc::new(FakeTransport::default()));
            let out = u.upload(vec![new.clone(), dup.clone(), bad.clone()]).await.unwrap();
            let got: Vec<_> = ids.iter().map(|id| out.results.iter().find(|(i, _)| i == id).map(|(_, r)| r.clone()).unwrap()).collect();
            assert_eq!(got, want, "kod {code}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Adres raportu: parametry z design D5, `1900-01-01` przy pierwszym pobraniu.
    #[test]
    fn adres_raportu() {
        let url = report_url("sp9abc", "ta&jne", None);
        let q: std::collections::HashMap<String, String> = reqwest::Url::parse(&url).unwrap().query_pairs().into_owned().collect();
        assert!(url.starts_with(REPORT_URL), "{url}");
        let want = [("login", "sp9abc"), ("password", "ta&jne"), ("qso_query", "1"), ("qso_qsl", "yes"), ("qso_qsldetail", "yes"), ("qso_qslsince", "1900-01-01")];
        assert_eq!(q.len(), want.len(), "{q:?}");
        for (k, v) in want {
            assert_eq!(q.get(k).map(String::as_str), Some(v), "{k}");
        }
        assert!(report_url("sp9abc", "x", Some("20261205")).contains("qso_qslsince=2026-12-05"));
    }

    /// Odpowiedzi raportu: ADIF, scenariusz „Błędny login do LoTW”, nieznana strona i błąd HTTP.
    #[test]
    fn odpowiedzi_raportu() {
        let adi = sample("report-confirmations.adi");
        assert_eq!(parse_report(&adi), Ok(adi.body.clone()));
        assert_eq!(parse_report(&sample("bad-login.html")), Err(ServiceError::AuthRejected));
        assert!(matches!(parse_report(&sample("upload-accepted.html")), Err(ServiceError::Protocol(_))));
        assert_eq!(parse_report(&Response { status: 500, body: Vec::new() }), Err(ServiceError::Server(500)));
    }

    /// Pobranie na atrapie: adres z datą ostatniego pobrania, wpisy DEBUG bez hasła.
    #[tokio::test]
    async fn pobranie_raportu() {
        use crate::services::ConfirmationSource;
        let transport = Arc::new(FakeTransport { replies: Mutex::new(vec![Ok(sample("report-confirmations.adi")), Ok(sample("bad-login.html"))]), ..Default::default() });
        let logged: Logged = Arc::default();
        let sink = logged.clone();
        let r = LotwReport {
            login: "sp9abc".into(),
            password: Secret::new("lotw-tajne"),
            transport: transport.clone(),
            log: Arc::new(move |e: &[LogEntry]| sink.lock().unwrap().extend_from_slice(e)),
        };
        assert_eq!(r.source(), oxilog_core::qsl::QslSource::Lotw);
        let data = r.download(Some("20261205".into())).await.unwrap();
        assert!(String::from_utf8_lossy(&data).contains("<CALL:5>J61SY"));
        assert_eq!(r.download(None).await, Err(ServiceError::AuthRejected));
        let gets = transport.gets.lock().unwrap().clone();
        assert!(gets[0].contains("qso_qslsince=2026-12-05") && gets[1].contains("qso_qslsince=1900-01-01"), "{gets:?}");
        let text = texts(&logged);
        assert!(text.iter().any(|t| t.starts_with("LoTW: GET https://lotw.arrl.org/lotwuser/lotwreport.adi")), "{text:?}");
        assert!(text.contains(&"LoTW: report has 1 record(s)".to_owned()), "{text:?}");
        assert!(text.iter().all(|t| !t.contains("lotw-tajne")), "{text:?}");
    }

    /// Raport na lokalnym serwerze: `GET` z parametrami w adresie.
    #[tokio::test]
    async fn raport_na_lokalnym_serwerze() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut buf = vec![0u8; 4096];
            let n = sock.read(&mut buf).await.unwrap();
            let body = sample("report-confirmations.adi").body;
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            sock.write_all(head.as_bytes()).await.unwrap();
            sock.write_all(&body).await.unwrap();
            String::from_utf8_lossy(&buf[..n]).into_owned()
        });
        let url = report_url("sp9abc", "x", None).replace("https://lotw.arrl.org", &format!("http://{addr}"));
        let resp = response(reqwest::Client::new().get(&url).send().await.unwrap()).await.unwrap();
        let request = server.await.unwrap();
        assert!(request.starts_with("GET /lotwuser/lotwreport.adi?login=sp9abc&"), "{request}");
        assert!(parse_report(&resp).is_ok());
    }

    /// Zapytanie wysyłki na lokalnym serwerze: `POST` multipart z plikiem w polu `upfile`.
    #[tokio::test]
    async fn zapytanie_wysylki_na_lokalnym_serwerze() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            loop {
                let n = sock.read(&mut chunk).await.unwrap();
                buf.extend_from_slice(&chunk[..n]);
                if n == 0 || String::from_utf8_lossy(&buf).trim_end().ends_with("--") {
                    break;
                }
            }
            let body = sample("upload-accepted.html").body;
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            sock.write_all(head.as_bytes()).await.unwrap();
            sock.write_all(&body).await.unwrap();
            String::from_utf8_lossy(&buf).into_owned()
        });
        let url = format!("http://{addr}/lotw/upload");
        let resp = response(post_request(&reqwest::Client::new(), &url, vec![0x1f, 0x8b, 1, 2]).send().await.unwrap()).await.unwrap();
        let request = server.await.unwrap();
        assert_eq!(request.lines().next().unwrap(), "POST /lotw/upload HTTP/1.1");
        assert!(request.to_ascii_lowercase().contains("content-type: multipart/form-data"), "{request}");
        assert!(request.contains("name=\"upfile\"; filename=\"oxilog.tq8\""), "{request}");
        assert!(parse_reply(&resp).unwrap().accepted);
    }
}
