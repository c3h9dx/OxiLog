//! Widok listy QSO bez UI: sortowanie, wyszukiwanie, filtry (okno Log) i dobór wierszy Last QSO.
//!
//! Okna trzymają tylko wektory indeksów do wspólnej listy wierszy (design.md D6 zmiany `add-workspace`).

use std::cmp::Ordering;

use oxilog_core::model::{Confirmation, QslRcvd, SentState, SentView, UploadService};
use oxilog_core::band::band_for_freq;
use oxilog_core::station_fields::STATION_FIELDS;
use oxilog_core::vucc::{self, CATEGORIES};
use oxilog_core::{QsoRow, Value};
use uuid::Uuid;

use crate::awards::{ClosedAward, Key, RefAward, references};

/// Tabela QSO z własnym wyborem kolumn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QsoTable {
    Log,
    Last,
    /// Okno Łączności dyplomu (add-award-contacts-window).
    Award,
}

/// Kolumna tabeli QSO (add-qso-table-columns D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Column {
    #[default]
    Time,
    Call,
    Freq,
    Band,
    Mode,
    RstSent,
    RstRcvd,
    BandRx,
    FreqRx,
    PropMode,
    SatName,
    Power,
    Sfi,
    KIndex,
    AIndex,
    Grid,
    Name,
    Qth,
    VuccGrids,
    State,
    Cnty,
    Dxcc,
    Cont,
    CqZone,
    ItuZone,
    Sota,
    Pota,
    Wwff,
    Iota,
    Comment,
    LotwRcvd,
    EqslRcvd,
    CardRcvd,
    Sent(UploadService),
    Operator,
    /// Pole stacji: pozycja w [`STATION_FIELDS`].
    Station(usize),
    Profile,
    Stx,
    Srx,
    StxText,
    SrxText,
}

/// Grupa kolumn w menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnGroup {
    Qso,
    Contact,
    Confirmations,
    Station,
    /// Ostatnia, żeby w trybie Contest numery i wymiana stały na końcu tabeli.
    Exchange,
}

const BEFORE_STATION: [Column; 37] = [
    Column::Time, Column::Call, Column::Freq, Column::Band, Column::Mode, Column::RstSent, Column::RstRcvd, Column::BandRx,
    Column::FreqRx, Column::PropMode, Column::SatName, Column::Power, Column::Sfi, Column::KIndex, Column::AIndex,
    Column::Grid, Column::Name, Column::Qth, Column::VuccGrids, Column::State, Column::Cnty, Column::Dxcc, Column::Cont,
    Column::CqZone, Column::ItuZone, Column::Sota, Column::Pota, Column::Wwff, Column::Iota, Column::Comment,
    Column::LotwRcvd, Column::EqslRcvd, Column::CardRcvd,
    Column::Sent(UploadService::Lotw), Column::Sent(UploadService::Eqsl), Column::Sent(UploadService::ClubLog),
    Column::Operator,
];
const AFTER_STATION: [Column; 5] = [Column::Profile, Column::Stx, Column::Srx, Column::StxText, Column::SrxText];
const COLUMNS: usize = BEFORE_STATION.len() + STATION_FIELDS.len() + AFTER_STATION.len();

impl Column {
    /// Wszystkie kolumny w kolejności menu i tabeli. Nowe pole stacji trafia tu samo.
    pub const ALL: [Column; COLUMNS] = {
        let mut all = [Column::Time; COLUMNS];
        let mut i = 0;
        while i < COLUMNS {
            all[i] = if i < BEFORE_STATION.len() {
                BEFORE_STATION[i]
            } else if i < BEFORE_STATION.len() + STATION_FIELDS.len() {
                Column::Station(i - BEFORE_STATION.len())
            } else {
                AFTER_STATION[i - BEFORE_STATION.len() - STATION_FIELDS.len()]
            };
            i += 1;
        }
        all
    };

    pub fn group(self) -> ColumnGroup {
        use Column::*;
        match self {
            Time | Call | Freq | Band | Mode | RstSent | RstRcvd | BandRx | FreqRx | PropMode | SatName | Power | Sfi | KIndex | AIndex => {
                ColumnGroup::Qso
            }
            Grid | Name | Qth | VuccGrids | State | Cnty | Dxcc | Cont | CqZone | ItuZone | Sota | Pota | Wwff | Iota | Comment => {
                ColumnGroup::Contact
            }
            LotwRcvd | EqslRcvd | CardRcvd | Sent(_) => ColumnGroup::Confirmations,
            Operator | Station(_) | Profile => ColumnGroup::Station,
            Stx | Srx | StxText | SrxText => ColumnGroup::Exchange,
        }
    }

    /// Nazwa w pliku ustawień: kolumna widoku `qso_effective`, a dla potwierdzeń i wysłań
    /// kolumna z datą.
    pub fn name(self) -> &'static str {
        match self {
            Column::Time => "qso_time",
            Column::Call => "call",
            Column::Freq => "freq_hz",
            Column::Band => "band",
            Column::Mode => "mode",
            Column::RstSent => "rst_sent",
            Column::RstRcvd => "rst_rcvd",
            Column::BandRx => "band_rx",
            Column::FreqRx => "freq_rx",
            Column::PropMode => "prop_mode",
            Column::SatName => "sat_name",
            Column::Power => "tx_pwr",
            Column::Sfi => "sfi",
            Column::KIndex => "k_index",
            Column::AIndex => "a_index",
            Column::Grid => "grid",
            Column::Name => "name",
            Column::Qth => "qth",
            Column::VuccGrids => "vucc_grids",
            Column::State => "state",
            Column::Cnty => "cnty",
            Column::Dxcc => "dxcc",
            Column::Cont => "cont",
            Column::CqZone => "cqz",
            Column::ItuZone => "ituz",
            Column::Sota => "sota_ref",
            Column::Pota => "pota_ref",
            Column::Wwff => "wwff_ref",
            Column::Iota => "iota",
            Column::Comment => "comment",
            Column::LotwRcvd => "lotw_qslrdate",
            Column::EqslRcvd => "eqsl_qslrdate",
            Column::CardRcvd => "qslrdate",
            Column::Sent(service) => service.columns().1,
            Column::Operator => "operator",
            Column::Station(i) => STATION_FIELDS[i].column,
            Column::Profile => "profile_name",
            Column::Stx => "stx",
            Column::Srx => "srx",
            Column::StxText => "stx_string",
            Column::SrxText => "srx_string",
        }
    }

    fn compare(self, a: &QsoRow, b: &QsoRow) -> Ordering {
        fn opt(a: &Option<String>, b: &Option<String>) -> Ordering {
            a.as_deref().unwrap_or("").cmp(b.as_deref().unwrap_or(""))
        }
        /// Bez potwierdzenia, potwierdzone bez daty, potem według dat.
        fn rcvd(a: &Confirmation, b: &Confirmation) -> Ordering {
            (a.received(), &a.date).cmp(&(b.received(), &b.date))
        }
        /// Karta: puste, potem zamówione, a na końcu otrzymane (add-clublog-oqrs D5).
        fn card(a: &Confirmation, b: &Confirmation) -> Ordering {
            let ordered = |c: &Confirmation| c.rcvd == QslRcvd::Requested;
            a.received().cmp(&b.received()).then_with(|| ordered(a).cmp(&ordered(b))).then_with(|| rcvd(a, b))
        }
        /// Najpierw QSO niewysłane, według stanu, potem wysłane według dat.
        fn sent(service: UploadService, a: &SentState, b: &SentState) -> Ordering {
            let key = |s: &SentState| match s.view(service) {
                SentView::Pending => 0,
                SentView::Excluded => 1,
                SentView::Modified => 2,
                SentView::Sent => 3,
            };
            key(a).cmp(&key(b)).then_with(|| a.date.cmp(&b.date))
        }
        fn station(a: Option<&Value>, b: Option<&Value>) -> Ordering {
            match (a, b) {
                (Some(Value::Integer(a)), Some(Value::Integer(b))) => a.cmp(b),
                (Some(Value::Text(a)), Some(Value::Text(b))) => a.cmp(b),
                // Pole ma jeden typ, więc zostaje tylko brak wartości.
                (a, b) => a.is_some().cmp(&b.is_some()),
            }
        }
        match self {
            Column::Time => a.qso_time.cmp(&b.qso_time),
            Column::Call => a.call.cmp(&b.call),
            Column::Freq => a.freq_hz.cmp(&b.freq_hz),
            Column::Band => opt(&a.band, &b.band),
            Column::Mode => a.mode.cmp(&b.mode),
            Column::RstSent => opt(&a.rst_sent, &b.rst_sent),
            Column::RstRcvd => opt(&a.rst_rcvd, &b.rst_rcvd),
            Column::BandRx => opt(&a.prop.band_rx, &b.prop.band_rx),
            Column::FreqRx => a.prop.freq_rx.cmp(&b.prop.freq_rx),
            Column::PropMode => opt(&a.prop.prop_mode, &b.prop.prop_mode),
            Column::SatName => opt(&a.prop.sat_name, &b.prop.sat_name),
            Column::Power => {
                let power = |r: &QsoRow| r.tx_pwr.unwrap_or(f64::NEG_INFINITY);
                power(a).total_cmp(&power(b))
            }
            Column::Sfi => a.solar.sfi.cmp(&b.solar.sfi),
            Column::KIndex => a.solar.k_index.cmp(&b.solar.k_index),
            Column::AIndex => a.solar.a_index.cmp(&b.solar.a_index),
            Column::Grid => opt(&a.grid, &b.grid),
            Column::Name => opt(&a.name, &b.name),
            Column::Qth => opt(&a.qth, &b.qth),
            Column::VuccGrids => opt(&a.prop.vucc_grids, &b.prop.vucc_grids),
            Column::State => opt(&a.state, &b.state),
            Column::Cnty => opt(&a.cnty, &b.cnty),
            Column::Dxcc => a.dxcc.dxcc.cmp(&b.dxcc.dxcc),
            Column::Cont => opt(&a.dxcc.cont, &b.dxcc.cont),
            Column::CqZone => a.dxcc.cqz.cmp(&b.dxcc.cqz),
            Column::ItuZone => a.dxcc.ituz.cmp(&b.dxcc.ituz),
            Column::Sota => opt(&a.refs.sota_ref, &b.refs.sota_ref),
            Column::Pota => opt(&a.refs.pota_ref, &b.refs.pota_ref),
            Column::Wwff => opt(&a.refs.wwff_ref, &b.refs.wwff_ref),
            Column::Iota => opt(&a.refs.iota, &b.refs.iota),
            Column::Comment => opt(&a.comment, &b.comment),
            Column::LotwRcvd => rcvd(&a.qsl.lotw, &b.qsl.lotw),
            Column::EqslRcvd => rcvd(&a.qsl.eqsl, &b.qsl.eqsl),
            Column::CardRcvd => card(&a.qsl.card, &b.qsl.card),
            Column::Sent(service) => sent(service, a.upload.get(service), b.upload.get(service)),
            Column::Operator => opt(&a.operator, &b.operator),
            Column::Station(i) => {
                let column = STATION_FIELDS[i].column;
                station(a.station.get(column), b.station.get(column))
            }
            Column::Profile => opt(&a.profile_name, &b.profile_name),
            Column::Stx => a.stx.cmp(&b.stx),
            Column::Srx => a.srx.cmp(&b.srx),
            Column::StxText => opt(&a.stx_string, &b.stx_string),
            Column::SrxText => opt(&a.srx_string, &b.srx_string),
        }
    }
}

/// Sortowanie listy. Domyślnie według czasu UTC, od najnowszych (log-view).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort {
    pub column: Column,
    pub ascending: bool,
}

impl Default for Sort {
    fn default() -> Self {
        Self { column: Column::Time, ascending: false }
    }
}

impl Sort {
    /// Kliknięcie nagłówka: ta sama kolumna odwraca kierunek, inna sortuje rosnąco.
    pub fn click(&mut self, column: Column) {
        if self.column == column {
            self.ascending = !self.ascending;
        } else {
            *self = Sort { column, ascending: true };
        }
    }
}

/// Podmiot dyplomu, do którego liczą się QSO (add-award-contacts-window D1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Subject {
    Closed(ClosedAward, Key),
    Ref(RefAward, String),
    /// Lokator w kategoriach pasm albo w Satellite.
    Vucc { square: String, satellite: bool },
}

impl Subject {
    /// Reguły te same co w liczeniu dyplomów (D2).
    fn matches(&self, r: &QsoRow) -> bool {
        match self {
            Subject::Closed(award, key) => {
                award.key(r.dxcc.dxcc, r.dxcc.cqz, r.dxcc.cont.as_deref(), r.state.as_deref()) == Some(*key)
            }
            Subject::Ref(award, reference) => references(award.field(&r.refs)).any(|found| found == *reference),
            Subject::Vucc { square, satellite } => {
                let contact = vucc::Contact {
                    time: &r.qso_time,
                    band: r.band.as_deref(),
                    freq_hz: r.freq_hz,
                    prop_mode: r.prop.prop_mode.as_deref(),
                    band_rx: r.prop.band_rx.as_deref(),
                    freq_rx: r.prop.freq_rx,
                };
                vucc::category(contact).is_some_and(|c| CATEGORIES[c].band.is_none() == *satellite)
                    && vucc::squares(r.prop.vucc_grids.as_deref(), r.grid.as_deref()).contains(square)
            }
        }
    }
}

/// Pasmo QSO, a gdy go nie zapisano, pasmo z częstotliwości, jak w dyplomach (D3).
fn band(r: &QsoRow) -> Option<&str> {
    r.band.as_deref().map(str::trim).filter(|b| !b.is_empty()).or_else(|| r.freq_hz.and_then(band_for_freq))
}

/// Efektywny znak stacji QSO.
pub fn station_call(r: &QsoRow) -> Option<&str> {
    r.station.text("station_call")
}

/// Pasma występujące w logu, do listy filtra.
pub fn bands(rows: &[QsoRow]) -> Vec<String> {
    let set: std::collections::BTreeSet<String> = distinct(rows, band).iter().map(|b| b.to_uppercase()).collect();
    set.into_iter().collect()
}

/// Wyszukiwanie i filtry okien Log i Łączności dyplomu. Wszystkie warunki muszą być spełnione naraz.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filter {
    /// Fragment znaku korespondenta, bez względu na wielkość liter.
    pub search: String,
    pub band: Option<String>,
    pub mode: Option<String>,
    /// `Some(None)` to QSO bez Profilu QSO.
    pub profile: Option<Option<Uuid>>,
    /// `Some(None)` to QSO bez operatora.
    pub operator: Option<Option<String>>,
    /// Data UTC od (włącznie), `RRRR-MM-DD`; pusty tekst = bez ograniczenia.
    pub date_from: String,
    /// Data UTC do (włącznie), `RRRR-MM-DD`; pusty tekst = bez ograniczenia.
    pub date_to: String,
    /// Podmiot dyplomu; w oknie Log zawsze `None`.
    pub subject: Option<Subject>,
    /// Efektywny znak stacji; w oknie Log zawsze `None` (add-awards-station-call-filter D6).
    pub station_call: Option<String>,
}

impl Filter {
    pub fn is_empty(&self) -> bool {
        *self == Filter::default()
    }

    pub fn clear(&mut self) {
        *self = Filter::default();
    }

    fn matches(&self, r: &QsoRow, search: &str, from: Option<&str>, to: Option<&str>) -> bool {
        let date = r.qso_time.get(..10).unwrap_or(&r.qso_time);
        (search.is_empty() || r.call.contains(search))
            && self.band.as_ref().is_none_or(|b| band(r).is_some_and(|found| found.eq_ignore_ascii_case(b)))
            && self.mode.as_ref().is_none_or(|m| &r.mode == m)
            && self.profile.is_none_or(|p| r.profile_id == p)
            && self.operator.as_ref().is_none_or(|o| &r.operator == o)
            && from.is_none_or(|f| date >= f)
            && to.is_none_or(|t| date <= t)
            && self.station_call.as_deref().is_none_or(|c| station_call(r) == Some(c))
            && self.subject.as_ref().is_none_or(|s| s.matches(r))
    }
}

/// Czy tekst wygląda na datę `RRRR-MM-DD` (filtry dat ignorują niedokończony wpis).
pub fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// Indeksy wierszy spełniających filtr, w kolejności sortowania.
pub fn view(rows: &[QsoRow], filter: &Filter, sort: Sort) -> Vec<usize> {
    // Znaki w logu są zapisane wielkimi literami, więc wystarczy podnieść wyszukiwany tekst.
    let search = filter.search.trim().to_uppercase();
    let from = Some(filter.date_from.trim()).filter(|d| is_date(d));
    let to = Some(filter.date_to.trim()).filter(|d| is_date(d));
    let mut idx: Vec<usize> =
        (0..rows.len()).filter(|&i| filter.matches(&rows[i], &search, from, to)).collect();
    idx.sort_unstable_by(|&a, &b| {
        let ord = sort.column.compare(&rows[a], &rows[b]).then(a.cmp(&b));
        if sort.ascending { ord } else { ord.reverse() }
    });
    idx
}

/// Wiersze Last QSO: QSO z dokładnie tym znakiem (bez względu na wielkość liter), od najnowszych.
pub fn last_qso(rows: &[QsoRow], call: &str) -> Vec<usize> {
    let call = call.trim().to_uppercase();
    if call.is_empty() {
        return Vec::new();
    }
    let mut idx: Vec<usize> = (0..rows.len()).filter(|&i| rows[i].call == call).collect();
    idx.sort_unstable_by(|&a, &b| rows[b].qso_time.cmp(&rows[a].qso_time).then(b.cmp(&a)));
    idx
}

/// Wartości występujące w logu, do list filtrów (posortowane, bez powtórzeń).
pub fn distinct<'a>(rows: &'a [QsoRow], f: impl Fn(&'a QsoRow) -> Option<&'a str>) -> Vec<String> {
    let set: std::collections::BTreeSet<&str> = rows.iter().filter_map(f).collect();
    set.into_iter().map(str::to_owned).collect()
}

/// Wiersz z samymi polami wymaganymi, do testów.
#[cfg(test)]
pub(crate) fn test_row(call: &str, time: &str, mode: &str) -> QsoRow {
    QsoRow {
        id: Uuid::now_v7(),
        qso_time: time.into(),
        call: call.into(),
        freq_hz: None,
        band: None,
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
        refs: Default::default(),
        dxcc: Default::default(),
        qsl: Default::default(),
        upload: Default::default(),
        operator: None,
        profile_id: None,
        profile_name: None,
        station: Default::default(),
        overridden: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(call: &str, time: &str, band: &str, mode: &str) -> QsoRow {
        QsoRow {
            freq_hz: Some(14_025_000),
            band: Some(band.into()),
            rst_sent: Some("599".into()),
            rst_rcvd: Some("579".into()),
            ..test_row(call, time, mode)
        }
    }

    fn calls(rows: &[QsoRow], idx: &[usize]) -> Vec<String> {
        idx.iter().map(|&i| rows[i].call.clone()).collect()
    }

    fn sample() -> Vec<QsoRow> {
        vec![
            row("SP9ABC", "2026-01-01T10:00:00Z", "20M", "CW"),
            row("OK1XYZ", "2026-01-02T10:00:00Z", "40M", "SSB"),
            row("DL1ABC", "2026-01-03T10:00:00Z", "20M", "SSB"),
            row("DL1ABC", "2026-01-04T10:00:00Z", "40M", "CW"),
        ]
    }

    #[test]
    fn domyslnie_od_najnowszych() {
        let rows = sample();
        let v = view(&rows, &Filter::default(), Sort::default());
        assert_eq!(v, vec![3, 2, 1, 0]);
    }

    #[test]
    fn sortowanie_wedlug_znaku() {
        let rows = sample();
        let mut sort = Sort::default();
        sort.click(Column::Call);
        assert!(sort.ascending);
        assert_eq!(calls(&rows, &view(&rows, &Filter::default(), sort)), ["DL1ABC", "DL1ABC", "OK1XYZ", "SP9ABC"]);
        sort.click(Column::Call);
        assert!(!sort.ascending, "ponowne kliknięcie odwraca kierunek");
        assert_eq!(calls(&rows, &view(&rows, &Filter::default(), sort)), ["SP9ABC", "OK1XYZ", "DL1ABC", "DL1ABC"]);
    }

    /// Scenariusz „Imię i QTH w tabeli” (log-view, add-callbook-lookup): sortowanie po imieniu.
    #[test]
    fn sortowanie_wedlug_imienia() {
        let mut rows = sample();
        for (r, name) in rows.iter_mut().zip([Some("Zenon"), None, Some("Hans"), Some("Anna")]) {
            r.name = name.map(str::to_owned);
        }
        let mut sort = Sort::default();
        sort.click(Column::Name);
        let names: Vec<_> = view(&rows, &Filter::default(), sort).iter().map(|&i| rows[i].name.clone()).collect();
        assert_eq!(names.iter().flatten().collect::<Vec<_>>(), ["Anna", "Hans", "Zenon"]);
        assert_eq!(names.len(), 4, "QSO bez imienia zostaje na liście");
    }

    #[test]
    fn wyszukanie_fragmentu_znaku() {
        let rows = sample();
        let f = Filter { search: "abc".into(), ..Filter::default() };
        let mut found = calls(&rows, &view(&rows, &f, Sort::default()));
        found.sort();
        assert_eq!(found, ["DL1ABC", "DL1ABC", "SP9ABC"]);
    }

    #[test]
    fn filtr_pasma_i_emisji() {
        let rows = sample();
        let f = Filter { band: Some("20M".into()), mode: Some("CW".into()), ..Filter::default() };
        assert_eq!(view(&rows, &f, Sort::default()), vec![0]);
    }

    #[test]
    fn filtr_profilu_operatora_i_dat() {
        let mut rows = sample();
        let p = Uuid::now_v7();
        rows[1].profile_id = Some(p);
        rows[2].operator = Some("SP9ABC".into());
        let by_profile = Filter { profile: Some(Some(p)), ..Filter::default() };
        assert_eq!(view(&rows, &by_profile, Sort::default()), vec![1]);
        let no_profile = Filter { profile: Some(None), ..Filter::default() };
        assert_eq!(view(&rows, &no_profile, Sort::default()), vec![3, 2, 0]);
        let by_operator = Filter { operator: Some(Some("SP9ABC".into())), ..Filter::default() };
        assert_eq!(view(&rows, &by_operator, Sort::default()), vec![2]);
        let dates = Filter { date_from: "2026-01-02".into(), date_to: "2026-01-03".into(), ..Filter::default() };
        assert_eq!(view(&rows, &dates, Sort::default()), vec![2, 1]);
        let unfinished = Filter { date_from: "2026-01".into(), ..Filter::default() };
        assert_eq!(view(&rows, &unfinished, Sort::default()).len(), 4, "niedokończona data nie filtruje");
    }

    #[test]
    fn wyczyszczenie_filtrow() {
        let rows = sample();
        let mut f = Filter { search: "abc".into(), band: Some("20M".into()), mode: Some("SSB".into()), ..Filter::default() };
        assert_eq!(view(&rows, &f, Sort::default()).len(), 1);
        f.clear();
        assert!(f.is_empty());
        assert_eq!(view(&rows, &f, Sort::default()).len(), rows.len());
    }

    #[test]
    fn wczesniejsze_lacznosci_ze_stacja() {
        let rows = sample();
        assert_eq!(last_qso(&rows, "dl1abc"), vec![3, 2], "dokładny znak, od najnowszych");
        assert!(last_qso(&rows, "DL1AB").is_empty(), "fragment znaku nie wystarcza");
        assert!(last_qso(&rows, "  ").is_empty(), "pusty znak: pusta lista");
    }

    #[test]
    fn wartosci_do_filtrow() {
        let rows = sample();
        assert_eq!(distinct(&rows, |r| r.band.as_deref()), ["20M", "40M"]);
        assert_eq!(distinct(&rows, |r| Some(r.mode.as_str())), ["CW", "SSB"]);
    }

    /// add-qso-table-columns 2.1: 58 kolumn, niepowtarzalne nazwy, wszystkie pola stacji,
    /// grupy po kolei.
    #[test]
    fn lista_kolumn() {
        let names: std::collections::BTreeSet<_> = Column::ALL.iter().map(|c| c.name()).collect();
        assert_eq!((Column::ALL.len(), names.len()), (58, 58));
        assert!(STATION_FIELDS.iter().all(|f| names.contains(f.column)));
        let mut groups: Vec<_> = Column::ALL.iter().map(|c| c.group()).collect();
        groups.dedup();
        use ColumnGroup::*;
        assert_eq!(groups, [Qso, Contact, Confirmations, Station, Exchange]);
        let sizes = groups.iter().map(|g| Column::ALL.iter().filter(|c| c.group() == *g).count()).collect::<Vec<_>>();
        assert_eq!(sizes, [15, 15, 6, 18, 4]);
    }

    fn found(rows: &[QsoRow], subject: Subject, band: Option<&str>) -> Vec<String> {
        let filter = Filter { subject: Some(subject), band: band.map(str::to_owned), ..Filter::default() };
        let mut calls = calls(rows, &view(rows, &filter, Sort::default()));
        calls.sort();
        calls
    }

    /// „QSO bez zapisanego pasma”: filtr i lista pasm, także w oknie Log.
    #[test]
    fn pasmo_z_czestotliwosci() {
        let mut rows = sample();
        rows[0].band = None;
        rows[1].band = Some("40m".into());
        rows[2].band = None;
        rows[2].freq_hz = None;
        let on = |b: &str| view(&rows, &Filter { band: Some(b.into()), ..Filter::default() }, Sort::default());
        assert_eq!((on("20M"), on("40M")), (vec![0], vec![3, 1]));
        assert_eq!(bands(&rows), ["20M", "40M"]);
        rows[0].dxcc.dxcc = Some(246);
        assert_eq!(found(&rows, Subject::Closed(ClosedAward::Dxcc, Key::Num(246)), Some("20M")), ["SP9ABC"]);
    }

    /// „Wszystkie łączności z krajem” i „Kraj na paśmie”.
    #[test]
    fn lacznosci_z_krajem() {
        let t = "2026-01-01T10:00:00Z";
        let mut rows = vec![row("1A0C", t, "20M", "CW"), row("1A0D", t, "20M", "FT8"), row("1A0P", t, "40M", "SSB"), row("DL1ABC", t, "20M", "CW")];
        for r in &mut rows[..3] {
            r.dxcc.dxcc = Some(246);
        }
        rows[3].dxcc.dxcc = Some(230);
        let subject = || Subject::Closed(ClosedAward::Dxcc, Key::Num(246));
        assert_eq!(found(&rows, subject(), None), ["1A0C", "1A0D", "1A0P"]);
        assert_eq!(found(&rows, subject(), Some("20M")), ["1A0C", "1A0D"]);
    }

    /// „Dystrykt Kolumbii w WAS” i „Kilka parków w jednym QSO”.
    #[test]
    fn stan_i_referencja() {
        let t = "2026-01-01T10:00:00Z";
        let mut rows = vec![row("W3DC", t, "20M", "CW"), row("VE1MD", t, "20M", "CW"), row("SP1P", t, "20M", "CW")];
        (rows[0].dxcc.dxcc, rows[0].state) = (Some(291), Some("dc".into()));
        (rows[1].dxcc.dxcc, rows[1].state) = (Some(1), Some("MD".into()));
        rows[2].refs.pota_ref = Some("sp-0001, SP-0002".into());
        assert_eq!(found(&rows, Subject::Closed(ClosedAward::Was, Key::Code("MD")), None), ["W3DC"]);
        for park in ["SP-0001", "SP-0002"] {
            assert_eq!(found(&rows, Subject::Ref(RefAward::Pota, park.into()), None), ["SP1P"]);
        }
        assert!(found(&rows, Subject::Ref(RefAward::Pota, "SP-000".into()), None).is_empty(), "fragment referencji");
        assert!(found(&rows, Subject::Ref(RefAward::Wwff, "SP-0001".into()), None).is_empty(), "inny dyplom");
    }

    /// „Lokator na 2M”, „Lokator przez satelitę” i „Lokator graniczny”.
    #[test]
    fn lacznosci_z_lokatorem() {
        let t = "2026-01-01T10:00:00Z";
        let mut rows: Vec<_> = [("A", "2M"), ("B", "70CM"), ("SAT", "2M"), ("RPT", "2M"), ("LINE", "2M")].map(|(c, b)| row(c, t, b, "SSB")).into();
        for r in &mut rows[..4] {
            r.grid = Some("jo90AB".into());
        }
        rows[2].prop.prop_mode = Some("SAT".into());
        rows[3].prop.prop_mode = Some("RPT".into());
        rows[4].prop.vucc_grids = Some("JO90,JO91".into());
        let vucc = |square: &str, satellite| Subject::Vucc { square: square.into(), satellite };
        assert_eq!(found(&rows, vucc("JO90", false), Some("2M")), ["A", "LINE"]);
        assert_eq!(found(&rows, vucc("JO90", false), None), ["A", "B", "LINE"]);
        assert_eq!(found(&rows, vucc("JO90", true), None), ["SAT"]);
        assert_eq!(found(&rows, vucc("JO91", false), Some("2M")), ["LINE"]);
    }

    /// Lista jest niepusta dokładnie tam, gdzie dyplom pokazuje podmiot jako zrobiony, a liczba
    /// QSO referencji się zgadza (D2), także dla wybranego własnego znaku.
    #[test]
    fn lista_zgodna_z_dyplomami() {
        use crate::awards::{AwardsState, CONTINENTS, Group, STATES};
        use oxilog_core::model::{ContactedRefs, DxccFields, WorkedRow};
        use oxilog_core::vucc::{VuccRow, VuccState};
        let bands = ["20M", "2M", "70CM", "13CM"];
        let texts = |i: usize, v: &[&str]| v.get(i % (v.len() + 1)).map(|s| (*s).to_owned());
        let rows: Vec<QsoRow> = (0..400)
            .map(|i| {
                let mut r = test_row("DL1ABC", if i % 11 == 0 { "1982-05-01T10:00:00Z" } else { "2026-05-01T10:00:00Z" }, ["CW", "FT8", "SSB", "XXX"][i % 4]);
                r.band = texts(i, &bands);
                r.freq_hz = (i % 3 == 0).then_some(145_000_000);
                r.dxcc = DxccFields { dxcc: [Some(291), Some(6), Some(1), None][i / 2 % 4], cont: texts(i, &["EU", "na", "AN"]), cqz: [Some(14), Some(41), None][i % 3], ituz: None };
                r.state = texts(i / 3, &["dc", "MD", " tx ", "ON"]);
                r.refs = ContactedRefs { sota_ref: texts(i, &["SP/BZ-001"]), pota_ref: texts(i / 5, &["SP-0001,sp-0002", ","]), ..Default::default() };
                r.grid = texts(i / 7, &["JO90AB", "jo91", "JO"]);
                r.prop.prop_mode = texts(i / 2, &["SAT", "RPT", "ES"]);
                r.prop.band_rx = texts(i / 9, &["2M", "70CM"]);
                r.prop.vucc_grids = (i % 13 == 0).then(|| "JO90,JO91".into());
                if let Some(call) = texts(i / 4, &["SP8ABC", "SP8ABC/P"]) {
                    r.station = std::sync::Arc::new(oxilog_core::StationValues::new().with("station_call", call.as_str()).unwrap());
                }
                r
            })
            .collect();
        for call in [None, Some("SP8ABC"), Some("SP8ABC/P")] {
            let own = || rows.iter().filter(|r| call.is_none() || station_call(r) == call);
            let worked: Vec<WorkedRow> = own()
                .map(|r| WorkedRow {
                    dxcc: r.dxcc.dxcc,
                    band: r.band.clone().or_else(|| r.freq_hz.and_then(band_for_freq).map(str::to_owned)),
                    mode: r.mode.clone(),
                    cqz: r.dxcc.cqz,
                    cont: r.dxcc.cont.clone(),
                    state: r.state.clone(),
                    refs: r.refs.clone(),
                    qsos: 1,
                    ..Default::default()
                })
                .collect();
            let state = AwardsState::from_rows(&worked);
            let count = |subject: Subject, band: Option<&str>| {
                let filter = Filter { subject: Some(subject), band: band.map(str::to_owned), station_call: call.map(str::to_owned), ..Filter::default() };
                view(&rows, &filter, Sort::default()).len()
            };
            let mut checked = 0;
            for award in ClosedAward::ALL {
                let keys: Vec<Key> = match award {
                    ClosedAward::Dxcc => [291, 6, 1, 2].map(Key::Num).into(),
                    ClosedAward::Waz => (1..=41).map(Key::Num).collect(),
                    ClosedAward::Wac => CONTINENTS.iter().map(|(c, _)| Key::Code(c)).collect(),
                    ClosedAward::Was => STATES.iter().map(|(c, _)| Key::Code(c)).collect(),
                };
                for key in keys {
                    assert_eq!(count(Subject::Closed(award, key), None) > 0, state.closed(award).worked(key), "{award:?} {key:?}");
                    for band in bands {
                        let shown = state.closed(award).cell(key, band, Group::Mix).is_some();
                        assert_eq!(count(Subject::Closed(award, key), Some(band)) > 0, shown, "{award:?} {key:?} {band}");
                        checked += usize::from(shown);
                    }
                }
            }
            for award in RefAward::ALL {
                for (reference, entry) in state.refs(award).entries() {
                    assert_eq!(count(Subject::Ref(award, reference.clone()), None), entry.qsos as usize, "{reference}");
                    checked += 1;
                }
            }
            let vucc: Vec<VuccRow> = own()
                .map(|r| VuccRow {
                    qso_time: r.qso_time.clone(),
                    band: r.band.clone(),
                    freq_hz: r.freq_hz,
                    prop_mode: r.prop.prop_mode.clone(),
                    band_rx: r.prop.band_rx.clone(),
                    grid: r.grid.clone(),
                    vucc_grids: r.prop.vucc_grids.clone(),
                    ..Default::default()
                })
                .collect();
            let vucc = VuccState::from_rows(&vucc);
            for (i, category) in CATEGORIES.iter().enumerate() {
                for square in ["JO90", "JO91", "JO92"] {
                    let subject = Subject::Vucc { square: square.into(), satellite: category.band.is_none() };
                    let shown = vucc.squares(i).contains_key(square);
                    assert_eq!(count(subject, category.band) > 0, shown, "{} {square}", category.name);
                    checked += usize::from(shown);
                }
            }
            assert!(checked > 25, "za mało zrobionych podmiotów w danych {call:?}: {checked}");
        }
    }

    fn sorted(rows: &[QsoRow], column: Column) -> Vec<String> {
        calls(rows, &view(rows, &Filter::default(), Sort { column, ascending: true }))
    }

    /// add-qso-table-columns: „Sortowanie według mocy”; liczby pól stacji też nie jak tekst.
    #[test]
    fn sortowanie_liczb() {
        let mut rows = sample();
        for (row, (power, zone)) in rows.iter_mut().zip([(Some(5.0), Some(5)), (Some(100.0), Some(15)), (Some(20.0), None), (None, Some(28))]) {
            row.tx_pwr = power;
            row.call = power.map_or("brak".into(), |p| p.to_string());
            if let Some(zone) = zone {
                row.station = std::sync::Arc::new(oxilog_core::StationValues::new().with("my_cq_zone", zone as i64).unwrap());
            }
        }
        assert_eq!(sorted(&rows, Column::Power), ["brak", "5", "20", "100"]);
        let zone = Column::ALL.into_iter().find(|c| c.name() == "my_cq_zone").unwrap();
        assert_eq!(sorted(&rows, zone), ["20", "5", "100", "brak"]);
    }

    #[test]
    fn sortowanie_wedlug_dat_potwierdzen() {
        let mut rows = sample();
        let confirmed = |date: Option<&str>| Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: date.map(str::to_owned) };
        for (row, call) in rows.iter_mut().zip(["A", "B", "C", "D"]) {
            row.call = call.into();
        }
        rows[0].qsl.lotw = confirmed(Some("20260503"));
        rows[1].qsl.lotw = confirmed(Some("20251231"));
        rows[2].qsl.lotw = confirmed(None);
        assert_eq!(sorted(&rows, Column::LotwRcvd), ["D", "C", "B", "A"]);
        rows[0].qsl.card = confirmed(Some("20260503"));
        rows[1].qsl.card.rcvd = QslRcvd::Requested;
        rows[2].qsl.card = confirmed(None);
        assert_eq!(sorted(&rows, Column::CardRcvd), ["D", "B", "C", "A"]);
        let sent = |code, date: Option<&str>| SentState { code: Some(code), date: date.map(str::to_owned) };
        rows[0].upload.clublog = sent('Y', Some("20260503"));
        rows[1].upload.clublog = sent('Y', Some("20251231"));
        rows[2].upload.clublog = sent('M', Some("20270101"));
        assert_eq!(sorted(&rows, Column::Sent(UploadService::ClubLog)), ["D", "C", "B", "A"]);
    }

    /// add-qso-table-columns 5.1: sortowanie według każdej kolumny i wyszukiwanie na logu
    /// z `crates/core/examples/generate.rs`. Uruchomienie:
    /// `OXILOG_LOG=plik.oxilog cargo test -p oxilog-app --config 'profile.dev.package.oxilog-app.opt-level=3'
    /// pomiar_kolumn -- --ignored --nocapture`.
    #[tokio::test]
    #[ignore]
    async fn pomiar_kolumn_na_logu() {
        let path = std::path::PathBuf::from(std::env::var("OXILOG_LOG").expect("OXILOG_LOG"));
        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let rows = book.qso_rows().await.unwrap();
        book.close().await;
        let timed = |filter: &Filter, column| {
            let started = std::time::Instant::now();
            let found = view(&rows, filter, Sort { column, ascending: true }).len();
            (started.elapsed(), found)
        };
        let all = Column::ALL.map(|c| (timed(&Filter::default(), c).0, c));
        let (slowest, column) = all.into_iter().max_by_key(|(t, _)| *t).unwrap();
        let (search, found) = timed(&Filter { search: "abc".into(), ..Filter::default() }, column);
        println!("{} wierszy; najwolniejsze sortowanie: {column:?} {slowest:?}; wyszukiwanie ({found}): {search:?}", rows.len());
        assert!(slowest.max(search).as_secs_f64() < 0.5);
    }

    /// Wymaganie „Wydajność listy”: sortowanie i filtr na 100 000 wierszy poniżej 0,5 s (release).
    /// Uruchomienie: `cargo test --release -p oxilog-app wydajnosc`.
    #[test]
    fn wydajnosc_100_tysiecy_wierszy() {
        let bands = ["20M", "40M", "80M", "15M"];
        let modes = ["CW", "SSB", "FT8"];
        let rows: Vec<QsoRow> = (0..100_000)
            .map(|i| {
                let t = format!("2026-{:02}-{:02}T{:02}:{:02}:00Z", 1 + i % 12, 1 + i % 28, i % 24, i % 60);
                row(&format!("DL{}{}", i % 10, ["ABC", "XYZ", "QRP", "DEF"][i % 4]), &t, bands[i % 4], modes[i % 3])
            })
            .collect();
        let started = std::time::Instant::now();
        let mut sort = Sort::default();
        sort.click(Column::Call);
        let sorted = view(&rows, &Filter::default(), sort);
        let filtered = view(&rows, &Filter { search: "abc".into(), band: Some("20M".into()), ..Filter::default() }, sort);
        let elapsed = started.elapsed();
        assert_eq!(sorted.len(), 100_000);
        assert!(!filtered.is_empty());
        println!("sortowanie i filtr na 100 000 wierszy: {} ms", elapsed.as_millis());
        if !cfg!(debug_assertions) {
            assert!(elapsed.as_secs_f64() < 0.5, "{elapsed:?}");
        }
    }
}
