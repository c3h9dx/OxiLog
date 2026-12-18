//! Obliczenia geograficzne okna Mapa (add-map, design.md D3): lokator Maidenhead,
//! pozycja stacji, kierunek i odległość, położenie Słońca i terminator.
//!
//! Funkcje bez stanu i bez UI. Czas podaje wywołujący (sekundy od 1970-01-01 UTC),
//! więc wyniki są powtarzalne w testach.

use crate::logbook::is_maidenhead;
use crate::values::{StationValues, Value};

/// Średni promień Ziemi w kilometrach.
pub const EARTH_RADIUS_KM: f64 = 6371.0;

/// Punkt na Ziemi w stopniach: szerokość (+ północ) i długość (+ wschód).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatLon {
    pub lat: f64,
    pub lon: f64,
}

impl LatLon {
    pub const fn new(lat: f64, lon: f64) -> Self {
        Self { lat, lon }
    }
}

/// Środek pola lokatora Maidenhead (2, 4, 6 albo 8 znaków, wielkość liter dowolna).
/// Niepoprawny lub pusty lokator daje `None`.
pub fn grid_center(grid: &str) -> Option<LatLon> {
    let g = grid.trim().to_uppercase();
    if !is_maidenhead(&g) {
        return None;
    }
    let b = g.as_bytes();
    // Rozmiary kolejnych poziomów (długość, szerokość) w stopniach.
    const SIZES: [(f64, f64); 4] = [(20.0, 10.0), (2.0, 1.0), (5.0 / 60.0, 2.5 / 60.0), (0.5 / 60.0, 0.25 / 60.0)];
    let (mut lon, mut lat) = (-180.0, -90.0);
    let mut last = SIZES[0];
    for (i, pair) in b.chunks(2).enumerate() {
        let base = if i % 2 == 0 { b'A' } else { b'0' };
        let (w, h) = SIZES[i];
        lon += f64::from(pair[0] - base) * w;
        lat += f64::from(pair[1] - base) * h;
        last = (w, h);
    }
    Some(LatLon::new(lat + last.1 / 2.0, lon + last.0 / 2.0))
}

/// Pozycja stacji z pól profilu (map-view): współrzędne `my_lat` i `my_lon` mają
/// pierwszeństwo, potem środek lokatora `my_grid`.
pub fn station_position(station: &StationValues) -> Option<LatLon> {
    let real = |c| match station.get(c) {
        Some(Value::Real(v)) => Some(*v),
        Some(Value::Integer(v)) => Some(*v as f64),
        _ => None,
    };
    match (real("my_lat"), real("my_lon")) {
        (Some(lat), Some(lon)) => Some(LatLon::new(lat, lon)),
        _ => station.text("my_grid").and_then(grid_center),
    }
}

/// Azymut początkowy (stopnie od północy, 0–360, krótka droga) i odległość
/// po kole wielkim (km) z punktu `from` do `to`.
pub fn bearing_distance(from: LatLon, to: LatLon) -> (f64, f64) {
    let (f1, f2) = (from.lat.to_radians(), to.lat.to_radians());
    let dl = (to.lon - from.lon).to_radians();
    let a = ((f2 - f1) / 2.0).sin().powi(2) + f1.cos() * f2.cos() * (dl / 2.0).sin().powi(2);
    let dist = 2.0 * EARTH_RADIUS_KM * a.sqrt().min(1.0).asin();
    let y = dl.sin() * f2.cos();
    let x = f1.cos() * f2.sin() - f1.sin() * f2.cos() * dl.cos();
    let az = y.atan2(x).to_degrees().rem_euclid(360.0);
    (az, dist)
}

/// Punkty drogi po kole wielkim z `from` do `to` (krótka droga), `segments` + 1 punktów
/// razem z końcami. Dla punktów pokrywających się albo antypodalnych (droga nieokreślona)
/// zwraca same końce.
pub fn great_circle(from: LatLon, to: LatLon, segments: usize) -> Vec<LatLon> {
    let vec = |p: LatLon| {
        let (f, l) = (p.lat.to_radians(), p.lon.to_radians());
        [f.cos() * l.cos(), f.cos() * l.sin(), f.sin()]
    };
    let (a, b) = (vec(from), vec(to));
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    let d = dot.acos();
    if segments == 0 || d < 1e-9 || d > std::f64::consts::PI - 1e-9 {
        return vec![from, to];
    }
    (0..=segments)
        .map(|i| {
            let f = i as f64 / segments as f64;
            let (ka, kb) = (((1.0 - f) * d).sin() / d.sin(), (f * d).sin() / d.sin());
            let v = [0, 1, 2].map(|k| ka * a[k] + kb * b[k]);
            LatLon::new(v[2].atan2(v[0].hypot(v[1])).to_degrees(), v[1].atan2(v[0]).to_degrees())
        })
        .collect()
}

/// Punkty długiej drogi (long path) po kole wielkim z `from` do `to`: w kierunku przeciwnym
/// do krótkiej, kąt 2π − d; `segments` + 1 punktów razem z końcami. Dla punktów pokrywających
/// się albo antypodalnych (droga nieokreślona) zwraca pusty wektor.
pub fn long_path(from: LatLon, to: LatLon, segments: usize) -> Vec<LatLon> {
    let vec = |p: LatLon| {
        let (f, l) = (p.lat.to_radians(), p.lon.to_radians());
        [f.cos() * l.cos(), f.cos() * l.sin(), f.sin()]
    };
    let (a, b) = (vec(from), vec(to));
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    let d = dot.acos();
    if segments == 0 || d < 1e-9 || d > std::f64::consts::PI - 1e-9 {
        return Vec::new();
    }
    // Wektor jednostkowy prostopadły do `a` w płaszczyźnie koła wielkiego, w stronę `b`.
    let u = [0, 1, 2].map(|k| (b[k] - dot * a[k]) / d.sin());
    let span = 2.0 * std::f64::consts::PI - d;
    (0..=segments)
        .map(|i| {
            // Kąt ujemny: od `a` w stronę przeciwną do `b`; −(2π − d) ≡ d, czyli `b`.
            let t = -span * i as f64 / segments as f64;
            let v = [0, 1, 2].map(|k| t.cos() * a[k] + t.sin() * u[k]);
            LatLon::new(v[2].atan2(v[0].hypot(v[1])).to_degrees(), v[1].atan2(v[0]).to_degrees())
        })
        .collect()
}

/// Położenie Słońca: deklinacja i punkt podsłoneczny.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sun {
    /// Deklinacja w stopniach.
    pub declination: f64,
    /// Punkt, nad którym Słońce jest w zenicie.
    pub subsolar: LatLon,
}

/// Położenie Słońca w chwili `unix_secs` (uproszczony algorytm NOAA, dokładność około 0,1°).
pub fn sun_position(unix_secs: i64) -> Sun {
    // Dni od epoki J2000.0 (2000-01-01 12:00 UTC).
    let n = unix_secs as f64 / 86_400.0 - 10_957.5;
    let mean_lon = (280.460 + 0.985_647_4 * n).rem_euclid(360.0);
    let anomaly = (357.528 + 0.985_600_3 * n).rem_euclid(360.0).to_radians();
    let ecl_lon = (mean_lon + 1.915 * anomaly.sin() + 0.020 * (2.0 * anomaly).sin()).to_radians();
    let obliquity = (23.439 - 0.000_000_4 * n).to_radians();
    let declination = (obliquity.sin() * ecl_lon.sin()).asin().to_degrees();
    let ra = (obliquity.cos() * ecl_lon.sin()).atan2(ecl_lon.cos()).to_degrees();
    // Równanie czasu w stopniach (dodatnie: Słońce „spieszy się”).
    let eq_time = (mean_lon - ra + 180.0).rem_euclid(360.0) - 180.0;
    let utc_hours = unix_secs.rem_euclid(86_400) as f64 / 3600.0;
    let lon = (-(utc_hours - 12.0) * 15.0 - eq_time + 180.0).rem_euclid(360.0) - 180.0;
    Sun { declination, subsolar: LatLon::new(declination, lon) }
}

/// Przedział szerokości (od, do; stopnie, od − do +), w którym na południku `lon`
/// panuje noc; `None`, gdy na całym południku jest dzień.
pub fn night_span(sun: &Sun, lon: f64) -> Option<(f64, f64)> {
    let cos_dl = (lon - sun.subsolar.lon).to_radians().cos();
    let tan_d = sun.declination.to_radians().tan();
    if tan_d.abs() < 1e-12 {
        // Równonoc: terminator biegnie wzdłuż południków ±90° od Słońca.
        return (cos_dl < 0.0).then_some((-90.0, 90.0));
    }
    let lat = (-cos_dl / tan_d).atan().to_degrees();
    Some(if tan_d > 0.0 { (-90.0, lat) } else { (lat, 90.0) })
}

/// Czy w punkcie `p` Słońce jest nad horyzontem.
pub fn is_day(sun: &Sun, p: LatLon) -> bool {
    let (f, d) = (p.lat.to_radians(), sun.declination.to_radians());
    let dl = (p.lon - sun.subsolar.lon).to_radians();
    f.sin() * d.sin() + f.cos() * d.cos() * dl.cos() > 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    /// Sekundy od 1970-01-01 dla daty i godziny UTC (kalendarz gregoriański).
    fn utc(y: i64, m: i64, d: i64, h: i64, min: i64) -> i64 {
        let (y, m) = if m <= 2 { (y - 1, m + 12) } else { (y, m) };
        let days = 365 * y + y / 4 - y / 100 + y / 400 + (153 * (m - 3) + 2) / 5 + d - 719_469;
        days * 86_400 + h * 3600 + min * 60
    }

    #[test]
    fn srodek_lokatora() {
        assert_eq!(grid_center("JO90"), Some(LatLon::new(50.5, 19.0)));
        assert_eq!(grid_center("KN09"), Some(LatLon::new(49.5, 21.0)));
        assert_eq!(grid_center("jo"), Some(LatLon::new(55.0, 10.0)));
        let p = grid_center("jo62qm").unwrap();
        assert!(near(p.lon, 12.0 + 16.0 * 5.0 / 60.0 + 2.5 / 60.0, 1e-9));
        assert!(near(p.lat, 52.0 + 12.0 * 2.5 / 60.0 + 1.25 / 60.0, 1e-9));
        let p8 = grid_center("JO62QM45").unwrap();
        assert!(near(p8.lon, 12.0 + 16.0 * 5.0 / 60.0 + 4.0 * 0.5 / 60.0 + 0.25 / 60.0, 1e-9));
        assert!(near(p8.lat, 52.0 + 12.0 * 2.5 / 60.0 + 5.0 * 0.25 / 60.0 + 0.125 / 60.0, 1e-9));
        for bad in ["", "J", "JO9", "ZZ00", "JO62Q", "JO62QMAB"] {
            assert_eq!(grid_center(bad), None, "{bad}");
        }
    }

    #[test]
    fn pozycja_stacji_z_profilu() {
        let grid = StationValues::new().with("my_grid", "KN09").unwrap();
        assert_eq!(station_position(&grid), Some(LatLon::new(49.5, 21.0)));
        let coords = StationValues::new().with("my_lat", 50.06).unwrap().with("my_lon", 19.94).unwrap();
        assert_eq!(station_position(&coords), Some(LatLon::new(50.06, 19.94)));
        let both = coords.clone().with("my_grid", "KN09").unwrap();
        assert_eq!(station_position(&both), Some(LatLon::new(50.06, 19.94)), "współrzędne przed lokatorem");
        let only_lat = StationValues::new().with("my_lat", 50.0).unwrap().with("my_grid", "JO90").unwrap();
        assert_eq!(station_position(&only_lat), Some(LatLon::new(50.5, 19.0)));
        assert_eq!(station_position(&StationValues::new()), None);
    }

    #[test]
    fn azymut_i_odleglosc() {
        let (az, km) = bearing_distance(grid_center("JO90").unwrap(), grid_center("JO62").unwrap());
        assert!(near(az, 300.0, 1.0), "{az}");
        assert!(near(km, 471.0, 2.0), "{km}");
        let o = LatLon::new(0.0, 0.0);
        assert_eq!(bearing_distance(o, o).1, 0.0);
        let (_, anti) = bearing_distance(o, LatLon::new(0.0, 180.0));
        assert!(near(anti, std::f64::consts::PI * EARTH_RADIUS_KM, 1e-6));
        assert!(near(bearing_distance(o, LatLon::new(10.0, 0.0)).0, 0.0, 1e-9));
        assert!(near(bearing_distance(o, LatLon::new(0.0, 10.0)).0, 90.0, 1e-9));
    }

    #[test]
    fn droga_po_kole_wielkim() {
        let p = great_circle(LatLon::new(0.0, 0.0), LatLon::new(0.0, 90.0), 2);
        assert_eq!(p.len(), 3);
        assert!(near(p[1].lat, 0.0, 1e-9) && near(p[1].lon, 45.0, 1e-9));
        assert!(near(p[2].lon, 90.0, 1e-9));
        // Europa → wschodnie wybrzeże USA: droga wznosi się na północ ponad oba końce.
        let (krk, w1) = (grid_center("KN09").unwrap(), grid_center("FN42").unwrap());
        let path = great_circle(krk, w1, 64);
        assert_eq!(path.len(), 65);
        assert!(path.iter().map(|p| p.lat).fold(f64::MIN, f64::max) > 55.0);
        // Każdy punkt leży na drodze: suma odległości od końców równa długości drogi.
        let total = bearing_distance(krk, w1).1;
        for p in &path {
            assert!(near(bearing_distance(krk, *p).1 + bearing_distance(*p, w1).1, total, 1e-6));
        }
        let o = LatLon::new(0.0, 0.0);
        assert_eq!(great_circle(o, o, 8), vec![o, o]);
        assert_eq!(great_circle(o, LatLon::new(0.0, 180.0), 8).len(), 2, "antypody");
    }

    #[test]
    fn slonce_w_rownonoc_i_przesilenie() {
        // Równonoc 2024-03-20 03:06 UTC; o 12:00 deklinacja około +0,1°,
        // równanie czasu około −7,5 min, więc Słońce nad około 1,9° E.
        let sun = sun_position(utc(2024, 3, 20, 12, 0));
        assert!(near(sun.subsolar.lat, 0.0, 0.5), "{sun:?}");
        assert!(near(sun.subsolar.lon, 1.9, 0.5), "{sun:?}");
        assert!(is_day(&sun, LatLon::new(0.0, 0.0)));
        assert!(!is_day(&sun, LatLon::new(0.0, 180.0)));
        assert!(night_span(&sun, 0.0).is_none_or(|(lo, hi)| hi - lo < 1.0), "południk 0° w dzień");
        assert!(night_span(&sun, 180.0).is_some_and(|(lo, hi)| hi - lo > 179.0), "południk 180° w nocy");

        // Przesilenie 2024-06-20 20:51 UTC.
        let sun = sun_position(utc(2024, 6, 20, 20, 51));
        assert!(near(sun.declination, 23.44, 0.2), "{sun:?}");
        // Dzień polarny na północy, noc polarna na południu.
        assert!(is_day(&sun, LatLon::new(80.0, sun.subsolar.lon + 180.0)));
        assert!(!is_day(&sun, LatLon::new(-80.0, sun.subsolar.lon)));
    }

    #[test]
    fn terminator_bez_wartosci_nieskonczonych() {
        let sun = Sun { declination: 0.0, subsolar: LatLon::new(0.0, 0.0) };
        for d in [0.0, 1e-15, -1e-15, 1e-6, 23.44, -23.44] {
            let sun = Sun { declination: d, subsolar: LatLon::new(d, 0.0) };
            for lon in (-180..=180).map(f64::from) {
                if let Some((lo, hi)) = night_span(&sun, lon) {
                    assert!(lo.is_finite() && hi.is_finite() && lo <= hi, "d={d} lon={lon}");
                }
            }
        }
        assert_eq!(night_span(&sun, 90.0), None, "na terminatorze w równonoc: dzień");
        assert_eq!(night_span(&sun, 180.0), Some((-90.0, 90.0)));
    }

    #[test]
    fn noc_zgodna_z_wysokoscia_slonca() {
        let sun = sun_position(utc(2025, 12, 17, 15, 30));
        for lon in (-180..180).step_by(15).map(f64::from) {
            for lat in (-85..=85).step_by(5).map(f64::from) {
                let night = night_span(&sun, lon).is_some_and(|(lo, hi)| lat > lo + 0.5 && lat < hi - 0.5);
                let day_margin = night_span(&sun, lon).is_none_or(|(lo, hi)| lat < lo - 0.5 || lat > hi + 0.5);
                if night {
                    assert!(!is_day(&sun, LatLon::new(lat, lon)), "lat={lat} lon={lon}");
                }
                if day_margin {
                    assert!(is_day(&sun, LatLon::new(lat, lon)), "lat={lat} lon={lon}");
                }
            }
        }
    }

    #[test]
    fn dluga_droga() {
        let (a, b) = (LatLon::new(50.5, 19.0), LatLon::new(52.5, 13.0));
        let lp = long_path(a, b, 360);
        assert_eq!(lp.len(), 361);
        let close = |p: LatLon, q: LatLon| (p.lat - q.lat).abs() < 1e-6 && (p.lon - q.lon).abs() < 1e-6;
        assert!(close(lp[0], a) && close(lp[360], b), "końce {:?} {:?}", lp[0], lp[360]);
        // Długość: obwód Ziemi minus krótka droga.
        let len: f64 = lp.windows(2).map(|w| bearing_distance(w[0], w[1]).1).sum();
        let (_, short) = bearing_distance(a, b);
        let circ = 2.0 * std::f64::consts::PI * EARTH_RADIUS_KM;
        assert!((len - (circ - short)).abs() < 1.0, "długość {len}");
        // Środek długiej drogi to antypoda środka krótkiej.
        let mid_short = great_circle(a, b, 2)[1];
        let mid_long = lp[180];
        let anti = LatLon::new(-mid_short.lat, mid_short.lon - 180.0f64.copysign(mid_short.lon));
        assert!(close(mid_long, anti), "{mid_long:?} vs {anti:?}");
        // Pierwszy krok idzie w stronę przeciwną do azymutu krótkiej drogi.
        let (az_short, _) = bearing_distance(a, b);
        let (az_long, _) = bearing_distance(a, lp[1]);
        assert!(((az_long - az_short).rem_euclid(360.0) - 180.0).abs() < 0.5);
        // Punkty pokrywające się i antypodalne: brak linii.
        assert!(long_path(a, a, 10).is_empty());
        assert!(long_path(LatLon::new(0.0, 0.0), LatLon::new(0.0, 180.0), 10).is_empty());
    }
}
