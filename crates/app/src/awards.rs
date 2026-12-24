//! Stan i wiersze okna Dyplomy (add-awards, add-reference-awards).
//!
//! Stan powstaje z tego samego zestawienia co stan DXCC ([`WorkedRow`]). Potwierdzenie
//! liczy się tylko z LoTW albo karty QSL, eQSL nigdy (D2). Podsumowania są zbiorami
//! krajów i referencji, więc kolumna Razem liczy różne podmioty, a nie sumę wiersza (D4).
//! Dyplomy referencyjne (SOTA, POTA, WWFF, IOTA) mają wspólny stan [`RefList`] i różnią
//! się tylko definicją [`RefAward`]. Dyplomy z listą zamkniętą (DXCC, WAZ, WAC, WAS) mają
//! wspólny stan [`ClosedList`] i definicję [`ClosedAward`] (add-zone-continent-state-awards).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use oxilog_core::band::{ModeGroup, band_order, mode_group};
use oxilog_core::dxcc::DxccInfo;
use oxilog_core::model::{ContactedRefs, Qso, WorkedRow};
use oxilog_core::vucc::{CATEGORIES, VuccState};

use crate::dxcc_state::Status;

/// Dyplomy dostępne w oknie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Award {
    Closed(ClosedAward),
    /// Lokatory według kategorii, ze stanem w [`VuccState`] (add-vucc-award D8).
    Vucc,
    Ref(RefAward),
}

impl Default for Award {
    fn default() -> Self {
        Award::Closed(ClosedAward::Dxcc)
    }
}

impl Award {
    pub const ALL: [Award; 9] = [
        Award::Closed(ClosedAward::Dxcc),
        Award::Closed(ClosedAward::Waz),
        Award::Closed(ClosedAward::Wac),
        Award::Closed(ClosedAward::Was),
        Award::Vucc,
        Award::Ref(RefAward::Sota),
        Award::Ref(RefAward::Pota),
        Award::Ref(RefAward::Wwff),
        Award::Ref(RefAward::Iota),
    ];

    pub fn name(self) -> &'static str {
        match self {
            Award::Closed(c) => c.name(),
            Award::Vucc => "VUCC",
            Award::Ref(r) => r.name(),
        }
    }

    /// Klucz tekstu wiersza „Potwierdzenia:” w nagłówku (D5).
    pub fn confirmations(self) -> &'static str {
        match self {
            Award::Closed(ClosedAward::Waz) => "awards-conf-lotw-card-eqsl",
            Award::Closed(_) | Award::Vucc | Award::Ref(RefAward::Iota) => "awards-conf-lotw-card",
            Award::Ref(RefAward::Sota | RefAward::Pota | RefAward::Wwff) => "awards-conf-not-required",
        }
    }
}

/// Wiersz tabeli kategorii VUCC (add-vucc-award D8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VuccLine {
    pub name: &'static str,
    pub worked: usize,
    pub confirmed: usize,
    pub goal: usize,
    /// Następne wyróżnienie.
    pub next: usize,
}

/// Wiersze wszystkich kategorii VUCC, w kolejności [`CATEGORIES`].
pub fn vucc_lines(s: &VuccState) -> Vec<VuccLine> {
    CATEGORIES
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let confirmed = s.confirmed(i);
            VuccLine { name: c.name, worked: s.worked(i), confirmed, goal: c.goal, next: c.next_level(confirmed) }
        })
        .collect()
}

/// Wiersze nagłówka szczegółów VUCC: liczba lokatorów, oznaczenie wyniku wstępnego (zakres QTH
/// daje dopiero add-vucc-qth-scope) i QSO do uzupełnienia.
pub fn vucc_header(s: &VuccState) -> [String; 3] {
    [
        tr!("awards-vucc-counts", worked = s.worked_total()),
        tr!("awards-vucc-preliminary"),
        tr!("awards-vucc-incomplete", count = s.incomplete()),
    ]
}

/// Klucz podmiotu dyplomu z listą zamkniętą: numer (kraj DXCC, strefa CQ) albo kod ze
/// stałej listy (kontynent, stan).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Key {
    Num(u16),
    Code(&'static str),
}

/// Kontynenty WAC (bez Antarktydy) z kluczami tekstu nazwy.
pub const CONTINENTS: [(&str, &str); 6] = [
    ("AF", "continent-AF"),
    ("AS", "continent-AS"),
    ("EU", "continent-EU"),
    ("NA", "continent-NA"),
    ("OC", "continent-OC"),
    ("SA", "continent-SA"),
];
/// Stany WAS z nazwami jak na liście ARRL, bez tłumaczenia (DC liczy się jako MD).
pub const STATES: [(&str, &str); 50] = [
    ("AK", "Alaska"),
    ("AL", "Alabama"),
    ("AR", "Arkansas"),
    ("AZ", "Arizona"),
    ("CA", "California"),
    ("CO", "Colorado"),
    ("CT", "Connecticut"),
    ("DE", "Delaware"),
    ("FL", "Florida"),
    ("GA", "Georgia"),
    ("HI", "Hawaii"),
    ("IA", "Iowa"),
    ("ID", "Idaho"),
    ("IL", "Illinois"),
    ("IN", "Indiana"),
    ("KS", "Kansas"),
    ("KY", "Kentucky"),
    ("LA", "Louisiana"),
    ("MA", "Massachusetts"),
    ("MD", "Maryland"),
    ("ME", "Maine"),
    ("MI", "Michigan"),
    ("MN", "Minnesota"),
    ("MO", "Missouri"),
    ("MS", "Mississippi"),
    ("MT", "Montana"),
    ("NC", "North Carolina"),
    ("ND", "North Dakota"),
    ("NE", "Nebraska"),
    ("NH", "New Hampshire"),
    ("NJ", "New Jersey"),
    ("NM", "New Mexico"),
    ("NV", "Nevada"),
    ("NY", "New York"),
    ("OH", "Ohio"),
    ("OK", "Oklahoma"),
    ("OR", "Oregon"),
    ("PA", "Pennsylvania"),
    ("RI", "Rhode Island"),
    ("SC", "South Carolina"),
    ("SD", "South Dakota"),
    ("TN", "Tennessee"),
    ("TX", "Texas"),
    ("UT", "Utah"),
    ("VA", "Virginia"),
    ("VT", "Vermont"),
    ("WA", "Washington"),
    ("WI", "Wisconsin"),
    ("WV", "West Virginia"),
    ("WY", "Wyoming"),
];
/// Kraje DXCC, z których liczą się stany WAS: USA, Alaska, Hawaje.
pub const US_DXCC: [u16; 3] = [291, 6, 110];

/// Dyplom z listą zamkniętą: pełna pula podmiotów z macierzą pasm (D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClosedAward {
    Dxcc,
    Waz,
    Wac,
    Was,
}

impl ClosedAward {
    pub const ALL: [ClosedAward; 4] = [ClosedAward::Dxcc, ClosedAward::Waz, ClosedAward::Wac, ClosedAward::Was];

    pub fn name(self) -> &'static str {
        match self {
            ClosedAward::Dxcc => "DXCC",
            ClosedAward::Waz => "WAZ",
            ClosedAward::Wac => "WAC",
            ClosedAward::Was => "WAS",
        }
    }

    /// Czy dyplom uznaje eQSL (tylko WAZ).
    pub fn accepts_eqsl(self) -> bool {
        self == ClosedAward::Waz
    }

    /// Stały zestaw pasm.
    pub fn bands(self) -> &'static [&'static str] {
        &DXCC_BANDS
    }

    /// Podmiot dyplomu, w którym liczy się QSO z takim krajem, strefą CQ, kontynentem i stanem.
    /// Wspólna reguła zestawienia i okna Łączności dyplomu (add-award-contacts-window D2).
    pub fn key(self, dxcc: Option<u16>, cqz: Option<u8>, cont: Option<&str>, state: Option<&str>) -> Option<Key> {
        match self {
            // 0: stacja poza podmiotem DXCC (accept-dxcc-zero D3).
            ClosedAward::Dxcc => dxcc.filter(|n| *n != 0).map(Key::Num),
            ClosedAward::Waz => cqz.filter(|z| (1..=40).contains(z)).map(|z| Key::Num(u16::from(z))),
            ClosedAward::Wac => {
                let c = cont?.trim();
                CONTINENTS.iter().find(|(k, _)| k.eq_ignore_ascii_case(c)).map(|(k, _)| Key::Code(k))
            }
            ClosedAward::Was => {
                if !dxcc.is_some_and(|d| US_DXCC.contains(&d)) {
                    return None;
                }
                let st = state?.trim();
                let st = if st.eq_ignore_ascii_case("DC") { "MD" } else { st };
                STATES.iter().find(|(k, _)| k.eq_ignore_ascii_case(st)).map(|(k, _)| Key::Code(k))
            }
        }
    }
}

/// Podmiot puli dyplomu z listą zamkniętą z tekstami kolumn opisu.
#[derive(Debug, Clone, PartialEq)]
pub struct PoolEntry {
    pub key: Key,
    pub cols: Vec<String>,
}

/// Pula dyplomu: kraje z listy krajów, strefy 1–40, kontynenty albo stany.
pub fn pool(a: ClosedAward, entities: &[DxccInfo]) -> Vec<PoolEntry> {
    match a {
        ClosedAward::Dxcc => entities
            .iter()
            .map(|e| PoolEntry { key: Key::Num(e.dxcc), cols: vec![e.prefix.to_uppercase(), e.name.clone(), e.cont.clone()] })
            .collect(),
        ClosedAward::Waz => (1..=40).map(|z| PoolEntry { key: Key::Num(z), cols: vec![z.to_string()] }).collect(),
        ClosedAward::Wac => {
            CONTINENTS.iter().map(|(c, name)| PoolEntry { key: Key::Code(c), cols: vec![(*c).to_owned(), tr!(name)] }).collect()
        }
        ClosedAward::Was => {
            STATES.iter().map(|(c, n)| PoolEntry { key: Key::Code(c), cols: vec![(*c).to_owned(), (*n).to_owned()] }).collect()
        }
    }
}

/// Referencje z pola QSO, które może mieć ich kilka po przecinku, wielkimi literami.
pub fn references(field: Option<&str>) -> impl Iterator<Item = String> {
    field.into_iter().flat_map(|v| v.split(',')).map(|s| s.trim().to_uppercase()).filter(|s| !s.is_empty())
}

/// Dyplom referencyjny: lista otwarta, tylko zrobione referencje (add-reference-awards D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RefAward {
    Sota,
    Pota,
    Wwff,
    Iota,
}

impl RefAward {
    pub const ALL: [RefAward; 4] = [RefAward::Sota, RefAward::Pota, RefAward::Wwff, RefAward::Iota];

    pub fn name(self) -> &'static str {
        match self {
            RefAward::Sota => "SOTA",
            RefAward::Pota => "POTA",
            RefAward::Wwff => "WWFF",
            RefAward::Iota => "IOTA",
        }
    }

    /// Pole referencji w QSO.
    pub fn field(self, r: &ContactedRefs) -> Option<&str> {
        match self {
            RefAward::Sota => r.sota_ref.as_deref(),
            RefAward::Pota => r.pota_ref.as_deref(),
            RefAward::Wwff => r.wwff_ref.as_deref(),
            RefAward::Iota => r.iota.as_deref(),
        }
    }

    /// Stały zestaw pasm.
    pub fn bands(self) -> &'static [&'static str] {
        match self {
            RefAward::Iota => &DXCC_BANDS,
            RefAward::Sota | RefAward::Pota | RefAward::Wwff => &SOTA_BANDS,
        }
    }

    /// Klucze liczników nagłówka dla referencji: SOTA asocjacja i region, pozostałe
    /// część przed „-” (program albo kontynent IOTA).
    pub fn groups(self, reference: &str) -> Vec<&str> {
        let before = |c: char| reference.split(c).next().unwrap_or(reference);
        match self {
            RefAward::Sota => vec![before('/'), before('-')],
            RefAward::Pota | RefAward::Wwff | RefAward::Iota => vec![before('-')],
        }
    }

    /// Klucz tekstu liczników nagłówka.
    pub fn counts_key(self) -> &'static str {
        match self {
            RefAward::Sota => "awards-sota-counts",
            RefAward::Pota => "awards-pota-counts",
            RefAward::Wwff => "awards-wwff-counts",
            RefAward::Iota => "awards-iota-counts",
        }
    }
}

/// Grupa emisji w dyplomach: trzy grupy emisji i Mix (każde QSO).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum Group {
    #[default]
    Mix,
    Cw,
    Data,
    Phone,
}

impl Group {
    /// Kolejność przełącznika DXCC.
    pub const ALL: [Group; 4] = [Group::Mix, Group::Cw, Group::Phone, Group::Data];
    /// Kolejność wierszy podsumowania.
    pub const SUMMARY: [Group; 4] = [Group::Cw, Group::Data, Group::Phone, Group::Mix];

    /// Etykieta wiersza podsumowania.
    pub fn summary_label(self) -> &'static str {
        match self {
            Group::Cw => "CW",
            Group::Data => "Data",
            Group::Phone => "Phone",
            Group::Mix => "Mix",
        }
    }

    /// Litera grupy w komórce (Mix nie ma litery; add-reference-awards D4).
    fn letter(self) -> Option<char> {
        match self {
            Group::Cw => Some('C'),
            Group::Data => Some('D'),
            Group::Phone => Some('P'),
            Group::Mix => None,
        }
    }
}

/// Grupy, do których należy emisja: zawsze Mix, a jeśli emisja ma grupę, także ona.
fn groups(mode: &str) -> Vec<Group> {
    let mut out = vec![Group::Mix];
    out.extend(mode_group(mode).map(|g| match g {
        ModeGroup::Cw => Group::Cw,
        ModeGroup::Phone => Group::Phone,
        ModeGroup::Digital => Group::Data,
    }));
    out
}

/// Stały zestaw pasm DXCC (D3).
pub const DXCC_BANDS: [&str; 11] = ["160M", "80M", "60M", "40M", "30M", "20M", "17M", "15M", "12M", "10M", "6M"];
/// Stały zestaw pasm SOTA, POTA i WWFF (D3).
pub const SOTA_BANDS: [&str; 15] =
    ["160M", "80M", "60M", "40M", "30M", "20M", "17M", "15M", "12M", "10M", "6M", "4M", "2M", "1.25M", "70CM"];

/// Kolumny pasm: stały zestaw i pasma z logu spoza niego, od najdłuższej fali; pasma spoza
/// tabeli pasm na końcu, po nazwie.
fn columns(base: &[&str], seen: &BTreeSet<String>) -> Vec<String> {
    let mut out: Vec<String> = base.iter().map(|b| (*b).to_owned()).collect();
    out.extend(seen.iter().filter(|b| !base.contains(&b.as_str())).cloned());
    out.sort_by_key(|b| (band_order(b).unwrap_or(usize::MAX), b.clone()));
    out
}

/// Zrobione i potwierdzone podmioty jednej komórki podsumowania.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Tally<K: std::hash::Hash + Eq> {
    worked: HashSet<K>,
    confirmed: HashSet<K>,
}

impl<K: std::hash::Hash + Eq> Default for Tally<K> {
    fn default() -> Self {
        Self { worked: HashSet::new(), confirmed: HashSet::new() }
    }
}

/// Zrobiona referencja dyplomu referencyjnego.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RefEntry {
    pub qsos: u32,
    /// Czas najwcześniejszego QSO (UTC).
    pub first: Option<String>,
    /// Pasma i grupy emisji (bez Mix) łączności: czy potwierdzone (LoTW albo karta).
    cells: BTreeMap<(String, Group), bool>,
}

/// Klucz komórki podsumowania: pasmo (`None` to kolumna Razem) i grupa.
type SumKey = (Option<String>, Group);

/// Stan jednego dyplomu z listą zamkniętą (D2, D3).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ClosedList {
    /// Podmiot na paśmie w grupie: czy potwierdzony.
    cells: HashMap<(Key, String, Group), bool>,
    summary: HashMap<SumKey, Tally<Key>>,
    seen: BTreeSet<String>,
    /// QSO z USA, Alaską i Hawajami bez rozpoznanego stanu (tylko WAS).
    no_state: u64,
}

impl ClosedList {
    fn add(&mut self, a: ClosedAward, r: &WorkedRow, band: Option<&String>, groups: &[Group]) {
        let Some(k) = a.key(r.dxcc, r.cqz, r.cont.as_deref(), r.state.as_deref()) else {
            if a == ClosedAward::Was && r.dxcc.is_some_and(|d| US_DXCC.contains(&d)) {
                self.no_state += u64::from(r.qsos);
            }
            return;
        };
        let c = r.confirmed || (a.accepts_eqsl() && r.eqsl);
        if let Some(b) = band {
            self.seen.insert(b.clone());
        }
        for &g in groups {
            if let Some(b) = band {
                *self.cells.entry((k, b.clone(), g)).or_insert(false) |= c;
                put(self.summary.entry((Some(b.clone()), g)).or_default(), k, c);
            }
            put(self.summary.entry((None, g)).or_default(), k, c);
        }
    }

    /// Stan podmiotu na paśmie w grupie.
    pub fn cell(&self, k: Key, band: &str, g: Group) -> Option<Status> {
        self.cells.get(&(k, band.to_owned(), g)).map(|&c| if c { Status::Confirmed } else { Status::Worked })
    }

    /// Litery grup emisji podmiotu na paśmie ze stanem (add-reference-awards D5): przy Mix
    /// wszystkie grupy, przy innej grupie tylko jej litera.
    pub fn letters(&self, k: Key, band: &str, g: Group) -> Vec<(char, Status)> {
        let groups: &[Group] = if g == Group::Mix { &[Group::Cw, Group::Data, Group::Phone] } else { std::slice::from_ref(&g) };
        groups.iter().filter_map(|&grp| Some((grp.letter()?, self.cell(k, band, grp)?))).collect()
    }

    /// Liczba różnych podmiotów puli zrobionych albo potwierdzonych na paśmie (`None`: na
    /// wszystkich) w grupie.
    pub fn count(&self, band: Option<&str>, g: Group, confirmed: bool, pool: &HashSet<Key>) -> usize {
        self.summary.get(&(band.map(str::to_owned), g)).map_or(0, |t| {
            let set = if confirmed { &t.confirmed } else { &t.worked };
            set.iter().filter(|k| pool.contains(k)).count()
        })
    }

    /// Czy podmiot ma jakąkolwiek łączność, bez względu na pasmo i emisję.
    pub fn worked(&self, k: Key) -> bool {
        self.summary.get(&(None, Group::Mix)).is_some_and(|t| t.worked.contains(&k))
    }

    /// Liczba QSO z USA bez rozpoznanego stanu (WAS).
    pub fn no_state(&self) -> u64 {
        self.no_state
    }
}

/// Stan jednego dyplomu referencyjnego (add-reference-awards D2).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RefList {
    entries: BTreeMap<String, RefEntry>,
    summary: HashMap<SumKey, HashSet<String>>,
    seen: BTreeSet<String>,
}

impl RefList {
    fn add(&mut self, field: Option<&str>, r: &WorkedRow, band: Option<&String>, groups: &[Group]) {
        for reference in references(field) {
            let e = self.entries.entry(reference.clone()).or_default();
            e.qsos = e.qsos.saturating_add(r.qsos);
            if let Some(f) = &r.first
                && e.first.as_ref().is_none_or(|old| f < old)
            {
                e.first = Some(f.clone());
            }
            if let Some(b) = band {
                self.seen.insert(b.clone());
            }
            for &g in groups {
                if let Some(b) = band {
                    if g != Group::Mix {
                        *e.cells.entry((b.clone(), g)).or_insert(false) |= r.confirmed;
                    }
                    self.summary.entry((Some(b.clone()), g)).or_default().insert(reference.clone());
                }
                self.summary.entry((None, g)).or_default().insert(reference.clone());
            }
        }
    }

    pub fn entries(&self) -> &BTreeMap<String, RefEntry> {
        &self.entries
    }

    /// Liczba różnych referencji na paśmie (`None`: na wszystkich) w grupie.
    pub fn count(&self, band: Option<&str>, g: Group) -> usize {
        self.summary.get(&(band.map(str::to_owned), g)).map_or(0, HashSet::len)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AwardsState {
    /// Dyplomy z listą zamkniętą w kolejności [`ClosedAward::ALL`].
    closed: [ClosedList; 4],
    /// Dyplomy referencyjne w kolejności [`RefAward::ALL`].
    refs: [RefList; 4],
}

fn put<K: std::hash::Hash + Eq + Clone>(t: &mut Tally<K>, k: K, confirmed: bool) {
    t.worked.insert(k.clone());
    if confirmed {
        t.confirmed.insert(k);
    }
}

impl AwardsState {
    #[cfg(test)]
    pub fn from_rows(rows: &[WorkedRow]) -> Self {
        let mut s = Self::default();
        for r in rows {
            s.add_row(r);
        }
        s
    }

    /// Zapisane QSO dopisane przyrostowo.
    pub fn add_qso(&mut self, q: &Qso) {
        self.add_row(&crate::dxcc_state::worked_row(q));
    }

    pub fn add_row(&mut self, r: &WorkedRow) {
        // Potwierdzenie według dyplomu: LoTW i karta, eQSL tylko tam, gdzie dyplom je uznaje.
        let band = r.band.as_ref().map(|b| b.trim().to_uppercase()).filter(|b| !b.is_empty());
        let groups = groups(&r.mode);
        for a in ClosedAward::ALL {
            self.closed[a as usize].add(a, r, band.as_ref(), &groups);
        }
        for a in RefAward::ALL {
            self.refs[a as usize].add(a.field(&r.refs), r, band.as_ref(), &groups);
        }
    }

    /// Stan dyplomu z listą zamkniętą.
    pub fn closed(&self, a: ClosedAward) -> &ClosedList {
        &self.closed[a as usize]
    }

    pub fn closed_columns(&self, a: ClosedAward) -> Vec<String> {
        columns(a.bands(), &self.closed(a).seen)
    }

    /// Stan dyplomu referencyjnego.
    pub fn refs(&self, a: RefAward) -> &RefList {
        &self.refs[a as usize]
    }

    pub fn ref_columns(&self, a: RefAward) -> Vec<String> {
        columns(a.bands(), &self.refs(a).seen)
    }

    /// Liczba referencji i liczby różnych kluczy każdej grupy nagłówka (D2).
    pub fn ref_totals(&self, a: RefAward) -> (usize, Vec<usize>) {
        let entries = &self.refs(a).entries;
        let n = entries.keys().next().map_or_else(|| a.groups("").len(), |r| a.groups(r).len());
        let counts = (0..n)
            .map(|i| entries.keys().filter_map(|r| a.groups(r).get(i).copied()).collect::<HashSet<&str>>().len())
            .collect();
        (entries.len(), counts)
    }
}

impl RefEntry {
    /// Litery grup emisji na paśmie (C, D, P) ze stanem jak w macierzy DXCC; pusto, gdy
    /// brak łączności.
    pub fn cell(&self, band: &str) -> Vec<(char, Status)> {
        [Group::Cw, Group::Data, Group::Phone]
            .into_iter()
            .filter_map(|g| {
                let c = *self.cells.get(&(band.to_owned(), g))?;
                Some((g.letter()?, if c { Status::Confirmed } else { Status::Worked }))
            })
            .collect()
    }

    /// Data pierwszego QSO (RRRR-MM-DD).
    pub fn first_date(&self) -> &str {
        self.first.as_deref().map_or("", |f| f.get(..10).unwrap_or(f))
    }
}

/// Wiersz tabeli dyplomu z listą zamkniętą.
#[derive(Debug, Clone, PartialEq)]
pub struct ClosedRow {
    pub key: Key,
    /// Teksty kolumn opisu (np. prefiks, kraj, kontynent).
    pub cols: Vec<String>,
    /// Litery grup emisji ze stanem w każdej kolumnie pasma; pusto, gdy brak łączności.
    pub cells: Vec<Vec<(char, Status)>>,
}

/// Kraje listy posortowane po prefiksie (raz po wczytaniu listy krajów).
pub fn sorted_entities(list: impl Iterator<Item = DxccInfo>) -> Vec<DxccInfo> {
    let mut v: Vec<DxccInfo> = list.collect();
    v.sort_by(|a, b| a.prefix.to_uppercase().cmp(&b.prefix.to_uppercase()).then(a.dxcc.cmp(&b.dxcc)));
    v
}

fn matches(search: &str, texts: &[&str]) -> bool {
    let s = search.trim().to_lowercase();
    s.is_empty() || texts.iter().any(|t| t.to_lowercase().contains(&s))
}

/// Wiersze tabeli dyplomu z listą zamkniętą przy grupie emisji, opcji „ukryj nierobione”
/// i szukaniu po kolumnach opisu.
pub fn closed_rows(list: &ClosedList, pool: &[PoolEntry], bands: &[String], g: Group, hide_unworked: bool, search: &str) -> Vec<ClosedRow> {
    pool.iter()
        .filter(|e| matches(search, &e.cols.iter().map(String::as_str).collect::<Vec<_>>()))
        .map(|e| ClosedRow { key: e.key, cols: e.cols.clone(), cells: bands.iter().map(|b| list.letters(e.key, b, g)).collect() })
        .filter(|r| !hide_unworked || r.cells.iter().any(|c| !c.is_empty()))
        .collect()
}

/// Klucze puli (do liczenia tylko podmiotów z listy).
pub fn pool_keys(pool: &[PoolEntry]) -> HashSet<Key> {
    pool.iter().map(|e| e.key).collect()
}

/// Referencje dyplomu pasujące do szukania (po referencji).
pub fn ref_rows<'a>(state: &'a AwardsState, a: RefAward, search: &str) -> Vec<(&'a str, &'a RefEntry)> {
    state.refs(a).entries.iter().filter(|(r, _)| matches(search, &[r])).map(|(r, s)| (r.as_str(), s)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxilog_core::model::ContactedRefs;

    fn w(dxcc: u16, band: &str, mode: &str, confirmed: bool, eqsl: bool) -> WorkedRow {
        WorkedRow { dxcc: Some(dxcc), band: Some(band.into()), mode: mode.into(), confirmed, eqsl, qsos: 1, ..Default::default() }
    }

    fn sota(r: &str, band: &str, mode: &str, qsos: u32, first: &str) -> WorkedRow {
        WorkedRow {
            band: Some(band.into()),
            mode: mode.into(),
            refs: ContactedRefs { sota_ref: Some(r.into()), ..Default::default() },
            qsos,
            first: Some(first.into()),
            ..Default::default()
        }
    }

    fn cty() -> Vec<DxccInfo> {
        let l = oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap();
        sorted_entities(l.entities())
    }

    fn current(e: &[DxccInfo]) -> HashSet<Key> {
        pool_keys(&pool(DX, e))
    }

    const DX: ClosedAward = ClosedAward::Dxcc;

    #[test]
    fn tylko_eqsl_to_niepotwierdzone() {
        let s = AwardsState::from_rows(&[w(260, "40M", "CW", false, true)]);
        assert_eq!(s.closed(DX).cell(Key::Num(260), "40M", Group::Mix), Some(Status::Worked));
        let s = AwardsState::from_rows(&[w(260, "40M", "CW", true, false)]);
        assert_eq!(s.closed(DX).cell(Key::Num(260), "40M", Group::Cw), Some(Status::Confirmed));
    }

    #[test]
    fn kraj_na_dwoch_pasmach_liczy_sie_raz_w_razem() {
        let e = cty();
        let cur = current(&e);
        let s = AwardsState::from_rows(&[w(260, "40M", "CW", false, false), w(260, "20M", "CW", false, false)]);
        assert_eq!(s.closed(DX).count(Some("40M"), Group::Cw, false, &cur), 1);
        assert_eq!(s.closed(DX).count(Some("20M"), Group::Cw, false, &cur), 1);
        assert_eq!(s.closed(DX).count(None, Group::Cw, false, &cur), 1);
        assert_eq!(s.closed(DX).count(None, Group::Cw, true, &cur), 0);
        assert_eq!(s.closed(DX).count(None, Group::Phone, false, &cur), 0);
        assert_eq!(s.closed(DX).count(None, Group::Mix, false, &cur), 1);
    }

    /// accept-dxcc-zero, „Jedyne QSO z DXCC 0”: nie liczy się w DXCC ani nie dodaje kolumny pasma.
    #[test]
    fn dxcc_zero_poza_dyplomem_dxcc() {
        let s = AwardsState::from_rows(&[WorkedRow { cqz: Some(14), ..w(0, "2M", "CW", true, false) }]);
        assert_eq!(*s.closed(DX), ClosedList::default());
        assert!(!s.closed_columns(DX).contains(&"2M".to_owned()));
        assert!(s.closed(ClosedAward::Waz).worked(Key::Num(14)));
    }

    #[test]
    fn grupa_emisji_w_macierzy() {
        let s = AwardsState::from_rows(&[w(260, "20M", "FT8", false, false)]);
        assert_eq!(s.closed(DX).cell(Key::Num(260), "20M", Group::Cw), None);
        assert_eq!(s.closed(DX).cell(Key::Num(260), "20M", Group::Data), Some(Status::Worked));
        assert_eq!(s.closed(DX).cell(Key::Num(260), "20M", Group::Mix), Some(Status::Worked));
    }

    #[test]
    fn litery_w_macierzy_dxcc() {
        let mut cw = w(260, "20M", "CW", false, false);
        cw.confirmed = true;
        let s = AwardsState::from_rows(&[cw, w(260, "20M", "FT8", false, false)]);
        assert_eq!(s.closed(DX).letters(Key::Num(260), "20M", Group::Mix), vec![('C', Status::Confirmed), ('D', Status::Worked)]);
        assert_eq!(s.closed(DX).letters(Key::Num(260), "20M", Group::Data), vec![('D', Status::Worked)]);
        let ft8 = AwardsState::from_rows(&[w(260, "20M", "FT8", false, false)]);
        assert!(ft8.closed(DX).letters(Key::Num(260), "20M", Group::Cw).is_empty(), "przy CW tylko FT8 daje „.”");
        assert!(ft8.closed(DX).letters(Key::Num(260), "40M", Group::Mix).is_empty());
    }

    fn zone(cqz: u8, band: &str, mode: &str) -> WorkedRow {
        WorkedRow { cqz: Some(cqz), band: Some(band.into()), mode: mode.into(), qsos: 1, ..Default::default() }
    }

    fn us(dxcc: u16, state: Option<&str>, qsos: u32) -> WorkedRow {
        WorkedRow { dxcc: Some(dxcc), state: state.map(Into::into), band: Some("20M".into()), mode: "CW".into(), qsos, ..Default::default() }
    }

    const WAZ: ClosedAward = ClosedAward::Waz;
    const WAC: ClosedAward = ClosedAward::Wac;
    const WAS: ClosedAward = ClosedAward::Was;

    #[test]
    fn eqsl_potwierdza_tylko_w_waz() {
        let row = WorkedRow { dxcc: Some(230), eqsl: true, ..zone(14, "20M", "CW") };
        let s = AwardsState::from_rows(&[row]);
        assert_eq!(s.closed(WAZ).cell(Key::Num(14), "20M", Group::Cw), Some(Status::Confirmed));
        assert_eq!(s.closed(DX).cell(Key::Num(230), "20M", Group::Cw), Some(Status::Worked));
        assert_eq!(s.closed(WAC).cell(Key::Code("EU"), "20M", Group::Cw), None, "QSO bez kontynentu");
    }

    #[test]
    fn strefa_spoza_zakresu_pominieta() {
        let s = AwardsState::from_rows(&[zone(0, "20M", "CW"), zone(41, "20M", "CW")]);
        let keys = pool_keys(&pool(WAZ, &[]));
        assert_eq!(keys.len(), 40);
        assert_eq!(s.closed(WAZ).count(None, Group::Mix, false, &keys), 0);
        assert!(s.closed(WAZ).cells.is_empty());
    }

    #[test]
    fn podsumowanie_waz() {
        let s = AwardsState::from_rows(&[zone(14, "40M", "CW"), zone(14, "20M", "CW")]);
        let keys = pool_keys(&pool(WAZ, &[]));
        let l = s.closed(WAZ);
        assert_eq!((l.count(Some("40M"), Group::Cw, false, &keys), l.count(Some("20M"), Group::Cw, false, &keys)), (1, 1));
        assert_eq!(l.count(None, Group::Cw, false, &keys), 1);
        assert_eq!(l.count(None, Group::Cw, true, &keys), 0);
        let rows = closed_rows(l, &pool(WAZ, &[]), &s.closed_columns(WAZ), Group::Mix, false, "");
        assert_eq!(rows.len(), 40);
        assert_eq!(rows[1].cols, ["2"]);
        assert!(rows[1].cells.iter().all(Vec::is_empty), "strefa 2 bez łączności");
    }

    #[test]
    fn antarktyda_poza_wac() {
        let an = WorkedRow { cont: Some("AN".into()), ..zone(12, "20M", "CW") };
        let s = AwardsState::from_rows(&[an]);
        let p = pool(WAC, &[]);
        assert_eq!(p.iter().map(|e| e.cols[0].as_str()).collect::<Vec<_>>(), CONTINENTS.map(|(c, _)| c));
        assert_eq!(s.closed(WAC).count(None, Group::Mix, false, &pool_keys(&p)), 0);
        let eu = WorkedRow { cont: Some("eu".into()), ..zone(14, "20M", "CW") };
        let s = AwardsState::from_rows(&[eu]);
        let hidden = closed_rows(s.closed(WAC), &p, &s.closed_columns(WAC), Group::Mix, true, "");
        assert_eq!(hidden.iter().map(|r| r.cols[0].as_str()).collect::<Vec<_>>(), ["EU"], "ukrycie nierobionych w WAC");
    }

    #[test]
    fn stany_was() {
        let s = AwardsState::from_rows(&[us(291, Some("dc"), 1), us(1, Some("ON"), 1), us(6, Some("AK"), 1)]);
        let l = s.closed(WAS);
        assert_eq!(l.cell(Key::Code("MD"), "20M", Group::Cw), Some(Status::Worked), "DC jako MD");
        assert_eq!(l.cell(Key::Code("AK"), "20M", Group::Cw), Some(Status::Worked));
        let p = pool(WAS, &[]);
        assert_eq!(p.len(), 50);
        assert!(!p.iter().any(|e| e.cols[0] == "DC"));
        assert_eq!(l.count(None, Group::Mix, false, &pool_keys(&p)), 2, "stan z Kanady poza WAS");
        assert_eq!(l.no_state(), 0);
    }

    #[test]
    fn qso_z_usa_bez_stanu() {
        let s = AwardsState::from_rows(&[us(291, Some("NY"), 1), us(291, None, 1), us(110, Some("XX"), 1), us(1, None, 5)]);
        assert_eq!(s.closed(WAS).no_state(), 2);
        assert_eq!(s.closed(DX).no_state(), 0);
    }

    #[test]
    fn szukanie_w_was() {
        let s = AwardsState::default();
        let found = closed_rows(s.closed(WAS), &pool(WAS, &[]), &s.closed_columns(WAS), Group::Mix, false, "tex");
        assert_eq!(found.iter().map(|r| r.cols[0].as_str()).collect::<Vec<_>>(), ["TX"]);
    }

    #[test]
    fn naglowek_potwierdzen() {
        let with_eqsl: Vec<&str> = Award::ALL.iter().filter(|a| a.confirmations() == "awards-conf-lotw-card-eqsl").map(|a| a.name()).collect();
        assert_eq!(with_eqsl, ["WAZ"]);
        let not_required: Vec<&str> = Award::ALL.iter().filter(|a| a.confirmations() == "awards-conf-not-required").map(|a| a.name()).collect();
        assert_eq!(not_required, ["SOTA", "POTA", "WWFF"]);
        assert_eq!(Award::ALL.map(Award::name), ["DXCC", "WAZ", "WAC", "WAS", "VUCC", "SOTA", "POTA", "WWFF", "IOTA"]);
    }

    /// add-vucc-award 5.1: pusty log w obu językach i dwa lokatory potwierdzone jednym QSO.
    #[test]
    fn szczegoly_vucc() {
        use crate::i18n::{Lang, set_lang};
        use oxilog_core::vucc::VuccRow;
        let empty = VuccState::default();
        let lines = vucc_lines(&empty);
        assert_eq!(lines.len(), 17);
        assert!(lines.iter().all(|l| (l.worked, l.confirmed) == (0, 0) && l.next == l.goal));
        assert_eq!((lines[0].name, lines[0].goal, lines[16].name, lines[16].goal), ("50 MHz", 100, "Satellite", 100));
        set_lang(Lang::Pl);
        let pl = vucc_header(&empty);
        assert!(pl[0].ends_with(": 0") && pl[1].contains("wstępny") && pl[2].ends_with(": 0"), "{pl:?}");
        set_lang(Lang::En);
        let en = vucc_header(&empty);
        assert!(en[0].ends_with(": 0") && en[1].contains("Preliminary") && en[2].ends_with(": 0"), "{en:?}");

        let row = VuccRow {
            qso_time: "2026-12-01T10:00:00Z".into(),
            band: Some("2M".into()),
            grid: Some("JO90".into()),
            vucc_grids: Some("JO90,JO91".into()),
            confirmed: true,
            ..Default::default()
        };
        let s = VuccState::from_rows(&[row]);
        assert_eq!(vucc_lines(&s)[1], VuccLine { name: "144 MHz", worked: 2, confirmed: 2, goal: 100, next: 100 });
        assert_eq!(s.squares(1).iter().map(|(g, c)| (g.as_str(), *c)).collect::<Vec<_>>(), [("JO90", true), ("JO91", true)]);
        let header = vucc_header(&s);
        assert!(header[0].ends_with(": 2") && header[2].ends_with(": 1"), "brak własnego lokatora: {header:?}");
    }

    #[test]
    fn pasma_spoza_zestawu() {
        let s = AwardsState::from_rows(&[w(260, "2M", "FM", false, false), w(260, "23CM", "FM", false, false)]);
        let c = s.closed_columns(DX);
        assert_eq!(c.first().map(String::as_str), Some("160M"));
        assert_eq!(&c[c.len() - 3..], ["6M", "2M", "23CM"]);
        assert!(c.contains(&"60M".to_owned()), "puste pasmo z zestawu");
        assert_eq!(s.ref_columns(RefAward::Sota), SOTA_BANDS.map(str::to_owned).to_vec(), "SOTA bez szczytów na 2M");
    }

    #[test]
    fn usuniety_kraj_pominiety() {
        let e = cty();
        let cur = current(&e);
        let s = AwardsState::from_rows(&[w(260, "20M", "CW", false, false), w(999, "20M", "CW", false, false)]);
        assert_eq!(s.closed(DX).count(None, Group::Mix, false, &cur), 1);
        let rows = closed_rows(s.closed(DX), &pool(DX, &e), &s.closed_columns(DX), Group::Mix, true, "");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].cols[1], "Monaco");
    }

    #[test]
    fn filtry_tabeli_dxcc() {
        let e = cty();
        let s = AwardsState::from_rows(&[w(260, "20M", "FT8", false, false)]);
        let bands = s.closed_columns(DX);
        let all = closed_rows(s.closed(DX), &pool(DX, &e), &bands, Group::Mix, false, "");
        assert_eq!(all.len(), e.len(), "pełna lista krajów");
        assert!(all.iter().any(|r| r.cols[1] == "Bouvet" && r.cells.iter().all(Vec::is_empty)));
        assert_eq!(closed_rows(s.closed(DX), &pool(DX, &e), &bands, Group::Mix, true, "").len(), 1);
        assert!(closed_rows(s.closed(DX), &pool(DX, &e), &bands, Group::Cw, true, "").is_empty(), "ukrycie według bieżącej grupy");
        let found = closed_rows(s.closed(DX), &pool(DX, &e), &bands, Group::Mix, false, "mon");
        assert!(found.iter().any(|r| r.cols[1] == "Monaco"));
        assert!(!found.iter().any(|r| r.cols[1] == "Mauritius"));
    }

    #[test]
    fn szczyt_w_dwoch_emisjach() {
        let s = AwardsState::from_rows(&[
            sota("SP/BZ-001", "20M", "CW", 1, "2026-01-10T10:00:00Z"),
            sota("sp/bz-001", "20M", "SSB", 1, "2025-06-14T08:00:00Z"),
            sota("SP/BZ-001", "40M", "CW", 1, "2025-07-01T08:00:00Z"),
        ]);
        let rows = ref_rows(&s, RefAward::Sota, "");
        assert_eq!(rows.len(), 1, "jeden wiersz bez względu na wielkość liter");
        let (r, m) = rows[0];
        assert_eq!((r, m.qsos, m.first_date()), ("SP/BZ-001", 3, "2025-06-14"));
        let letters = |b: &str| m.cell(b).into_iter().map(|(l, _)| l).collect::<String>();
        assert_eq!((letters("20M").as_str(), letters("40M").as_str(), letters("80M").as_str()), ("CP", "C", ""));
        assert!(m.cell("20M").iter().all(|(_, st)| *st == Status::Worked));
        let l = s.refs(RefAward::Sota);
        assert_eq!(l.count(Some("20M"), Group::Mix), 1);
        assert_eq!(l.count(Some("20M"), Group::Cw), 1);
        assert_eq!(l.count(Some("20M"), Group::Phone), 1);
        assert_eq!(l.count(None, Group::Mix), 1);
    }

    #[test]
    fn stan_liter_sota() {
        let mut cw = sota("SP/BZ-001", "20M", "CW", 1, "2025-01-01T00:00:00Z");
        cw.confirmed = true;
        let mut ssb = sota("SP/BZ-001", "20M", "SSB", 1, "2025-01-01T00:00:00Z");
        ssb.eqsl = true;
        let s = AwardsState::from_rows(&[cw, ssb]);
        assert_eq!(s.refs(RefAward::Sota).entries()["SP/BZ-001"].cell("20M"), vec![('C', Status::Confirmed), ('P', Status::Worked)], "eQSL się nie liczy");
    }

    #[test]
    fn liczniki_sota() {
        let s = AwardsState::from_rows(&[
            sota("SP/BZ-001", "20M", "CW", 1, "2025-01-01T00:00:00Z"),
            sota("SP/BZ-003", "20M", "CW", 1, "2025-01-01T00:00:00Z"),
            sota("OK/KR-001", "2M", "FM", 1, "2025-01-01T00:00:00Z"),
        ]);
        assert_eq!(s.ref_totals(RefAward::Sota), (3, vec![2, 2]));
        assert!(s.ref_columns(RefAward::Sota).contains(&"2M".to_owned()));
        assert_eq!(ref_rows(&s, RefAward::Sota, "ok/").len(), 1);
    }

    fn with_ref(a: RefAward, r: &str, band: &str, mode: &str) -> WorkedRow {
        let mut refs = ContactedRefs::default();
        let v = Some(r.to_owned());
        match a {
            RefAward::Sota => refs.sota_ref = v,
            RefAward::Pota => refs.pota_ref = v,
            RefAward::Wwff => refs.wwff_ref = v,
            RefAward::Iota => refs.iota = v,
        }
        WorkedRow { band: Some(band.into()), mode: mode.into(), refs, qsos: 1, first: Some("2025-01-01T00:00:00Z".into()), ..Default::default() }
    }

    #[test]
    fn kilka_parkow_w_jednym_qso() {
        let s = AwardsState::from_rows(&[with_ref(RefAward::Pota, "SP-0001,SP-0002", "40M", "SSB")]);
        let rows = ref_rows(&s, RefAward::Pota, "");
        assert_eq!(rows.iter().map(|(r, _)| *r).collect::<Vec<_>>(), ["SP-0001", "SP-0002"]);
        for (_, e) in rows {
            assert_eq!((e.qsos, e.cell("40M")), (1, vec![('P', Status::Worked)]));
        }
    }

    #[test]
    fn referencje_tylko_w_swoim_dyplomie() {
        let s = AwardsState::from_rows(&[with_ref(RefAward::Wwff, "SPFF-0001", "40M", "CW")]);
        assert!(ref_rows(&s, RefAward::Pota, "").is_empty());
        assert!(ref_rows(&s, RefAward::Sota, "").is_empty());
        assert_eq!(ref_rows(&s, RefAward::Wwff, "").len(), 1);
    }

    #[test]
    fn liczniki_naglowkow() {
        let rows = |a, refs: &[&str]| refs.iter().map(|r| with_ref(a, r, "20M", "CW")).collect::<Vec<_>>();
        let mut all = rows(RefAward::Pota, &["SP-0001", "SP-0002", "K-0001"]);
        all.extend(rows(RefAward::Wwff, &["SPFF-0001", "SPFF-0123", "DLFF-0001"]));
        all.extend(rows(RefAward::Iota, &["EU-005", "EU-024", "OC-001"]));
        let s = AwardsState::from_rows(&all);
        assert_eq!(s.ref_totals(RefAward::Pota), (3, vec![2]));
        assert_eq!(s.ref_totals(RefAward::Wwff), (3, vec![2]));
        assert_eq!(s.ref_totals(RefAward::Iota), (3, vec![2]));
        assert_eq!(s.ref_totals(RefAward::Sota), (0, vec![0, 0]));
    }

    #[test]
    fn pasma_iota() {
        let s = AwardsState::from_rows(&[with_ref(RefAward::Iota, "EU-005", "20M", "CW")]);
        let c = s.ref_columns(RefAward::Iota);
        assert_eq!(c, DXCC_BANDS.map(str::to_owned).to_vec());
        assert!(!c.contains(&"2M".to_owned()));
        assert!(s.ref_columns(RefAward::Pota).contains(&"2M".to_owned()));
    }

    #[test]
    fn przyrostowo_jak_od_nowa() {
        let rows = [w(260, "40M", "CW", false, false), sota("SP/BZ-001", "20M", "CW", 1, "2025-01-01T00:00:00Z")];
        let mut inc = AwardsState::from_rows(&rows[..1]);
        inc.add_row(&rows[1]);
        assert_eq!(inc, AwardsState::from_rows(&rows));
    }
}
