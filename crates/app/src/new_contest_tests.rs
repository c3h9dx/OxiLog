//! Polecenie „Nowe zawody…” (add-new-contest-command): scenariusze specyfikacji `contests`
//! i `app-log` na prawdziwym widoku i prawdziwym logu.

use std::path::Path;

use super::column_menu_tests::{boot, send, sort};
use super::integration::{app_in_test_contest_with, log_count, log_with_profile, until};
use super::main_dialogs_tests::{click_all, finish, first_frame, multi};
use super::*;
use crate::applog::Level;
use super::contest_app::{ContestDirs, ContestPicker};

const CQ: &str = "cq-ww-cw";
const SP: &str = "spdxcontest";

/// Definicje z repozytorium; katalog użytkownika nie istnieje i ma niepowtarzalną ścieżkę.
fn repo_contests() -> ContestDirs {
    ContestDirs {
        package: Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests")),
        user: std::env::temp_dir().join(format!("oxilog-user-contests-{}", Uuid::now_v7())),
    }
}

fn olog(app: &App) -> &crate::state::OpenLog {
    app.core.log.as_ref().unwrap()
}

fn picker(app: &App) -> &ContestPicker {
    app.contest_picker.as_ref().unwrap()
}

fn active(app: &App) -> Option<Uuid> {
    olog(app).session.active_profile()
}

fn title(app: &App) -> String {
    app.dialog_title(MainDialog::ContestPicker)
}

fn year() -> String {
    oxilog_core::time::now_utc()[..4].to_owned()
}

/// Aktywny profil „Dom” i definicje z repozytorium.
async fn home(app: &mut App, profile: Uuid) {
    app.contest_dirs = repo_contests();
    send(app, Message::PickProfile(profile));
    until(app, |app| active(app) == Some(profile)).await;
}

/// „Nowe zawody…”, wybór `contest` i „Rozpocznij”; zwraca nowy profil.
async fn start_new(app: &mut App, contest: &str) -> Uuid {
    send(app, Message::Cmd(Command::NewContest));
    send(app, Message::ContestChoose(contest.into()));
    let before = olog(app).profiles.len();
    send(app, Message::ContestAccept);
    until(app, |app| app.contest_picker.is_none() && app.active_contest.as_ref().is_some_and(|a| a.state.is_some())).await;
    assert_eq!(olog(app).profiles.len(), before + 1);
    let profile = active(app).unwrap();
    assert_eq!(app.active_contest.as_ref().unwrap().profile, profile);
    profile
}

/// „Aktywny profil pasuje do zawodów”, „Wczytanie po poleceniu „Nowe zawody…””, wpis o wejściu
/// w zawody i spóźniony wybór istniejącego profilu.
#[tokio::test]
async fn aktywny_profil_pasuje_do_zawodow() {
    let (mut app, path, profile) = boot(WindowMode::Single).await;
    home(&mut app, profile).await;
    let first = start_new(&mut app, CQ).await;
    send(&mut app, Message::Cmd(Command::ToggleWorkMode));
    until(&mut app, |app| active(app) == Some(profile)).await;
    send(&mut app, Message::PickProfile(first));
    until(&mut app, |app| active(app) == Some(first)).await;
    assert_eq!(app.settings.work_mode, WorkMode::Standard);

    let user = app.contest_dirs.user.display().to_string();
    let loaded = || log_count(Level::Info, "contest", &["Contest definitions:", &user]);
    let before = loaded();
    send(&mut app, Message::Cmd(Command::NewContest));
    assert_eq!(loaded(), before + 1);
    assert!(picker(&app).selected.is_none() && app.contest_pending.is_none());
    assert_eq!((app.settings.work_mode, title(&app)), (WorkMode::Standard, "Nowe zawody".to_owned()));

    // Zapamiętana sesja tych zawodów też nie podpowiada profilu.
    send(&mut app, Message::ContestChoose(CQ.into()));
    send(&mut app, Message::ContestProfile(Some(first)));
    assert_eq!(picker(&app).profile, None);
    let name = format!("Druga tura {}", Uuid::now_v7());
    send(&mut app, Message::ContestProfileName(name.clone()));
    send(&mut app, Message::ContestAccept);
    until(&mut app, |app| app.active_contest.is_some()).await;
    assert_ne!(active(&app), Some(first));
    let station = &olog(&app).active_profile().unwrap().station;
    assert_eq!((station.text("station_call"), station.text("contest_id")), (Some("SP9ABC"), Some("CQ-WW-CW")));
    assert_eq!(log_count(Level::Info, "mode", &[&format!("Contest mode: CQ WW DX CW, profile \"{name}\"")]), 1);
    finish(app, path);
}

/// „Brak definicji”: okno ze ścieżką, bez zmiany trybu.
#[tokio::test]
async fn brak_definicji() {
    let (mut app, path, profile) = boot(WindowMode::Single).await;
    home(&mut app, profile).await;
    app.contest_dirs.package = None;
    send(&mut app, Message::Cmd(Command::NewContest));
    assert!(app.contest_catalog.definitions.is_empty() && picker(&app).new_only);
    drop(app.view(app.main_id));
    send(&mut app, Message::ContestAccept);
    assert!(!picker(&app).busy);
    assert_eq!(app.settings.work_mode, WorkMode::Standard);
    finish(app, path);
}

/// „Te same zawody drugi raz”: nowy profil i numeracja od 1, stary profil i QSO bez zmian.
#[tokio::test]
async fn te_same_zawody_drugi_raz() {
    let (mut app, path, catalog) = app_in_test_contest_with("test-serial-zone", &[]).await;
    app.contest_dirs = ContestDirs { package: Some(catalog.clone()), user: repo_contests().user };
    let serial = |app: &App| olog(app).contest_sent.get("serial").cloned();
    let old = olog(&app).active_profile().unwrap().clone();
    assert_eq!(serial(&app).as_deref(), Some("1"));
    send(&mut app, Message::Entry(EntryField::Call, "DL1ABC".into()));
    send(&mut app, Message::ContestGroup { sent: false, value: "14".into() });
    send(&mut app, Message::EntrySubmit);
    until(&mut app, |app| serial(app).as_deref() == Some("2")).await;

    let new = start_new(&mut app, "test-serial-zone").await;
    until(&mut app, |app| serial(app).as_deref() == Some("1")).await;
    let log = olog(&app);
    assert_ne!(new, old.id);
    assert_eq!(log.active_profile().unwrap().station.text("contest_id"), Some("TEST-SERIAL-ZONE"));
    let kept = log.profiles.iter().find(|p| p.id == old.id).unwrap();
    assert_eq!((&kept.name, &kept.station), (&old.name, &old.station));
    assert_eq!(log.active_profile().unwrap().name, format!("test-serial-zone {} 2", year()));
    let calls: Vec<_> = log.rows.iter().map(|r| (r.call.as_str(), r.profile_id)).collect();
    assert_eq!(calls, [("DL1ABC", Some(old.id))]);
    assert_eq!(app.active_contest.as_ref().unwrap().summary.as_ref().unwrap().qsos, 0);
    super::integration::finish(app, path, catalog);
}

/// „Bez aktywnego profilu”: „Rozpocznij” czeka na znak stacji.
#[tokio::test]
async fn bez_aktywnego_profilu() {
    let (mut app, path) = multi().await;
    app.contest_dirs = repo_contests();
    assert_eq!(active(&app), None);
    send(&mut app, Message::Cmd(Command::NewContest));
    send(&mut app, Message::ContestChoose(CQ.into()));
    let id = app.dialog_host();
    let size = Size::new(560.0, 300.0);
    let can_start = |found: Vec<(iced::Point, Message)>| found.iter().any(|(_, m)| matches!(m, Message::ContestAccept));
    assert!(!can_start(click_all(&app, id, size).await));
    send(&mut app, Message::ContestStationCall("SP9XYZ".into()));
    assert!(can_start(click_all(&app, id, size).await));
    send(&mut app, Message::ContestAccept);
    until(&mut app, |app| app.active_contest.is_some()).await;
    assert_eq!(olog(&app).active_profile().unwrap().station.text("station_call"), Some("SP9XYZ"));
    // Powrót: przed zawodami nie było aktywnego profilu, także po drugich zawodach.
    start_new(&mut app, SP).await;
    send(&mut app, Message::Cmd(Command::ToggleWorkMode));
    until(&mut app, |app| active(app).is_none()).await;
    finish(app, path);
}

/// „Drugie zawody i powrót” i „Okno Log po zmianie zawodów”.
#[tokio::test]
async fn drugie_zawody_i_powrot() {
    let (mut app, path, profile) = boot(WindowMode::Single).await;
    home(&mut app, profile).await;
    send(&mut app, Message::FilterBand(QsoTable::Log, Some("40M".into())));
    send(&mut app, Message::SortBy(QsoTable::Log, Column::Call));
    let (filter, sorted) = (olog(&app).filter.clone(), sort(&app));

    let cq = start_new(&mut app, CQ).await;
    send(&mut app, Message::FilterBand(QsoTable::Log, Some("20M".into())));
    send(&mut app, Message::SortBy(QsoTable::Log, Column::Band));
    let sp = start_new(&mut app, SP).await;
    assert_ne!(cq, sp);
    let _task = app.after_update();
    assert_eq!(app.settings.work_mode, WorkMode::Contest);
    let contest = app.active_contest.as_ref().unwrap();
    assert_eq!((contest.name.as_str(), contest.profile), ("SP DX Contest", sp));
    assert_eq!(contest.summary.as_ref().unwrap().qsos, 0);
    assert_eq!((olog(&app).filter.profile, olog(&app).contest_profile), (Some(Some(sp)), Some(sp)));

    send(&mut app, Message::Cmd(Command::ToggleWorkMode));
    assert_eq!(app.settings.work_mode, WorkMode::Standard);
    until(&mut app, |app| active(app) == Some(profile)).await;
    assert_eq!((olog(&app).filter.clone(), sort(&app)), (filter, sorted));
    assert_eq!((olog(&app).filter.band.as_deref(), olog(&app).filter.profile), (Some("40M"), None));
    finish(app, path);
}

/// „Anulowanie” i „Skrót przy otwartym oknie”.
#[tokio::test]
async fn anulowanie_i_skrot_w_trybie_contest() {
    let (mut app, path, profile) = boot(WindowMode::Multi).await;
    home(&mut app, profile).await;
    let cq = start_new(&mut app, CQ).await;
    let count = olog(&app).profiles.len();

    send(&mut app, Message::Cmd(Command::NewContest));
    send(&mut app, Message::ContestChoose(SP.into()));
    let _task = app.run(Command::ToggleWorkMode);
    assert!(app.raise_dialog, "okno na wierzch");
    let _task = app.after_update();
    assert_eq!((app.settings.work_mode, picker(&app).selected.as_deref()), (WorkMode::Contest, Some(SP)));

    send(&mut app, Message::ContestCancel);
    until(&mut app, |app| app.core.pending_count() == 0).await;
    assert!(app.contest_picker.is_none());
    assert_eq!((app.settings.work_mode, active(&app), olog(&app).profiles.len()), (WorkMode::Contest, Some(cq), count));
    assert_eq!(app.active_contest.as_ref().unwrap().profile, cq);
    finish(app, path);
}

/// „Błąd utworzenia profilu”: baza odrzuca zapis, a dotychczasowe zawody trwają.
#[tokio::test]
async fn blad_utworzenia_profilu() {
    let (mut app, path, profile) = boot(WindowMode::Single).await;
    home(&mut app, profile).await;
    let cq = start_new(&mut app, CQ).await;
    let url = format!("sqlite://{}", path.display());
    let mut db = <sqlx::SqliteConnection as sqlx::Connection>::connect(&url).await.unwrap();
    sqlx::query("CREATE TRIGGER stop BEFORE INSERT ON qso_profile BEGIN SELECT RAISE(ABORT, 'pełny dysk'); END").execute(&mut db).await.unwrap();

    send(&mut app, Message::Cmd(Command::NewContest));
    send(&mut app, Message::ContestChoose(SP.into()));
    // W trakcie tworzenia profilu okno nie przyjmuje zmian. `handle` nie odbiera wyniku z bazy,
    // więc szybka odmowa nie kończy tego stanu przed sprawdzeniem.
    let _task = app.handle(Message::ContestAccept);
    assert!(picker(&app).busy);
    let _task = app.handle(Message::ContestCancel);
    assert!(picker(&app).busy, "okno zostaje");
    until(&mut app, |app| !picker(app).busy).await;
    assert!(app.core.status.as_ref().is_some_and(|(_, error)| *error), "{:?}", app.core.status);
    assert_eq!((app.settings.work_mode, active(&app)), (WorkMode::Contest, Some(cq)));
    assert_eq!(app.active_contest.as_ref().unwrap().profile, cq);
    finish(app, path);
}

/// „Zmiana rodzaju okna”; zajęte okno „Zawody” zostaje sobą.
#[tokio::test]
async fn zmiana_rodzaju_okna() {
    let (mut app, path) = multi().await;
    let profile = olog(&app).profiles[0].id;
    home(&mut app, profile).await;
    let cq = start_new(&mut app, CQ).await;
    send(&mut app, Message::Cmd(Command::ToggleWorkMode));
    until(&mut app, |app| active(app) == Some(profile)).await;
    // Układ okien po zmianie trybu pracy jest już na miejscu.
    app.settling = false;

    send(&mut app, Message::Cmd(Command::ToggleWorkMode));
    send(&mut app, Message::ContestChoose(CQ.into()));
    assert_eq!((title(&app), picker(&app).profile), ("Zawody".to_owned(), Some(cq)));
    // Porównanie wysokości przy tej samej opcji „Nowy profil”.
    send(&mut app, Message::ContestProfile(None));
    first_frame(&mut app).await;
    let with_list = app.dialog_heights[&MainDialog::ContestPicker];
    send(&mut app, Message::ContestProfile(Some(cq)));

    let _task = app.run(Command::NewContest);
    assert!(app.raise_dialog);
    let _task = app.after_update();
    assert_eq!(title(&app), "Nowe zawody");
    assert_eq!((picker(&app).selected.as_deref(), picker(&app).profile), (Some(CQ), None));
    first_frame(&mut app).await;
    let without = app.dialog_heights[&MainDialog::ContestPicker];
    assert!(with_list - without > 20.0, "bez listy profili: {with_list} → {without}");
    send(&mut app, Message::ContestCancel);

    send(&mut app, Message::Cmd(Command::ToggleWorkMode));
    app.contest_picker.as_mut().unwrap().busy = true;
    send(&mut app, Message::Cmd(Command::NewContest));
    assert!(!picker(&app).new_only);
    finish(app, path);
}

/// „Nazwa zajęta”: wolna, zajęta i zajęta razem z numerem 2, w obu wersjach okna.
#[tokio::test]
async fn proponowana_nazwa() {
    let base = format!("CQ WW DX CW {}", year());
    let (path, _, home_id) = log_with_profile("Dom").await;
    let mut names = vec![base.clone(), format!("{base} 2"), format!("{base} 3")].into_iter();
    let (mut app, _task) = App::boot_with(Settings { internet: false, ..Settings::default().upgraded(Lang::Pl) }, Some(path.clone()));
    until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1)).await;
    home(&mut app, home_id).await;
    loop {
        let expected = names.next().unwrap();
        for command in [Command::ToggleWorkMode, Command::NewContest] {
            send(&mut app, Message::Cmd(command));
            send(&mut app, Message::ContestChoose(CQ.into()));
            assert_eq!(picker(&app).new_name, expected, "{command:?}");
            send(&mut app, Message::ContestCancel);
        }
        if expected.ends_with(" 3") {
            break;
        }
        start_new(&mut app, CQ).await;
        assert_eq!(olog(&app).active_profile().unwrap().name, expected);
        send(&mut app, Message::Cmd(Command::ToggleWorkMode));
        until(&mut app, |app| active(app) == Some(home_id)).await;
    }
    finish(app, path);
}
