//! Zmiana szerokości kolumn (resize-qso-table-columns): zdarzenia myszy na prawdziwym widoku,
//! ze stanem widżetów zachowanym między zdarzeniami jak w działającym programie.

use iced::advanced::layout::Limits;
use iced::advanced::renderer::Headless;
use iced::advanced::{Layout, Shell, clipboard, widget::Tree};
use iced::{Point, Rectangle, mouse};

use super::column_menu_tests::{boot, send, sort};
use super::integration::{app_in_test_contest_with, finish, until};
use super::*;
use crate::listview::Sort;
use crate::table::font_width;

const WIDE: Size = Size::new(2400.0, 600.0);
const NARROW: Size = Size::new(900.0, 600.0);
const LEFT: mouse::Button = mouse::Button::Left;

struct Ui {
    table: QsoTable,
    size: Size,
    tree: Tree,
    renderer: iced::Renderer,
    /// Środek nagłówka tabeli.
    y: f32,
    scrolled: bool,
}

impl Ui {
    async fn new(app: &mut App, table: QsoTable, size: Size) -> Self {
        let renderer = <iced::Renderer as Headless>::new(iced::Font::default(), 13.into(), Some("tiny-skia")).await.unwrap();
        let mut ui = Self { table, size, tree: Tree::empty(), renderer, y: 0.0, scrolled: false };
        let found: Vec<f32> = (0..size.height as usize)
            .step_by(2)
            .map(|y| y as f32)
            .filter(|&y| {
                let press = mouse::Event::ButtonPressed(mouse::Button::Right);
                ui.messages(app, press, Point::new(40.0, y)).iter().any(|m| matches!(m, Message::ColumnMenu(_)))
            })
            .collect();
        ui.y = found[found.len() / 2];
        ui
    }

    /// Komunikaty z jednego zdarzenia, bez ich wykonania.
    fn messages(&mut self, app: &App, event: mouse::Event, at: Point) -> Vec<Message> {
        let mut view = app.view(app.table_window(self.table));
        self.tree.diff(&view);
        let node = view.as_widget_mut().layout(&mut self.tree, &self.renderer, &Limits::new(Size::ZERO, self.size));
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        let (cursor, bounds) = (mouse::Cursor::Available(at), Rectangle::with_size(self.size));
        view.as_widget_mut().update(&mut self.tree, &Event::Mouse(event), Layout::new(&node), cursor, &self.renderer, &mut clipboard::Null, &mut shell, &bounds);
        messages
    }

    fn event(&mut self, app: &mut App, event: mouse::Event, at: Point) {
        for message in self.messages(app, event, at) {
            send(app, message);
        }
    }

    fn move_to(&mut self, app: &mut App, at: Point) {
        self.event(app, mouse::Event::CursorMoved { position: at }, at);
    }

    fn press(&mut self, app: &mut App, x: f32) {
        let at = Point::new(x, self.y);
        self.move_to(app, at);
        self.event(app, mouse::Event::ButtonPressed(LEFT), at);
    }

    fn release(&mut self, app: &mut App, at: Point) {
        self.event(app, mouse::Event::ButtonReleased(LEFT), at);
    }

    fn drag(&mut self, app: &mut App, from: f32, by: f32) {
        self.press(app, from);
        let to = Point::new(from + by, self.y);
        self.move_to(app, Point::new(from + by / 2.0, self.y));
        self.move_to(app, to);
        self.release(app, to);
    }

    fn click(&mut self, app: &mut App, x: f32) {
        self.press(app, x);
        self.release(app, Point::new(x, self.y));
    }

    /// Przewija tabelę w poziomie do końca.
    fn scroll_to_end(&mut self, app: &App) {
        let delta = mouse::ScrollDelta::Pixels { x: -5000.0, y: 0.0 };
        let at = Point::new(400.0, self.y);
        self.messages(app, mouse::Event::WheelScrolled { delta }, at);
        // iced łączy przewijanie w serię; ruch myszy ją kończy.
        self.messages(app, mouse::Event::CursorMoved { position: at }, at);
        self.scrolled = true;
    }

    /// Położenia widocznych krawędzi: środki stref z kursorem zmiany szerokości. W trakcie
    /// przeciągania ten kursor jest wszędzie, więc mierzymy na nowym drzewie widżetów.
    fn edges(&mut self, app: &App) -> Vec<f32> {
        if app.column_drag.is_none() {
            return self.measure(app);
        }
        let dragged = std::mem::replace(&mut self.tree, Tree::empty());
        if self.scrolled {
            self.scroll_to_end(app);
        }
        let edges = self.measure(app);
        self.tree = dragged;
        edges
    }

    fn measure(&mut self, app: &App) -> Vec<f32> {
        let mut view = app.view(app.table_window(self.table));
        self.tree.diff(&view);
        let node = view.as_widget_mut().layout(&mut self.tree, &self.renderer, &Limits::new(Size::ZERO, self.size));
        let bounds = Rectangle::with_size(self.size);
        let over = |x: usize| {
            let cursor = mouse::Cursor::Available(Point::new(x as f32, self.y));
            view.as_widget().mouse_interaction(&self.tree, Layout::new(&node), cursor, &bounds, &self.renderer) == mouse::Interaction::ResizingColumn
        };
        let (mut edges, mut start) = (Vec::new(), None);
        for x in 0..=self.size.width as usize {
            match (over(x), start) {
                (true, None) => start = Some(x),
                (false, Some(s)) => {
                    edges.push((s + x - 1) as f32 / 2.0);
                    start = None;
                }
                _ => {}
            }
        }
        edges
    }
}

fn width(app: &App, table: QsoTable, column: Column) -> Option<f32> {
    app.settings.column_width(table, column)
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1.0
}

/// „Poszerzenie kolumny”, „Przeciągnięcie bez sortowania” i „Przeciągnięcie poza lewą krawędź
/// kolumny” w tabeli przewijanej w poziomie, w obu trybach okien.
#[tokio::test]
async fn poszerzenie_kolumny() {
    for mode in [WindowMode::Multi, WindowMode::Single] {
        let (mut app, path, _) = boot(mode).await;
        let mut ui = Ui::new(&mut app, QsoTable::Log, NARROW).await;
        let before = ui.edges(&app);
        assert!(close(before[1] - before[0], font_width(90.0)), "{mode:?}: {before:?}");
        ui.drag(&mut app, before[1], 60.0);
        let after = ui.edges(&app);
        assert_eq!(width(&app, QsoTable::Log, Column::Call), Some(font_width(90.0) + 60.0));
        assert_eq!(width(&app, QsoTable::Last, Column::Call), None);
        assert!(close(after[0], before[0]) && close(after[1], before[1] + 60.0) && close(after[2], before[2] + 60.0), "{before:?} {after:?}");
        assert_eq!(sort(&app), Sort::default(), "bez sortowania");

        ui.drag(&mut app, after[1], -400.0);
        assert_eq!(width(&app, QsoTable::Log, Column::Call), Some(40.0));
        let narrow = ui.edges(&app);
        assert!(close(narrow[1] - narrow[0], 40.0), "krawędź nadal do chwycenia: {narrow:?}");
        drop(app);
        let _ = std::fs::remove_file(&path);
    }
}

/// „Przeciąganie w szerokim oknie”, „Kursor poza nagłówkiem” i „Poszerzenie okna z ręczną
/// szerokością”; ustawienia zmienia dopiero puszczenie przycisku.
#[tokio::test]
async fn przeciaganie_w_szerokim_oknie() {
    let (mut app, path, _) = boot(WindowMode::Multi).await;
    let mut ui = Ui::new(&mut app, QsoTable::Log, WIDE).await;
    let before = ui.edges(&app);
    assert_eq!(before.len(), 14);
    let settings = app.settings.clone();
    ui.press(&mut app, before[3]);
    for by in [30.0, 80.0, 140.0] {
        ui.move_to(&mut app, Point::new(before[3] + by, ui.y));
        let now = ui.edges(&app);
        assert!(close(now[3], before[3] + by), "krawędź pod kursorem: {now:?}");
        assert!(now[..3].iter().zip(&before).all(|(a, b)| close(*a, *b)), "lewa strona stoi: {now:?}");
        assert!(now[5] - now[4] < before[5] - before[4], "prawa się zwęża");
        // Strefa ostatniej krawędzi kończy się z tabelą.
        assert!((now[13] - before[13]).abs() <= 2.0, "tabela nadal wypełnia okno");
        assert_eq!(app.settings, settings, "ustawienia bez zmian w trakcie");
    }
    // Kursor nad wierszami i dalej w prawo.
    let below = Point::new(before[3] + 200.0, ui.y + 60.0);
    ui.move_to(&mut app, below);
    ui.release(&mut app, below);
    let band = width(&app, QsoTable::Log, Column::Band).unwrap();
    assert!((band - (before[3] - before[2] + 200.0)).abs() <= 2.0, "{band}");
    assert!(app.core.log.as_ref().unwrap().selected.is_none() && app.column_drag.is_none());
    ui.move_to(&mut app, Point::new(300.0, ui.y));
    assert_eq!(width(&app, QsoTable::Log, Column::Band), Some(band), "ruch po puszczeniu nic nie zmienia");

    let edges = ui.edges(&app);
    ui.size.width += 200.0;
    let wider = ui.edges(&app);
    assert!(close(wider[3] - wider[2], band) && close(edges[3] - edges[2], band));
    assert!(wider[1] - wider[0] > edges[1] - edges[0] && (wider[13] - edges[13] - 200.0).abs() <= 2.0);
    drop(app);
    let _ = std::fs::remove_file(&path);
}

/// „Kliknięcie krawędzi”, „Dwuklik na krawędzi”, dwa kliki na różnych krawędziach, sortowanie
/// poza krawędzią i „Prawy przycisk na krawędzi”.
#[tokio::test]
async fn klikniecia_krawedzi() {
    let (mut app, path, _) = boot(WindowMode::Multi).await;
    let mut ui = Ui::new(&mut app, QsoTable::Log, NARROW).await;
    let edges = ui.edges(&app);
    ui.click(&mut app, edges[1]);
    assert!(app.settings.has_default_columns(QsoTable::Log) && sort(&app) == Sort::default());
    // Drżenie ręki poniżej progu to nadal kliknięcie.
    ui.drag(&mut app, edges[3], 2.0);
    assert!(app.settings.has_default_columns(QsoTable::Log));

    for column in [Column::Time, Column::Call] {
        app.settings.set_column_width(QsoTable::Log, column, Some(120.0));
    }
    let edges = ui.edges(&app);
    ui.click(&mut app, edges[0]);
    ui.click(&mut app, edges[1]);
    assert_eq!((width(&app, QsoTable::Log, Column::Time), width(&app, QsoTable::Log, Column::Call)), (Some(120.0), Some(120.0)));
    ui.click(&mut app, edges[1]);
    assert_eq!((width(&app, QsoTable::Log, Column::Time), width(&app, QsoTable::Log, Column::Call)), (Some(120.0), None));
    assert_eq!(sort(&app), Sort::default());

    let edges = ui.edges(&app);
    ui.click(&mut app, edges[0] + 12.0);
    assert_eq!(sort(&app), Sort { column: Column::Call, ascending: true });
    let at = Point::new(edges[0], ui.y);
    let menu = ui.messages(&app, mouse::Event::ButtonPressed(mouse::Button::Right), at);
    assert!(matches!(menu[..], [Message::ColumnMenu(Some(m))] if m.table == QsoTable::Log && m.at == at), "{menu:?}");
    drop(app);
    let _ = std::fs::remove_file(&path);
}

/// Tabela przewinięta w poziomie do końca: krawędź zostaje pod kursorem także przy zwężaniu.
#[tokio::test]
async fn przewinieta_tabela() {
    let (mut app, path, _) = boot(WindowMode::Multi).await;
    let mut ui = Ui::new(&mut app, QsoTable::Log, NARROW).await;
    ui.scroll_to_end(&app);
    let edges = ui.edges(&app);
    let (n, last) = (edges.len(), *edges.last().unwrap());
    assert!(last > NARROW.width - 20.0, "{edges:?}");
    // Przedostatnia krawędź to lokator stacji (podstawowo 90 px).
    assert!(close(edges[n - 2] - edges[n - 3], font_width(90.0)), "{edges:?}");
    ui.press(&mut app, edges[n - 2]);
    let to = Point::new(edges[n - 2] - 30.0, ui.y);
    ui.move_to(&mut app, to);
    let now = ui.edges(&app);
    assert!(now.iter().any(|e| close(*e, to.x)), "pod kursorem: {now:?}");
    assert!(close(now[n - 3], edges[n - 3]), "lewa strona stoi: {now:?}");
    ui.release(&mut app, to);
    assert_eq!(width(&app, QsoTable::Log, app_column("my_grid")), Some(font_width(90.0) - 30.0));
    drop(app);
    let _ = std::fs::remove_file(&path);
}

fn app_column(name: &str) -> Column {
    Column::ALL.into_iter().find(|c| c.name() == name).unwrap()
}

/// „Last QSO bez znaku” i „Wszystkie kolumny ustawione ręcznie”.
#[tokio::test]
async fn last_qso() {
    let (mut app, path, _) = boot(WindowMode::Multi).await;
    let mut ui = Ui::new(&mut app, QsoTable::Last, WIDE).await;
    let edges = ui.edges(&app);
    ui.drag(&mut app, edges[1], 50.0);
    assert!(width(&app, QsoTable::Last, Column::Call).is_some() && app.settings.has_default_columns(QsoTable::Log));

    for column in app.settings.visible_columns(QsoTable::Last, false) {
        app.settings.set_column_width(QsoTable::Last, column, Some(100.0));
    }
    send(&mut app, Message::Entry(EntryField::Call, "DL1ABC".into()));
    let edges = ui.edges(&app);
    assert!(edges.len() == 6 && edges.windows(2).all(|e| close(e[1] - e[0], 100.0)), "{edges:?}");
    // Wiersz sięga prawej krawędzi okna, za ostatnią kolumnę.
    let at = Point::new(WIDE.width - 40.0, ui.y + 30.0);
    let row = ui.messages(&app, mouse::Event::ButtonPressed(LEFT), at);
    assert!(matches!(row[..], [Message::RowClick(_)]), "{row:?}");
    drop(app);
    let _ = std::fs::remove_file(&path);
}

/// Przerwane przeciąganie nie zapisuje szerokości, a dalszy ruch go nie wznawia.
#[tokio::test]
async fn przerwane_przeciaganie() {
    for case in ["okno", "tryb okien", "log"] {
        let (mut app, path, _) = boot(WindowMode::Multi).await;
        let mut ui = Ui::new(&mut app, QsoTable::Log, NARROW).await;
        let edges = ui.edges(&app);
        ui.press(&mut app, edges[1]);
        ui.move_to(&mut app, Point::new(edges[1] + 50.0, ui.y));
        assert!(app.column_drag.is_some());
        match case {
            "okno" => send(&mut app, Message::Cmd(Command::ToggleWindow(WindowKind::Log))),
            "tryb okien" => send(&mut app, Message::Cmd(Command::ToggleMode)),
            _ => {
                let _task = app.run(Command::CloseLog);
                until(&mut app, |app| app.core.log.is_none()).await;
            }
        }
        assert_eq!(app.column_drag, None, "{case}");
        send(&mut app, Message::ColumnDragEnd);
        assert!(app.settings.has_default_columns(QsoTable::Log), "{case}");
        drop(app);
        let _ = std::fs::remove_file(&path);
    }
}

/// Zmiana trybu Contest w trakcie przeciągania i „Wymiana w trybie Contest”.
#[tokio::test]
async fn tryb_contest() {
    let (mut app, path, catalog) = app_in_test_contest_with("test-serial-zone", &[]).await;
    let session = crate::settings::ContestSession {
        contest: "test-serial-zone".into(),
        profile: app.active_contest.as_ref().unwrap().profile,
        previous_profile: None,
    };
    app.ws.open(WindowKind::Log);
    let _task = app.after_update();
    app.settings.set_column_width(QsoTable::Log, Column::Srx, Some(60.0));
    let mut ui = Ui::new(&mut app, QsoTable::Log, WIDE).await;
    let edges = ui.edges(&app);
    ui.press(&mut app, edges[1]);
    ui.move_to(&mut app, Point::new(edges[1] + 50.0, ui.y));
    assert!(app.column_drag.as_ref().is_some_and(|d| d.contest));
    app.toggle_contest();
    let _task = app.after_update();
    assert_eq!(app.column_drag, None);
    ui.move_to(&mut app, Point::new(edges[1] + 80.0, ui.y));
    ui.release(&mut app, Point::new(edges[1] + 80.0, ui.y));
    assert_eq!((app.column_drag.clone(), width(&app, QsoTable::Log, Column::Call)), (None, None), "ruch nie wznawia przeciągania");
    until(&mut app, |app| app.core.pending_count() == 0).await;
    app.settings.work_mode = WorkMode::Contest;
    app.core.send(Request::SetActiveProfile { id: session.profile }, Kind::ContestProfileSelected);
    app.contest_pending = Some((app.core.log.as_ref().unwrap().info.log_id, session));
    until(&mut app, |app| app.active_contest.is_some()).await;
    // Ramka Log to tylko część okna głównego; wszystkie kolumny muszą być widoczne.
    ui.size.width = 5000.0;
    let edges = ui.edges(&app);
    assert_eq!(edges.len(), 18);
    assert!(close(edges[15] - edges[14], 60.0), "numer odebrany: {edges:?}");
    finish(app, path, catalog);
}

/// Okno Łączności dyplomu ma własne szerokości (add-award-contacts-window 2.3).
#[tokio::test]
async fn szerokosci_w_lacznosciach_dyplomu() {
    use crate::awards::{ClosedAward, Key};
    use crate::listview::Subject;
    let (mut app, path, _) = boot(WindowMode::Single).await;
    send(&mut app, Message::AwardContacts(Subject::Closed(ClosedAward::Dxcc, Key::Num(230)), None));
    let mut ui = Ui::new(&mut app, QsoTable::Award, WIDE).await;
    let before = ui.edges(&app);
    ui.drag(&mut app, before[1], 100.0);
    let call = width(&app, QsoTable::Award, Column::Call).unwrap();
    assert!((call - (before[1] - before[0] + 100.0)).abs() <= 2.0, "{call}");
    assert_eq!(width(&app, QsoTable::Log, Column::Call), None);
    let first = ui.edges(&app)[0];
    ui.press(&mut app, first);
    ui.move_to(&mut app, Point::new(first + 50.0, ui.y));
    assert!(app.column_drag.is_some());
    send(&mut app, Message::Close(WindowKind::AwardContacts));
    assert!(app.column_drag.is_none() && width(&app, QsoTable::Award, Column::Time).is_none(), "przerwane przeciąganie");
    drop(app);
    let _ = std::fs::remove_file(&path);
}
