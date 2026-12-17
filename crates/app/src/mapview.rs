//! Okno Mapa (map-view, zmiana add-map): schematyczna mapa świata w projekcji
//! prostokątnej, pozycja własna i korespondenta, droga po kole wielkim, terminator.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use eframe::egui::{self, Color32, Mesh, Pos2, Rect, Shape, Stroke, pos2, vec2};
use hlog_core::geo::{self, LatLon};

use crate::app::App;
use crate::worldmap;

/// Siatka lądu i obrysy przeliczone dla prostokąta mapy (design.md D5).
#[derive(Default)]
pub struct MapCache {
    key: Option<(Rect, bool)>,
    land: Arc<Mesh>,
    borders: Vec<Shape>,
}

/// Rzut prostokątny: długość na oś X, szerokość na oś Y.
#[derive(Clone, Copy)]
struct Projection(Rect);

impl Projection {
    fn pos(self, lon: f64, lat: f64) -> Pos2 {
        let r = self.0;
        pos2(
            r.left() + ((lon + 180.0) / 360.0) as f32 * r.width(),
            r.top() + ((90.0 - lat) / 180.0) as f32 * r.height(),
        )
    }
    fn at(self, p: LatLon) -> Pos2 {
        self.pos(p.lon, p.lat)
    }
}

/// Największy prostokąt 2:1 mieszczący się w `area`, wyśrodkowany w poziomie, przy górnej krawędzi.
fn fit_2_to_1(area: Rect) -> Rect {
    let w = area.width().min(area.height() * 2.0).max(0.0);
    Rect::from_min_size(pos2(area.center().x - w / 2.0, area.top()), vec2(w, w / 2.0))
}

/// Kolory mapy z motywu egui (design.md D5).
struct Colors {
    water: Color32,
    land: Color32,
    border: Stroke,
    night: Color32,
    me: Color32,
    dx: Color32,
}

impl Colors {
    fn from(v: &egui::Visuals) -> Self {
        Self {
            water: v.extreme_bg_color,
            land: v.widgets.inactive.bg_fill,
            border: Stroke::new(0.7, v.widgets.noninteractive.fg_stroke.color.gamma_multiply(0.45)),
            night: Color32::from_black_alpha(if v.dark_mode { 110 } else { 70 }),
            me: v.selection.bg_fill,
            dx: v.error_fg_color,
        }
    }
}

impl MapCache {
    fn update(&mut self, proj: Projection, colors: &Colors, dark: bool) {
        if self.key == Some((proj.0, dark)) {
            return;
        }
        let world = worldmap::world();
        let pts: Vec<Pos2> = world.points.iter().map(|[lon, lat]| proj.pos(f64::from(*lon), f64::from(*lat))).collect();
        let mut land = Mesh::default();
        for p in &pts {
            land.colored_vertex(*p, colors.land);
        }
        land.indices = world.indices.clone();
        self.borders = world
            .rings
            .iter()
            .flat_map(|r| split_at_reversals(&dedup_close(&pts[r.clone()])))
            .map(|line| Shape::line(line, colors.border))
            .collect();
        self.land = Arc::new(land);
        self.key = Some((proj.0, dark));
    }
}

/// Usuwa punkty leżące bliżej niż pół piksela od poprzedniego (także ostatni przy pierwszym):
/// egui rysuje odcinki zerowej długości w łamanej jako długie „szpilki”.
fn dedup_close(points: &[Pos2]) -> Vec<Pos2> {
    let mut out: Vec<Pos2> = Vec::with_capacity(points.len());
    for &p in points {
        if out.last().is_none_or(|q| q.distance(p) >= 0.5) {
            out.push(p);
        }
    }
    while out.len() > 1 && out[0].distance(out[out.len() - 1]) < 0.5 {
        out.pop();
    }
    out
}

/// Dzieli zamknięty obrys na otwarte łamane w miejscach ostrych zawróceń (wąskie cyple):
/// egui łączy odcinki pod takim kątem długą „szpilką” przez całą mapę.
fn split_at_reversals(ring: &[Pos2]) -> Vec<Vec<Pos2>> {
    let n = ring.len();
    if n < 3 {
        return if n == 2 { vec![ring.to_vec()] } else { Vec::new() };
    }
    let sharp = |i: usize| {
        let (a, b, c) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
        (b - a).normalized().dot((c - b).normalized()) < -0.9
    };
    // Zaczynamy od ostrego wierzchołka, jeśli jest, żeby nie łączyć końca z początkiem przez zawrócenie.
    let start = (0..n).find(|&i| sharp(i));
    let first = start.unwrap_or(0);
    let mut lines = Vec::new();
    let mut cur = vec![ring[first]];
    for k in 1..=n {
        let i = (first + k) % n;
        cur.push(ring[i]);
        if k == n || sharp(i) {
            lines.push(std::mem::replace(&mut cur, vec![ring[i]]));
        }
    }
    lines.retain(|l| l.len() >= 2);
    lines
}

fn unix_now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// Współrzędne do opisu tekstowego, np. „49.50° N, 21.00° E”.
fn format_pos(p: LatLon) -> String {
    let ns = if p.lat >= 0.0 { "N" } else { "S" };
    let ew = if p.lon >= 0.0 { "E" } else { "W" };
    format!("{:.2}° {ns}, {:.2}° {ew}", p.lat.abs(), p.lon.abs())
}

impl App {
    pub fn map_window(&mut self, ui: &mut egui::Ui) {
        let Some(log) = &self.log else { return };
        let profile = log.active_profile();
        let me = profile.and_then(|p| geo::station_position(&p.station));
        let me_desc = profile.map(|p| {
            let grid = p.station.text("my_grid").map(|g| format!("{g}, ")).unwrap_or_default();
            (p.name.clone(), grid)
        });
        let dx_grid = log.entry.grid.trim().to_uppercase();
        let dx = geo::grid_center(&dx_grid);

        // Opisy pod mapą: także dla czytnika ekranu (design.md D6).
        let row = ui.text_style_height(&egui::TextStyle::Body) + ui.spacing().item_spacing.y;
        let lines = 3.0;
        let area = ui.available_rect_before_wrap();
        let map_area = Rect::from_min_max(area.min, pos2(area.max.x, (area.max.y - lines * row - 6.0).max(area.min.y)));
        let rect = fit_2_to_1(map_area);
        let proj = Projection(rect);
        let colors = Colors::from(ui.visuals());
        self.map.update(proj, &colors, ui.visuals().dark_mode);

        let response = ui.allocate_rect(Rect::from_min_max(map_area.min, pos2(map_area.max.x, rect.bottom())), egui::Sense::hover());
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::new(egui::accesskit::Role::Image);
            info.label = Some(tr!("map-name"));
            info
        });
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, colors.water);
        painter.add(Shape::Mesh(Arc::clone(&self.map.land)));
        painter.extend(self.map.borders.iter().cloned());

        // Terminator: trapezy między punktami granicy nocy co 1° długości (design.md D5).
        let sun = geo::sun_position(unix_now());
        let mut night = Mesh::default();
        let mut prev: Option<(f64, (f64, f64))> = None;
        for lon in (-180..=180).map(f64::from) {
            let span = geo::night_span(&sun, lon);
            if let (Some((lon0, (lo0, hi0))), Some((lo1, hi1))) = (prev, span) {
                let base = night.vertices.len() as u32;
                for p in [proj.pos(lon0, lo0), proj.pos(lon0, hi0), proj.pos(lon, hi1), proj.pos(lon, lo1)] {
                    night.colored_vertex(p, colors.night);
                }
                night.add_triangle(base, base + 1, base + 2);
                night.add_triangle(base, base + 2, base + 3);
            }
            prev = span.map(|s| (lon, s));
        }
        painter.add(Shape::mesh(night));

        if let (Some(a), Some(b)) = (me, dx) {
            // Droga po kole wielkim; przejście przez południk 180° dzieli linię.
            let mut part: Vec<Pos2> = Vec::new();
            let mut prev: Option<LatLon> = None;
            let stroke = Stroke::new(1.5, colors.dx);
            for p in geo::great_circle(a, b, 96) {
                if prev.is_some_and(|q| (q.lon - p.lon).abs() > 180.0) {
                    painter.add(Shape::line(std::mem::take(&mut part), stroke));
                }
                part.push(proj.at(p));
                prev = Some(p);
            }
            painter.add(Shape::line(part, stroke));
        }
        let marker = |p: LatLon, color: Color32| {
            painter.circle(proj.at(p), 4.5, color, Stroke::new(1.5, Color32::WHITE));
        };
        if let Some(p) = me {
            marker(p, colors.me);
        }
        if let Some(p) = dx {
            marker(p, colors.dx);
        }
        painter.rect_stroke(rect, 0.0, colors.border, egui::StrokeKind::Inside);

        // Opisy tekstowe.
        let me_text = match (me, me_desc) {
            (Some(p), Some((profile, grid))) => {
                tr!("map-me", profile = profile.as_str(), position = format!("{grid}{}", format_pos(p)))
            }
            _ => tr!("map-me-unknown"),
        };
        let dx_text = dx.map_or_else(
            || tr!("map-dx-none"),
            |p| tr!("map-dx", grid = dx_grid.as_str(), position = format_pos(p)),
        );
        // Kolorowa kropka jak znacznik na mapie, tekst w zwykłym kolorze (czytelność).
        for (text, color) in [(me_text, colors.me), (dx_text, colors.dx)] {
            ui.horizontal(|ui| {
                // Kropka rysowana, nie tekstem: czytnik ekranu czyta tylko opis.
                let (dot, _) = ui.allocate_exact_size(vec2(10.0, row), egui::Sense::hover());
                ui.painter().circle_filled(dot.center(), 4.0, color);
                ui.label(text);
            });
        }
        if let (Some(a), Some(b)) = (me, dx) {
            let (az, km) = geo::bearing_distance(a, b);
            ui.label(tr!("map-path", azimuth = format!("{az:.0}"), distance = format!("{km:.0}")));
        }

        // Terminator przesuwa się z czasem: przerysowanie na początku następnej minuty (D5).
        let secs = 60 - unix_now().rem_euclid(60) as u64;
        ui.ctx().request_repaint_after(Duration::from_secs(secs.max(1)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapa_2_do_1_w_oknie() {
        let r = fit_2_to_1(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 300.0)));
        assert_eq!(r.size(), vec2(600.0, 300.0));
        assert_eq!(r.min, pos2(200.0, 0.0));
        let r = fit_2_to_1(Rect::from_min_size(pos2(10.0, 10.0), vec2(400.0, 900.0)));
        assert_eq!(r.size(), vec2(400.0, 200.0));
        assert_eq!(r.min, pos2(10.0, 10.0));
    }

    #[test]
    fn podzial_obrysu_na_zawroceniach() {
        // Kwadrat: brak zawróceń, jedna zamknięta łamana (5 punktów, ostatni = pierwszy).
        let sq = [pos2(0.0, 0.0), pos2(10.0, 0.0), pos2(10.0, 10.0), pos2(0.0, 10.0)];
        let l = split_at_reversals(&sq);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].len(), 5);
        // Wąski cypel: zawrócenie w (20, 0.1) dzieli obrys tak, że ten punkt kończy jedną łamaną i zaczyna następną.
        let spit = [pos2(0.0, 0.0), pos2(20.0, 0.1), pos2(0.0, 0.2), pos2(0.0, 10.0)];
        let l = split_at_reversals(&spit);
        assert!(l.iter().all(|line| line.windows(3).all(|w| (w[1] - w[0]).normalized().dot((w[2] - w[1]).normalized()) >= -0.9)));
        assert_eq!(l.iter().map(|line| line.len() - 1).sum::<usize>(), 4, "wszystkie odcinki obrysu");
    }

    #[test]
    fn usuniecie_punktow_zbyt_bliskich() {
        let p = |x: f32| pos2(x, 0.0);
        assert_eq!(dedup_close(&[p(0.0), p(0.1), p(5.0), p(5.2), p(10.0), p(0.3)]), vec![p(0.0), p(5.0), p(10.0)]);
        assert_eq!(dedup_close(&[p(1.0), p(1.0)]), vec![p(1.0)]);
    }

    #[test]
    fn rzut_prostokatny() {
        let p = Projection(Rect::from_min_size(pos2(0.0, 0.0), vec2(360.0, 180.0)));
        assert_eq!(p.pos(-180.0, 90.0), pos2(0.0, 0.0));
        assert_eq!(p.pos(0.0, 0.0), pos2(180.0, 90.0));
        assert_eq!(p.pos(180.0, -90.0), pos2(360.0, 180.0));
    }

    #[test]
    fn opis_wspolrzednych() {
        assert_eq!(format_pos(LatLon::new(49.5, 21.0)), "49.50° N, 21.00° E");
        assert_eq!(format_pos(LatLon::new(-33.9, -70.65)), "33.90° S, 70.65° W");
    }
}
