//! Stały rozmiar okna głównego przy zmianie ramek (keep-main-window-size): minimum okna podawane
//! systemowi i granice ramek po kolejnych wiadomościach programu.

use std::path::PathBuf;

use super::column_menu_tests::{boot, send};
use super::*;
use crate::dock::{Axis, Node};
use WindowKind::{Cluster, LastQso, Log, Map, NewQso};

/// Najmniejsza ramka Mapy.
const MAP: Size = Size::new(314.0, 194.0);

fn split(axis: Axis, ratio: f32, a: Node, b: Node) -> Node {
    Node::Split { axis, ratio, a: Box::new(a), b: Box::new(b) }
}

fn row(ratio: f32, a: Node, b: Node) -> Node {
    split(Axis::Vertical, ratio, a, b)
}

fn pane(kind: WindowKind) -> Node {
    Node::Pane(kind)
}

/// Rozmiar okna i obszaru ramek, tak jak zgłaszają je system i widok.
fn resize(app: &mut App, size: Size) {
    let id = app.main_id;
    send(app, Message::Event(id, Event::Window(window::Event::Resized(size)), false));
    let menu = if app.menu_bar { app.menu_bar_h } else { 0.0 };
    let grid = Size::new(size.width - 2.0 * FRAMES_PAD, size.height - 2.0 * FRAMES_PAD - menu - app.status_bar_h);
    send(app, Message::GridSize(grid));
    check_min(app);
}

/// Żadne minimum nie przekracza rozmiaru okna.
fn check_min(app: &App) {
    let (min, size) = (app.main_min, app.main_size);
    assert!(min.width <= size.width && min.height <= size.height, "minimum {min:?} okna {size:?}");
}

/// Program w trybie jednookienkowym z ramkami `root` w oknie `size`.
async fn app_with(root: Node, size: Size) -> (App, PathBuf) {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    send(&mut app, Message::Settled);
    layout(&mut app, root);
    resize(&mut app, size);
    (app, path)
}

fn layout(app: &mut App, root: Node) {
    let wanted = crate::dock::Dock { root: Some(root), ..Default::default() };
    for kind in WindowKind::MENU.into_iter().filter(|k| k.is_frame()) {
        if wanted.contains(kind) { app.ws.open(kind) } else { app.ws.close(kind) }
    }
    *app.ws.dock_mut() = wanted;
    app.panes = None;
    app.grid_size = None;
    let _task = app.after_update();
}

fn frames(app: &App) -> BTreeMap<WindowKind, Size> {
    let state = app.panes.as_ref().unwrap();
    let regions = state.layout().pane_regions(FRAME_SPACING, FRAME_MIN, app.grid_size.unwrap());
    regions.into_iter().map(|(p, r)| (*state.get(p).unwrap(), r.size())).collect()
}

fn drop_frame(app: &mut App, kind: WindowKind, target: WindowKind, edge: pane_grid::Edge) {
    let find = |kind| *app.panes.as_ref().unwrap().iter().find(|(_, k)| **k == kind).unwrap().0;
    let target = pane_grid::Target::Pane(find(target), pane_grid::Region::Edge(edge));
    let pane = find(kind);
    send(app, Message::PaneDrag(pane_grid::DragEvent::Dropped { pane, target }));
    check_min(app);
}

fn done(app: App, path: PathBuf) {
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Upuszczenie ramki obok Mapy” i „Miejsce kosztem sąsiada”, także w oknie o ułamkowym rozmiarze.
#[tokio::test]
async fn upuszczenie_ramki_obok_mapy() {
    for size in [Size::new(1000.0, 700.0), Size::new(1000.6, 700.4)] {
        let left = split(Axis::Horizontal, 0.5, pane(NewQso), pane(Log));
        let (mut app, path) = app_with(row(0.5, left, pane(Map)), size).await;
        drop_frame(&mut app, Log, Map, pane_grid::Edge::Left);
        assert_eq!(app.main_size, size);
        assert_eq!(app.ws.dock().panes(), [NewQso, Log, Map]);
        let frames = frames(&app);
        assert!(frames[&Map].width >= MAP.width && frames[&Map].height >= MAP.height, "{frames:?}");
        assert!(frames.values().all(|f| f.width >= FRAME_MIN), "{frames:?}");
        // Układ w ustawieniach jest taki sam jak na ekranie.
        let mut shown = app.ws.dock().clone();
        shown.set_from_grid(app.panes.as_ref().unwrap());
        assert_eq!(&shown, app.ws.dock());
        done(app, path);
    }
}

#[tokio::test]
async fn upuszczenie_przy_wystarczajacym_miejscu() {
    let left = split(Axis::Horizontal, 0.4, pane(NewQso), pane(Log));
    let (mut app, path) = app_with(row(0.3, left, pane(Map)), Size::new(1400.0, 900.0)).await;
    drop_frame(&mut app, Log, Map, pane_grid::Edge::Left);
    assert_eq!(app.ws.dock().root, Some(row(0.3, pane(NewQso), row(0.5, pane(Log), pane(Map)))));
    done(app, path);
}

/// „Brak miejsca” i „Zmniejszanie okna z małą Mapą”.
#[tokio::test]
async fn brak_miejsca_na_mape() {
    let right = split(Axis::Horizontal, 0.5, pane(Log), pane(Cluster));
    let size = Size::new(520.0, 500.0);
    let (mut app, path) = app_with(row(0.3, pane(NewQso), row(0.6, pane(Map), right)), size).await;
    drop_frame(&mut app, Cluster, Map, pane_grid::Edge::Left);
    assert_eq!(app.ws.dock().panes(), [NewQso, Cluster, Map, Log]);
    let map = frames(&app)[&Map].width;
    assert!((FRAME_MIN..MAP.width).contains(&map), "{map}");
    assert_eq!(app.main_min.width, size.width, "okno nie mniejsze niż przy upuszczeniu");
    done(app, path);
}

/// „Otwarcie Mapy w ciasnym układzie”, a potem jej zamknięcie.
#[tokio::test]
async fn otwarcie_i_zamkniecie_mapy() {
    let size = Size::new(700.0, 400.0);
    let root = row(0.5, pane(NewQso), split(Axis::Horizontal, 0.5, pane(Log), pane(LastQso)));
    let (mut app, path) = app_with(root, size).await;
    assert_eq!(app.main_min, MAIN_MIN);
    send(&mut app, Message::Cmd(Command::ToggleWindow(Map)));
    check_min(&app);
    assert_eq!(app.main_size, size);
    assert!(frames(&app).contains_key(&Map));
    assert!(frames(&app)[&Map].width >= MAP.width, "{:?}", frames(&app));
    send(&mut app, Message::Cmd(Command::ToggleWindow(Map)));
    assert_eq!(app.main_min, MAIN_MIN);
    done(app, path);
}

/// Zamknięcie innej ramki też daje Mapie brakujące miejsce.
#[tokio::test]
async fn zamkniecie_innej_ramki() {
    let (mut app, path) = app_with(row(0.5, pane(NewQso), row(0.5, pane(Log), pane(Map))), Size::new(520.0, 400.0)).await;
    assert!(frames(&app)[&Map].width < MAP.width);
    send(&mut app, Message::Close(Log));
    check_min(&app);
    assert!(frames(&app)[&Map].width >= MAP.width, "{:?}", frames(&app));
    done(app, path);
}

/// „Zmniejszanie okna głównego”: minimum mieści Mapę i nie zmienia się w trakcie przeciągania
/// krawędzi, a sama zmiana rozmiaru okna nie przesuwa granic.
#[tokio::test]
async fn zmiana_rozmiaru_okna() {
    let (mut app, path) = app_with(row(0.5, pane(Log), pane(Map)), Size::new(1400.0, 900.0)).await;
    let (min, dock) = (app.main_min, app.ws.dock().clone());
    assert!(min.width >= 2.0 * MAP.width && min.width < 1400.0, "{min:?}");
    for width in [1200.0, 900.5, min.width, 1000.0] {
        resize(&mut app, Size::new(width, 900.0));
        assert_eq!((app.main_min, app.ws.dock()), (min, &dock), "{width}");
        assert!(frames(&app)[&Map].width >= MAP.width);
    }
    done(app, path);
}

/// Dopasowanie czeka na pomiar obszaru ramek i nie używa pomiaru sprzed ukrycia ramek.
#[tokio::test]
async fn nieznany_obszar_ramek() {
    let root = row(0.7, pane(Log), pane(Map));
    let (mut app, path) = app_with(root.clone(), Size::new(1400.0, 900.0)).await;
    layout(&mut app, root.clone());
    assert!(app.fit_pending);
    assert_eq!(app.ws.dock().root, Some(root));
    resize(&mut app, Size::new(700.0, 500.0));
    assert!(!app.fit_pending);
    assert!(frames(&app)[&Map].width >= MAP.width);

    send(&mut app, Message::Cmd(Command::ToggleMode));
    assert_eq!(app.grid_size, None, "tryb wielookienkowy nie ma ramek");
    done(app, path);
}

/// „Zmiana trybu pracy”: na czas przywracania mniejszego okna minimum jest najmniejsze,
/// a granice pasują do nowego rozmiaru, nie do poprzedniego.
#[tokio::test]
async fn zmiana_trybu_pracy() {
    let standard = row(0.5, pane(Log), pane(Map));
    let (mut app, path) = app_with(standard.clone(), Size::new(900.0, 600.0)).await;
    // Zapisany układ Contest: Mapa w oknie 900 × 600 px.
    app.settings.work_mode = WorkMode::Contest;
    let _task = app.after_update();
    send(&mut app, Message::Settled);
    let contest = row(0.7, pane(NewQso), pane(Map));
    layout(&mut app, contest.clone());
    app.ws.set_main_rect(Rect::from_min_size(pos2(10.0, 10.0), vec2(900.0, 600.0)));
    app.settings.work_mode = WorkMode::Standard;
    let _task = app.after_update();
    send(&mut app, Message::Settled);
    // W dużym oknie minimum jest większe niż okno trybu Contest.
    layout(&mut app, row(0.75, pane(Log), pane(Map)));
    resize(&mut app, Size::new(1400.0, 900.0));
    assert!(app.main_min.width > 900.0, "{:?}", app.main_min);

    app.settings.work_mode = WorkMode::Contest;
    let _task = app.after_update();
    assert!(app.settling);
    assert_eq!(app.main_min, MAIN_MIN);
    assert_eq!(app.ws.dock().root, Some(contest), "bez dopasowania do starego rozmiaru");
    resize(&mut app, Size::new(900.0, 600.0));
    assert_eq!(app.main_min, MAIN_MIN);
    send(&mut app, Message::Settled);
    check_min(&app);
    assert!(app.main_min.width > MAIN_MIN.width);
    assert!(frames(&app)[&Map].width >= MAP.width, "{:?}", frames(&app));
    assert_eq!(app.main_size, Size::new(900.0, 600.0));
    done(app, path);
}
