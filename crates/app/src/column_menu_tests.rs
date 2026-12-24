//! Wybór kolumn tabel QSO w programie (add-qso-table-columns): scenariusze specyfikacji `log-view`
//! na prawdziwym widoku i prawdziwym logu.

use std::path::PathBuf;

use iced::advanced::layout::Limits;
use iced::advanced::{Layout, Shell, clipboard, widget::Tree};
use iced::{Point, Rectangle, mouse};
use oxilog_core::StationValues;
use oxilog_core::model::{Confirmation, QsoRecord, UploadService};
use oxilog_core::qsl::QslSource;

use super::integration::{app_in_test_contest_with, finish, log_with_profile, open_book, operator_key, until};
use super::*;
use crate::column_menu::ColumnMenu;
use crate::listview::Sort;

pub(super) const SIZE: Size = Size::new(1400.0, 800.0);

fn record(call: &str, minute: u8, profile: Uuid) -> QsoRecord {
    QsoRecord {
        id: Uuid::now_v7(),
        profile_id: Some(profile),
        qso_time: format!("2026-12-01T12:{minute:02}:00Z"),
        operator: None,
        qso: oxilog_core::NewQso { call: call.into(), band: Some("20M".into()), mode: "CW".into(), ..Default::default() },
        qsl: Default::default(),
        upload: Default::default(),
        card_sent: Default::default(),
        adif_extra: None,
    }
}

/// Program z logiem: dwa QSO z DL1ABC i jedno z OK1XYZ, w profilu „Dom”.
pub(super) async fn boot(mode: WindowMode) -> (App, PathBuf, Uuid) {
    let (path, _, profile) = log_with_profile("Dom").await;
    let book = open_book(&path).await;
    book.import_qsos(vec![record("DL1ABC", 1, profile), record("OK1XYZ", 2, profile), record("DL1ABC", 3, profile)], None).await.unwrap();
    book.close().await;
    let settings = Settings { window_mode: mode, internet: false, ..Settings::default().upgraded(Lang::Pl) };
    let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
    until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 3 && log.profiles.len() == 1)).await;
    for kind in [WindowKind::Log, WindowKind::LastQso] {
        app.ws.open(kind);
    }
    let _task = app.after_update();
    (app, path, profile)
}

pub(super) fn send(app: &mut App, message: Message) {
    let _task = app.update(message);
}

fn names(app: &App, table: QsoTable) -> Vec<&'static str> {
    let contest = app.core.log.as_ref().unwrap().contest_profile.is_some();
    app.settings.visible_columns(table, contest).into_iter().map(Column::name).collect()
}

pub(super) fn sort(app: &App) -> Sort {
    app.core.log.as_ref().unwrap().sort
}

/// Komunikaty z kliknięcia `button` w każdym z `points` okna `id`.
pub(super) async fn clicks(app: &App, id: window::Id, size: Size, button: mouse::Button, points: impl IntoIterator<Item = Point>) -> Vec<(Point, Message)> {
    let renderer = <iced::Renderer as iced::advanced::renderer::Headless>::new(iced::Font::default(), 13.into(), Some("tiny-skia")).await.unwrap();
    let mut view = app.view(id);
    let mut tree = Tree::new(&view);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, size));
    let mut found = Vec::new();
    for at in points {
        for event in [mouse::Event::ButtonPressed(button), mouse::Event::ButtonReleased(button)] {
            let mut messages = Vec::new();
            let mut shell = Shell::new(&mut messages);
            let cursor = mouse::Cursor::Available(at);
            view.as_widget_mut().update(&mut tree, &Event::Mouse(event), Layout::new(&node), cursor, &renderer, &mut clipboard::Null, &mut shell, &Rectangle::with_size(size));
            found.extend(messages.into_iter().map(|m| (at, m)));
        }
    }
    found
}

/// Punkty pionowej linii w odległości `x` od lewej krawędzi.
fn line(x: f32) -> impl Iterator<Item = Point> {
    (0..SIZE.height as usize).step_by(4).map(move |y| Point::new(x, y as f32))
}

/// Prawy przycisk na nagłówku otwiera menu przy kursorze, na wierszu nie; lewy nadal sortuje.
#[tokio::test]
async fn prawy_przycisk_na_naglowku() {
    let (mut app, path, _) = boot(WindowMode::Multi).await;
    send(&mut app, Message::Entry(EntryField::Call, "DL1ABC".into()));
    for (table, rows) in [(QsoTable::Log, 3), (QsoTable::Last, 2)] {
        let id = app.table_window(table);
        let right = clicks(&app, id, SIZE, mouse::Button::Right, line(40.0)).await;
        let menus: Vec<_> = right.iter().filter_map(|(at, m)| if let Message::ColumnMenu(Some(menu)) = m { Some((*at, *menu)) } else { None }).collect();
        assert!(!menus.is_empty() && menus.iter().all(|(at, menu)| *menu == ColumnMenu { table, at: *at }), "{table:?}: {menus:?}");
        let height = menus.last().unwrap().0.y - menus[0].0.y;
        assert!(height < crate::table::ROW_H, "tylko nagłówek: {height}");
        let left = clicks(&app, id, SIZE, mouse::Button::Left, line(40.0)).await;
        let row_ids: std::collections::BTreeSet<_> = left.iter().filter_map(|(_, m)| if let Message::RowClick(id) = m { Some(*id) } else { None }).collect();
        assert_eq!(row_ids.len(), rows, "{table:?}: wiersze pod nagłówkiem");
        let sorts = left.iter().any(|(_, m)| matches!(m, Message::SortBy(_, Column::Time)));
        assert_eq!(sorts, table == QsoTable::Log);
    }
    drop(app);
    let _ = std::fs::remove_file(&path);
}

/// „Nagłówek przy pustym znaku”, „Nagłówek bez wcześniejszych łączności”
/// i „Nagłówek w Last QSO bez znaku”.
#[tokio::test]
async fn naglowek_last_qso_zawsze() {
    let (mut app, path, _) = boot(WindowMode::Multi).await;
    let id = app.table_window(QsoTable::Last);
    for (call, rows) in [("", 0), ("OK1ABC", 0), ("OK1XYZ", 1)] {
        send(&mut app, Message::Entry(EntryField::Call, call.into()));
        assert_eq!(app.core.log.as_ref().unwrap().last.1.len(), rows);
        let right = clicks(&app, id, SIZE, mouse::Button::Right, line(40.0)).await;
        assert!(right.iter().any(|(_, m)| matches!(m, Message::ColumnMenu(Some(_)))), "nagłówek dla „{call}”");
    }
    send(&mut app, Message::Entry(EntryField::Call, String::new()));
    let at = Point::new(40.0, 20.0);
    send(&mut app, Message::ColumnMenu(Some(ColumnMenu { table: QsoTable::Last, at })));
    send(&mut app, Message::ColumnShow(QsoTable::Last, Column::Freq, true));
    assert_eq!(names(&app, QsoTable::Last), ["qso_time", "call", "freq_hz", "band", "mode", "operator", "profile_name"]);
    assert!(app.column_menu.is_some(), "menu zostaje otwarte");
    drop(app);
    let _ = std::fs::remove_file(&path);
}

/// „Zmiana tylko w Last QSO”, „Ostatnia wybrana kolumna” i „Przywrócenie w Last QSO”:
/// kliknięcia pól menu w obu trybach okien.
#[tokio::test]
async fn pola_wyboru_w_menu() {
    for mode in [WindowMode::Single, WindowMode::Multi] {
        let (mut app, path, _) = boot(mode).await;
        // Menu od lewego górnego rogu wysokiego okna: wszystkie pozycje bez przewijania.
        let size = Size::new(1400.0, 1800.0);
        let id = app.table_window(QsoTable::Last);
        assert_eq!(id == app.main_id, mode == WindowMode::Single);
        send(&mut app, Message::ColumnMenu(Some(ColumnMenu { table: QsoTable::Last, at: Point::ORIGIN })));
        let points = || (0..1800).step_by(4).map(|y| Point::new(20.0, y as f32));
        let shown = clicks(&app, id, size, mouse::Button::Left, points()).await;
        let toggles = |clicks: &[(Point, Message)]| {
            let mut found: Vec<(Column, bool)> = clicks
                .iter()
                .filter_map(|(_, m)| if let Message::ColumnShow(QsoTable::Last, c, on) = m { Some((*c, *on)) } else { None })
                .collect();
            found.dedup();
            found
        };
        let defaults = names(&app, QsoTable::Last);
        let expected: Vec<_> = Column::ALL.into_iter().map(|c| (c, !defaults.contains(&c.name()))).collect();
        assert_eq!(toggles(&shown), expected, "{mode:?}: wszystkie kolumny po kolei");
        assert!(!shown.iter().any(|(_, m)| matches!(m, Message::ColumnsReset(_))), "domyślne: polecenie nieaktywne");

        let log = names(&app, QsoTable::Log);
        send(&mut app, Message::ColumnShow(QsoTable::Last, Column::Operator, false));
        assert!(!names(&app, QsoTable::Last).contains(&"operator") && names(&app, QsoTable::Log).contains(&"operator"));
        for column in Column::ALL.into_iter().filter(|c| *c != Column::Call) {
            send(&mut app, Message::ColumnShow(QsoTable::Last, column, false));
        }
        assert_eq!(names(&app, QsoTable::Last), ["call"]);
        let shown = clicks(&app, id, size, mouse::Button::Left, points()).await;
        assert!(!toggles(&shown).iter().any(|(c, _)| *c == Column::Call), "pole ostatniej kolumny nieaktywne");
        send(&mut app, Message::ColumnShow(QsoTable::Last, Column::Call, false));
        assert_eq!(names(&app, QsoTable::Last), ["call"]);

        assert!(shown.iter().any(|(_, m)| matches!(m, Message::ColumnsReset(QsoTable::Last))));
        send(&mut app, Message::ColumnShow(QsoTable::Log, Column::Qth, false));
        send(&mut app, Message::ColumnsReset(QsoTable::Last));
        assert_eq!(names(&app, QsoTable::Last), defaults);
        assert_eq!(names(&app, QsoTable::Log), log.into_iter().filter(|n| *n != "qth").collect::<Vec<_>>());
        drop(app);
        let _ = std::fs::remove_file(&path);
    }
}

/// Esc, kliknięcie obok, zamknięcie okna i logu oraz zmiana trybu okien zamykają menu.
#[tokio::test]
async fn zamykanie_menu() {
    let esc = || operator_key(Named::Escape, keyboard::Modifiers::empty());
    for mode in [WindowMode::Single, WindowMode::Multi] {
        let (mut app, path, _) = boot(mode).await;
        send(&mut app, Message::Entry(EntryField::Call, "DL1ABC".into()));
        let menu = ColumnMenu { table: QsoTable::Last, at: Point::new(600.0, 100.0) };
        let open = |app: &mut App| {
            let _task = app.update(Message::ColumnMenu(Some(menu)));
            assert_eq!(app.column_menu, Some(menu), "{mode:?}");
        };
        let id = app.table_window(QsoTable::Last);

        // „Zamknięcie menu klawiszem Esc”, także z kursorem w polu znaku.
        open(&mut app);
        app.entry_active = true;
        if mode == WindowMode::Multi {
            let log = app.table_window(QsoTable::Log);
            let _task = app.on_event(log, esc(), false);
            assert_eq!(app.column_menu, Some(menu), "Esc w innym oknie");
        }
        let _task = app.on_event(id, esc(), true);
        assert_eq!((app.column_menu, app.core.log.as_ref().unwrap().entry.call.as_str()), (None, "DL1ABC"), "{mode:?}");

        // Kliknięcie obok menu, lewym i prawym przyciskiem.
        open(&mut app);
        for button in [mouse::Button::Left, mouse::Button::Right] {
            let outside = clicks(&app, id, SIZE, button, [Point::new(200.0, 300.0)]).await;
            assert!(matches!(outside[..], [(_, Message::ColumnMenu(None))]), "{mode:?}: {outside:?}");
        }
        send(&mut app, Message::ColumnMenu(None));
        assert_eq!(app.column_menu, None);

        open(&mut app);
        send(&mut app, Message::Cmd(Command::ToggleWindow(WindowKind::LastQso)));
        assert_eq!(app.column_menu, None, "{mode:?}: okno zamknięte");
        app.ws.open(WindowKind::LastQso);
        let _task = app.after_update();

        open(&mut app);
        send(&mut app, Message::Cmd(Command::ToggleMode));
        assert_eq!(app.column_menu, None, "{mode:?}: zmiana trybu okien");
        send(&mut app, Message::Cmd(Command::ToggleMode));

        // Okno dialogowe otwarte nad menu zamyka się pierwsze.
        if mode == WindowMode::Single {
            open(&mut app);
            app.entry_active = false;
            app.ws.open(WindowKind::Settings);
            let _task = app.on_event(id, esc(), false);
            assert!(!app.ws.is_open(WindowKind::Settings) && app.column_menu.is_some());
            let _task = app.on_event(id, esc(), false);
            assert_eq!(app.column_menu, None);
        }

        open(&mut app);
        let _task = app.run(Command::CloseLog);
        until(&mut app, |app| app.core.log.is_none()).await;
        assert_eq!(app.column_menu, None, "{mode:?}: log zamknięty");
        drop(app);
        let _ = std::fs::remove_file(&path);
    }
}

/// „Ukrycie kolumny sortowania” i „Ukrycie innej kolumny”; przywrócenie domyślnych kolumn też
/// ukrywa kolumnę sortowania.
#[tokio::test]
async fn sortowanie_po_ukryciu_kolumny() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    send(&mut app, Message::SortBy(QsoTable::Log, Column::Call));
    send(&mut app, Message::ColumnShow(QsoTable::Log, Column::Name, false));
    assert_eq!(sort(&app), Sort { column: Column::Call, ascending: true });
    send(&mut app, Message::ColumnShow(QsoTable::Log, Column::Name, true));

    send(&mut app, Message::FilterBand(QsoTable::Log, Some("20M".into())));
    send(&mut app, Message::SortBy(QsoTable::Log, Column::Name));
    send(&mut app, Message::ColumnShow(QsoTable::Last, Column::Name, true));
    send(&mut app, Message::ColumnShow(QsoTable::Last, Column::Name, false));
    assert_eq!(sort(&app).column, Column::Name, "Last QSO nie zmienia sortowania Log");
    send(&mut app, Message::ColumnShow(QsoTable::Log, Column::Name, false));
    let log = app.core.log.as_ref().unwrap();
    assert_eq!((log.sort, log.filter.band.as_deref()), (Sort::default(), Some("20M")));
    let times: Vec<_> = log.view.iter().map(|&i| log.rows[i].qso_time.as_str()).collect();
    assert!(times.len() == 3 && times.is_sorted_by(|a, b| a > b), "od najnowszych: {times:?}");

    send(&mut app, Message::ColumnShow(QsoTable::Log, Column::Power, true));
    send(&mut app, Message::SortBy(QsoTable::Log, Column::Power));
    send(&mut app, Message::ColumnsReset(QsoTable::Log));
    assert_eq!(sort(&app), Sort::default());
    drop(app);
    let _ = std::fs::remove_file(&path);
}

/// „Ukrycie w trybie Contest” i „Zmiana kolumn w zawodach”; wymiana w zawodach zawsze widoczna,
/// a Esc przy nadawaniu CW najpierw zamyka menu.
#[tokio::test]
async fn kolumny_w_trybie_contest() {
    let (mut app, path, catalog) = app_in_test_contest_with("test-serial-zone", &[]).await;
    let session = crate::settings::ContestSession {
        contest: "test-serial-zone".into(),
        profile: app.active_contest.as_ref().unwrap().profile,
        previous_profile: None,
    };
    app.toggle_contest();
    until(&mut app, |app| app.core.pending_count() == 0).await;
    let standard = names(&app, QsoTable::Log);
    assert_eq!(standard.len(), 14);
    send(&mut app, Message::SortBy(QsoTable::Log, Column::Name));

    app.core.send(Request::SetActiveProfile { id: session.profile }, Kind::ContestProfileSelected);
    app.contest_pending = Some((app.core.log.as_ref().unwrap().info.log_id, session));
    until(&mut app, |app| app.active_contest.is_some()).await;
    let exchange = ["stx", "srx", "stx_string", "srx_string"];
    for table in [QsoTable::Log, QsoTable::Last] {
        assert!(names(&app, table).ends_with(&exchange));
    }
    // Pola wymiany w menu są nieaktywne.
    app.ws.open(WindowKind::Log);
    send(&mut app, Message::ColumnMenu(Some(ColumnMenu { table: QsoTable::Log, at: Point::ORIGIN })));
    let id = app.table_window(QsoTable::Log);
    let shown = clicks(&app, id, Size::new(1400.0, 1800.0), mouse::Button::Left, (0..1800).step_by(4).map(|y| Point::new(20.0, y as f32))).await;
    let toggled = |column| shown.iter().any(|(_, m)| matches!(m, Message::ColumnShow(_, c, _) if *c == column));
    assert!(toggled(Column::Qth) && !toggled(Column::Stx) && !toggled(Column::SrxText));

    app.cw_until = Some(std::time::Instant::now() + Duration::from_secs(60));
    let esc = || operator_key(Named::Escape, keyboard::Modifiers::empty());
    let _task = app.on_event(id, esc(), false);
    assert!(app.column_menu.is_none() && app.cw_sending(), "najpierw menu");
    let _task = app.on_event(id, esc(), false);
    assert!(!app.cw_sending());

    assert_eq!(sort(&app).column, Column::Name);
    send(&mut app, Message::ColumnShow(QsoTable::Log, Column::Name, false));
    send(&mut app, Message::ColumnShow(QsoTable::Log, Column::Qth, false));
    // Sortowanie według wymiany nie przechodzi do trybu Standard.
    send(&mut app, Message::SortBy(QsoTable::Log, Column::Srx));
    app.toggle_contest();
    assert_eq!(sort(&app), Sort::default());
    assert_eq!(names(&app, QsoTable::Log), standard.into_iter().filter(|n| !["name", "qth"].contains(n)).collect::<Vec<_>>());
    finish(app, path, catalog);
}

/// 1.2: „Zmiana pola w profilu”, edycja QSO, potwierdzenia i wysyłka zmieniają wiersz listy.
#[tokio::test]
async fn wiersze_po_zmianach_danych() {
    use crate::services::{QsoResult, ServiceId, UploadOutcome};
    let (mut app, path, profile) = boot(WindowMode::Single).await;
    let row = |app: &App| app.core.log.as_ref().unwrap().rows.iter().find(|r| r.call == "OK1XYZ").unwrap().clone();
    let id = row(&app).id;

    let station = StationValues::new().with("station_call", "SP9ABC").unwrap().with("my_sota_ref", "SP/BZ-001").unwrap();
    let request = Request::EditProfile { id: profile, name: "Dom".into(), station, confirm: oxilog_core::Confirm::Yes { affected: 3 } };
    app.core.send(request.clone(), Kind::Confirmable(Box::new(request)));
    until(&mut app, |app| row(app).station.text("my_sota_ref") == Some("SP/BZ-001")).await;
    assert!(!row(&app).is_overridden("my_sota_ref"));

    let _task = app.open_edit(id);
    until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
    let _task = app.handle(Message::Edit(EditField::TxPwr, "25".into()));
    let _task = app.handle(Message::EditSave);
    until(&mut app, |app| row(app).tx_pwr == Some(25.0)).await;

    // Potwierdzenie bez danych korespondenta.
    let data = b"<eoh><CALL:6>OK1XYZ<BAND:3>20M<MODE:2>CW<QSO_DATE:8>20261201<TIME_ON:4>1202<QSL_RCVD:1>Y<QSLRDATE:8>20261203<EOR>".to_vec();
    app.core.send(Request::ImportConfirmations { source: QslSource::Lotw, data, cty: None }, Kind::Load);
    let confirmed = Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: Some("20261203".into()) };
    until(&mut app, |app| row(app).qsl.lotw == confirmed).await;

    let book = open_book(&path).await;
    let sent = vec![book.qso(id).await.unwrap()];
    book.close().await;
    app.services.uploading.insert(ServiceId::Eqsl, oxilog_core::PendingUploads { qsos: sent, other_station: 0, no_station: 0 });
    let outcome = UploadOutcome { results: vec![(id, QsoResult::Accepted)], interrupted: None };
    let _task = app.handle(Message::ServiceUploaded(ServiceId::Eqsl, Ok(outcome)));
    until(&mut app, |app| row(app).upload.get(UploadService::Eqsl).code == Some('Y')).await;
    assert_eq!(row(&app).upload.eqsl.date, Some(oxilog_core::time::today_adif()));
    drop(app);
    let _ = std::fs::remove_file(&path);
}
