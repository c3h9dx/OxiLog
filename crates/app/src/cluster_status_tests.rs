//! Ikonki stanu serwerów w oknie Cluster (add-cluster-status-icons), na obrazie prawdziwego paska.

use iced::advanced::layout::{Limits, Node};
use iced::advanced::renderer::{Headless, Style};
use iced::advanced::widget::operation::Operation;
use iced::advanced::{Layout, Renderer as _, Shell, clipboard, widget::Tree};
use iced::{Color, Element, Point, Rectangle, Theme, Vector, mouse, widget};

use super::column_menu_tests::{boot, send};
use super::*;
use crate::cluster::{ClusterEvent, ClusterServer, ClusterStatus};
use crate::ui::cluster_view::StatusIcon;

const STATES: [ClusterStatus; 3] = [ClusterStatus::Connecting, ClusterStatus::Connected, ClusterStatus::Disconnected];
pub(super) const BAR: Size = Size::new(500.0, 40.0);
const SCALE: f32 = 4.0;

pub(super) async fn renderer() -> iced::Renderer {
    <iced::Renderer as Headless>::new(crate::table::UI_FONT, 13.into(), Some("tiny-skia")).await.unwrap()
}

/// Obraz widoku w skali `SCALE`, na tle okna.
pub(super) fn image(renderer: &mut iced::Renderer, view: Element<'_, Message, Theme, iced::Renderer>, theme: &Theme, size: Size) -> image::RgbaImage {
    let mut view = view;
    let mut tree = Tree::new(&view);
    let node = view.as_widget_mut().layout(&mut tree, renderer, &Limits::new(Size::ZERO, size));
    let area = Rectangle::with_size(size);
    renderer.reset(area);
    view.as_widget().draw(&tree, renderer, theme, &Style { text_color: theme.palette().text }, Layout::new(&node), mouse::Cursor::Unavailable, &area);
    let pixels = Size::new((size.width * SCALE) as u32, (size.height * SCALE) as u32);
    let data = renderer.screenshot(pixels, SCALE, theme.extended_palette().background.weakest.color);
    image::RgbaImage::from_raw(pixels.width, pixels.height, data).unwrap()
}

/// Ile pikseli obszaru ma kolor `color`.
pub(super) fn count(image: &image::RgbaImage, area: Rectangle, color: Color) -> usize {
    let wanted = color.into_rgba8();
    let near = |x: u32, y: u32| image.get_pixel(x, y).0[..3].iter().zip(&wanted[..3]).all(|(a, b)| a.abs_diff(*b) <= 2);
    let px = |v: f32| (v * SCALE) as u32;
    (px(area.y)..px(area.y + area.height)).flat_map(|y| (px(area.x)..px(area.x + area.width)).map(move |x| (x, y))).filter(|&(x, y)| near(x, y)).count()
}

/// Każdy stan ma inny kształt, niezależnie od koloru.
#[tokio::test]
async fn rozne_ksztalty_ikonek() {
    let mut renderer = renderer().await;
    let size = Size::new(StatusIcon::SIZE, StatusIcon::SIZE);
    for theme in [Theme::Light, Theme::Dark] {
        let background = theme.extended_palette().background.weakest.color.into_rgba8();
        let shapes = STATES.map(|status| {
            let icon = Element::from(widget::canvas(StatusIcon(status)).width(size.width).height(size.height));
            let picture = image(&mut renderer, icon, &theme, size);
            picture.pixels().map(|p| p.0[..3].iter().zip(&background[..3]).any(|(a, b)| a.abs_diff(*b) > 40)).collect::<Vec<bool>>()
        });
        for (a, b) in [(0, 1), (0, 2), (1, 2)] {
            let different = shapes[a].iter().zip(&shapes[b]).filter(|(x, y)| x != y).count();
            assert!(different * 100 >= shapes[a].len() * 12, "{theme}: {:?} i {:?}: {different}", STATES[a], STATES[b]);
        }
    }
}

/// Położenie tekstów paska.
#[derive(Default)]
struct Texts(Vec<(Rectangle, String)>);

impl Operation for Texts {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text(&mut self, _: Option<&widget::Id>, bounds: Rectangle, text: &str) {
        self.0.push((bounds, text.to_owned()));
    }
}

pub(super) async fn texts(app: &App) -> Vec<(Rectangle, String)> {
    let renderer = renderer().await;
    let mut view = app.cluster_servers();
    let mut tree = Tree::new(&view);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, BAR));
    let mut texts = Texts::default();
    view.as_widget_mut().operate(&mut tree, Layout::new(&node), &renderer, &mut texts);
    texts.0
}

/// Miejsce ikonki: za nazwą serwera.
fn place(label: Rectangle) -> Rectangle {
    let size = StatusIcon::SIZE;
    Rectangle { x: label.x + label.width + 4.0, y: label.center_y() - size / 2.0, width: size, height: size }
}

/// Stany serwerów odczytane z kolorów ikonek na obrazie paska.
async fn shown(app: &App) -> Vec<Option<ClusterStatus>> {
    let labels = texts(app).await;
    let mut renderer = renderer().await;
    let mut result = Vec::new();
    for theme in [Theme::Light, Theme::Dark] {
        let picture = image(&mut renderer, app.cluster_servers(), &theme, BAR);
        let icons: Vec<_> = labels
            .iter()
            .take(app.settings.cluster.servers.len())
            .map(|(label, _)| {
                let found: Vec<_> = STATES.into_iter().filter(|s| count(&picture, place(*label), crate::style::cluster_status(&theme, *s)) > 50).collect();
                assert!(found.len() <= 1, "{found:?}");
                found.first().copied()
            })
            .collect();
        assert!(result.is_empty() || result == icons, "{theme}");
        result = icons;
    }
    result
}

async fn app_with_servers() -> (App, PathBuf) {
    let (mut app, path, _) = boot(WindowMode::Multi).await;
    app.settings.wsjtx.enabled = true;
    app.settings.cluster.servers = [(901, "SOTA"), (902, "GB7DJK")]
        .map(|(id, name)| ClusterServer { id, name: name.into(), host: "127.0.0.1".into(), login: "SP9ABC".into(), ..ClusterServer::default() })
        .into();
    app.clusters.clear();
    (app, path)
}

/// „Przebieg łączenia” i „Zerwane połączenie w pasku”; położenie nazw jest stałe w każdym stanie.
#[tokio::test]
async fn ikonki_podczas_laczenia() {
    use ClusterStatus::{Connected, Connecting, Disconnected};
    let (mut app, path) = app_with_servers().await;
    let status = |app: &mut App, id: u32, s| send(app, Message::Cluster(id, ClusterEvent::Status(s)));
    let before = texts(&app).await;
    assert_eq!(before.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(), ["SOTA", "GB7DJK", "WSJT-X"], "bez napisów o stanie");
    assert_eq!(shown(&app).await, [None, None]);

    send(&mut app, Message::ClusterToggle(901, true));
    assert_eq!(shown(&app).await, [Some(Connecting), None]);
    assert_eq!(texts(&app).await, before);
    status(&mut app, 901, Connected);
    assert_eq!(shown(&app).await, [Some(Connected), None]);
    assert_eq!(texts(&app).await, before);

    send(&mut app, Message::ClusterToggle(902, true));
    status(&mut app, 902, Connected);
    status(&mut app, 901, Disconnected);
    assert_eq!(shown(&app).await, [Some(Disconnected), Some(Connected)]);
    assert_eq!(texts(&app).await, before);

    send(&mut app, Message::ClusterToggle(901, false));
    assert_eq!(shown(&app).await, [None, Some(Connected)]);
    assert_eq!(texts(&app).await, before);
    drop(app);
    let _ = std::fs::remove_file(path);
}

fn fits(node: &Node, at: Vector, size: Size) -> bool {
    let b = node.bounds() + at;
    let inside = b.x >= 0.0 && b.y >= 0.0 && b.x + b.width <= size.width && b.y + b.height <= size.height;
    inside && node.children().iter().all(|n| fits(n, Vector::new(b.x, b.y), size))
}

/// „Stan słowami”: dymek nad ikonką mieści się w oknie, a wyłączony serwer go nie ma.
#[tokio::test]
async fn dymek_nad_ikonka() {
    crate::i18n::set_lang(Lang::Pl);
    assert_eq!(STATES.map(|s| StatusIcon(s).hint()), ["łączenie…", "połączony", "brak połączenia, ponawiam"]);

    let (mut app, path) = app_with_servers().await;
    send(&mut app, Message::ClusterToggle(901, true));
    send(&mut app, Message::Cluster(901, ClusterEvent::Status(ClusterStatus::Disconnected)));
    let labels = texts(&app).await;
    let renderer = renderer().await;
    let window = Size::new(500.0, 200.0);
    for (n, expected) in [(0, true), (1, false)] {
        let mut view = app.cluster_servers();
        let mut tree = Tree::new(&view);
        let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, BAR));
        let (area, at) = (Rectangle::with_size(window), place(labels[n].0).center());
        let mut messages = Vec::new();
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: Point::new(at.x, at.y) });
        view.as_widget_mut().update(&mut tree, &moved, Layout::new(&node), mouse::Cursor::Available(at), &renderer, &mut clipboard::Null, &mut Shell::new(&mut messages), &area);
        let hint = view.as_widget_mut().overlay(&mut tree, Layout::new(&node), &renderer, &area, Vector::ZERO);
        assert_eq!(hint.is_some(), expected, "{}", labels[n].1);
        if let Some(mut hint) = hint {
            assert!(fits(&hint.as_overlay_mut().layout(&renderer, window), Vector::ZERO, window));
        }
    }
    drop(app);
    let _ = std::fs::remove_file(path);
}
