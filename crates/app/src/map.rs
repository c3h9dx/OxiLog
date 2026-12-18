//! Okno Mapa (map-view): schematyczna mapa świata w projekcji prostokątnej, pozycja własna
//! i korespondenta, droga po kole wielkim, terminator. Rysowanie na płótnie iced: ląd i obrysy
//! w pamięci podręcznej (przerysowanie tylko przy zmianie rozmiaru), noc i znaczniki przy
//! każdym rysowaniu, które przy otwartej Mapie następuje najrzadziej co minutę (D6).

use iced::widget::canvas::{self, Cache, Frame, Geometry, LineJoin, Path, Stroke, fill};
use iced::widget::{column, row, text};
use iced::{Color, Element, Fill, Point, Rectangle, Renderer, Size, Theme, mouse};

use hlog_core::geo::{self, LatLon};

use crate::app::{App, Message, unix_now};
use crate::worldmap;

/// Największy prostokąt 2:1 w obszarze, wyśrodkowany w poziomie, przy górnej krawędzi.
fn fit_2_to_1(area: Size) -> Rectangle {
    let w = area.width.min(area.height * 2.0).max(0.0);
    Rectangle::new(Point::new((area.width - w) / 2.0, 0.0), Size::new(w, w / 2.0))
}

#[derive(Clone, Copy)]
struct Projection(Rectangle);

impl Projection {
    fn pos(self, lon: f64, lat: f64) -> Point {
        let r = self.0;
        Point::new(
            r.x + ((lon + 180.0) / 360.0) as f32 * r.width,
            r.y + ((90.0 - lat) / 180.0) as f32 * r.height,
        )
    }
    fn at(self, p: LatLon) -> Point {
        self.pos(p.lon, p.lat)
    }
}

struct MapCanvas<'a> {
    cache: &'a Cache,
    me: Option<LatLon>,
    dx: Option<LatLon>,
}

impl canvas::Program<Message> for MapCanvas<'_> {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, theme: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let p = theme.extended_palette();
        let rect = fit_2_to_1(bounds.size());
        let proj = Projection(rect);
        let border = Color { a: 0.45, ..p.background.base.text };
        let base = self.cache.draw(renderer, bounds.size(), |frame| {
            frame.fill_rectangle(rect.position(), rect.size(), p.background.base.color);
            let world = worldmap::world();
            let pts: Vec<Point> = world.points.iter().map(|[lon, lat]| proj.pos(f64::from(*lon), f64::from(*lat))).collect();
            let land = Path::new(|b| {
                for t in world.indices.chunks(3) {
                    b.move_to(pts[t[0] as usize]);
                    b.line_to(pts[t[1] as usize]);
                    b.line_to(pts[t[2] as usize]);
                    b.close();
                }
            });
            frame.fill(&land, fill::Fill { style: canvas::Style::Solid(p.background.strong.color), rule: fill::Rule::NonZero });
            let borders = Path::new(|b| {
                for r in &world.rings {
                    let ring = &pts[r.clone()];
                    b.move_to(ring[0]);
                    for q in &ring[1..] {
                        b.line_to(*q);
                    }
                    b.close();
                }
            });
            frame.stroke(&borders, Stroke::default().with_width(0.7).with_color(border).with_line_join(LineJoin::Round));
        });

        let mut f = Frame::new(renderer, bounds.size());
        // Terminator: czworokąty między punktami granicy nocy co 1° długości.
        let sun = geo::sun_position(unix_now());
        let night = Path::new(|b| {
            let mut prev: Option<(f64, (f64, f64))> = None;
            for lon in (-180..=180).map(f64::from) {
                let span = geo::night_span(&sun, lon);
                if let (Some((lon0, (lo0, hi0))), Some((lo1, hi1))) = (prev, span) {
                    b.move_to(proj.pos(lon0, lo0));
                    b.line_to(proj.pos(lon0, hi0));
                    b.line_to(proj.pos(lon, hi1));
                    b.line_to(proj.pos(lon, lo1));
                    b.close();
                }
                prev = span.map(|s| (lon, s));
            }
        });
        let night_alpha = if p.is_dark { 110.0 } else { 70.0 } / 255.0;
        f.fill(&night, Color { a: night_alpha, ..Color::BLACK });

        if let (Some(a), Some(b)) = (self.me, self.dx) {
            // Droga po kole wielkim; przejście przez południk 180° dzieli linię.
            let path = Path::new(|bld| {
                let mut prev: Option<LatLon> = None;
                for q in geo::great_circle(a, b, 96) {
                    match prev {
                        Some(pq) if (pq.lon - q.lon).abs() <= 180.0 => bld.line_to(proj.at(q)),
                        _ => bld.move_to(proj.at(q)),
                    }
                    prev = Some(q);
                }
            });
            f.stroke(&path, Stroke::default().with_width(1.5).with_color(p.danger.base.color));
        }
        for (pos, color) in [(self.me, p.primary.base.color), (self.dx, p.danger.base.color)] {
            if let Some(q) = pos {
                let c = Path::circle(proj.at(q), 4.5);
                f.fill(&c, color);
                f.stroke(&c, Stroke::default().with_width(1.5).with_color(Color::WHITE));
            }
        }
        f.stroke_rectangle(rect.position(), rect.size(), Stroke::default().with_width(0.7).with_color(border));
        vec![base, f.into_geometry()]
    }
}

/// Współrzędne do opisu tekstowego, np. „49.50° N, 21.00° E”.
fn format_pos(p: LatLon) -> String {
    let ns = if p.lat >= 0.0 { "N" } else { "S" };
    let ew = if p.lon >= 0.0 { "E" } else { "W" };
    format!("{:.2}° {ns}, {:.2}° {ew}", p.lat.abs(), p.lon.abs())
}

pub fn map_window(app: &App) -> Element<'_, Message> {
    let Some(log) = &app.core.log else { return column![].into() };
    let profile = log.active_profile();
    let me = profile.and_then(|p| geo::station_position(&p.station));
    let dx_grid = log.entry.grid.trim().to_uppercase();
    let dx = geo::grid_center(&dx_grid);

    let me_text = match (me, profile) {
        (Some(pos), Some(p)) => {
            let grid = p.station.text("my_grid").map(|g| format!("{g}, ")).unwrap_or_default();
            tr!("map-me", profile = p.name.as_str(), position = format!("{grid}{}", format_pos(pos)))
        }
        _ => tr!("map-me-unknown"),
    };
    let dx_text = dx.map_or_else(|| tr!("map-dx-none"), |p| tr!("map-dx", grid = dx_grid.as_str(), position = format_pos(p)));
    let dot = |dx: bool| {
        text("●").style(move |t: &Theme| {
            let p = t.extended_palette();
            text::Style { color: Some(if dx { p.danger.base.color } else { p.primary.base.color }) }
        })
    };
    let mut col = column![
        canvas::Canvas::new(MapCanvas { cache: &app.map_cache, me, dx }).width(Fill).height(Fill),
        row![dot(false), text(me_text)].spacing(6),
        row![dot(true), text(dx_text)].spacing(6),
    ]
    .spacing(4)
    .padding(6);
    if let (Some(a), Some(b)) = (me, dx) {
        let (az, km) = geo::bearing_distance(a, b);
        col = col.push(text(tr!("map-path", azimuth = format!("{az:.0}"), distance = format!("{km:.0}"))));
    }
    col.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapa_2_do_1_w_oknie() {
        let r = fit_2_to_1(Size::new(1000.0, 300.0));
        assert_eq!(r, Rectangle::new(Point::new(200.0, 0.0), Size::new(600.0, 300.0)));
        let r = fit_2_to_1(Size::new(400.0, 900.0));
        assert_eq!(r, Rectangle::new(Point::new(0.0, 0.0), Size::new(400.0, 200.0)));
    }

    #[test]
    fn rzut_prostokatny() {
        let p = Projection(Rectangle::new(Point::ORIGIN, Size::new(360.0, 180.0)));
        assert_eq!(p.pos(-180.0, 90.0), Point::new(0.0, 0.0));
        assert_eq!(p.pos(0.0, 0.0), Point::new(180.0, 90.0));
        assert_eq!(p.pos(180.0, -90.0), Point::new(360.0, 180.0));
    }

    #[test]
    fn opis_wspolrzednych() {
        assert_eq!(format_pos(LatLon::new(49.5, 21.0)), "49.50° N, 21.00° E");
        assert_eq!(format_pos(LatLon::new(-33.9, -70.65)), "33.90° S, 70.65° W");
    }
}
