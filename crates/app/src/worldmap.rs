//! Kontury państw wbudowane w program (add-map, design.md D1): odczyt pliku
//! `assets/world-110m.bin` przygotowanego narzędziem `hlog-mapdata`.
//! Format opisuje `crates/mapdata/src/lib.rs`.

#![expect(dead_code, reason = "okno Mapa korzysta z danych od grupy 3 zmiany add-map")]

use std::ops::Range;
use std::sync::OnceLock;

const DATA: &[u8] = include_bytes!("../assets/world-110m.bin");
const MAGIC: &[u8; 4] = b"HLM1";

/// Kontury państw: obrysy i trójkąty wypełnienia lądu.
pub struct WorldMap {
    /// Punkty (długość, szerokość) w stopniach.
    pub points: Vec<[f32; 2]>,
    /// Kolejne obrysy jako zakresy w `points`; obrys jest zamknięty (ostatni punkt łączy się z pierwszym).
    pub rings: Vec<Range<usize>>,
    /// Trójkąty lądu: indeksy do `points`, po trzy.
    pub indices: Vec<u32>,
}

/// Mapa świata wczytana przy pierwszym użyciu.
pub fn world() -> &'static WorldMap {
    static WORLD: OnceLock<WorldMap> = OnceLock::new();
    WORLD.get_or_init(|| decode(DATA).expect("wbudowane dane mapy są poprawne (test `dane_wbudowane`)"))
}

pub fn decode(b: &[u8]) -> Result<WorldMap, String> {
    let mut r = Reader { b, pos: 0 };
    if r.take(4)? != MAGIC {
        return Err("nieznany format danych mapy".into());
    }
    let (rings, points, indices) = (r.u32()? as usize, r.u32()? as usize, r.u32()? as usize);
    let mut ring_ranges = Vec::with_capacity(rings);
    let mut start = 0;
    for _ in 0..rings {
        let n = r.u32()? as usize;
        ring_ranges.push(start..start + n);
        start += n;
    }
    if start != points {
        return Err("suma długości obrysów różna od liczby punktów".into());
    }
    let mut pts = Vec::with_capacity(points);
    for _ in 0..points {
        let lon = f32::from(r.i16()?) / 100.0;
        let lat = f32::from(r.i16()?) / 100.0;
        pts.push([lon, lat]);
    }
    if indices % 3 != 0 {
        return Err("liczba indeksów nie jest wielokrotnością 3".into());
    }
    let mut idx = Vec::with_capacity(indices);
    for _ in 0..indices {
        let i = u32::from(r.u16()?);
        if i as usize >= points {
            return Err(format!("indeks trójkąta poza zakresem: {i}"));
        }
        idx.push(i);
    }
    if r.pos != b.len() {
        return Err("nadmiarowe bajty na końcu danych mapy".into());
    }
    Ok(WorldMap { points: pts, rings: ring_ranges, indices: idx })
}

struct Reader<'a> {
    b: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let s = self.b.get(self.pos..self.pos + n).ok_or("dane mapy są ucięte")?;
        self.pos += n;
        Ok(s)
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().expect("4 bajty")))
    }
    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().expect("2 bajty")))
    }
    fn i16(&mut self) -> Result<i16, String> {
        Ok(i16::from_le_bytes(self.take(2)?.try_into().expect("2 bajty")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dane_wbudowane() {
        let m = decode(DATA).unwrap();
        assert!(!m.rings.is_empty() && !m.indices.is_empty());
        assert!(m.rings.iter().all(|r| r.len() >= 3));
        assert!(m.points.iter().all(|[lon, lat]| lon.abs() <= 180.0 && lat.abs() <= 90.0));
        // Kontrola sensu danych: Polska (Kraków) jest lądem, środek Atlantyku nie.
        let inside = |p: [f32; 2]| {
            m.indices.chunks(3).any(|t| {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.points[i as usize]);
                let s = |p1: [f32; 2], p2: [f32; 2]| (p[0] - p2[0]) * (p1[1] - p2[1]) - (p1[0] - p2[0]) * (p[1] - p2[1]);
                let (d1, d2, d3) = (s(a, b), s(b, c), s(c, a));
                !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
            })
        };
        assert!(inside([19.94, 50.06]), "Kraków na lądzie");
        assert!(!inside([-30.0, 30.0]), "Atlantyk to woda");
    }

    #[test]
    fn bledne_dane() {
        assert!(decode(b"XXXX").is_err());
        assert!(decode(&DATA[..DATA.len() - 1]).is_err());
        let mut extra = DATA.to_vec();
        extra.push(0);
        assert!(decode(&extra).is_err());
    }
}
