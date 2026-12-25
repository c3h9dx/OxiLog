//! Synchronizacja w aplikacji (add-log-sync-network 4.1–4.5): master i slave to dwie kopie `App`
//! z prawdziwymi logami, połączone serwerem na 127.0.0.1.

use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::Duration;

use iced::futures::{Stream, StreamExt};
use oxilog_core::NewQso;
use oxilog_core::model::QsoRecord;

use super::super::integration::{log_count, log_with_profile, open_book, until};
use super::*;
use crate::applog::Level::{Error as Err_, Info as Info_, Warn as Warn_};
use crate::i18n::Lang;
use crate::settings::Settings;
use crate::state::Command;
use crate::ui::sync_view::{log_title, question_lines, share_addresses};

const LAPTOP: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 10));

fn act(app: &mut App, a: Action) {
    let _task = app.handle(Message::Sync(a));
}

/// Program z otwartym logiem i wczytanymi profilami.
async fn boot(path: &Path) -> App {
    let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.to_owned()));
    until(&mut app, |a| a.core.log.as_ref().is_some_and(|l| l.profiles_loaded)).await;
    app
}

fn logs(app: &App) -> &LogsWindow {
    app.sync.logs.as_ref().expect("okno Logi w sieci")
}

fn busy(app: &App, what: Busy) -> bool {
    app.sync.logs.as_ref().is_some_and(|w| matches!(&w.stage, Stage::Busy(b) if *b == what))
}

fn result(app: &App) -> (String, bool) {
    let Stage::Result(lines, failed) = &logs(app).stage else { panic!("bez wyniku: {:?}", logs(app).stage) };
    (lines.join("\n"), *failed)
}

async fn add_qsos(path: &Path, profile: Uuid, first: usize, count: usize) {
    let records = (first..first + count)
        .map(|i| QsoRecord {
            id: Uuid::now_v7(),
            profile_id: Some(profile),
            qso_time: format!("2026-12-20T{:02}:{:02}:00Z", 8 + i / 60, i % 60),
            operator: None,
            qso: NewQso { call: format!("DL{}ABC", i), band: Some("20M".into()), mode: "CW".into(), ..Default::default() },
            qsl: Default::default(),
            upload: Default::default(),
            card_sent: Default::default(),
            adif_extra: None,
        })
        .collect();
    let book = open_book(path).await;
    book.import_qsos(records, None).await.unwrap();
    book.close().await;
}

async fn set_grid(path: &Path, profile: Uuid, grid: &str) {
    let book = open_book(path).await;
    let p = book.profile(profile).await.unwrap();
    let affected = book.qsos().await.unwrap().iter().filter(|q| q.profile_id == Some(profile)).count() as u64;
    let confirm = if affected == 0 { oxilog_core::Confirm::No } else { oxilog_core::Confirm::Yes { affected } };
    book.set_profile_locked(profile, false).await.unwrap();
    book.edit_profile(profile, &p.name, p.station.clone().with("my_grid", grid).unwrap(), confirm).await.unwrap();
    book.close().await;
}

/// Slave: program z udostępnionym logiem i jego serwer.
struct Slave {
    app: App,
    events: Pin<Box<dyn Stream<Item = ShareEvent> + Send>>,
    address: String,
}

impl Slave {
    async fn start(path: &Path) -> Self {
        let mut app = boot(path).await;
        let _task = app.run(Command::ShareLog);
        let target = app.sync.share.as_ref().unwrap().target.clone();
        let mut events: Pin<Box<dyn Stream<Item = ShareEvent> + Send>> = Box::pin(server::events_with(target, |_, _| Ok(())));
        let started = events.next().await.unwrap();
        let ShareEvent::Started { port, .. } = &started else { panic!("{started:?}") };
        let address = format!("127.0.0.1:{port}");
        share(&mut app, started);
        Self { app, events, address }
    }

    /// Wykonuje pracę mastera w sieci, obsługując w tym czasie slave.
    async fn serve<T>(&mut self, work: impl Future<Output = T>) -> T {
        tokio::pin!(work);
        loop {
            tokio::select! {
                r = &mut work => return r,
                Some(e) = self.events.next() => share(&mut self.app, e),
                () = tokio::time::sleep(Duration::from_millis(2)) => {}
            }
            let _task = self.app.after_update();
        }
    }
}

fn share(app: &mut App, e: ShareEvent) {
    let id = app.sync.share.as_ref().unwrap().id;
    act(app, Action::Share(id, e));
}

/// Otwiera okno, łączy się z wpisanym adresem slave i wybiera jego log.
async fn connect(master: &mut App, slave: &mut Slave) {
    let _task = master.run(Command::NetworkLogs);
    act(master, Action::Address(slave.address.clone()));
    act(master, Action::Connect);
    assert!(busy(master, Busy::Connecting));
    let r = slave.serve(client::info(slave.address.clone())).await;
    let job = logs(master).job;
    act(master, Action::Connected(job, r));
    assert_eq!(logs(master).selected().unwrap().address, slave.address);
}

/// „Pobierz log” aż do raportu, zgody albo błędu.
async fn download(master: &mut App, slave: &mut Slave) {
    act(master, Action::Download);
    assert!(busy(master, Busy::Downloading));
    let r = slave.serve(client::snapshot(slave.address.clone())).await;
    let job = logs(master).job;
    act(master, Action::Downloaded(job, r.map(Arc::new)));
    imported(master).await;
}

async fn imported(master: &mut App) {
    until(master, |a| !busy(a, Busy::Importing)).await;
}

/// Wysyłka według stanu okna (pierwsza albo po zgodzie).
async fn send(master: &mut App, slave: &mut Slave, approved: Vec<ProfileQuestion>) {
    assert!(busy(master, Busy::Sending));
    let Some(Pending::Send { profiles }) = logs(master).pending.clone() else { panic!() };
    let r = slave.serve(client::send_profiles(slave.address.clone(), profiles, approved)).await;
    let job = logs(master).job;
    act(master, Action::Sent(job, r));
}

fn remove(paths: &[PathBuf]) {
    for p in paths {
        let _ = std::fs::remove_file(p);
    }
}

#[test]
fn nazwa_stanowiska() {
    assert_eq!(station("RUN1", "LAPTOP"), "RUN1");
    assert_eq!(station("", "LAPTOP"), "LAPTOP");
    assert_eq!(station(" ", "MacBook.local"), "MacBook");
}

/// Wymagania „Polecenia menu Synchronizacja” i „Informacja o udostępnianiu”, wpisy o udostępnianiu.
#[tokio::test]
async fn udostepnianie_z_menu() {
    let (app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
    let items = crate::menubar::entries(&app, "menu-sync");
    assert_eq!(items.iter().map(|e| e.command).collect::<Vec<_>>(), [Command::ShareLog, Command::NetworkLogs, Command::ServiceUpload(crate::services::ServiceId::ClubLog), Command::ClubLogOrders]);
    assert!(items.iter().all(|e| !e.enabled && e.command.needs_log()));

    let (path, log_id, _) = log_with_profile("Dom").await;
    let mut app = boot(&path).await;
    app.settings.station_name = "ż".repeat(32);
    assert!(app.sync.share.is_none(), "po uruchomieniu wyłączone");
    let _task = app.run(Command::ShareLog);
    let item = &crate::menubar::entries(&app, "menu-sync")[0];
    assert!(item.enabled && item.label == "✓ Udostępnij log", "{}", item.label);
    let s = app.sync.share.as_ref().unwrap();
    assert_eq!((s.target.log_id, s.target.station.chars().count()), (log_id, 32));
    assert_eq!(s.target.log, path.file_name().unwrap().to_string_lossy());
    assert!(s.target.instance.len() <= 63 && s.target.instance.ends_with(&app.sync.copy));

    share(&mut app, ShareEvent::Started { port: 51234, addrs: vec![Ipv4Addr::new(192, 168, 1, 20)] });
    assert_eq!(share_addresses(app.sync.share.as_ref().unwrap()), ["192.168.1.20:51234"]);
    assert_eq!(client::parse_address("192.168.1.20:51234").as_deref(), Some("192.168.1.20:51234"), "adres do wpisania na masterze");
    assert!(log_count(Info_, SOURCE, &["Log sync: sharing started: port=51234"]) >= 1);

    // Okno zamykane klawiszem Esc nie kończy udostępniania ani nie przeszkadza w logowaniu.
    assert!(app.sync.share_window);
    let _task = app.close_top_dialog();
    assert!(!app.sync.share_window && app.sync.share.is_some());
    let profile = app.core.log.as_ref().unwrap().profiles[0].id;
    add_qsos(&path, profile, 0, 1).await;
    app.core.sync_changed(true, false);
    until(&mut app, |a| a.core.log.as_ref().unwrap().rows.len() == 1).await;
    assert!(app.sync.share.as_ref().unwrap().running.is_some(), "pasek stanu nadal informuje");

    let stopped = log_count(Info_, SOURCE, &["Log sync: sharing stopped"]);
    let _task = app.run(Command::ShareLog);
    assert!(app.sync.share.is_none());
    assert!(crate::menubar::entries(&app, "menu-sync")[0].label.starts_with('\u{2003}'));
    assert!(log_count(Info_, SOURCE, &["Log sync: sharing stopped"]) > stopped);
    drop(app);
    remove(&[path]);
}

/// Wymaganie „Czas udostępniania logu”: inny log, zamknięty log i zamknięcie programu.
#[tokio::test]
async fn koniec_udostepniania_z_logiem() {
    let (a, ..) = log_with_profile("A").await;
    let (b, id_b, _) = log_with_profile("B").await;
    let mut app = boot(&a).await;
    let _task = app.run(Command::ShareLog);
    let _task = app.run(Command::NetworkLogs);
    app.core.send(Request::OpenLog { path: b.clone(), multi_op: false }, Kind::Open);
    until(&mut app, |x| x.core.log.as_ref().is_some_and(|l| l.info.log_id == id_b)).await;
    assert!(app.sync.share.is_none() && !app.sync.share_window && app.sync.logs.is_none());

    let _task = app.run(Command::ShareLog);
    let _task = app.run(Command::CloseLog);
    until(&mut app, |x| x.core.log.is_none()).await;
    assert!(app.sync.share.is_none());

    let mut app = boot(&a).await;
    let _task = app.run(Command::ShareLog);
    let _task = app.quit();
    assert!(app.sync.share.is_none());
    assert!(boot(&a).await.sync.share.is_none(), "ponowne uruchomienie");
    remove(&[a, b]);
}

/// Błąd serwera, błąd wykrywania i spóźnione zdarzenia poprzedniego udostępniania.
#[tokio::test]
async fn bledy_udostepniania() {
    let (path, ..) = log_with_profile("Dom").await;
    let mut app = boot(&path).await;
    let _task = app.run(Command::ShareLog);
    let old = app.sync.share.as_ref().unwrap().id;
    share(&mut app, ShareEvent::Started { port: 40001, addrs: vec![] });
    share(&mut app, ShareEvent::DiscoveryFailed("port 5353 in use".into()));
    let s = app.sync.share.as_ref().unwrap();
    assert!(s.running.is_some() && s.discovery_error.is_some(), "log nadal udostępniony");
    assert!(log_count(Warn_, SOURCE, &["Log sync: discovery unavailable: port 5353 in use"]) >= 1);

    let _task = app.run(Command::ShareLog);
    let _task = app.run(Command::ShareLog);
    act(&mut app, Action::Share(old, ShareEvent::Started { port: 1, addrs: vec![] }));
    assert!(app.sync.share.as_ref().unwrap().running.is_none(), "zdarzenie poprzedniego serwera");
    share(&mut app, ShareEvent::Failed("no free port".into()));
    assert!(app.sync.share.is_none());
    let (text, failed) = app.core.status.clone().unwrap();
    assert!(failed && text.contains("no free port"));
    assert!(log_count(Err_, "app", &[&text]) >= 1);
    drop(app);
    remove(&[path]);
}

/// Wymagania „Lista logów w sieci” i „Adres wpisany ręcznie”.
#[tokio::test]
async fn okno_logi_w_sieci() {
    let (path, ..) = log_with_profile("Dom").await;
    let mut app = boot(&path).await;
    let _task = app.run(Command::NetworkLogs);
    let id = logs(&app).id;
    assert!(logs(&app).logs().is_empty() && logs(&app).selected().is_none());
    let found = |address: &str, log: &str, v: Option<&str>| FoundLog { address: address.into(), station: "RUN1".into(), log: log.into(), incompatible: v.map(Into::into) };
    let list = vec![found("192.168.1.20:1", "sota.oxilog", None), found("192.168.1.20:2", "zawody.oxilog", None), found("192.168.1.21:3", "", Some("9.9.9"))];
    act(&mut app, Action::Browse(id, BrowseEvent::Logs(list.clone())));
    act(&mut app, Action::Browse(id + 1000, BrowseEvent::Logs(vec![])));
    let titles: Vec<String> = logs(&app).logs().into_iter().map(log_title).collect();
    assert_eq!(titles[..2], ["RUN1 · sota.oxilog · 192.168.1.20:1", "RUN1 · zawody.oxilog · 192.168.1.20:2"]);
    assert!(titles[2].contains("9.9.9") && titles[2].contains(api::VERSION));
    act(&mut app, Action::Select("192.168.1.21:3".into()));
    assert!(logs(&app).selected().is_none(), "inna wersja programu");
    act(&mut app, Action::Select("192.168.1.20:2".into()));
    assert_eq!(logs(&app).selected().unwrap().log, "zawody.oxilog");
    act(&mut app, Action::Browse(id, BrowseEvent::Logs(list[..1].to_vec())));
    assert!(logs(&app).selected().is_none(), "log zniknął z listy");
    act(&mut app, Action::Download);
    assert!(matches!(logs(&app).stage, Stage::List));
    act(&mut app, Action::Browse(id, BrowseEvent::Failed("no multicast".into())));
    assert!(logs(&app).discovery_error.is_some());
    assert!(log_count(Warn_, SOURCE, &["Log sync: discovery unavailable: no multicast"]) >= 1);

    // Adres bez portu: błąd w polu i brak łączenia; poprawienie go usuwa.
    act(&mut app, Action::Address("192.168.1.20".into()));
    act(&mut app, Action::Connect);
    assert!(logs(&app).address_error.is_some() && matches!(logs(&app).stage, Stage::List));
    act(&mut app, Action::Address("100.64.0.7:51234".into()));
    assert!(logs(&app).address_error.is_none());

    let info = |copy: String| Info { copy, station: "LAPTOP".into(), log: "sota.oxilog".into(), log_id: Uuid::now_v7(), version: api::VERSION.into(), qsos: 1 };
    let connect = |app: &mut App, r| {
        act(app, Action::Connect);
        let job = logs(app).job;
        act(app, Action::Connected(job, r));
    };
    let own = format!("X-{}", app.sync.copy);
    connect(&mut app, Ok(info(own)));
    assert!(logs(&app).address_error.is_some() && logs(&app).logs().len() == 1, "własny log");
    connect(&mut app, Err(SyncError::Connection("refused".into())));
    assert!(logs(&app).address_error.as_ref().unwrap().contains("refused"));
    assert!(log_count(Err_, SOURCE, &["Log sync: connecting to 100.64.0.7:51234 failed", "refused"]) >= 1);
    assert_eq!(app.settings.sync_address, "", "nieudane połączenie nie jest zapamiętane");
    connect(&mut app, Ok(info("LAPTOP-00000000".into())));
    assert_eq!(logs(&app).selected().unwrap().address, "100.64.0.7:51234");
    assert_eq!(app.settings.sync_address, "100.64.0.7:51234");

    // Esc: krok wstecz, potem zamknięcie; adres wraca przy następnym otwarciu.
    act(&mut app, Action::ChooseProfiles);
    let _task = app.close_top_dialog();
    assert!(matches!(logs(&app).stage, Stage::List));
    let _task = app.close_top_dialog();
    assert!(app.sync.logs.is_none());
    let _task = app.run(Command::NetworkLogs);
    assert_eq!(logs(&app).address, "100.64.0.7:51234");
    drop(app);
    remove(&[path]);
}

/// Wymagania „Pobranie logu” i „Zgoda na kopie i duplikaty profili”.
#[tokio::test]
async fn pobranie_logu() {
    let (master_path, ..) = log_with_profile("Dom").await;
    let (slave_path, _, profile) = log_with_profile("SOTA SP/BZ-001").await;
    set_grid(&slave_path, profile, "KN09AB").await;
    add_qsos(&slave_path, profile, 0, 47).await;
    let mut slave = Slave::start(&slave_path).await;
    let mut master = boot(&master_path).await;
    connect(&mut master, &mut slave).await;
    download(&mut master, &mut slave).await;
    assert!(master.sync.logs.is_none());
    assert!(master.core.log.as_ref().unwrap().last_saved.is_none(), "pobrane QSO nie jest podpowiedzią spotu");
    let report = |app: &App| app.core.log.as_ref().unwrap().report.clone().unwrap().lines;
    assert_eq!(report(&master)[..3], ["Nowe QSO: 47", "Pobrane wcześniej: 0", "Utworzone profile: 1"]);
    until(&mut master, |a| a.core.log.as_ref().is_some_and(|l| l.rows.len() == 47 && l.profiles.len() == 2)).await;
    assert!(log_count(Info_, SOURCE, &["Log sync: log sent to 127.0.0.1: qsos=47, profiles=1"]) >= 1);
    assert!(log_count(Info_, SOURCE, &["Log sync: import completed: new=47, already_imported=0"]) >= 1);

    // Zmieniony na slave profil i nowe QSO: zgoda z oboma lokatorami.
    set_grid(&slave_path, profile, "KN09AC").await;
    add_qsos(&slave_path, profile, 47, 1).await;
    connect(&mut master, &mut slave).await;
    download(&mut master, &mut slave).await;
    let Stage::Approval(questions) = &logs(&master).stage else { panic!("{:?}", logs(&master).stage) };
    let lines = question_lines(&questions[0]).join("\n");
    assert!(questions.len() == 1 && ["SOTA SP/BZ-001", "KN09AB", "KN09AC"].iter().all(|t| lines.contains(t)), "{lines}");

    // Esc anuluje i nic nie zapisuje.
    let _task = master.close_top_dialog();
    assert!(matches!(logs(&master).stage, Stage::List));
    act(&mut master, Action::Approve);
    let book = open_book(&master_path).await;
    assert_eq!((book.qsos().await.unwrap().len(), book.profiles().await.unwrap().len()), (47, 2));

    download(&mut master, &mut slave).await;
    act(&mut master, Action::Approve);
    imported(&mut master).await;
    assert!(master.sync.logs.is_none());
    assert_eq!((book.qsos().await.unwrap().len(), book.profiles().await.unwrap().len()), (48, 3));
    let lines = report(&master);
    assert_eq!(lines[0], "Nowe QSO: 1");
    book.close().await;
    drop((master, slave));
    remove(&[master_path, slave_path]);
}

/// Zerwane połączenie, inna wersja programu i zmiana logu w trakcie nie zmieniają mastera.
#[tokio::test]
async fn nieudane_pobranie() {
    let (master_path, ..) = log_with_profile("Dom").await;
    let (other_path, other_id, _) = log_with_profile("Inny").await;
    let (slave_path, _, profile) = log_with_profile("SOTA").await;
    add_qsos(&slave_path, profile, 0, 3).await;
    let mut slave = Slave::start(&slave_path).await;
    let mut master = boot(&master_path).await;
    connect(&mut master, &mut slave).await;
    for (e, part) in [
        (SyncError::Connection("connection reset".into()), "connection reset"),
        (SyncError::Incompatible { theirs: Some("9.9.9".into()), detail: "unknown field `x`".into() }, "9.9.9"),
    ] {
        connect(&mut master, &mut slave).await;
        act(&mut master, Action::Download);
        let job = logs(&master).job;
        act(&mut master, Action::Downloaded(job, Err(e)));
        let (text, failed) = result(&master);
        assert!(failed && text.contains(part), "{text}");
        assert!(log_count(Err_, SOURCE, &["Log sync: downloading the log from", part]) >= 1);
        act(&mut master, Action::Back);
    }

    // Wynik przerwanego pobierania jest pomijany.
    connect(&mut master, &mut slave).await;
    act(&mut master, Action::Download);
    let job = logs(&master).job;
    let data = Arc::new(slave.serve(client::snapshot(slave.address.clone())).await.unwrap());
    act(&mut master, Action::Back);
    act(&mut master, Action::Downloaded(job, Ok(data.clone())));
    assert!(matches!(logs(&master).stage, Stage::List));

    // Inny log otwarty w trakcie pobierania, a potem w chwili wysłania importu do rdzenia.
    act(&mut master, Action::Download);
    let job = logs(&master).job;
    master.core.send(Request::OpenLog { path: other_path.clone(), multi_op: false }, Kind::Open);
    act(&mut master, Action::Downloaded(job, Ok(data)));
    until(&mut master, |a| a.core.log.as_ref().is_some_and(|l| l.info.log_id == other_id && l.profiles_loaded)).await;
    assert!(master.sync.logs.is_none());
    for path in [&master_path, &other_path] {
        let book = open_book(path).await;
        assert_eq!((book.qsos().await.unwrap().len(), book.profiles().await.unwrap().len()), (0, 1));
        book.close().await;
    }
    drop((master, slave));
    remove(&[master_path, other_path, slave_path]);
}

/// Wymaganie „Wysłanie profili”: nowy, obecny, niezgodny i taki sam z innym identyfikatorem.
#[tokio::test]
async fn wyslanie_profili() {
    let (master_path, _, profile) = log_with_profile("SOTA SP/BZ-001").await;
    let (slave_path, ..) = log_with_profile("Teren").await;
    set_grid(&master_path, profile, "KN09AC").await;
    let mut slave = Slave::start(&slave_path).await;
    let mut master = boot(&master_path).await;
    connect(&mut master, &mut slave).await;
    let start = |master: &mut App| {
        act(master, Action::ChooseProfiles);
        act(master, Action::SendProfiles);
        assert!(matches!(logs(master).stage, Stage::Profiles(_)), "bez wyboru nic nie jest wysyłane");
        act(master, Action::PickProfile(profile, true));
        act(master, Action::SendProfiles);
    };
    start(&mut master);
    act(&mut master, Action::Back);
    assert!(busy(&master, Busy::Sending), "wysyłki nie da się przerwać");
    send(&mut master, &mut slave, vec![]).await;
    assert_eq!(result(&master), ("Utworzone profile: 1\nProfile, które już tam były: 0".into(), false));
    until(&mut slave.app, |a| a.core.log.as_ref().unwrap().profiles.len() == 2).await;
    let got = slave.app.core.log.as_ref().unwrap().profiles.iter().find(|p| p.id == profile).unwrap().clone();
    assert!(got.locked && got.name == "SOTA SP/BZ-001");
    assert!(log_count(Info_, SOURCE, &["Log sync: accepted profiles from 127.0.0.1"]) >= 1);
    assert!(log_count(Info_, SOURCE, &["Log sync: profiles received: created=1, already_present=0"]) >= 1);
    assert!(log_count(Info_, SOURCE, &["Log sync: profiles sent to 127.0.0.1", "created=1, already_present=0"]) >= 1);
    act(&mut master, Action::Back);
    start(&mut master);
    send(&mut master, &mut slave, vec![]).await;
    assert!(result(&master).0.ends_with("były: 1"));
    act(&mut master, Action::Back);

    // Inny lokator na slave: oba lokatory i rada.
    set_grid(&slave_path, profile, "KN09AB").await;
    start(&mut master);
    send(&mut master, &mut slave, vec![]).await;
    let (text, failed) = result(&master);
    assert!(failed && ["SOTA SP/BZ-001", "KN09AC", "KN09AB", "Popraw profil"].iter().all(|t| text.contains(t)), "{text}");
    assert!(log_count(Err_, SOURCE, &["Log sync: profiles rejected: \"SOTA SP/BZ-001\" differs: MY_GRIDSQUARE master KN09AC, slave KN09AB"]) >= 2, "na obu komputerach");
    drop(slave);

    // Taki sam profil z innym identyfikatorem: najpierw zgoda.
    let (twin_path, ..) = log_with_profile("SOTA SP/BZ-001").await;
    let twin = open_book(&twin_path).await;
    let id = twin.profiles().await.unwrap()[0].id;
    set_grid(&twin_path, id, "KN09AC").await;
    let mut slave = Slave::start(&twin_path).await;
    act(&mut master, Action::Back);
    let _task = master.close_top_dialog();
    connect(&mut master, &mut slave).await;
    start(&mut master);
    send(&mut master, &mut slave, vec![]).await;
    let Stage::Approval(questions) = &logs(&master).stage else { panic!("{:?}", logs(&master).stage) };
    let questions = questions.clone();
    assert!(question_lines(&questions[0])[0].contains("SOTA SP/BZ-001"));
    assert_eq!(twin.profiles().await.unwrap().len(), 1);
    act(&mut master, Action::Approve);
    send(&mut master, &mut slave, questions).await;
    assert!(!result(&master).1);
    assert_eq!(twin.profiles().await.unwrap().len(), 2);
    twin.close().await;
    drop((master, slave));
    remove(&[master_path, slave_path, twin_path]);
}

/// Żądanie z sieci: adres w Dzienniku i odpowiedź „log zamknięty” po zmianie logu.
#[tokio::test]
async fn zadania_drugiego_komputera() {
    let (path, _, profile) = log_with_profile("Dom").await;
    let (other, other_id, _) = log_with_profile("Inny").await;
    add_qsos(&path, profile, 0, 5).await;
    let mut app = boot(&path).await;
    let _task = app.run(Command::ShareLog);
    let request = |app: &mut App, request| {
        let (reply, answer) = Reply::new();
        share(app, ShareEvent::Request { from: LAPTOP, request, reply });
        answer
    };
    until(&mut app, |a| a.core.log.as_ref().unwrap().rows.len() == 5).await;
    let Answer::Info(info) = request(&mut app, ShareRequest::Info).await.unwrap() else { panic!() };
    assert_eq!((info.qsos, info.version.as_str()), (5, api::VERSION));

    let mut answer = request(&mut app, ShareRequest::Snapshot);
    let mut got = None;
    for _ in 0..500 {
        let _task = app.after_update();
        if let Ok(a) = answer.try_recv() {
            got = Some(a);
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(matches!(got, Some(Answer::Snapshot(s)) if s.qsos.len() == 5));
    assert!(log_count(Info_, SOURCE, &["Log sync: log sent to 192.168.1.10: qsos=5, profiles=1"]) == 1);

    let answer = request(&mut app, ShareRequest::Snapshot);
    app.core.send(Request::OpenLog { path: other.clone(), multi_op: false }, Kind::Open);
    until(&mut app, |a| a.core.log.as_ref().is_some_and(|l| l.info.log_id == other_id)).await;
    assert!(!matches!(answer.await, Ok(Answer::Snapshot(s)) if s.qsos.is_empty()), "nigdy dane innego logu");
    drop(app);
    remove(&[path, other]);
}

/// add-import-problems-window 2.1, „Import mieszany” i „Podwójnie zalogowane QSO”.
#[test]
fn raport_podwojnych_i_niezgodnych() {
    let field = |name: &str, value: &str| vec![oxilog_core::adif::Field { name: name.into(), value: value.into() }];
    let double = sync::DoubleLogged {
        slave_id: Uuid::now_v7(),
        master_id: Uuid::now_v7(),
        call: "DL1ABC".into(),
        qso_time: "2026-12-20T12:33:00Z".into(),
        master_time: "2026-12-20T12:30:00Z".into(),
        band: Some("20M".into()),
        mode: "CW".into(),
        record: field("TIME_ON", "123300"),
    };
    let mismatch = sync::Mismatch {
        id: Uuid::now_v7(),
        call: "OK1ABC".into(),
        qso_time: "2026-12-20T13:00:00Z".into(),
        differences: vec![FieldDiff { field: "RST_RCVD".into(), master: Some("59".into()), slave: None }],
        record: field("TIME_ON", "130000"),
    };
    let r = SyncReport { new: 47, already_imported: 12, double_logged: vec![double], mismatched: vec![mismatch], profiles_created: 0 };
    for (lang, lines, mismatched, double) in [
        (
            Lang::Pl,
            ["Nowe QSO: 47", "Pobrane wcześniej: 12", "Zalogowane na obu komputerach, pominięte: 1", "Pobrane wcześniej, teraz z innymi danymi, bez zmian w tym logu: 1"],
            "QSO OK1ABC 2026-12-20 13:00 ma w tym logu inne dane: RST_RCVD: w tym logu 59, na drugim komputerze ",
            "zalogowane na obu komputerach: DL1ABC 20M CW 2026-12-20 12:33, w tym logu 2026-12-20 12:30",
        ),
        (
            Lang::En,
            ["New QSOs: 47", "Downloaded before: 12", "Logged on both computers, skipped: 1", "Downloaded before, now with different data, not changed in this log: 1"],
            "QSO OK1ABC 2026-12-20 13:00 has different data in this log: RST_RCVD: 59 in this log, ",
            "logged on both computers: DL1ABC 20M CW 2026-12-20 12:33, in this log 2026-12-20 12:30",
        ),
    ] {
        crate::i18n::set_lang(lang);
        assert_eq!(report_lines(&r), lines);
        let found = problems(&r);
        assert_eq!(found.len(), 2);
        assert!(found[0].comment.starts_with(mismatched), "{}", found[0].comment);
        assert_eq!(found[1].comment, double);
        assert_eq!((found[0].record[0].value.as_str(), found[1].record[0].value.as_str()), ("130000", "123300"));
    }
}

/// Prawdziwe subskrypcje z mDNS w sieci lokalnej: wykrycie, pominięcie własnego logu
/// i zniknięcie po wyłączeniu. Uruchamiany ręcznie, bo zależy od sieci i zapory.
#[tokio::test]
#[ignore = "wymaga sieci lokalnej"]
async fn wykrywanie_przez_mdns() {
    tokio::task::LocalSet::new().run_until(mdns_scenario()).await;
}

async fn mdns_scenario() {
    let (path, ..) = log_with_profile("Dom").await;
    let mut slave = boot(&path).await;
    slave.settings.station_name = "ż".repeat(32);
    let _task = slave.run(Command::ShareLog);
    let s = slave.sync.share.as_ref().unwrap();
    let mut events = Box::pin(share_events(&(s.id, s.target.clone())));
    let own_copy = slave.sync.copy.clone();
    let server = tokio::task::spawn_local(async move {
        while let Some((_, e)) = events.next().await {
            assert!(!matches!(e, ShareEvent::DiscoveryFailed(_) | ShareEvent::Failed(_)), "{e:?}");
            share(&mut slave, e);
        }
    });
    let mut other = Box::pin(browse_events(&(1, "00000000".into())));
    let mut own = Box::pin(browse_events(&(2, own_copy)));
    let wait = Duration::from_secs(10);
    let station = "ż".repeat(32);
    tokio::time::timeout(wait, async {
        loop {
            match other.next().await {
                Some((_, BrowseEvent::Logs(l))) if l.iter().any(|l| l.station == station) => break,
                Some((_, BrowseEvent::Logs(_))) => {}
                e => panic!("{e:?}"),
            }
        }
    })
    .await
    .expect("log niewykryty");
    let own_seen = tokio::time::timeout(Duration::from_secs(4), async {
        while let Some((_, e)) = own.next().await {
            if matches!(e, BrowseEvent::Logs(l) if l.iter().any(|l| l.station == station)) {
                break;
            }
        }
    });
    assert!(own_seen.await.is_err(), "własny log na liście");
    server.abort();
    let _ = server.await;
    tokio::time::timeout(wait, async {
        while let Some((_, e)) = other.next().await {
            if matches!(e, BrowseEvent::Logs(l) if l.iter().all(|l| l.station != station)) {
                break;
            }
        }
    })
    .await
    .expect("log nie zniknął");
    remove(&[path]);
}
