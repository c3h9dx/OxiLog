//! Widok listy QSO bez UI: sortowanie, wyszukiwanie, filtry (okno Log) i dobór wierszy Last QSO.
//!
//! Okna trzymają tylko wektory indeksów do wspólnej listy wierszy (design.md D6 zmiany `add-workspace`).

use std::cmp::Ordering;

use oxilog_core::QsoRow;
use uuid::Uuid;

/// Kolumna okna Log (kolejność jak w tabeli).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortColumn {
    #[default]
    Time,
    Call,
    Freq,
    Band,
    Mode,
    RstSent,
    RstRcvd,
    Stx,
    Srx,
    StxText,
    SrxText,
    Grid,
    Name,
    Qth,
    Operator,
    StationCall,
    MyGrid,
    Profile,
}

impl SortColumn {
    fn compare(self, a: &QsoRow, b: &QsoRow) -> Ordering {
        fn opt(a: &Option<String>, b: &Option<String>) -> Ordering {
            a.as_deref().unwrap_or("").cmp(b.as_deref().unwrap_or(""))
        }
        match self {
            SortColumn::Time => a.qso_time.cmp(&b.qso_time),
            SortColumn::Call => a.call.cmp(&b.call),
            SortColumn::Freq => a.freq_hz.cmp(&b.freq_hz),
            SortColumn::Band => opt(&a.band, &b.band),
            SortColumn::Mode => a.mode.cmp(&b.mode),
            SortColumn::RstSent => opt(&a.rst_sent, &b.rst_sent),
            SortColumn::RstRcvd => opt(&a.rst_rcvd, &b.rst_rcvd),
            SortColumn::Stx => a.stx.cmp(&b.stx),
            SortColumn::Srx => a.srx.cmp(&b.srx),
            SortColumn::StxText => opt(&a.stx_string, &b.stx_string),
            SortColumn::SrxText => opt(&a.srx_string, &b.srx_string),
            SortColumn::Grid => opt(&a.grid, &b.grid),
            SortColumn::Name => opt(&a.name, &b.name),
            SortColumn::Qth => opt(&a.qth, &b.qth),
            SortColumn::Operator => opt(&a.operator, &b.operator),
            SortColumn::StationCall => opt(&a.station_call, &b.station_call),
            SortColumn::MyGrid => opt(&a.my_grid, &b.my_grid),
            SortColumn::Profile => opt(&a.profile_name, &b.profile_name),
        }
    }
}

/// Sortowanie listy. Domyślnie według czasu UTC, od najnowszych (log-view).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort {
    pub column: SortColumn,
    pub ascending: bool,
}

impl Default for Sort {
    fn default() -> Self {
        Self { column: SortColumn::Time, ascending: false }
    }
}

impl Sort {
    /// Kliknięcie nagłówka: ta sama kolumna odwraca kierunek, inna sortuje rosnąco.
    pub fn click(&mut self, column: SortColumn) {
        if self.column == column {
            self.ascending = !self.ascending;
        } else {
            *self = Sort { column, ascending: true };
        }
    }
}

/// Wyszukiwanie i filtry okna Log. Wszystkie warunki muszą być spełnione naraz.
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
            && self.band.as_ref().is_none_or(|b| r.band.as_ref() == Some(b))
            && self.mode.as_ref().is_none_or(|m| &r.mode == m)
            && self.profile.is_none_or(|p| r.profile_id == p)
            && self.operator.as_ref().is_none_or(|o| &r.operator == o)
            && from.is_none_or(|f| date >= f)
            && to.is_none_or(|t| date <= t)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn row(call: &str, time: &str, band: &str, mode: &str) -> QsoRow {
        QsoRow {
            id: Uuid::now_v7(),
            qso_time: time.into(),
            call: call.into(),
            freq_hz: Some(14_025_000),
            band: Some(band.into()),
            mode: mode.into(),
            rst_sent: Some("599".into()),
            rst_rcvd: Some("579".into()),
            stx_string: None,
            srx_string: None,
            stx: None,
            srx: None,
            state: None,
            contest_id: None,
            grid: None,
            name: None,
            qth: None,
            operator: None,
            station_call: Some("SP9XYZ".into()),
            my_grid: Some("KN09AB".into()),
            profile_id: None,
            profile_name: None,
            overridden: 0,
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
        sort.click(SortColumn::Call);
        assert!(sort.ascending);
        assert_eq!(calls(&rows, &view(&rows, &Filter::default(), sort)), ["DL1ABC", "DL1ABC", "OK1XYZ", "SP9ABC"]);
        sort.click(SortColumn::Call);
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
        sort.click(SortColumn::Name);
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
        sort.click(SortColumn::Call);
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
