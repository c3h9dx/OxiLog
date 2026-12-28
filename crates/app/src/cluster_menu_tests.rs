//! Menu podręczne tabeli spotów i czyszczenie spotów (add-cluster-clear-menu) na prawdziwym widoku.

use iced::advanced::widget::operation::{Operation, Scrollable};
use iced::{Point, Rectangle, Vector, mouse, widget};
use oxilog_core::spot::{Spot, SpotSource};

use super::cluster_radio_tabs_tests::Ui;
use super::column_menu_tests::{SIZE, boot, send};
use super::integration::{operator_key, until};
use super::*;
use crate::cluster::{BandFilter, ClusterEvent, ClusterServer, ClusterStatus};

const CLEAR: &str = "Wyczyść wszystkie spoty";
const EMPTY: &str = "Brak spotów.";

/// Teksty widoku i przesunięcia przewijanych obszarów.
#[derive(Default)]
pub(super) struct Found {
    texts: Vec<(Rectangle, String)>,
    offsets: Vec<f32>,
}

impl Operation for Found {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(&mut self, _: Option<&widget::Id>, _: Rectangle, _: Rectangle, translation: Vector, _: &mut dyn Scrollable) {
        self.offsets.push(translation.y);
    }

    fn text(&mut self, _: Option<&widget::Id>, bounds: Rectangle, text: &str) {
        self.texts.push((bounds, text.to_owned()));
    }
}

impl Found {
    pub(super) fn texts(&self) -> impl Iterator<Item = &str> {
        self.texts.iter().map(|(_, t)| t.as_str())
    }

    pub(super) fn place(&self, text: &str) -> Option<Rectangle> {
        self.texts.iter().find(|(_, t)| t == text).map(|(bounds, _)| *bounds)
    }
}

/// Okno z tabelą: całe okno systemowe z Clusterem albo sama tabela w podanym rozmiarze.
pub(super) struct Window {
    ui: Ui,
    table_only: bool,
}

impl Window {
    pub(super) async fn cluster() -> Self {
        Self { ui: Ui::new(SIZE).await, table_only: false }
    }

    pub(super) async fn sized(size: Size) -> Self {
        Self { ui: Ui::new(size).await, table_only: false }
    }

    pub(super) async fn table(size: Size) -> Self {
        Self { ui: Ui::new(size).await, table_only: true }
    }

    fn view<'a>(&self, app: &'a App) -> iced::Element<'a, Message> {
        if self.table_only { app.spot_table() } else { app.view(cluster_window(app)) }
    }

    pub(super) fn found_in(&mut self, app: &App, id: window::Id) -> Found {
        let mut found = Found::default();
        self.ui.operate(app.view(id), &mut found);
        found
    }

    /// Czy nad miejscem `at` pokazuje się dymek.
    pub(super) fn hint_in(&mut self, app: &App, id: window::Id, at: Point) -> bool {
        self.ui.hint(app.view(id), at)
    }

    pub(super) fn hint(&mut self, app: &App, at: Point) -> bool {
        self.hint_in(app, cluster_window(app), at)
    }

    /// Położenie otwartego dymka w oknie albo w tabeli.
    pub(super) fn hint_place(&mut self, app: &App) -> Option<Rectangle> {
        self.ui.hint_place(self.view(app))
    }

    /// Komunikaty widoku po kliknięciu w oknie `id`; program ich nie dostaje.
    pub(super) fn clicked_in(&mut self, app: &App, id: window::Id, button: mouse::Button, at: Point) -> Vec<Message> {
        [mouse::Event::ButtonPressed(button), mouse::Event::ButtonReleased(button)]
            .into_iter()
            .flat_map(|event| self.ui.event(app.view(id), &Event::Mouse(event), Some(at)).0)
            .collect()
    }

    /// Kliknięcie w oknie `id`; program dostaje wszystkie komunikaty widoku.
    pub(super) fn press_in(&mut self, app: &mut App, id: window::Id, button: mouse::Button, at: Point) -> Vec<Message> {
        let mut sent = Vec::new();
        for event in [mouse::Event::ButtonPressed(button), mouse::Event::ButtonReleased(button)] {
            for message in self.ui.event(app.view(id), &Event::Mouse(event), Some(at)).0 {
                sent.push(message.clone());
                send(app, message);
            }
        }
        sent
    }

    pub(super) fn found(&mut self, app: &App) -> Found {
        let mut found = Found::default();
        self.ui.operate(self.view(app), &mut found);
        found
    }

    pub(super) fn mouse(&mut self, app: &App, event: mouse::Event, at: Point) -> Vec<Message> {
        self.ui.event(self.view(app), &Event::Mouse(event), Some(at)).0
    }

    /// Naciśnięcie i puszczenie przycisku; program dostaje wszystkie komunikaty widoku.
    pub(super) fn press(&mut self, app: &mut App, button: mouse::Button, at: Point) -> Vec<Message> {
        let mut sent = Vec::new();
        for event in [mouse::Event::ButtonPressed(button), mouse::Event::ButtonReleased(button)] {
            for message in self.mouse(app, event, at) {
                // Uaktywnienie ramki w trybie jednookienkowym nie jest skutkiem menu.
                if !matches!(message, Message::PaneClick(_)) {
                    sent.push(message.clone());
                }
                send(app, message);
            }
        }
        sent
    }
}

pub(super) fn cluster_window(app: &App) -> window::Id {
    app.os_window(WindowKind::Cluster).unwrap_or(app.main_id)
}

pub(super) fn esc() -> Event {
    operator_key(Named::Escape, keyboard::Modifiers::empty())
}

fn spot(call: &str, freq_hz: i64, age_min: i64) -> Spot {
    Spot { id: 0, time: unix_now() - age_min * 60, dx_call: call.into(), freq_hz, band: oxilog_core::band::band_for_freq(freq_hz),
        mode: Some("CW"), spotter: "SP1ABC".into(), comment: String::new(), sota_ref: None, info: Default::default(), sources: vec![SpotSource::Server(901)],
        mode_source: Default::default(), outside: false }
}

/// Program z otwartym oknem Cluster, połączonym serwerem 901 i podanymi spotami.
async fn app_with(mode: WindowMode, spots: impl IntoIterator<Item = Spot>) -> (App, PathBuf) {
    let (mut app, path, _) = boot(mode).await;
    app.settings.cluster.servers =
        vec![ClusterServer { id: 901, name: "SOTA".into(), host: "127.0.0.1".into(), login: "SP9ABC".into(), ..ClusterServer::default() }];
    app.ws.open(WindowKind::Cluster);
    let _task = app.after_update();
    app.clusters.clear();
    send(&mut app, Message::ClusterToggle(901, true));
    send(&mut app, Message::Cluster(901, ClusterEvent::Status(ClusterStatus::Connected)));
    receive(&mut app, spots);
    (app, path)
}

fn receive(app: &mut App, spots: impl IntoIterator<Item = Spot>) {
    send(app, Message::Cluster(901, ClusterEvent::Received { lines: Vec::new(), spots: spots.into_iter().collect(), format: None }));
}

fn done(app: App, path: PathBuf) {
    drop(app);
    let _ = std::fs::remove_file(path);
}

fn calls(app: &App) -> Vec<&str> {
    app.cluster_spots().iter().map(|s| s.dx_call.as_str()).collect()
}

fn on_scale(app: &App) -> Vec<&str> {
    crate::bandmap::shown_spots(app.spots.spots(), &app.bandmap_hidden).map(|s| s.dx_call.as_str()).collect()
}

fn entry(app: &App) -> (String, String) {
    let e = &app.core.log.as_ref().unwrap().entry;
    (e.call.clone(), e.freq_khz.clone())
}

/// „Otwarcie menu na spocie”, „Nagłówek tabeli”, „Kliknięcie obok menu” i wybór polecenia, w obu trybach okien.
#[tokio::test]
async fn menu_na_spocie() {
    for mode in [WindowMode::Single, WindowMode::Multi] {
        let (mut app, path) = app_with(mode, [spot("DL9ABC", 14_025_000, 1), spot("OK9XYZ", 14_030_000, 2)]).await;
        let (sender, mut commands) = tokio::sync::mpsc::unbounded_channel();
        app.rig_cmd = Some(sender);
        let mut window = Window::cluster().await;
        let row = |window: &mut Window, app: &App, call: &str| window.found(app).place(call).unwrap().center();

        let at = row(&mut window, &app, "DL9ABC");
        window.press(&mut app, mouse::Button::Left, at);
        let selected = app.spot_selected;
        assert!(selected.is_some());
        let before = entry(&app);
        while commands.try_recv().is_ok() {}

        let header = row(&mut window, &app, "Zgłaszający");
        assert!(window.press(&mut app, mouse::Button::Right, header).is_empty() && app.cluster_menu.is_none(), "{mode:?}: nagłówek");

        let at = row(&mut window, &app, "OK9XYZ");
        let sent = window.press(&mut app, mouse::Button::Right, at);
        assert!(matches!(sent[..], [Message::ClusterMenu(Some(_))]), "{mode:?}: {sent:?}");
        let item = window.found(&app).place(CLEAR).unwrap();
        assert!((item.x - at.x).abs() < 20.0 && (item.y - at.y).abs() < 20.0, "{mode:?}: przy kursorze: {item:?}, {at:?}");
        assert_eq!((app.spot_selected, entry(&app)), (selected, before.clone()));

        // Kliknięcie innego wiersza, lewym i prawym przyciskiem, tylko zamyka menu.
        let other = Point::new(at.x - 30.0, at.y);
        for button in [mouse::Button::Left, mouse::Button::Right] {
            send(&mut app, Message::ClusterMenu(Some(Point::new(200.0, 200.0))));
            let sent = window.press(&mut app, button, other);
            assert!(matches!(sent[..], [Message::ClusterMenu(None)]), "{mode:?}: {sent:?}");
        }
        assert_eq!((app.cluster_menu, app.spot_selected, calls(&app)), (None, selected, vec!["DL9ABC", "OK9XYZ"]));
        assert!(window.found(&app).place(CLEAR).is_none());

        window.press(&mut app, mouse::Button::Right, at);
        let item = window.found(&app).place(CLEAR).unwrap().center();
        window.press(&mut app, mouse::Button::Left, item);
        assert_eq!((app.cluster_menu, app.spot_selected, app.spot_armed), (None, None, false));
        assert!(app.spots.is_empty() && window.found(&app).place(EMPTY).is_some(), "{mode:?}");
        assert_eq!(entry(&app), before);
        assert!(commands.try_recv().is_err(), "menu nie wysyła poleceń do radia");
        done(app, path);
    }
}

/// „Menu przy krawędzi tabeli”, także gdy tabela zmaleje przy otwartym menu.
#[tokio::test]
async fn menu_przy_krawedzi() {
    let (mut app, path) = app_with(WindowMode::Multi, [spot("DL9ABC", 14_025_000, 1)]).await;
    let size = Size::new(500.0, 300.0);
    Window::table(size).await.press(&mut app, mouse::Button::Right, Point::new(499.0, 299.0));
    assert_eq!(app.cluster_menu, Some(Point::new(499.0, 299.0)));
    for size in [size, Size::new(400.0, 80.0)] {
        let item = Window::table(size).await.found(&app).place(CLEAR).unwrap();
        assert!(item.x >= 0.0 && item.y >= 0.0 && item.x + item.width <= size.width && item.y + item.height <= size.height, "{size:?}: {item:?}");
    }
    done(app, path);
}

/// „Wszystkie spoty ukryte filtrem” i „Brak spotów”: menu otwiera się też w pustej tabeli.
#[tokio::test]
async fn aktywnosc_polecenia() {
    let (mut app, path) = app_with(WindowMode::Multi, [spot("DL9ABC", 7_025_000, 1)]).await;
    app.settings.cluster.band_filter = BandFilter::Selected(["20M".to_owned()].into());
    let mut window = Window::table(Size::new(500.0, 300.0)).await;
    let at = Point::new(200.0, 150.0);
    for enabled in [true, false] {
        assert!(window.found(&app).place(EMPTY).is_some());
        window.press(&mut app, mouse::Button::Right, at);
        let item = window.found(&app).place(CLEAR).unwrap().center();
        let sent = window.press(&mut app, mouse::Button::Left, item);
        assert_eq!(matches!(sent[..], [Message::ClusterClearSpots]), enabled, "{sent:?}");
        assert!(enabled || app.cluster_menu.is_some(), "nieaktywne polecenie nic nie robi");
        assert!(app.spots.is_empty());
    }
    done(app, path);
}

/// „Czyszczenie przy włączonym filtrze”: znikają spoty wszystkich pasm i źródeł, reszta zostaje.
#[tokio::test]
async fn czyszczenie_przy_filtrze() {
    let (mut app, path) = app_with(WindowMode::Multi, [spot("DL9ABC", 14_025_000, 1), spot("OK9XYZ", 7_025_000, 2), spot("K9ABC", 7_225_000, 3)]).await;
    app.spots.add(Spot { sources: vec![SpotSource::Wsjtx], ..spot("JA1ABC", 14_074_000, 1) }, unix_now());
    assert!(app.spots.spots().iter().any(|s| s.outside), "spot poza granicami pasma");
    let filter = BandFilter::Selected(["20M".to_owned()].into());
    app.settings.cluster.band_filter = filter.clone();
    app.console.push(901, "powitanie".into());
    app.show_console = true;
    send(&mut app, Message::ClusterClearSpots);
    assert_eq!(app.settings.cluster.band_filter, filter);
    assert_eq!(app.clusters[&901].status, ClusterStatus::Connected);
    assert!(app.show_console && app.console.ids().any(|id| id == 901));
    send(&mut app, Message::ClusterFilter(ClusterFilterChoice::All));
    assert!(app.spots.is_empty() && calls(&app).is_empty());
    receive(&mut app, [spot("DL9ABC", 14_025_000, 0)]);
    assert_eq!(calls(&app), ["DL9ABC"], "serwer dalej przysyła spoty");
    done(app, path);
}

/// „Inne okna po czyszczeniu”, „Odtworzenie listy przez sh/dx” i „Czyszczenie spotów w oknie
/// Cluster” (Band Mapa): spot wyczyszczony wcześniej z Band Mapy też wraca na skalę.
#[tokio::test]
async fn inne_okna_i_powrot_spotu() {
    let known = spot("5X7W", 14_025_000, 10);
    let (mut app, path) = app_with(WindowMode::Multi, [known.clone()]).await;
    let day = |n: i64| oxilog_core::time::format_utc(unix_now() + n * 86_400)[..10].to_owned();
    app.dxpeditions = Some(vec![crate::dxpedition::Expedition { entity: "Uganda".into(), calls: vec!["5X7W".into()], start: day(-3), end: day(3) }]);
    let spotted = |app: &App| app.dxpedition_rows(unix_now()).iter().map(|r| r.spotted).collect::<Vec<_>>();
    assert_eq!((on_scale(&app), spotted(&app)), (vec!["5X7W"], vec![true]));

    send(&mut app, Message::BandMapClearAll);
    receive(&mut app, [known.clone()]);
    assert_eq!((on_scale(&app).len(), calls(&app)), (0, vec!["5X7W"]), "czyszczenie Band Mapy działa jak dotąd");

    send(&mut app, Message::ClusterClearSpots);
    assert_eq!((on_scale(&app).len(), spotted(&app)), (0, vec![false]));
    assert!(app.bandmap_hidden.is_empty() && app.spot_marks.is_empty());

    receive(&mut app, [known]);
    assert_eq!((on_scale(&app), spotted(&app)), (vec!["5X7W"], vec![true]));
    let found = Window::table(Size::new(900.0, 300.0)).await.found(&app);
    assert!(found.place("5X7W").is_some() && found.place("10 min").is_some());
    done(app, path);
}

/// „Przewinięta lista”; otwarcie menu nie zmienia przewinięcia, a pod menu kółko nie działa.
#[tokio::test]
async fn przewinieta_lista() {
    let many = |prefix: &str, count: i64| (0..count).map(|n| spot(&format!("{prefix}{n}ABC"), 14_000_000 + 1_000 * n, 1 + n / 10)).collect::<Vec<_>>();
    let (mut app, path) = app_with(WindowMode::Multi, many("DL", 200)).await;
    let mut window = Window::table(Size::new(900.0, 300.0)).await;
    let at = Point::new(300.0, 150.0);
    let wheel = mouse::Event::WheelScrolled { delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -100_000.0 } };
    let up = mouse::Event::WheelScrolled { delta: mouse::ScrollDelta::Pixels { x: 0.0, y: 500.0 } };
    for message in window.mouse(&app, wheel, at) {
        send(&mut app, message);
    }
    let bottom = app.scroll[TableId::Spots as usize];
    assert!(bottom > 4_000.0, "{bottom}");
    let offset = |found: &Found| found.offsets.iter().copied().fold(0.0, f32::max);
    assert_eq!(offset(&window.found(&app)), bottom);

    window.press(&mut app, mouse::Button::Right, at);
    assert!(app.cluster_menu.is_some());
    assert_eq!(offset(&window.found(&app)), bottom, "otwarcie menu nie przewija");
    assert!(window.mouse(&app, up, at).is_empty(), "kółko pod menu");
    assert_eq!(offset(&window.found(&app)), bottom);

    let item = window.found(&app).place(CLEAR).unwrap().center();
    window.press(&mut app, mouse::Button::Left, item);
    assert!(window.found(&app).place(EMPTY).is_some());
    receive(&mut app, many("OK", 100));
    let found = window.found(&app);
    assert_eq!((offset(&found), app.scroll[TableId::Spots as usize]), (0.0, 0.0));
    let newest = &app.spots.spots()[0].dx_call;
    let place = found.place(newest).unwrap();
    assert!(place.y < 2.0 * crate::table::ROW_H + 10.0, "{place:?}");
    done(app, path);
}

/// „Esc przy wpisanym znaku”, Esc w innym oknie i pod oknem dialogowym; zamknięcie okna
/// i logu oraz zmiana trybu okien zamykają menu.
#[tokio::test]
async fn zamykanie_menu() {
    for mode in [WindowMode::Single, WindowMode::Multi] {
        let (mut app, path) = app_with(mode, [spot("DL9ABC", 14_025_000, 1)]).await;
        send(&mut app, Message::Entry(EntryField::Call, "DL1ABC".into()));
        app.entry_active = true;
        let menu = Some(Point::new(50.0, 50.0));
        let open = |app: &mut App| {
            send(app, Message::ClusterMenu(menu));
            assert_eq!(app.cluster_menu, menu, "{mode:?}");
        };
        let id = cluster_window(&app);
        assert_eq!(id != app.main_id, mode == WindowMode::Multi);

        open(&mut app);
        if mode == WindowMode::Multi {
            let log = app.table_window(QsoTable::Log);
            let _task = app.on_event(log, esc(), false);
            assert_eq!(app.cluster_menu, menu, "Esc w innym oknie");
        }
        let _task = app.on_event(id, esc(), true);
        assert_eq!((app.cluster_menu, entry(&app).0.as_str(), calls(&app)), (None, "DL1ABC", vec!["DL9ABC"]), "{mode:?}");

        if mode == WindowMode::Single {
            open(&mut app);
            app.ws.open(WindowKind::Settings);
            let _task = app.on_event(id, esc(), false);
            assert!(!app.ws.is_open(WindowKind::Settings) && app.cluster_menu.is_some(), "najpierw okno dialogowe");
        }

        open(&mut app);
        send(&mut app, Message::Cmd(Command::ToggleMode));
        assert_eq!(app.cluster_menu, None, "{mode:?}: zmiana trybu okien");
        send(&mut app, Message::Cmd(Command::ToggleMode));
        app.ws.open(WindowKind::Cluster);
        let _task = app.after_update();

        open(&mut app);
        send(&mut app, Message::Cmd(Command::ToggleWindow(WindowKind::Cluster)));
        assert_eq!(app.cluster_menu, None, "{mode:?}: okno zamknięte");
        app.ws.open(WindowKind::Cluster);
        let _task = app.after_update();

        open(&mut app);
        let _task = app.run(Command::CloseLog);
        until(&mut app, |app| app.core.log.is_none()).await;
        assert_eq!(app.cluster_menu, None, "{mode:?}: log zamknięty");
        done(app, path);
    }
}
