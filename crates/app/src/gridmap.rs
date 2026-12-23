//! Mapa lokatorów wybranej kategorii VUCC w oknie Dyplomy (add-vucc-award D11): kontury jak
//! w oknie Mapa, a na nich pola 2° × 1° w kolorze stanu. Bez zmian operatora widok obejmuje
//! wszystkie zrobione lokatory; kółko myszy przybliża, przeciągnięcie przesuwa, a dwuklik
//! otwiera łączności zrobionego lokatora (add-award-contacts-window D10) albo, poza nimi,
//! wraca do całości. Widok jest stanem płótna i nie trafia do ustawień.

use std::cell::Cell;
use std::collections::BTreeMap;

use iced::advanced::mouse::click::{self, Click};
use iced::widget::canvas::{self, Cache, Event, Frame, Geometry, Path, Stroke};
use iced::{Color, Element, Fill, Pixels, Point, Rectangle, Renderer, Size, Theme, Vector, alignment, mouse};

use oxilog_core::geo::{self, LatLon};
use oxilog_core::vucc::CATEGORIES;

use crate::app::Message;
use crate::listview::Subject;
use crate::map::{BaseColors, Projection, draw_label, draw_world};

/// Wymiary pola VUCC w stopniach (długość, szerokość).
const SQUARE: (f64, f64) = (2.0, 1.0);
/// Wymiary pola dwuznakowego (np. JO) w stopniach.
const FIELD: (f64, f64) = (20.0, 10.0);
/// Margines wokół lokatorów w widoku dopasowanym, w stopniach.
const MARGIN: (f64, f64) = (4.0, 2.0);
/// Przy największym powiększeniu mieści się siatka tylu × tylu pól dwuznakowych.
const MIN_FIELDS: f64 = 3.0;
/// Najmniejsza szerokość pola w pikselach, przy której widać siatkę pól i napisy w polach.
const GRID_FROM: f32 = 16.0;
const NAMES_FROM: f32 = 40.0;
const NAME_SIZE: f32 = 12.0;
/// Miejsce na podpis pola dwuznakowego i na nazwę pola pod kursorem (lewy dolny róg).
const FIELD_LABEL: Size = Size::new(24.0, 15.0);
const HOVER_LABEL: Size = Size::new(60.0, 34.0);
/// Najmniejszy bok zaznaczenia w pikselach, żeby pole było widać na mapie całego świata.
const MIN_MARK: f32 = 5.0;

/// Widoczny fragment świata: środek i skala w pikselach na stopień.
#[derive(Debug, Clone, Copy, PartialEq)]
struct View {
    center: LatLon,
    scale: f64,
}

impl View {
    /// Widok obejmujący wszystkie lokatory, z marginesem.
    fn fit<'a>(squares: impl Iterator<Item = &'a String>, size: Size) -> Self {
        let mut centers = squares.filter_map(|s| geo::grid_center(s));
        let view = match centers.next() {
            None => View { center: LatLon::new(0.0, 0.0), scale: 0.0 },
            Some(first) => {
                let (lo, hi) = centers.fold((first, first), |(lo, hi), c| {
                    (LatLon::new(lo.lat.min(c.lat), lo.lon.min(c.lon)), LatLon::new(hi.lat.max(c.lat), hi.lon.max(c.lon)))
                });
                let w = hi.lon - lo.lon + SQUARE.0 + 2.0 * MARGIN.0;
                let h = hi.lat - lo.lat + SQUARE.1 + 2.0 * MARGIN.1;
                View {
                    center: LatLon::new((lo.lat + hi.lat) / 2.0, (lo.lon + hi.lon) / 2.0),
                    scale: (f64::from(size.width) / w).min(f64::from(size.height) / h),
                }
            }
        };
        view.clamped(size)
    }

    /// Widok w granicach powiększenia (od całego świata do [`MIN_FIELDS`]) i bez pustych pasów poza mapą świata, o ile świat jest większy od płótna;
    /// w osi, w której się mieści, jest wyśrodkowany.
    fn clamped(self, size: Size) -> Self {
        let (w, h) = (f64::from(size.width.max(1.0)), f64::from(size.height.max(1.0)));
        let max = (w / (MIN_FIELDS * FIELD.0)).min(h / (MIN_FIELDS * FIELD.1));
        let scale = self.scale.clamp((w / 360.0).min(h / 180.0), max);
        let axis = |v: f64, limit: f64, visible: f64| {
            let room = (limit - visible / 2.0).max(0.0);
            v.clamp(-room, room)
        };
        View { center: LatLon::new(axis(self.center.lat, 90.0, h / scale), axis(self.center.lon, 180.0, w / scale)), scale }
    }

    /// Rzut całego świata, w którym środek widoku leży pośrodku płótna.
    fn projection(self, size: Size) -> Projection {
        let world = Size::new((360.0 * self.scale) as f32, (180.0 * self.scale) as f32);
        let x = f64::from(size.width) / 2.0 - (self.center.lon + 180.0) * self.scale;
        let y = f64::from(size.height) / 2.0 - (90.0 - self.center.lat) * self.scale;
        Projection(Rectangle::new(Point::new(x as f32, y as f32), world))
    }

    /// Przybliżenie `factor` razy, przy którym miejsce pod kursorem zostaje pod kursorem.
    fn zoomed(self, factor: f64, at: Point, size: Size) -> Self {
        let scale = View { scale: self.scale * factor, ..self }.clamped(size).scale;
        let (dx, dy) = (f64::from(at.x - size.width / 2.0), f64::from(at.y - size.height / 2.0));
        let shift = 1.0 / self.scale - 1.0 / scale;
        View { center: LatLon::new(self.center.lat - dy * shift, self.center.lon + dx * shift), scale }.clamped(size)
    }

    /// Przesunięcie mapy o wektor w pikselach.
    fn moved(self, by: Vector, size: Size) -> Self {
        let center = LatLon::new(self.center.lat + f64::from(by.y) / self.scale, self.center.lon - f64::from(by.x) / self.scale);
        View { center, ..self }.clamped(size)
    }

    /// Położenie na Ziemi pod punktem płótna; `None` poza mapą świata.
    fn place(self, at: Point, size: Size) -> Option<LatLon> {
        let lon = self.center.lon + f64::from(at.x - size.width / 2.0) / self.scale;
        let lat = self.center.lat - f64::from(at.y - size.height / 2.0) / self.scale;
        ((-180.0..180.0).contains(&lon) && (-90.0..90.0).contains(&lat)).then_some(LatLon::new(lat, lon))
    }
}

/// Pole VUCC, w którym leży punkt.
fn square_at(p: LatLon) -> String {
    let (col, row) = (((p.lon + 180.0) / SQUARE.0) as u8, ((p.lat + 90.0) / SQUARE.1) as u8);
    let letter = |n: u8| char::from(b'A' + n / 10);
    format!("{}{}{}{}", letter(col), letter(row), col % 10, row % 10)
}

/// Prostokąt pola na płótnie.
fn square_rect(proj: Projection, square: &str) -> Option<Rectangle> {
    let c = geo::grid_center(square)?;
    let a = proj.pos(c.lon - SQUARE.0 / 2.0, c.lat + SQUARE.1 / 2.0);
    let b = proj.pos(c.lon + SQUARE.0 / 2.0, c.lat - SQUARE.1 / 2.0);
    Some(Rectangle::new(a, Size::new(b.x - a.x, b.y - a.y)))
}

/// Podpisy pól dwuznakowych i ich miejsca: lewy górny róg widocznej części pola. Bez podpisu
/// zostają pola, w których się nie mieści, i miejsce na nazwę pola pod kursorem.
fn field_labels(proj: Projection, area: Rectangle) -> Vec<(String, Rectangle)> {
    let hover = Rectangle::new(Point::new(0.0, area.height - HOVER_LABEL.height), HOVER_LABEL);
    let letter = |n: u8| char::from(b'A' + n);
    let fields = (0..18u8).flat_map(|col| (0..18u8).map(move |row| (col, row)));
    fields
        .filter_map(|(col, row)| {
            let (lon, lat) = (f64::from(col) * FIELD.0 - 180.0, f64::from(row) * FIELD.1 - 90.0);
            let (a, b) = (proj.pos(lon, lat + FIELD.1), proj.pos(lon + FIELD.0, lat));
            let visible = area.intersection(&Rectangle::new(a, Size::new(b.x - a.x, b.y - a.y)))?;
            let label = Rectangle::new(visible.position(), FIELD_LABEL);
            let fits = visible.width >= label.width && visible.height >= label.height && !label.intersects(&hover);
            fits.then(|| (format!("{}{}", letter(col), letter(row)), label))
        })
        .collect()
}

/// Zaznaczenie pola: jego prostokąt, a gdy jest za mały, powiększony wokół środka.
fn mark_rect(r: Rectangle) -> Rectangle {
    let size = Size::new(r.width.max(MIN_MARK), r.height.max(MIN_MARK));
    let c = r.center();
    Rectangle::new(Point::new(c.x - size.width / 2.0, c.y - size.height / 2.0), size)
}

/// Otwarcie łączności lokatora w kategorii VUCC: Satellite nie ma pasma.
pub fn open_square(square: &str, category: usize) -> Message {
    let band = CATEGORIES[category].band;
    Message::AwardContacts(Subject::Vucc { square: square.to_owned(), satellite: band.is_none() }, band.map(str::to_owned))
}

/// Kolory pól potwierdzonych i zrobionych: jak na liście lokatorów, z zielenią rozjaśnioną
/// w ciemnym motywie, bo na lądzie byłaby niewidoczna.
fn mark_colors(p: &iced::theme::palette::Extended) -> (Color, Color) {
    let green = p.success.base.color;
    let green = if p.is_dark { Color { g: green.g + (1.0 - green.g) * 0.4, ..green } } else { green };
    (green, p.warning.base.color)
}

/// Od czego zależy podkład w pamięci podręcznej.
type BaseKey = (View, Size, BaseColors);

#[derive(Default)]
struct State {
    /// Widok ustawiony przez operatora i kategoria, której dotyczy.
    view: Option<(usize, View)>,
    /// Punkt chwycenia i widok z tej chwili.
    drag: Option<(Point, View)>,
    click: Option<Click>,
    /// Pole pod kursorem.
    hovered: Option<String>,
    base: Cache,
    base_key: Cell<Option<BaseKey>>,
}

struct GridMap<'a> {
    category: usize,
    squares: &'a BTreeMap<String, bool>,
}

impl GridMap<'_> {
    /// Widok operatora, a bez niego (także po zmianie kategorii) dopasowany do lokatorów.
    fn view(&self, state: &State, size: Size) -> View {
        match state.view {
            Some((category, view)) if category == self.category => view.clamped(size),
            _ => View::fit(self.squares.keys(), size),
        }
    }

    /// Zrobiony lokator, którego zaznaczenie jest pod kursorem. Powiększone zaznaczenia mogą
    /// na siebie zachodzić; wygrywa to, którego środek jest najbliżej.
    fn worked_at(&self, view: View, at: Point, size: Size) -> Option<&str> {
        let proj = view.projection(size);
        let hits = self.squares.keys().filter_map(|name| {
            let mark = square_rect(proj, name).map(mark_rect).filter(|r| r.contains(at))?;
            Some((mark.center().distance(at), name.as_str()))
        });
        hits.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, name)| name)
    }
}

impl canvas::Program<Message> for GridMap<'_> {
    type State = State;

    fn update(&self, state: &mut State, event: &Event, bounds: Rectangle, cursor: mouse::Cursor) -> Option<canvas::Action<Message>> {
        let size = bounds.size();
        match event {
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let at = cursor.position_in(bounds)?;
                let steps = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => *y,
                    mouse::ScrollDelta::Pixels { y, .. } => *y / 40.0,
                };
                let view = self.view(state, size).zoomed(1.25_f64.powf(f64::from(steps.clamp(-4.0, 4.0))), at, size);
                state.view = Some((self.category, view));
                Some(canvas::Action::request_redraw().and_capture())
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let at = cursor.position_in(bounds)?;
                let click = Click::new(at, mouse::Button::Left, state.click);
                if click.kind() == click::Kind::Double {
                    state.drag = None;
                    if let Some(square) = self.worked_at(self.view(state, size), at, size) {
                        state.click = Some(click);
                        return Some(canvas::Action::publish(open_square(square, self.category)).and_capture());
                    }
                    state.view = None;
                } else {
                    state.drag = Some((at, self.view(state, size)));
                }
                state.click = Some(click);
                Some(canvas::Action::request_redraw().and_capture())
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => state.drag.take().map(|_| canvas::Action::request_redraw()),
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                // Przeciąganie trwa także poza płótnem.
                if let (Some((from, view)), Some(at)) = (state.drag, cursor.position_from(bounds.position())) {
                    if at != from {
                        state.view = Some((self.category, view.moved(at - from, size)));
                    }
                    return Some(canvas::Action::request_redraw().and_capture());
                }
                let hovered = cursor.position_in(bounds).and_then(|at| self.view(state, size).place(at, size)).map(square_at);
                (hovered != state.hovered).then(|| {
                    state.hovered = hovered;
                    canvas::Action::request_redraw()
                })
            }
            _ => None,
        }
    }

    fn draw(&self, state: &State, renderer: &Renderer, theme: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let p = theme.extended_palette();
        let size = bounds.size();
        let area = Rectangle::with_size(size);
        let view = self.view(state, size);
        let proj = view.projection(size);
        let colors = BaseColors::from_theme(theme);
        let cell_w = (SQUARE.0 * view.scale) as f32;

        let key = Some((view, size, colors));
        if state.base_key.replace(key) != key {
            state.base.clear();
        }
        let base = state.base.draw(renderer, size, |f| {
            draw_world(f, proj, colors);
            // Siatka: zawsze pola dwuznakowe (20° × 10°), a po przybliżeniu także czteroznakowe.
            let mut grid = |step: (f64, f64), alpha: f32| {
                let lines = Path::new(|b| {
                    let mut lon = -180.0;
                    while lon <= 180.0 {
                        b.move_to(proj.pos(lon, 90.0));
                        b.line_to(proj.pos(lon, -90.0));
                        lon += step.0;
                    }
                    let mut lat = -90.0;
                    while lat <= 90.0 {
                        b.move_to(proj.pos(-180.0, lat));
                        b.line_to(proj.pos(180.0, lat));
                        lat += step.1;
                    }
                });
                f.stroke(&lines, Stroke::default().with_width(0.7).with_color(Color { a: alpha, ..p.background.base.text }));
            };
            if cell_w >= GRID_FROM {
                grid(SQUARE, 0.12);
            }
            grid(FIELD, 0.3);
        });

        let mut f = Frame::new(renderer, size);
        let (green, orange) = mark_colors(p);
        let mut names: Vec<Rectangle> = Vec::new();
        for (name, confirmed) in self.squares {
            let Some(r) = square_rect(proj, name).map(mark_rect).filter(|r| r.intersects(&area)) else { continue };
            let color = if *confirmed { green } else { orange };
            f.fill_rectangle(r.position(), r.size(), Color { a: 0.6, ..color });
            f.stroke_rectangle(r.position(), r.size(), Stroke::default().with_width(1.0).with_color(color));
            if cell_w >= NAMES_FROM {
                names.push(r);
                f.fill_text(canvas::Text {
                    content: name.clone(),
                    position: r.center(),
                    color: p.background.base.text,
                    size: Pixels(NAME_SIZE),
                    font: crate::table::bold(),
                    align_x: alignment::Horizontal::Center.into(),
                    align_y: alignment::Vertical::Center,
                    ..canvas::Text::default()
                });
            }
        }
        // Podpis dużego pola ustępuje nazwie zrobionego lokatora, a gdy pola są małe, jest
        // bledszy, żeby nie przesłaniał zaznaczeń.
        let field_alpha = if cell_w >= GRID_FROM { 0.75 } else { 0.4 };
        for (field, at) in field_labels(proj, area).into_iter().filter(|(_, at)| !names.iter().any(|n| n.intersects(at))) {
            f.fill_text(canvas::Text {
                content: field,
                position: Point::new(at.x + 4.0, at.y + 2.0),
                color: Color { a: field_alpha, ..p.background.base.text },
                size: Pixels(NAME_SIZE),
                font: crate::table::bold(),
                ..canvas::Text::default()
            });
        }
        if let Some(name) = &state.hovered {
            if let Some(r) = square_rect(proj, name) {
                f.stroke_rectangle(r.position(), r.size(), Stroke::default().with_width(1.5).with_color(p.background.base.text));
            }
            draw_label(&mut f, area, false, name, false, p);
        }
        f.stroke_rectangle(Point::ORIGIN, size, Stroke::default().with_width(0.7).with_color(colors.border));
        vec![base, f.into_geometry()]
    }

    fn mouse_interaction(&self, state: &State, bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Interaction {
        if state.drag.is_some() {
            mouse::Interaction::Grabbing
        } else if cursor.is_over(bounds) {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::default()
        }
    }
}

/// Mapa lokatorów kategorii `category` (indeks w `oxilog_core::vucc::CATEGORIES`).
pub fn grid_map(category: usize, squares: &BTreeMap<String, bool>) -> Element<'_, Message> {
    canvas::Canvas::new(GridMap { category, squares }).width(Fill).height(Fill).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Size = Size::new(600.0, 300.0);

    fn squares(names: &[&str]) -> BTreeMap<String, bool> {
        names.iter().map(|n| ((*n).to_owned(), true)).collect()
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-3
    }

    /// Scenariusz „Widok obejmuje zrobione lokatory”.
    #[test]
    fn dopasowanie_do_lokatorow() {
        for names in [&["JO90"][..], &["JO90", "JO91", "KO02"], &["JO90", "PM95", "FN31"], &["AA00", "RR99"]] {
            let s = squares(names);
            let proj = View::fit(s.keys(), SIZE).projection(SIZE);
            for n in names {
                let r = square_rect(proj, n).unwrap();
                assert!(r.x >= -0.5 && r.y >= -0.5 && r.x + r.width <= 600.5 && r.y + r.height <= 300.5, "{n} poza widokiem: {r:?}");
            }
        }
        let one = View::fit(squares(&["JO90"]).keys(), SIZE);
        assert!(near(one.center.lon, 19.0) && near(one.center.lat, 50.5) && near(one.scale, 10.0), "{one:?}");
        let empty = View::fit(squares(&[]).keys(), SIZE);
        assert!(near(empty.scale, 600.0 / 360.0), "bez lokatorów cały świat: {empty:?}");
    }

    #[test]
    fn najmniejsze_zaznaczenie() {
        let world = View::fit(squares(&["AA00", "RR99"]).keys(), SIZE).projection(SIZE);
        let r = square_rect(world, "JO90").unwrap();
        let m = mark_rect(r);
        assert!(r.width < MIN_MARK && (m.width, m.height) == (MIN_MARK, MIN_MARK) && m.center().distance(r.center()) < 0.01, "{r:?} {m:?}");
        let big = Rectangle::new(Point::new(1.0, 2.0), Size::new(40.0, 20.0));
        assert_eq!(mark_rect(big), big);
    }

    #[test]
    fn podpisy_duzych_pol() {
        let area = Rectangle::with_size(SIZE);
        let labels = |v: View| field_labels(v.projection(SIZE), area);
        let names = |v: View| labels(v).into_iter().map(|(n, _)| n).collect::<Vec<_>>();
        // 60° × 30° wokół środka pola JO: dokładnie 3 × 3 pola.
        let jo = View { center: LatLon::new(55.0, 10.0), scale: 10.0 };
        assert_eq!(names(jo), ["IN", "IO", "IP", "JN", "JO", "JP", "KN", "KO", "KP"]);
        let at = |v: View, name: &str| labels(v).into_iter().find(|(n, _)| n == name).map(|(_, r)| r.position());
        assert_eq!(at(jo, "JO"), Some(Point::new(200.0, 100.0)));
        // Róg pola poza mapą: podpis przy krawędzi; za wąski pasek pola bez podpisu.
        let shifted = View { center: LatLon::new(55.0, 15.0), scale: 10.0 };
        assert_eq!(at(shifted, "IO"), Some(Point::new(0.0, 100.0)));
        assert!(!names(View { center: LatLon::new(55.0, 11.0), ..jo }).contains(&"LO".to_owned()));
        // Pasek pola w rogu z nazwą pola pod kursorem.
        let low = View { center: LatLon::new(58.0, 10.0), scale: 10.0 };
        assert_eq!((at(low, "IM"), at(low, "JM")), (None, None), "poza mapą");
        let corner = View { center: LatLon::new(52.0, 10.0), scale: 10.0 };
        assert!(at(corner, "IM").is_none() && at(corner, "JM").is_some(), "miejsce na nazwę pod kursorem");
        assert!(names(View::fit(squares(&[]).keys(), SIZE)).len() > 300, "także na mapie całego świata");
    }

    #[test]
    fn granice_widoku() {
        let far = View { center: LatLon::new(89.0, 179.0), scale: 10.0 }.clamped(SIZE);
        assert!(near(far.center.lon, 150.0) && near(far.center.lat, 75.0), "bez pustego pasa: {far:?}");
        let tiny = View { center: LatLon::new(50.0, 20.0), scale: 0.1 }.clamped(SIZE);
        assert!(near(tiny.scale, 600.0 / 360.0) && near(tiny.center.lon, 0.0) && near(tiny.center.lat, 0.0), "{tiny:?}");
        // Największe powiększenie: 60° × 30°, czyli 3 × 3 pola dwuznakowe, w każdym oknie.
        for size in [SIZE, Size::new(1800.0, 700.0), Size::new(400.0, 900.0)] {
            let s = View { scale: 1e9, ..far }.clamped(size).scale;
            let (lon, lat) = (f64::from(size.width) / s, f64::from(size.height) / s);
            assert!(lon >= 59.999 && lat >= 29.999 && (near(lon, 60.0) || near(lat, 30.0)), "{size:?}: {lon}° × {lat}°");
        }
        // Zwinięte płótno nie daje dzielenia przez zero.
        assert!(View::fit(squares(&["JO90"]).keys(), Size::ZERO).scale > 0.0);
    }

    #[test]
    fn przyblizenie_i_przesuniecie() {
        let v = View { center: LatLon::new(50.0, 20.0), scale: 5.0 };
        let at = Point::new(450.0, 80.0);
        let (before, after) = (v.place(at, SIZE).unwrap(), v.zoomed(1.25, at, SIZE).place(at, SIZE).unwrap());
        assert!(near(before.lon, after.lon) && near(before.lat, after.lat), "punkt pod kursorem zostaje");
        let moved = v.moved(Vector::new(100.0, 50.0), SIZE);
        assert!(near(moved.center.lon, 0.0) && near(moved.center.lat, 60.0), "mapa idzie za kursorem: {moved:?}");
    }

    #[test]
    fn pole_pod_kursorem() {
        for s in ["JO90", "AA00", "RR99", "FN31", "KN09"] {
            assert_eq!(square_at(geo::grid_center(s).unwrap()), s);
        }
        let v = View::fit(squares(&["JO90"]).keys(), SIZE);
        assert_eq!(v.place(Point::new(300.0, 150.0), SIZE).map(square_at).as_deref(), Some("JO90"));
        let world = View::fit(squares(&[]).keys(), Size::new(600.0, 600.0));
        assert_eq!(world.place(Point::new(300.0, 10.0), Size::new(600.0, 600.0)), None, "nad mapą świata");
    }

    /// Scenariusze „Przybliżenie” i „Powrót do całości” na zdarzeniach myszy.
    #[test]
    fn obsluga_myszy() {
        use canvas::Program;
        let s = squares(&["JO90"]);
        let map = GridMap { category: 1, squares: &s };
        let bounds = Rectangle::new(Point::new(50.0, 20.0), SIZE);
        let mut state = State::default();
        let send = |state: &mut State, e: mouse::Event, x: f32, y: f32| {
            map.update(state, &Event::Mouse(e), bounds, mouse::Cursor::Available(Point::new(x, y))).is_some()
        };
        let moved = |x: f32, y: f32| mouse::Event::CursorMoved { position: Point::new(x, y) };
        let (press, release) = (mouse::Event::ButtonPressed(mouse::Button::Left), mouse::Event::ButtonReleased(mouse::Button::Left));
        let wheel = |y: f32| mouse::Event::WheelScrolled { delta: mouse::ScrollDelta::Lines { x: 0.0, y } };
        let fitted = map.view(&state, SIZE);

        assert!(send(&mut state, moved(350.0, 170.0), 350.0, 170.0));
        assert_eq!(state.hovered.as_deref(), Some("JO90"));
        assert!(!send(&mut state, moved(351.0, 170.0), 351.0, 170.0), "to samo pole bez przerysowania");
        assert!(!send(&mut state, wheel(1.0), 10.0, 10.0), "kółko poza mapą");
        assert_eq!(state.view, None);

        // Jeden lokator daje od razu największe powiększenie.
        assert!(send(&mut state, wheel(-2.0), 350.0, 170.0));
        assert!(near(map.view(&state, SIZE).scale, fitted.scale / 1.5625));
        send(&mut state, wheel(1.0), 350.0, 170.0);
        assert!(near(map.view(&state, SIZE).scale, fitted.scale / 1.25));

        let lon = map.view(&state, SIZE).center.lon;
        send(&mut state, press, 350.0, 170.0);
        send(&mut state, moved(30.0, 170.0), 30.0, 170.0);
        assert!(map.view(&state, SIZE).center.lon > lon, "przeciąganie w lewo, także poza płótno, odsłania wschód");
        send(&mut state, release, 30.0, 170.0);
        let view = map.view(&state, SIZE);
        send(&mut state, moved(200.0, 100.0), 200.0, 100.0);
        assert_eq!(map.view(&state, SIZE), view, "po puszczeniu mapa stoi");

        for e in [press, release, press, release] {
            send(&mut state, e, 200.0, 100.0);
        }
        assert_eq!(map.view(&state, SIZE), fitted, "dwuklik poza lokatorem wraca do całości");
    }

    /// Komunikaty z naciśnięć i puszczeń lewego przycisku w kolejnych punktach płótna.
    fn opened(map: &GridMap, state: &mut State, points: &[Point]) -> Vec<(String, bool, Option<String>)> {
        use canvas::Program;
        let bounds = Rectangle::with_size(SIZE);
        let mut found = Vec::new();
        for &at in points {
            for e in [mouse::Event::ButtonPressed(mouse::Button::Left), mouse::Event::ButtonReleased(mouse::Button::Left)] {
                let action = map.update(state, &Event::Mouse(e), bounds, mouse::Cursor::Available(at));
                if let Some(Message::AwardContacts(Subject::Vucc { square, satellite }, band)) = action.and_then(|a| a.into_inner().0) {
                    found.push((square, satellite, band));
                }
            }
        }
        found
    }

    /// „Lokator na mapie”, „Dwuklik na zrobionym lokatorze” i „Przesunięcie mapy”.
    #[test]
    fn dwuklik_na_lokatorze() {
        use canvas::Program;
        let s = squares(&["JO90"]);
        let custom = View { center: LatLon::new(51.0, 20.0), scale: 8.0 };
        for (category, satellite, band) in [(1, false, Some("2M")), (16, true, None)] {
            let map = GridMap { category, squares: &s };
            let mut state = State { view: Some((category, custom)), ..State::default() };
            let at = square_rect(custom.projection(SIZE), "JO90").unwrap().center();
            assert!(opened(&map, &mut state, &[at]).is_empty(), "pojedyncze kliknięcie");
            assert_eq!(opened(&map, &mut state, &[at]), [("JO90".to_owned(), satellite, band.map(str::to_owned))]);
            assert_eq!(map.view(&state, SIZE), custom, "widok się nie zmienia");
        }
        let map = GridMap { category: 1, squares: &s };
        let mut state = State { view: Some((1, custom)), ..State::default() };
        let from = square_rect(custom.projection(SIZE), "JO90").unwrap().center();
        let bounds = Rectangle::with_size(SIZE);
        let mut messages = 0;
        let to = from + Vector::new(80.0, 0.0);
        for (e, at) in [
            (mouse::Event::ButtonPressed(mouse::Button::Left), from),
            (mouse::Event::CursorMoved { position: to }, to),
            (mouse::Event::ButtonReleased(mouse::Button::Left), to),
        ] {
            let action = map.update(&mut state, &Event::Mouse(e), bounds, mouse::Cursor::Available(at));
            messages += usize::from(action.is_some_and(|a| a.into_inner().0.is_some()));
        }
        assert!(messages == 0 && map.view(&state, SIZE) != custom, "przeciąganie tylko przesuwa");
    }

    /// Na mapie całego świata trafia się w powiększone zaznaczenie, a z dwóch sąsiednich w bliższe.
    #[test]
    fn dwuklik_w_powiekszone_pole() {
        let s = squares(&["AA00", "JO90", "KO00", "RR99"]);
        let map = GridMap { category: 1, squares: &s };
        let view = View::fit(s.keys(), SIZE);
        let r = square_rect(view.projection(SIZE), "JO90").unwrap();
        let below = Point::new(r.center().x, r.center().y + 2.0);
        assert!(!r.contains(below));
        assert_eq!(map.worked_at(view, below, SIZE), Some("JO90"));
        let k = square_rect(view.projection(SIZE), "KO00").unwrap().center();
        assert_eq!(map.worked_at(view, k, SIZE), Some("KO00"), "zaznaczenia zachodzą na siebie");
        assert_eq!(map.worked_at(view, Point::new(r.center().x, r.center().y + 9.0), SIZE), None);
    }

    /// Scenariusz „Zmiana kategorii”: widok operatora dotyczy tylko kategorii, w której go ustawił.
    #[test]
    fn widok_kategorii() {
        let s = squares(&["JO90"]);
        let fitted = View::fit(s.keys(), SIZE);
        let custom = View { center: LatLon::new(0.0, 0.0), scale: 5.0 };
        let state = State { view: Some((1, custom)), ..State::default() };
        assert_eq!(GridMap { category: 1, squares: &s }.view(&state, SIZE), custom);
        assert_eq!(GridMap { category: 3, squares: &s }.view(&state, SIZE), fitted);
    }
}
