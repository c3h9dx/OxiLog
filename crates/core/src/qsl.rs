//! Import potwierdzeń LoTW i eQSL z pliku ADIF (add-dxcc, design.md D5): dopasowanie
//! rekordów do QSO po znaku, paśmie, grupie emisji i czasie (±30 min).
//!
//! Dopasowanie jest czystą funkcją ([`plan`]) na lekkich wierszach QSO, więc testy nie
//! potrzebują bazy; zapis robi [`crate::Logbook::import_confirmations`] w jednej transakcji.

use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use crate::adif::{Adif, get, int_in};
use crate::band::{ModeGroup, band_for_freq, mode_group};
use crate::dxcc::CtyList;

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
    /// Bieżące dane korespondenta w QSO.
    pub details: ContactDetails,
    /// Pasmo i częstotliwość odbioru: od nich zależy kategoria VUCC.
    pub band_rx: Option<String>,
    pub freq_rx: Option<i64>,
}

/// Dane korespondenta i łączności, które podaje raport LoTW (add-lotw-qso-details D1,
/// add-vucc-award D5); `None` = brak wartości.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContactDetails {
    pub dxcc: Option<u16>,
    pub cqz: Option<u8>,
    pub ituz: Option<u8>,
    pub grid: Option<String>,
    pub state: Option<String>,
    pub cnty: Option<String>,
    pub iota: Option<String>,
    pub prop_mode: Option<String>,
    pub sat_name: Option<String>,
    pub vucc_grids: Option<String>,
}

/// Zmiana danych korespondenta w QSO: w `set` są tylko pola do zapisania.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailsUpdate {
    pub id: Uuid,
    pub set: ContactDetails,
    /// Kontynent nowego DXCC; zapisywany (także pusty) tylko razem z `set.dxcc`.
    pub cont: Option<String>,
}

/// Niepusta wartość QSO zastąpiona inną wartością z LoTW (D3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overwrite {
    pub call: String,
    /// Czas QSO UTC, `RRRR-MM-DD GG:MM`.
    pub time: String,
    /// Nazwa pola ADIF: `DXCC`, `CQZ` albo `ITUZ`.
    pub field: &'static str,
    pub old: u16,
    pub new: u16,
}

/// Lokator QSO, którego nie ma w potwierdzeniu LoTW (add-vucc-award D5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridMismatch {
    pub call: String,
    /// Czas QSO UTC, `RRRR-MM-DD GG:MM`.
    pub time: String,
    /// Czteroznakowe lokatory QSO i potwierdzenia, po przecinku.
    pub log: String,
    pub lotw: String,
}

/// Wynik dopasowania pliku do logu: co zapisać i raport.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    /// QSO do potwierdzenia z datą `YYYYMMDD`.
    pub confirmations: Vec<(Uuid, String)>,
    pub details: Vec<DetailsUpdate>,
    pub report: ImportReport,
}

/// Rekord bez pasującego QSO (add-import-problems-window D2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unmatched {
    /// Numer rekordu (od 1).
    pub record: usize,
    /// „ZNAK PASMO EMISJA RRRR-MM-DD GG:MM”.
    pub description: String,
    pub fields: Vec<crate::adif::Field>,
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
    /// Rekordy bez pasującego QSO, w kolejności z pliku.
    pub unmatched: Vec<Unmatched>,
    /// QSO ze zmienionymi danymi korespondenta; `None` dla źródła, które ich nie podaje (eQSL).
    pub details_changed: Option<usize>,
    /// Nadpisane wartości DXCC i stref.
    pub overwritten: Vec<Overwrite>,
    /// Lokatory QSO z kategorii VUCC niezgodne z potwierdzeniem LoTW.
    pub grid_mismatches: Vec<GridMismatch>,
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

/// `RRRR-MM-DD GG:MM` UTC.
fn minutes(t: i64) -> String {
    crate::time::format_utc(t)[..16].replace('T', " ")
}

/// Dane korespondenta z rekordu; niepoprawna wartość jest pomijana (D1).
fn record_details(r: &[crate::adif::Field]) -> ContactDetails {
    let text = |name: &str| get(r, name).map(str::trim).filter(|v| !v.is_empty());
    let int = |name: &str, min: i64, max: i64| text(name).and_then(|v| int_in(v, min, max));
    ContactDetails {
        // 0: korespondent zadeklarował w certyfikacie pracę poza podmiotem (accept-dxcc-zero D4).
        dxcc: int("DXCC", 0, 999).map(|n| n as u16),
        cqz: int("CQZ", 1, 40).map(|n| n as u8),
        ituz: int("ITUZ", 1, 90).map(|n| n as u8),
        grid: text("GRIDSQUARE").map(str::to_uppercase).filter(|g| crate::logbook::is_maidenhead(g)),
        state: text("STATE").map(str::to_owned),
        cnty: text("CNTY").map(str::to_owned),
        iota: text("IOTA").map(crate::refs::normalize).filter(|r| crate::refs::is_iota(r)),
        prop_mode: text("PROP_MODE").and_then(crate::band::prop_mode).map(str::to_owned),
        sat_name: text("SAT_NAME").map(str::to_owned),
        vucc_grids: text("VUCC_GRIDS").and_then(crate::vucc::parse_grid_list),
    }
}

/// Zmiana QSO `q` po danych `new` z LoTW (D2): DXCC i strefy zastępują wartości QSO,
/// pozostałe pola trafiają tylko w puste miejsca. Nazwa satelity wymaga propagacji SAT, a
/// lokator i lokatory graniczne nie mogą sobie przeczyć (add-vucc-award D5).
fn details_update(q: &MatchRow, new: ContactDetails, cty: Option<&CtyList>) -> Option<DetailsUpdate> {
    let old = &q.details;
    let fill = |new: Option<String>, old: &Option<String>| new.filter(|_| old.as_deref().is_none_or(|v| v.trim().is_empty()));
    let grid = fill(new.grid, &old.grid).filter(|g| crate::vucc::list_allows(old.vucc_grids.as_deref(), Some(g)));
    let prop_mode = fill(new.prop_mode, &old.prop_mode);
    let satellite = prop_mode.as_ref().or(old.prop_mode.as_ref()).is_some_and(|p| p.eq_ignore_ascii_case("SAT"));
    let set = ContactDetails {
        dxcc: new.dxcc.filter(|_| new.dxcc != old.dxcc),
        cqz: new.cqz.filter(|_| new.cqz != old.cqz),
        ituz: new.ituz.filter(|_| new.ituz != old.ituz),
        vucc_grids: fill(new.vucc_grids, &old.vucc_grids)
            .filter(|v| crate::vucc::list_allows(Some(v), grid.as_deref().or(old.grid.as_deref()))),
        sat_name: fill(new.sat_name, &old.sat_name).filter(|_| satellite),
        prop_mode,
        grid,
        state: fill(new.state, &old.state),
        cnty: fill(new.cnty, &old.cnty),
        iota: fill(new.iota, &old.iota),
    };
    if set == ContactDetails::default() {
        return None;
    }
    let cont = set.dxcc.and_then(|d| cty?.cont(d));
    Some(DetailsUpdate { id: q.id, set, cont })
}

/// Niezgodność lokatorów QSO (po uzupełnieniu danymi `set`) z rekordem LoTW. Tylko QSO z kategorii
/// VUCC: na KF lokatory z callbooków często różnią się od LoTW. Rekord bez lokatora nic nie mówi.
fn grid_mismatch(q: &MatchRow, record: &ContactDetails, set: Option<&ContactDetails>) -> Option<GridMismatch> {
    use crate::vucc::{Contact, category, square, squares};
    let after = |f: fn(&ContactDetails) -> &Option<String>| set.and_then(|s| f(s).as_deref()).or(f(&q.details).as_deref());
    let time = crate::time::format_utc(q.time);
    category(Contact {
        time: &time,
        band: q.band.as_deref(),
        freq_hz: None,
        prop_mode: after(|d| &d.prop_mode),
        band_rx: q.band_rx.as_deref(),
        freq_rx: q.freq_rx,
    })?;
    let mut lotw = squares(record.vucc_grids.as_deref(), None);
    lotw.extend(record.grid.as_deref().and_then(square));
    let log = squares(after(|d| &d.vucc_grids), after(|d| &d.grid));
    if lotw.is_empty() || log.is_subset(&lotw) {
        return None;
    }
    let join = |s: std::collections::BTreeSet<String>| s.into_iter().collect::<Vec<_>>().join(",");
    Some(GridMismatch { call: q.call.clone(), time: minutes(q.time), log: join(log), lotw: join(lotw) })
}

fn overwrites(q: &MatchRow, set: &ContactDetails) -> impl Iterator<Item = Overwrite> {
    let (call, time, old) = (q.call.clone(), minutes(q.time), &q.details);
    [
        ("DXCC", old.dxcc, set.dxcc),
        ("CQZ", old.cqz.map(u16::from), set.cqz.map(u16::from)),
        ("ITUZ", old.ituz.map(u16::from), set.ituz.map(u16::from)),
    ]
    .into_iter()
    .filter_map(move |(field, old, new)| Some(Overwrite { call: call.clone(), time: time.clone(), field, old: old?, new: new? }))
}

fn describe(call: &str, band: Option<&str>, mode: &str, time: Option<i64>) -> String {
    let t = time.map(minutes).unwrap_or_default();
    [call, band.unwrap_or("?"), mode, &t].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" ")
}

/// Dopasowanie rekordów pliku do QSO: potwierdzenia, zmiany danych korespondenta (tylko LoTW)
/// i raport. `today` to data dla rekordów bez `QSLRDATE`, `cty` daje kontynent nowego DXCC.
pub fn plan(source: QslSource, adif: &Adif, rows: &[MatchRow], today: &str, cty: Option<&CtyList>) -> Plan {
    let mut by_call: HashMap<String, Vec<&MatchRow>> = HashMap::new();
    for r in rows {
        by_call.entry(r.call.to_uppercase()).or_default().push(r);
    }
    let mut report = ImportReport { records: adif.records.len(), ..Default::default() };
    let mut out = Vec::new();
    let mut details = Vec::new();
    let mut matched: HashSet<Uuid> = HashSet::new();
    for (i, rec) in adif.records.iter().enumerate() {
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
            let description = describe(&call, band.as_deref(), &mode, time);
            report.unmatched.push(Unmatched { record: i + 1, description, fields: rec.clone() });
            continue;
        };
        matched.insert(q.id);
        // Także dla QSO już potwierdzonego: dane mogły dojść później.
        if source == QslSource::Lotw {
            let record = record_details(rec);
            let update = details_update(q, record.clone(), cty);
            report.grid_mismatches.extend(grid_mismatch(q, &record, update.as_ref().map(|u| &u.set)));
            if let Some(update) = update {
                report.overwritten.extend(overwrites(q, &update.set));
                details.push(update);
            }
        }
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
    if source == QslSource::Lotw {
        report.details_changed = Some(details.len());
    }
    Plan { confirmations: out, details, report }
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
            details: ContactDetails::default(),
            band_rx: None,
            freq_rx: None,
        }
    }

    /// Same potwierdzenia i raport, bez listy krajów.
    fn plan(source: QslSource, adif: &Adif, rows: &[MatchRow], today: &str) -> (Vec<(Uuid, String)>, ImportReport) {
        let p = super::plan(source, adif, rows, today, None);
        (p.confirmations, p.report)
    }

    const LOTW: &[u8] = b"ARRL Logbook of the World Status Report\n<eoh>\n\
        <CALL:6>DL1ABC<BAND:3>20M<MODE:2>CW<QSO_DATE:8>20261201<TIME_ON:6>124000<QSL_RCVD:1>Y<QSLRDATE:8>20261210<eor>\n";

    #[test]
    fn import_raportu_lotw() {
        let rows = [row("DL1ABC", "2026-12-01T12:34:00Z", "20M", "CW", false)];
        let (out, rep) = plan(QslSource::Lotw, &parse(LOTW).unwrap(), &rows, "20261218");
        assert_eq!(out, vec![(rows[0].id, "20261210".to_owned())]);
        assert_eq!(rep, ImportReport { records: 1, confirmed: 1, details_changed: Some(0), ..Default::default() });
    }

    #[test]
    fn rekord_bez_pasujacego_qso() {
        let eqsl = b"<CALL:6>OK1XYZ<BAND:3>40M<MODE:3>SSB<QSO_DATE:8>20261201<TIME_ON:4>0815<EOR>";
        let rows = [row("DL1ABC", "2026-12-01T08:15:00Z", "40M", "SSB", false)];
        let adif = parse(eqsl).unwrap();
        let (out, rep) = plan(QslSource::Eqsl, &adif, &rows, "20261218");
        assert!(out.is_empty());
        let description = "OK1XYZ 40M SSB 2026-12-01 08:15".to_owned();
        assert_eq!(rep.unmatched, [Unmatched { record: 1, description, fields: adif.records[0].clone() }]);
    }

    /// add-import-problems-window, „Rekord LoTW bez potwierdzenia”: pominięty, ale liczony
    /// w numerach rekordów.
    #[test]
    fn rekord_lotw_bez_potwierdzenia_nie_jest_niedopasowany() {
        let file = b"<CALL:6>OK1AAA<BAND:3>40M<MODE:2>CW<QSO_DATE:8>20261201<TIME_ON:4>0815<QSL_RCVD:1>N<EOR>\
            <CALL:6>OK1XYZ<BAND:3>40M<MODE:2>CW<QSO_DATE:8>20261201<TIME_ON:4>0815<QSL_RCVD:1>Y<EOR>";
        let (_, rep) = plan(QslSource::Lotw, &parse(file).unwrap(), &[], "20261218");
        assert_eq!((rep.not_confirmations, rep.unmatched.len(), rep.unmatched[0].record), (1, 1, 2));
        assert!(rep.unmatched[0].description.starts_with("OK1XYZ"));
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
        assert_eq!(rep, ImportReport { records: 2, confirmed: 2, details_changed: Some(0), ..Default::default() });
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

    // ---- Dane korespondenta (add-lotw-qso-details 2.1) ----

    fn cty() -> CtyList {
        CtyList::parse(include_str!("../testdata/cty.csv")).unwrap()
    }

    fn j61sy(details: ContactDetails) -> MatchRow {
        MatchRow { details, ..row("J61SY", "2026-11-10T22:15:00Z", "160M", "FT8", false) }
    }

    /// Plan dla jednego rekordu J61SY z podanymi polami.
    fn details(source: QslSource, q: &MatchRow, fields: &[(&str, &str)], cty: Option<&CtyList>) -> Plan {
        let mut r = String::from("<CALL:5>J61SY<BAND:4>160M<MODE:3>FT8<QSO_DATE:8>20261110<TIME_ON:6>221500<QSL_RCVD:1>Y");
        for (name, value) in fields {
            r.push_str(&format!("<{name}:{}>{value}", value.len()));
        }
        super::plan(source, &parse(format!("{r}<EOR>").as_bytes()).unwrap(), std::slice::from_ref(q), "20261220", cty)
    }

    #[test]
    fn dxcc_z_lotw_zastepuje_wyliczone_ze_znaku() {
        let q = j61sy(ContactDetails { dxcc: Some(96), cqz: Some(9), ..Default::default() });
        let p = details(QslSource::Lotw, &q, &[("DXCC", "097"), ("COUNTRY", "ST. LUCIA"), ("CQZ", "08"), ("ITUZ", "11"), ("GRIDSQUARE", "fk93")], Some(&cty()));
        let set = ContactDetails { dxcc: Some(97), cqz: Some(8), ituz: Some(11), grid: Some("FK93".into()), ..Default::default() };
        assert_eq!(p.details, [DetailsUpdate { id: q.id, set, cont: Some("NA".into()) }]);
        assert_eq!((p.report.confirmed, p.report.details_changed), (1, Some(1)));
        // Nadpisania: DXCC i CQZ; ITUZ było puste.
        let o = |field, old, new| Overwrite { call: "J61SY".into(), time: "2026-11-10 22:15".into(), field, old, new };
        assert_eq!(p.report.overwritten, [o("DXCC", 96, 97), o("CQZ", 9, 8)]);
    }

    #[test]
    fn puste_pola_uzupelniane_a_wpisane_zostaja() {
        // „Lokator w QSO zostaje”: także w QSO już potwierdzonym.
        let mut q = j61sy(ContactDetails { grid: Some("FK93LU".into()), ..Default::default() });
        q.confirmed = true;
        let p = details(QslSource::Lotw, &q, &[("GRIDSQUARE", "FK93"), ("STATE", "NY")], None);
        assert_eq!(p.details[0].set, ContactDetails { state: Some("NY".into()), ..Default::default() });
        assert_eq!((p.report.already, p.report.confirmed, p.report.details_changed), (1, 0, Some(1)));
        assert!(p.report.overwritten.is_empty());
        // „Hrabstwo i IOTA”.
        let p = details(QslSource::Lotw, &j61sy(Default::default()), &[("CNTY", "CT,HARTFORD"), ("IOTA", "na-046")], None);
        assert_eq!(p.details[0].set, ContactDetails { cnty: Some("CT,HARTFORD".into()), iota: Some("NA-046".into()), ..Default::default() });
        let full = ContactDetails { state: Some("CT".into()), cnty: Some("CT,TOLLAND".into()), iota: Some("NA-001".into()), ..Default::default() };
        let p = details(QslSource::Lotw, &j61sy(full), &[("STATE", "NY"), ("CNTY", "CT,HARTFORD"), ("IOTA", "NA-046")], None);
        assert!(p.details.is_empty());
    }

    #[test]
    fn niepoprawne_i_te_same_wartosci_bez_zmian() {
        let q = j61sy(ContactDetails { dxcc: Some(97), cqz: Some(5), ituz: Some(11), ..Default::default() });
        let bad = [("DXCC", "1000"), ("CQZ", "55"), ("ITUZ", "x"), ("GRIDSQUARE", "ZZ99"), ("IOTA", "NA46"), ("STATE", " ")];
        for fields in [&bad[..], &[("DXCC", "097"), ("CQZ", "05"), ("ITUZ", "11")]] {
            let p = details(QslSource::Lotw, &q, fields, Some(&cty()));
            assert_eq!((p.details.len(), p.report.details_changed, p.report.overwritten.len()), (0, Some(0), 0), "{fields:?}");
        }
    }

    #[test]
    fn kontynent_po_zmianie_dxcc() {
        let q = j61sy(ContactDetails { dxcc: Some(230), ..Default::default() });
        let cont = |dxcc: &str, cty: Option<&CtyList>| details(QslSource::Lotw, &q, &[("DXCC", dxcc), ("COUNTRY", "GERMANY")], cty).details.remove(0).cont;
        let cty = cty();
        assert_eq!(cont("081", Some(&cty)), None, "kraj skreślony");
        assert_eq!(cont("024", Some(&cty)).as_deref(), Some("AF"), "Bouvet: prefiks 3Y/b");
        assert_eq!(cont("097", None), None, "bez listy krajów");
    }

    // ---- Propagacja i lokatory VUCC (add-vucc-award 3.1, 3.2) ----

    /// QSO z DL1ABC na podanym paśmie i plan dla jego potwierdzenia z polami `fields`.
    fn vucc(band: &str, d: ContactDetails, fields: &[(&str, &str)]) -> (ContactDetails, Vec<GridMismatch>) {
        let q = MatchRow { details: d, ..row("DL1ABC", "2026-11-10T22:15:00Z", band, "CW", false) };
        let mut r = format!("<CALL:6>DL1ABC<BAND:{}>{band}<MODE:2>CW<QSO_DATE:8>20261110<TIME_ON:6>221500<QSL_RCVD:1>Y", band.len());
        for (name, value) in fields {
            r.push_str(&format!("<{name}:{}>{value}", value.len()));
        }
        let mut p = super::plan(QslSource::Lotw, &parse(format!("{r}<EOR>").as_bytes()).unwrap(), &[q], "20261220", None);
        assert_eq!(p.report.details_changed, Some(p.details.len()));
        (p.details.pop().map(|d| d.set).unwrap_or_default(), p.report.grid_mismatches)
    }

    fn with(grid: &str, vucc_grids: &str, prop_mode: &str) -> ContactDetails {
        let v = |s: &str| (!s.is_empty()).then(|| s.to_owned());
        ContactDetails { grid: v(grid), vucc_grids: v(vucc_grids), prop_mode: v(prop_mode), ..Default::default() }
    }

    #[test]
    fn propagacja_i_satelita_z_lotw() {
        let sat = [("PROP_MODE", "SAT"), ("SAT_NAME", "RS-44")];
        let name = Some("RS-44".to_owned());
        assert_eq!(vucc("2M", with("", "", ""), &sat).0, ContactDetails { sat_name: name.clone(), ..with("", "", "SAT") });
        assert_eq!(vucc("6M", with("", "", "ES"), &[("PROP_MODE", "F2")]).0, ContactDetails::default(), "wpisana propagacja zostaje");
        assert_eq!(vucc("2M", with("", "", "ES"), &sat).0, ContactDetails::default(), "satelita tylko do QSO z SAT");
        assert_eq!(vucc("2M", with("", "", "SAT"), &sat).0, ContactDetails { sat_name: name, ..Default::default() });
        assert_eq!(vucc("2M", with("", "", ""), &[("PROP_MODE", "XYZ"), ("SAT_NAME", "RS-44"), ("VUCC_GRIDS", "JO90,JO92")]).0, ContactDetails::default());
    }

    #[test]
    fn lokatory_graniczne_z_lotw() {
        let border = [("VUCC_GRIDS", "JO90,JO91")];
        assert_eq!(vucc("2M", with("JO90AB", "", ""), &border), (with("", "JO90,JO91", ""), vec![]));
        assert_eq!(vucc("2M", with("JO80", "", ""), &border).0, ContactDetails::default(), "lokator QSO spoza listy");
        assert_eq!(vucc("2M", with("", "JO90,JO91", ""), &[("GRIDSQUARE", "JO80")]).0, ContactDetails::default(), "lokator spoza listy QSO");
        assert_eq!(vucc("2M", with("", "JO90,JO91", ""), &[("GRIDSQUARE", "JO91")]).0, with("JO91", "", ""));
        // Sprzeczny rekord: lokator wygrywa z listą.
        assert_eq!(vucc("2M", with("", "", ""), &[("GRIDSQUARE", "JO80"), border[0]]).0, with("JO80", "", ""));
    }

    #[test]
    fn lokator_niezgodny_z_lotw() {
        let mismatch = |log: &str, lotw: &str| {
            vec![GridMismatch { call: "DL1ABC".into(), time: "2026-11-10 22:15".into(), log: log.into(), lotw: lotw.into() }]
        };
        let jo90 = [("GRIDSQUARE", "JO90")];
        assert_eq!(vucc("2M", with("JO91", "", ""), &jo90).1, mismatch("JO91", "JO90"));
        assert_eq!(vucc("2M", with("JO90AB", "", ""), &jo90).1, [], "dokładniejszy lokator w logu");
        assert_eq!(vucc("20M", with("JO91", "", ""), &jo90).1, [], "KF");
        assert_eq!(vucc("20M", with("JO91", "", "SAT"), &jo90).1, mismatch("JO91", "JO90"), "satelita na każdym paśmie");
        assert_eq!(vucc("20M", with("JO91", "", ""), &[jo90[0], ("PROP_MODE", "SAT")]).1, mismatch("JO91", "JO90"), "SAT z tego rekordu");
        assert_eq!(vucc("2M", with("JO91", "", ""), &[]).1, [], "rekord bez lokatora");
        assert_eq!(vucc("2M", with("", "", ""), &jo90).1, [], "uzupełniony lokator");
        assert_eq!(vucc("2M", with("JO80", "", ""), &[("VUCC_GRIDS", "JO90,JO91")]).1, mismatch("JO80", "JO90,JO91"));
        assert_eq!(vucc("2M", with("JO90", "JO90,JO91", ""), &jo90).1, mismatch("JO90,JO91", "JO90"));
        // eQSL nie porównuje lokatorów.
        let q = MatchRow { details: with("JO91", "", ""), ..row("DL1ABC", "2026-12-01T12:34:00Z", "2M", "CW", false) };
        let f = String::from_utf8_lossy(LOTW).replace("<BAND:3>20M", "<BAND:2>2M<GRIDSQUARE:4>JO90");
        assert_eq!(super::plan(QslSource::Eqsl, &parse(f.as_bytes()).unwrap(), &[q], "20261220", None).report.grid_mismatches, []);
    }

    #[test]
    fn eqsl_nie_zmienia_danych_korespondenta() {
        let p = details(QslSource::Eqsl, &j61sy(Default::default()), &[("DXCC", "097"), ("GRIDSQUARE", "FK93"), ("STATE", "NY")], Some(&cty()));
        assert!(p.details.is_empty());
        assert_eq!((p.report.confirmed, p.report.details_changed), (1, None));
    }
}
