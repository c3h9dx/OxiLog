//! Planetarny indeks K i strumień słoneczny 10,7 cm z NOAA SWPC (add-space-weather D1, D5).

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::online::Dataset;

const KP_URL: &str = "https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json";
const SFI_URL: &str = "https://services.swpc.noaa.gov/json/f107_cm_flux.json";

/// Zbiór „space-weather”: K i SFI, odświeżane co 3 godziny.
pub static DATASET: Dataset<SpaceWeather> = Dataset {
    id: "space-weather",
    name,
    describe,
    urls: &[KP_URL, SFI_URL],
    interval: Duration::from_secs(3 * 3600),
    parse,
};

fn name() -> String {
    tr!("online-name-space-weather")
}

/// Opis do Dziennika: K i SFI z czasami pomiarów UTC.
fn describe(sw: &SpaceWeather) -> String {
    let pl = crate::i18n::lang() == crate::i18n::Lang::Pl;
    let time = |t: i64| oxilog_core::time::format_utc(t);
    tr!(
        "online-space-weather-details",
        kp = kp_text(sw.kp, pl),
        kp_time = time(sw.kp_time),
        sfi = format!("{:.0}", sw.sfi),
        sfi_time = time(sw.sfi_time)
    )
}

/// Wartości z lokalnej kopii przy starcie, z wpisem w Dzienniku.
pub fn load_cached() -> Option<SpaceWeather> {
    crate::online::load_logged(&DATASET, crate::online::cache_dir().as_deref(), |_| true).map(|c| c.data)
}

/// Okres, z którego liczony jest Kp.
const KP_PERIOD: i64 = 3 * 3600;
/// Kp starszy niż 12 godzin jest nieaktualny (D5).
pub const KP_STALE_AFTER: i64 = 12 * 3600;
/// SFI mierzy się raz dziennie i publikuje z opóźnieniem, więc jest nieaktualny dopiero
/// po 48 godzinach (D5, decyzja użytkownika 2026-12-18).
pub const SFI_STALE_AFTER: i64 = 48 * 3600;

/// Ostatnie wartości z czasem pomiaru (sekundy od 1970-01-01 UTC).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpaceWeather {
    pub kp: f32,
    /// Koniec 3-godzinnego okresu, którego dotyczy Kp.
    pub kp_time: i64,
    pub sfi: f32,
    pub sfi_time: i64,
}

impl SpaceWeather {
    /// Któryś pomiar przekroczył swój próg wieku.
    pub fn is_stale(&self, now: i64) -> bool {
        now - self.kp_time > KP_STALE_AFTER || now - self.sfi_time > SFI_STALE_AFTER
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
    let v: Value = serde_json::from_slice(body).map_err(|e| format!("niepoprawny JSON: {e}"))?;
    let arr = v.as_array().ok_or("nieznany format: oczekiwana tablica")?;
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
        .ok_or_else(|| "nieznany format: brak wierszy Kp".to_owned())
}

/// Najnowszy czytelny pomiar strumienia 10,7 cm (2800 MHz).
pub fn parse_sfi(body: &[u8]) -> Result<(f32, i64), String> {
    rows(body)?
        .iter()
        .filter(|r| number(r.get("frequency")).is_none_or(|f| f == 2800.0))
        .filter_map(|r| Some((number(r.get("flux"))?, noaa_time(r.get("time_tag")?)?)))
        .filter(|(f, _)| *f > 0.0)
        .max_by_key(|&(_, t)| t)
        .ok_or_else(|| "nieznany format: brak pomiarów SFI".to_owned())
}

fn parse(bodies: &[Vec<u8>]) -> Result<SpaceWeather, String> {
    let [kp, sfi] = bodies else { return Err("oczekiwane dwie odpowiedzi".to_owned()) };
    let (kp, kp_time) = parse_kp(kp)?;
    let (sfi, sfi_time) = parse_sfi(sfi)?;
    Ok(SpaceWeather { kp, kp_time, sfi, sfi_time })
}

/// Kp z jedną cyfrą po przecinku bez zbędnego zera (3, 0,7).
fn kp_text(kp: f32, lang_pl: bool) -> String {
    let s = format!("{:.1}", kp);
    let s = s.strip_suffix(".0").map_or(s.clone(), str::to_owned);
    if lang_pl { s.replace('.', ",") } else { s }
}

/// Napis na mapie, np. „K 3 · SFI 145”, bez czasu pomiaru, ze znacznikiem nieaktualnych
/// danych (D5).
pub fn label(sw: &SpaceWeather, now: i64, lang_pl: bool) -> String {
    let key = if sw.is_stale(now) { "map-space-weather-stale" } else { "map-space-weather" };
    tr!(key, kp = kp_text(sw.kp, lang_pl), sfi = format!("{:.0}", sw.sfi))
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxilog_core::time::parse_utc;

    const KP: &[u8] = include_bytes!("../tests/data/noaa-planetary-k-index.json");
    const SFI: &[u8] = include_bytes!("../tests/data/f107_cm_flux.json");

    fn t(s: &str) -> i64 {
        parse_utc(s).unwrap()
    }

    #[test]
    fn opis_do_dziennika() {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let sw = parse(&[KP.to_vec(), SFI.to_vec()]).unwrap();
        assert_eq!(describe(&sw), "K 1 (2026-12-18T18:00:00Z), SFI 86 (2026-12-17T22:00:00Z)");
        assert_eq!(name(), "pogoda kosmiczna (K, SFI)");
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
    fn caly_zbior() {
        let sw = parse(&[KP.to_vec(), SFI.to_vec()]).unwrap();
        assert_eq!(sw.kp, 1.0);
        assert_eq!(sw.sfi, 86.0);
        assert_eq!(sw.kp_time, t("2026-12-18T18:00:00Z"));
        // SFI z 17.12 22:00 ma 20 h, ale jego próg to 48 h; Kp jest świeży.
        assert!(!sw.is_stale(t("2026-12-18T18:30:00Z")));
        // Kp ponad 12 h po końcu okresu.
        assert!(sw.is_stale(t("2026-12-19T06:01:00Z")));
        // SFI ponad 48 h przy świeżym Kp.
        let old_sfi = SpaceWeather { kp_time: t("2026-12-19T23:00:00Z"), ..sw };
        assert!(old_sfi.is_stale(t("2026-12-19T23:00:00Z")));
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
        assert!(parse(&[KP.to_vec()]).is_err());
    }

    #[test]
    fn napis_na_mapie() {
        let now = t("2026-12-18T19:00:00Z");
        let sw = SpaceWeather { kp: 3.0, kp_time: t("2026-12-18T12:00:00Z"), sfi: 145.0, sfi_time: t("2026-12-18T08:00:00Z") };
        assert_eq!(kp_text(0.67, true), "0,7");
        assert_eq!(kp_text(0.67, false), "0.7");
        assert_eq!(kp_text(3.0, true), "3");
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        assert_eq!(label(&sw, now, true), "K 3 · SFI 145");
        // Dane sprzed dwóch dni: oznaczenie, bez czasu pomiaru.
        let old = SpaceWeather { kp_time: t("2026-12-16T12:00:00Z"), sfi_time: t("2026-12-16T08:00:00Z"), ..sw };
        assert_eq!(label(&old, now, true), "K 3 · SFI 145 · nieaktualne");
        crate::i18n::set_lang(crate::i18n::Lang::En);
        assert_eq!(label(&old, now, false), "K 3 · SFI 145 · stale");
    }
}
