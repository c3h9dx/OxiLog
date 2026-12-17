//! Przekształcenie konturów państw Natural Earth (GeoJSON) do zwartego formatu
//! binarnego okna Mapa (add-map, design.md D1 i D2).
//!
//! Format pliku (little-endian):
//!
//! ```text
//! "HLM1"                      znacznik i wersja formatu
//! u32 rings                   liczba pierścieni (obrysów)
//! u32 points                  liczba punktów wszystkich pierścieni
//! u32 indices                 liczba indeksów trójkątów (wielokrotność 3)
//! u32 × rings                 liczba punktów kolejnych pierścieni
//! (i16 lon, i16 lat) × points współrzędne w setnych częściach stopnia
//! u16 × indices               trójkąty lądu: indeksy punktów
//! ```
//!
//! Pierścienie są otwarte (bez powtórzonego pierwszego punktu na końcu).

use serde_json::Value;

pub const MAGIC: &[u8; 4] = b"HLM1";

/// Dane mapy przed zapisem.
#[derive(Debug, Default, PartialEq)]
pub struct MapData {
    /// Długości kolejnych pierścieni.
    pub rings: Vec<u32>,
    /// Punkty (długość, szerokość) w setnych częściach stopnia.
    pub points: Vec<(i16, i16)>,
    /// Trójkąty lądu: indeksy do `points`.
    pub indices: Vec<u16>,
}

/// Przekształca GeoJSON (`FeatureCollection` z `Polygon` i `MultiPolygon`).
pub fn from_geojson(json: &str) -> Result<MapData, String> {
    let doc: Value = serde_json::from_str(json).map_err(|e| format!("niepoprawny JSON: {e}"))?;
    let features = doc["features"].as_array().ok_or("brak listy features")?;
    let mut out = MapData::default();
    for (fi, f) in features.iter().enumerate() {
        let g = &f["geometry"];
        let polygons: Vec<&Value> = match g["type"].as_str() {
            Some("Polygon") => vec![&g["coordinates"]],
            Some("MultiPolygon") => g["coordinates"].as_array().ok_or("brak współrzędnych")?.iter().collect(),
            other => return Err(format!("obiekt {fi}: nieobsługiwana geometria {other:?}")),
        };
        for poly in polygons {
            add_polygon(&mut out, poly).map_err(|e| format!("obiekt {fi}: {e}"))?;
        }
    }
    if out.points.len() > usize::from(u16::MAX) + 1 {
        return Err(format!("za dużo punktów na indeksy u16: {}", out.points.len()));
    }
    Ok(out)
}

/// Dodaje wielokąt (pierścień zewnętrzny i dziury) z trójkątami wypełnienia.
fn add_polygon(out: &mut MapData, poly: &Value) -> Result<(), String> {
    let rings = poly.as_array().ok_or("wielokąt nie jest listą pierścieni")?;
    let base = out.points.len();
    let mut flat = Vec::new();
    let mut holes = Vec::new();
    for (ri, ring) in rings.iter().enumerate() {
        let mut pts = ring
            .as_array()
            .ok_or("pierścień nie jest listą punktów")?
            .iter()
            .map(|p| match (p[0].as_f64(), p[1].as_f64()) {
                (Some(lon), Some(lat)) if (-180.0..=180.0).contains(&lon) && (-90.0..=90.0).contains(&lat) => {
                    Ok((lon, lat))
                }
                _ => Err(format!("niepoprawny punkt {p}")),
            })
            .collect::<Result<Vec<_>, _>>()?;
        if pts.len() > 1 && pts.first() == pts.last() {
            pts.pop();
        }
        if pts.len() < 3 {
            return Err("pierścień ma mniej niż 3 punkty".into());
        }
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            // Odcinek wzdłuż bieguna (Antarktyda) to krawędź mapy prostokątnej, nie przejście przez 180°.
            let along_pole = a.1 == b.1 && a.1.abs() == 90.0;
            if (a.0 - b.0).abs() > 180.0 && !along_pole {
                return Err(format!("odcinek przez południk 180°: {a:?} → {b:?}"));
            }
        }
        if ri > 0 {
            holes.push(flat.len() / 2);
        }
        out.rings.push(pts.len() as u32);
        for &(lon, lat) in &pts {
            flat.extend([lon, lat]);
            out.points.push((hundredths(lon), hundredths(lat)));
        }
    }
    let tris = earcutr::earcut(&flat, &holes, 2).map_err(|e| format!("triangulacja: {e:?}"))?;
    if tris.is_empty() {
        return Err("triangulacja nie dała trójkątów".into());
    }
    for t in tris.chunks(3) {
        let idx = [base + t[0], base + t[1], base + t[2]];
        // Trójkąt o zerowym polu po zaokrągleniu do setnych stopnia nic nie rysuje.
        let [a, b, c] = idx.map(|i| out.points[i]).map(|(x, y)| (i64::from(x), i64::from(y)));
        if (b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1) == 0 {
            continue;
        }
        for i in idx {
            out.indices.push(u16::try_from(i).map_err(|_| "indeks poza zakresem u16")?);
        }
    }
    Ok(())
}

fn hundredths(deg: f64) -> i16 {
    (deg * 100.0).round() as i16
}

impl MapData {
    /// Zapis w formacie opisanym w dokumentacji modułu.
    pub fn encode(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(16 + self.rings.len() * 4 + self.points.len() * 4 + self.indices.len() * 2);
        b.extend_from_slice(MAGIC);
        for n in [self.rings.len(), self.points.len(), self.indices.len()] {
            b.extend_from_slice(&(n as u32).to_le_bytes());
        }
        for r in &self.rings {
            b.extend_from_slice(&r.to_le_bytes());
        }
        for (lon, lat) in &self.points {
            b.extend_from_slice(&lon.to_le_bytes());
            b.extend_from_slice(&lat.to_le_bytes());
        }
        for i in &self.indices {
            b.extend_from_slice(&i.to_le_bytes());
        }
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collection(geoms: &[&str]) -> String {
        let f: Vec<String> =
            geoms.iter().map(|g| format!(r#"{{"type":"Feature","properties":{{}},"geometry":{g}}}"#)).collect();
        format!(r#"{{"type":"FeatureCollection","features":[{}]}}"#, f.join(","))
    }

    const SQUARE: &str = r#"{"type":"Polygon","coordinates":[[[0,0],[10,0],[10,10],[0,10],[0,0]]]}"#;
    // Litera L: wielokąt wklęsły z 6 wierzchołkami → 4 trójkąty.
    const ELL: &str =
        r#"{"type":"MultiPolygon","coordinates":[[[[20,0],[30,0],[30,5],[25,5],[25,20],[20,20],[20,0]]]]}"#;

    #[test]
    fn kwadrat_i_wielokat_wklesly() {
        let m = from_geojson(&collection(&[SQUARE, ELL])).unwrap();
        assert_eq!(m.rings, vec![4, 6]);
        assert_eq!(m.points.len(), 10);
        assert_eq!(m.indices.len(), (2 + 4) * 3);
        assert!(m.indices[6..].iter().all(|&i| (4..10).contains(&i)), "trójkąty L wskazują punkty L");
        assert_eq!(m.points[1], (1000, 0));
        assert!(m.points.iter().all(|&(lon, lat)| (0..=3000).contains(&lon) && (0..=2000).contains(&lat)));
    }

    #[test]
    fn wielokat_z_dziura() {
        let g = r#"{"type":"Polygon","coordinates":[[[0,0],[10,0],[10,10],[0,10],[0,0]],[[4,4],[6,4],[6,6],[4,6],[4,4]]]}"#;
        let m = from_geojson(&collection(&[g])).unwrap();
        assert_eq!(m.rings, vec![4, 4]);
        // Kwadrat z kwadratową dziurą: 8 trójkątów.
        assert_eq!(m.indices.len(), 8 * 3);
    }

    #[test]
    fn odrzucenie_odcinka_przez_poludnik_180() {
        let g = r#"{"type":"Polygon","coordinates":[[[179,0],[-179,0],[-179,1],[179,1],[179,0]]]}"#;
        let err = from_geojson(&collection(&[g])).unwrap_err();
        assert!(err.contains("180"), "{err}");
    }

    #[test]
    fn odcinek_wzdluz_bieguna_dozwolony() {
        // Jak obrys Antarktydy: wybrzeże od −180° do 180°, potem do bieguna i wzdłuż niego z powrotem.
        let g = r#"{"type":"Polygon","coordinates":[[[-180,-80],[0,-75],[180,-80],[180,-90],[-180,-90],[-180,-80]]]}"#;
        let m = from_geojson(&collection(&[g])).unwrap();
        assert_eq!(m.rings, vec![5]);
        assert_eq!(m.indices.len(), 3 * 3);
    }

    #[test]
    fn pominiecie_trojkatow_o_zerowym_polu() {
        // Dwa punkty różnią się o mniej niż 0,005°: po zaokrągleniu jeden z trójkątów ma zerowe pole.
        let g = r#"{"type":"Polygon","coordinates":[[[0,0],[10,0],[10,0.001],[10,10],[0,10],[0,0]]]}"#;
        let m = from_geojson(&collection(&[g])).unwrap();
        for t in m.indices.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.points[usize::from(i)]).map(|(x, y)| (i64::from(x), i64::from(y)));
            assert_ne!((b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1), 0);
        }
        assert!(m.indices.len() < 3 * 3);
    }

    #[test]
    fn zapis_binarny() {
        let m = from_geojson(&collection(&[SQUARE])).unwrap();
        let b = m.encode();
        assert_eq!(&b[..4], MAGIC);
        assert_eq!(u32::from_le_bytes(b[4..8].try_into().unwrap()), 1);
        assert_eq!(u32::from_le_bytes(b[8..12].try_into().unwrap()), 4);
        assert_eq!(u32::from_le_bytes(b[12..16].try_into().unwrap()), 6);
        assert_eq!(b.len(), 16 + 4 + 4 * 4 + 6 * 2);
    }
}
