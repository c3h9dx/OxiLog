//! Stan „zrobione/potwierdzone” logu dla okna DXCC, Clustera i Band Mapy (add-dxcc D4).
//!
//! Źródłem jest zestawienie z rdzenia ([`WorkedRow`]): kilka tysięcy kombinacji nawet dla
//! dużego logu. Z niego powstają mapy kluczy (kraj, kraj na paśmie, kraj w grupie emisji,
//! strefa, referencje) z informacją „potwierdzone”. Zapis QSO dopisuje jego wiersz
//! przyrostowo; edycja, import i przeliczenie przebudowują całość.

use std::collections::HashMap;

use oxilog_core::band::{ModeGroup, mode_group};
use oxilog_core::dxcc::CtyList;
use oxilog_core::spot::Spot;
use oxilog_core::model::{ContactedRefs, Qso, WorkedRow};

use crate::state::RefKind;

/// Stan klucza w logu; brak wpisu oznacza, że nie ma żadnego QSO.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Worked,
    Confirmed,
}

/// Stopień oznaczenia nowości (D4): czerwony albo pomarańczowy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mark {
    /// Pomarańczowy: są QSO, ale żadne nie jest potwierdzone.
    Unconfirmed,
    /// Czerwony: nie ma żadnego pasującego QSO.
    New,
}

/// Oznaczenie dla stanu klucza: brak QSO → nowy, bez potwierdzenia → niepotwierdzony.
pub fn mark(s: Option<Status>) -> Option<Mark> {
    match s {
        None => Some(Mark::New),
        Some(Status::Worked) => Some(Mark::Unconfirmed),
        Some(Status::Confirmed) => None,
    }
}

/// Referencje QSO jako pary (rodzaj, referencja); POTA może mieć kilka po przecinku.
fn refs(r: &ContactedRefs) -> Vec<(RefKind, String)> {
    let mut out = Vec::new();
    for (k, v) in [(RefKind::Sota, &r.sota_ref), (RefKind::Pota, &r.pota_ref), (RefKind::Wwff, &r.wwff_ref), (RefKind::Iota, &r.iota)] {
        for one in v.iter().flat_map(|v| v.split(',')).map(str::trim).filter(|s| !s.is_empty()) {
            out.push((k, one.to_uppercase()));
        }
    }
    out
}

/// Oznaczenia nowości jednego spotu (D4, D7).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SpotMarks {
    /// Cały wiersz: kraj DXCC stacji.
    pub row: Option<Mark>,
    /// Komórka pasma: kraj na paśmie spotu.
    pub band: Option<Mark>,
    /// Komórka emisji: kraj w grupie emisji na paśmie spotu.
    pub mode: Option<Mark>,
    /// Komórka SOTA: referencja na dowolnym paśmie.
    pub sota: Option<Mark>,
}

impl SpotMarks {
    /// Najmocniejsze oznaczenie (kolor podpisu na Band Mapie).
    pub fn strongest(&self) -> Option<Mark> {
        [self.row, self.band, self.mode, self.sota].into_iter().flatten().max()
    }
}

/// Wiersz zestawienia dla jednego zapisanego QSO (przyrostowe dopisanie do stanów).
pub fn worked_row(q: &Qso) -> WorkedRow {
    WorkedRow {
        dxcc: q.dxcc.dxcc,
        band: q.band.clone().or_else(|| q.freq_hz.and_then(oxilog_core::band::band_for_freq).map(str::to_owned)),
        mode: q.mode.clone(),
        cqz: q.dxcc.cqz,
        cont: q.dxcc.cont.as_ref().map(|c| c.to_uppercase()),
        state: q.state.as_ref().map(|s| s.trim().to_uppercase()).filter(|s| !s.is_empty()),
        refs: q.refs.clone(),
        confirmed: q.qsl.lotw.received() || q.qsl.card.received(),
        eqsl: q.qsl.eqsl.received(),
        qsos: 1,
        first: Some(q.qso_time.clone()),
        station_call: q.station.text("station_call").map(str::to_owned),
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct DxccState {
    rows: Vec<WorkedRow>,
    count_eqsl: bool,
    /// Zestawienie wczytane z logu (przed wczytaniem okna pokazują „wczytywanie”).
    loaded: bool,
    entity: HashMap<u16, bool>,
    entity_band: HashMap<(u16, String), bool>,
    entity_group: HashMap<(u16, ModeGroup), bool>,
    entity_band_group: HashMap<(u16, String, ModeGroup), bool>,
    zone: HashMap<u8, bool>,
    refs: HashMap<(RefKind, String), bool>,
}

fn put<K: std::hash::Hash + Eq>(m: &mut HashMap<K, bool>, k: K, confirmed: bool) {
    *m.entry(k).or_insert(false) |= confirmed;
}

fn status<K: std::hash::Hash + Eq>(m: &HashMap<K, bool>, k: &K) -> Option<Status> {
    m.get(k).map(|&c| if c { Status::Confirmed } else { Status::Worked })
}

impl DxccState {
    /// Stan z zestawienia rdzenia.
    pub fn from_rows(rows: Vec<WorkedRow>, count_eqsl: bool) -> Self {
        let mut s = Self { rows, count_eqsl, loaded: true, ..Default::default() };
        s.rebuild();
        s
    }

    pub fn is_loaded(&self) -> bool {
        self.loaded
    }

    /// Zmiana ustawienia eQSL: mapy liczone od nowa z tych samych wierszy.
    pub fn set_count_eqsl(&mut self, on: bool) {
        if self.count_eqsl != on {
            self.count_eqsl = on;
            self.rebuild();
        }
    }

    fn rebuild(&mut self) {
        let rows = std::mem::take(&mut self.rows);
        let (loaded, count_eqsl) = (self.loaded, self.count_eqsl);
        *self = Self { count_eqsl, loaded, ..Default::default() };
        for r in &rows {
            self.add(r);
        }
        self.rows = rows;
    }

    fn add(&mut self, r: &WorkedRow) {
        let c = r.confirmed || (self.count_eqsl && r.eqsl);
        let band = r.band.as_ref().map(|b| b.to_uppercase());
        let group = mode_group(&r.mode);
        if let Some(d) = r.dxcc {
            put(&mut self.entity, d, c);
            if let Some(b) = &band {
                put(&mut self.entity_band, (d, b.clone()), c);
            }
            if let Some(g) = group {
                put(&mut self.entity_group, (d, g), c);
                if let Some(b) = &band {
                    put(&mut self.entity_band_group, (d, b.clone(), g), c);
                }
            }
        }
        if let Some(z) = r.cqz {
            put(&mut self.zone, z, c);
        }
        for k in refs(&r.refs) {
            put(&mut self.refs, k, c);
        }
    }

    /// Zapisane QSO dopisane przyrostowo (nowe QSO nie ma potwierdzeń).
    pub fn add_qso(&mut self, q: &Qso) {
        let row = worked_row(q);
        self.add(&row);
        self.rows.push(row);
    }

    pub fn entity(&self, dxcc: u16) -> Option<Status> {
        status(&self.entity, &dxcc)
    }

    pub fn entity_band(&self, dxcc: u16, band: &str) -> Option<Status> {
        status(&self.entity_band, &(dxcc, band.to_uppercase()))
    }

    pub fn entity_group(&self, dxcc: u16, g: ModeGroup) -> Option<Status> {
        status(&self.entity_group, &(dxcc, g))
    }

    pub fn entity_band_group(&self, dxcc: u16, band: &str, g: ModeGroup) -> Option<Status> {
        status(&self.entity_band_group, &(dxcc, band.to_uppercase(), g))
    }

    pub fn zone(&self, cqz: u8) -> Option<Status> {
        status(&self.zone, &cqz)
    }

    pub fn reference(&self, kind: RefKind, r: &str) -> Option<Status> {
        status(&self.refs, &(kind, r.trim().to_uppercase()))
    }

    /// Oznaczenia nowości spotu (D4). Znak według kraju, pasmo według kraju na paśmie,
    /// emisja według kraju w grupie emisji na paśmie spotu, SOTA według referencji na
    /// dowolnym paśmie. Bez listy krajów zostaje tylko SOTA; przed wczytaniem zestawienia
    /// brak oznaczeń.
    pub fn spot_marks(&self, cty: Option<&CtyList>, spot: &Spot) -> SpotMarks {
        if !self.loaded {
            return SpotMarks::default();
        }
        let mut m = SpotMarks { sota: spot.sota_ref.as_deref().and_then(|r| mark(self.reference(RefKind::Sota, r))), ..Default::default() };
        let Some(dxcc) = cty.and_then(|c| c.lookup(&spot.dx_call)).map(|i| i.dxcc) else { return m };
        m.row = mark(self.entity(dxcc));
        if let Some(band) = spot.band {
            m.band = mark(self.entity_band(dxcc, band));
            if let Some(g) = spot.mode.and_then(mode_group) {
                m.mode = mark(self.entity_band_group(dxcc, band, g));
            }
        }
        m
    }

    /// Pasma, na których kraj ma QSO (do tabeli okna DXCC).
    pub fn entity_bands(&self, dxcc: u16) -> Vec<String> {
        let mut v: Vec<String> = self.entity_band.keys().filter(|(d, _)| *d == dxcc).map(|(_, b)| b.clone()).collect();
        v.sort();
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(dxcc: u16, band: &str, mode: &str, confirmed: bool, eqsl: bool) -> WorkedRow {
        WorkedRow { dxcc: Some(dxcc), band: Some(band.into()), mode: mode.into(), cqz: Some(25), confirmed, eqsl, ..Default::default() }
    }

    const JA: u16 = 339;

    #[test]
    fn ft8_jako_cyfrowe() {
        let s = DxccState::from_rows(vec![w(JA, "20M", "FT8", false, false)], false);
        assert_eq!(s.entity_band_group(JA, "20M", ModeGroup::Digital), Some(Status::Worked));
        assert_eq!(s.entity_band_group(JA, "20M", ModeGroup::Cw), None);
        assert_eq!(s.entity_band_group(JA, "20M", ModeGroup::Phone), None);
    }

    #[test]
    fn kraj_zrobiony_i_potwierdzony() {
        let s = DxccState::from_rows(vec![w(JA, "20M", "CW", true, false), w(JA, "40M", "CW", false, false)], false);
        assert_eq!(s.entity_band_group(JA, "20M", ModeGroup::Cw), Some(Status::Confirmed));
        assert_eq!(s.entity_band_group(JA, "40m", ModeGroup::Cw), Some(Status::Worked));
        assert_eq!(s.entity_band_group(JA, "15M", ModeGroup::Cw), None);
        assert_eq!(s.entity(JA), Some(Status::Confirmed));
        assert_eq!(s.entity_bands(JA), vec!["20M".to_owned(), "40M".to_owned()]);
    }

    #[test]
    fn wlaczenie_eqsl() {
        let mut s = DxccState::from_rows(vec![w(JA, "20M", "CW", false, true)], false);
        assert_eq!(s.entity_band_group(JA, "20M", ModeGroup::Cw), Some(Status::Worked));
        s.set_count_eqsl(true);
        assert_eq!(s.entity_band_group(JA, "20M", ModeGroup::Cw), Some(Status::Confirmed));
        s.set_count_eqsl(false);
        assert_eq!(s.entity_band_group(JA, "20M", ModeGroup::Cw), Some(Status::Worked));
    }

    #[test]
    fn nowe_pasmo() {
        let s = DxccState::from_rows(vec![w(JA, "20M", "CW", false, false)], false);
        assert_eq!(mark(s.entity(JA)), Some(Mark::Unconfirmed), "nie „nowy kraj”");
        assert_eq!(mark(s.entity_band(JA, "40M")), Some(Mark::New), "nowy kraj na paśmie");
        assert_eq!(s.zone(25), Some(Status::Worked));
        assert_eq!(s.zone(26), None);
    }

    #[test]
    fn zapis_qso_przyrostowo_jak_przebudowa() {
        let base = vec![w(JA, "20M", "CW", false, false), w(230, "40M", "SSB", true, false)];
        let mut inc = DxccState::from_rows(base.clone(), false);
        assert_eq!(inc.entity(291), None);
        let q = Qso {
            id: uuid::Uuid::now_v7(),
            profile_id: None,
            call: "W1ABC".into(),
            qso_time: "2026-12-18T12:00:00Z".into(),
            freq_hz: Some(7_025_000),
            band: None,
            mode: "CW".into(),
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
            refs: ContactedRefs { sota_ref: Some("W1/HA-001".into()), pota_ref: Some("K-0001,K-0002".into()), ..Default::default() },
            dxcc: oxilog_core::model::DxccFields { dxcc: Some(291), cqz: Some(5), ..Default::default() },
            qsl: Default::default(),
            upload: Default::default(),
            card_sent: Default::default(),
            operator: None,
            station: Default::default(),
            overridden: Default::default(),
        };
        inc.add_qso(&q);
        let mut rows = base;
        rows.push(WorkedRow {
            dxcc: Some(291),
            band: Some("40M".into()),
            mode: "CW".into(),
            cqz: Some(5),
            refs: q.refs.clone(),
            qsos: 1,
            first: Some(q.qso_time.clone()),
            ..Default::default()
        });
        let full = DxccState::from_rows(rows, false);
        assert_eq!(inc, full);
        assert_eq!(inc.entity_band(291, "40M"), Some(Status::Worked));
        assert_eq!(inc.reference(RefKind::Pota, "k-0002"), Some(Status::Worked));
        assert_eq!(inc.reference(RefKind::Sota, "OK/KR-001"), None);
    }

    fn spot(call: &str, khz: i64, comment: &str, sota: Option<&str>) -> Spot {
        let freq_hz = khz * 1000;
        Spot {
            id: 1,
            time: 0,
            dx_call: call.into(),
            freq_hz,
            band: oxilog_core::band::band_for_freq(freq_hz),
            mode: oxilog_core::spot::mode_from_comment(comment).or_else(|| oxilog_core::segments::BandPlan::default().mode(freq_hz)),
            mode_source: Default::default(),
            outside: false,
            spotter: "SP1AAA".into(),
            comment: comment.into(),
            sota_ref: sota.map(str::to_owned), info: Default::default(),
            sources: vec![],
        }
    }

    fn cty() -> CtyList {
        CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()
    }

    const NEW: Option<Mark> = Some(Mark::New);
    const UNC: Option<Mark> = Some(Mark::Unconfirmed);

    #[test]
    fn spot_nowego_kraju() {
        let s = DxccState::from_rows(vec![w(230, "20M", "CW", true, false)], false);
        let m = s.spot_marks(Some(&cty()), &spot("JA1ABC", 14_025, "", None));
        assert_eq!(m, SpotMarks { row: NEW, band: NEW, mode: NEW, sota: None });
        assert_eq!(m.strongest(), NEW);
        let m = s.spot_marks(Some(&cty()), &Spot { mode: None, ..spot("JA1ABC", 14_025, "", None) });
        assert_eq!(m, SpotMarks { row: NEW, band: NEW, ..Default::default() });
    }

    #[test]
    fn kraj_zrobiony_niepotwierdzony() {
        let s = DxccState::from_rows(vec![w(JA, "40M", "CW", false, false)], false);
        let m = s.spot_marks(Some(&cty()), &spot("JA1ABC", 14_025, "", None));
        assert_eq!(m, SpotMarks { row: UNC, band: NEW, mode: NEW, sota: None });
    }

    #[test]
    fn nowa_emisja_na_pasmie() {
        let s = DxccState::from_rows(vec![w(JA, "20M", "CW", true, false)], false);
        let m = s.spot_marks(Some(&cty()), &spot("JA1ABC", 14_074, "FT8 -10dB", None));
        assert_eq!(m, SpotMarks { mode: NEW, ..Default::default() });
    }

    #[test]
    fn oznaczenie_po_zapisie_qso() {
        let mut s = DxccState::from_rows(vec![w(230, "20M", "CW", true, false)], false);
        let sp = spot("JA1ABC", 14_025, "", None);
        assert_eq!(s.spot_marks(Some(&cty()), &sp).row, NEW);
        s.add(&w(JA, "20M", "CW", false, false));
        assert_eq!(s.spot_marks(Some(&cty()), &sp), SpotMarks { row: UNC, band: UNC, mode: UNC, sota: None }, "bez czerwonych komórek");
    }

    #[test]
    fn nowy_szczyt_sota() {
        let rows: Vec<WorkedRow> =
            ["160M", "80M", "40M", "20M"].iter().map(|b| w(503, b, "CW", true, false)).collect();
        let s = DxccState::from_rows(rows, false);
        let m = s.spot_marks(Some(&cty()), &spot("OK1ABC/P", 7_025, "OK/KR-001", Some("OK/KR-001")));
        assert_eq!(m, SpotMarks { sota: NEW, ..Default::default() });
    }

    #[test]
    fn brak_listy_krajow() {
        let s = DxccState::from_rows(vec![], false);
        assert_eq!(s.spot_marks(None, &spot("JA1ABC", 14_025, "", None)), SpotMarks::default());
        let m = s.spot_marks(None, &spot("OK1ABC/P", 7_025, "", Some("OK/KR-001")));
        assert_eq!(m, SpotMarks { sota: NEW, ..Default::default() }, "SOTA nie zależy od listy krajów");
    }

    #[test]
    fn spot_bez_emisji_i_bez_sota() {
        let s = DxccState::from_rows(vec![w(JA, "20M", "SSB", true, false)], false);
        let sp = Spot { mode: None, ..spot("JA1ABC", 14_074, "", None) };
        assert_eq!(s.spot_marks(Some(&cty()), &sp), SpotMarks::default());
        assert_eq!(DxccState::default().spot_marks(Some(&cty()), &sp), SpotMarks::default(), "zestawienie niewczytane");
    }
}

/// Pomiar z zadania 3.1 (wersja release) na kopii logu 100 000 QSO:
/// `OXILOG_BENCH_LOG=<kopia> cargo test -p oxilog-app --release pomiar_stanu -- --ignored --nocapture`.
/// Log jest migrowany i przeliczany, więc trzeba podać kopię.
#[cfg(test)]
#[tokio::test]
#[ignore]
async fn pomiar_stanu_100k() {
    let Some(path) = std::env::var_os("OXILOG_BENCH_LOG") else { return };
    let log = oxilog_core::Log::open_sqlite(std::path::Path::new(&path)).await.unwrap();
    let lb = oxilog_core::Logbook::new(log, false);
    let cty = oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap();
    let t = std::time::Instant::now();
    let r = lb.recalc_dxcc(&cty).await.unwrap();
    eprintln!("przeliczenie DXCC: {:?} ({} uzupełnionych, {} bez kraju)", t.elapsed(), r.filled, r.unassigned);
    let t = std::time::Instant::now();
    let rows = lb.worked_summary().await.unwrap();
    let n = rows.len();
    let s = DxccState::from_rows(rows, false);
    let e = t.elapsed();
    eprintln!("zestawienie + stan: {e:?} ({n} wierszy, {} krajów)", s.entity.len());
    assert!(e.as_secs_f64() < 0.5);
}
