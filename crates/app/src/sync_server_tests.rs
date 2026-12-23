//! Serwer przez 127.0.0.1 (add-log-sync-network 2.2, 2.3).

use std::pin::Pin;
use std::time::Duration;

use iced::futures::StreamExt;
use serde_json::Value as Json;

use super::*;
use crate::sync_api::tests::{assert_schema, full_profile, full_qso};

pub(crate) fn target() -> Target {
    Target { log_id: Uuid::now_v7(), instance: "RUN1-7f3a9c2e".into(), station: "RUN1".into(), log: "sota.oxilog".into() }
}

/// Uruchomiony serwer, któremu odpowiada `answer`.
pub(crate) struct Server {
    pub port: u16,
    task: tokio::task::JoinHandle<()>,
}

impl Server {
    pub async fn start(answer: impl FnMut(ShareRequest) -> Option<Answer> + Send + 'static) -> Self {
        Self::with(answer, |_, _| Ok(())).await.0
    }

    /// Zwraca też zdarzenie po `Started`, gdy ogłaszanie się nie udało.
    pub async fn with(
        mut answer: impl FnMut(ShareRequest) -> Option<Answer> + Send + 'static,
        announce: impl FnOnce(&Target, u16) -> Result<(), String> + Send + 'static,
    ) -> (Self, tokio::sync::mpsc::UnboundedReceiver<ShareEvent>) {
        let mut events: Pin<Box<dyn Stream<Item = ShareEvent> + Send>> = Box::pin(events_with(target(), announce));
        let Some(ShareEvent::Started { port, .. }) = events.next().await else { panic!("serwer nie działa") };
        let (tx, rx) = mpsc::unbounded_channel();
        let task = tokio::spawn(async move {
            while let Some(e) = events.next().await {
                match e {
                    ShareEvent::Request { request, reply, .. } => {
                        if let Some(a) = answer(request) {
                            reply.send(a);
                        }
                    }
                    e => _ = tx.send(e),
                }
            }
        });
        (Self { port, task }, rx)
    }

    pub fn address(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }

    /// Koniec subskrypcji.
    pub async fn stop(self) {
        self.task.abort();
        let _ = self.task.await;
    }
}

fn info() -> Info {
    let t = target();
    Info { copy: t.instance, station: t.station, log: t.log, log_id: t.log_id, version: api::VERSION.into(), qsos: 47 }
}

struct Got {
    status: u16,
    content_type: String,
    cors: bool,
    body: Json,
}

async fn call(server: &Server, method: &str, path: &str, content_type: Option<&str>, body: Vec<u8>) -> Got {
    let method = reqwest::Method::from_bytes(method.as_bytes()).unwrap();
    let mut r = reqwest::Client::builder().no_proxy().build().unwrap().request(method, format!("http://{}{path}", server.address())).body(body);
    if let Some(t) = content_type {
        r = r.header("content-type", t);
    }
    let r = r.header("origin", "http://example.com").send().await.unwrap();
    let header = |n: &str| r.headers().get(n).map(|v| v.to_str().unwrap().to_owned());
    let (status, content_type) = (r.status().as_u16(), header("content-type").unwrap_or_default());
    let cors = header("access-control-allow-origin").is_some();
    Got { status, content_type, cors, body: serde_json::from_slice(&r.bytes().await.unwrap()).unwrap_or(Json::Null) }
}

/// Odpowiedź błędu: kod, typ i zgodność ze schematem.
fn assert_problem(got: &Got, status: u16, kind: &str) {
    assert_schema("Problem", &got.body);
    assert_eq!((got.status, got.content_type.as_str()), (status, "application/problem+json"), "{kind}");
    assert_eq!(got.body["type"], format!("urn:oxilog:problem:{kind}"));
    assert_eq!(got.body["status"], status);
    assert!(!got.cors);
}

fn send_body() -> Vec<u8> {
    api::encode(&api::SendProfiles { version: api::VERSION.into(), profiles: vec![(&full_profile()).into()], approved: vec![] })
}

const JSON: Option<&str> = Some("application/json");

#[tokio::test]
async fn odczyt_logu() {
    let p = full_profile();
    let log = Arc::new(LogSnapshot { qsos: vec![full_qso(&p)], profiles: vec![p] });
    let server = Server::start(move |r| match r {
        ShareRequest::Info => Some(Answer::Info(info())),
        ShareRequest::Snapshot => Some(Answer::Snapshot(log.clone())),
        ShareRequest::Profiles { .. } => None,
    })
    .await;
    for (path, schema) in [("/v1/info", "Info"), ("/v1/snapshot", "Snapshot")] {
        let got = call(&server, "GET", path, None, vec![]).await;
        assert_eq!((got.status, got.content_type.as_str(), got.cors), (200, "application/json", false), "{path}");
        assert_schema(schema, &got.body);
    }
    // Aplikacja nie odpowiedziała: log zamknięty.
    assert_problem(&call(&server, "POST", "/v1/profiles", JSON, send_body()).await, 503, "log-closed");
}

#[tokio::test]
async fn wysylka_profili_i_bledy() {
    let p = full_profile();
    let question = ProfileQuestion { kind: oxilog_core::sync::QuestionKind::Duplicate, master: p.clone(), slave: p.clone() };
    let diff = ProfileDiff { id: p.id, name: p.name.clone(), differences: vec![oxilog_core::sync::FieldDiff { field: "MY_CITY".into(), master: None, slave: Some("Tarnow".into()) }] };
    let answers = [
        (Answer::Profiles { created: 1, already_present: 0 }, 200, ""),
        (Answer::NeedsApproval(vec![question]), 409, "approval-required"),
        (Answer::Differ(vec![diff]), 409, "profiles-differ"),
        (Answer::Invalid("bad".into()), 422, "invalid-data"),
        (Answer::LogClosed, 503, "log-closed"),
        (Answer::Failed("disk".into()), 500, "internal-error"),
    ];
    for (answer, status, kind) in answers {
        let server = Server::start(move |_| Some(answer.clone())).await;
        let got = call(&server, "POST", "/v1/profiles", Some("application/json; charset=utf-8"), send_body()).await;
        if status == 200 {
            assert_eq!(got.status, 200);
            assert_schema("ProfilesReceived", &got.body);
        } else {
            assert_problem(&got, status, kind);
        }
    }
}

/// Żądania odrzucane bez pytania aplikacji: strona w przeglądarce, nieznane działania, zły format.
#[tokio::test]
async fn zadania_odrzucone_przez_serwer() {
    let server = Server::start(|_| panic!("żądanie nie może dojść do aplikacji")).await;
    for t in [None, Some("text/plain"), Some("application/x-www-form-urlencoded")] {
        assert_problem(&call(&server, "POST", "/v1/profiles", t, send_body()).await, 415, "unsupported-media-type");
    }
    assert_problem(&call(&server, "OPTIONS", "/v1/profiles", None, vec![]).await, 405, "method-not-allowed");
    for method in ["DELETE", "PUT", "POST"] {
        assert_problem(&call(&server, method, "/v1/snapshot", JSON, vec![]).await, 405, "method-not-allowed");
    }
    assert_problem(&call(&server, "DELETE", "/v1/qsos/1", None, vec![]).await, 404, "not-found");
    let mut data: Json = serde_json::from_slice(&send_body()).unwrap();
    data["profiles"][0]["nowe_pole"] = 1.into();
    assert_problem(&call(&server, "POST", "/v1/profiles", JSON, data.to_string().into_bytes()).await, 400, "format-mismatch");
    // Bajt ponad limit axum (2 MiB): serwer odrzuca treść dopiero po jej ostatnim bajcie. Przy większej zamknąłby
    // połączenie z nieodebraną resztą, a klient czasem dostałby zerwanie zamiast odpowiedzi.
    assert_problem(&call(&server, "POST", "/v1/profiles", JSON, vec![b' '; (2 << 20) + 1]).await, 422, "invalid-data");
}

#[tokio::test]
async fn koniec_subskrypcji_zamyka_port() {
    let server = Server::start(|_| Some(Answer::Info(info()))).await;
    let port = server.port;
    assert_eq!(call(&server, "GET", "/v1/info", None, vec![]).await.status, 200);
    server.stop().await;
    let closed = tokio::time::timeout(Duration::from_secs(5), async {
        while tokio::net::TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    });
    closed.await.expect("port nadal przyjmuje połączenia");
}

#[tokio::test]
async fn blad_mdns_nie_zatrzymuje_serwera() {
    let (server, mut events) = Server::with(|_| Some(Answer::Info(info())), |_, _| Err("port 5353 in use".into())).await;
    assert!(matches!(events.recv().await, Some(ShareEvent::DiscoveryFailed(e)) if e == "port 5353 in use"));
    assert_eq!(call(&server, "GET", "/v1/info", None, vec![]).await.status, 200);
}
