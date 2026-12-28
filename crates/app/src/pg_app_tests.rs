//! Log PostgreSQL w programie (add-postgres-backend, grupa 5). Testy z serwerem działają ze
//! zmienną `OXILOG_TEST_POSTGRES` i są bez niej pomijane.

use oxilog_core::store::{ConnectionEvent, OfflineReason, PendingQso, PendingState, StoreEvent};
use oxilog_core::{Backend, Error, LogLocation, PgTls};

use super::column_menu_tests::{boot, send};
use super::integration::log_count;
use super::pg_app::{Action, Field, PgConnection, SOURCE};
use super::*;
use crate::applog::Level;
use crate::secret::Secret;

fn settings() -> Settings {
    Settings { internet: false, ..Settings::default().upgraded(Lang::Pl) }
}

fn connection(host: &str, port: u16, database: &str) -> PgConnection {
    PgConnection { host: host.into(), port, database: database.into(), user: "op1".into(), password: Secret::new("tajne-haslo"), tls: PgTls::Off, log_id: None, schema: None }
}

/// Połączenie z portem, na którym nic nie słucha.
fn refused(database: &str) -> PgConnection {
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    connection("127.0.0.1", port, database)
}

/// Jak `integration::until`, z czasem na serwer w sieci.
async fn wait(app: &mut App, done: impl Fn(&App) -> bool) {
    for _ in 0..2000 {
        let _task = app.after_update();
        if done(app) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("nie osiągnięto stanu: {:?} {:?}", app.core.status, app.core.start.reason);
}

fn act(app: &mut App, a: Action) {
    send(app, Message::Postgres(a));
}

fn fill(app: &mut App, c: &PgConnection) {
    act(app, Action::Host(c.host.clone()));
    act(app, Action::Port(c.port.to_string()));
    act(app, Action::Database(c.database.clone()));
    act(app, Action::User(c.user.clone()));
    act(app, Action::Password(c.password.clone()));
    act(app, Action::Tls(c.tls));
    app.pg_window.as_mut().unwrap().connection.schema = c.schema.clone();
}

fn idle(app: &App) -> bool {
    app.pg_window.as_ref().is_some_and(|w| !w.busy)
}

fn no_password_in_log(password: &str) {
    assert!(crate::applog::with(|l| l.shown(Level::Debug).all(|e| !e.text.contains(password))));
}

/// „Brak nazwy bazy” i „Ponowne użycie danych”.
#[tokio::test]
async fn pola_okna_polaczenia() {
    let saved = connection("db.local", 5433, "sp9abc_dom");
    let (mut app, _task) = App::boot_with(Settings { postgres: Some(saved.clone()), ..settings() }, None);
    send(&mut app, Message::Cmd(Command::OpenPostgres));
    assert_eq!(app.top_main_dialog(), Some(MainDialog::Postgres));
    let w = app.pg_window.as_ref().unwrap();
    assert_eq!((&w.connection, w.port.as_str()), (&saved, "5433"));

    act(&mut app, Action::Database("  ".into()));
    act(&mut app, Action::Port("0".into()));
    act(&mut app, Action::Submit);
    let w = app.pg_window.as_ref().unwrap();
    assert_eq!(w.invalid, [Field::Port, Field::Database]);
    assert!(!w.busy && app.core.pending_count() == 0, "program się nie łączy");
    act(&mut app, Action::Close);
    assert!(app.pg_window.is_none());

    // Nowe okno bez zapamiętanych danych: port domyślny i sprawdzanie certyfikatu.
    let (mut app, _task) = App::boot_with(settings(), None);
    send(&mut app, Message::StartBackend(Backend::Postgres));
    send(&mut app, Message::StartCreate);
    let w = app.pg_window.as_ref().unwrap();
    assert!(w.create && w.port == "5432" && w.connection.tls == PgTls::Verify);
}

/// „Nieudana próba innego połączenia”: okno zostaje z danymi, zapamiętane się nie zmienia,
/// a otwarty log dalej działa.
#[tokio::test]
async fn nieudane_polaczenie() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    let saved = connection("db.local", 5432, "sp9abc_dom");
    app.settings.postgres = Some(saved.clone());
    let name = format!("test_{}", Uuid::now_v7().simple());
    let c = refused(&name);
    send(&mut app, Message::Cmd(Command::OpenPostgres));
    fill(&mut app, &c);
    // `handle` nie odbiera wyniku, więc szybka odmowa nie kończy łączenia przed sprawdzeniem.
    let _task = app.handle(Message::Postgres(Action::Submit));
    assert!(app.dialog_close(MainDialog::Postgres).is_none(), "w trakcie łączenia okno zostaje");
    wait(&mut app, idle).await;
    let w = app.pg_window.as_ref().unwrap();
    let (text, wrong) = w.result.clone().unwrap();
    assert!(wrong && text.starts_with("Brak połączenia z bazą logu"), "{text}");
    assert_eq!(w.connection.database, name);
    assert_eq!(app.settings.postgres, Some(saved));
    assert_eq!(app.settings.last_backend, Backend::Sqlite);
    assert_eq!(app.core.log.as_ref().unwrap().rows.len(), 3);
    assert!(log_count(Level::Error, "app", &[&text]) >= 1, "ta sama treść w Dzienniku");

    // Inny test może w tej chwili wyłączyć wpisy DEBUG, więc sprawdzenie bywa powtarzane.
    let checked = || log_count(Level::Debug, SOURCE, &["connection check", &name, "127.0.0.1"]);
    for _ in 0..20 {
        crate::applog::set_debug(true);
        act(&mut app, Action::Check);
        wait(&mut app, idle).await;
        if checked() > 0 {
            break;
        }
    }
    crate::applog::set_debug(false);
    assert_eq!(checked(), 1);
    no_password_in_log("tajne-haslo");
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Serwer niedostępny przy starcie” i pierwszeństwo ścieżki z argumentu.
#[tokio::test]
async fn start_z_ostatnim_logiem_postgres() {
    let c = refused("sp9abc_dom");
    let start = Settings { postgres: Some(c.clone()), last_backend: Backend::Postgres, ..settings() };
    let (mut app, _task) = App::boot_with(start.clone(), None);
    wait(&mut app, |app| app.core.start.reason.is_some()).await;
    assert!(app.core.log.is_none() && app.core.start.reason.as_ref().unwrap().contains("Brak połączenia"));
    assert_eq!(app.settings.postgres, Some(c), "ponowne otwarcie nie wymaga wpisywania danych");
    app.core.start.reason = None;
    send(&mut app, Message::StartOpenPostgres);
    wait(&mut app, |app| app.core.start.reason.is_some()).await;

    let (path, _, _) = super::integration::log_with_profile("Dom").await;
    let (mut app, _task) = App::boot_with(start, Some(path.clone()));
    wait(&mut app, |app| app.core.log.is_some()).await;
    assert_eq!(app.core.log.as_ref().unwrap().info.location, LogLocation::File(path.clone()));
    assert_eq!(app.settings.last_backend, Backend::Sqlite);
    assert!(app.settings.postgres.is_some(), "log z pliku nie usuwa zapamiętanego połączenia");
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Hasła nie da się odczytać”.
#[tokio::test]
async fn nieczytelne_haslo_przy_starcie() {
    let c = PgConnection { password: Secret::Unavailable { stored: "enc:v1:abc".into() }, ..connection("db.local", 5432, "sp9abc_dom") };
    let (mut app, _task) = App::boot_with(Settings { postgres: Some(c), last_backend: Backend::Postgres, ..settings() }, None);
    assert_eq!(app.core.pending_count(), 0, "program się nie łączy");
    assert!(app.core.start.reason.as_ref().unwrap().contains("wpisz hasło ponownie"));
    send(&mut app, Message::StartOpenPostgres);
    assert!(app.pg_window.as_ref().is_some_and(|w| !w.create && w.connection.password.is_unavailable()));
}

/// „Okno informacji”: bez hasła.
#[test]
fn informacje_o_logu_postgres() {
    crate::i18n::set_lang(Lang::Pl);
    let location = LogLocation::Postgres { host: "db.local".into(), port: 5432, database: "sp9abc_dom".into(), user: "op1".into() };
    let rows: Vec<(String, String)> = crate::ui::log_place(&location).into_iter().map(|(k, v)| (tr!(k), v)).collect();
    let row = |k: &str, v: &str| (k.to_owned(), v.to_owned());
    assert_eq!(rows, [row("Serwer:", "db.local:5432"), row("Baza:", "sp9abc_dom"), row("Użytkownik:", "op1")]);
}

/// „Przerwa w sieci”: treść wpisów.
#[test]
fn wpisy_o_polaczeniu() {
    let database = format!("db_{}", Uuid::now_v7().simple());
    let location = LogLocation::Postgres { host: "db.local".into(), port: 5432, database: database.clone(), user: "op1".into() };
    super::pg_app::log_opened(&location);
    super::pg_app::log_event(&location, &StoreEvent::Connection(ConnectionEvent::Lost("Connection reset by peer".into())));
    super::pg_app::log_event(&location, &StoreEvent::Connection(ConnectionEvent::Restored));
    super::pg_app::log_closed(&location);
    let entries: Vec<(Level, String)> =
        crate::applog::with(|l| l.shown(Level::Debug).filter(|e| e.source == SOURCE && e.text.contains(&database)).map(|e| (e.level, e.text.clone())).collect());
    // Kolejność odczytu zależy od okna Dziennik, więc porównujemy zbiór.
    for expected in [
        (Level::Info, format!("connected to {database} at db.local:5432 as op1")),
        (Level::Warn, format!("connection to {database} at db.local:5432 lost: Connection reset by peer")),
        (Level::Info, format!("connection to {database} at db.local:5432 restored")),
        (Level::Info, format!("disconnected from {database} at db.local:5432")),
    ] {
        assert_eq!(entries.iter().filter(|e| **e == expected).count(), 1, "{expected:?}");
    }
}

/// Błędy bazy nie czyszczą wpisu w New QSO ani okna Edycja QSO i nie zamykają logu.
#[tokio::test]
async fn bledy_bazy_zachowuja_wpis() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    let errors: [fn() -> Error; 4] = [
        || Error::ConnectionLost("x".into()),
        || Error::Offline,
        || Error::NoPermission("x".into()),
        || Error::DatabaseBusy,
    ];
    let id = app.core.log.as_ref().unwrap().rows[0].id;
    for error in errors {
        send(&mut app, Message::Entry(EntryField::Call, "DL9XYZ".into()));
        app.core.log.as_mut().unwrap().edit = Some(EditQso::new(id));
        let text = crate::i18n::core_error(&error());
        let mut fx = Effects::default();
        app.core.on_error(Some(Kind::QsoSaved { manual_time: false }), error(), &mut fx);
        assert_eq!(app.core.status, Some((text.clone(), true)));
        app.core.on_error(Some(Kind::EditSaved), error(), &mut fx);
        let log = app.core.log.as_ref().unwrap();
        assert_eq!(log.entry.call, "DL9XYZ");
        assert_eq!(log.edit.as_ref().unwrap().error, Some(text));
        assert!(!fx.close_edit);
    }
    drop(app);
    let _ = std::fs::remove_file(path);
}

fn event(app: &mut App, e: StoreEvent) -> Effects {
    let mut fx = Effects::default();
    app.core.on_event(e, &mut fx);
    fx
}

/// Teksty widoczne w oknie głównym.
pub(super) async fn texts(app: &App) -> Vec<String> {
    use iced::advanced::{Layout, layout::Limits, renderer::Headless, widget};
    #[derive(Default)]
    struct Texts(Vec<String>);
    impl widget::Operation for Texts {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn widget::Operation)) {
            operate(self);
        }
        fn text(&mut self, _: Option<&widget::Id>, _: iced::Rectangle, text: &str) {
            self.0.push(text.to_owned());
        }
    }
    let renderer = <iced::Renderer as Headless>::new(crate::table::UI_FONT, 13.into(), Some("tiny-skia")).await.unwrap();
    let mut view = app.view(app.main_id);
    let mut tree = widget::Tree::new(&view);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, Size::new(1600.0, 1200.0)));
    let mut found = Texts::default();
    view.as_widget_mut().operate(&mut tree, Layout::new(&node), &renderer, &mut found);
    found.0
}

fn pending(id: Uuid, state: PendingState, reason: Option<&str>) -> PendingQso {
    PendingQso { id, state, reason: reason.map(str::to_owned) }
}

/// „Wpis w trakcie cudzego zapisu”: wpis, edycja, zaznaczenie i widoczne wiersze zostają.
#[tokio::test]
async fn cudze_qso_nie_przerywa_pracy() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    send(&mut app, Message::Entry(EntryField::Call, "OK1XYZ".into()));
    let (first, second) = {
        let log = app.core.log.as_ref().unwrap();
        (log.rows[log.view[0]].clone(), log.rows[log.view[1]].id)
    };
    send(&mut app, Message::RowOpen(second));
    wait(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
    send(&mut app, Message::Edit(EditField::Name, "Hans".into()));
    app.core.log.as_mut().unwrap().selected = Some(second);
    app.scroll[TableId::Log as usize] = crate::table::ROW_H + 5.0;

    // Nowe QSO na początku listy i poprawione imię w zaznaczonym.
    let new = oxilog_core::QsoRow { id: Uuid::now_v7(), call: "DL7NEW".into(), ..first };
    let mut changed = app.core.log.as_ref().unwrap().rows.iter().find(|r| r.id == second).unwrap().clone();
    changed.name = Some("Karl".into());
    let anchor = app.first_visible(TableId::Log).unwrap();
    assert_eq!(anchor, (second, 1));
    let fx = event(&mut app, StoreEvent::Changed { rows: vec![new.clone(), changed], deleted: Vec::new(), profiles: false, operators: false });
    assert!(fx.keep_scroll);
    let log = app.core.log.as_mut().unwrap();
    log.refresh_views(false);
    assert_eq!((log.rows.len(), log.entry.call.as_str(), log.selected), (4, "OK1XYZ", Some(second)));
    assert_eq!(log.edit.as_ref().unwrap().name, "Hans", "otwarta edycja bez zmian");
    assert!(!log.entry.focus_call, "bez przenoszenia fokusu");
    assert!(log.rows.iter().any(|r| r.id == second && r.name.as_deref() == Some("Karl")));

    event(&mut app, StoreEvent::Changed { rows: Vec::new(), deleted: vec![second], profiles: false, operators: false });
    let log = app.core.log.as_ref().unwrap();
    assert_eq!((log.rows.len(), log.selected), (3, None));
    assert!(log.edit.is_some(), "edycja usuniętego QSO zostaje otwarta");

    // Lista wczytana od nowa: przewinięcie idzie za widocznym QSO.
    let kept = {
        let log = app.core.log.as_mut().unwrap();
        log.refresh_views(false);
        log.rows[log.view[1]].id
    };
    app.scroll[TableId::Log as usize] = crate::table::ROW_H + 5.0;
    let before = app.core.log.as_ref().unwrap().view.iter().position(|&i| app.core.log.as_ref().unwrap().rows[i].id == kept).unwrap();
    app.core.send(Request::ListQsoRows, Kind::Load);
    wait(&mut app, |app| app.core.pending_count() == 0).await;
    let log = app.core.log.as_ref().unwrap();
    let after = log.view.iter().position(|&i| log.rows[i].id == kept);
    if let Some(after) = after {
        let moved = (after as f32 - before as f32) * crate::table::ROW_H;
        assert_eq!(app.scroll[TableId::Log as usize], (crate::table::ROW_H + 5.0 + moved).max(0.0));
    }
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Edytowane QSO usunięte”: komunikat, a QSO nie wraca.
#[tokio::test]
async fn edycja_qso_usunietego_przez_inna_stacje() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    let id = app.core.log.as_ref().unwrap().rows[0].id;
    send(&mut app, Message::RowOpen(id));
    wait(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
    let other = super::integration::open_book(&path).await;
    other.delete_qso(id).await.unwrap();
    send(&mut app, Message::EditSave);
    wait(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.error.is_some())).await;
    assert_eq!(app.core.log.as_ref().unwrap().edit.as_ref().unwrap().error, Some(tr!("error-qso-not-found")));
    assert_eq!(other.qsos().await.unwrap().len(), 2);
    other.close().await;
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Duplikat z drugiej stacji” w tych samych zawodach.
#[tokio::test]
async fn duplikat_z_drugiej_stacji_w_zawodach() {
    let (mut app, path, catalog) = super::integration::app_in_test_contest_with("cq-ww-cw", &[]).await;
    let profile = app.active_contest.as_ref().unwrap().profile;
    let mut other = super::integration::open_book(&path).await;
    other.set_active_profile(profile).await.unwrap();
    let qso = oxilog_core::NewQso { call: "DL1ABC".into(), freq_hz: Some(14_030_000), band: Some("20M".into()), mode: "CW".into(), ..Default::default() };
    let saved = other.save_qso(qso).await.unwrap();
    let row = other.qso_rows().await.unwrap().into_iter().find(|r| r.id == saved.id).unwrap();
    other.close().await;
    send(&mut app, Message::Entry(EntryField::Call, "DL1ABC".into()));
    assert!(!app.core.log.as_ref().unwrap().entry.duplicate);
    event(&mut app, StoreEvent::Changed { rows: vec![row], deleted: Vec::new(), profiles: false, operators: false });
    wait(&mut app, |app| app.core.log.as_ref().unwrap().entry.duplicate).await;
    assert_eq!(app.core.log.as_ref().unwrap().entry.call, "DL1ABC");
    super::integration::finish(app, path, catalog);
}

/// Pasek stanu, oznaczenia w oknie Log i widok odrzuconego QSO.
#[tokio::test]
async fn bufor_na_pasku_stanu_i_w_oknie_log() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    let ids: Vec<Uuid> = app.core.log.as_ref().unwrap().rows.iter().map(|r| r.id).collect();
    let status = |app: &App| crate::ui::buffer_status(app.core.log.as_ref().unwrap());
    let shown = async |app: &App, what: &str| texts(app).await.into_iter().filter(|t| t.contains(what)).count();
    assert!(status(&app).is_empty());
    assert_eq!(shown(&app, "⏳").await, 0);

    event(&mut app, StoreEvent::Offline(OfflineReason::Lost));
    assert_eq!(status(&app), ["Offline"]);
    event(&mut app, StoreEvent::Pending(vec![pending(ids[0], PendingState::Waiting, None)]));
    assert_eq!(status(&app), ["Offline", "czeka QSO: 1"]);
    let once = shown(&app, "⏳").await;
    assert!(once > 0 && shown(&app, "Offline · czeka QSO: 1").await == 1);
    event(&mut app, StoreEvent::Pending(vec![pending(ids[0], PendingState::Uncertain, None), pending(ids[1], PendingState::Waiting, None)]));
    assert_eq!(status(&app), ["Offline", "czeka QSO: 2"]);
    assert!(shown(&app, "❓").await > 0);

    send(&mut app, Message::Reconnect);
    assert_eq!(status(&app)[0], "Offline, łączenie…");
    event(&mut app, StoreEvent::Pending(vec![pending(ids[1], PendingState::Rejected, Some("check constraint"))]));
    event(&mut app, StoreEvent::Online);
    assert_eq!(status(&app), ["odrzucone QSO: 1"]);
    assert!(shown(&app, "⚠").await > 0 && shown(&app, "⏳").await == 0);

    send(&mut app, Message::RowOpen(ids[1]));
    wait(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
    assert_eq!(app.core.log.as_ref().unwrap().edit_block(ids[1]), None);
    assert_eq!(shown(&app, "Serwer odrzucił to QSO: check constraint").await, 1);
    event(&mut app, StoreEvent::Pending(Vec::new()));
    assert!(status(&app).is_empty());
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „QSO z serwera”, „Zmiana profilu” i „Utrata sieci w trakcie edycji”.
#[tokio::test]
async fn edycja_i_profile_offline() {
    let (mut app, path, profile) = boot(WindowMode::Single).await;
    let ids: Vec<Uuid> = app.core.log.as_ref().unwrap().rows.iter().map(|r| r.id).collect();
    send(&mut app, Message::RowOpen(ids[0]));
    wait(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
    send(&mut app, Message::Edit(EditField::Name, "Hans".into()));
    event(&mut app, StoreEvent::Offline(OfflineReason::Lost));
    let count = app.core.pending_count();
    for m in [Message::Edit(EditField::Name, "X".into()), Message::EditQsl(crate::state::QslKind::Card, oxilog_core::model::QslRcvd::Yes), Message::EditSave, Message::EditDelete] {
        send(&mut app, m);
    }
    let edit = |app: &App| app.core.log.as_ref().unwrap().edit.as_ref().map(|e| (e.name.clone(), e.qsl[2].rcvd, e.confirming_delete));
    assert_eq!(edit(&app), Some(("Hans".into(), oxilog_core::model::QslRcvd::No, false)));
    assert_eq!(app.core.pending_count(), count, "nic nie poszło do rdzenia");
    assert!(texts(&app).await.contains(&tr!("edit-offline")), "przyczyna w oknie");
    // QSO z bufora można poprawić, chyba że mogło już dotrzeć na serwer.
    for (state, blocked) in [(PendingState::Waiting, None), (PendingState::Uncertain, Some(crate::state::EditBlock::Uncertain))] {
        event(&mut app, StoreEvent::Pending(vec![pending(ids[0], state, None)]));
        assert_eq!(app.core.log.as_ref().unwrap().edit_block(ids[0]), blocked);
    }
    event(&mut app, StoreEvent::Pending(Vec::new()));

    // Pola profilu są zablokowane, a wybór aktywnego działa.
    app.core.log.as_mut().unwrap().show_profile(profile);
    for m in [Message::EdName("Inny".into()), Message::EdField("my_grid", "JO90".into()), Message::EdLock, Message::EdDelete, Message::NewProfile] {
        send(&mut app, m);
    }
    let log = app.core.log.as_ref().unwrap();
    assert!(log.delete.is_none() && log.editor.as_ref().is_some_and(|e| e.id == Some(profile) && !e.changed()));
    send(&mut app, Message::PickProfile(profile));
    wait(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;

    // Po powrocie połączenia wpisana zmiana daje się zapisać.
    event(&mut app, StoreEvent::Online);
    assert_eq!(edit(&app).unwrap().0, "Hans");
    send(&mut app, Message::EditSave);
    wait(&mut app, |app| app.core.log.as_ref().unwrap().rows.iter().any(|r| r.id == ids[0] && r.name.as_deref() == Some("Hans"))).await;
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// Polecenia nieaktywne offline.
#[tokio::test]
async fn polecenia_offline() {
    use oxilog_core::qsl::QslSource;
    let (mut app, path, _) = boot(WindowMode::Single).await;
    let blocked = [
        Command::RecalcDxcc,
        Command::ImportConfirmations(QslSource::Lotw),
        Command::ImportConfirmations(QslSource::Eqsl),
        Command::ImportCardRequests,
        Command::ImportAdif,
        Command::ShareLog,
        Command::NetworkLogs,
        Command::NewContest,
        Command::ServiceUpload(crate::services::ServiceId::Lotw),
        Command::ServiceDownload(crate::services::ServiceId::Lotw),
        Command::ClubLogOrders,
    ];
    let allowed = [
        Command::ExportAdif, Command::ExportCabrillo, Command::ExportSota, Command::SendSpot, Command::ChangeOperator,
        Command::ToggleWorkMode, Command::CloseLog, Command::LogInfo, Command::PRINT_CARDS.0, Command::NewLog, Command::OpenPostgres,
    ];
    assert!(blocked.iter().chain(&allowed).all(|c| app.available(*c)));
    event(&mut app, StoreEvent::Offline(OfflineReason::Lost));
    assert!(blocked.iter().all(|c| !app.available(*c)) && allowed.iter().all(|c| app.available(*c)));
    assert!(app.service_menu().iter().all(|c| !c.enabled));
    let entries = crate::menubar::entries(&app, "menu-log");
    assert!(entries.iter().all(|e| e.enabled == app.available(e.command)));
    let _task = app.run(Command::ImportAdif);
    assert_eq!(app.core.status, Some((tr!("error-offline"), true)));
    assert!(Command::ShareLog.available(true, false, true), "trwające udostępnianie można wyłączyć");
    event(&mut app, StoreEvent::Online);
    assert!(blocked.iter().all(|c| app.available(*c)));
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Przerwa w pracy”, „Częściowo odrzucony bufor” i „QSO drugiej stacji”: treść wpisów.
#[test]
fn wpisy_o_pracy_offline() {
    use std::sync::Arc;
    let database = format!("db_{}", Uuid::now_v7().simple());
    let location = LogLocation::Postgres { host: "db.local".into(), port: 5432, database: database.clone(), user: "op1".into() };
    let log = |e: StoreEvent| super::pg_app::log_event(&location, &e);
    let entries = |part: &str| -> Vec<(Level, String)> {
        crate::applog::with(|l| l.shown(Level::Debug).filter(|e| e.source == SOURCE && e.text.contains(part)).map(|e| (e.level, e.text.clone())).collect())
    };
    log(StoreEvent::Offline(OfflineReason::Lost));
    for _ in 0..3 {
        log(StoreEvent::ReconnectFailed(Arc::new(Error::ConnectionLost("timeout".into()))));
    }
    log(StoreEvent::Online);
    let above_debug: Vec<_> = entries(&database).into_iter().filter(|(l, _)| *l != Level::Debug).collect();
    assert_eq!(above_debug.len(), 2);
    for expected in [(Level::Warn, format!("working offline with {database}")), (Level::Info, format!("back online with {database}"))] {
        assert!(above_debug.contains(&expected), "{expected:?}");
    }
    log(StoreEvent::Offline(OfflineReason::Opened { updated_at: "2026-12-24T18:00:00Z".into(), reason: "timeout".into() }));
    assert!(entries(&database).iter().any(|(l, t)| *l == Level::Warn && t.contains("2026-12-24T18:00:00Z")));

    let reason = format!("constraint {database}");
    log(StoreEvent::Rejected { call: "DL1ABC".into(), qso_time: "2026-12-25T10:00:00Z".into(), reason: reason.clone() });
    log(StoreEvent::Uploaded { sent: 2, rejected: 1 });
    assert!(entries(&reason).iter().any(|(l, t)| *l == Level::Warn && t.contains("DL1ABC") && t.contains("2026-12-25T10:00:00Z")));
    assert!(entries("sent 2 buffered QSO(s), 1 rejected").iter().any(|(l, _)| *l == Level::Info));
    log(StoreEvent::ProfileRestored(format!("SOTA {database}")));
    log(StoreEvent::CopyFailed("disk full".into()));
    assert!(entries(&format!("SOTA {database}")).iter().any(|(l, _)| *l == Level::Warn));
    assert!(entries(&format!("local copy of {database}: disk full")).iter().any(|(l, _)| *l == Level::Error));

    // Cudze zmiany tylko jako DEBUG. Inny test może w tej chwili wyłączyć wpisy DEBUG.
    let before = entries(&database).iter().filter(|(l, _)| *l != Level::Debug).count();
    for _ in 0..20 {
        crate::applog::set_debug(true);
        log(StoreEvent::Changed { rows: Vec::new(), deleted: vec![Uuid::now_v7(); 3], profiles: true, operators: false });
        log(StoreEvent::Reload("many records changed by another station"));
        log(StoreEvent::Buffered { call: "DL1ABC".into() });
        if entries(&format!("changes from other stations in {database}: 3 QSO(s) deleted, QSO Profiles changed")).len()
            * entries(&format!("reloading {database}: many records")).len()
            * entries(&format!("QSO with DL1ABC stored in the local buffer of {database}")).len() > 0
        {
            break;
        }
    }
    crate::applog::set_debug(false);
    assert!(!entries(&format!("changes from other stations in {database}: 3 QSO(s) deleted, QSO Profiles changed")).is_empty());
    assert!(!entries(&format!("reloading {database}")).is_empty());
    assert_eq!(entries(&database).iter().filter(|(l, _)| *l != Level::Debug).count(), before);
}

/// Inny log pod tym samym adresem: komunikat raz, a zwykły brak sieci tylko na polecenie.
#[tokio::test]
async fn bledy_powrotu_na_pasku_stanu() {
    use std::sync::Arc;
    let (mut app, path, _) = boot(WindowMode::Single).await;
    event(&mut app, StoreEvent::Offline(OfflineReason::Lost));
    let failed = |e| StoreEvent::ReconnectFailed(Arc::new(e));
    app.core.status = None;
    event(&mut app, failed(Error::ConnectionLost("timeout".into())));
    assert_eq!(app.core.status, None);
    event(&mut app, failed(Error::OtherLog));
    assert_eq!(app.core.status.take(), Some((tr!("error-other-log"), true)));
    event(&mut app, failed(Error::OtherLog));
    assert_eq!(app.core.status, None, "nie co 10 sekund");
    app.core.log.as_mut().unwrap().reconnecting = true;
    event(&mut app, failed(Error::ConnectionLost("timeout".into())));
    assert!(app.core.status.as_ref().is_some_and(|(t, wrong)| *wrong && t.contains("timeout")));
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// Sieć między programem a serwerem, którą można zerwać.
async fn network(c: &PgConnection) -> (PgConnection, std::sync::Arc<std::sync::atomic::AtomicBool>) {
    use std::sync::atomic::{AtomicBool, Ordering};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let up = std::sync::Arc::new(AtomicBool::new(true));
    let through = PgConnection { host: "127.0.0.1".into(), port: listener.local_addr().unwrap().port(), ..c.clone() };
    let (target, on) = ((c.host.clone(), c.port), up.clone());
    tokio::spawn(async move {
        while let Ok((mut client, _)) = listener.accept().await {
            let (target, on) = (target.clone(), on.clone());
            tokio::spawn(async move {
                let Ok(mut server) = tokio::net::TcpStream::connect(target).await else { return };
                let down = async {
                    while on.load(Ordering::SeqCst) {
                        tokio::time::sleep(Duration::from_millis(20)).await;
                    }
                };
                tokio::select! {
                    _ = tokio::io::copy_bidirectional(&mut client, &mut server) => {}
                    () = down => {}
                }
            });
        }
    });
    (through, up)
}

/// Dwie stacje: „Nowe QSO drugiej stacji”, „Import na drugiej stacji”, „Usunięty profil”,
/// „Zapis offline”, „Wyjazd z laptopem” i „Wysłanie bufora”.
#[tokio::test]
async fn dwie_stacje_i_przerwa_w_sieci() {
    use std::sync::atomic::Ordering;
    let Some(c) = server().await else {
        eprintln!("pominięty: brak OXILOG_TEST_POSTGRES");
        return;
    };
    fn log(app: &App) -> &crate::state::OpenLog {
        app.core.log.as_ref().unwrap()
    }
    fn calls(app: &App) -> Vec<String> {
        let mut calls: Vec<String> = log(app).rows.iter().map(|r| r.call.clone()).collect();
        calls.sort();
        calls
    }
    fn enter(app: &mut App, call: &str) {
        send(app, Message::Entry(EntryField::Call, call.into()));
        send(app, Message::Entry(EntryField::Freq, "14025".into()));
        send(app, Message::EntrySubmit);
    }
    let elsewhere = std::env::temp_dir().join(format!("oxilog-copies-{}", Uuid::now_v7()));
    let (mut a, _task) = App::boot_with(settings(), None);
    a.copies = Some(elsewhere.clone());
    act(&mut a, Action::Open(true));
    fill(&mut a, &c);
    act(&mut a, Action::Submit);
    wait(&mut a, |a| a.core.log.as_ref().is_some_and(|l| l.profiles_loaded)).await;
    let station = |call: &str| oxilog_core::StationValues::new().with("station_call", call).unwrap();
    for (name, call) in [("Dom", "SP9ABC"), ("SOTA", "SP9ABC/P")] {
        a.core.send(Request::CreateProfile { name: name.into(), station: station(call) }, Kind::ProfileCreated);
    }
    wait(&mut a, |a| log(a).profiles.len() == 2 && log(a).session.active_profile().is_some()).await;
    let sota = log(&a).profiles.iter().find(|p| p.name == "SOTA").unwrap().id;
    let home = log(&a).profiles.iter().find(|p| p.name == "Dom").unwrap().id;

    wait(&mut a, |a| a.core.pending_count() == 0).await;
    send(&mut a, Message::PickProfile(home));
    wait(&mut a, |a| log(a).session.active_profile() == Some(home)).await;

    let (through, up) = network(&c).await;
    let (mut b, _task) = App::boot_with(settings(), None);
    act(&mut b, Action::Open(false));
    fill(&mut b, &through);
    act(&mut b, Action::Submit);
    wait(&mut b, |b| b.core.log.as_ref().is_some_and(|l| l.profiles.len() == 2)).await;
    send(&mut b, Message::PickProfile(sota));
    wait(&mut b, |b| log(b).session.active_profile() == Some(sota)).await;
    send(&mut b, Message::Entry(EntryField::Call, "OK1XYZ".into()));

    enter(&mut a, "DL1ABC");
    wait(&mut a, |a| log(a).rows.len() == 1).await;
    wait(&mut b, |b| log(b).rows.len() == 1).await;
    assert_eq!(log(&b).entry.call, "OK1XYZ");

    let adif: String = (0..300)
        .map(|i| format!("<CALL:6>OK{}AA<QSO_DATE:8>20261201<TIME_ON:4>{:02}{:02}<BAND:3>40m<MODE:2>CW<STATION_CALLSIGN:6>SP9ABC<EOR>", 10 + i % 90, i / 60, i % 60))
        .collect();
    let adif = oxilog_core::adif::parse(format!("<EOH>{adif}").as_bytes()).unwrap();
    let import = Request::ImportAdif { adif: adif.into(), profile: oxilog_core::ImportProfile::Profile(home), contests: Default::default(), progress: Default::default() };
    a.core.send(import, Kind::Load);
    wait(&mut a, |a| log(a).rows.len() == 301).await;
    wait(&mut b, |b| log(b).rows.len() == 301).await;

    a.core.send(Request::DeleteProfile { id: sota, mode: DeleteMode::KeepQsos, confirm: Confirm::No }, Kind::Load);
    wait(&mut b, |b| log(b).profiles.len() == 1).await;
    assert_eq!(log(&b).session.active_profile(), None);
    assert_eq!(b.core.status, Some((tr!("msg-active-profile-deleted", name = "SOTA"), true)));
    assert_eq!(log(&b).entry.call, "OK1XYZ");
    send(&mut b, Message::PickProfile(home));
    wait(&mut b, |b| log(b).session.active_profile() == Some(home)).await;

    // Bez sieci: zapis trafia do bufora, a program uruchomiony ponownie otwiera kopię.
    up.store(false, Ordering::SeqCst);
    wait(&mut b, |b| log(b).offline).await;
    enter(&mut b, "DL2ABC");
    wait(&mut b, |b| log(b).rows.len() == 302).await;
    assert_eq!(crate::ui::buffer_status(log(&b)), ["Offline", "czeka QSO: 1"]);
    assert_eq!(log(&b).entry.call, "", "New QSO gotowe na następne");
    let saved = b.settings.clone();
    drop(b);
    // Serwer nie zapisuje schematu testu w ustawieniach, więc zostaje w pamięci.
    let (mut b, _task) = App::boot_with(saved, None);
    wait(&mut b, |b| b.core.log.as_ref().is_some_and(|l| l.rows.len() == 302 && l.profiles_loaded)).await;
    assert_eq!(crate::ui::buffer_status(log(&b)), ["Offline", "czeka QSO: 1"]);
    enter(&mut a, "DL3ABC");
    wait(&mut a, |a| log(a).rows.len() == 302).await;

    up.store(true, Ordering::SeqCst);
    send(&mut b, Message::Reconnect);
    wait(&mut b, |b| !log(b).offline && log(b).rows.len() == 303).await;
    assert!(crate::ui::buffer_status(log(&b)).is_empty());
    wait(&mut a, |a| log(a).rows.len() == 303).await;
    assert_eq!(calls(&a), calls(&b));
    let database = c.database.as_str();
    assert!(log_count(Level::Warn, SOURCE, &["working offline with", database]) >= 2);
    assert!(log_count(Level::Info, SOURCE, &["sent 1 buffered QSO(s), 0 rejected"]) >= 1);
    drop((a, b));
    let _ = std::fs::remove_dir_all(elsewhere);
    drop_schema(&c).await;
}

/// Pusty schemat na serwerze testowym, usuwany przez [`drop_schema`].
async fn server() -> Option<PgConnection> {
    let url = std::env::var("OXILOG_TEST_POSTGRES").ok()?;
    let (account, rest) = url.strip_prefix("postgres://").unwrap().rsplit_once('@').unwrap();
    let ((user, password), (address, database)) = (account.split_once(':').unwrap(), rest.split_once('/').unwrap());
    let (host, port) = address.split_once(':').unwrap_or((address, "5432"));
    let (database, tls) = database.split_once("?tls=").unwrap_or((database, "off"));
    let schema = format!("oxilog_test_app_{}", Uuid::now_v7().simple());
    let c = PgConnection {
        host: host.into(),
        port: port.parse().unwrap(),
        database: database.into(),
        user: user.into(),
        password: Secret::new(password),
        tls: if tls == "encrypt" { PgTls::Encrypt } else { PgTls::Off },
        log_id: None,
        schema: Some(schema.clone()),
    };
    oxilog_core::pg::execute_raw(&c.config(), &format!("CREATE SCHEMA {schema}")).await.unwrap();
    Some(c)
}

async fn drop_schema(c: &PgConnection) {
    let schema = c.schema.as_ref().unwrap();
    oxilog_core::pg::execute_raw(&c.config(), &format!("DROP SCHEMA {schema} CASCADE")).await.unwrap();
}

/// „Złe hasło”, „Pusta baza”, utworzenie logu, zapis QSO, „Ostatni log w PostgreSQL”
/// i „Hasło w pliku ustawień”.
#[tokio::test]
async fn log_postgres_od_utworzenia_do_ponownego_startu() {
    let Some(c) = server().await else {
        eprintln!("pominięty: brak OXILOG_TEST_POSTGRES");
        return;
    };
    let (mut app, _task) = App::boot_with(settings(), None);
    send(&mut app, Message::StartBackend(Backend::Postgres));
    send(&mut app, Message::StartCreate);
    fill(&mut app, &PgConnection { password: Secret::new("zle-haslo-7431"), ..c.clone() });
    act(&mut app, Action::Check);
    wait(&mut app, idle).await;
    let (text, wrong) = app.pg_window.as_ref().unwrap().result.clone().unwrap();
    assert!(wrong && text.starts_with("Serwer odrzucił użytkownika albo hasło"), "{text}");
    act(&mut app, Action::Submit);
    wait(&mut app, idle).await;
    assert!(log_count(Level::Error, "app", &["Serwer odrzucił użytkownika albo hasło"]) >= 1);
    no_password_in_log("zle-haslo-7431");
    assert_eq!(app.settings.postgres, None);

    act(&mut app, Action::Password(c.password.clone()));
    act(&mut app, Action::Check);
    wait(&mut app, idle).await;
    assert_eq!(app.pg_window.as_ref().unwrap().result, Some((tr!("pg-state-empty"), false)));
    act(&mut app, Action::Submit);
    wait(&mut app, |app| app.core.log.as_ref().is_some_and(|l| l.profiles_loaded)).await;
    assert!(app.pg_window.is_none());
    let log_id = app.core.log.as_ref().map(|l| l.info.log_id);
    let expected = PgConnection { log_id, ..c.clone() };
    assert_eq!((&app.settings.postgres, app.settings.last_backend), (&Some(expected), Backend::Postgres));

    let station = oxilog_core::StationValues::new().with("station_call", "SP9ABC").unwrap();
    app.core.send(Request::CreateProfile { name: "Dom".into(), station }, Kind::ProfileCreated);
    wait(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile().is_some()).await;
    send(&mut app, Message::Entry(EntryField::Call, "DL1ABC".into()));
    send(&mut app, Message::Entry(EntryField::Freq, "14025".into()));
    send(&mut app, Message::EntrySubmit);
    wait(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1).await;
    let mut saved = app.settings.clone();
    drop(app);

    // Plik ustawień: dane jawne, hasło zaszyfrowane; schemat testu nie jest zapisywany.
    let dir = std::env::temp_dir().join(format!("oxilog-pg-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut file = saved.clone();
    file.postgres.as_mut().unwrap().password = Secret::new("tajne-haslo");
    let text = crate::secret::with_key_dir(&dir, || ron::ser::to_string(&file)).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(text.contains(&c.host) && text.contains("enc:v1:") && !text.contains("tajne-haslo"));

    // Ponowny start otwiera log bez pytań; utworzenie w tej samej bazie jest odrzucone.
    saved.last_log = None;
    let (mut app, _task) = App::boot_with(saved, None);
    wait(&mut app, |app| app.core.log.as_ref().is_some_and(|l| l.rows.len() == 1)).await;
    act(&mut app, Action::Open(true));
    act(&mut app, Action::Submit);
    wait(&mut app, idle).await;
    assert_eq!(app.pg_window.as_ref().unwrap().result, Some((tr!("error-log-in-database"), true)));
    assert_eq!(app.core.log.as_ref().unwrap().rows.len(), 1);
    drop(app);
    drop_schema(&c).await;
}
