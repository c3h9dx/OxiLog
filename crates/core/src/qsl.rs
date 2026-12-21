//! Import potwierdzeń LoTW i eQSL z pliku ADIF (add-dxcc, design.md D5): dopasowanie
//! rekordów do QSO po znaku, paśmie, grupie emisji i czasie (±30 min).
//!
//! Dopasowanie jest czystą funkcją ([`plan`]) na lekkich wierszach QSO, więc testy nie
//! potrzebują bazy; zapis robi [`crate::Logbook::import_confirmations`] w jednej transakcji.

use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use crate::adif::{Adif, get};
use crate::band::{ModeGroup, band_for_freq, mode_group};

/// Największa różnica czasu QSO i rekordu potwierdzenia.
pub const MAX_DIFF_SECS: i64 = 30 * 60;

/// Rodzaj importowanego potwierdzenia (wybiera użytkownik).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QslSource {
    Lotw,
    Eqsl,
}

/// Lekki wiersz QSO do dopasowania.
#[derive(Debug, Clone, PartialEq)]
pub struct MatchRow {
    pub id: Uuid,
    pub call: String,
    /// Sekundy od 1970-01-01 UTC.
    pub time: i64,
    pub band: Option<String>,
    pub mode: String,
    pub group: Option<ModeGroup>,
    /// Potwierdzenie tego rodzaju już jest.
    pub confirmed: bool,
}

/// Raport z importu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// Rekordy w pliku.
    pub records: usize,
    /// QSO, które dostały potwierdzenie.
    pub confirmed: usize,
    /// Rekordy pasujące do QSO już potwierdzonego.
    pub already: usize,
    /// Rekordy LoTW bez potwierdzenia (`QSL_RCVD` inne niż `Y`), pominięte.
    pub not_confirmations: usize,
    /// Rekordy bez pasującego QSO: „ZNAK PASMO EMISJA RRRR-MM-DD GG:MM”.
    pub unmatched: Vec<String>,
}

/// Czas rekordu ADIF z `QSO_DATE` i `TIME_ON` (`HHMM` albo `HHMMSS`).
fn record_time(r: &[crate::adif::Field]) -> Option<i64> {
    let d = get(r, "QSO_DATE")?.trim();
    let t = get(r, "TIME_ON")?.trim();
    if !crate::time::is_adif_date(d) || !(t.len() == 4 || t.len() == 6) || !t.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let s = if t.len() == 6 { &t[4..6] } else { "00" };
    crate::time::parse_utc(&format!("{}-{}-{}T{}:{}:{s}Z", &d[..4], &d[4..6], &d[6..], &t[..2], &t[2..4]))
}

fn record_band(r: &[crate::adif::Field]) -> Option<String> {
    let b = get(r, "BAND").map(|b| b.trim().to_uppercase()).filter(|b| !b.is_empty());
    b.or_else(|| {
        let mhz: f64 = get(r, "FREQ")?.trim().parse().ok()?;
        band_for_freq((mhz * 1_000_000.0).round() as i64).map(str::to_owned)
    })
}

fn describe(call: &str, band: Option<&str>, mode: &str, time: Option<i64>) -> String {
    let t = time.map(|t| crate::time::format_utc(t)[..16].replace('T', " ")).unwrap_or_default();
    [call, band.unwrap_or("?"), mode, &t].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" ")
}

/// Dopasowanie rekordów pliku do QSO. Zwraca QSO do potwierdzenia (z datą `YYYYMMDD`)
/// i raport. `today` to data dla rekordów bez `QSLRDATE`.
pub fn plan(source: QslSource, adif: &Adif, rows: &[MatchRow], today: &str) -> (Vec<(Uuid, String)>, ImportReport) {
    let mut by_call: HashMap<String, Vec<&MatchRow>> = HashMap::new();
    for r in rows {
        by_call.entry(r.call.to_uppercase()).or_default().push(r);
    }
    let mut report = ImportReport { records: adif.records.len(), ..Default::default() };
    let mut out = Vec::new();
    let mut matched: HashSet<Uuid> = HashSet::new();
    for rec in &adif.records {
        if source == QslSource::Lotw && !get(rec, "QSL_RCVD").is_some_and(|v| v.trim().eq_ignore_ascii_case("Y")) {
            report.not_confirmations += 1;
            continue;
        }
        let call = get(rec, "CALL").unwrap_or_default().trim().to_uppercase();
        let band = record_band(rec);
        let mode = get(rec, "MODE").unwrap_or_default().trim().to_uppercase();
        let exact_mode = get(rec, "SUBMODE").map(str::trim).filter(|m| !m.is_empty()).unwrap_or(&mode);
        let group = mode_group(&mode);
        let time = record_time(rec);
        let best = time.and_then(|t| {
            by_call
                .get(&call)?
                .iter()
                .filter(|q| q.band.as_deref().is_some_and(|b| Some(b.to_uppercase()) == band) && q.group.is_some() && q.group == group)
                .filter(|q| !matched.contains(&q.id))
                .map(|q| (q, (q.time - t).abs()))
                .filter(|(_, d)| *d <= MAX_DIFF_SECS)
                .min_by_key(|(q, d)| (!q.mode.trim().eq_ignore_ascii_case(exact_mode), *d, q.id))
                .map(|(q, _)| *q)
        });
        let Some(q) = best else {
            report.unmatched.push(describe(&call, band.as_deref(), &mode, time));
            continue;
        };
        matched.insert(q.id);
        if q.confirmed {
            report.already += 1;
            continue;
        }
        // Plik skrzynki eQSL podaje datę w `EQSL_QSLRDATE` (add-eqsl-sync D3).
        let eqsl_date = if source == QslSource::Eqsl { get(rec, "EQSL_QSLRDATE") } else { None };
        let date = eqsl_date
            .map(str::trim)
            .filter(|d| crate::time::is_adif_date(d))
            .or_else(|| get(rec, "QSLRDATE").map(str::trim).filter(|d| crate::time::is_adif_date(d)))
            .unwrap_or(today);
        out.push((q.id, date.to_owned()));
        report.confirmed += 1;
    }
    (out, report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adif::parse;

    fn row(call: &str, time: &str, band: &str, mode: &str, confirmed: bool) -> MatchRow {
        MatchRow {
            id: Uuid::now_v7(),
            call: call.into(),
            time: crate::time::parse_utc(time).unwrap(),
            band: Some(band.into()),
            mode: mode.into(),
            group: mode_group(mode),
            confirmed,
        }
    }

    const LOTW: &[u8] = b"ARRL Logbook of the World Status Report\n<eoh>\n\
        <CALL:6>DL1ABC<BAND:3>20M<MODE:2>CW<QSO_DATE:8>20261201<TIME_ON:6>124000<QSL_RCVD:1>Y<QSLRDATE:8>20261210<eor>\n";

    #[test]
    fn import_raportu_lotw() {
        let rows = [row("DL1ABC", "2026-12-01T12:34:00Z", "20M", "CW", false)];
        let (out, rep) = plan(QslSource::Lotw, &parse(LOTW).unwrap(), &rows, "20261218");
        assert_eq!(out, vec![(rows[0].id, "20261210".to_owned())]);
        assert_eq!(rep, ImportReport { records: 1, confirmed: 1, ..Default::default() });
    }

    #[test]
    fn rekord_bez_pasujacego_qso() {
        let eqsl = b"<CALL:6>OK1XYZ<BAND:3>40M<MODE:3>SSB<QSO_DATE:8>20261201<TIME_ON:4>0815<EOR>";
        let rows = [row("DL1ABC", "2026-12-01T08:15:00Z", "40M", "SSB", false)];
        let (out, rep) = plan(QslSource::Eqsl, &parse(eqsl).unwrap(), &rows, "20261218");
        assert!(out.is_empty());
        assert_eq!(rep.unmatched, vec!["OK1XYZ 40M SSB 2026-12-01 08:15".to_owned()]);
    }

    #[test]
    fn juz_potwierdzone_i_dwa_razy_w_pliku() {
        let rows = [row("DL1ABC", "2026-12-01T12:34:00Z", "20M", "CW", true)];
        let (out, rep) = plan(QslSource::Lotw, &parse(LOTW).unwrap(), &rows, "20261218");
        assert!(out.is_empty());
        assert_eq!(rep.already, 1);
        let mut twice = LOTW.to_vec();
        twice.extend_from_slice(&LOTW[LOTW.iter().position(|&c| c == b'\n').unwrap() + 7..]);
        let rows = [row("DL1ABC", "2026-12-01T12:34:00Z", "20M", "CW", false)];
        let (out, rep) = plan(QslSource::Lotw, &parse(&twice).unwrap(), &rows, "20261218");
        assert_eq!((out.len(), rep.confirmed, rep.already, rep.unmatched.len()), (1, 1, 0, 1));
        let rows = [row("DL1ABC", "2026-12-01T12:34:00Z", "20M", "CW", true)];
        let (_, rep) = plan(QslSource::Lotw, &parse(&twice).unwrap(), &rows, "20261218");
        assert_eq!((rep.already, rep.unmatched.len()), (1, 1));
    }

    #[test]
    fn najblizszy_z_dwoch_kandydatow_i_granice() {
        let rows = [
            row("DL1ABC", "2026-12-01T12:15:00Z", "20M", "CW", false),
            row("DL1ABC", "2026-12-01T12:50:00Z", "20M", "CW", false),
            row("DL1ABC", "2026-12-01T12:40:00Z", "40M", "CW", false),
            row("DL1ABC", "2026-12-01T12:40:00Z", "20M", "SSB", false),
        ];
        let (out, _) = plan(QslSource::Lotw, &parse(LOTW).unwrap(), &rows, "20261218");
        assert_eq!(out, vec![(rows[1].id, "20261210".to_owned())], "12:50 bliżej 12:40 niż 12:15");
        // Ponad 30 minut różnicy: brak dopasowania.
        let far = [row("DL1ABC", "2026-12-01T13:10:01Z", "20M", "CW", false)];
        let (out, rep) = plan(QslSource::Lotw, &parse(LOTW).unwrap(), &far, "20261218");
        assert!(out.is_empty());
        assert_eq!(rep.unmatched.len(), 1);
    }

    #[test]
    fn j61sy_ft4_i_ft8_w_tej_samej_minucie() {
        let rows = [
            row("J61SY", "2026-12-01T21:42:27Z", "160M", "FT8", false),
            row("J61SY", "2026-12-01T21:42:28Z", "160M", "FT4", false),
        ];
        let report = b"<CALL:5>J61SY<BAND:4>160M<MODE:4>MFSK<SUBMODE:3>FT4<QSO_DATE:8>20261201<TIME_ON:4>2142<QSL_RCVD:1>Y<EOR>
            <CALL:5>J61SY<BAND:4>160M<MODE:3>FT8<QSO_DATE:8>20261201<TIME_ON:4>2142<QSL_RCVD:1>Y<EOR>";
        let (out, rep) = plan(QslSource::Lotw, &parse(report).unwrap(), &rows, "20261218");
        assert_eq!(out, vec![(rows[1].id, "20261218".into()), (rows[0].id, "20261218".into())]);
        assert_eq!(rep, ImportReport { records: 2, confirmed: 2, ..Default::default() });
    }

    #[test]
    fn grupa_emisji_i_pasmo_z_czestotliwosci() {
        // LoTW podaje FT4 jako MFSK; QSO w logu jako FT4 (ta sama grupa: cyfrowe). Pasmo z FREQ.
        let f = b"<CALL:6>dl1abc<FREQ:9>14.080000<MODE:4>MFSK<SUBMODE:3>FT4<QSO_DATE:8>20261201<TIME_ON:4>1234<QSL_RCVD:1>Y<EOR>";
        let rows = [row("DL1ABC", "2026-12-01T12:34:15Z", "20M", "FT4", false)];
        let (out, _) = plan(QslSource::Lotw, &parse(f).unwrap(), &rows, "20261218");
        assert_eq!(out, vec![(rows[0].id, "20261218".to_owned())], "bez QSLRDATE: dzisiejsza data");
    }

    #[test]
    fn lotw_bez_qsl_rcvd_pomijany() {
        let f = b"<CALL:6>DL1ABC<BAND:3>20M<MODE:2>CW<QSO_DATE:8>20261201<TIME_ON:4>1234<QSL_RCVD:1>N<EOR>";
        let rows = [row("DL1ABC", "2026-12-01T12:34:00Z", "20M", "CW", false)];
        let (out, rep) = plan(QslSource::Lotw, &parse(f).unwrap(), &rows, "20261218");
        assert!(out.is_empty());
        assert_eq!(rep.not_confirmations, 1);
        // eQSL nie ma tego pola: każdy rekord to potwierdzenie.
        let (out, _) = plan(QslSource::Eqsl, &parse(f).unwrap(), &rows, "20261218");
        assert_eq!(out.len(), 1);
    }

    #[test]
    fn data_z_eqsl_qslrdate() {
        // Plik skrzynki eQSL (add-eqsl-sync D3): data potwierdzenia w EQSL_QSLRDATE.
        let f = b"<CALL:6>OK1XYZ<QSO_DATE:8:D>20261201<TIME_ON:4>1234<BAND:3>40M<MODE:3>SSB<RST_SENT:2>59<QSL_SENT:1>Y<QSL_SENT_VIA:1>E<EQSL_QSL_RCVD:1>Y<EQSL_QSLRDATE:8>20261210 <EOR>";
        let rows = [row("OK1XYZ", "2026-12-01T12:34:00Z", "40M", "SSB", false)];
        let (out, rep) = plan(QslSource::Eqsl, &parse(f).unwrap(), &rows, "20261218");
        assert_eq!(out, vec![(rows[0].id, "20261210".to_owned())]);
        assert_eq!(rep.confirmed, 1);
        // LoTW nie czyta pola eQSL.
        let (out, _) = plan(QslSource::Lotw, &parse(String::from_utf8_lossy(f).replace("<EOR>", "<QSL_RCVD:1>Y<EOR>").as_bytes()).unwrap(), &rows, "20261218");
        assert_eq!(out, vec![(rows[0].id, "20261218".to_owned())]);
    }
}
