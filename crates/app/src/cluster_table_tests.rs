//! Tabela spotów okna Cluster (truncate-cluster-columns): teksty i układ prawdziwego widoku.

use iced::advanced::layout::Limits;
use iced::advanced::renderer::Headless;
use iced::advanced::widget::operation::{Operation, Scrollable};
use iced::advanced::{Layout, Shell, clipboard, widget::Tree};
use iced::{Point, Rectangle, Vector, mouse, widget};
use oxilog_core::spot::{Spot, SpotSource};

use super::column_menu_tests::boot;
use super::*;
use crate::cluster::ClusterServer;
use crate::i18n::set_lang;
use crate::table::{ROW_H, SCROLLBAR_W};
use crate::ui::cluster_view::WIDTHS;

const CALL: usize = 1;
const COMMENT: usize = 5;
const SERVER: usize = 7;
const LONG_COMMENT: &str = "bardzo długi komentarz spotu, który nie mieści się w podstawowej szerokości kolumny";

/// Teksty i przewijane obszary tabeli.
#[derive(Default)]
struct Found {
    texts: Vec<(Rectangle, String)>,
    /// Położenie i szerokość zawartości: cała tabela, potem same wiersze.
    scrolls: Vec<(Rectangle, Rectangle)>,
}

impl Operation for Found {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(&mut self, _: Option<&widget::Id>, bounds: Rectangle, content: Rectangle, _: Vector, _: &mut dyn Scrollable) {
        self.scrolls.push((bounds, content));
    }

    fn text(&mut self, _: Option<&widget::Id>, bounds: Rectangle, text: &str) {
        self.texts.push((bounds, text.to_owned()));
    }
}

impl Found {
    fn header(&self) -> &[(Rectangle, String)] {
        &self.texts[..WIDTHS.len()]
    }

    /// Komórka `column` wiersza `row`.
    fn cell(&self, row: usize, column: usize) -> &(Rectangle, String) {
        &self.texts[(row + 1) * WIDTHS.len() + column]
    }

    /// Każdy tekst ma jedną linię i mieści się w swojej kolumnie.
    fn check_cells(&self) {
        let line = self.header()[0].0.height;
        for (n, (bounds, text)) in self.texts.iter().enumerate().filter(|(_, (_, t))| !t.is_empty()) {
            assert_eq!(bounds.height, line, "{text}");
            if n % WIDTHS.len() + 1 < WIDTHS.len() {
                assert!(bounds.x + bounds.width <= self.texts[n + 1].0.x, "{text}");
            }
        }
    }
}

async fn renderer() -> iced::Renderer {
    <iced::Renderer as Headless>::new(crate::table::UI_FONT, 13.into(), Some("tiny-skia")).await.unwrap()
}

async fn found(app: &App, size: Size) -> Found {
    let renderer = renderer().await;
    let mut view = app.spot_table();
    let mut tree = Tree::new(&view);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, size));
    let mut found = Found::default();
    view.as_widget_mut().operate(&mut tree, Layout::new(&node), &renderer, &mut found);
    found
}

fn spot(n: usize, call: &str, comment: &str) -> Spot {
    Spot { id: 0, time: unix_now(), dx_call: call.into(), freq_hz: 14_000_000 + 1_000 * n as i64, band: Some("20M"), mode: Some("CW"),
        spotter: "SP1ABC".into(), comment: comment.into(), sota_ref: None, info: Default::default(), sources: vec![SpotSource::Server(901), SpotSource::Server(902)],
        mode_source: Default::default(), outside: false }
}

async fn app_with(spots: impl IntoIterator<Item = Spot>) -> (App, std::path::PathBuf) {
    let (mut app, path, _) = boot(WindowMode::Multi).await;
    app.settings.cluster.servers = [(901, "Pierwszy długi serwer"), (902, "Drugi serwer")]
        .map(|(id, name)| ClusterServer { id, name: name.into(), ..ClusterServer::default() })
        .into();
    for spot in spots {
        assert!(app.spots.add(spot, unix_now()));
    }
    (app, path)
}

fn done(app: App, path: std::path::PathBuf) {
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Kilka serwerów w wąskiej kolumnie”, „Długi komentarz” i „Poszerzenie okna”.
#[tokio::test]
async fn dlugi_tekst_konczy_sie_wielokropkiem() {
    let (app, path) = app_with([spot(1, "DL1ABC", LONG_COMMENT)]).await;
    let narrow = found(&app, Size::new(500.0, 400.0)).await;
    narrow.check_cells();
    for (column, full) in [(COMMENT, LONG_COMMENT), (SERVER, "Pierwszy długi serwer, Drugi serwer")] {
        let (bounds, text) = narrow.cell(0, column);
        let start = text.strip_suffix('…').unwrap_or_else(|| panic!("{text}"));
        assert!(!start.is_empty() && full.starts_with(start), "{text}");
        assert!(bounds.width <= WIDTHS[column] - 8.0, "{bounds:?}");
    }
    assert_eq!(narrow.cell(0, CALL).1, "DL1ABC");

    let wide = found(&app, Size::new(3000.0, 400.0)).await;
    wide.check_cells();
    assert_eq!(wide.cell(0, COMMENT).1, LONG_COMMENT);
    assert_eq!(wide.cell(0, SERVER).1, "Pierwszy długi serwer, Drugi serwer");
    done(app, path);
}

#[tokio::test]
async fn naglowki_mieszcza_sie_w_podstawowych_szerokosciach() {
    let (app, path) = app_with([spot(1, "DL1ABC", "")]).await;
    for lang in [Lang::En, Lang::Pl] {
        set_lang(lang);
        for (_, name) in found(&app, Size::new(500.0, 400.0)).await.header() {
            assert!(!name.contains('…'), "{lang:?}: {name}");
        }
    }
    done(app, path);
}

/// „Skrócony znak”: dwuklik wpisuje do New QSO pełny znak.
#[tokio::test]
async fn dwuklik_skroconego_znaku() {
    // Szeroki, ale w granicy 15 znaków pola w New QSO.
    let call = "VP2E/SP9WMW/QRP";
    let (mut app, path) = app_with([spot(1, call, "")]).await;
    let size = Size::new(500.0, 400.0);
    let shown = found(&app, size).await.cell(0, CALL).clone();
    assert!(shown.1.ends_with('…'), "{}", shown.1);

    let renderer = renderer().await;
    let mut messages = Vec::new();
    {
        let mut view = app.spot_table();
        let mut tree = Tree::new(&view);
        let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, size));
        let at = Point::new(shown.0.x + 5.0, shown.0.y + 5.0);
        for event in [mouse::Event::ButtonPressed(mouse::Button::Left), mouse::Event::ButtonReleased(mouse::Button::Left)].repeat(2) {
            let mut shell = Shell::new(&mut messages);
            view.as_widget_mut().update(&mut tree, &Event::Mouse(event), Layout::new(&node), mouse::Cursor::Available(at), &renderer,
                &mut clipboard::Null, &mut shell, &Rectangle::with_size(size));
        }
    }
    assert!(messages.iter().any(|m| matches!(m, Message::SpotOpen(_))));
    for message in messages {
        let _task = app.update(message);
    }
    assert_eq!(app.core.log.as_ref().unwrap().entry.call, call);
    done(app, path);
}

/// „Kilka spotów” i „Długa lista spotów”: kolumny do krawędzi okna albo do pionowego paska.
#[tokio::test]
async fn kolumny_siegaja_krawedzi_albo_paska() {
    let size = Size::new(1200.0, 400.0);
    for (count, gutter) in [(3, 0.0), (200, SCROLLBAR_W)] {
        let (app, path) = app_with((0..count).map(|n| spot(n, &format!("DL{n}ABC"), ""))).await;
        let found = found(&app, size).await;
        let [(outer, table), (rows, content)] = found.scrolls[..] else { panic!("{:?}", found.scrolls) };
        assert_eq!((outer.width, table.width), (size.width, size.width), "bez przewijania w poziomie");
        assert_eq!(rows.x + rows.width, size.width, "pasek przy krawędzi okna");
        assert_eq!(content.width, size.width - gutter, "{count} spotów");
        assert_eq!(content.height > rows.height, gutter > 0.0);
        done(app, path);
    }
}

/// Wąskie okno przewija się do końca kolumny serwera, a poziomy pasek może wymusić pionowy.
#[tokio::test]
async fn waskie_okno_z_paskami() {
    let needed: f32 = WIDTHS.iter().sum();
    let (app, path) = app_with((0..5).map(|n| spot(n, &format!("DL{n}ABC"), ""))).await;
    // Pięć wierszy mieści się co do piksela, gdy nie ma poziomego paska.
    let exact = ROW_H + 1.0 + 5.0 * ROW_H;
    for (size, gutter) in [
        (Size::new(500.0, 400.0), 0.0),
        (Size::new(500.0, exact), SCROLLBAR_W),
        (Size::new(needed, exact), 0.0),
    ] {
        let found = found(&app, size).await;
        let [(outer, table), (rows, content)] = found.scrolls[..] else { panic!("{:?}", found.scrolls) };
        assert_eq!(outer.width, size.width);
        assert_eq!(table.width, needed + gutter, "{size:?}");
        assert_eq!((rows.width, content.width), (needed + gutter, needed), "{size:?}");
    }
    done(app, path);
}
