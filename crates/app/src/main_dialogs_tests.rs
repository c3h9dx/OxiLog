//! Osobne okno dialogowe w trybie wielookienkowym (add-dialog-window): scenariusze na prawdziwym
//! widoku i prawdziwym logu.

use std::path::PathBuf;
use std::sync::Arc;

use iced::advanced::layout::Limits;
use iced::advanced::widget::{Tree, operation};
use iced::advanced::{Layout, Shell, clipboard};
use iced::{Point, Rectangle, mouse};
use oxilog_core::adif::{self, Field, Problem};

use super::column_menu_tests::{boot, clicks, send};
use super::integration::{operator_key, until};
use super::*;
use crate::adif_app::{ExportScope, ImportStage};
use crate::problems::Action;

const MAIN: Size = Size::new(880.0, 230.0);
const NONE: keyboard::Modifiers = keyboard::Modifiers::empty();

/// Program w trybie wielookienkowym z New QSO o domyślnym rozmiarze i ekranem 1920 × 1080.
async fn multi() -> (App, PathBuf) {
    let (mut app, path, _) = boot(WindowMode::Multi).await;
    app.main_size = MAIN;
    app.main_pos = Some(Point::new(100.0, 120.0));
    app.monitor = Some(Size::new(1920.0, 1080.0));
    app.focused = Some(app.main_id);
    (app, path)
}

fn finish(app: App, path: PathBuf) {
    drop(app);
    let _ = std::fs::remove_file(path);
}

fn log(app: &mut App) -> &mut crate::state::OpenLog {
    app.core.log.as_mut().unwrap()
}

fn shown(app: &App) -> Option<MainDialog> {
    app.dialog_window.as_ref().map(|w| w.shown)
}

fn window_event(app: &mut App, id: window::Id, e: window::Event) {
    send(app, Message::Event(id, Event::Window(e), false));
}

fn key(app: &mut App, id: window::Id, named: Named, captured: bool) {
    send(app, Message::Event(id, operator_key(named, NONE), captured));
}

fn problems() -> crate::problems::Problems {
    Arc::new(vec![Problem { comment: "rekord 1: brak emisji".into(), record: vec![Field { name: "CALL".into(), value: "DL1ABC".into() }] }])
}

fn read_file(app: &mut App) {
    send(app, Message::AdifImportFile(Some("test.adi".into())));
    let adif = adif::parse(b"<CALL:6>DL9ABC<QSO_DATE:8>20260501<TIME_ON:4>1200<BAND:3>20m<MODE:2>CW<EOR>").unwrap();
    send(app, Message::AdifParsed(Ok(Arc::new(adif))));
}

fn summary(app: &mut App) {
    let lines = (1..=12).map(|i| format!("wiersz {i}")).collect();
    log(app).adif_import.as_mut().unwrap().stage = ImportStage::Done { lines, problems: problems() };
}

async fn open(app: &mut App, kind: MainDialog) {
    match kind {
        MainDialog::LogInfo => send(app, Message::Cmd(Command::LogInfo)),
        MainDialog::Report => {
            log(app).show_report("Raport".into(), (1..=15).map(|i| format!("wiersz {i}")).collect(), vec![]);
            send(app, Message::Wake);
        }
        MainDialog::ImportQsl => send(app, Message::Cmd(Command::ImportConfirmations)),
        MainDialog::AdifImport => read_file(app),
        MainDialog::AdifExport => send(app, Message::Cmd(Command::ExportAdif)),
        MainDialog::SotaExport => send(app, Message::Cmd(Command::ExportSota)),
        MainDialog::Cabrillo => send(app, Message::Cmd(Command::ExportCabrillo)),
        MainDialog::Problems => send(app, Message::Problems(Action::Open(problems()))),
        MainDialog::SyncLogs => send(app, Message::Cmd(Command::NetworkLogs)),
        MainDialog::SyncShare => send(app, Message::Cmd(Command::ShareLog)),
        MainDialog::ContestPicker => send(app, Message::Cmd(Command::ToggleWorkMode)),
        MainDialog::Operator => {
            send(app, Message::Cmd(Command::ChangeOperator));
            until(app, App::operator_dialog_open).await;
        }
    }
}

async fn renderer() -> iced::Renderer {
    <iced::Renderer as iced::advanced::renderer::Headless>::new(iced::Font::default(), 13.into(), Some("tiny-skia")).await.unwrap()
}

/// Komunikaty z kolejnych zdarzeń w oknie `id`; `focus` to pole z kursorem.
async fn events(app: &App, id: window::Id, size: Size, focus: Option<&'static str>, cursor: Point, events: &[Event]) -> Vec<Message> {
    let renderer = renderer().await;
    let mut view = app.view(id);
    let mut tree = Tree::new(&view);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, size));
    if let Some(field) = focus {
        view.as_widget_mut().operate(&mut tree, Layout::new(&node), &renderer, &mut operation::focusable::focus::<()>(field.into()));
    }
    let mut messages = Vec::new();
    for event in events {
        let mut shell = Shell::new(&mut messages);
        view.as_widget_mut().update(
            &mut tree, event, Layout::new(&node), mouse::Cursor::Available(cursor), &renderer, &mut clipboard::Null, &mut shell, &Rectangle::with_size(size),
        );
    }
    messages
}

/// Pierwsza klatka okna dialogowego: pomiar treści, tak jak w programie.
async fn first_frame(app: &mut App) {
    let id = app.dialog_host();
    let size = app.dialog_size(shown(app).unwrap());
    let redraw = Event::Window(window::Event::RedrawRequested(std::time::Instant::now()));
    for m in events(app, id, size, None, Point::ORIGIN, &[redraw]).await {
        if matches!(m, Message::DialogMeasured(..)) {
            send(app, m);
        }
    }
}

fn grid(size: Size) -> impl Iterator<Item = Point> {
    (0..size.height as usize).step_by(6).flat_map(move |y| (0..size.width as usize).step_by(15).map(move |x| Point::new(x as f32, y as f32)))
}

async fn click_all(app: &App, id: window::Id, size: Size) -> Vec<(Point, Message)> {
    clicks(app, id, size, mouse::Button::Left, grid(size)).await
}

/// Kolejność wszystkich okien dialogowych, tytuł, rozmiar z pomiaru i powrót do poprzedniego
/// w tym samym oknie systemowym.
#[tokio::test]
async fn kolejnosc_i_rozmiar_wszystkich_okien() {
    let (mut app, path) = multi().await;
    let before = app.snapshot();
    let mut id = None;
    for kind in MainDialog::ALL {
        open(&mut app, kind).await;
        assert_eq!((app.top_main_dialog(), shown(&app)), (Some(kind), Some(kind)));
        assert_eq!(*id.get_or_insert(app.dialog_host()), app.dialog_host(), "{kind:?}: jedno okno");
        assert!(!app.title(app.dialog_host()).is_empty() && app.title(app.dialog_host()) != "OxiLog", "{kind:?}");
        first_frame(&mut app).await;
        if kind != MainDialog::Problems {
            let measured = app.dialog_heights.get(&kind).copied().unwrap_or_else(|| panic!("{kind:?}: brak pomiaru"));
            let height = app.dialog_size(kind).height;
            assert!(height >= measured && measured > 60.0, "{kind:?}: {height} {measured}");
        }
    }
    assert_eq!(before, app.snapshot(), "okna dialogowego nie ma w ustawieniach");
    // Okno Operator zamyka tylko wybór; pozostałe po kolei odsłania Esc.
    send(&mut app, Message::OpChoose(None));
    until(&mut app, |app| !app.operator_dialog_open()).await;
    for kind in MainDialog::ALL.into_iter().rev().skip(1) {
        assert_eq!(shown(&app), Some(kind));
        let host = app.dialog_host();
        assert_eq!(id, Some(host));
        key(&mut app, host, Named::Escape, false);
    }
    assert!(app.dialog_window.is_none() && !app.main_blocked());
    finish(app, path);
}

/// „Import ADIF przy małym New QSO” i „Postęp i podsumowanie importu”.
#[tokio::test]
async fn import_adif_we_wlasnym_oknie() {
    let (mut app, path) = multi().await;
    read_file(&mut app);
    first_frame(&mut app).await;
    let id = app.dialog_host();
    let ready = app.dialog_size(MainDialog::AdifImport);
    let found = click_all(&app, id, ready).await;
    assert!(found.iter().any(|(_, m)| matches!(m, Message::AdifImportStart)));
    assert!(!click_all(&app, app.main_id, MAIN).await.iter().any(|(_, m)| matches!(m, Message::AdifImportStart)));
    assert_eq!(app.main_size, MAIN);

    // Użytkownik przesuwa okno, a treść się zmienia.
    let moved = Point::new(700.0, 300.0);
    window_event(&mut app, id, window::Event::Opened { position: Some(Point::ORIGIN), size: ready });
    window_event(&mut app, id, window::Event::Moved(moved));
    summary(&mut app);
    first_frame(&mut app).await;
    let done = app.dialog_size(MainDialog::AdifImport);
    assert_ne!(done, ready);
    assert_eq!(app.dialog_window.as_ref().unwrap().pos, Some(moved));
    assert_eq!(app.resize_dialog(done).units(), 1, "sam rozmiar, bez przesuwania");
    let found = click_all(&app, id, done).await;
    assert!(found.iter().any(|(_, m)| matches!(m, Message::AdifImportClose)));
    // Przy dolnej krawędzi ekranu większe okno przesuwa się w górę.
    window_event(&mut app, id, window::Event::Moved(Point::new(700.0, 1000.0)));
    assert_eq!(app.resize_dialog(done).units(), 2);
    // Pomiar przy szerokości poprzedniego okna dialogowego się nie liczy.
    send(&mut app, Message::DialogMeasured(MainDialog::AdifImport, Size::new(760.0, 50.0)));
    assert_eq!(app.dialog_size(MainDialog::AdifImport), done);
    finish(app, path);
}

/// „Przełączenie trybu przy otwartym oknie dialogowym”, w obie strony.
#[tokio::test]
async fn zmiana_trybu_okien() {
    let (mut app, path) = multi().await;
    open(&mut app, MainDialog::AdifExport).await;
    send(&mut app, Message::AdifExportScope(ExportScope::Visible));
    send(&mut app, Message::Cmd(Command::ToggleMode));
    assert!(app.dialog_window.is_none() && !app.main_blocked());
    assert!(log(&mut app).adif_export.as_ref().unwrap().scope == ExportScope::Visible);
    let size = Size::new(1000.0, 700.0);
    assert!(click_all(&app, app.main_id, size).await.iter().any(|(_, m)| matches!(m, Message::AdifExportChoose)));
    // Powrót: okno dopiero, gdy okno główne jest na swoim miejscu.
    send(&mut app, Message::Cmd(Command::ToggleMode));
    assert!(app.dialog_window.is_none() && app.settling);
    send(&mut app, Message::Settled);
    assert_eq!(shown(&app), Some(MainDialog::AdifExport));
    finish(app, path);
}

/// „Import potwierdzeń” czeka na wybór pliku: na macOS okno zamknięte wcześniej wraca na ekran (D8).
#[tokio::test]
async fn import_potwierdzen_czeka_na_plik() {
    use oxilog_core::qsl::QslSource;
    let (mut app, path) = multi().await;
    open(&mut app, MainDialog::ImportQsl).await;
    send(&mut app, Message::ImportQsl(Some(QslSource::Eqsl)));
    assert_eq!(shown(&app), Some(MainDialog::ImportQsl));
    send(&mut app, Message::QslFile(QslSource::Eqsl, None));
    assert_eq!(shown(&app), None);
    finish(app, path);
}

/// „Problematyczne wpisy z podsumowania” i „Powiększenie problematycznych wpisów”.
#[tokio::test]
async fn problematyczne_wpisy_z_podsumowania() {
    let (mut app, path) = multi().await;
    read_file(&mut app);
    summary(&mut app);
    let id = app.dialog_host();
    open(&mut app, MainDialog::Problems).await;
    assert_eq!((shown(&app), app.dialog_host()), (Some(MainDialog::Problems), id));
    let lowest = async |app: &App, size| {
        let found = click_all(app, id, size).await;
        found.iter().filter(|(_, m)| matches!(m, Message::Problems(Action::Copy))).map(|(at, _)| at.y).fold(0.0, f32::max)
    };
    let (small, big) = (lowest(&app, Size::new(760.0, 560.0)).await, lowest(&app, Size::new(1000.0, 800.0)).await);
    assert!(small > 500.0 && big - small > 200.0, "{small} {big}");
    // Esc przechwycony przez pole z tekstem.
    key(&mut app, id, Named::Escape, true);
    assert_eq!((shown(&app), app.dialog_host()), (Some(MainDialog::AdifImport), id));
    finish(app, path);
}

/// „New QSO na drugim monitorze”, dosuwanie do ekranu i wysokość większa niż ekran.
#[tokio::test]
async fn polozenie_i_ograniczenie_do_ekranu() {
    let (mut app, path) = multi().await;
    let size = Size::new(460.0, 300.0);
    assert_eq!(app.dialog_position(size), Some(Point::new(310.0, 120.0)), "nad New QSO");
    app.main_pos = Some(Point::new(100.0, 1000.0));
    assert_eq!(app.dialog_position(size).unwrap().y, 1080.0 - 300.0 - 32.0);
    for other in [Point::new(2000.0, 900.0), Point::new(-1500.0, 100.0)] {
        app.main_pos = Some(other);
        assert_eq!(app.dialog_position(size), Some(Point::new(other.x + 210.0, other.y)), "drugi monitor");
    }
    open(&mut app, MainDialog::LogInfo).await;
    send(&mut app, Message::DialogMeasured(MainDialog::LogInfo, Size::new(460.0, 5000.0)));
    assert_eq!(app.dialog_size(MainDialog::LogInfo).height, 980.0);
    finish(app, path);
}

/// Przycisk zamknięcia w pasku tytułu dla każdego okna dialogowego i dla trwających operacji.
#[tokio::test]
async fn zamykanie_z_paska_tytulu() {
    let (mut app, path) = multi().await;
    let close = |app: &mut App| {
        let id = app.dialog_host();
        assert_ne!(id, app.main_id);
        window_event(app, id, window::Event::CloseRequested);
    };
    for kind in MainDialog::ALL.into_iter().filter(|kind| *kind != MainDialog::Operator) {
        open(&mut app, kind).await;
        assert_eq!(shown(&app), Some(kind));
        close(&mut app);
        assert!(app.dialog_window.is_none() && !app.main_dialog_open(kind), "{kind:?}");
    }
    assert_eq!(app.settings.work_mode, WorkMode::Standard, "anulowany wybór zawodów");

    read_file(&mut app);
    let adif = Arc::new(adif::parse(b"<CALL:6>DL9ABC<EOR>").unwrap());
    log(&mut app).adif_import.as_mut().unwrap().stage = ImportStage::Running { adif, progress: Default::default() };
    close(&mut app);
    assert!(matches!(log(&mut app).adif_import.as_ref().unwrap().stage, ImportStage::Running { .. }) && app.dialog_window.is_some());
    log(&mut app).adif_import = None;
    open(&mut app, MainDialog::AdifExport).await;
    log(&mut app).adif_export.as_mut().unwrap().running = Some((1, Default::default()));
    close(&mut app);
    assert_eq!(shown(&app), Some(MainDialog::AdifExport));
    log(&mut app).adif_export = None;
    open(&mut app, MainDialog::SotaExport).await;
    log(&mut app).sota_export.as_mut().unwrap().running = true;
    close(&mut app);
    assert_eq!(shown(&app), Some(MainDialog::SotaExport));
    log(&mut app).sota_export = None;

    // Operator: bez multi-op i z multi-op.
    open(&mut app, MainDialog::Operator).await;
    close(&mut app);
    assert!(app.operator_dialog_open() && !app.core.operator_choice_pending());
    send(&mut app, Message::OpChoose(None));
    until(&mut app, |app| !app.operator_dialog_open()).await;
    send(&mut app, Message::MultiOp(true));
    until(&mut app, App::operator_dialog_open).await;
    close(&mut app);
    assert!(app.operator_dialog_open() && !app.core.operator_choice_pending());
    finish(app, path);
}

/// „Pisanie w zablokowanym New QSO” i „Zasłonięte okno dialogowe” na prawdziwym widoku.
#[tokio::test]
async fn zablokowane_new_qso() {
    let (mut app, path) = multi().await;
    let main = app.main_id;
    send(&mut app, Message::Entry(EntryField::Call, "DL1ABC".into()));
    let letter = {
        let Event::Keyboard(keyboard::Event::KeyPressed { physical_key, location, .. }) = operator_key(Named::Enter, NONE) else { unreachable!() };
        let key = keyboard::Key::Character("x".into());
        Event::Keyboard(keyboard::Event::KeyPressed { modified_key: key.clone(), key, physical_key, location, modifiers: NONE, text: Some("x".into()), repeat: false })
    };
    let keys = [letter, operator_key(Named::Enter, NONE), operator_key(Named::Escape, NONE)];
    let typed = events(&app, main, MAIN, Some(CALL_ID), Point::ORIGIN, &keys).await;
    assert!(typed.iter().any(|m| matches!(m, Message::Entry(EntryField::Call, _))), "bez okna dialogowego: {typed:?}");

    open(&mut app, MainDialog::LogInfo).await;
    let typed = events(&app, main, MAIN, Some(CALL_ID), Point::ORIGIN, &keys).await;
    assert!(typed.is_empty(), "{typed:?}");
    let rows = log(&mut app).rows.len();
    app.entry_active = true;
    for captured in [false, true] {
        for named in [Named::Enter, Named::Escape, Named::F1, Named::Tab] {
            key(&mut app, main, named, captured);
        }
    }
    let state = app.core.log.as_ref().unwrap();
    assert_eq!((state.entry.call.as_str(), state.rows.len()), ("DL1ABC", rows));
    assert!(app.main_dialog_open(MainDialog::LogInfo));

    let found = click_all(&app, main, MAIN).await;
    assert!(!found.is_empty() && found.iter().all(|(_, m)| matches!(m, Message::RaiseDialog)), "{found:?}");
    let _task = app.handle(Message::RaiseDialog);
    assert_eq!(app.main_dialog_focus().units(), 1);

    // Esc w innym oknie nie zamyka okna dialogowego, a zamknięcie New QSO nadal kończy program.
    let other = app.table_window(QsoTable::Log);
    key(&mut app, other, Named::Escape, false);
    assert!(app.main_dialog_open(MainDialog::LogInfo) && !app.contest_keys(other));
    let quit = app.handle(Message::Event(main, Event::Window(window::Event::CloseRequested), false));
    assert!(quit.units() > 0);
    finish(app, path);
}

/// „Powrót do New QSO po oknie dialogowym”.
#[tokio::test]
async fn powrot_do_new_qso() {
    // Zamknięcie okna, cofnięcie minimalizacji i fokus New QSO, a po Operatorze kursor w znaku.
    let (mut app, path) = multi().await;
    for (kind, focused, units) in [(MainDialog::LogInfo, true, 3), (MainDialog::LogInfo, false, 1), (MainDialog::Operator, true, 4)] {
        open(&mut app, kind).await;
        let id = app.dialog_host();
        app.focused = Some(if focused { id } else { app.table_window(QsoTable::Log) });
        if kind == MainDialog::Operator {
            let _task = app.handle(Message::OpChoose(None));
            for _ in 0..250 {
                app.core.poll(&mut Effects::default());
                if !app.operator_dialog_open() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        } else {
            log(&mut app).show_info = false;
        }
        assert_eq!(app.sync_dialog_window().units(), units, "{kind:?}, {focused}");
        assert_eq!(app.focused.is_none(), focused);
    }
    finish(app, path);
}

/// Klawisze okna Operator działają w jego oknie, a nie w New QSO ani w Logu.
#[tokio::test]
async fn klawisze_operatora_w_osobnym_oknie() {
    let (mut app, path) = multi().await;
    open(&mut app, MainDialog::Operator).await;
    log(&mut app).operators = vec!["SP9DEF".into()];
    let down = || operator_key(Named::ArrowDown, keyboard::Modifiers::COMMAND);
    for id in [app.main_id, app.table_window(QsoTable::Log)] {
        send(&mut app, Message::Event(id, down(), false));
        key(&mut app, id, Named::Enter, false);
        key(&mut app, id, Named::Escape, false);
        assert!(app.operator_dialog_open() && !app.core.operator_choice_pending() && log(&mut app).highlighted_operator.is_none());
    }
    let id = app.dialog_host();
    send(&mut app, Message::Event(id, down(), false));
    assert!(log(&mut app).highlighted_operator.is_some());
    key(&mut app, id, Named::Enter, false);
    until(&mut app, |app| !app.operator_dialog_open()).await;
    // Esc bez multi-op wybiera brak operatora.
    open(&mut app, MainDialog::Operator).await;
    let id = app.dialog_host();
    key(&mut app, id, Named::Escape, true);
    until(&mut app, |app| !app.operator_dialog_open()).await;
    assert_eq!(log(&mut app).session.operator(), None);
    finish(app, path);
}

/// „Niskie okno główne” w trybie jednookienkowym: przycisk jest osiągalny po przewinięciu.
#[tokio::test]
async fn przewijanie_w_niskim_oknie_glownym() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    read_file(&mut app);
    let start = |m: &Message| matches!(m, Message::AdifImportStart);
    let click = [mouse::Event::ButtonPressed(mouse::Button::Left), mouse::Event::ButtonReleased(mouse::Button::Left)].map(Event::Mouse);
    let wheel = Event::Mouse(mouse::Event::WheelScrolled { delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -1000.0 } });
    let scrolled = [wheel, click[0].clone(), click[1].clone()];
    let size = Size::new(880.0, 200.0);
    app.main_size = size;
    // Bez paska przewijania, którego kliknięcie przewija kartę.
    let points = || grid(size).filter(|p| p.x < 660.0);
    assert!(!clicks(&app, app.main_id, size, mouse::Button::Left, points()).await.iter().any(|(_, m)| start(m)), "przed przewinięciem");
    let mut found = false;
    for at in points().filter(|p| p.y > 100.0 && p.x > 440.0) {
        found |= events(&app, app.main_id, size, None, at, &scrolled).await.iter().any(start);
    }
    assert!(found, "po przewinięciu");
    finish(app, path);
}
