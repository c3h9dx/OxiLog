//! eQSL.cc (add-eqsl-sync): wysyłka QSO przez `ImportADIF.cfm` i pobieranie skrzynki
//! potwierdzeń przez `DownloadInBox.cfm` (design D1–D3). eQSL odpowiada stronami HTML
//! z wynikiem w tekście, więc parsery czytają wiersze tekstu bez znaczników.

use std::sync::Arc;

use oxilog_core::adif::{Field, from_qso, write_header, write_record};
use oxilog_core::qsl::QslSource;
use uuid::Uuid;

use crate::applog::Level;
use crate::secret::Secret;
use crate::services::{BoxFuture, ConfirmationSource, LogEntry, QsoForUpload, QsoResult, ServiceError, UploadOutcome, Uploader};
use crate::settings::EqslSettings;

/// Adres wysyłki QSO.
pub const IMPORT_URL: &str = "https://www.eqsl.cc/qslcard/ImportADIF.cfm";
/// Adres budowy pliku skrzynki odbiorczej.
pub const INBOX_URL: &str = "https://www.eqsl.cc/qslcard/DownloadInBox.cfm";
/// Najwięcej QSO w jednej paczce (design D1; eQSL nie podaje limitu).
pub const BATCH: usize = 250;

/// Dane konta eQSL; hasło jako `Secret`, więc nie trafi do `Debug`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credentials {
    pub user: String,
    pub password: Secret,
    pub nickname: Option<String>,
}

impl Credentials {
    pub fn from_settings(e: &EqslSettings) -> Self {
        Self { user: e.station_call(), password: e.login.password.clone(), nickname: e.nickname() }
    }

    fn password(&self) -> String {
        self.password.expose().unwrap_or_default().to_owned()
    }

    /// Tekst bez hasła (wpisy Dziennika z fragmentami odpowiedzi i zapytań).
    fn hide(&self, text: &str) -> String {
        let p = self.password();
        if p.is_empty() { text.to_owned() } else { text.replace(&p, "<hidden>") }
    }
}

/// Odpowiedź HTTP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Wymiana z eQSL: HTTPS w programie, atrapa w testach.
pub trait Transport: Send + Sync {
    /// `POST` `multipart/form-data` z plikiem w polu `Filename`.
    fn post_file(&self, url: String, file: Vec<u8>) -> BoxFuture<Result<Response, ServiceError>>;
    fn get(&self, url: String) -> BoxFuture<Result<Response, ServiceError>>;
}

/// Transport HTTPS przez wspólny klient serwisów.
pub struct Https;

/// Zapytanie wysyłki: `POST` `multipart/form-data` z plikiem w polu `Filename`. Dane konta są
/// tylko w treści pliku, nigdy w adresie (design D1).
pub fn post_request(client: &reqwest::Client, url: &str, file: Vec<u8>) -> reqwest::RequestBuilder {
    // eQSL odrzuca pliki bez rozszerzenia.
    let part = reqwest::multipart::Part::bytes(file).file_name("oxilog.adi");
    client.post(url).multipart(reqwest::multipart::Form::new().part("Filename", part))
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
            let resp = client.get(url).send().await.map_err(crate::services::from_reqwest)?;
            response(resp).await
        })
    }
}

/// Transport programu; w testach atrapa włączona w tym wątku przez `tests::install`.
fn transport() -> Arc<dyn Transport> {
    #[cfg(test)]
    if let Some(t) = tests::FAKE.with(|f| f.borrow().clone()) {
        return t;
    }
    Arc::new(Https)
}

/// Ujście wpisów Dziennika: `services::log` w programie, zbieranie wpisów w testach.
pub type Sink = Arc<dyn Fn(&[LogEntry]) + Send + Sync>;

// ---------------------------------------------------------------------------------------------
// Tekst strony HTML.

/// Wiersze tekstu strony: bez skryptów, stylów i znaczników, bez pustych wierszy.
pub fn text_lines(html: &[u8]) -> Vec<String> {
    let s = String::from_utf8_lossy(html);
    let lower = s.to_ascii_lowercase();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let rest = &lower[i..];
        if let Some(tag) = ["<script", "<style"].iter().find(|t| rest.starts_with(**t)) {
            let close = format!("</{}", &tag[1..]);
            match rest.find(&close).and_then(|c| rest[c..].find('>').map(|e| c + e + 1)) {
                Some(end) => i += end,
                None => break,
            }
            out.push('\n');
        } else if rest.starts_with('<') {
            match rest.find('>') {
                Some(end) => i += end + 1,
                None => break,
            }
            out.push('\n');
        } else {
            let ch = s[i..].chars().next().unwrap_or(' ');
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out.replace("&nbsp;", " ").replace("&amp;", "&").lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned).collect()
}

/// Krótki fragment odpowiedzi do wpisu WARN (spec „Nieczytelna odpowiedź w Dzienniku”).
fn fragment(lines: &[String]) -> String {
    let joined = lines.join(" | ");
    match joined.char_indices().nth(200) {
        Some((i, _)) => format!("{}…", &joined[..i]),
        None => joined,
    }
}

// ---------------------------------------------------------------------------------------------
// Wysyłka.

/// Pola ADIF wysyłane do eQSL (spec „Zawartość wysyłki do eQSL”).
const FIELDS: &[&str] = &["CALL", "QSO_DATE", "TIME_ON", "BAND", "FREQ", "MODE", "SUBMODE", "RST_SENT", "PROP_MODE"];

/// Rekord ADIF jednego QSO, z QTH Nickname konta, gdy jest podany (design D1).
pub fn record(q: &QsoForUpload, nickname: Option<&str>) -> String {
    let mut fields: Vec<Field> = from_qso(q).into_iter().filter(|f| FIELDS.contains(&f.name.as_str())).collect();
    if let Some(n) = nickname {
        fields.push(Field { name: "APP_EQSL_QTH_NICKNAME".into(), value: n.to_owned() });
    }
    let mut out = String::new();
    write_record(&mut out, &fields);
    out
}

/// Plik paczki: nagłówek z danymi konta i rekordy (design D1).
pub fn batch_file(c: &Credentials, qsos: &[QsoForUpload]) -> String {
    let header = [
        Field { name: "ADIF_VER".into(), value: "3.1.5".into() },
        Field { name: "PROGRAMID".into(), value: "OxiLog".into() },
        Field { name: "PROGRAMVERSION".into(), value: env!("CARGO_PKG_VERSION").into() },
        Field { name: "EQSL_USER".into(), value: c.user.clone() },
        Field { name: "EQSL_PSWD".into(), value: c.password() },
    ];
    let mut out = String::new();
    write_header(&mut out, &header);
    for q in qsos {
        out.push_str(&record(q, c.nickname.as_deref()));
    }
    out
}

/// Ostrzeżenie eQSL o jednym rekordzie, np. `Warning: Y=2026 M=12 D=20 TEST-SWL 20M CW Bad
/// record: Duplicate`. Pasmo i emisja bywają pominięte (np. przy złej emisji).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    /// `YYYYMMDD`.
    pub date: Option<String>,
    pub call: Option<String>,
    pub band: Option<String>,
    pub mode: Option<String>,
    /// Przyczyna od `Bad`, np. `Bad Mode: XYZ`.
    pub reason: String,
    pub duplicate: bool,
}

/// Odczytana odpowiedź na paczkę.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportReply {
    pub added: usize,
    pub total: usize,
    pub warnings: Vec<Warning>,
}

fn ymd(y: &str, m: &str, d: &str) -> Option<String> {
    let (y, m, d) = (y.parse::<u32>().ok()?, m.parse::<u32>().ok()?, d.parse::<u32>().ok()?);
    Some(format!("{y:04}{m:02}{d:02}"))
}

/// `Y=2026 M=12 D=20` na początku tekstu: data i reszta.
fn split_date(s: &str) -> Option<(String, &str)> {
    let mut it = s.splitn(4, ' ');
    let y = it.next()?.strip_prefix("Y=")?;
    let m = it.next()?.strip_prefix("M=")?;
    let d = it.next()?.strip_prefix("D=")?;
    Some((ymd(y, m, d)?, it.next().unwrap_or_default()))
}

/// Ostrzeżenie o rekordzie (tekst po `Warning: `).
pub fn parse_warning(text: &str) -> Warning {
    let mut w = Warning { date: None, call: None, band: None, mode: None, reason: text.trim().to_owned(), duplicate: false };
    if let Some(rest) = text.strip_prefix("QSO Date/Time in Future: ") {
        w.date = split_date(rest).map(|(d, _)| d);
        w.reason = text.trim().to_owned();
        return w;
    }
    let Some((date, rest)) = split_date(text) else { return w };
    w.date = Some(date);
    let (head, reason) = match rest.find("Bad ") {
        Some(i) => (&rest[..i], &rest[i..]),
        None => ("", rest),
    };
    w.reason = reason.trim().to_owned();
    w.duplicate = w.reason.eq_ignore_ascii_case("Bad record: Duplicate");
    let mut tokens = head.split_whitespace();
    w.call = tokens.next().map(str::to_uppercase);
    for t in tokens {
        let t = t.to_uppercase();
        if w.band.is_none() && w.mode.is_none() && oxilog_core::band::band_order(&t).is_some() {
            w.band = Some(t);
        } else if w.mode.is_none() {
            w.mode = Some(t);
        }
    }
    w
}

/// Odczyt odpowiedzi `ImportADIF.cfm` (design D2).
pub fn parse_import(resp: &Response) -> Result<ImportReply, ServiceError> {
    if resp.status != 200 {
        return Err(ServiceError::Server(resp.status));
    }
    let lines = text_lines(&resp.body);
    let mut result = None;
    let mut warnings = Vec::new();
    for line in &lines {
        if let Some(e) = line.strip_prefix("Error:") {
            let e = e.trim();
            if e.starts_with("No match on eQSL_User/eQSL_Pswd") || e.starts_with("Missing eQSL_") {
                return Err(ServiceError::AuthRejected);
            }
            return Err(ServiceError::Protocol(format!("eQSL: {e}")));
        } else if let Some(w) = line.strip_prefix("Warning:") {
            warnings.push(parse_warning(w.trim()));
        } else if let Some(r) = line.strip_prefix("Result:") {
            let nums: Vec<usize> = r.split_whitespace().filter_map(|t| t.parse().ok()).collect();
            if let [added, total] = nums[..] {
                result = Some((added, total));
            }
        }
    }
    let Some((added, total)) = result else {
        return Err(ServiceError::Protocol(format!("eQSL: no result in reply: {}", fragment(&lines))));
    };
    Ok(ImportReply { added, total, warnings })
}

/// Czy ostrzeżenie może dotyczyć QSO: data i znak, a pasmo i emisja, gdy są w ostrzeżeniu.
fn matches(w: &Warning, q: &QsoForUpload) -> bool {
    let date = q.qso_time.get(..10).unwrap_or_default().replace('-', "");
    w.date.as_deref() == Some(date.as_str())
        && w.call.as_deref() == Some(q.call.trim().to_uppercase().as_str())
        && w.band.as_deref().is_none_or(|b| q.band.as_deref().is_some_and(|qb| qb.eq_ignore_ascii_case(b)))
        && w.mode.as_deref().is_none_or(|m| oxilog_core::band::adif_mode(&q.mode).0.eq_ignore_ascii_case(m))
}

/// Wyniki przypisane do QSO i indeksy QSO do ponownej, pojedynczej wysyłki.
pub type Assigned = (Vec<(Uuid, QsoResult)>, Vec<usize>);

/// Przypisanie wyników paczki do QSO (design D2): wyniki jednoznaczne i QSO do ponownej,
/// pojedynczej wysyłki. Paczka jednego QSO jest zawsze jednoznaczna.
pub fn assign(reply: &ImportReply, qsos: &[QsoForUpload]) -> Result<Assigned, ServiceError> {
    if reply.total != qsos.len() || reply.added + reply.warnings.len() != reply.total {
        return Err(ServiceError::Protocol(format!(
            "eQSL: result {} out of {} with {} warning(s) for {} QSO(s)",
            reply.added,
            reply.total,
            reply.warnings.len(),
            qsos.len()
        )));
    }
    let result = |w: &Warning| if w.duplicate { QsoResult::Present } else { QsoResult::Rejected(w.reason.clone()) };
    if qsos.len() == 1 {
        let r = reply.warnings.first().map_or(QsoResult::Accepted, result);
        return Ok((vec![(qsos[0].id, r)], Vec::new()));
    }
    let mut taken: Vec<Option<QsoResult>> = vec![None; qsos.len()];
    let mut retry = vec![false; qsos.len()];
    for w in &reply.warnings {
        let candidates: Vec<usize> = (0..qsos.len()).filter(|&i| taken[i].is_none() && matches(w, &qsos[i])).collect();
        match candidates[..] {
            [i] => taken[i] = Some(result(w)),
            [] => retry.iter_mut().for_each(|r| *r = true),
            _ => candidates.iter().for_each(|&i| retry[i] = true),
        }
    }
    let mut out = Vec::new();
    let mut again = Vec::new();
    for (i, q) in qsos.iter().enumerate() {
        if retry[i] {
            again.push(i);
        } else {
            out.push((q.id, taken[i].take().unwrap_or(QsoResult::Accepted)));
        }
    }
    Ok((out, again))
}

/// Wpis DEBUG z treścią paczki; hasło zastąpione znacznikiem.
fn request_entry(c: &Credentials, label: &str, file: &str) -> LogEntry {
    LogEntry::new(
        Level::Debug,
        format!("eQSL: {label} request: POST {IMPORT_URL}; multipart field Filename; body: {}", c.hide(file).replace('\n', " ")),
    )
}

/// Wpis DEBUG z wynikiem paczki: liczby rekordów wysłanych, dodanych i z ostrzeżeniem.
fn summary(label: &str, reply: &ImportReply) -> LogEntry {
    let dup = reply.warnings.iter().filter(|w| w.duplicate).count();
    LogEntry::new(
        Level::Debug,
        format!(
            "eQSL: {label}: sent {}, added {}, duplicate {dup}, rejected {}",
            reply.total,
            reply.added,
            reply.warnings.len() - dup
        ),
    )
}

/// Wysłanie jednej paczki i odczyt odpowiedzi.
async fn send(transport: &dyn Transport, c: &Credentials, qsos: &[QsoForUpload], label: &str, log: &Sink) -> Result<ImportReply, ServiceError> {
    let file = batch_file(c, qsos);
    log(&[LogEntry::new(Level::Debug, format!("eQSL: {label}, {} QSO(s)", qsos.len())), request_entry(c, label, &file)]);
    let resp = transport.post_file(IMPORT_URL.to_owned(), file.into_bytes()).await?;
    match parse_import(&resp) {
        Ok(reply) => {
            log(&[summary(label, &reply)]);
            Ok(reply)
        }
        Err(e) => {
            if matches!(e, ServiceError::Protocol(_)) {
                let lines = text_lines(&resp.body);
                log(&[LogEntry::new(Level::Warn, c.hide(&format!("eQSL: unreadable upload reply ({label}): {}", fragment(&lines))))]);
            }
            Err(e)
        }
    }
}

/// Wysyłka paczkami po [`BATCH`] QSO; QSO z niejednoznacznym ostrzeżeniem idą drugi raz
/// pojedynczo (design D2). Błąd po części paczek przerywa wysyłkę z wynikami już znanymi.
pub async fn upload(transport: Arc<dyn Transport>, c: Credentials, qsos: Vec<QsoForUpload>, log: Sink) -> Result<UploadOutcome, ServiceError> {
    let total = qsos.len().div_ceil(BATCH);
    let mut out = UploadOutcome::default();
    for (i, chunk) in qsos.chunks(BATCH).enumerate() {
        let label = format!("batch {}/{total}", i + 1);
        let step = async {
            let reply = send(transport.as_ref(), &c, chunk, &label, &log).await?;
            let (mut results, again) = match assign(&reply, chunk) {
                Ok(r) => r,
                Err(e) => {
                    log(&[LogEntry::new(Level::Warn, format!("eQSL: unreadable upload reply ({label}): {e}"))]);
                    return Err(e);
                }
            };
            if !again.is_empty() {
                log(&[LogEntry::new(Level::Debug, format!("eQSL: {label}: {} ambiguous warning match(es), sending one by one", again.len()))]);
            }
            for j in again {
                let one = std::slice::from_ref(&chunk[j]);
                let reply = send(transport.as_ref(), &c, one, &format!("{label} QSO {}", j + 1), &log).await?;
                results.extend(assign(&reply, one)?.0);
            }
            Ok::<_, ServiceError>(results)
        };
        match step.await {
            Ok(results) => out.results.extend(results),
            Err(e) if out.results.is_empty() => return Err(e),
            Err(e) => {
                out.interrupted = Some(e);
                return Ok(out);
            }
        }
    }
    Ok(out)
}

/// Protokół wysyłki eQSL dla przebiegu „Wyślij oczekujące”.
pub struct EqslUploader {
    pub credentials: Credentials,
    pub transport: Arc<dyn Transport>,
}

impl EqslUploader {
    pub fn new(e: &EqslSettings) -> Self {
        Self { credentials: Credentials::from_settings(e), transport: transport() }
    }
}

impl Uploader for EqslUploader {
    fn upload(&self, qsos: Vec<QsoForUpload>) -> BoxFuture<Result<UploadOutcome, ServiceError>> {
        Box::pin(upload(self.transport.clone(), self.credentials.clone(), qsos, Arc::new(crate::services::log)))
    }
}

// ---------------------------------------------------------------------------------------------
// Skrzynka potwierdzeń.

/// Wynik strony `DownloadInBox.cfm` (design D3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InboxPage {
    /// Adres pliku `.adi` z potwierdzeniami.
    File(String),
    Empty,
}

/// Adres budowy pliku skrzynki; `since` to `YYYYMMDD` ostatniego udanego pobrania.
pub fn inbox_url(c: &Credentials, since: Option<&str>) -> String {
    let mut url = reqwest::Url::parse(INBOX_URL).expect("stały adres");
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("UserName", &c.user).append_pair("Password", &c.password());
        if let Some(s) = since {
            q.append_pair("RcvdSince", s);
        }
        if let Some(n) = &c.nickname {
            q.append_pair("QTHNickname", n);
        }
    }
    url.to_string()
}

/// Odczyt strony skrzynki: link do pliku `.adi`, pusta skrzynka albo błąd.
pub fn parse_inbox(resp: &Response) -> Result<InboxPage, ServiceError> {
    if resp.status != 200 {
        return Err(ServiceError::Server(resp.status));
    }
    let lines = text_lines(&resp.body);
    if lines.iter().any(|l| l.contains("No such Username/Password")) {
        return Err(ServiceError::AuthRejected);
    }
    if lines.iter().any(|l| l.contains("You have no log entries")) {
        return Ok(InboxPage::Empty);
    }
    let html = String::from_utf8_lossy(&resp.body);
    // Atrybut bywa pisany wielkimi literami (`<A HREF="../downloadedfiles/….adi">`).
    let lower = html.to_ascii_lowercase();
    let href = lower
        .match_indices("href=\"")
        .filter_map(|(i, m)| {
            let start = i + m.len();
            let end = start + lower[start..].find('"')?;
            Some(&html[start..end])
        })
        .find(|h| h.to_ascii_lowercase().ends_with(".adi"));
    match href.and_then(|h| reqwest::Url::parse(INBOX_URL).ok()?.join(h).ok()) {
        Some(url) => Ok(InboxPage::File(url.to_string())),
        None => Err(ServiceError::Protocol(format!("eQSL: no inbox file in reply: {}", fragment(&lines)))),
    }
}

/// Liczba rekordów pliku ADIF (wpis DEBUG).
pub fn count_records(data: &[u8]) -> usize {
    String::from_utf8_lossy(data).to_ascii_uppercase().matches("<EOR>").count()
}

/// Pobranie skrzynki: strona budowy pliku, a potem plik `.adi` (design D3).
pub async fn download(transport: Arc<dyn Transport>, c: Credentials, since: Option<String>, log: Sink) -> Result<Vec<u8>, ServiceError> {
    let url = inbox_url(&c, since.as_deref());
    log(&[crate::services::request_entry(crate::services::ServiceId::Eqsl, "GET", &url)]);
    let resp = transport.get(url).await?;
    let page = match parse_inbox(&resp) {
        Ok(p) => p,
        Err(e) => {
            if matches!(e, ServiceError::Protocol(_)) {
                log(&[LogEntry::new(Level::Warn, c.hide(&format!("eQSL: unreadable inbox reply: {}", fragment(&text_lines(&resp.body)))))]);
            }
            return Err(e);
        }
    };
    let data = match page {
        InboxPage::Empty => b"eQSL inbox: no log entries\n<EOH>\n".to_vec(),
        InboxPage::File(file) => {
            log(&[crate::services::request_entry(crate::services::ServiceId::Eqsl, "GET", &file)]);
            let resp = transport.get(file).await?;
            if resp.status != 200 {
                return Err(ServiceError::Server(resp.status));
            }
            resp.body
        }
    };
    log(&[LogEntry::new(Level::Debug, format!("eQSL: inbox file has {} record(s)", count_records(&data)))]);
    Ok(data)
}

/// Protokół pobierania potwierdzeń eQSL.
pub struct EqslInbox {
    pub credentials: Credentials,
    pub transport: Arc<dyn Transport>,
}

impl EqslInbox {
    pub fn new(e: &EqslSettings) -> Self {
        Self { credentials: Credentials::from_settings(e), transport: transport() }
    }
}

impl ConfirmationSource for EqslInbox {
    fn source(&self) -> QslSource {
        QslSource::Eqsl
    }

    fn download(&self, since: Option<String>) -> BoxFuture<Result<Vec<u8>, ServiceError>> {
        Box::pin(download(self.transport.clone(), self.credentials.clone(), since, Arc::new(crate::services::log)))
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::sync::Mutex;

    thread_local! {
        pub static FAKE: RefCell<Option<Arc<dyn Transport>>> = const { RefCell::new(None) };
    }

    /// Zapytanie zapisane przez atrapę.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Sent {
        Post { url: String, file: String },
        Get(String),
    }

    /// Atrapa transportu: kolejne odpowiedzi z kolejki i zapis zapytań.
    #[derive(Default)]
    pub struct FakeTransport {
        pub replies: Mutex<VecDeque<Result<Response, ServiceError>>>,
        pub sent: Mutex<Vec<Sent>>,
    }

    impl FakeTransport {
        pub fn new(replies: Vec<Result<Response, ServiceError>>) -> Arc<Self> {
            Arc::new(Self { replies: Mutex::new(replies.into()), sent: Mutex::default() })
        }

        fn next(&self) -> Result<Response, ServiceError> {
            self.replies.lock().unwrap().pop_front().unwrap_or(Err(ServiceError::Network("no reply".into())))
        }
    }

    impl Transport for FakeTransport {
        fn post_file(&self, url: String, file: Vec<u8>) -> BoxFuture<Result<Response, ServiceError>> {
            self.sent.lock().unwrap().push(Sent::Post { url, file: String::from_utf8_lossy(&file).into_owned() });
            let r = self.next();
            Box::pin(async move { r })
        }

        fn get(&self, url: String) -> BoxFuture<Result<Response, ServiceError>> {
            self.sent.lock().unwrap().push(Sent::Get(url));
            let r = self.next();
            Box::pin(async move { r })
        }
    }

    /// Włącza atrapę w tym wątku (konta tworzone przez `ServiceId::account`).
    pub fn install(fake: Arc<FakeTransport>) {
        FAKE.with(|f| *f.borrow_mut() = Some(fake));
    }

    /// Zapisana odpowiedź eQSL z `tests/data/eqsl/`.
    pub fn sample(name: &str) -> Vec<u8> {
        std::fs::read(format!("{}/tests/data/eqsl/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    pub fn ok(body: Vec<u8>) -> Result<Response, ServiceError> {
        Ok(Response { status: 200, body })
    }

    /// Odpowiedź wysyłki w formacie eQSL z podanymi wierszami.
    pub fn reply(lines: &[&str]) -> Result<Response, ServiceError> {
        let body = format!(
            "<HTML><HEAD><TITLE>eQSL</TITLE><script>var x = '<b>';</script></HEAD><BODY>\n<!-- Reply form eQSL.cc ADIF Real-time Interface -->\n{}\n</BODY></HTML>",
            lines.iter().map(|l| format!("{l}<BR>")).collect::<Vec<_>>().join("\n")
        );
        ok(body.into_bytes())
    }

    pub fn qso(call: &str, time: &str, band: &str, mode: &str) -> QsoForUpload {
        let mut q = crate::clublog::tests::qso(call);
        q.qso_time = time.to_owned();
        q.band = Some(band.to_owned());
        q.mode = mode.to_owned();
        q.freq_hz = None;
        q
    }

    fn creds() -> Credentials {
        Credentials { user: "SP9ABC".into(), password: Secret::new("tajne-haslo"), nickname: None }
    }

    type Logged = Arc<Mutex<Vec<LogEntry>>>;

    fn sink() -> (Sink, Logged) {
        let logged: Logged = Arc::default();
        let l = logged.clone();
        (Arc::new(move |e: &[LogEntry]| l.lock().unwrap().extend_from_slice(e)), logged)
    }

    async fn run(replies: Vec<Result<Response, ServiceError>>, qsos: &[QsoForUpload]) -> (Result<UploadOutcome, ServiceError>, Arc<FakeTransport>, Vec<LogEntry>) {
        let fake = FakeTransport::new(replies);
        let (log, logged) = sink();
        let r = upload(fake.clone(), creds(), qsos.to_vec(), log).await;
        let entries = logged.lock().unwrap().clone();
        (r, fake, entries)
    }

    fn field<'a>(file: &'a str, name: &str) -> Vec<&'a str> {
        let tag = format!("<{name}:");
        file.match_indices(&tag)
            .map(|(i, _)| {
                let rest = &file[i + tag.len()..];
                let (len, rest) = rest.split_once('>').unwrap();
                &rest[..len.split(':').next().unwrap().parse::<usize>().unwrap()]
            })
            .collect()
    }

    #[test]
    fn rekord_ft4_tylko_z_polami_wysylki() {
        let mut q = qso("DL1ABC", "2026-12-20T10:05:00Z", "20M", "FT4");
        q.freq_hz = Some(14_080_000);
        q.rst_sent = Some("-10".into());
        q.name = Some("Hans".into());
        q.qth = Some("Berlin".into());
        q.operator = Some("SP9XYZ".into());
        let r = record(&q, Some("Dom"));
        assert_eq!(field(&r, "MODE"), ["MFSK"]);
        assert_eq!(field(&r, "SUBMODE"), ["FT4"]);
        assert_eq!(field(&r, "CALL"), ["DL1ABC"]);
        assert_eq!(field(&r, "QSO_DATE"), ["20261220"]);
        assert!(field(&r, "BAND")[0].eq_ignore_ascii_case("20M"));
        assert_eq!(field(&r, "RST_SENT"), ["-10"]);
        assert_eq!(field(&r, "APP_EQSL_QTH_NICKNAME"), ["Dom"]);
        assert_eq!(field(&r, "FREQ").len(), 1);
        for name in ["NAME", "QTH", "OPERATOR", "COMMENT", "STATION_CALLSIGN", "MY_GRIDSQUARE", "RST_RCVD"] {
            assert!(field(&r, name).is_empty(), "{name} w {r}");
        }
        assert!(field(&record(&q, None), "APP_EQSL_QTH_NICKNAME").is_empty());
    }

    /// add-vucc-award 3.4: z nowych pól eQSL dostaje tylko propagację.
    #[test]
    fn propagacja_w_rekordzie() {
        let mut q = qso("DL1ABC", "2026-12-20T10:05:00Z", "2M", "CW");
        q.prop = oxilog_core::model::Propagation {
            prop_mode: Some("SAT".into()),
            sat_name: Some("RS-44".into()),
            band_rx: Some("70CM".into()),
            freq_rx: Some(435_650_000),
            vucc_grids: Some("JO90,JO91".into()),
            my_vucc_grids: Some("KN09,KN19".into()),
        };
        let r = record(&q, None);
        assert_eq!(field(&r, "PROP_MODE"), ["SAT"]);
        for name in ["SAT_NAME", "BAND_RX", "FREQ_RX", "VUCC_GRIDS", "MY_VUCC_GRIDS"] {
            assert!(field(&r, name).is_empty(), "{name} w {r}");
        }
    }

    #[test]
    fn naglowek_z_danymi_konta() {
        let f = batch_file(&creds(), &[qso("DL1ABC", "2026-12-20T10:05:00Z", "20M", "CW")]);
        assert_eq!(field(&f, "EQSL_USER"), ["SP9ABC"]);
        assert_eq!(field(&f, "EQSL_PSWD"), ["tajne-haslo"]);
        assert!(f.find("<EOH>").unwrap() < f.find("<CALL:").unwrap());
        assert!(f.trim_end().ends_with("<EOR>"));
    }

    #[test]
    fn tekst_strony_bez_skryptow() {
        let lines = text_lines(&sample("import-batch.html"));
        assert!(lines.iter().any(|l| l == "Result: 2 out of 4 records added"), "{lines:?}");
        assert!(!lines.iter().any(|l| l.contains("function")), "{lines:?}");
    }

    #[test]
    fn ostrzezenia_eqsl() {
        let w = parse_warning("Y=2026 M=12 D=20 TEST-SWL 20M CW Bad record: Duplicate");
        assert_eq!((w.date.as_deref(), w.call.as_deref(), w.band.as_deref(), w.mode.as_deref()), (Some("20261220"), Some("TEST-SWL"), Some("20M"), Some("CW")));
        assert!(w.duplicate);
        let w = parse_warning("Y=2026 M=12 D=20 TEST-SWL 20M Bad Mode: XYZ");
        assert_eq!((w.band.as_deref(), w.mode.as_deref(), w.reason.as_str(), w.duplicate), (Some("20M"), None, "Bad Mode: XYZ", false));
        let w = parse_warning("Y=2026 M=1 D=5 TEST-SWL Bad Band/Freq: 99M");
        assert_eq!((w.date.as_deref(), w.band.as_deref(), w.reason.as_str()), (Some("20260105"), None, "Bad Band/Freq: 99M"));
    }

    #[test]
    fn zapisane_odpowiedzi_wysylki() {
        let r = parse_import(&ok(sample("import-batch.html")).unwrap()).unwrap();
        assert_eq!((r.added, r.total, r.warnings.len()), (2, 4, 2));
        let r = parse_import(&ok(sample("import-batch-again.html")).unwrap()).unwrap();
        assert_eq!((r.added, r.total), (0, 4));
        assert_eq!(r.warnings.iter().filter(|w| w.duplicate).count(), 2);
        assert_eq!(r.warnings[2].mode.as_deref(), Some("MFSK"));
        let r = parse_import(&ok(sample("import-one-duplicate.html")).unwrap()).unwrap();
        assert!(r.warnings[0].duplicate);
        assert_eq!(parse_import(&ok(sample("import-badlogin.html")).unwrap()), Err(ServiceError::AuthRejected));
        assert_eq!(parse_import(&Response { status: 503, body: Vec::new() }), Err(ServiceError::Server(503)));
        assert!(matches!(parse_import(&ok(sample("inbox-empty.html")).unwrap()), Err(ServiceError::Protocol(_))), "strona bez wyniku");
    }

    /// Pliki wysłane w kolejnych zapytaniach.
    fn files(fake: &FakeTransport) -> Vec<String> {
        fake.sent.lock().unwrap().iter().map(|s| match s { Sent::Post { url, file } => { assert_eq!(url, IMPORT_URL); file.clone() } Sent::Get(u) => panic!("GET {u}") }).collect()
    }

    #[tokio::test]
    async fn wszystkie_dodane() {
        let qsos = [qso("DL1ABC", "2026-12-20T10:00:00Z", "20M", "CW"), qso("OK1XYZ", "2026-12-20T10:05:00Z", "40M", "SSB")];
        let (r, fake, log) = run(vec![reply(&["Information: Received 300 bytes", "Result: 2 out of 2 records added"])], &qsos).await;
        let r = r.unwrap();
        assert_eq!(r.results, vec![(qsos[0].id, QsoResult::Accepted), (qsos[1].id, QsoResult::Accepted)]);
        let files = files(&fake);
        assert_eq!(files.len(), 1);
        assert!(log.iter().any(|e| e.level == Level::Debug && e.text == "eQSL: batch 1/1: sent 2, added 2, duplicate 0, rejected 0"), "{log:?}");
        assert!(!log.iter().any(|e| e.text.contains("tajne-haslo")), "hasło w Dzienniku");
        assert!(log.iter().any(|e| e.text.contains("<EQSL_PSWD:11><hidden>")), "{log:?}");
    }

    #[tokio::test]
    async fn duplikat_i_blad_rekordu() {
        let qsos = [
            qso("DL1ABC", "2026-12-20T10:00:00Z", "20M", "CW"),
            qso("OK1XYZ", "2026-12-20T10:05:00Z", "40M", "XYZ"),
            qso("G4ELZ", "2026-12-21T10:05:00Z", "20M", "FT4"),
        ];
        let (r, _, _) = run(
            vec![reply(&[
                "Warning: Y=2026 M=12 D=20 DL1ABC 20M CW Bad record: Duplicate",
                "Warning: Y=2026 M=12 D=20 OK1XYZ 40M Bad Mode: XYZ",
                "Result: 1 out of 3 records added",
            ])],
            &qsos,
        )
        .await;
        assert_eq!(
            r.unwrap().results,
            vec![(qsos[0].id, QsoResult::Present), (qsos[1].id, QsoResult::Rejected("Bad Mode: XYZ".into())), (qsos[2].id, QsoResult::Accepted)]
        );
    }

    #[tokio::test]
    async fn bledne_haslo() {
        let qsos = [qso("DL1ABC", "2026-12-20T10:00:00Z", "20M", "CW")];
        let (r, _, _) = run(vec![ok(sample("import-badlogin.html"))], &qsos).await;
        assert_eq!(r, Err(ServiceError::AuthRejected));
    }

    #[tokio::test]
    async fn nieczytelna_odpowiedz() {
        let qsos: Vec<_> = (0..5).map(|i| qso(&format!("DL{i}ABC"), "2026-12-20T10:00:00Z", "20M", "CW")).collect();
        for bad in [ok(b"<html><body>Maintenance, password tajne-haslo</body></html>".to_vec()), reply(&["Result: 3 out of 5 records added"])] {
            let (r, _, log) = run(vec![bad], &qsos).await;
            assert!(matches!(r, Err(ServiceError::Protocol(_))), "{r:?}");
            let warn: Vec<_> = log.iter().filter(|e| e.level == Level::Warn).collect();
            assert_eq!(warn.len(), 1, "{log:?}");
            assert!(warn[0].text.starts_with("eQSL: unreadable upload reply"), "{}", warn[0].text);
            assert!(!warn[0].text.contains("tajne-haslo"), "{}", warn[0].text);
        }
    }

    #[tokio::test]
    async fn ten_sam_znak_w_odstepie_minut() {
        // Dwa QSO z tym samym znakiem tego samego dnia: ostrzeżenie bez godziny jest
        // niejednoznaczne, więc oba idą drugi raz pojedynczo.
        let qsos = [
            qso("DL1ABC", "2026-12-20T10:00:00Z", "20M", "CW"),
            qso("DL1ABC", "2026-12-20T10:03:00Z", "20M", "CW"),
            qso("OK1XYZ", "2026-12-20T10:05:00Z", "40M", "CW"),
        ];
        let dup = "Warning: Y=2026 M=12 D=20 DL1ABC 20M CW Bad record: Duplicate";
        let (r, fake, log) = run(
            vec![
                reply(&[dup, "Result: 2 out of 3 records added"]),
                reply(&[dup, "Result: 0 out of 1 records added"]),
                reply(&[dup, "Result: 0 out of 1 records added"]),
            ],
            &qsos,
        )
        .await;
        let r = r.unwrap();
        assert_eq!(r.results, vec![(qsos[2].id, QsoResult::Accepted), (qsos[0].id, QsoResult::Present), (qsos[1].id, QsoResult::Present)]);
        let files = files(&fake);
        assert_eq!(files.len(), 3);
        assert_eq!(field(&files[1], "TIME_ON"), ["100000"]);
        assert_eq!(field(&files[2], "TIME_ON"), ["100300"]);
        assert!(log.iter().any(|e| e.text.contains("2 ambiguous warning match(es)")), "{log:?}");
    }

    #[tokio::test]
    async fn paczki_po_250() {
        let qsos: Vec<_> = (0..600).map(|i| qso(&format!("DL{i}ABC"), "2026-12-20T10:00:00Z", "20M", "CW")).collect();
        let replies = [250, 250, 100].iter().map(|n| reply(&[&format!("Result: {n} out of {n} records added")])).collect();
        let (r, fake, _) = run(replies, &qsos).await;
        assert_eq!(r.unwrap().results.len(), 600);
        let counts: Vec<usize> = files(&fake).iter().map(|f| field(f, "CALL").len()).collect();
        assert_eq!(counts, [250, 250, 100]);
    }

    #[tokio::test]
    async fn blad_drugiej_paczki_przerywa() {
        let qsos: Vec<_> = (0..300).map(|i| qso(&format!("DL{i}ABC"), "2026-12-20T10:00:00Z", "20M", "CW")).collect();
        let (r, _, _) = run(vec![reply(&["Result: 250 out of 250 records added"]), Err(ServiceError::Timeout)], &qsos).await;
        let r = r.unwrap();
        assert_eq!(r.results.len(), 250);
        assert_eq!(r.interrupted, Some(ServiceError::Timeout));
    }

    /// add-eqsl-sync 2.3: zapytanie wysyłki odebrane przez lokalny serwer: `POST` multipart
    /// z polem `Filename`, hasło tylko w treści pliku, adres bez danych konta.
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
                let text = String::from_utf8_lossy(&buf).into_owned();
                if n == 0 || text.trim_end().ends_with("--") {
                    break;
                }
            }
            let body = sample("import-one-duplicate.html");
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            sock.write_all(head.as_bytes()).await.unwrap();
            sock.write_all(&body).await.unwrap();
            String::from_utf8_lossy(&buf).into_owned()
        });
        let q = qso("DL1ABC", "2026-12-20T10:00:00Z", "20M", "CW");
        let file = batch_file(&creds(), std::slice::from_ref(&q));
        let client = reqwest::Client::new();
        let url = format!("http://{addr}/qslcard/ImportADIF.cfm");
        let resp = response(post_request(&client, &url, file.into_bytes()).send().await.unwrap()).await.unwrap();
        let request = server.await.unwrap();
        let first = request.lines().next().unwrap();
        assert_eq!(first, "POST /qslcard/ImportADIF.cfm HTTP/1.1");
        assert!(!first.contains("tajne-haslo") && !first.contains("SP9ABC"), "dane konta w adresie: {first}");
        assert!(request.to_ascii_lowercase().contains("content-type: multipart/form-data"), "{request}");
        assert!(request.contains("name=\"Filename\"; filename=\"oxilog.adi\""), "{request}");
        assert!(request.contains("<EQSL_PSWD:11>tajne-haslo"), "{request}");
        let reply = parse_import(&resp).unwrap();
        assert_eq!(assign(&reply, std::slice::from_ref(&q)).unwrap().0, vec![(q.id, QsoResult::Present)]);
    }

    #[test]
    fn strony_skrzynki() {
        assert_eq!(
            parse_inbox(&ok(sample("inbox-ok.html")).unwrap()),
            Ok(InboxPage::File("https://www.eqsl.cc/downloadedfiles/IGEHG-H2L117162.adi".into()))
        );
        assert_eq!(parse_inbox(&ok(sample("inbox-empty.html")).unwrap()), Ok(InboxPage::Empty));
        assert_eq!(parse_inbox(&ok(sample("inbox-badlogin.html")).unwrap()), Err(ServiceError::AuthRejected));
        assert!(matches!(parse_inbox(&ok(b"<html>?</html>".to_vec()).unwrap()), Err(ServiceError::Protocol(_))));
        assert_eq!(count_records(&sample("inbox.adi")), 12);
    }

    #[test]
    fn adres_skrzynki() {
        let mut c = creds();
        let url = inbox_url(&c, None);
        assert!(!url.contains("RcvdSince"), "pierwsze pobranie: wszystkie");
        assert!(url.contains("UserName=SP9ABC") && url.contains("Password=tajne-haslo"));
        c.nickname = Some("Dom 2".into());
        let url = inbox_url(&c, Some("20261201"));
        assert!(url.contains("RcvdSince=20261201") && url.contains("QTHNickname=Dom+2"), "{url}");
    }

    #[tokio::test]
    async fn pobranie_skrzynki() {
        let fake = FakeTransport::new(vec![ok(sample("inbox-ok.html")), ok(sample("inbox.adi"))]);
        let (log, logged) = sink();
        let data = download(fake.clone(), creds(), Some("20261201".into()), log).await.unwrap();
        assert_eq!(data, sample("inbox.adi"));
        let sent = fake.sent.lock().unwrap().clone();
        assert!(matches!(&sent[1], Sent::Get(u) if u == "https://www.eqsl.cc/downloadedfiles/IGEHG-H2L117162.adi"));
        let logged = logged.lock().unwrap().clone();
        assert!(logged.iter().any(|e| e.level == Level::Debug && e.text == "eQSL: inbox file has 12 record(s)"), "{logged:?}");
        assert!(!logged.iter().any(|e| e.text.contains("tajne-haslo")), "{logged:?}");
        assert!(logged.iter().any(|e| e.text.contains("Password=***")), "{logged:?}");
    }

    #[tokio::test]
    async fn pusta_skrzynka() {
        let fake = FakeTransport::new(vec![ok(sample("inbox-empty.html"))]);
        let (log, logged) = sink();
        let data = download(fake.clone(), creds(), None, log).await.unwrap();
        assert_eq!(count_records(&data), 0);
        assert_eq!(fake.sent.lock().unwrap().len(), 1);
        assert!(logged.lock().unwrap().iter().any(|e| e.text == "eQSL: inbox file has 0 record(s)"));
    }
}
