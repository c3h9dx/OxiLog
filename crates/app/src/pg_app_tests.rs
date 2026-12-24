//! Log PostgreSQL w programie (add-postgres-backend, grupa 5). Testy z serwerem działają ze
//! zmienną `OXILOG_TEST_POSTGRES` i są bez niej pomijane.

use oxilog_core::store::ConnectionEvent;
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
    PgConnection { host: host.into(), port, database: database.into(), user: "op1".into(), password: Secret::new("tajne-haslo"), tls: PgTls::Off, schema: None }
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
    act(&mut app, Action::Submit);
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
    super::pg_app::log_event(&location, &ConnectionEvent::Lost("Connection reset by peer".into()));
    super::pg_app::log_event(&location, &ConnectionEvent::Restored);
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
        || Error::SaveUnknown,
        || Error::NoPermission("x".into()),
        || Error::DatabaseBusy,
    ];
    let id = app.core.log.as_ref().unwrap().rows[0].id;
    for error in errors {
        send(&mut app, Message::Entry(EntryField::Call, "DL9XYZ".into()));
        app.core.log.as_mut().unwrap().edit = Some(EditQso::new(id));
        let text = crate::i18n::core_error(&error());
        let mut fx = Effects::default();
        app.core.on_error(Some(Kind::QsoSaved), error(), &mut fx);
        assert_eq!(app.core.status, Some((text.clone(), true)));
        app.core.on_error(Some(Kind::EditSaved), error(), &mut fx);
        let log = app.core.log.as_ref().unwrap();
        assert_eq!(log.entry.call, "DL9XYZ");
        assert_eq!(log.edit.as_ref().unwrap().error, Some(text));
        assert!(!fx.close_edit);
    }
    assert!(crate::i18n::core_error(&Error::SaveUnknown).contains("mogło zostać zapisane"));
    drop(app);
    let _ = std::fs::remove_file(path);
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
    assert_eq!((&app.settings.postgres, app.settings.last_backend), (&Some(c.clone()), Backend::Postgres));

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
