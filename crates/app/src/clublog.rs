//! Wysyłka QSO do Club Log przez REST API (add-clublog-upload): paczki po najwyżej 100 QSO
//! (design D1).

use std::sync::Arc;

use oxilog_core::adif::{Field, from_qso, write_record};
use serde::Deserialize;

use crate::applog::Level;
use crate::secret::Secret;
use crate::services::{BoxFuture, LogEntry, QsoForUpload, QsoResult, ServiceError, UploadOutcome, Uploader};
use crate::settings::ClubLogSettings;

/// Adres wysyłki paczki QSO.
pub const BATCH_URL: &str = "https://clublog.org/api/v1/qso/batch";
/// Najwięcej QSO w jednej paczce (limit Club Log).
pub const BATCH: usize = 100;

/// Dane logowania Club Log: tylko token, jako `Secret`, więc nie trafi do `Debug`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credentials {
    pub token: Secret,
}

impl Credentials {
    pub fn from_settings(c: &ClubLogSettings) -> Self {
        Self { token: c.token.clone() }
    }
}

/// Odpowiedź HTTP na paczkę.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    /// Nagłówek `Retry-After` w sekundach.
    pub retry_after: Option<u64>,
    pub body: Vec<u8>,
}

/// Wysłanie jednej paczki (design D6): HTTPS w programie, atrapa w testach.
pub trait Transport: Send + Sync {
    fn post(&self, token: Secret, body: Vec<u8>) -> BoxFuture<Result<Response, ServiceError>>;
}

/// Transport HTTPS przez wspólny klient serwisów.
pub struct Https;

/// Zapytanie z paczką: token tylko w nagłówku `Authorization`, nigdy w adresie (design D3).
pub fn request(client: &reqwest::Client, token: &Secret, body: Vec<u8>) -> reqwest::RequestBuilder {
    client
        .post(BATCH_URL)
        .bearer_auth(token.expose().unwrap_or_default())
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body)
}

impl Transport for Https {
    fn post(&self, token: Secret, body: Vec<u8>) -> BoxFuture<Result<Response, ServiceError>> {
        Box::pin(async move {
            let client = crate::services::client().map_err(crate::services::from_reqwest)?;
            let resp = request(&client, &token, body).send().await.map_err(crate::services::from_reqwest)?;
            let status = resp.status().as_u16();
            let retry_after = resp
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse().ok());
            let body = resp.bytes().await.map_err(crate::services::from_reqwest)?.to_vec();
            Ok(Response { status, retry_after, body })
        })
    }
}

/// Protokół wysyłki Club Log dla przebiegu „Wyślij oczekujące”.
pub struct ClubLogUploader {
    pub credentials: Credentials,
    pub transport: Arc<dyn Transport>,
}

impl ClubLogUploader {
    pub fn new(c: &ClubLogSettings) -> Self {
        Self { credentials: Credentials::from_settings(c), transport: transport() }
    }
}

impl Uploader for ClubLogUploader {
    fn upload(&self, qsos: Vec<QsoForUpload>) -> BoxFuture<Result<UploadOutcome, ServiceError>> {
        Box::pin(upload(self.transport.clone(), self.credentials.clone(), qsos, Arc::new(crate::services::log)))
    }
}

#[derive(Deserialize)]
struct BatchReply {
    results: Vec<ItemReply>,
}

#[derive(Deserialize)]
struct ItemReply {
    status: String,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    test_mode: bool,
}

#[derive(Deserialize)]
struct ErrorReply {
    error: ErrorBody,
}

#[derive(Deserialize)]
struct ErrorBody {
    #[serde(default)]
    message: String,
}

/// Wynik jednej paczki z surowymi stanami Club Log do wpisu DEBUG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    pub results: Vec<QsoResult>,
    /// Surowe wartości `status` (`test_mode` osobno), w kolejności QSO.
    pub statuses: Vec<String>,
}

/// Odczyt odpowiedzi na paczkę `count` QSO (design D1, D5).
pub fn parse_batch(resp: &Response, count: usize) -> Result<Batch, ServiceError> {
    match resp.status {
        200 | 201 => {
            let reply: BatchReply = serde_json::from_slice(&resp.body)
                .map_err(|e| ServiceError::Protocol(format!("Club Log: unreadable reply: {e}")))?;
            if reply.results.len() != count {
                return Err(ServiceError::Protocol(format!("Club Log: {} results for {count} QSOs", reply.results.len())));
            }
            let statuses = reply.results.iter().map(|r| if r.test_mode { "test_mode".to_owned() } else { r.status.clone() }).collect();
            let results = reply
                .results
                .into_iter()
                .map(|r| {
                    let message = r.message.unwrap_or_default();
                    match r.status.as_str() {
                        _ if r.test_mode => QsoResult::Rejected(message),
                        "created" | "updated" => QsoResult::Accepted,
                        "duplicate" => QsoResult::Present,
                        "rejected" => QsoResult::Rejected(message),
                        other => QsoResult::Rejected(if message.is_empty() { format!("status {other}") } else { message }),
                    }
                })
                .collect();
            Ok(Batch { results, statuses })
        }
        401 | 403 => Err(ServiceError::AuthRejected),
        429 => Err(ServiceError::RateLimited(resp.retry_after)),
        422 => {
            let message = serde_json::from_slice::<ErrorReply>(&resp.body).map(|e| e.error.message).unwrap_or_default();
            Err(ServiceError::Protocol(format!("Club Log: {message}")))
        }
        code => Err(ServiceError::Server(code)),
    }
}

/// Znak logu Club Log dla QSO: efektywny znak stacji, wielkimi literami (design D8).
pub fn station_call(q: &QsoForUpload) -> String {
    q.station.text("station_call").unwrap_or_default().trim().to_uppercase()
}

/// Treść zapytania z paczką: `{"qsos": [{"call": <znak stacji QSO>, "adif": <rekord>}]}`
/// (design D2, D8). QSO jednej paczki mogą mieć różne znaki stacji.
pub fn batch_body(qsos: &[QsoForUpload]) -> Vec<u8> {
    let items: Vec<serde_json::Value> = qsos.iter().map(|q| serde_json::json!({ "call": station_call(q), "adif": record(q) })).collect();
    serde_json::to_vec(&serde_json::json!({ "qsos": items })).unwrap_or_default()
}

/// Wpis DEBUG z całym zapytaniem paczki; token zastąpiony znacznikiem (wpisy nie mogą zawierać
/// danych logowania).
pub fn request_entry(n: usize, total: usize, body: &[u8]) -> String {
    format!(
        "Club Log: batch {n}/{total} request: POST {BATCH_URL}; Authorization: Bearer <hidden>; Content-Type: application/json; User-Agent: OxiLog/{}; body: {}",
        env!("CARGO_PKG_VERSION"),
        String::from_utf8_lossy(body)
    )
}

/// Wpis DEBUG z wynikami paczki: kod HTTP i liczba wyników każdego rodzaju, nazwami Club Log.
fn summary(n: usize, total: usize, status: u16, statuses: &[String]) -> String {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for s in statuses {
        match counts.iter_mut().find(|(k, _)| k == s) {
            Some((_, c)) => *c += 1,
            None => counts.push((s.clone(), 1)),
        }
    }
    let list: Vec<String> = counts.iter().map(|(k, c)| format!("{k} {c}")).collect();
    format!("Club Log: batch {n}/{total}: HTTP {status}, {}", list.join(", "))
}

/// Ujście wpisów Dziennika: `services::log` w programie, zbieranie wpisów w testach.
pub type Sink = Arc<dyn Fn(&[LogEntry]) + Send + Sync>;

/// Wysyłka paczkami (design D1, D4): wyniki kolejnych paczek, a przy błędzie przerwanie
/// z wynikami paczek już przyjętych.
pub async fn upload(transport: Arc<dyn Transport>, c: Credentials, qsos: Vec<QsoForUpload>, log: Sink) -> Result<UploadOutcome, ServiceError> {
    let total = qsos.len().div_ceil(BATCH);
    let mut out = UploadOutcome::default();
    for (i, chunk) in qsos.chunks(BATCH).enumerate() {
        let n = i + 1;
        let body = batch_body(chunk);
        log(&[
            LogEntry::new(Level::Debug, format!("Club Log: batch {n}/{total}, {} QSO(s)", chunk.len())),
            LogEntry::new(Level::Debug, request_entry(n, total, &body)),
        ]);
        let result = match transport.post(c.token.clone(), body).await {
            Ok(resp) => parse_batch(&resp, chunk.len()).map(|b| (resp.status, b)).map_err(|e| (Some(resp.status), e)),
            Err(e) => Err((None, e)),
        };
        match result {
            Ok((status, batch)) => {
                log(&[LogEntry::new(Level::Debug, summary(n, total, status, &batch.statuses))]);
                out.results.extend(chunk.iter().map(|q| q.id).zip(batch.results));
            }
            Err((status, e)) => {
                let mut entries = Vec::new();
                if let Some(status) = status {
                    entries.push(LogEntry::new(Level::Debug, format!("Club Log: batch {n}/{total}: HTTP {status}")));
                }
                if let ServiceError::RateLimited(after) = &e {
                    let after = after.map_or_else(|| "unknown".to_owned(), |s| format!("{s} s"));
                    entries.push(LogEntry::new(Level::Warn, format!("Club Log: rate limit reached at batch {n}/{total}; retry after {after}")));
                }
                log(&entries);
                if out.results.is_empty() {
                    return Err(e);
                }
                out.interrupted = Some(e);
                return Ok(out);
            }
        }
    }
    Ok(out)
}

/// Pola ADIF wysyłane do Club Log (spec „Zawartość wysyłki do Club Log”): bez imienia, QTH,
/// pól stacji i pól dodatkowych.
const FIELDS: &[&str] = &[
    "CALL",
    "QSO_DATE",
    "TIME_ON",
    "BAND",
    "FREQ",
    "MODE",
    "SUBMODE",
    "RST_SENT",
    "RST_RCVD",
    "GRIDSQUARE",
    "QSL_RCVD",
    "QSLRDATE",
    "LOTW_QSL_RCVD",
    "LOTW_QSLRDATE",
];

/// Rekord ADIF jednego QSO dla Club Log (design D2), zakończony `<EOR>`. Stan potwierdzenia
/// jest w nim tylko dla otrzymanego (constrain-adif-columns D3).
pub fn record(q: &QsoForUpload) -> String {
    let pending = |f: &Field| matches!(f.name.as_str(), "QSL_RCVD" | "LOTW_QSL_RCVD") && f.value != "Y";
    let fields: Vec<Field> = from_qso(q).into_iter().filter(|f| FIELDS.contains(&f.name.as_str()) && !pending(f)).collect();
    let mut out = String::new();
    write_record(&mut out, &fields);
    out.trim_end().to_owned()
}


/// Transport programu; w testach atrapa włączona w tym wątku przez `tests::install`.
fn transport() -> Arc<dyn Transport> {
    #[cfg(test)]
    if let Some(t) = tests::FAKE.with(|f| f.borrow().clone()) {
        return t;
    }
    Arc::new(Https)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use oxilog_core::model::{Confirmation, Qso};
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::sync::Mutex;

    thread_local! {
        pub static FAKE: RefCell<Option<Arc<dyn Transport>>> = const { RefCell::new(None) };
    }

    /// Atrapa transportu: kolejne odpowiedzi z kolejki i zapis wysłanych paczek.
    #[derive(Default)]
    pub struct FakeTransport {
        pub replies: Mutex<VecDeque<Result<Response, ServiceError>>>,
        /// Treść każdej wysłanej paczki (JSON).
        pub bodies: Mutex<Vec<serde_json::Value>>,
        /// Token każdego zapytania.
        pub tokens: Mutex<Vec<String>>,
    }

    impl Transport for FakeTransport {
        fn post(&self, token: Secret, body: Vec<u8>) -> BoxFuture<Result<Response, ServiceError>> {
            self.tokens.lock().unwrap().push(token.expose().unwrap_or_default().to_owned());
            let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
            let count = json["qsos"].as_array().map_or(0, Vec::len);
            self.bodies.lock().unwrap().push(json);
            // Bez zaplanowanej odpowiedzi: wszystkie QSO paczki przyjęte jako nowe.
            let r = self.replies.lock().unwrap().pop_front().unwrap_or_else(|| Ok(ok(&vec!["created"; count])));
            Box::pin(async move { r })
        }
    }

    /// Włącza atrapę transportu dla `ClubLogUploader` w tym wątku.
    pub fn install(fake: Arc<FakeTransport>) {
        FAKE.with(|f| *f.borrow_mut() = Some(fake));
    }

    /// Odpowiedź 200 z podanymi stanami (jak próbki, z normalnym tokenem: bez `test_mode`).
    pub fn ok(statuses: &[&str]) -> Response {
        let results: Vec<serde_json::Value> = statuses
            .iter()
            .map(|s| match *s {
                "rejected" => serde_json::json!({"status": "rejected", "qsoid": null, "message": "Invalid DXCC entity."}),
                s => serde_json::json!({"status": s, "qsoid": 123}),
            })
            .collect();
        reply(200, None, serde_json::to_vec(&serde_json::json!({ "results": results })).unwrap())
    }

    pub fn reply(status: u16, retry_after: Option<u64>, body: Vec<u8>) -> Response {
        Response { status, retry_after, body }
    }

    fn sample(name: &str) -> Vec<u8> {
        std::fs::read(format!("{}/tests/data/clublog/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    const TOKEN: &str = "cl_tajny_token_testowy";

    fn creds() -> Credentials {
        Credentials { token: Secret::new(TOKEN) }
    }

    fn qsos(n: usize) -> Vec<Qso> {
        (0..n).map(|i| qso(&format!("DL{i}ABC"))).collect()
    }

    /// Uruchamia wysyłkę na atrapie i zbiera wpisy Dziennika.
    async fn run(replies: Vec<Result<Response, ServiceError>>, qsos: &[Qso]) -> (Result<UploadOutcome, ServiceError>, Arc<FakeTransport>, Vec<LogEntry>) {
        let fake = Arc::new(FakeTransport { replies: Mutex::new(replies.into()), ..Default::default() });
        let entries = Arc::new(Mutex::new(Vec::new()));
        let sink = entries.clone();
        let r = upload(fake.clone(), creds(), qsos.to_vec(), Arc::new(move |e: &[LogEntry]| sink.lock().unwrap().extend_from_slice(e))).await;
        let entries = entries.lock().unwrap().clone();
        (r, fake, entries)
    }

    fn results(r: &Result<UploadOutcome, ServiceError>) -> Vec<QsoResult> {
        r.as_ref().unwrap().results.iter().map(|(_, r)| r.clone()).collect()
    }

    /// Scenariusz „Poprawione QSO”: `updated` daje „przyjęte”; paczka ma znak logu i rekord ADIF.
    #[tokio::test]
    async fn poprawione_qso() {
        let q = qsos(1);
        let (r, fake, _) = run(vec![Ok(ok(&["updated"]))], &q).await;
        assert_eq!(results(&r), [QsoResult::Accepted]);
        assert_eq!(r.as_ref().unwrap().results[0].0, q[0].id);
        let body = &fake.bodies.lock().unwrap()[0];
        assert_eq!(body["qsos"][0]["call"], "SP9ABC");
        assert_eq!(body["qsos"][0]["adif"], record(&q[0]));
        assert_eq!(*fake.tokens.lock().unwrap(), [TOKEN]);
    }

    /// Scenariusz „Odrzucone QSO” i duplikat: przyczyna z `message`, `duplicate` to „już obecne”;
    /// próbka znaku spoza konta daje odrzucenie z komunikatem Club Log.
    #[tokio::test]
    async fn odrzucone_qso() {
        let (r, _, _) = run(vec![Ok(ok(&["rejected", "duplicate"]))], &qsos(2)).await;
        assert_eq!(results(&r), [QsoResult::Rejected("Invalid DXCC entity.".into()), QsoResult::Present]);
        let (r, _, _) = run(vec![Ok(reply(200, None, sample("batch-wrong-call.json")))], &qsos(1)).await;
        assert_eq!(results(&r), [QsoResult::Rejected("That callsign is not on this account.".into())]);
    }

    /// Scenariusze „QSO dwóch znaków” i „Znak spoza konta”: jedna paczka z QSO różnych znaków
    /// stacji, każde z własnym `call`; znak spoza konta daje odrzucenie z komunikatem Club Log.
    #[tokio::test]
    async fn qso_roznych_znakow() {
        let mut q = qsos(3);
        q[1].station = oxilog_core::StationValues::new().with("station_call", "SP9ABC/P").unwrap();
        q[2].station = oxilog_core::StationValues::new().with("station_call", "SQ9XYZ").unwrap();
        let reply = br#"{"results":[{"status":"created","qsoid":1},{"status":"created","qsoid":2},{"status":"rejected","qsoid":null,"message":"That callsign is not on this account."}]}"#;
        let (r, fake, _) = run(vec![Ok(super::tests::reply(200, None, reply.to_vec()))], &q).await;
        let calls: Vec<String> = fake.bodies.lock().unwrap()[0]["qsos"].as_array().unwrap().iter().map(|i| i["call"].as_str().unwrap().to_owned()).collect();
        assert_eq!(calls, ["SP9ABC", "SP9ABC/P", "SQ9XYZ"], "jedna paczka, znak stacji każdego QSO");
        assert_eq!(results(&r), [QsoResult::Accepted, QsoResult::Accepted, QsoResult::Rejected("That callsign is not on this account.".into())]);
    }

    /// Scenariusz „Pierwsza wysyłka dużego logu”: 1200 QSO to 12 paczek po 100, wszystkie przyjęte.
    #[tokio::test]
    async fn pierwsza_wysylka_duzego_logu() {
        let (r, fake, _) = run(vec![], &qsos(1200)).await;
        let sizes: Vec<usize> = fake.bodies.lock().unwrap().iter().map(|b| b["qsos"].as_array().unwrap().len()).collect();
        assert_eq!(sizes, [100; 12]);
        let r = r.unwrap();
        assert_eq!(r.results.len(), 1200);
        assert!(r.results.iter().all(|(_, x)| *x == QsoResult::Accepted));
        assert_eq!(r.interrupted, None);
    }

    /// Scenariusz „Wysyłka tokenem testowym” na próbce: wynik `test_mode` to odrzucenie
    /// z komunikatem Club Log, więc stan QSO się nie zmieni (design D5).
    #[tokio::test]
    async fn wysylka_tokenem_testowym() {
        let (r, _, entries) = run(vec![Ok(reply(200, None, sample("batch-test-mode.json")))], &qsos(2)).await;
        assert_eq!(
            results(&r),
            [
                QsoResult::Rejected("Test mode: parameters ok, nothing stored.".into()),
                QsoResult::Rejected("FREQ 7.0250000 MHz in adif does not match BAND 20M.".into()),
            ]
        );
        assert!(entries.iter().any(|e| e.text == "Club Log: batch 1/1: HTTP 200, test_mode 1, rejected 1"), "{entries:?}");
    }

    /// Scenariusz „Odmowa w połowie wysyłki”: 250 QSO, trzecia paczka dostaje 401 (próbka).
    #[tokio::test]
    async fn odmowa_w_polowie_wysylki() {
        let q = qsos(250);
        let (r, fake, _) = run(vec![Ok(ok(&["created"; 100])), Ok(ok(&["created"; 100])), Ok(reply(401, None, sample("unauthorized.json")))], &q).await;
        let r = r.unwrap();
        assert_eq!(r.interrupted, Some(ServiceError::AuthRejected));
        let ids: Vec<_> = r.results.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, q[..200].iter().map(|q| q.id).collect::<Vec<_>>());
        assert_eq!(fake.bodies.lock().unwrap().len(), 3, "po odmowie bez kolejnych paczek");
        // Odmowa już przy pierwszej paczce: zwykły błąd, bez wyników.
        let (r, _, _) = run(vec![Ok(reply(403, None, br#"{"error":{"code":"forbidden","message":"x","details":null}}"#.to_vec()))], &qsos(3)).await;
        assert_eq!(r, Err(ServiceError::AuthRejected));
    }

    /// Scenariusz „Limit zapytań”: 150 QSO, druga paczka dostaje 429 z `Retry-After: 300`; wpis WARN.
    #[tokio::test]
    async fn limit_zapytan() {
        let body = br#"{"error":{"code":"rate_limited","message":"Too many requests.","details":null}}"#.to_vec();
        let (r, _, entries) = run(vec![Ok(ok(&["created"; 100])), Ok(reply(429, Some(300), body))], &qsos(150)).await;
        let r = r.unwrap();
        assert_eq!(r.results.len(), 100);
        assert_eq!(r.interrupted, Some(ServiceError::RateLimited(Some(300))));
        assert!(ServiceError::RateLimited(Some(300)).reason().contains("300"));
        assert!(
            entries.iter().any(|e| e.level == Level::Warn && e.text == "Club Log: rate limit reached at batch 2/2; retry after 300 s"),
            "{entries:?}"
        );
    }

    /// Inne błędy: 422 z komunikatem (próbka), 500, zła liczba wyników, błąd sieci.
    #[tokio::test]
    async fn bledy_paczki() {
        let (r, _, _) = run(vec![Ok(reply(422, None, sample("empty-batch.json")))], &qsos(1)).await;
        assert_eq!(r, Err(ServiceError::Protocol("Club Log: qsos must not be empty.".into())));
        let (r, _, _) = run(vec![Ok(reply(500, None, Vec::new()))], &qsos(1)).await;
        assert_eq!(r, Err(ServiceError::Server(500)));
        let (r, _, _) = run(vec![Ok(ok(&["created"]))], &qsos(2)).await;
        assert!(matches!(r, Err(ServiceError::Protocol(ref e)) if e.contains("1 results for 2")), "{r:?}");
        let (r, _, _) = run(vec![Err(ServiceError::Timeout)], &qsos(1)).await;
        assert_eq!(r, Err(ServiceError::Timeout));
    }

    /// add-clublog-upload 2.3 (design D3): zbudowane zapytanie ma token tylko w nagłówku
    /// `Authorization`, a adres to `BATCH_URL` bez parametrów.
    #[test]
    fn token_w_naglowku() {
        let client = crate::services::client().unwrap();
        let req = request(&client, &Secret::new(TOKEN), b"{}".to_vec()).build().unwrap();
        assert_eq!(req.method(), reqwest::Method::POST);
        assert_eq!(req.url().as_str(), BATCH_URL);
        assert!(!req.url().as_str().contains(TOKEN));
        assert_eq!(req.headers()[reqwest::header::AUTHORIZATION], format!("Bearer {TOKEN}").as_str());
        assert_eq!(req.headers()[reqwest::header::CONTENT_TYPE], "application/json");
    }

    /// Scenariusz „Paczki w Dzienniku”: wpisy DEBUG przed paczkami i z wynikami, bez tokenu.
    #[tokio::test]
    async fn paczki_w_dzienniku() {
        let (_, fake, entries) = run(vec![Ok(ok(&["created"; 100])), Ok(ok(&["created"; 50]))], &qsos(150)).await;
        assert!(entries.iter().all(|e| e.level == Level::Debug), "{entries:?}");
        let texts: Vec<&str> = entries.iter().map(|e| e.text.as_str()).collect();
        assert_eq!(texts[0], "Club Log: batch 1/2, 100 QSO(s)");
        assert_eq!(texts[2], "Club Log: batch 1/2: HTTP 200, created 100");
        assert_eq!(texts[3], "Club Log: batch 2/2, 50 QSO(s)");
        assert_eq!(texts[5], "Club Log: batch 2/2: HTTP 200, created 50");
        // Wpis z zapytaniem: metoda, adres, nagłówki z ukrytym tokenem i dokładnie wysłana treść.
        for (i, n) in [(1, 0), (4, 1)] {
            let sent = fake.bodies.lock().unwrap()[n].to_string();
            let prefix = format!("Club Log: batch {}/2 request: POST {BATCH_URL}; Authorization: Bearer <hidden>; Content-Type: application/json; User-Agent: OxiLog/", n + 1);
            assert!(texts[i].starts_with(&prefix), "{}", texts[i]);
            assert!(texts[i].ends_with(&format!("body: {sent}")), "{}", &texts[i][..200]);
        }
        let (_, _, more) = run(vec![Ok(reply(401, None, sample("unauthorized.json")))], &qsos(1)).await;
        assert!(entries.iter().chain(&more).all(|e| !e.text.contains(TOKEN) && !e.text.contains("Bearer cl_")), "{more:?}");
    }

    /// QSO do testów wysyłki: SP9ABC z DL1ABC na 20 m CW, z imieniem i QTH.
    pub fn qso(call: &str) -> Qso {
        Qso {
            id: uuid::Uuid::now_v7(),
            profile_id: None,
            call: call.to_owned(),
            qso_time: "2026-12-20T14:03:00Z".to_owned(),
            freq_hz: Some(14_025_000),
            band: Some("20m".to_owned()),
            mode: "CW".to_owned(),
            rst_sent: Some("599".to_owned()),
            rst_rcvd: Some("579".to_owned()),
            stx_string: None,
            srx_string: None,
            stx: None,
            srx: None,
            state: None,
            cnty: None,
            grid: Some("JO62".to_owned()),
            name: Some("Hans".to_owned()),
            qth: Some("Berlin".to_owned()),
            comment: None,
            tx_pwr: None,
            solar: Default::default(),
            prop: Default::default(),
            refs: Default::default(),
            dxcc: Default::default(),
            qsl: Default::default(),
            upload: Default::default(),
            card_sent: Default::default(),
            operator: Some("SP9ABC".to_owned()),
            station: oxilog_core::StationValues::new().with("station_call", "sp9abc").unwrap(),
            overridden: Default::default(),
        }
    }

    /// add-clublog-upload 2.1, scenariusz „QSO z imieniem”: rekord ma `LOTW_QSL_RCVD` Y, a nie ma
    /// imienia, QTH, operatora ani pól DXCC.
    #[test]
    fn qso_z_imieniem() {
        let mut q = qso("DL1ABC");
        q.qsl.lotw = Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: Some("20261201".into()) };
        q.dxcc.dxcc = Some(230);
        let r = record(&q);
        for want in ["<CALL:6>DL1ABC", "<QSO_DATE:8>20261220", "<TIME_ON:6>140300", "<BAND:3>20m", "<MODE:2>CW", "<RST_SENT:3>599", "<RST_RCVD:3>579", "<GRIDSQUARE:4>JO62", "<LOTW_QSL_RCVD:1>Y", "<LOTW_QSLRDATE:8>20261201"] {
            assert!(r.contains(want), "{want}: {r}");
        }
        for unwanted in ["NAME", "QTH", "OPERATOR", "DXCC", "CLUBLOG"] {
            assert!(!r.contains(unwanted), "{unwanted}: {r}");
        }
        assert!(r.ends_with("<EOR>"), "{r}");
    }

    /// add-vucc-award 3.4: Club Log nie dostaje propagacji, odbioru ani lokatorów granicznych.
    #[test]
    fn bez_pol_vucc() {
        let mut q = qso("DL1ABC");
        let before = record(&q);
        q.prop = oxilog_core::model::Propagation {
            prop_mode: Some("SAT".into()),
            sat_name: Some("RS-44".into()),
            band_rx: Some("70CM".into()),
            freq_rx: Some(435_650_000),
            vucc_grids: Some("JO90,JO91".into()),
        };
        assert_eq!(record(&q), before);
    }

    /// add-clublog-upload 2.1: pola dodatkowe nie trafiają do rekordu, bo rekord powstaje tylko
    /// z kolumn QSO (`from_qso`), a pola spoza listy są odrzucane.
    #[test]
    fn bez_pol_dodatkowych() {
        let q = qso("DL1ABC");
        let all: Vec<String> = from_qso(&q).into_iter().map(|f| f.name).collect();
        assert!(all.iter().any(|n| n == "NAME"), "from_qso zawiera imię: {all:?}");
        let r = record(&q);
        let names: Vec<&str> = r.split('<').filter_map(|f| f.split(':').next()).filter(|n| !n.is_empty() && *n != "EOR>").collect();
        assert!(names.iter().all(|n| FIELDS.contains(n)), "{names:?}");
    }
}
