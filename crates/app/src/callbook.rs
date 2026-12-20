//! Callbooki QRZ.com i HamQTH: wspólny interfejs i odczyt odpowiedzi XML (add-callbook-lookup D2).
//!
//! Funkcje `parse_*` są czyste i dają się testować na zapisanych odpowiedziach z
//! `tests/data/callbook/`. Klucz sesji jest od razu [`Secret`], więc nie pojawi się w `Debug`
//! ani we wpisach Dziennika.

// Do czasu podłączenia sprawdzania znaku (zadanie 4.1) część modułu używają tylko testy.
#![cfg_attr(not(test), allow(dead_code))]

use serde::Deserialize;

use crate::secret::Secret;
use crate::services::{BoxFuture, ServiceError, ServiceId};

/// Dane korespondenta z callbooka; puste pola to `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CallbookData {
    pub name: Option<String>,
    pub qth: Option<String>,
    /// Lokator wielkimi literami, jeszcze niesprawdzony (sprawdza go uzupełnianie pól).
    pub grid: Option<String>,
    /// Użyte pola odpowiedzi pod nazwami serwisu, z wartościami tak, jak przyszły (do wpisów
    /// DEBUG). Tylko pola, z których program bierze imię, QTH i lokator.
    pub raw: Vec<(&'static str, String)>,
}

/// Pola odpowiedzi do [`CallbookData::raw`]: tylko obecne.
fn raw(fields: [(&'static str, &Option<String>); 4]) -> Vec<(&'static str, String)> {
    fields.into_iter().filter_map(|(k, v)| v.clone().map(|v| (k, v))).collect()
}

/// Dane logowania do callbooka.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credentials {
    pub login: String,
    pub password: Secret,
}

/// Udane logowanie: klucz sesji i komunikat serwisu dla użytkownika (np. brak subskrypcji).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Login {
    pub session: Secret,
    pub message: Option<String>,
}

/// Wynik zapytania o znak.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lookup {
    Found(CallbookData),
    NotFound,
    /// Sesja wygasła albo jest nieważna: trzeba zalogować się ponownie.
    SessionExpired,
}

/// Dostawca callbooka (D2). Implementacje HTTP dodaje zadanie 3.2.
pub trait Provider: Send + Sync {
    fn id(&self) -> ServiceId;
    fn login(&self, credentials: Credentials) -> BoxFuture<Result<Login, ServiceError>>;
    fn lookup(&self, session: Secret, call: String) -> BoxFuture<Result<Lookup, ServiceError>>;
}

/// Tekst bez spacji z brzegów; pusty to `None`.
fn clean(v: Option<String>) -> Option<String> {
    v.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
}

fn malformed(e: impl std::fmt::Display) -> ServiceError {
    ServiceError::Protocol(e.to_string())
}

// ---- QRZ.com (specyfikacja XML 1.34) ------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct QrzDatabase {
    #[serde(rename = "Session")]
    session: Option<QrzSession>,
    #[serde(rename = "Callsign")]
    callsign: Option<QrzCallsign>,
}

#[derive(Debug, Deserialize)]
struct QrzSession {
    #[serde(rename = "Key")]
    key: Option<String>,
    #[serde(rename = "Error")]
    error: Option<String>,
    #[serde(rename = "Message")]
    message: Option<String>,
}

#[derive(Debug, Deserialize)]
struct QrzCallsign {
    fname: Option<String>,
    nickname: Option<String>,
    addr2: Option<String>,
    grid: Option<String>,
}

fn qrz_session(xml: &str) -> Result<(QrzSession, Option<QrzCallsign>), ServiceError> {
    let db: QrzDatabase = quick_xml::de::from_str(xml).map_err(malformed)?;
    let session = db.session.ok_or_else(|| malformed("QRZ.com: brak węzła Session"))?;
    Ok((session, db.callsign))
}

/// Odpowiedź QRZ.com na logowanie. Brak klucza oznacza odrzucone logowanie (błędne dane albo
/// „Connection refused”, które blokuje logowanie na dobę).
pub fn parse_qrz_login(xml: &str) -> Result<Login, ServiceError> {
    let (s, _) = qrz_session(xml)?;
    match clean(s.key) {
        Some(key) => Ok(Login { session: Secret::new(key), message: clean(s.message) }),
        None if clean(s.error).is_some() => Err(ServiceError::AuthRejected),
        None => Err(malformed("QRZ.com: brak klucza sesji")),
    }
}

/// Odpowiedź QRZ.com na zapytanie o znak. Odpowiedź bez klucza oznacza brak ważnej sesji
/// (specyfikacja: rozpoznawać po braku `Key`, nie po treści błędu).
pub fn parse_qrz_lookup(xml: &str) -> Result<Lookup, ServiceError> {
    let (s, call) = qrz_session(xml)?;
    if clean(s.key).is_none() {
        return Ok(Lookup::SessionExpired);
    }
    if let Some(call) = call {
        let raw = raw([("nickname", &call.nickname), ("fname", &call.fname), ("addr2", &call.addr2), ("grid", &call.grid)]);
        return Ok(Lookup::Found(CallbookData {
            raw,
            name: clean(call.nickname).or(clean(call.fname)),
            qth: clean(call.addr2),
            grid: clean(call.grid).map(|g| g.to_uppercase()),
        }));
    }
    match clean(s.error) {
        Some(e) if e.to_ascii_lowercase().starts_with("not found") => Ok(Lookup::NotFound),
        Some(e) => Err(ServiceError::Protocol(e)),
        None => Err(malformed("QRZ.com: brak danych znaku")),
    }
}

// ---- HamQTH (interfejs XML 2.8) -----------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct HamQth {
    session: Option<HamQthSession>,
    search: Option<HamQthSearch>,
}

#[derive(Debug, Deserialize)]
struct HamQthSession {
    session_id: Option<String>,
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct HamQthSearch {
    nick: Option<String>,
    qth: Option<String>,
    grid: Option<String>,
}

const HAMQTH_WRONG_LOGIN: &str = "Wrong user name or password";
const HAMQTH_EXPIRED: &str = "Session does not exist or expired";
const HAMQTH_NOT_FOUND: &str = "Callsign not found";

fn hamqth(xml: &str) -> Result<HamQth, ServiceError> {
    let r: HamQth = quick_xml::de::from_str(xml).map_err(malformed)?;
    if r.session.is_none() && r.search.is_none() {
        return Err(malformed("HamQTH: brak węzła session i search"));
    }
    Ok(r)
}

fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b)
}

/// Odpowiedź HamQTH na logowanie.
pub fn parse_hamqth_login(xml: &str) -> Result<Login, ServiceError> {
    let s = hamqth(xml)?.session.ok_or_else(|| malformed("HamQTH: brak węzła session"))?;
    if let Some(id) = clean(s.session_id) {
        return Ok(Login { session: Secret::new(id), message: None });
    }
    match clean(s.error) {
        Some(e) if same(&e, HAMQTH_WRONG_LOGIN) => Err(ServiceError::AuthRejected),
        Some(e) => Err(ServiceError::Protocol(e)),
        None => Err(malformed("HamQTH: brak identyfikatora sesji")),
    }
}

/// Odpowiedź HamQTH na zapytanie o znak.
pub fn parse_hamqth_lookup(xml: &str) -> Result<Lookup, ServiceError> {
    let r = hamqth(xml)?;
    if let Some(found) = r.search {
        let raw = raw([("nick", &found.nick), ("qth", &found.qth), ("grid", &found.grid), ("", &None)]);
        return Ok(Lookup::Found(CallbookData {
            raw,
            name: clean(found.nick),
            qth: clean(found.qth),
            grid: clean(found.grid).map(|g| g.to_uppercase()),
        }));
    }
    match r.session.and_then(|s| clean(s.error)) {
        Some(e) if same(&e, HAMQTH_NOT_FOUND) => Ok(Lookup::NotFound),
        Some(e) if same(&e, HAMQTH_EXPIRED) => Ok(Lookup::SessionExpired),
        Some(e) => Err(ServiceError::Protocol(e)),
        None => Err(malformed("HamQTH: brak wyniku")),
    }
}

// ---- Klienci HTTP (zadanie 3.2) -----------------------------------------------------------------

const QRZ_URL: &str = "https://xmldata.qrz.com/xml/current/";
const HAMQTH_URL: &str = "https://www.hamqth.com/xml.php";

/// Nazwa programu dla serwisów (bez spacji, jak wymaga HamQTH).
fn agent() -> String {
    format!("OxiLog-{}", env!("CARGO_PKG_VERSION"))
}

/// Adres zapytania GET z parametrami; adres jest stały, więc błąd oznacza błąd programu.
fn url(base: &str, params: &[(&str, &str)]) -> reqwest::Url {
    reqwest::Url::parse_with_params(base, params).expect("poprawny adres callbooka")
}

/// Zapytanie GET i treść odpowiedzi. Błąd nie zawiera adresu (może mieć hasło albo sesję).
async fn get(client: reqwest::Client, url: reqwest::Url) -> Result<String, ServiceError> {
    let r = client.get(url).send().await.map_err(crate::services::from_reqwest)?;
    let r = r.error_for_status().map_err(crate::services::from_reqwest)?;
    r.text().await.map_err(crate::services::from_reqwest)
}

/// QRZ.com XML przez HTTPS.
pub struct QrzXml {
    pub client: reqwest::Client,
}

impl Provider for QrzXml {
    fn id(&self) -> ServiceId {
        ServiceId::Qrz
    }

    fn login(&self, c: Credentials) -> BoxFuture<Result<Login, ServiceError>> {
        let client = self.client.clone();
        Box::pin(async move {
            let password = c.password.expose().ok_or(ServiceError::NoCredentials)?;
            let agent = agent();
            let u = url(QRZ_URL, &[("username", c.login.trim()), ("password", password), ("agent", &agent)]);
            parse_qrz_login(&get(client, u).await?)
        })
    }

    fn lookup(&self, session: Secret, call: String) -> BoxFuture<Result<Lookup, ServiceError>> {
        let client = self.client.clone();
        Box::pin(async move {
            let key = session.expose().ok_or(ServiceError::NoCredentials)?;
            parse_qrz_lookup(&get(client, url(QRZ_URL, &[("s", key), ("callsign", &call)])).await?)
        })
    }
}

/// HamQTH XML przez HTTPS.
pub struct HamQthXml {
    pub client: reqwest::Client,
}

impl Provider for HamQthXml {
    fn id(&self) -> ServiceId {
        ServiceId::HamQth
    }

    fn login(&self, c: Credentials) -> BoxFuture<Result<Login, ServiceError>> {
        let client = self.client.clone();
        Box::pin(async move {
            let password = c.password.expose().ok_or(ServiceError::NoCredentials)?;
            parse_hamqth_login(&get(client, url(HAMQTH_URL, &[("u", c.login.trim()), ("p", password)])).await?)
        })
    }

    fn lookup(&self, session: Secret, call: String) -> BoxFuture<Result<Lookup, ServiceError>> {
        let client = self.client.clone();
        Box::pin(async move {
            let id = session.expose().ok_or(ServiceError::NoCredentials)?;
            let u = url(HAMQTH_URL, &[("id", id), ("callsign", &call), ("prg", "OxiLog")]);
            parse_hamqth_lookup(&get(client, u).await?)
        })
    }
}

// ---- Wpisy Dziennika (spec „Wpisy callbooka w Dzienniku”) ----------------------------------------

use crate::applog::Level;
use crate::services::LogEntry;

fn entry(level: Level, text: String) -> LogEntry {
    LogEntry { level, text }
}

/// Wynik do wpisu DEBUG, bez tłumaczenia: pola pod nazwami serwisu i wartości tak, jak
/// przyszły (`nick="Petr" grid="jo70gg"`). Tylko pola imienia, QTH i lokatora: bez adresu,
/// e-maila i innych danych osobowych z odpowiedzi.
fn found_text(d: &Option<CallbookData>) -> String {
    let Some(d) = d else { return "not found".to_owned() };
    let fields: Vec<String> = d.raw.iter().map(|(k, v)| format!("{k}={v:?}")).collect();
    if fields.is_empty() { "found, no fields".to_owned() } else { format!("found {}", fields.join(" ")) }
}

/// Wynik uzupełniania formularza: kolumny uzupełnionych pól i pominięty niepoprawny lokator.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fill {
    pub filled: Vec<&'static str>,
    pub rejected_grid: Option<String>,
}

/// Wpis DEBUG z uzupełnionymi polami New QSO (nazwy kolumn `qso`).
pub fn fill_entry(call: &str, fill: &Fill) -> LogEntry {
    let filled = if fill.filled.is_empty() { "-".to_owned() } else { fill.filled.join(", ") };
    let mut text = format!("callbook {call}: filled {filled}");
    if let Some(g) = &fill.rejected_grid {
        text.push_str(&format!("; rejected grid={g:?}"));
    }
    entry(Level::Debug, text)
}

/// Wpis DEBUG dla wyniku pominiętego, bo formularz zmienił się przed odpowiedzią.
pub fn stale_entry(call: &str, generation: u64, current: u64) -> LogEntry {
    entry(Level::Debug, format!("callbook {call}: stale result ignored (generation {generation}, form {current})"))
}

/// Wpis DEBUG dla wyniku z pamięci podręcznej.
pub fn cache_entry(call: &str, hit: &Option<CallbookData>) -> LogEntry {
    entry(Level::Debug, format!("callbook {call}: cache {}", found_text(hit)))
}

/// Wpis DEBUG dla włączonego callbooka pominiętego przez `services::guard`.
pub fn skipped_entry(service: ServiceId, why: &ServiceError) -> LogEntry {
    entry(Level::Debug, format!("{}: skipped ({why:?})", service.name()))
}

/// Wpisy po sprawdzeniu znaku: INFO przy logowaniu (WARN z komunikatem serwisu), DEBUG z
/// wynikiem każdego callbooka, WARN przy błędzie i ERROR przy odrzuconych danych logowania.
/// Teksty nie zawierają haseł ani kluczy sesji: tylko nazwę serwisu, znak i przyczynę.
pub fn resolution_entries(call: &str, r: &Resolution) -> Vec<LogEntry> {
    let mut out = Vec::new();
    for a in &r.attempts {
        let service = a.service.name();
        for message in &a.logins {
            out.push(entry(Level::Info, format!("{service}: logged in to the callbook")));
            if let Some(m) = message {
                out.push(entry(Level::Warn, format!("{service}: service message: {m}")));
            }
        }
        match &a.result {
            Ok(d) => out.push(entry(Level::Debug, format!("{service} {call}: {}", found_text(d)))),
            Err(ServiceError::AuthRejected) => out.push(entry(
                Level::Error,
                format!("{service}: the service rejected the login or password; callbook paused until the credentials change"),
            )),
            Err(e) => out.push(entry(Level::Warn, format!("{service}: could not check call {call}: {e}"))),
        }
    }
    out
}

// ---- Sesje i kolejność callbooków (D4) -----------------------------------------------------------

/// Stan callbooków w aplikacji: sesje, pamięć podręczna wyników (D4) i dostawcy podstawieni
/// w testach (pusta mapa: klienci HTTP).
#[derive(Default)]
pub struct Runtime {
    pub sessions: Sessions,
    /// Wyniki według znaku wielkimi literami; `None` to „nie znaleziono”. Bez błędów.
    pub cache: std::collections::HashMap<String, Option<CallbookData>>,
    pub providers: std::collections::BTreeMap<ServiceId, std::sync::Arc<dyn Provider>>,
}

impl Runtime {
    /// Dostawca callbooka: podstawiony albo klient HTTP.
    pub fn provider(&self, id: ServiceId) -> Option<std::sync::Arc<dyn Provider>> {
        if let Some(p) = self.providers.get(&id) {
            return Some(p.clone());
        }
        let client = crate::services::client().ok()?;
        match id {
            ServiceId::Qrz => Some(std::sync::Arc::new(QrzXml { client })),
            ServiceId::HamQth => Some(std::sync::Arc::new(HamQthXml { client })),
            #[allow(unreachable_patterns)]
            _ => None,
        }
    }

    /// Zmiana ustawień callbooka: nowe sesje i pusta pamięć podręczna.
    pub fn reset(&mut self) {
        self.sessions.lock().unwrap().clear();
        self.cache.clear();
    }
}

/// Sesje callbooków w pamięci programu (klucze jako `Secret`), wspólne dla kolejnych sprawdzeń.
pub type Sessions = std::sync::Arc<std::sync::Mutex<std::collections::BTreeMap<ServiceId, Secret>>>;

/// Callbook do sprawdzenia: dostawca i dane logowania. Na listę trafiają tylko callbooki,
/// które przeszły `services::guard` (włączone, z hasłem, przy włączonym internecie).
#[derive(Clone)]
pub struct Source {
    pub provider: std::sync::Arc<dyn Provider>,
    pub credentials: Credentials,
}

/// Przebieg sprawdzenia w jednym callbooku, do wpisów Dziennika (zadanie 4.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attempt {
    pub service: ServiceId,
    /// Komunikaty z logowań w tym sprawdzeniu (`None`: logowanie bez komunikatu).
    pub logins: Vec<Option<String>>,
    pub result: Result<Option<CallbookData>, ServiceError>,
}

/// Wynik sprawdzenia znaku.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution {
    /// `Ok(None)`: żaden callbook nie zna znaku; `Err`: żaden nie znalazł, a któryś zawiódł
    /// (taki wynik nie trafia do pamięci podręcznej).
    pub data: Result<Option<CallbookData>, ServiceError>,
    pub attempts: Vec<Attempt>,
}

/// Sprawdzenie w jednym callbooku: logowanie przy braku sesji, a po wygaśnięciu sesji jedno
/// ponowne logowanie i jedno powtórzenie zapytania.
async fn query(source: &Source, sessions: &Sessions, call: &str) -> Attempt {
    let id = source.provider.id();
    let mut logins = Vec::new();
    let result = async {
        let mut fresh = false;
        for _ in 0..2 {
            let cached = sessions.lock().unwrap().get(&id).cloned();
            let session = match cached {
                Some(s) => s,
                None => {
                    let login = source.provider.login(source.credentials.clone()).await?;
                    logins.push(login.message);
                    sessions.lock().unwrap().insert(id, login.session.clone());
                    fresh = true;
                    login.session
                }
            };
            match source.provider.lookup(session, call.to_owned()).await? {
                Lookup::Found(d) => return Ok(Some(d)),
                Lookup::NotFound => return Ok(None),
                Lookup::SessionExpired => {
                    sessions.lock().unwrap().remove(&id);
                    if fresh {
                        break;
                    }
                }
            }
        }
        Err(ServiceError::Protocol("the service rejected the new session".to_owned()))
    }
    .await;
    if matches!(result, Err(ServiceError::AuthRejected)) {
        sessions.lock().unwrap().remove(&id);
    }
    Attempt { service: id, logins, result }
}

/// Sprawdza znak w callbookach po kolei (QRZ.com, potem HamQTH) i kończy na pierwszym, który
/// zna znak. Callbook, który nie zna znaku albo zawiódł, jest pomijany.
pub async fn resolve(call: String, sources: Vec<Source>, sessions: Sessions) -> Resolution {
    let mut attempts = Vec::new();
    let mut failed = None;
    for source in &sources {
        let attempt = query(source, &sessions, &call).await;
        let result = attempt.result.clone();
        attempts.push(attempt);
        match result {
            Ok(Some(d)) => return Resolution { data: Ok(Some(d)), attempts },
            Ok(None) => {}
            Err(e) => failed = failed.or(Some(e)),
        }
    }
    Resolution { data: failed.map_or(Ok(None), Err), attempts }
}

#[cfg(test)]
pub mod fake {
    use super::*;

    /// Atrapa callbooka: odpowiedzi z kolejki i zapis otrzymanych danych logowania.
    pub struct Fake {
        pub id: ServiceId,
        pub logins: std::sync::Mutex<Vec<Result<Login, ServiceError>>>,
        pub lookups: std::sync::Mutex<Vec<Result<Lookup, ServiceError>>>,
        pub seen: std::sync::Mutex<Vec<String>>,
    }

    impl Fake {
        pub fn new(id: ServiceId, logins: Vec<Result<Login, ServiceError>>, lookups: Vec<Result<Lookup, ServiceError>>) -> std::sync::Arc<Fake> {
            std::sync::Arc::new(Fake { id, logins: logins.into(), lookups: lookups.into(), seen: Default::default() })
        }
    }

    impl Provider for Fake {
        fn id(&self) -> ServiceId {
            self.id
        }
        fn login(&self, c: Credentials) -> BoxFuture<Result<Login, ServiceError>> {
            self.seen.lock().unwrap().push(format!("login {} {}", c.login, c.password.expose().unwrap_or_default()));
            let r = self.logins.lock().unwrap().remove(0);
            Box::pin(async move { r })
        }
        fn lookup(&self, s: Secret, call: String) -> BoxFuture<Result<Lookup, ServiceError>> {
            self.seen.lock().unwrap().push(format!("lookup {} {call}", s.expose().unwrap_or_default()));
            let r = self.lookups.lock().unwrap().remove(0);
            Box::pin(async move { r })
        }
    }

}

#[cfg(test)]
mod tests {
    use super::fake::Fake;
    use super::*;

    macro_rules! sample {
        ($name:literal) => {
            include_str!(concat!("../tests/data/callbook/", $name))
        };
    }

    /// Wynik bez pól surowych, do porównań z oczekiwanymi wartościami.
    fn main(r: Lookup) -> Lookup {
        match r {
            Lookup::Found(d) => Lookup::Found(CallbookData { raw: vec![], ..d }),
            other => other,
        }
    }

    fn found(name: &str, qth: &str, grid: &str) -> Lookup {
        Lookup::Found(CallbookData { name: Some(name.into()), qth: Some(qth.into()), grid: Some(grid.into()), raw: vec![] })
    }

    #[test]
    fn qrz_logowanie() {
        let login = parse_qrz_login(sample!("qrz-login.xml")).unwrap();
        assert_eq!(login.session.expose(), Some("2331uf894c4bd29f3923f3bacf02c532d7bd9"));
        assert_eq!(login.message, None);
        assert!(!format!("{login:?}").contains("2331uf"), "klucz sesji nie trafia do Debug");
        assert_eq!(parse_qrz_login(sample!("qrz-login-wrong.xml")), Err(ServiceError::AuthRejected));
    }

    #[test]
    fn qrz_znaleziony_znak() {
        // Imię z `nickname`, a nie z `name` (nazwisko); QTH z `addr2`; lokator wielkimi literami.
        assert_eq!(parse_qrz_lookup(sample!("qrz-search.xml")).map(main), Ok(found("The Boss", "SCOTTSDALE", "DM32AF")));
        let Ok(Lookup::Found(d)) = parse_qrz_lookup(sample!("qrz-search.xml")) else { panic!() };
        let raw = [("nickname", "The Boss"), ("fname", "FRED L"), ("addr2", "SCOTTSDALE"), ("grid", "DM32af")];
        assert_eq!(d.raw, raw.map(|(k, v)| (k, v.to_owned())), "pola pod nazwami QRZ.com, wartości jak przyszły");
        let without_nick = sample!("qrz-search.xml").replace("<nickname>The Boss</nickname>", "");
        assert_eq!(parse_qrz_lookup(&without_nick).map(main), Ok(found("FRED L", "SCOTTSDALE", "DM32AF")));
    }

    #[test]
    fn qrz_bez_subskrypcji() {
        let r = parse_qrz_lookup(sample!("qrz-search-nonsubscriber.xml")).unwrap();
        assert_eq!(main(r), Lookup::Found(CallbookData { name: Some("FRED L".into()), qth: None, grid: None, raw: vec![] }));
        let login = parse_qrz_login(sample!("qrz-search-nonsubscriber.xml")).unwrap();
        assert_eq!(login.message.as_deref(), Some("A subscription is required to obtain the complete data"));
    }

    #[test]
    fn qrz_nie_znaleziono_i_wygasla_sesja() {
        assert_eq!(parse_qrz_lookup(sample!("qrz-not-found.xml")), Ok(Lookup::NotFound));
        assert_eq!(parse_qrz_lookup(sample!("qrz-expired.xml")), Ok(Lookup::SessionExpired));
        let odd = sample!("qrz-expired.xml").replace("Session Timeout", "Invalid session key");
        assert_eq!(parse_qrz_lookup(&odd), Ok(Lookup::SessionExpired), "brak klucza, niezależnie od treści");
    }

    #[test]
    fn hamqth_logowanie() {
        let login = parse_hamqth_login(sample!("hamqth-login.xml")).unwrap();
        assert_eq!(login.session.expose(), Some("09b0ae90050be03c452ad235a1f2915ad684393c"));
        assert_eq!(parse_hamqth_login(sample!("hamqth-login-wrong.xml")), Err(ServiceError::AuthRejected));
    }

    #[test]
    fn hamqth_wyniki() {
        assert_eq!(parse_hamqth_lookup(sample!("hamqth-search.xml")).map(main), Ok(found("Petr", "Neratovice", "JO70GG")));
        let Ok(Lookup::Found(d)) = parse_hamqth_lookup(sample!("hamqth-search.xml")) else { panic!() };
        assert_eq!(d.raw, [("nick", "Petr"), ("qth", "Neratovice"), ("grid", "jo70gg")].map(|(k, v)| (k, v.to_owned())));
        assert_eq!(parse_hamqth_lookup(sample!("hamqth-not-found.xml")), Ok(Lookup::NotFound));
        assert_eq!(parse_hamqth_lookup(sample!("hamqth-expired.xml")), Ok(Lookup::SessionExpired));
    }

    #[test]
    fn encje_i_cdata() {
        let xml = r#"<HamQTH version="2.8" xmlns="https://www.hamqth.com"><search><nick><![CDATA[Zoë]]></nick><qth>Kraków &amp; okolice</qth><grid> </grid></search></HamQTH>"#;
        let r = parse_hamqth_lookup(xml).unwrap();
        assert_eq!(main(r), Lookup::Found(CallbookData { name: Some("Zoë".into()), qth: Some("Kraków & okolice".into()), grid: None, raw: vec![] }));
    }

    fn ok_login(key: &str) -> Result<Login, ServiceError> {
        Ok(Login { session: Secret::new(key), message: None })
    }

    fn source(p: &std::sync::Arc<Fake>, login: &str, password: &str) -> Source {
        Source { provider: p.clone(), credentials: Credentials { login: login.into(), password: Secret::new(password) } }
    }

    fn data(name: &str) -> CallbookData {
        CallbookData { name: Some(name.into()), ..Default::default() }
    }

    /// Scenariusz „Znak nieznany w QRZ.com”; HamQTH dostaje tylko swoje dane logowania.
    #[tokio::test]
    async fn znak_nieznany_w_qrz() {
        let qrz = Fake::new(ServiceId::Qrz, vec![ok_login("klucz-qrz")], vec![Ok(Lookup::NotFound)]);
        let ham = Fake::new(ServiceId::HamQth, vec![ok_login("sesja-ham")], vec![Ok(Lookup::Found(data("Petr")))]);
        let sessions = Sessions::default();
        let r = resolve("SP9XYZ".into(), vec![source(&qrz, "qrzuser", "qrzpass"), source(&ham, "hamuser", "hampass")], sessions.clone()).await;
        assert_eq!(r.data, Ok(Some(data("Petr"))));
        assert_eq!(r.attempts.iter().map(|a| a.service).collect::<Vec<_>>(), [ServiceId::Qrz, ServiceId::HamQth]);
        let seen = ham.seen.lock().unwrap().join("|");
        assert_eq!(seen, "login hamuser hampass|lookup sesja-ham SP9XYZ");
        assert!(!seen.contains("qrzuser") && !seen.contains("qrzpass") && !seen.contains("klucz-qrz"), "{seen}");
        assert_eq!(sessions.lock().unwrap().len(), 2, "sesje do kolejnych zapytań");
    }

    /// Scenariusz „Wygasła sesja”: ponowne logowanie i jedno powtórzenie zapytania.
    #[tokio::test]
    async fn wygasla_sesja() {
        let ham = Fake::new(ServiceId::HamQth, vec![ok_login("nowa")], vec![Ok(Lookup::SessionExpired), Ok(Lookup::Found(data("Petr")))]);
        let sessions = Sessions::default();
        sessions.lock().unwrap().insert(ServiceId::HamQth, Secret::new("stara"));
        let r = resolve("OK2CQR".into(), vec![source(&ham, "u", "p")], sessions.clone()).await;
        assert_eq!(r.data, Ok(Some(data("Petr"))));
        assert_eq!(ham.seen.lock().unwrap().join("|"), "lookup stara OK2CQR|login u p|lookup nowa OK2CQR");
        assert_eq!(r.attempts[0].logins, [None]);
        assert_eq!(sessions.lock().unwrap().get(&ServiceId::HamQth).and_then(|s| s.expose().map(str::to_owned)).as_deref(), Some("nowa"));
        // Świeża sesja odrzucona od razu: bez kolejnego logowania (tylko jedno powtórzenie).
        let ham = Fake::new(ServiceId::HamQth, vec![ok_login("a")], vec![Ok(Lookup::SessionExpired)]);
        let r = resolve("OK2CQR".into(), vec![source(&ham, "u", "p")], Sessions::default()).await;
        assert!(matches!(r.data, Err(ServiceError::Protocol(_))), "{:?}", r.data);
        assert_eq!(ham.seen.lock().unwrap().len(), 2);
    }

    /// QRZ.com zawodzi: pytany jest HamQTH; gdy nikt nie zna znaku, błąd ma pierwszeństwo przed
    /// „nie znaleziono” (nie trafia do pamięci); odrzucone hasło usuwa sesję.
    #[tokio::test]
    async fn bledy_i_nie_znaleziono() {
        let qrz = Fake::new(ServiceId::Qrz, vec![Err(ServiceError::Timeout)], vec![]);
        let ham = Fake::new(ServiceId::HamQth, vec![ok_login("s")], vec![Ok(Lookup::NotFound)]);
        let r = resolve("DL1ABC".into(), vec![source(&qrz, "u", "p"), source(&ham, "u", "p")], Sessions::default()).await;
        assert_eq!(r.data, Err(ServiceError::Timeout));
        assert_eq!(r.attempts.len(), 2);
        let ham = Fake::new(ServiceId::HamQth, vec![ok_login("s")], vec![Ok(Lookup::NotFound)]);
        let r = resolve("DL1ABC".into(), vec![source(&ham, "u", "p")], Sessions::default()).await;
        assert_eq!(r.data, Ok(None));
        let sessions = Sessions::default();
        sessions.lock().unwrap().insert(ServiceId::Qrz, Secret::new("stara"));
        let qrz = Fake::new(ServiceId::Qrz, vec![], vec![Err(ServiceError::AuthRejected)]);
        let r = resolve("DL1ABC".into(), vec![source(&qrz, "u", "p")], sessions.clone()).await;
        assert_eq!(r.data, Err(ServiceError::AuthRejected));
        assert!(sessions.lock().unwrap().is_empty());
        let r = resolve("DL1ABC".into(), vec![], Sessions::default()).await;
        assert_eq!(r, Resolution { data: Ok(None), attempts: vec![] });
    }

    /// add-callbook-lookup 4.3: poziomy wpisów i brak haseł oraz kluczy sesji w tekstach.
    #[tokio::test]
    async fn wpisy_dziennika() {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let subscription = Login { session: Secret::new("klucz-qrz-123"), message: Some("A subscription is required to obtain the complete data".into()) };
        let qrz = Fake::new(ServiceId::Qrz, vec![Ok(subscription)], vec![Err(ServiceError::Server(503))]);
        let petr = parse_hamqth_lookup(include_str!("../tests/data/callbook/hamqth-search.xml")).unwrap();
        let ham = Fake::new(ServiceId::HamQth, vec![ok_login("sesja-ham-456")], vec![Ok(petr)]);
        let r = resolve("DL1ABC".into(), vec![source(&qrz, "qrzuser", "tajne-qrz"), source(&ham, "hamuser", "tajne-ham")], Sessions::default()).await;
        let entries = resolution_entries("DL1ABC", &r);
        let levels: Vec<_> = entries.iter().map(|e| e.level).collect();
        assert_eq!(levels, [Level::Info, Level::Warn, Level::Warn, Level::Info, Level::Debug], "{entries:?}");
        // Przy polskim interfejsie wpisy są po angielsku (english-app-log 2.4).
        assert_eq!(entries[0].text, "QRZ.com: logged in to the callbook");
        assert_eq!(entries[1].text, "QRZ.com: service message: A subscription is required to obtain the complete data");
        assert_eq!(entries[2].text, "QRZ.com: could not check call DL1ABC: server error 503");
        assert_eq!(entries[3].text, "HamQTH: logged in to the callbook");
        // DEBUG bez tłumaczenia: nazwy pól HamQTH i wartości jak w odpowiedzi; bez adresu.
        assert_eq!(entries[4].text, r#"HamQTH DL1ABC: found nick="Petr" qth="Neratovice" grid="jo70gg""#);
        assert!(!entries[4].text.contains("Hlozek") && !entries[4].text.contains("27711"));
        assert_eq!(found_text(&None), "not found");
        let fill = Fill { filled: vec!["name", "qth"], rejected_grid: Some("XX99".into()) };
        let t = fill_entry("OK2CQR", &fill);
        assert_eq!((t.level, t.text.as_str()), (Level::Debug, r#"callbook OK2CQR: filled name, qth; rejected grid="XX99""#));
        let t = stale_entry("DL1ABC", 3, 4);
        assert_eq!((t.level, t.text.as_str()), (Level::Debug, "callbook DL1ABC: stale result ignored (generation 3, form 4)"));
        assert_eq!(skipped_entry(ServiceId::Qrz, &ServiceError::Offline).text, "QRZ.com: skipped (Offline)");
        let qrz = Fake::new(ServiceId::Qrz, vec![Err(ServiceError::AuthRejected)], vec![]);
        let r = resolve("DL1ABC".into(), vec![source(&qrz, "qrzuser", "tajne-qrz")], Sessions::default()).await;
        let rejected = resolution_entries("DL1ABC", &r);
        assert_eq!(rejected.iter().map(|e| e.level).collect::<Vec<_>>(), [Level::Error]);
        assert_eq!(rejected[0].text, "QRZ.com: the service rejected the login or password; callbook paused until the credentials change");
        let all: Vec<String> = entries
            .iter()
            .chain(&rejected)
            .map(|e| e.text.clone())
            .chain([cache_entry("DL1ABC", &None).text, skipped_entry(ServiceId::Qrz, &ServiceError::Offline).text])
            .collect();
        assert_eq!(cache_entry("DL1ABC", &None).level, Level::Debug);
        for secret in ["tajne-qrz", "tajne-ham", "klucz-qrz-123", "sesja-ham-456", "qrzuser", "hamuser"] {
            assert!(all.iter().all(|t| !t.contains(secret)), "{secret} w {all:?}");
        }
    }

    #[test]
    fn adresy_zapytan() {
        let u = url(HAMQTH_URL, &[("id", "abc"), ("callsign", "DL1ABC/P"), ("prg", "OxiLog")]);
        assert_eq!(u.as_str(), "https://www.hamqth.com/xml.php?id=abc&callsign=DL1ABC%2FP&prg=OxiLog");
        let u = url(QRZ_URL, &[("username", "sp9abc"), ("password", "a&b c"), ("agent", &agent())]);
        assert!(u.as_str().starts_with("https://xmldata.qrz.com/xml/current/?username=sp9abc&password=a%26b+c&agent=OxiLog-"), "{u}");
        assert!(!agent().contains(' '));
    }

    #[test]
    fn niepoprawny_xml() {
        for xml in ["<QRZDatabase><Session><Key>abc</Session>", "<html><body>502 Bad Gateway</body></html>", ""] {
            assert!(matches!(parse_qrz_lookup(xml), Err(ServiceError::Protocol(_))), "{xml}");
            assert!(matches!(parse_hamqth_lookup(xml), Err(ServiceError::Protocol(_))), "{xml}");
            assert!(matches!(parse_qrz_login(xml), Err(ServiceError::Protocol(_))), "{xml}");
            assert!(matches!(parse_hamqth_login(xml), Err(ServiceError::Protocol(_))), "{xml}");
        }
    }
}
