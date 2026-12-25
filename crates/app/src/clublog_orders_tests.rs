//! Pobieranie kart zamówionych przez OQRS w Club Log (add-clublog-oqrs), z atrapą transportu.

use std::sync::Mutex;

use oxilog_core::model::{QslRcvd, QsoRecord};

use super::column_menu_tests::send;
use super::integration::{log_count, log_with_profile, open_book, until};
use super::*;
use crate::applog::Level;
use crate::clublog::Response;
use crate::clublog::tests::{FakeTransport, install, reply, sample};
use crate::services::{ServiceError, ServiceId, ServiceState};

fn record(profile: Uuid, call: &str, time: &str, band: &str, mode: &str, station: Option<&str>) -> QsoRecord {
    let mut qso = oxilog_core::NewQso { call: call.into(), band: Some(band.into()), mode: mode.into(), ..Default::default() };
    if let Some(station) = station {
        qso.overrides.set("station_call", station).unwrap();
    }
    QsoRecord { id: Uuid::now_v7(), profile_id: Some(profile), qso_time: time.into(), operator: None, qso, qsl: Default::default(), upload: Default::default(), card_sent: Default::default(), adif_extra: None }
}

/// Log z QSO z J51A (SP9ABC) i z DL1ABC (SP9ABC/P), włączony Club Log i kolejne odpowiedzi.
async fn boot(replies: Vec<Response>) -> (App, PathBuf, Uuid, Arc<FakeTransport>) {
    let fake = Arc::new(FakeTransport { replies: Mutex::new(replies.into_iter().map(Ok).collect()), ..Default::default() });
    install(fake.clone());
    let (path, _, profile) = log_with_profile("Dom").await;
    let book = open_book(&path).await;
    let records = vec![
        record(profile, "J51A", "2026-03-07T09:22:19Z", "10M", "USB", None),
        record(profile, "DL1ABC", "2026-03-07T10:00:00Z", "20M", "CW", Some("sp9abc/p")),
    ];
    book.import_qsos(records, None).await.unwrap();
    book.close().await;
    let mut settings = Settings::default().upgraded(Lang::Pl);
    settings.services.clublog = crate::settings::ClubLogSettings { enabled: true, token: crate::secret::Secret::new("cl_token") };
    let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
    until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 2)).await;
    (app, path, profile, fake)
}

/// Polecenie z menu i odpowiedzi atrapy, tak jak zrobiłaby to pętla iced.
async fn download(app: &mut App) {
    app.core.log.as_mut().unwrap().report = None;
    send(app, Message::Cmd(Command::ClubLogOrders));
    assert_eq!(state(app), ServiceState::Busy);
    let log = app.core.log.as_ref().unwrap().info.log_id;
    let result = crate::clublog::download_orders(&app.settings.services.clublog, app.station_calls()).await;
    send(app, Message::OrdersDownloaded(log, result));
    until(app, |app| state(app) != ServiceState::Busy && app.core.pending_count() == 0).await;
}

fn state(app: &App) -> ServiceState {
    let account = ServiceId::ClubLog.account(&app.settings);
    app.services.state(ServiceId::ClubLog, &account.config)
}

fn card(app: &App, call: &str) -> QslRcvd {
    app.core.log.as_ref().unwrap().rows.iter().find(|r| r.call == call).unwrap().qsl.card.rcvd
}

fn ok(name: &str) -> Response {
    reply(200, None, sample(name))
}

/// „Znak spoza konta”, „Zamówienie bez QSO” i „QSO dodane po poprzednim pobraniu”: raport,
/// problematyczne wpisy, odświeżona lista i podsumowanie.
#[tokio::test]
async fn zamowienia_w_logu() {
    // Zamówienia z próbki: HC1MD/2 i dwa razy J51A; drugie J51A na paśmie 12 m.
    let pages = || [ok("oqrs-page2.json"), ok("oqrs-empty.json"), reply(403, None, vec![])];
    let (mut app, path, profile, fake) = boot(pages().into_iter().chain(pages()).collect()).await;
    let started = log_count(Level::Info, "services", &["Club Log: downloading OQRS orders"]);
    download(&mut app).await;
    assert!(log_count(Level::Info, "services", &["Club Log: downloading OQRS orders"]) > started);
    assert!(fake.urls.lock().unwrap()[2].contains("/logs/SP9ABC/P/oqrs-matches"));
    assert_eq!((card(&app, "J51A"), card(&app, "DL1ABC")), (QslRcvd::Requested, QslRcvd::No));
    let report = app.core.log.as_ref().unwrap().report.clone().unwrap();
    assert_eq!(report.title, "Zamówienia OQRS z Club Log");
    let lines = [
        "Pobrane zamówienia: 3",
        "QSO oznaczone jako zamówione: 1",
        "Zamówienia bez zmian: 0",
        "Pominięte (zamówienia innego znaku): 0",
        "Zamówienia bez pasującego QSO: 2",
        "Znaki spoza konta Club Log: SP9ABC/P",
    ];
    assert_eq!(report.lines, lines);
    assert_eq!(report.problems.len(), 2);
    let status = "Club Log: pobrano zamówienia OQRS: 3, karty oznaczone jako zamówione: 1";
    assert_eq!(app.core.status, Some((status.into(), false)));
    assert!(log_count(Level::Info, "services", &[status]) >= 1);

    // Dodane później QSO na 12 m dostaje kartę przy następnym pobraniu.
    let book = open_book(&path).await;
    book.import_qsos(vec![record(profile, "HC1MD/2", "2026-03-08T15:45:00Z", "12M", "FT8", None)], None).await.unwrap();
    book.close().await;
    app.core.send(Request::ListQsoRows, Kind::Load);
    until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 3).await;
    download(&mut app).await;
    assert_eq!((card(&app, "J51A"), card(&app, "HC1MD/2")), (QslRcvd::Requested, QslRcvd::Requested));
    let report = app.core.log.as_ref().unwrap().report.clone().unwrap();
    assert_eq!(report.lines[1..3], ["QSO oznaczone jako zamówione: 1", "Zamówienia bez zmian: 1"]);
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Limit zapytań w trakcie”: zamówienia pierwszego znaku nie są zapisane; odrzucony token
/// blokuje Club Log, a zamówienia z innego logu nie trafiają do otwartego.
#[tokio::test]
async fn blad_pobierania_nie_zmienia_logu() {
    let first = || [ok("oqrs-page2.json"), ok("oqrs-empty.json")];
    let failures = [reply(429, Some(30), vec![]), reply(401, None, sample("unauthorized.json"))];
    let (mut app, path, _, _) = boot(failures.into_iter().flat_map(|f| first().into_iter().chain([f])).collect()).await;
    for (reason, after) in [(ServiceError::RateLimited(Some(30)), false), (ServiceError::AuthRejected, true)] {
        download(&mut app).await;
        let text = tr!("service-failed", service = "Club Log", reason = reason.reason());
        assert_eq!(app.core.status, Some((text.clone(), true)));
        assert!(log_count(Level::Error, "services", &[&text]) >= 1);
        assert_eq!(matches!(state(&app), ServiceState::AuthRejected { .. }), after);
        assert!(app.core.log.as_ref().unwrap().report.is_none());
        assert_eq!(card(&app, "J51A"), QslRcvd::No);
    }
    let orders = crate::clublog::Orders { records: Vec::new(), ..Default::default() };
    send(&mut app, Message::OrdersDownloaded(Uuid::now_v7(), Ok(orders)));
    assert!(app.core.status.as_ref().unwrap().0.contains(&tr!("service-orders-log-closed")));
    assert_eq!(app.core.pending_count(), 0);
    drop(app);
    let _ = std::fs::remove_file(path);
}
