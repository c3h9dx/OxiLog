//! Ręczny czas QSO w New QSO (add-manual-qso-time): scenariusze specyfikacji `qso-entry`
//! i `qso-logging` na prawdziwym widoku i prawdziwym logu.

use std::path::Path;

use super::cluster_menu_tests::esc;
use super::column_menu_tests::{boot, send};
use super::contest_app::ContestDirs;
use super::integration::{solar_columns, until};
use super::main_dialogs_tests::finish;
use super::pg_app_tests::texts;
use super::*;
use crate::applog::Level;
use crate::state::{Entry, ManualTime, TimeField};

fn entry(app: &App) -> &Entry {
    &app.core.log.as_ref().unwrap().entry
}

fn unix_now() -> i64 {
    oxilog_core::time::parse_utc(&oxilog_core::time::now_utc()).unwrap()
}

/// Znak, którego nie używa żaden inny test: Dziennik jest wspólny.
fn unique_call() -> String {
    format!("SP9{}/P", &Uuid::now_v7().simple().to_string()[24..]).to_uppercase()
}

async fn ready() -> (App, PathBuf) {
    let (mut app, path, profile) = boot(WindowMode::Single).await;
    send(&mut app, Message::PickProfile(profile));
    until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
    send(&mut app, Message::Entry(EntryField::Freq, "14025".into()));
    (app, path)
}

/// Wyłącza „Czas teraz” i wpisuje datę oraz czas.
fn manual(app: &mut App, date: &str, time: &str) {
    if entry(app).manual_time.is_none() {
        send(app, Message::EntryTimeNow(false));
    }
    send(app, Message::Entry(EntryField::QsoTime(TimeField::Date), date.into()));
    send(app, Message::Entry(EntryField::QsoTime(TimeField::Time), time.into()));
}

/// Ręczny czas o `secs` sekund późniejszy niż bieżący, z sekundami.
fn manual_from_now(app: &mut App, secs: i64) -> String {
    let time = oxilog_core::time::format_utc(unix_now() + secs);
    manual(app, &time[..10], &time[11..19]);
    time
}

/// Zapisuje QSO z `call` i zwraca jego czas.
async fn save(app: &mut App, call: &str) -> String {
    send(app, Message::Entry(EntryField::Call, call.into()));
    send(app, Message::EntrySubmit);
    let time = |app: &App| app.core.log.as_ref().unwrap().rows.iter().find(|r| r.call == call).map(|r| r.qso_time.clone());
    until(app, |app| time(app).is_some()).await;
    time(app).unwrap()
}

/// Czas zapisu mieści się między `before` a chwilą obecną.
fn assert_now(time: &str, before: i64) {
    let t = oxilog_core::time::parse_utc(time).unwrap();
    assert!((before..=unix_now()).contains(&t), "{time}");
}

fn journal(text: &str) -> Vec<(Level, String)> {
    crate::applog::with(|l| l.shown(Level::Info).filter(|e| e.source == "app" && e.text.contains(text)).map(|e| (e.level, e.text.clone())).collect())
}

fn shown(date: &str, time: &str) -> Option<ManualTime> {
    Some(ManualTime { date: date.into(), time: time.into(), bad: None })
}

/// „Zapis z czasem bieżącym”, „Zapis z ręcznym czasem”, „Kilka QSO z papieru”, „Powrót do czasu
/// bieżącego”, „Ostrzeżenie po zapisie” i wpisy Dziennika.
#[tokio::test]
async fn zapis_z_recznym_czasem_i_powrot() {
    let (mut app, path) = ready().await;
    let warning = tr!("entry-manual-time");
    let (first, second, third, last) = (unique_call(), unique_call(), unique_call(), unique_call());

    let before = unix_now();
    assert_now(&save(&mut app, &first).await, before);
    assert_eq!(journal(&first), [], "bez wpisu o ręcznym czasie");
    assert!(app.needs_clock_tick() && !texts(&app).await.contains(&warning));

    // Wyłączenie wypełnia pola bieżącym czasem.
    send(&mut app, Message::EntryTimeNow(false));
    let filled = entry(&app).manual_time.as_ref().unwrap().utc().unwrap();
    assert!((before - 60..=unix_now()).contains(&oxilog_core::time::parse_utc(&filled).unwrap()), "{filled}");
    assert!(!app.needs_clock_tick());

    manual(&mut app, "2026-12-20", "18:45");
    assert_eq!(save(&mut app, &second).await, "2026-12-20T18:45:00Z");
    assert_eq!(entry(&app).manual_time, shown("2026-12-20", "18:45"));
    assert!(entry(&app).call.is_empty() && texts(&app).await.contains(&warning));
    assert_eq!(journal(&second), [(Level::Info, format!("QSO with {second} saved with manual time 2026-12-20T18:45:00Z"))]);

    send(&mut app, Message::Entry(EntryField::QsoTime(TimeField::Time), "18:52".into()));
    assert_eq!(save(&mut app, &third).await, "2026-12-20T18:52:00Z");

    send(&mut app, Message::EntryTimeNow(true));
    let before = unix_now();
    assert_now(&save(&mut app, &last).await, before);
    finish(app, path);
}

/// „Esc”, spot i „Ponowne otwarcie logu”.
#[tokio::test]
async fn trwalosc_recznego_czasu() {
    let (mut app, path) = ready().await;
    manual(&mut app, "2026-12-20", "18:45:30");
    send(&mut app, Message::Entry(EntryField::Call, "DL1ABC".into()));
    let main = app.main_id;
    send(&mut app, Message::Event(main, esc(), true));
    assert_eq!((entry(&app).call.as_str(), &entry(&app).manual_time), ("", &shown("2026-12-20", "18:45:30")));

    let spot = oxilog_core::spot::parse_line("DX de SP9XYZ:  14025.0  JA1ABC  CW  1244Z", 1_797_000_000).unwrap().0;
    app.core.log.as_mut().unwrap().entry.apply_spot(&spot);
    assert_eq!((entry(&app).call.as_str(), &entry(&app).manual_time), ("JA1ABC", &shown("2026-12-20", "18:45:30")));

    let settings = app.snapshot();
    drop(app);
    let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
    until(&mut app, |app| app.core.log.is_some()).await;
    assert_eq!(entry(&app).manual_time, None);
    finish(app, path);
}

/// „Nieistniejąca data”, „Czas z przyszłości”, „Odrzucony czas w Dzienniku” i „Spóźniony zegar
/// komputera”.
#[tokio::test]
async fn bledny_reczny_czas() {
    let (mut app, path) = ready().await;
    let bad = |app: &App| entry(app).manual_time.as_ref().unwrap().bad;
    send(&mut app, Message::Entry(EntryField::Call, "DL9XYZ".into()));
    for (date, time, field) in [
        ("2026-02-30", "18:45", TimeField::Date),
        ("", "18:45", TimeField::Date),
        ("2026-12-20", "", TimeField::Time),
        ("2026-12-20", "24:00", TimeField::Time),
        ("2026-12-20", "18:4", TimeField::Time),
    ] {
        manual(&mut app, date, time);
        assert_eq!(bad(&app), None, "zmiana pola usuwa ramkę");
        app.core.status = None;
        send(&mut app, Message::EntrySubmit);
        assert_eq!(bad(&app), Some(field), "{date} {time}");
        let expected = match field {
            TimeField::Date => tr!("error-not-a-date", field = tr!("entry-date")),
            TimeField::Time => tr!("entry-time-invalid"),
        };
        assert_eq!(app.core.status, Some((expected, true)));
    }

    manual_from_now(&mut app, 3600);
    app.core.status = None;
    send(&mut app, Message::EntrySubmit);
    until(&mut app, |app| app.core.status.is_some()).await;
    let expected = tr!("error-in-future", field = crate::i18n::field_label(oxilog_core::field::QSO_TIME));
    assert_eq!(app.core.status, Some((expected.clone(), true)));
    assert!(bad(&app).is_some() && entry(&app).call == "DL9XYZ");
    assert!(journal(&expected).contains(&(Level::Error, expected.clone())));
    assert_eq!(app.core.log.as_ref().unwrap().rows.len(), 3, "nic nie zapisano");

    let time = manual_from_now(&mut app, 4 * 60);
    assert_eq!(save(&mut app, "DL9XYZ").await, time);
    finish(app, path);
}

/// „Zawody przy ustawionym ręcznym czasie”.
#[tokio::test]
async fn zawody_zapisuja_czas_biezacy() {
    let (mut app, path) = ready().await;
    manual(&mut app, "2026-12-20", "18:45");
    app.contest_dirs = ContestDirs {
        package: Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests")),
        user: std::env::temp_dir().join(format!("oxilog-user-contests-{}", Uuid::now_v7())),
    };
    send(&mut app, Message::Cmd(Command::NewContest));
    send(&mut app, Message::ContestChoose("cq-ww-cw".into()));
    send(&mut app, Message::ContestAccept);
    until(&mut app, |app| app.active_contest.as_ref().is_some_and(|a| a.state.is_some())).await;
    let warning = tr!("entry-manual-time");
    assert!(!texts(&app).await.contains(&warning) && !app.needs_clock_tick());
    send(&mut app, Message::Entry(EntryField::Freq, "14025".into()));
    // Grupa odebrana po znaku: zmiana znaku ją czyści.
    send(&mut app, Message::Entry(EntryField::Call, "DL7XYZ".into()));
    for sent in [true, false] {
        send(&mut app, Message::ContestGroup { sent, value: "15".into() });
    }
    let before = unix_now();
    send(&mut app, Message::EntrySubmit);
    let saved = |app: &App| app.core.log.as_ref().unwrap().rows.iter().find(|r| r.call == "DL7XYZ").map(|r| r.qso_time.clone());
    until(&mut app, |app| saved(app).is_some()).await;
    assert_now(&saved(&app).unwrap(), before);

    app.toggle_contest();
    assert!(app.active_contest.is_none());
    assert_eq!(entry(&app).manual_time, shown("2026-12-20", "18:45"));
    assert!(texts(&app).await.contains(&warning));
    finish(app, path);
}

/// „QSO sprzed kilku dni” i „Część wartości ważna”.
#[tokio::test]
async fn pogoda_kosmiczna_dla_recznego_czasu() {
    let (mut app, path) = ready().await;
    let (now, day) = (unix_now(), 24 * 3600);
    app.space_weather = Some(crate::space_weather::SpaceWeather {
        kp: 2.67,
        kp_time: now - 600,
        ap: 6,
        ap_day: now - now.rem_euclid(day) - day,
        sfi: 145.4,
        sfi_time: now - 3600,
    });
    manual_from_now(&mut app, -3 * day);
    save(&mut app, "SP1MAN").await;
    assert_eq!(solar_columns(&path, "SP1MAN").await, (None, None, None));

    // K sprzed pięciu godzin jest nieważne w czasie QSO, A i SFI są ważne.
    app.space_weather = app.space_weather.map(|sw| crate::space_weather::SpaceWeather { kp_time: now - 5 * 3600, ..sw });
    manual_from_now(&mut app, -60);
    save(&mut app, "SP2MAN").await;
    assert_eq!(solar_columns(&path, "SP2MAN").await, (Some(145), None, Some(6)));
    finish(app, path);
}

/// Zmiana czasu w Edycji QSO: „Mała poprawka starego QSO”, „Zmiana większa niż okres K”, „Zmiana
/// większa niż doba”, „Ważne wartości dla nowego czasu”, „Edycja innego pola” i wpisy Dziennika.
#[tokio::test]
async fn pogoda_kosmiczna_po_zmianie_czasu() {
    let (mut app, path) = ready().await;
    let (now, day) = (unix_now(), 24 * 3600);
    let sw = crate::space_weather::SpaceWeather {
        kp: 2.67,
        kp_time: now - 600,
        ap: 6,
        ap_day: now - now.rem_euclid(day) - day,
        sfi: 145.4,
        sfi_time: now - 3600,
    };
    let old = now - 30 * day;
    let (full, none) = ((Some(100), Some(1), Some(2)), (None, None, None));
    // Przesunięcie czasu starego QSO, oczekiwane SFI, K i A oraz zmiany we wpisie.
    for (shift, expected, logged) in [
        (0, full, None),
        (3 * 3600, full, None),
        (-3 * 3600, full, None),
        (-5 * 3600, (Some(100), None, Some(2)), Some("K_INDEX 1 -> none")),
        (day, (Some(100), None, Some(2)), Some("K_INDEX 1 -> none")),
        (2 * day, none, Some("SFI 100 -> none, K_INDEX 1 -> none, A_INDEX 2 -> none")),
        (now - 60 - old, (Some(145), Some(3), Some(6)), Some("SFI 100 -> 145, K_INDEX 1 -> 3, A_INDEX 2 -> 6")),
    ] {
        let call = unique_call();
        // Stare QSO dostaje SFI 100, K 1 i A 2 z pogody z jego czasu.
        app.space_weather = Some(crate::space_weather::SpaceWeather { kp: 1.0, kp_time: old, ap: 2, ap_day: old - 3600, sfi: 100.0, sfi_time: old - 3600 });
        let time = oxilog_core::time::format_utc(old);
        manual(&mut app, &time[..10], &time[11..19]);
        save(&mut app, &call).await;
        assert_eq!(solar_columns(&path, &call).await, full);
        app.space_weather = Some(sw);

        let id = app.core.log.as_ref().unwrap().rows.iter().find(|r| r.call == call).unwrap().id;
        let _task = app.open_edit(id);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
        let time = oxilog_core::time::format_utc(old + shift);
        send(&mut app, Message::Edit(EditField::Name, "Jan".into()));
        send(&mut app, Message::Edit(EditField::Time, time.clone()));
        send(&mut app, Message::EditSave);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.is_none()).await;
        assert_eq!(solar_columns(&path, &call).await, expected, "zmiana o {shift} s");
        let entries: Vec<_> = journal(&call).into_iter().filter(|(_, t)| t.starts_with("Space weather of")).collect();
        let wanted: Vec<_> = logged.map(|c| (Level::Info, format!("Space weather of QSO with {call} updated for new time {time}: {c}"))).into_iter().collect();
        assert_eq!(entries, wanted);
    }
    finish(app, path);
}
