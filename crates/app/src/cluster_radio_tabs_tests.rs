//! Karta Cluster, WSJT-X na karcie Ogólne i pole modelu radia (improve-cluster-and-radio-settings),
//! na prawdziwym widoku okna Ustawień.

use std::path::PathBuf;

use iced::advanced::layout::{Limits, Node};
use iced::advanced::renderer::Headless;
use iced::advanced::{Layout, Shell, clipboard, widget::Tree};
use iced::{Element, Rectangle, Theme, Vector, mouse};

use super::column_menu_tests::{boot, send};
use super::integration::operator_key;
use super::settings_tabs_tests::{click, done, look, open_settings, settings_window};
use super::*;
use crate::hamlib::{Model, filter_models};
use crate::i18n::set_lang;
use crate::rig::RigConnection;
use crate::ui::cluster_view::{SERVER_FIELDS_ID, SERVER_LIST_ID};
use crate::ui::{Pick, RIG_MODEL_W, pick};

const MODES: [WindowMode; 2] = [WindowMode::Single, WindowMode::Multi];
const IC7300: u32 = 3073;

fn no_log() -> App {
    App::boot_with(Settings { window_mode: WindowMode::Multi, internet: false, ..Settings::default().upgraded(Lang::Pl) }, None).0
}

// ---- WSJT-X ---------------------------------------------------------------------------------

/// Pierwsze zdarzenie prawdziwego nasłuchu na porcie z ustawień.
async fn listen(app: &mut App) {
    let event = Box::pin(crate::wsjtx::events(&app.settings.wsjtx.port)).next().await.unwrap();
    send(app, Message::Wsjtx(event));
}

/// „Włączenie na karcie Ogólne” i „Zajęty port na karcie Ogólne”, bez logu i bez internetu.
#[tokio::test]
async fn wsjtx_na_karcie_ogolne() {
    let taken = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let busy = taken.local_addr().unwrap().port();
    let free = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut app = no_log();
    open_settings(&mut app, SettingsTab::General);
    assert!(app.core.log.is_none() && !app.settings.internet);
    let size = settings_window(&app).1;
    let (found, _) = look(&app, size, None, None).await;
    assert!(found.text("WSJT-X").y > found.text(&tr!("settings-internet-note")).y, "ostatnia sekcja");

    send(&mut app, Message::WsjtxPort(busy.to_string()));
    send(&mut app, Message::WsjtxEnabled(true));
    listen(&mut app).await;
    let reason = app.wsjtx.error.clone().expect("zajęty port");
    let (found, _) = look(&app, size, None, None).await;
    found.text(&tr!("settings-wsjtx-failed", port = busy.to_string(), error = reason.as_str()));

    send(&mut app, Message::WsjtxPort(free.to_string()));
    listen(&mut app).await;
    let (found, _) = look(&app, size, None, None).await;
    found.text(&tr!("settings-wsjtx-listening", port = free.to_string()));

    send(&mut app, Message::SettingsTab(SettingsTab::Cluster));
    let (found, _) = look(&app, size, None, None).await;
    assert!(!found.texts.iter().any(|(_, t)| t.contains("WSJT-X")));
}

// ---- Karta Cluster --------------------------------------------------------------------------

fn server(id: u32, name: &str) -> crate::cluster::ClusterServer {
    crate::cluster::ClusterServer { id, name: name.into(), host: format!("dx{id}.example.org"), port: 7300, ..Default::default() }
}

/// „Wejście na kartę”, „Wybór serwera”, „Dodanie serwera na karcie” i „Usunięcie ostatniego serwera”.
#[tokio::test]
async fn serwer_pokazany_na_karcie_cluster() {
    for mode in MODES {
        let (mut app, path, _) = boot(mode).await;
        app.settings.cluster.servers = vec![server(1, "Pierwszy"), server(2, "Drugi"), server(3, "")];
        // Numer serwera, którego nie ma na liście.
        app.cluster_edit = Some(99);
        open_settings(&mut app, SettingsTab::Cluster);
        assert_eq!((app.cluster_edit, app.cluster_port_edit.as_str()), (Some(1), "7300"));

        let target = crate::cluster::ClusterTarget::new(&app.settings.cluster.servers[0], Some("SP9ABC")).unwrap();
        app.clusters.insert(1, crate::cluster::ClusterConn::new(target));
        click(&mut app, "Drugi").await;
        assert_eq!(app.cluster_edit, Some(2));
        assert_eq!(app.clusters.keys().copied().collect::<Vec<_>>(), [1], "wybór nie łączy ani nie rozłącza");
        let (found, _) = look(&app, settings_window(&app).1, None, None).await;
        found.text("Pierwszy");
        // Serwer bez nazwy: sam adres, raz.
        assert_eq!(found.texts.iter().filter(|(_, t)| t == "dx3.example.org:7300").count(), 1);

        click(&mut app, &tr!("settings-cluster-add")).await;
        let added = app.settings.cluster.servers.last().unwrap().id;
        assert_eq!((app.settings.cluster.servers.len(), app.cluster_edit), (4, Some(added)));

        send(&mut app, Message::ClusterEdit(1));
        click(&mut app, &tr!("settings-cluster-remove")).await;
        assert_eq!(app.cluster_edit, Some(2), "sąsiedni");
        for _ in 0..3 {
            click(&mut app, &tr!("settings-cluster-remove")).await;
        }
        assert!(app.settings.cluster.servers.is_empty() && app.cluster_edit.is_none());
        let (found, _) = look(&app, settings_window(&app).1, None, None).await;
        found.text(&tr!("settings-cluster-empty"));
        done(app, path);
    }
}

/// „Wiele serwerów” i polecenia widoczne bez przewijania w domyślnym rozmiarze.
#[tokio::test]
async fn lista_serwerow_przewija_sie_osobno() {
    for mode in MODES {
        let (mut app, path, _) = boot(mode).await;
        app.settings.cluster.servers = (1..=40).map(|n| server(n, &format!("Serwer {n:02}"))).collect();
        open_settings(&mut app, SettingsTab::Cluster);
        let size = settings_window(&app).1;
        for lang in [Lang::En, Lang::Pl] {
            set_lang(lang);
            let (before, _) = look(&app, size, None, None).await;
            let (list, content) = before.scroll(SERVER_LIST_ID);
            let (fields, fields_content) = before.scroll(SERVER_FIELDS_ID);
            assert!(content.height > list.height && list.x + list.width < fields.x);
            assert!(fields_content.height <= fields.height, "{mode:?} {lang:?}");
            let (add, remove) = (before.text(&tr!("settings-cluster-add")), before.text(&tr!("settings-cluster-remove")));
            assert!(add.y + add.height <= list.y && remove.y >= fields.y + fields.height && remove.y + remove.height <= size.height);

            let by = Vector::new(0.0, content.height - list.height);
            let (after, messages) = look(&app, size, Some((SERVER_LIST_ID, by)), Some("Serwer 40")).await;
            assert!(matches!(messages[..], [Message::ClusterEdit(40)]), "{messages:?}");
            assert_eq!(before.scroll(SERVER_FIELDS_ID), after.scroll(SERVER_FIELDS_ID));
            assert_eq!(remove, after.text(&tr!("settings-cluster-remove")));
        }
        done(app, path);
    }
}

// ---- Pole modelu radia ----------------------------------------------------------------------

/// 62 modele: Icom IC-7300, Yaesu FT-991 i 60 innych.
fn models() -> &'static [Model] {
    let model = |number, mfg: &str, name: String| Model { number, mfg: mfg.into(), name };
    let mut list = vec![model(IC7300, "Icom", "IC-7300".into()), model(1035, "Yaesu", "FT-991".into())];
    list.extend((1..=60).map(|n| model(5000 + n, "Test", format!("TX-{n:02}"))));
    list.leak()
}

/// Okno, które między zdarzeniami zachowuje stan widżetów, z listą rozwijaną nad treścią.
pub(super) struct Ui {
    renderer: iced::Renderer,
    tree: Option<Tree>,
    size: Size,
}

/// Lista rozwijana: najgłębszy węzeł szerokości pola.
fn menu_bounds(node: &Node, at: Vector) -> Option<Rectangle> {
    let bounds = node.bounds() + at;
    let inner = node.children().iter().find_map(|n| menu_bounds(n, Vector::new(bounds.x, bounds.y)));
    (bounds.width == RIG_MODEL_W).then_some(bounds).or(inner)
}

impl Ui {
    pub(super) async fn new(size: Size) -> Self {
        let renderer = <iced::Renderer as Headless>::new(crate::table::UI_FONT, 13.into(), Some("tiny-skia")).await.unwrap();
        Self { renderer, tree: None, size }
    }

    /// Wiadomości widoku po zdarzeniu, czy zdarzenie zostało przechwycone i położenie listy przed nim.
    pub(super) fn event<M: Clone>(&mut self, view: Element<'_, M, Theme, iced::Renderer>, event: &Event, at: Option<Point>) -> (Vec<M>, bool, Option<Rectangle>) {
        let mut view = view;
        let tree = self.tree.get_or_insert_with(|| Tree::new(&view));
        tree.diff(&view);
        let node = view.as_widget_mut().layout(tree, &self.renderer, &Limits::new(Size::ZERO, self.size));
        let area = Rectangle::with_size(self.size);
        let cursor = at.map_or(mouse::Cursor::Unavailable, mouse::Cursor::Available);
        let (mut messages, mut captured, mut menu) = (Vec::new(), false, None);
        if let Some(mut overlay) = view.as_widget_mut().overlay(tree, Layout::new(&node), &self.renderer, &area, Vector::ZERO) {
            let node = overlay.as_overlay_mut().layout(&self.renderer, self.size);
            menu = menu_bounds(&node, Vector::ZERO);
            let mut shell = Shell::new(&mut messages);
            overlay.as_overlay_mut().update(event, Layout::new(&node), cursor, &self.renderer, &mut clipboard::Null, &mut shell);
            captured = shell.is_event_captured();
        }
        if !captured {
            let mut shell = Shell::new(&mut messages);
            view.as_widget_mut().update(tree, event, Layout::new(&node), cursor, &self.renderer, &mut clipboard::Null, &mut shell, &area);
            captured = shell.is_event_captured();
        }
        (messages, captured, menu)
    }

    /// Czy po najechaniu na `at` jest warstwa nad widokiem, czyli dymek.
    pub(super) fn hint<M: Clone>(&mut self, view: Element<'_, M, Theme, iced::Renderer>, at: Point) -> bool {
        let mut view = view;
        let tree = self.tree.get_or_insert_with(|| Tree::new(&view));
        tree.diff(&view);
        let node = view.as_widget_mut().layout(tree, &self.renderer, &Limits::new(Size::ZERO, self.size));
        let area = Rectangle::with_size(self.size);
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: at });
        let mut messages = Vec::new();
        view.as_widget_mut().update(tree, &moved, Layout::new(&node), mouse::Cursor::Available(at), &self.renderer, &mut clipboard::Null, &mut Shell::new(&mut messages), &area);
        view.as_widget_mut().overlay(tree, Layout::new(&node), &self.renderer, &area, Vector::ZERO).is_some()
    }

    /// Położenie otwartego dymka, bez zdarzenia.
    pub(super) fn hint_place<M>(&mut self, view: Element<'_, M, Theme, iced::Renderer>) -> Option<Rectangle> {
        let mut view = view;
        let tree = self.tree.get_or_insert_with(|| Tree::new(&view));
        tree.diff(&view);
        let node = view.as_widget_mut().layout(tree, &self.renderer, &Limits::new(Size::ZERO, self.size));
        let area = Rectangle::with_size(self.size);
        let mut overlay = view.as_widget_mut().overlay(tree, Layout::new(&node), &self.renderer, &area, Vector::ZERO)?;
        // Grupy warstw mają rozmiar okna; pierwszy mniejszy węzeł to dymek.
        let mut node = overlay.as_overlay_mut().layout(&self.renderer, self.size);
        while node.size() == self.size {
            node = node.children().first()?.clone();
        }
        Some(node.bounds())
    }

    /// Operacja na widoku z zachowanym stanem widżetów.
    pub(super) fn operate<M>(&mut self, view: Element<'_, M, Theme, iced::Renderer>, operation: &mut dyn iced::advanced::widget::Operation) {
        let mut view = view;
        let tree = self.tree.get_or_insert_with(|| Tree::new(&view));
        tree.diff(&view);
        let node = view.as_widget_mut().layout(tree, &self.renderer, &Limits::new(Size::ZERO, self.size));
        view.as_widget_mut().operate(tree, Layout::new(&node), &self.renderer, operation);
    }

    /// Zdarzenie okna Ustawień: najpierw widżety, potem program, tak jak w działającym oknie.
    fn send(&mut self, app: &mut App, event: Event, at: Option<Point>) -> bool {
        let id = settings_window(app).0;
        let (messages, captured, _) = self.event(app.view(id), &event, at);
        for message in messages {
            send(app, message);
        }
        send(app, Message::Event(id, event, captured));
        captured
    }

    pub(super) fn click(&mut self, app: &mut App, at: Point) {
        self.send(app, Event::Mouse(mouse::Event::CursorMoved { position: at }), Some(at));
        self.send(app, Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)), Some(at));
        self.send(app, Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)), Some(at));
    }

    fn typed(&mut self, app: &mut App, text: &str) {
        for c in text.chars() {
            self.send(app, typed(c), None);
        }
    }

    fn key(&mut self, app: &mut App, key: Named) -> bool {
        self.send(app, operator_key(key, keyboard::Modifiers::empty()), None)
    }

    /// Położenie otwartej listy.
    fn menu(&mut self, app: &App) -> Option<Rectangle> {
        let event = Event::Window(window::Event::RedrawRequested(std::time::Instant::now()));
        self.event(app.view(settings_window(app).0), &event, None).2
    }
}

fn typed(c: char) -> Event {
    let key = keyboard::Key::Character(c.to_string().into());
    Event::Keyboard(keyboard::Event::KeyPressed {
        modified_key: key.clone(),
        key,
        physical_key: keyboard::key::Physical::Unidentified(keyboard::key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
        text: Some(c.to_string().into()),
        repeat: false,
    })
}

/// Karta CAT z połączeniem bezpośrednim, wybranym IC-7300 i listą `models`.
async fn radio_app(mode: WindowMode) -> (App, PathBuf) {
    let (mut app, path, _) = boot(mode).await;
    app.settings.rig.enabled = true;
    app.settings.rig.connection = RigConnection::Direct;
    app.settings.rig.model = Some(IC7300);
    open_settings(&mut app, SettingsTab::Radio);
    app.rig_models = Some(RigModels::new(models()));
    (app, path)
}

/// Środek pola modelu: za jego podpisem.
async fn field(app: &App, size: Size) -> Point {
    let label = look(app, size, None, None).await.0.text(&tr!("settings-rig-model"));
    Point::new(label.x + label.width + 40.0, label.center_y())
}

fn shown(app: &App) -> String {
    app.rig_model_shown().unwrap().to_string()
}

/// „Wybór modelu radia”, „Wybór klawiaturą” i „Cała lista” myszą.
#[tokio::test]
async fn wybor_modelu_radia() {
    for mode in MODES {
        let (mut app, path) = radio_app(mode).await;
        let size = settings_window(&app).1;
        let at = field(&app, size).await;
        let mut ui = Ui::new(size).await;
        app.entry_active = true;
        ui.click(&mut app, at);
        assert!(!app.entry_active);

        // Cała lista jest niższa niż jej zawartość, a kółko nad nią nie dociera do karty.
        let menu = ui.menu(&app).expect("otwarta lista");
        assert!(menu.height < 300.0 && menu.y + menu.height <= size.height, "{menu:?}");
        let wheel = Event::Mouse(mouse::Event::WheelScrolled { delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -10_000.0 } });
        assert!(ui.send(&mut app, wheel, Some(menu.center())), "kółko przewija listę");
        ui.click(&mut app, Point::new(menu.x + 20.0, menu.y + menu.height - 5.0));
        assert_eq!((app.settings.rig.model, shown(&app).as_str()), (Some(5060), "Test TX-60 (5060)"));
        assert!(ui.menu(&app).is_none());

        ui.click(&mut app, at);
        ui.typed(&mut app, "7300");
        assert_eq!(app.rig_model_query, "7300");
        let one = ui.menu(&app).unwrap();
        assert!(one.height < menu.height / 5.0, "jedna pozycja: {one:?}");
        ui.click(&mut app, one.center());
        assert_eq!((app.settings.rig.model, app.rig_model_query.as_str()), (Some(IC7300), ""));
        let saved: Settings = ron::from_str(&ron::to_string(&app.settings).unwrap()).unwrap();
        assert_eq!(saved.rig.model, Some(IC7300));

        // Klawiatura: TX-10, TX-11, TX-12…
        ui.click(&mut app, at);
        ui.typed(&mut app, "tx1");
        ui.key(&mut app, Named::ArrowDown);
        ui.key(&mut app, Named::ArrowDown);
        ui.key(&mut app, Named::Enter);
        assert_eq!(shown(&app), "Test TX-12 (5012)");
        assert!(ui.menu(&app).is_none());
        done(app, path);
    }
}

/// „Rezygnacja z wyboru” i „Brak wyników”.
#[tokio::test]
async fn rezygnacja_z_wyboru_modelu() {
    for mode in MODES {
        let (mut app, path) = radio_app(mode).await;
        let size = settings_window(&app).1;
        let at = field(&app, size).await;
        let mut ui = Ui::new(size).await;
        ui.click(&mut app, at);
        ui.typed(&mut app, "yaesu");
        assert!(ui.key(&mut app, Named::Escape));
        assert!(ui.menu(&app).is_none() && app.ws.is_open(WindowKind::Settings), "{mode:?}");
        assert_eq!((shown(&app).as_str(), app.rig_model_query.as_str()), ("Icom IC-7300 (3073)", ""));

        // Następne otwarcie ma znów całą listę.
        ui.click(&mut app, at);
        let full = ui.menu(&app).unwrap();
        ui.typed(&mut app, "xyz");
        assert!(ui.menu(&app).is_none());
        look(&app, size, None, None).await.0.text(&tr!("settings-rig-model-nothing"));
        ui.key(&mut app, Named::Enter);
        assert_eq!(app.settings.rig.model, Some(IC7300));
        // Kliknięcie obok zamyka listę tak samo jak Esc.
        ui.click(&mut app, Point::new(at.x, at.y - 25.0));
        assert_eq!(app.rig_model_query, "");
        ui.click(&mut app, at);
        assert_eq!(ui.menu(&app), Some(full));
        done(app, path);
    }
}

/// „Model nieznany bibliotece”, brak biblioteki i niskie okno.
#[tokio::test]
async fn pole_modelu_w_szczegolnych_przypadkach() {
    let (mut app, path) = radio_app(WindowMode::Multi).await;
    // Pole przy dolnej krawędzi: lista otwiera się nad nim i mieści się w oknie.
    let at = field(&app, settings_window(&app).1).await;
    let low = Size::new(620.0, at.y + 25.0);
    let mut ui = Ui::new(low).await;
    ui.click(&mut app, at);
    let menu = ui.menu(&app).expect("lista w niskim oknie");
    assert!(menu.y >= 0.0 && menu.y + menu.height <= at.y && menu.height > 60.0, "{menu:?} {at:?}");
    ui.key(&mut app, Named::Escape);

    app.settings.rig.model = Some(99_999);
    assert_eq!(shown(&app), "99999");

    app.rig_models = None;
    let size = settings_window(&app).1;
    let at = field(&app, size).await;
    let mut ui = Ui::new(size).await;
    ui.click(&mut app, at);
    ui.typed(&mut app, "7300");
    assert!(ui.menu(&app).is_none() && app.rig_model_query.is_empty());
    assert_eq!((shown(&app).as_str(), app.settings.rig.model), ("99999", Some(99_999)));
    done(app, path);
}

/// `filter_models` i `combo_box` dają te same modele, w tej samej kolejności.
#[tokio::test]
async fn ta_sama_zasada_wyszukiwania() {
    let list = models();
    let mut ui = Ui::new(Size::new(400.0, 400.0)).await;
    for query in ["icom 7300", "ic-7300", "IC7300", "7300", "tx-1", "TX 1", "test", "5", "991", "(3073)", "-", "ż", "yaesu ft", "xyz"] {
        let state = combo_box::State::new(list.iter().map(|m| pick(m.label(), m.number)).collect());
        ui.tree = None;
        // Strzałka w dół zgłasza kolejne pozycje listy; cykl zamyka powrót do pierwszej.
        let view = || Element::from(combo_box(&state, "", None, |p: Pick<u32>| p.value).on_option_hovered(|p| p.value));
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        ui.event(view(), &press, Some(Point::new(20.0, 10.0)));
        for c in query.chars() {
            ui.event(view(), &typed(c), None);
        }
        let mut found = Vec::new();
        while let Some(n) = ui.event(view(), &operator_key(Named::ArrowUp, keyboard::Modifiers::empty()), None).0.first().copied() {
            if found.contains(&n) {
                break;
            }
            found.push(n);
        }
        found.reverse();
        let expected: Vec<u32> = filter_models(list, query).iter().map(|m| m.number).collect();
        assert_eq!(found, expected, "{query}");
    }
}
