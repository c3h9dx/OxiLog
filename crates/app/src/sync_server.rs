//! Udostępnianie logu w sieci lokalnej (add-log-sync-network D3, D6): serwer HTTP i ogłoszenie
//! mDNS jako jedna subskrypcja. Serwer nie ma dostępu do bazy: każde żądanie staje się
//! zdarzeniem z kanałem odpowiedzi, a odpowiada aplikacja.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::rejection::BytesRejection;
use axum::extract::{ConnectInfo, State};
use axum::http::{HeaderMap, Response, header};
use axum::routing::{get, post};
use iced::futures::{SinkExt, Stream};
use oxilog_core::QsoProfile;
use oxilog_core::sync::{LogSnapshot, ProfileDiff, ProfileQuestion};
use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

use crate::sync_api::{self as api, Info, Problem, ProblemType};

/// Rodzaj usługi mDNS udostępnionego logu.
pub const SERVICE: &str = "_oxilog-sync._tcp.local.";

/// Udostępniony log. Klucz subskrypcji: ustalony przy włączeniu udostępniania.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Target {
    pub log_id: Uuid,
    /// Nazwa instancji mDNS i identyfikator kopii w `/v1/info`.
    pub instance: String,
    pub station: String,
    pub log: String,
}

#[derive(Debug, Clone)]
pub enum ShareEvent {
    /// Serwer działa na tym porcie i pod tymi adresami tego komputera.
    Started { port: u16, addrs: Vec<Ipv4Addr> },
    /// Nie udało się uruchomić serwera.
    Failed(String),
    /// Nie działa ogłaszanie; log jest dostępny pod wpisanym adresem.
    DiscoveryFailed(String),
    Request { from: IpAddr, request: ShareRequest, reply: Reply },
}

#[derive(Debug, Clone)]
pub enum ShareRequest {
    Info,
    Snapshot,
    Profiles { profiles: Vec<QsoProfile>, approved: Vec<ProfileQuestion> },
}

/// Odpowiedź aplikacji na żądanie.
#[derive(Debug, Clone)]
pub enum Answer {
    Info(Info),
    Snapshot(Arc<LogSnapshot>),
    Profiles { created: u64, already_present: u64 },
    NeedsApproval(Vec<ProfileQuestion>),
    Differ(Vec<ProfileDiff>),
    Invalid(String),
    LogClosed,
    Failed(String),
}

/// Kanał jednej odpowiedzi. Porzucony bez odpowiedzi oznacza zamknięty log.
#[derive(Debug, Clone)]
pub struct Reply(Arc<Mutex<Option<oneshot::Sender<Answer>>>>);

impl Reply {
    pub fn new() -> (Self, oneshot::Receiver<Answer>) {
        let (tx, rx) = oneshot::channel();
        (Self(Arc::new(Mutex::new(Some(tx)))), rx)
    }

    /// Wysyła odpowiedź; `false`, gdy nikt już na nią nie czeka.
    pub fn send(&self, answer: Answer) -> bool {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).take().is_some_and(|tx| tx.send(answer).is_ok())
    }
}

type Events = mpsc::UnboundedSender<ShareEvent>;

/// Strumień zdarzeń dla subskrypcji iced. Usunięcie subskrypcji zamyka port i wycofuje ogłoszenie.
pub fn events(target: &Target) -> impl Stream<Item = ShareEvent> + use<> {
    events_with(target.clone(), |t, port| {
        crate::mdns::announce(SERVICE, &t.instance, port, &[("station", &t.station), ("log", &t.log)])
    })
}

/// Jak [`events`], z podanym sposobem ogłaszania.
pub(crate) fn events_with<A: Send + 'static>(
    target: Target,
    announce: impl FnOnce(&Target, u16) -> Result<A, String> + Send + 'static,
) -> impl Stream<Item = ShareEvent> {
    iced::stream::channel(16, async move |mut out: iced::futures::channel::mpsc::Sender<ShareEvent>| {
        let bound = async {
            let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)).await?;
            let port = listener.local_addr()?.port();
            std::io::Result::Ok((listener, port))
        };
        let (listener, port) = match bound.await {
            Ok(b) => b,
            Err(e) => {
                let _ = out.send(ShareEvent::Failed(e.to_string())).await;
                return;
            }
        };
        let (tx, mut rx) = mpsc::unbounded_channel();
        let _ = out.send(ShareEvent::Started { port, addrs: local_addrs() }).await;
        let _announcement = match announce(&target, port) {
            Ok(a) => Some(a),
            Err(e) => {
                let _ = out.send(ShareEvent::DiscoveryFailed(e)).await;
                None
            }
        };
        let forward = async {
            while let Some(e) = rx.recv().await {
                if out.send(e).await.is_err() {
                    break;
                }
            }
        };
        tokio::select! {
            _ = axum::serve(listener, router(tx).into_make_service_with_connect_info::<SocketAddr>()) => {}
            () = forward => {}
        }
    })
}

/// Adresy IPv4 tego komputera do wpisania na drugim.
fn local_addrs() -> Vec<Ipv4Addr> {
    let mut out: Vec<Ipv4Addr> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|i| match i.ip() {
            IpAddr::V4(ip) if !ip.is_loopback() && !ip.is_link_local() => Some(ip),
            _ => None,
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

fn router(events: Events) -> Router {
    Router::new()
        .route("/v1/info", get(info))
        .route("/v1/snapshot", get(snapshot))
        .route("/v1/profiles", post(profiles))
        .fallback(async || problem(&Problem::new(ProblemType::NotFound, "")))
        .method_not_allowed_fallback(async || problem(&Problem::new(ProblemType::MethodNotAllowed, "")))
        .with_state(events)
}

fn response(status: u16, content_type: &str, body: Vec<u8>) -> Response<Body> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "no-store")
        // Bez podtrzymania połączenia: po końcu udostępniania nie zostaje żadne otwarte.
        .header(header::CONNECTION, "close")
        .body(Body::from(body))
        .expect("poprawne nagłówki odpowiedzi")
}

fn problem(p: &Problem) -> Response<Body> {
    response(p.status, "application/problem+json", api::encode(p))
}

fn json<T: serde::Serialize>(value: &T) -> Response<Body> {
    response(200, "application/json", api::encode(value))
}

fn render(answer: Answer) -> Response<Body> {
    problem(&match answer {
        Answer::Info(info) => return json(&info),
        Answer::Snapshot(s) => return json(&api::Snapshot::from(&*s)),
        Answer::Profiles { created, already_present } => {
            return json(&api::ProfilesReceived { version: api::VERSION.into(), created, already_present });
        }
        Answer::NeedsApproval(q) => Problem { questions: q.iter().map(Into::into).collect(), ..Problem::new(ProblemType::ApprovalRequired, "") },
        Answer::Differ(p) => Problem { profiles: p.iter().map(Into::into).collect(), ..Problem::new(ProblemType::ProfilesDiffer, "") },
        Answer::Invalid(e) => Problem::new(ProblemType::InvalidData, e),
        Answer::LogClosed => Problem::new(ProblemType::LogClosed, ""),
        Answer::Failed(e) => Problem::new(ProblemType::InternalError, e),
    })
}

async fn ask(events: &Events, from: SocketAddr, request: ShareRequest) -> Response<Body> {
    let (reply, answer) = Reply::new();
    let _ = events.send(ShareEvent::Request { from: from.ip(), request, reply });
    render(answer.await.unwrap_or(Answer::LogClosed))
}

async fn info(State(events): State<Events>, ConnectInfo(from): ConnectInfo<SocketAddr>) -> Response<Body> {
    ask(&events, from, ShareRequest::Info).await
}

async fn snapshot(State(events): State<Events>, ConnectInfo(from): ConnectInfo<SocketAddr>) -> Response<Body> {
    ask(&events, from, ShareRequest::Snapshot).await
}

/// Wymagany `application/json`: przeglądarka nie wyśle go z obcej strony bez pytania, na które
/// serwer nie odpowiada zgodą (D6).
async fn profiles(State(events): State<Events>, ConnectInfo(from): ConnectInfo<SocketAddr>, headers: HeaderMap, body: Result<Bytes, BytesRejection>) -> Response<Body> {
    let content_type = headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default();
    if !content_type.split(';').next().unwrap_or_default().trim().eq_ignore_ascii_case("application/json") {
        return problem(&Problem::new(ProblemType::UnsupportedMediaType, ""));
    }
    // Za duża albo urwana treść.
    let body = match body {
        Ok(b) => b,
        Err(e) => return problem(&Problem::new(ProblemType::InvalidData, e.body_text())),
    };
    match api::decode::<api::SendProfiles>(&body) {
        Ok(api::SendProfiles { version: _, profiles, approved }) => {
            let request = ShareRequest::Profiles {
                profiles: profiles.into_iter().map(Into::into).collect(),
                approved: approved.into_iter().map(Into::into).collect(),
            };
            ask(&events, from, request).await
        }
        Err(e) => problem(&Problem::new(ProblemType::FormatMismatch, e.detail)),
    }
}

#[cfg(test)]
#[path = "sync_server_tests.rs"]
pub(crate) mod tests;
