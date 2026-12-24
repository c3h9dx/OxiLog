//! VUCC (add-vucc-award): lokatory, kategorie, kwalifikacja QSO i zliczanie.
//!
//! Liczy się lokator z QSO (design D1), a potwierdza go LoTW albo karta QSL. Zliczanie jest
//! czystą funkcją na lekkich wierszach [`VuccRow`], więc testy nie potrzebują bazy.

use std::collections::{BTreeMap, BTreeSet};

use uuid::Uuid;

use crate::band::band_for_freq;
use crate::logbook::is_maidenhead;
use crate::model::Qso;

/// Pierwszy dzień łączności uznawanych w VUCC.
const START: &str = "1983-01-01";

// ---- Lokatory (design D4) ---------------------------------------------------------------------

/// Pole VUCC: pierwsze cztery znaki poprawnego lokatora, wielkimi literami. Lokator dwuznakowy
/// i niepoprawny nie wskazują pola.
pub fn square(grid: &str) -> Option<String> {
    let g = grid.trim().to_uppercase();
    (g.len() >= 4 && is_maidenhead(&g)).then(|| g[..4].to_owned())
}

/// Położenie pola w siatce 180 × 180: kolumna (długość, co 2°) i wiersz (szerokość, co 1°).
fn position(square: &str) -> (i32, i32) {
    let b = square.as_bytes();
    let axis = |letter: u8, digit: u8| i32::from(letter - b'A') * 10 + i32::from(digit - b'0');
    (axis(b[0], b[2]), axis(b[1], b[3]))
}

/// Czy pola stykają się tak, jak pozwala granica: dwa wspólną krawędzią albo cztery wspólnym
/// narożnikiem. Kolumny zawijają się na południku 180°.
fn adjacent(squares: &BTreeSet<String>) -> bool {
    let cells: BTreeSet<(i32, i32)> = squares.iter().map(|s| position(s)).collect();
    let east = |x: i32| (x + 1) % 180;
    cells.iter().any(|&(x, y)| match cells.len() {
        2 => cells.contains(&(east(x), y)) || cells.contains(&(x, y + 1)),
        4 => [(east(x), y), (x, y + 1), (east(x), y + 1)].iter().all(|c| cells.contains(c)),
        _ => false,
    })
}

/// Lista lokatorów granicznych (ADIF `VUCC_GRIDS`) w zapisie kolumny: dwa albo cztery
/// sąsiednie, różne pola, wielkimi literami, po przecinku. Lokatory mają cztery albo sześć
/// znaków (ADIF 3.1.8). `None`, gdy lista jest niepoprawna.
pub fn parse_grid_list(list: &str) -> Option<String> {
    let grids: Vec<String> = list.split(',').map(|g| g.trim().to_uppercase()).collect();
    if !grids.iter().all(|g| matches!(g.len(), 4 | 6) && is_maidenhead(g)) {
        return None;
    }
    let squares: BTreeSet<String> = grids.iter().filter_map(|g| square(g)).collect();
    (squares.len() == grids.len() && adjacent(&squares)).then(|| grids.join(","))
}

/// Pola z listy granicznej albo, gdy jej brak, z lokatora.
pub fn squares(vucc_grids: Option<&str>, grid: Option<&str>) -> BTreeSet<String> {
    match vucc_grids.filter(|v| !v.trim().is_empty()) {
        Some(list) => list.split(',').filter_map(square).collect(),
        None => grid.and_then(square).into_iter().collect(),
    }
}

/// Czy lista graniczna zawiera pole lokatora. Brak listy albo pola niczemu nie przeczy.
pub fn list_allows(vucc_grids: Option<&str>, grid: Option<&str>) -> bool {
    match (vucc_grids.filter(|v| !v.trim().is_empty()), grid.and_then(square)) {
        (Some(list), Some(s)) => list.split(',').filter_map(square).any(|l| l == s),
        _ => true,
    }
}

// ---- Kategorie (design D6, D8) ----------------------------------------------------------------

/// Kategoria VUCC z osobnym progiem.
#[derive(Debug, PartialEq, Eq)]
pub struct Category {
    /// Pasmo ADIF; `None` dla Satellite.
    pub band: Option<&'static str>,
    /// Nazwa z regulaminu, bez tłumaczenia.
    pub name: &'static str,
    /// Lokatory potrzebne do dyplomu.
    pub goal: usize,
    /// Odstęp kolejnych wyróżnień po progu.
    pub step: usize,
}

const fn cat(band: &'static str, name: &'static str, goal: usize, step: usize) -> Category {
    Category { band: Some(band), name, goal, step }
}

const COUNT: usize = 17;
const SATELLITE: usize = COUNT - 1;

/// Kategorie w kolejności tabeli: pasma od najdłuższej fali, potem Satellite.
pub static CATEGORIES: [Category; COUNT] = [
    cat("6M", "50 MHz", 100, 25),
    cat("2M", "144 MHz", 100, 25),
    cat("1.25M", "222 MHz", 50, 10),
    cat("70CM", "432 MHz", 50, 10),
    cat("33CM", "902 MHz", 25, 5),
    cat("23CM", "1296 MHz", 25, 5),
    cat("13CM", "2.3 GHz", 10, 5),
    cat("9CM", "3.4 GHz", 5, 5),
    cat("6CM", "5.7 GHz", 5, 5),
    cat("3CM", "10 GHz", 5, 5),
    cat("1.25CM", "24 GHz", 5, 5),
    cat("6MM", "47 GHz", 5, 5),
    cat("4MM", "75 GHz", 5, 5),
    cat("2.5MM", "119 GHz", 5, 5),
    cat("2MM", "142 GHz", 5, 5),
    cat("1MM", "241 GHz", 5, 5),
    Category { band: None, name: "Satellite", goal: 100, step: 25 },
];

impl Category {
    /// Następne wyróżnienie: najniższy poziom większy niż `confirmed`.
    pub fn next_level(&self, confirmed: usize) -> usize {
        match confirmed.checked_sub(self.goal) {
            None => self.goal,
            Some(over) => self.goal + (over / self.step + 1) * self.step,
        }
    }
}

/// Dane QSO, od których zależy kategoria.
#[derive(Debug, Clone, Copy, Default)]
pub struct Contact<'a> {
    /// Czas UTC `YYYY-MM-DDTHH:MM:SSZ`.
    pub time: &'a str,
    pub band: Option<&'a str>,
    pub freq_hz: Option<i64>,
    pub prop_mode: Option<&'a str>,
    pub band_rx: Option<&'a str>,
    pub freq_rx: Option<i64>,
}

/// Kategoria QSO (indeks w [`CATEGORIES`]); `None`, gdy QSO nie liczy się do VUCC (D6).
pub fn category(c: Contact) -> Option<usize> {
    let is = |v: Option<&str>, code: &str| v.is_some_and(|v| v.trim().eq_ignore_ascii_case(code));
    if c.time < START || is(c.prop_mode, "RPT") {
        return None;
    }
    if is(c.prop_mode, "SAT") {
        return Some(SATELLITE);
    }
    let named = |b: Option<&str>| b.map(|b| b.trim().to_uppercase()).filter(|b| !b.is_empty());
    let band = named(c.band).or_else(|| c.freq_hz.and_then(band_for_freq).map(str::to_owned))?;
    let same_band = match (named(c.band_rx), c.freq_rx) {
        (Some(rx), _) => rx == band,
        // Częstotliwość odbioru spoza pasm też nie jest pasmem nadawania.
        (None, Some(hz)) => band_for_freq(hz) == Some(band.as_str()),
        (None, None) => true,
    };
    if !same_band {
        return None;
    }
    CATEGORIES.iter().position(|k| k.band == Some(band.as_str()))
}

// ---- Zliczanie (design D7) --------------------------------------------------------------------

/// Lekki wiersz QSO do VUCC; `my_grid`, `my_vucc_grids` i `station_call` są wartościami efektywnymi
/// (nadpisanie albo profil).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VuccRow {
    pub id: Uuid,
    pub qso_time: String,
    pub band: Option<String>,
    pub freq_hz: Option<i64>,
    pub prop_mode: Option<String>,
    pub band_rx: Option<String>,
    pub freq_rx: Option<i64>,
    pub grid: Option<String>,
    pub vucc_grids: Option<String>,
    pub my_grid: Option<String>,
    pub my_vucc_grids: Option<String>,
    pub profile_id: Option<Uuid>,
    /// Potwierdzenie LoTW albo karta QSL.
    pub confirmed: bool,
    pub station_call: Option<String>,
}

impl From<&Qso> for VuccRow {
    fn from(q: &Qso) -> Self {
        VuccRow {
            id: q.id,
            qso_time: q.qso_time.clone(),
            band: q.band.clone(),
            freq_hz: q.freq_hz,
            prop_mode: q.prop.prop_mode.clone(),
            band_rx: q.prop.band_rx.clone(),
            freq_rx: q.prop.freq_rx,
            grid: q.grid.clone(),
            vucc_grids: q.prop.vucc_grids.clone(),
            my_grid: q.station.text("my_grid").map(str::to_owned),
            my_vucc_grids: q.station.text("my_vucc_grids").map(str::to_owned),
            profile_id: q.profile_id,
            confirmed: q.qsl.lotw.received() || q.qsl.card.received(),
            station_call: q.station.text("station_call").map(str::to_owned),
        }
    }
}

/// Postęp VUCC: zrobione lokatory każdej kategorii i QSO do uzupełnienia.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VuccState {
    /// Lokator i czy potwierdzony, w kolejności [`CATEGORIES`].
    squares: [BTreeMap<String, bool>; COUNT],
    incomplete: u64,
}

impl VuccState {
    pub fn from_rows(rows: &[VuccRow]) -> Self {
        let mut s = Self::default();
        for r in rows {
            s.add(r);
        }
        s
    }

    /// Dopisuje QSO (także przyrostowo, po zapisie nowej łączności).
    pub fn add(&mut self, r: &VuccRow) {
        let Some(c) = category(Contact {
            time: &r.qso_time,
            band: r.band.as_deref(),
            freq_hz: r.freq_hz,
            prop_mode: r.prop_mode.as_deref(),
            band_rx: r.band_rx.as_deref(),
            freq_rx: r.freq_rx,
        }) else {
            return;
        };
        let squares = squares(r.vucc_grids.as_deref(), r.grid.as_deref());
        let blank = |v: &Option<String>| v.as_deref().is_none_or(|v| v.trim().is_empty());
        if squares.is_empty() || (blank(&r.my_grid) && blank(&r.my_vucc_grids)) {
            self.incomplete += 1;
        }
        for s in squares {
            *self.squares[c].entry(s).or_default() |= r.confirmed;
        }
    }

    /// Lokatory kategorii w kolejności alfabetycznej, ze stanem potwierdzenia.
    pub fn squares(&self, category: usize) -> &BTreeMap<String, bool> {
        &self.squares[category]
    }

    /// Zrobione lokatory kategorii.
    pub fn worked(&self, category: usize) -> usize {
        self.squares[category].len()
    }

    /// Potwierdzone lokatory kategorii.
    pub fn confirmed(&self, category: usize) -> usize {
        self.squares[category].values().filter(|c| **c).count()
    }

    /// Różne zrobione lokatory ze wszystkich kategorii.
    pub fn worked_total(&self) -> usize {
        self.squares.iter().flat_map(BTreeMap::keys).collect::<BTreeSet<_>>().len()
    }

    /// QSO w kategoriach VUCC bez lokatora korespondenta albo własnego.
    pub fn incomplete(&self) -> u64 {
        self.incomplete
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idx(name: &str) -> usize {
        CATEGORIES.iter().position(|c| c.name == name).unwrap()
    }

    fn row(band: &str, grid: Option<&str>) -> VuccRow {
        VuccRow {
            qso_time: "2026-11-10T22:15:00Z".into(),
            band: Some(band.into()),
            grid: grid.map(Into::into),
            my_grid: Some("KN09AB".into()),
            ..Default::default()
        }
    }

    fn confirmed(r: VuccRow) -> VuccRow {
        VuccRow { confirmed: true, ..r }
    }

    fn list(s: &VuccState, name: &str) -> Vec<(String, bool)> {
        s.squares(idx(name)).iter().map(|(g, c)| (g.clone(), *c)).collect()
    }

    #[test]
    fn pole_z_lokatora() {
        assert_eq!(square("jo90ab").as_deref(), Some("JO90"));
        assert_eq!(square(" JO90 ").as_deref(), Some("JO90"));
        for bad in ["JO", "", "JO9", "ZZ99", "JO90A", "ŻÓŁĆ"] {
            assert_eq!(square(bad), None, "{bad}");
        }
    }

    #[test]
    fn listy_graniczne() {
        let ok = |s: &str| parse_grid_list(s);
        assert_eq!(ok("jo90, jo91").as_deref(), Some("JO90,JO91"), "wspólna krawędź pozioma");
        assert_eq!(ok("JO90,KO00").as_deref(), Some("JO90,KO00"), "wspólna krawędź na granicy pól głównych");
        assert_eq!(ok("EM98,FM08,EM97,FM07").as_deref(), Some("EM98,FM08,EM97,FM07"), "cztery pola, przykład z ADIF");
        assert_eq!(ok("JO90XX,JO91XA").as_deref(), Some("JO90XX,JO91XA"), "lokatory 6-znakowe (ADIF 3.1.8)");
        assert_eq!(ok("AL00,RL90").as_deref(), Some("AL00,RL90"), "południk 180°");
        for bad in [
            "JO90",
            "JO90,JO90",
            "JO90AA,JO90AB",
            "JO90,JO92",
            "JO90,KO01",
            "JO90,JO91,KO00",
            "JO90,JO91,JO92,JO93",
            "JO90,JO91,JO92,KO00",
            "JO90,JO",
            "JO90,",
            "JO90AA55,JO91AA55",
            "",
        ] {
            assert_eq!(ok(bad), None, "{bad}");
        }
    }

    #[test]
    fn lista_a_lokator() {
        assert!(list_allows(Some("JO90,JO91"), Some("jo90ab")));
        assert!(!list_allows(Some("JO90,JO91"), Some("JO80")));
        assert!(list_allows(None, Some("JO80")) && list_allows(Some("JO90,JO91"), None) && list_allows(Some("JO90,JO91"), Some("JO")));
    }

    /// Scenariusz „Progi i wyróżnienia VUCC”.
    #[test]
    fn progi_i_kroki() {
        let table: Vec<(&str, usize, usize)> = CATEGORIES.iter().map(|c| (c.name, c.goal, c.step)).collect();
        assert_eq!(
            table,
            [
                ("50 MHz", 100, 25),
                ("144 MHz", 100, 25),
                ("222 MHz", 50, 10),
                ("432 MHz", 50, 10),
                ("902 MHz", 25, 5),
                ("1296 MHz", 25, 5),
                ("2.3 GHz", 10, 5),
                ("3.4 GHz", 5, 5),
                ("5.7 GHz", 5, 5),
                ("10 GHz", 5, 5),
                ("24 GHz", 5, 5),
                ("47 GHz", 5, 5),
                ("75 GHz", 5, 5),
                ("119 GHz", 5, 5),
                ("142 GHz", 5, 5),
                ("241 GHz", 5, 5),
                ("Satellite", 100, 25),
            ]
        );
        assert!(CATEGORIES.iter().filter_map(|c| c.band).all(|b| crate::band::band_order(b).is_some()), "pasma z tabeli pasm");
    }

    #[test]
    fn nastepne_wyroznienie() {
        let two = &CATEGORIES[idx("144 MHz")];
        assert_eq!([0, 99, 100, 104, 124, 125].map(|n| two.next_level(n)), [100, 100, 125, 125, 125, 150]);
        let uhf = &CATEGORIES[idx("432 MHz")];
        assert_eq!([49, 50, 60].map(|n| uhf.next_level(n)), [50, 60, 70]);
        assert_eq!([4, 5, 9, 10].map(|n| CATEGORIES[idx("10 GHz")].next_level(n)), [5, 10, 10, 15]);
    }

    #[test]
    fn data_graniczna() {
        let at = |t: &str| category(Contact { time: t, band: Some("6M"), ..Default::default() });
        assert_eq!(at("1982-12-31T23:59:59Z"), None);
        assert_eq!(at("1983-01-01T00:00:00Z"), Some(idx("50 MHz")));
    }

    #[test]
    fn kwalifikacja() {
        let base = Contact { time: "2026-11-10T22:15:00Z", band: Some("2M"), ..Default::default() };
        let sat = Contact { prop_mode: Some("SAT"), band_rx: Some("70CM"), ..base };
        assert_eq!(category(sat), Some(SATELLITE), "SAT na dwóch pasmach tylko w Satellite");
        assert_eq!(category(Contact { band: Some("20M"), ..sat }), Some(SATELLITE), "bez względu na pasmo");
        assert_eq!(category(Contact { prop_mode: Some("RPT"), ..base }), None);
        assert_eq!(category(Contact { prop_mode: Some("EME"), ..base }), Some(idx("144 MHz")));
        assert_eq!(category(Contact { band_rx: Some("70CM"), ..base }), None, "cross-band");
        assert_eq!(category(Contact { freq_rx: Some(435_000_000), ..base }), None, "cross-band z samego FREQ_RX");
        assert_eq!(category(Contact { freq_rx: Some(150_000_000), ..base }), None, "odbiór poza pasmami");
        assert_eq!(category(Contact { band_rx: Some("2m"), freq_rx: Some(144_300_000), ..base }), Some(idx("144 MHz")));
        assert_eq!(category(Contact { band: None, freq_hz: Some(1_296_200_000), ..base }), Some(idx("1296 MHz")), "pasmo z częstotliwości");
        for band in ["20M", "4M", "SUBMM"] {
            assert_eq!(category(Contact { band: Some(band), ..base }), None, "{band}");
        }
    }

    /// Scenariusz „Lokator z granicy pól”: ta sama lista i lokator 6-znakowy, bez względu na emisję.
    #[test]
    fn lokatory_granicznego_qso() {
        let border = VuccRow { vucc_grids: Some("JO90,JO91".into()), ..row("2M", Some("JO90")) };
        let s = VuccState::from_rows(&[confirmed(border), confirmed(row("2M", Some("JO90ab")))]);
        assert_eq!(list(&s, "144 MHz"), [("JO90".into(), true), ("JO91".into(), true)]);
        assert_eq!((s.worked(idx("144 MHz")), s.confirmed(idx("144 MHz")), s.incomplete()), (2, 2, 0));
    }

    #[test]
    fn potwierdzenie_z_jednego_z_qso() {
        let s = VuccState::from_rows(&[confirmed(row("2M", Some("JO90"))), row("2M", Some("JO90")), row("70CM", Some("JO90")), row("2M", Some("JO91"))]);
        assert_eq!(list(&s, "144 MHz"), [("JO90".into(), true), ("JO91".into(), false)]);
        assert_eq!(list(&s, "432 MHz"), [("JO90".into(), false)], "potwierdzenie tylko w swojej kategorii");
        assert_eq!(s.worked_total(), 2, "różne lokatory ze wszystkich kategorii");
    }

    /// Scenariusz „Braki w QSO” i pozostałe przypadki licznika.
    #[test]
    fn qso_do_uzupelnienia() {
        let no_own = |r: VuccRow| VuccRow { my_grid: None, ..r };
        let s = VuccState::from_rows(&[no_own(row("2M", None)), no_own(row("2M", Some("JO90"))), no_own(row("20M", None))]);
        assert_eq!(s.incomplete(), 2, "QSO bez obu lokatorów raz, 20M wcale");
        assert_eq!(list(&s, "144 MHz"), [("JO90".into(), false)], "brak własnego lokatora nie odbiera zaliczenia");
        let two_chars = VuccState::from_rows(&[row("2M", Some("JO"))]);
        assert_eq!((two_chars.incomplete(), two_chars.worked_total()), (1, 0));
        let my_border = VuccRow { my_vucc_grids: Some("KN09,KN19".into()), ..no_own(row("2M", Some("JO90"))) };
        assert_eq!(VuccState::from_rows(&[my_border]).incomplete(), 0);
        assert_eq!(VuccState::from_rows(&[no_own(row("SUBMM", None))]), VuccState::default());
        let sat = VuccRow { prop_mode: Some("SAT".into()), ..row("20M", None) };
        assert_eq!(VuccState::from_rows(&[sat]).incomplete(), 1, "SAT poza pasmami VUCC też jest w kategorii");
    }

    #[test]
    fn przyrostowo_jak_od_nowa() {
        let rows = [row("2M", Some("JO90")), confirmed(row("2M", Some("JO90"))), row("6M", None)];
        let mut inc = VuccState::from_rows(&rows[..1]);
        rows[1..].iter().for_each(|r| inc.add(r));
        assert_eq!(inc, VuccState::from_rows(&rows));
    }
}
