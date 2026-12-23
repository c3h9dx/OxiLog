//! Okno Mapa (map-view): schematyczna mapa świata w projekcji prostokątnej, pozycja własna
//! i korespondenta, droga po kole wielkim, terminator. Rysowanie na płótnie iced: ląd i obrysy
//! w pamięci podręcznej (przerysowanie przy zmianie rozmiaru lub kolorów podkładu), noc i znaczniki przy
//! każdym rysowaniu, które przy otwartej Mapie następuje najrzadziej co minutę (D6).

use std::cell::Cell;

use iced::advanced::text::{self as atext, Paragraph as _};
use iced::widget::canvas::{self, Cache, Frame, Geometry, LineJoin, Path, Stroke, fill};
use iced::{Color, Element, Fill, Font, Pixels, Point, Rectangle, Renderer, Size, Theme, alignment, mouse};

use oxilog_core::StationValues;
use oxilog_core::geo::{self, LatLon};

use crate::app::{App, Message, unix_now};
use crate::worldmap;

/// Najmniejsza mapa: mieści napis z azymutem i odległością (D4).
pub const MAP_MIN: Size = Size::new(300.0, 150.0);
/// Odstęp napisu od krawędzi mapy i wewnętrzny margines jego tła.
const LABEL_GAP: f32 = 6.0;
const LABEL_PAD: f32 = 3.0;
const LABEL_SIZE: f32 = 13.0;

/// Największy prostokąt 2:1 w obszarze, wyśrodkowany w obu osiach (D1).
fn fit_2_to_1(area: Size) -> Rectangle {
    let w = area.width.min(area.height * 2.0).max(0.0);
    let h = w / 2.0;
    Rectangle::new(Point::new((area.width - w) / 2.0, (area.height - h) / 2.0), Size::new(w, h))
}

/// Pozycja korespondenta; `approx`: środek kraju DXCC zamiast lokatora (add-dxcc D6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DxPos {
    pub pos: LatLon,
    pub approx: bool,
}

/// Pozycja własnej stacji (z wartości aktywnego profilu) i korespondenta: środek lokatora,
/// a bez poprawnego lokatora środek kraju DXCC ze znaku (przybliżona).
fn positions_of(station: Option<&StationValues>, dx_grid: &str, entity: Option<LatLon>) -> (Option<LatLon>, Option<DxPos>) {
    let dx = match geo::grid_center(dx_grid) {
        Some(pos) => Some(DxPos { pos, approx: false }),
        None => entity.map(|pos| DxPos { pos, approx: true }),
    };
    (station.and_then(geo::station_position), dx)
}

/// Pozycje własna i korespondenta, wspólne dla Mapy i New QSO (D3).
pub fn positions(app: &App) -> (Option<LatLon>, Option<DxPos>) {
    let Some(log) = &app.core.log else { return (None, None) };
    let entity = app.dxcc_list().and_then(|c| c.lookup(log.entry.call.trim())).map(|i| i.pos);
    positions_of(log.active_profile().map(|p| &p.station), &log.entry.grid, entity)
}

/// Napis z azymutem poprzedzony „≈”, gdy pozycja korespondenta jest przybliżona.
pub fn approx_label(dx: Option<DxPos>, label: String) -> String {
    if dx.is_some_and(|d| d.approx) { format!("≈ {label}") } else { label }
}

/// Azymut w pełnych stopniach (0–359), gdy znane są obie pozycje.
pub fn azimuth(me: Option<LatLon>, dx: Option<LatLon>) -> Option<u16> {
    let (az, _) = geo::bearing_distance(me?, dx?);
    Some((az.round() as u16) % 360)
}

/// Rzut prostokątny; prostokąt zajmuje na płótnie cały świat (może wychodzić poza płótno).
#[derive(Clone, Copy)]
pub(crate) struct Projection(pub Rectangle);

impl Projection {
    pub fn pos(self, lon: f64, lat: f64) -> Point {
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

/// Linia drogi po kole wielkim; przejście przez południk 180° dzieli linię.
fn route(proj: Projection, points: Vec<LatLon>) -> Path {
    Path::new(|bld| {
        let mut prev: Option<LatLon> = None;
        for q in points {
            match prev {
                Some(pq) if (pq.lon - q.lon).abs() <= 180.0 => bld.line_to(proj.at(q)),
                _ => bld.move_to(proj.at(q)),
            }
            prev = Some(q);
        }
    })
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct BaseColors {
    water: Color,
    land: Color,
    pub border: Color,
}

impl BaseColors {
    pub fn from_theme(theme: &Theme) -> Self {
        let background = theme.extended_palette().background;
        Self {
            water: background.base.color,
            land: background.strong.color,
            border: Color { a: 0.45, ..background.base.text },
        }
    }
}

#[derive(Default)]
pub struct MapCache {
    geometry: Cache,
    colors: Cell<Option<BaseColors>>,
}

impl MapCache {
    fn for_colors(&self, colors: BaseColors) -> &Cache {
        if self.colors.replace(Some(colors)) != Some(colors) {
            self.geometry.clear();
        }
        &self.geometry
    }
}

struct MapCanvas<'a> {
    cache: &'a MapCache,
    me: Option<LatLon>,
    dx: Option<LatLon>,
    /// Napis z azymutem i odległością (lewy dolny róg), gdy znane są obie pozycje.
    path: Option<String>,
    /// Indeks K i SFI (prawy dolny róg); drugi element: tekst stonowany (dane nieaktualne).
    weather: Option<String>,
}

/// Podkład: woda, ląd i granice państw w podanym rzucie, bez trójkątów i obrysów poza płótnem.
pub(crate) fn draw_world(frame: &mut Frame, proj: Projection, colors: BaseColors) {
    frame.fill_rectangle(proj.0.position(), proj.0.size(), colors.water);
    let world = worldmap::world();
    let pts: Vec<Point> = world.points.iter().map(|[lon, lat]| proj.pos(f64::from(*lon), f64::from(*lat))).collect();
    let area = Rectangle::with_size(frame.size());
    // Prostokąt opisany na punktach styka się z płótnem.
    let visible = |shape: &mut dyn Iterator<Item = Point>| {
        let (lo, hi) = shape.fold((Point::new(f32::MAX, f32::MAX), Point::new(f32::MIN, f32::MIN)), |(lo, hi), q| {
            (Point::new(lo.x.min(q.x), lo.y.min(q.y)), Point::new(hi.x.max(q.x), hi.y.max(q.y)))
        });
        lo.x <= area.width && lo.y <= area.height && hi.x >= 0.0 && hi.y >= 0.0
    };
    let land = Path::new(|b| {
        for t in world.indices.chunks(3).filter(|t| visible(&mut t.iter().map(|i| pts[*i as usize]))) {
            b.move_to(pts[t[0] as usize]);
            b.line_to(pts[t[1] as usize]);
            b.line_to(pts[t[2] as usize]);
            b.close();
        }
    });
    frame.fill(&land, fill::Fill { style: canvas::Style::Solid(colors.land), rule: fill::Rule::NonZero });
    let borders = Path::new(|b| {
        for ring in world.rings.iter().map(|r| &pts[r.clone()]).filter(|ring| visible(&mut ring.iter().copied())) {
            b.move_to(ring[0]);
            for q in &ring[1..] {
                b.line_to(*q);
            }
            b.close();
        }
    });
    frame.stroke(&borders, Stroke::default().with_width(0.7).with_color(colors.border).with_line_join(LineJoin::Round));
}

/// Rozmiar napisu razem z tłem.
fn label_size(label: &str) -> Size {
    let size = <Renderer as atext::Renderer>::Paragraph::with_text(atext::Text {
        content: label,
        bounds: Size::INFINITE,
        size: Pixels(LABEL_SIZE),
        line_height: atext::LineHeight::default(),
        font: Font::DEFAULT,
        align_x: atext::Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: atext::Shaping::Advanced,
        wrapping: atext::Wrapping::None,
    })
    .min_bounds();
    Size::new(size.width + 2.0 * LABEL_PAD, size.height + 2.0 * LABEL_PAD)
}

/// Które napisy mieszczą się na mapie, z odstępami od krawędzi i między sobą: najpierw azymut
/// z odległością, potem pogoda kosmiczna (keep-main-window-size D4).
fn labels_shown(map: Size, path: Option<Size>, weather: Option<Size>) -> (bool, bool) {
    let fits = |width: f32, height: f32| width + 2.0 * LABEL_GAP <= map.width && height + 2.0 * LABEL_GAP <= map.height;
    let path_shown = path.is_some_and(|p| fits(p.width, p.height));
    let taken = path.map_or(0.0, |p| p.width + LABEL_GAP);
    let weather_shown = (path_shown || path.is_none()) && weather.is_some_and(|w| fits(taken + w.width, w.height));
    (path_shown, weather_shown)
}

/// Napis w dolnym rogu mapy na półprzezroczystym tle (D2): lewym albo prawym (`right`).
pub(crate) fn draw_label(f: &mut Frame, map: Rectangle, right: bool, label: &str, muted: bool, p: &iced::theme::palette::Extended) {
    let bg = label_size(label);
    let x = if right { map.x + map.width - LABEL_GAP - bg.width } else { map.x + LABEL_GAP };
    let at = Point::new(x, map.y + map.height - LABEL_GAP - bg.height);
    f.fill_rectangle(at, bg, Color { a: 0.75, ..p.background.base.color });
    let text = p.background.base.text;
    f.fill_text(canvas::Text {
        content: label.to_owned(),
        position: Point::new(at.x + LABEL_PAD, at.y + LABEL_PAD),
        color: if muted { Color { a: 0.55, ..text } } else { text },
        size: Pixels(LABEL_SIZE),
        font: Font::DEFAULT,
        shaping: atext::Shaping::Advanced,
        ..Default::default()
    });
}

impl canvas::Program<Message> for MapCanvas<'_> {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, theme: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let p = theme.extended_palette();
        let rect = fit_2_to_1(bounds.size());
        let proj = Projection(rect);
        let colors = BaseColors::from_theme(theme);
        let base = self.cache.for_colors(colors).draw(renderer, bounds.size(), |frame| {
            draw_world(frame, proj, colors);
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
            // Long path pod short path, bez napisu (D5).
            f.stroke(&route(proj, geo::long_path(a, b, 256)), Stroke::default().with_width(1.5).with_color(p.primary.base.color));
            f.stroke(&route(proj, geo::great_circle(a, b, 96)), Stroke::default().with_width(1.5).with_color(p.danger.base.color));
        }
        for (pos, color) in [(self.me, p.primary.base.color), (self.dx, p.danger.base.color)] {
            if let Some(q) = pos {
                let c = Path::circle(proj.at(q), 4.5);
                f.fill(&c, color);
                f.stroke(&c, Stroke::default().with_width(1.5).with_color(Color::WHITE));
            }
        }
        let (path_shown, weather_shown) = labels_shown(rect.size(), self.path.as_deref().map(label_size), self.weather.as_deref().map(label_size));
        if let Some(label) = self.path.as_deref().filter(|_| path_shown) {
            draw_label(&mut f, rect, false, label, false, p);
        }
        if let Some(label) = self.weather.as_deref().filter(|_| weather_shown) {
            draw_label(&mut f, rect, true, label, false, p);
        }
        f.stroke_rectangle(rect.position(), rect.size(), Stroke::default().with_width(0.7).with_color(colors.border));
        vec![base, f.into_geometry()]
    }
}

/// Mapa na cały obszar okna; informacje tylko na płótnie (D1).
pub fn map_window(app: &App) -> Element<'_, Message> {
    let (me, dx_pos) = positions(app);
    let dx = dx_pos.map(|d| d.pos);
    let path = me.zip(dx).map(|(a, b)| {
        let (az, km) = geo::bearing_distance(a, b);
        approx_label(dx_pos, tr!("map-path", azimuth = format!("{:.0}", az.round() % 360.0), distance = format!("{km:.0}")))
    });
    let weather = app.space_weather.as_ref().and_then(|sw| crate::space_weather::label(sw, unix_now()));
    canvas::Canvas::new(MapCanvas { cache: &app.map_cache, me, dx, path, weather }).width(Fill).height(Fill).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_podkladu_sledzi_zmiany_motywu() {
        use iced::advanced::renderer::Headless;
        let renderer = iced::futures::executor::block_on(Renderer::new(Font::DEFAULT, Pixels(13.0), Some("tiny-skia"))).unwrap();
        let cache = MapCache::default();
        let mut draws = 0;
        for (theme, expected) in [(Theme::Light, 1), (Theme::Dark, 2), (Theme::Dark, 2), (Theme::Light, 3)] {
            let colors = BaseColors::from_theme(&theme);
            cache.for_colors(colors).draw(&renderer, MAP_MIN, |_| draws += 1);
            assert_eq!(draws, expected);
        }
    }

    #[test]
    fn szerokie_okno() {
        // 900 × 300: mapa 600 × 300 na całą wysokość, pasy po 150 px po bokach.
        let r = fit_2_to_1(Size::new(900.0, 300.0));
        assert_eq!(r, Rectangle::new(Point::new(150.0, 0.0), Size::new(600.0, 300.0)));
    }

    #[test]
    fn wysokie_okno() {
        // 400 × 400: mapa 400 × 200 na całą szerokość, pasy po 100 px nad i pod.
        let r = fit_2_to_1(Size::new(400.0, 400.0));
        assert_eq!(r, Rectangle::new(Point::new(0.0, 100.0), Size::new(400.0, 200.0)));
    }

    fn station(grid: Option<&str>) -> StationValues {
        let mut s = StationValues::default();
        if let Some(g) = grid {
            s.set("my_grid", g).expect("poprawny lokator");
        }
        s
    }

    #[test]
    fn pozycje_i_azymut() {
        let home = station(Some("JO90"));
        let (me, dx) = positions_of(Some(&home), "jo62", None);
        let dx = dx.map(|d| d.pos);
        assert_eq!(me, Some(LatLon::new(50.5, 19.0)));
        assert_eq!(dx, Some(LatLon::new(52.5, 13.0)));
        let az = azimuth(me, dx).expect("azymut");
        assert!((298..=302).contains(&az), "azymut {az}");
        let (_, km) = geo::bearing_distance(me.unwrap(), dx.unwrap());
        assert!((km - 471.0).abs() < 5.0, "odległość {km}");
        // Niepełny lokator: brak korespondenta, brak azymutu.
        let (me, dx) = positions_of(Some(&home), "JO6", None);
        let dx = dx.map(|d| d.pos);
        assert_eq!(dx, None);
        assert_eq!(azimuth(me, dx), None);
        // Profil bez pozycji albo brak profilu: brak własnej stacji, brak azymutu.
        for st in [Some(station(None)), None] {
            let (me, dx) = positions_of(st.as_ref(), "JO62", None);
            let dx = dx.map(|d| d.pos);
            assert_eq!(me, None);
            assert!(dx.is_some());
            assert_eq!(azimuth(me, dx), None);
        }
    }

    /// Lokator ma pierwszeństwo, potem środek kraju DXCC (przybliżenie „≈”), potem brak.
    #[test]
    fn pozycja_z_kraju_dxcc() {
        let home = station(Some("JO90"));
        let japan = LatLon::new(36.4, 138.38);
        let (_, dx) = positions_of(Some(&home), "PM95", Some(japan));
        assert_eq!(dx.map(|d| d.approx), Some(false), "lokator przed krajem");
        assert_ne!(dx.map(|d| d.pos), Some(japan));
        let (me, dx) = positions_of(Some(&home), "", Some(japan));
        assert_eq!(dx, Some(DxPos { pos: japan, approx: true }));
        assert!(azimuth(me, dx.map(|d| d.pos)).is_some());
        assert_eq!(positions_of(Some(&home), "JO6", None).1, None, "ani lokatora, ani kraju");
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        assert_eq!(approx_label(dx, tr!("entry-azimuth", azimuth = 33u16)), "≈ Az 33°");
        assert_eq!(approx_label(Some(DxPos { pos: japan, approx: false }), "Az 33°".into()), "Az 33°");
        // Japonia z listy krajów: JA1ABC bez lokatora.
        let cty = oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap();
        let ja = cty.lookup("JA1ABC").map(|i| i.pos);
        assert_eq!(positions_of(Some(&home), "", ja).1.map(|d| d.approx), Some(true));
    }

    #[test]
    fn format_azymutu() {
        for lang in crate::i18n::Lang::ALL {
            crate::i18n::set_lang(lang);
            assert_eq!(tr!("entry-azimuth", azimuth = 300u16), "Az 300°");
            assert_eq!(tr!("map-path", azimuth = "300", distance = "471"), "300° · 471 km");
        }
        // Zaokrąglenie do pełnych stopni, 359,6° to 0°.
        let north = LatLon::new(0.0, 0.0);
        assert_eq!(azimuth(Some(north), Some(LatLon::new(10.0, -0.07))), Some(0));
    }

    /// „Miejsce na jeden napis”, „Brak miejsca na napisy” i „Powiększenie mapy”.
    #[test]
    fn napisy_na_malej_mapie() {
        let (path, weather) = (Some(Size::new(120.0, 23.0)), Some(Size::new(150.0, 23.0)));
        let shown = |w: f32| labels_shown(Size::new(w, w / 2.0), path, weather);
        assert_eq!(shown(600.0), (true, true));
        assert_eq!(shown(288.0), (true, true), "z odstępami 3 × 6 px");
        assert_eq!(shown(287.0), (true, false));
        assert_eq!(shown(131.0), (false, false));
        assert_eq!(labels_shown(Size::new(170.0, 85.0), None, weather), (false, true), "sama pogoda");
        assert_eq!(labels_shown(Size::new(170.0, 30.0), path, weather), (false, false), "za niska mapa");
        assert_eq!(labels_shown(Size::new(600.0, 300.0), None, None), (false, false));
    }

    #[test]
    fn azymut_na_najmniejszej_mapie() {
        for lang in crate::i18n::Lang::ALL {
            crate::i18n::set_lang(lang);
            let path = format!("≈ {}", tr!("map-path", azimuth = "359", distance = "20015"));
            let weather = [
                tr!("map-space-weather-k", value = "9.0"),
                tr!("map-space-weather-a", value = "400"),
                tr!("map-space-weather-sfi", value = "400"),
            ]
            .join(" · ");
            let (path, weather) = (label_size(&path), label_size(&weather));
            assert!(labels_shown(MAP_MIN, Some(path), Some(weather)).0, "{path:?}");
        }
    }

    #[test]
    fn rzut_prostokatny() {
        let p = Projection(Rectangle::new(Point::ORIGIN, Size::new(360.0, 180.0)));
        assert_eq!(p.pos(-180.0, 90.0), Point::new(0.0, 0.0));
        assert_eq!(p.pos(0.0, 0.0), Point::new(180.0, 90.0));
        assert_eq!(p.pos(180.0, -90.0), Point::new(360.0, 180.0));
    }
}
