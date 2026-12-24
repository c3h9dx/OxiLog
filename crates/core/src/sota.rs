//! Plik łączności SOTA w formacie CSV V2 bazy SOTA (add-sota-csv-export): aktywacje, łowy
//! i łączności S2S w jednym pliku, wiersze zakończone CR LF, bez nagłówka.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::Qso;

/// Powód pominięcia QSO SOTA (po angielsku, do wpisu w Dzienniku).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skip {
    NoStationCall,
    SpaceInCall,
}

impl Skip {
    pub fn reason(self) -> &'static str {
        match self {
            Skip::NoStationCall => "no station callsign",
            Skip::SpaceInCall => "space in callsign",
        }
    }
}

/// QSO pominięte w eksporcie: znak korespondenta, czas UTC i powód.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    pub call: String,
    pub time: String,
    pub skip: Skip,
}

/// Wynik eksportu SOTA.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SotaExport {
    pub written: u64,
    pub skipped: Vec<Skipped>,
    /// Własne szczyty z QSO w więcej niż jednym dniu UTC, z datami `DD/MM/YY`.
    pub multi_day: Vec<(String, Vec<String>)>,
}

/// Emisja SOTA dla emisji z logu (design D3).
pub fn mode(mode: &str) -> &'static str {
    match mode.trim().to_ascii_uppercase().as_str() {
        "CW" | "CWR" => "CW",
        "SSB" | "USB" | "LSB" => "SSB",
        "FM" => "FM",
        "AM" => "AM",
        "DIGITALVOICE" | "DSTAR" | "DMR" | "C4FM" | "FREEDV" | "M17" => "DV",
        "ATV" | "SSTV" | "FAX" | "PHONE" => "Other",
        _ => "Data",
    }
}

/// Częstotliwość w MHz z kropką, 1–3 miejsca po kropce, bez zer na końcu (design D4).
fn mhz(hz: i64) -> String {
    let khz = (hz + 500) / 1000;
    let (whole, frac) = (khz / 1000, khz % 1000);
    let mut frac = format!("{frac:03}");
    while frac.len() > 1 && frac.ends_with('0') {
        frac.pop();
    }
    format!("{whole}.{frac}MHz")
}

/// Pasma z listy SOTA (opis formatu V2).
const SOTA_BANDS: [(&str, &str); 14] = [
    ("160M", "1.8MHz"),
    ("80M", "3.5MHz"),
    ("60M", "5MHz"),
    ("40M", "7MHz"),
    ("30M", "10MHz"),
    ("20M", "14MHz"),
    ("17M", "18MHz"),
    ("15M", "21MHz"),
    ("12M", "24MHz"),
    ("10M", "28MHz"),
    ("6M", "50MHz"),
    ("2M", "144MHz"),
    ("70CM", "432MHz"),
    ("23CM", "1240MHz"),
];

/// Pole pasma: częstotliwość, a bez niej wartość z listy SOTA albo dolna granica pasma.
pub fn band(freq_hz: Option<i64>, band: Option<&str>) -> String {
    if let Some(hz) = freq_hz.filter(|hz| *hz > 0) {
        return mhz(hz);
    }
    let band = band.unwrap_or_default().trim();
    if let Some((_, v)) = SOTA_BANDS.iter().find(|(b, _)| b.eq_ignore_ascii_case(band)) {
        return (*v).to_owned();
    }
    crate::band::band_edges(band).map(|(lo, _)| mhz(lo)).unwrap_or_default()
}

/// Pole notatki z komentarza (design D5).
pub fn note(text: &str) -> String {
    let t = text.replace(['\r', '\n'], " ").replace('"', "'");
    let t = t.trim();
    if t.contains([',', '\t']) { format!("\"{t}\"") } else { t.to_owned() }
}

/// Data `DD/MM/YY` z czasu `YYYY-MM-DDTHH:MM:SSZ`.
pub fn date(qso_time: &str) -> String {
    let d = |a: usize, b: usize| qso_time.get(a..b).unwrap_or_default();
    format!("{}/{}/{}", d(8, 10), d(5, 7), d(2, 4))
}

/// Czas `HHMM` UTC.
pub fn time(qso_time: &str) -> String {
    format!("{}{}", qso_time.get(11..13).unwrap_or_default(), qso_time.get(14..16).unwrap_or_default())
}

fn text(v: Option<&str>) -> Option<String> {
    v.map(|s| s.trim().to_uppercase()).filter(|s| !s.is_empty())
}

/// Własny szczyt QSO (wartość efektywna `MY_SOTA_REF`).
pub fn my_summit(q: &Qso) -> Option<String> {
    text(q.station.text("my_sota_ref"))
}

/// Szczyt korespondenta (`SOTA_REF`).
pub fn summit(q: &Qso) -> Option<String> {
    text(q.refs.sota_ref.as_deref())
}

/// Czy QSO należy do eksportu SOTA: ma własny szczyt, szczyt korespondenta albo oba.
pub fn is_sota(q: &Qso) -> bool {
    my_summit(q).is_some() || summit(q).is_some()
}

/// Wiersz V2 jednego QSO, bez końca wiersza (design D1, spec „Wiersz pliku SOTA”); notatka
/// to komentarz QSO.
pub fn row(q: &Qso) -> Result<String, Skip> {
    let Some(me) = text(q.station.text("station_call")) else { return Err(Skip::NoStationCall) };
    let call = q.call.trim().to_uppercase();
    if me.contains(char::is_whitespace) || call.contains(char::is_whitespace) || call.is_empty() {
        return Err(Skip::SpaceInCall);
    }
    Ok([
        "V2".to_owned(),
        me,
        my_summit(q).unwrap_or_default(),
        date(&q.qso_time),
        time(&q.qso_time),
        band(q.freq_hz, q.band.as_deref()),
        mode(&q.mode).to_owned(),
        call,
        summit(q).unwrap_or_default(),
        q.comment.as_deref().map(note).unwrap_or_default(),
    ]
    .join(","))
}

/// Plik z QSO (już wybranych i w kolejności czasu) i wynik eksportu (design D1, D7).
pub fn build(qsos: &[Qso]) -> (String, SotaExport) {
    let mut out = String::new();
    let mut report = SotaExport::default();
    let mut days: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for q in qsos {
        match row(q) {
            Ok(line) => {
                out.push_str(&line);
                out.push_str("\r\n");
                report.written += 1;
                if let Some(s) = my_summit(q) {
                    days.entry(s).or_default().insert(q.qso_time.get(..10).unwrap_or_default().to_owned());
                }
            }
            Err(skip) => report.skipped.push(Skipped { call: q.call.trim().to_uppercase(), time: q.qso_time.clone(), skip }),
        }
    }
    report.multi_day = days
        .into_iter()
        .filter(|(_, d)| d.len() > 1)
        .map(|(s, d)| (s, d.iter().map(|day| date(&format!("{day}T"))).collect()))
        .collect();
    (out, report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::too_many_arguments)]
    fn qso(call: &str, time: &str, freq: Option<i64>, band: &str, mode: &str, me: Option<&str>, my: Option<&str>, his: Option<&str>) -> Qso {
        let mut station = crate::StationValues::new();
        if let Some(me) = me {
            station.set("station_call", me).unwrap();
        }
        if let Some(my) = my {
            station.set("my_sota_ref", my).unwrap();
        }
        Qso {
            id: uuid::Uuid::now_v7(),
            profile_id: None,
            call: call.into(),
            qso_time: time.into(),
            freq_hz: freq,
            band: Some(band.into()),
            mode: mode.into(),
            rst_sent: None,
            rst_rcvd: None,
            stx_string: None,
            srx_string: None,
            stx: None,
            srx: None,
            state: None,
            cnty: None,
            grid: None,
            name: None,
            qth: None,
            comment: None,
            tx_pwr: None,
            solar: Default::default(),
            prop: Default::default(),
            refs: crate::model::ContactedRefs { sota_ref: his.map(Into::into), ..Default::default() },
            dxcc: Default::default(),
            qsl: Default::default(),
            upload: Default::default(),
            card_sent: Default::default(),
            operator: None,
            station,
            overridden: Default::default(),
        }
    }

    #[test]
    fn wiersze_aktywacji_lowu_i_s2s() {
        let a = qso("G4ELZ", "2026-12-20T12:02:00Z", Some(7_032_000), "40M", "CW", Some("SP9ABC/P"), Some("SP/BZ-001"), None);
        assert_eq!(row(&a).unwrap(), "V2,SP9ABC/P,SP/BZ-001,20/12/26,1202,7.032MHz,CW,G4ELZ,,");
        let c = qso("OK1ABC/P", "2026-12-20T13:00:00Z", Some(14_062_000), "20M", "CW", Some("SP9ABC"), None, Some("OK/KR-001"));
        let r = row(&c).unwrap();
        let f: Vec<&str> = r.split(',').collect();
        assert_eq!((f[2], f[8]), ("", "OK/KR-001"));
        let s = qso("DL0DAN/P", "2026-12-20T14:07:00Z", None, "40M", "CW", Some("SP9ABC/P"), Some("SP/BZ-001"), Some("DM/BW-019"));
        let s = Qso { comment: Some("S2S entry".into()), ..s };
        assert_eq!(row(&s).unwrap(), "V2,SP9ABC/P,SP/BZ-001,20/12/26,1407,7MHz,CW,DL0DAN/P,DM/BW-019,S2S entry");
        assert!(is_sota(&a) && is_sota(&c) && is_sota(&s));
        assert!(!is_sota(&qso("DL1ABC", "2026-12-20T14:07:00Z", None, "40M", "CW", Some("SP9ABC"), None, None)));
    }

    #[test]
    fn pasmo() {
        assert_eq!(band(Some(7_000_000), None), "7.0MHz");
        assert_eq!(band(Some(14_062_000), None), "14.062MHz");
        assert_eq!(band(Some(145_500_000), None), "145.5MHz");
        assert_eq!(band(Some(14_285_400), None), "14.285MHz");
        assert_eq!(band(None, Some("2M")), "144MHz");
        assert_eq!(band(None, Some("70cm")), "432MHz");
        assert_eq!(band(None, Some("4M")), "70.0MHz");
    }

    #[test]
    fn emisja() {
        assert_eq!(mode("USB"), "SSB");
        assert_eq!(mode("LSB"), "SSB");
        assert_eq!(mode("FT8"), "Data");
        assert_eq!(mode("rtty"), "Data");
        assert_eq!(mode("DMR"), "DV");
        assert_eq!(mode("PHONE"), "Other");
        assert_eq!(mode("CWR"), "CW");
        assert_eq!(mode("FM"), "FM");
    }

    #[test]
    fn notatka() {
        assert_eq!(note("Dave, PSE QSL direct"), "\"Dave, PSE QSL direct\"");
        assert_eq!(note("antena \"GP\""), "antena 'GP'");
        assert_eq!(note("  linia\r\ndruga "), "linia  druga");
        assert_eq!(note("a\tb"), "\"a\tb\"");
    }

    #[test]
    fn pominiecia() {
        let q = qso("G4ELZ", "2026-12-20T12:02:00Z", None, "40M", "CW", None, Some("SP/BZ-001"), None);
        assert_eq!(row(&q), Err(Skip::NoStationCall));
        let q = qso("G4 ELZ", "2026-12-20T12:02:00Z", None, "40M", "CW", Some("SP9ABC"), Some("SP/BZ-001"), None);
        assert_eq!(row(&q), Err(Skip::SpaceInCall));
        assert_eq!(Skip::NoStationCall.reason(), "no station callsign");
    }

    #[test]
    fn plik_i_aktywacje_w_kilku_dniach() {
        let rows = vec![
            qso("G4ELZ", "2026-12-20T12:02:00Z", None, "40M", "CW", Some("SP9ABC/P"), Some("SP/BZ-001"), None),
            Qso { comment: Some("tnx".into()), ..qso("G3NOH", "2026-12-21T09:00:00Z", None, "40M", "CW", Some("SP9ABC/P"), Some("SP/BZ-001"), None) },
            qso("DL1ABC", "2026-12-21T10:00:00Z", None, "20M", "CW", Some("SP9ABC/P"), Some("SP/BZ-002"), None),
            qso("OK1XYZ", "2026-12-21T11:00:00Z", None, "20M", "CW", None, Some("SP/BZ-003"), None),
        ];
        let (file, r) = build(&rows);
        assert_eq!(file.matches("\r\n").count(), 3);
        assert!(file.ends_with("G3NOH,,tnx\r\nV2,SP9ABC/P,SP/BZ-002,21/12/26,1000,14MHz,CW,DL1ABC,,\r\n"), "{file}");
        assert_eq!(r.written, 3);
        assert_eq!(r.skipped, vec![Skipped { call: "OK1XYZ".into(), time: "2026-12-21T11:00:00Z".into(), skip: Skip::NoStationCall }]);
        assert_eq!(r.multi_day, vec![("SP/BZ-001".to_owned(), vec!["20/12/26".to_owned(), "21/12/26".to_owned()])]);
    }
}
