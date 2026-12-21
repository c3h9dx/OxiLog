//! Planetarny indeks K, dobowy planetarny indeks A i strumień słoneczny 10,7 cm z NOAA SWPC
//! (add-space-weather D1, add-qso-space-weather).

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use oxilog_core::model::SolarIndices;

use crate::online::Dataset;

const KP_URL: &str = "https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json";
const SFI_URL: &str = "https://services.swpc.noaa.gov/json/f107_cm_flux.json";
const AP_URL: &str = "https://services.swpc.noaa.gov/text/daily-geomagnetic-indices.txt";

/// Zbiór „space-weather”: K, A i SFI, odświeżane co 15 minut, żeby nowy K był w programie
/// tuż po końcu okresu (design.md).
pub static DATASET: Dataset<SpaceWeather> = Dataset {
    id: "space-weather",
    log_name: "space weather (K, A, SFI)",
    log_describe: describe,
    urls: &[KP_URL, SFI_URL, AP_URL],
    interval: Duration::from_secs(15 * 60),
    parse,
};

/// Opis do Dziennika, po angielsku: K, A i SFI z czasami, których dotyczą (UTC).
fn describe(sw: &SpaceWeather) -> String {
    let time = |t: i64| oxilog_core::time::format_utc(t);
    let day = time(sw.ap_day);
    format!(
        "K {} ({}), A {} ({}), SFI {:.0} ({})",
        kp_text(sw.kp),
        time(sw.kp_time),
        sw.ap,
        day.get(..10).unwrap_or(&day),
        sw.sfi,
        time(sw.sfi_time)
    )
}

/// Wartości z lokalnej kopii przy starcie, z wpisem w Dzienniku.
pub fn load_cached() -> Option<SpaceWeather> {
    crate::online::load_logged(&DATASET, crate::online::cache_dir().as_deref(), |_| true).map(|c| c.data)
}

/// Okres, z którego liczony jest Kp.
const KP_PERIOD: i64 = 3 * 3600;
const DAY: i64 = 24 * 3600;
/// Zapas ważności po końcu okresu, którego dotyczy wartość (design.md): K o 30 min dłużej
/// niż do końca następnego okresu, A dobę i 3 h po końcu swojej doby, SFI 26 h po pomiarze,
/// co pokrywa nocną przerwę w pomiarach (ok. 19 h) i opóźnienie publikacji.
const KP_GRACE: i64 = 3 * 3600 + 30 * 60;
const AP_GRACE: i64 = 27 * 3600;
const SFI_GRACE: i64 = 26 * 3600;

/// Ostatnie wartości z czasem, którego dotyczą (sekundy od 1970-01-01 UTC).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpaceWeather {
    pub kp: f32,
    /// Koniec 3-godzinnego okresu, którego dotyczy Kp.
    pub kp_time: i64,
    /// Dobowe planetarne Ap ostatniej pełnej doby UT.
    pub ap: u16,
    /// Początek (00:00 UTC) doby, której dotyczy Ap.
    pub ap_day: i64,
    pub sfi: f32,
    pub sfi_time: i64,
}

/// Wartość pogody kosmicznej; nazwy jak pola ADIF.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    K,
    A,
    Sfi,
}

impl Field {
    pub const ALL: [Field; 3] = [Field::K, Field::A, Field::Sfi];

    pub fn adif(self) -> &'static str {
        match self {
            Field::K => "K_INDEX",
            Field::A => "A_INDEX",
            Field::Sfi => "SFI",
        }
    }
}

impl SpaceWeather {
    /// Okres, którego dotyczy wartość: początek i koniec.
    fn period(&self, f: Field) -> (i64, i64) {
        match f {
            Field::K => (self.kp_time - KP_PERIOD, self.kp_time),
            Field::A => (self.ap_day, self.ap_day + DAY),
            Field::Sfi => (self.sfi_time, self.sfi_time),
        }
    }

    /// Ostatnia chwila ważności wartości.
    pub fn valid_until(&self, f: Field) -> i64 {
        let grace = match f {
            Field::K => KP_GRACE,
            Field::A => AP_GRACE,
            Field::Sfi => SFI_GRACE,
        };
        self.period(f).1 + grace
    }

    /// Czy wartość jest ważna w chwili `t`: od początku jej okresu do końca ważności. Ta sama
    /// reguła dla mapy (`t` = teraz) i dla QSO (`t` = czas QSO).
    pub fn valid_at(&self, f: Field, t: i64) -> bool {
        (self.period(f).0..=self.valid_until(f)).contains(&t)
    }

    /// Czas, którego dotyczy wartość, do wpisu w Dzienniku.
    pub fn period_text(&self, f: Field) -> String {
        let end = oxilog_core::time::format_utc(self.period(f).1);
        match f {
            Field::K => format!("period ended {end}"),
            Field::A => {
                let day = oxilog_core::time::format_utc(self.ap_day);
                format!("day {}", day.get(..10).unwrap_or(&day))
            }
            Field::Sfi => format!("measured {end}"),
        }
    }

    /// Wartości ważne w chwili QSO, zaokrąglone do liczb całkowitych.
    pub fn for_qso(&self, t: i64) -> SolarIndices {
        let ok = |f| self.valid_at(f, t);
        SolarIndices {
            sfi: ok(Field::Sfi).then(|| self.sfi.round() as i64),
            k_index: ok(Field::K).then(|| self.kp.round() as i64),
            a_index: ok(Field::A).then_some(i64::from(self.ap)),
        }
    }
}

/// Czas NOAA `YYYY-MM-DDTHH:MM:SS` albo `YYYY-MM-DD HH:MM:SS.sss` (UTC, bez strefy).
fn noaa_time(v: &Value) -> Option<i64> {
    let s = v.as_str()?;
    let s = s.strip_suffix('Z').unwrap_or(s);
    let s = s.get(..19)?.replacen(' ', "T", 1);
    oxilog_core::time::parse_utc(&format!("{s}Z"))
}

/// Wiersze pliku: tablica obiektów (obecny format) albo tablica tablic z nagłówkiem w
/// pierwszym wierszu (format sprzed 2025). Kolumny są szukane po nazwach (D1).
fn rows(body: &[u8]) -> Result<Vec<serde_json::Map<String, Value>>, String> {
    let v: Value = serde_json::from_slice(body).map_err(|e| format!("invalid JSON: {e}"))?;
    let arr = v.as_array().ok_or("unknown format: array expected")?;
    match arr.first() {
        Some(Value::Array(header)) => {
            let names: Vec<String> = header.iter().map(|h| h.as_str().unwrap_or_default().to_owned()).collect();
            Ok(arr[1..]
                .iter()
                .filter_map(Value::as_array)
                .map(|r| names.iter().cloned().zip(r.iter().cloned()).collect())
                .collect())
        }
        _ => Ok(arr.iter().filter_map(|r| r.as_object().cloned()).collect()),
    }
}

/// Liczba z pola: liczba albo tekst z liczbą.
fn number(v: Option<&Value>) -> Option<f32> {
    match v? {
        Value::Number(n) => n.as_f64().map(|x| x as f32),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// Ostatni czytelny wiersz Kp: wartość i koniec okresu.
pub fn parse_kp(body: &[u8]) -> Result<(f32, i64), String> {
    rows(body)?
        .iter()
        .filter_map(|r| Some((number(r.get("Kp").or_else(|| r.get("kp")))?, noaa_time(r.get("time_tag")?)? + KP_PERIOD)))
        .filter(|(kp, _)| (0.0..=9.0).contains(kp))
        .max_by_key(|&(_, t)| t)
        .ok_or_else(|| "unknown format: no Kp rows".to_owned())
}

/// Najnowszy czytelny pomiar strumienia 10,7 cm (2800 MHz).
pub fn parse_sfi(body: &[u8]) -> Result<(f32, i64), String> {
    rows(body)?
        .iter()
        .filter(|r| number(r.get("frequency")).is_none_or(|f| f == 2800.0))
        .filter_map(|r| Some((number(r.get("flux"))?, noaa_time(r.get("time_tag")?)?)))
        .filter(|(f, _)| *f > 0.0)
        .max_by_key(|&(_, t)| t)
        .ok_or_else(|| "unknown format: no SFI measurements".to_owned())
}

/// Dobowe planetarne Ap z `daily-geomagnetic-indices.txt`: ostatnia pełna doba (bez `-1`
/// w A i w 8 wartościach Kp) i jej początek. Blok planetarny to 9 ostatnich liczb wiersza
/// (A i 8 Kp); bloki Fredericksburg i College mają zlepione `-1`, więc czytane są od końca.
pub fn parse_ap(body: &[u8]) -> Result<(u16, i64), String> {
    let text = std::str::from_utf8(body).map_err(|_| "unknown format: not text".to_owned())?;
    text.lines()
        .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()))
        .filter_map(|l| {
            let t: Vec<&str> = l.split_whitespace().collect();
            if t.len() < 12 {
                return None;
            }
            let day = oxilog_core::time::parse_utc(&format!(
                "{}-{:0>2}-{:0>2}T00:00:00Z",
                t[0], t[1], t[2]
            ))?;
            let block = &t[t.len() - 9..];
            let a: i32 = block[0].parse().ok()?;
            let kps: Option<Vec<f32>> = block[1..].iter().map(|k| k.parse().ok()).collect();
            let complete = (0..=400).contains(&a) && kps?.iter().all(|k| (0.0..=9.0).contains(k));
            complete.then_some((a as u16, day))
        })
        .max_by_key(|&(_, day)| day)
        .ok_or_else(|| "unknown format: no complete daily Ap".to_owned())
}

fn parse(bodies: &[Vec<u8>]) -> Result<SpaceWeather, String> {
    let [kp, sfi, ap] = bodies else { return Err("three responses expected".to_owned()) };
    let (kp, kp_time) = parse_kp(kp)?;
    let (sfi, sfi_time) = parse_sfi(sfi)?;
    let (ap, ap_day) = parse_ap(ap)?;
    Ok(SpaceWeather { kp, kp_time, ap, ap_day, sfi, sfi_time })
}

/// Kp z jedną cyfrą po kropce bez zbędnego zera (3, 0.7), w każdym języku.
fn kp_text(kp: f32) -> String {
    let s = format!("{:.1}", kp);
    s.strip_suffix(".0").map_or(s.clone(), str::to_owned)
}

/// Napis na mapie z ważnych wartości, np. „K 2.3 · A 6 · SFI 145”, bez czasu pomiaru i
/// z kropką dziesiętną; `None`, gdy żadna nie jest ważna.
pub fn label(sw: &SpaceWeather, now: i64) -> Option<String> {
    let parts: Vec<String> = Field::ALL
        .into_iter()
        .filter(|&f| sw.valid_at(f, now))
        .map(|f| match f {
            Field::K => tr!("map-space-weather-k", value = kp_text(sw.kp)),
            Field::A => tr!("map-space-weather-a", value = sw.ap.to_string()),
            Field::Sfi => tr!("map-space-weather-sfi", value = format!("{:.0}", sw.sfi)),
        })
        .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxilog_core::time::parse_utc;

    const KP: &[u8] = include_bytes!("../tests/data/noaa-planetary-k-index.json");
    const SFI: &[u8] = include_bytes!("../tests/data/f107_cm_flux.json");
    const AP: &[u8] = include_bytes!("../tests/data/daily-geomagnetic-indices.txt");

    fn t(s: &str) -> i64 {
        parse_utc(s).unwrap()
    }

    fn sample() -> SpaceWeather {
        SpaceWeather {
            kp: 2.33,
            kp_time: t("2026-12-21T12:00:00Z"),
            ap: 6,
            ap_day: t("2026-12-20T00:00:00Z"),
            sfi: 145.4,
            sfi_time: t("2026-12-20T20:00:00Z"),
        }
    }

    #[test]
    fn opis_do_dziennika() {
        let sw = parse(&[KP.to_vec(), SFI.to_vec(), AP.to_vec()]).unwrap();
        assert_eq!(describe(&sw), "K 1 (2026-12-18T18:00:00Z), A 6 (2026-12-20), SFI 86 (2026-12-17T22:00:00Z)");
        assert_eq!(DATASET.log_name, "space weather (K, A, SFI)");
        assert_eq!(DATASET.interval, Duration::from_secs(15 * 60));
    }

    #[test]
    fn ostatni_kp_z_pliku_wzorcowego() {
        // Ostatni wiersz pliku: 2026-12-18T15:00:00, Kp 1.00; okres kończy się o 18:00.
        assert_eq!(parse_kp(KP).unwrap(), (1.0, t("2026-12-18T18:00:00Z")));
    }

    #[test]
    fn ostatni_pomiar_sfi_z_pliku_wzorcowego() {
        // Plik jest od najnowszych: 2026-12-17T22:00:00, 86.
        assert_eq!(parse_sfi(SFI).unwrap(), (86.0, t("2026-12-17T22:00:00Z")));
    }

    #[test]
    fn ap_z_ostatniej_pelnej_doby() {
        // 21 grudnia ma `-1` (doba trwa), więc Ap 6 za 20 grudnia.
        assert_eq!(parse_ap(AP).unwrap(), (6, t("2026-12-20T00:00:00Z")));
        let only_partial = b"2026 12 21    -1  1 2 1-1-1-1-1-1    -1  1 1 2-1-1-1-1-1     6   2.33  2.33  1.00 -1.00 -1.00 -1.00 -1.00 -1.00\n";
        assert!(parse_ap(only_partial).is_err());
        assert!(parse_ap(b"<html>maintenance</html>").is_err());
        assert!(parse_ap(&[0xff, 0xfe]).is_err());
    }

    #[test]
    fn okna_waznosci() {
        let sw = sample();
        // K za okres 09–12 UTC: ważny od 09:00 do 15:30.
        assert!(sw.valid_at(Field::K, t("2026-12-21T15:30:00Z")));
        assert!(!sw.valid_at(Field::K, t("2026-12-21T15:31:00Z")));
        assert!(sw.valid_at(Field::K, t("2026-12-21T09:00:00Z")));
        assert!(!sw.valid_at(Field::K, t("2026-12-21T08:59:00Z")), "przed początkiem okresu");
        // SFI z 22:00: ważny następnego dnia o 18:00, nieważny po 00:00 kolejnego.
        let sfi = SpaceWeather { sfi_time: t("2026-12-20T22:00:00Z"), ..sw };
        assert!(sfi.valid_at(Field::Sfi, t("2026-12-21T18:00:00Z")));
        assert!(sfi.valid_at(Field::Sfi, t("2026-12-22T00:00:00Z")));
        assert!(!sfi.valid_at(Field::Sfi, t("2026-12-22T00:01:00Z")));
        assert!(!sfi.valid_at(Field::Sfi, t("2026-12-20T21:00:00Z")), "przed pomiarem");
        // Ap za 20.12: ważne do 22.12 03:00.
        assert!(sw.valid_at(Field::A, t("2026-12-22T03:00:00Z")));
        assert!(!sw.valid_at(Field::A, t("2026-12-22T03:01:00Z")));
        assert!(!sw.valid_at(Field::A, t("2026-12-19T23:59:00Z")));
        assert_eq!(sw.period_text(Field::K), "period ended 2026-12-21T12:00:00Z");
        assert_eq!(sw.period_text(Field::A), "day 2026-12-20");
    }

    #[test]
    fn wartosci_do_qso() {
        let sw = SpaceWeather { kp: 2.67, ..sample() };
        let now = t("2026-12-21T13:05:00Z");
        assert_eq!(sw.for_qso(now), SolarIndices { sfi: Some(145), k_index: Some(3), a_index: Some(6) });
        assert_eq!(SpaceWeather { kp: 2.33, ..sw }.for_qso(now).k_index, Some(2));
        assert_eq!(sw.for_qso(now - 3 * DAY), SolarIndices::default(), "QSO sprzed trzech dni");
    }

    #[test]
    fn nieczytelne_wiersze_pomijane() {
        let kp = br#"[{"time_tag":"2026-12-18T12:00:00","Kp":2.33},{"time_tag":"zly","Kp":5},{"time_tag":"2026-12-18T15:00:00","Kp":null},{"time_tag":"2026-12-18T18:00:00","Kp":"x"}]"#;
        assert_eq!(parse_kp(kp).unwrap(), (2.33, t("2026-12-18T15:00:00Z")));
        let sfi = br#"[{"time_tag":"2026-12-18T20:00:00","frequency":2800,"flux":null},{"time_tag":"2026-12-17T20:00:00","frequency":2800,"flux":140.0}]"#;
        assert_eq!(parse_sfi(sfi).unwrap(), (140.0, t("2026-12-17T20:00:00Z")));
    }

    #[test]
    fn stary_format_tablic() {
        let kp = br#"[["time_tag","Kp","a_running","station_count"],["2025-01-01 00:00:00.000","3.33","18","8"]]"#;
        assert_eq!(parse_kp(kp).unwrap(), (3.33, t("2025-01-01T03:00:00Z")));
    }

    #[test]
    fn nieznany_format_to_blad() {
        assert!(parse_kp(b"<html>maintenance</html>").is_err());
        assert!(parse_kp(br#"{"Kp": 3}"#).is_err());
        assert!(parse_kp(b"[]").is_err());
        assert!(parse_sfi(br#"[{"a":1}]"#).is_err());
        assert!(parse(&[KP.to_vec(), SFI.to_vec()]).is_err());
        assert!(parse(&[KP.to_vec(), SFI.to_vec(), b"x".to_vec()]).is_err());
    }

    #[test]
    fn napis_na_mapie() {
        let sw = sample();
        let now = t("2026-12-21T13:00:00Z");
        assert_eq!(kp_text(0.67), "0.7");
        assert_eq!(kp_text(3.0), "3");
        for lang in [crate::i18n::Lang::Pl, crate::i18n::Lang::En] {
            crate::i18n::set_lang(lang);
            assert_eq!(label(&sw, now).as_deref(), Some("K 2.3 · A 6 · SFI 145"), "kropka w każdym języku");
        }
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        // K nieważny o 15:31: zostają A i SFI, bez oznaczenia „nieaktualne”.
        assert_eq!(label(&sw, t("2026-12-21T15:31:00Z")).as_deref(), Some("A 6 · SFI 145"));
        // Dane sprzed dwóch dni: brak napisu.
        assert_eq!(label(&sw, now + 2 * DAY), None);
    }
}
