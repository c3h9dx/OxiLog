//! Naklejki na karty QSL (add-qsl-label-printing D2, D4): podział łączności na naklejki i układ
//! arkusza. Same obliczenia, bez interfejsu i drukarki.

use oxilog_core::Qso;
use oxilog_core::model::CardVia;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Milimetry na punkty PDF.
pub fn mm(v: f32) -> f32 {
    v * 72.0 / 25.4
}

/// Strona A4 w milimetrach, wspólna dla wszystkich formatów.
pub const PAGE: (f32, f32) = (210.0, 297.0);
/// Najmniejsza naklejka, na której mieści się jedna łączność.
pub const LABEL_MIN: (f32, f32) = (40.0, 20.0);
/// Największe przesunięcie wydruku w każdą stronę.
pub const OFFSET_MAX: f32 = 20.0;
/// Najwięcej łączności na jednej naklejce.
pub const CONTACTS_MAX: usize = 5;
/// Zapas na niedokładność `f32`: suma wymiarów z katalogu może minimalnie przekroczyć stronę.
const EPS: f32 = 0.01;

/// Najwięcej łączności na naklejce z kodem QR (add-qsl-label-qr-code D3).
pub const QR_CONTACTS_MAX: usize = 3;
/// Bok modułu kodu w milimetrach: zwykły i najmniejszy.
const QR_MODULE: f32 = 0.4;
const QR_MODULE_MIN: f32 = 0.35;
/// Biały margines kodu w modułach, według normy QR.
pub const QR_QUIET: usize = 4;
/// Największa część szerokości naklejki na kod z marginesem.
const QR_WIDTH: f32 = 0.45;

/// Format arkusza: wybór w oknie „Drukuj karty QSL”.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LabelFormat {
    #[default]
    AveryL7160,
    Custom,
}

/// Układ naklejek na stronie A4, w milimetrach.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sheet {
    pub width: f32,
    pub height: f32,
    pub cols: u32,
    pub rows: u32,
    /// Lewy górny róg pierwszej naklejki.
    pub left: f32,
    pub top: f32,
    /// Odległość między początkami sąsiednich naklejek.
    pub step_x: f32,
    pub step_y: f32,
}

/// Avery L7160. Marginesy wyliczone z symetrii arkusza (D4).
pub const L7160: Sheet = Sheet { width: 63.5, height: 38.1, cols: 3, rows: 7, left: 7.25, top: 15.15, step_x: 66.0, step_y: 38.1 };

impl Default for Sheet {
    fn default() -> Self {
        L7160
    }
}

/// Dlaczego na formacie nie da się drukować.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetError {
    TooSmall,
    Width,
    Height,
    Overlap,
}

impl Sheet {
    pub fn check(&self) -> Result<(), SheetError> {
        let Self { width, height, cols, rows, left, top, step_x, step_y } = *self;
        // Porównania w tę stronę odrzucają też NaN z ręcznie zmienionego pliku ustawień.
        let small = |v: f32, min: f32| v.is_nan() || v < min - EPS;
        if small(width, LABEL_MIN.0) || small(height, LABEL_MIN.1) {
            return Err(SheetError::TooSmall);
        }
        let fits = |start: f32, n: u32, step: f32, size: f32, page: f32| {
            n >= 1 && start >= 0.0 && step >= 0.0 && start + (n - 1) as f32 * step + size <= page + EPS
        };
        if !fits(left, cols, step_x, width, PAGE.0) {
            return Err(SheetError::Width);
        }
        if !fits(top, rows, step_y, height, PAGE.1) {
            return Err(SheetError::Height);
        }
        if cols > 1 && small(step_x, width) || rows > 1 && small(step_y, height) {
            return Err(SheetError::Overlap);
        }
        Ok(())
    }

    /// Naklejki na stronie; tylko dla formatu, który przeszedł [`Sheet::check`].
    pub fn count(&self) -> usize {
        self.cols as usize * self.rows as usize
    }

    /// Lewy górny róg naklejki `n` (od 0, wierszami), w milimetrach.
    pub fn at(&self, n: usize) -> (f32, f32) {
        let cols = self.cols as usize;
        (self.left + (n % cols) as f32 * self.step_x, self.top + (n / cols) as f32 * self.step_y)
    }

    /// Łączności, które mieszczą się na naklejce tej wysokości.
    pub fn capacity(&self) -> usize {
        crate::qsl_pdf::capacity(self.height)
    }

    /// Strony wydruku `labels` naklejek od wolnego miejsca `start` (od 0).
    pub fn pages(&self, start: usize, labels: usize) -> usize {
        if labels == 0 { 0 } else { (start + labels).div_ceil(self.count()) }
    }
}

/// Ustawienia druku naklejek: zależą od drukarki i papieru, więc są lokalne (D4).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LabelSettings {
    pub format: LabelFormat,
    pub custom: Sheet,
    /// Przesunięcie całego wydruku w prawo i w dół, w milimetrach.
    pub offset_x: f32,
    pub offset_y: f32,
    /// Kod QR na naklejkach.
    pub qr: bool,
}

impl LabelSettings {
    pub fn sheet(&self) -> Sheet {
        match self.format {
            LabelFormat::AveryL7160 => L7160,
            LabelFormat::Custom => self.custom,
        }
    }

    pub fn offset_ok(&self) -> bool {
        [self.offset_x, self.offset_y].iter().all(|v| v.abs() <= OFFSET_MAX)
    }
}

/// Wspólne dane łączności jednej naklejki.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    /// Miejsce drogi w kolejności: biuro, direct, elektronicznie, brak.
    via: usize,
    /// Do kogo trafia karta: manager albo korespondent.
    recipient: String,
    pub call: String,
    /// Pusty bez managera. Osobno, bo manager może być tym samym znakiem co korespondent.
    pub manager: String,
    pub station: String,
    pub grid: String,
}

impl Key {
    fn new(q: &Qso) -> Self {
        let upper = |s: Option<&str>| s.unwrap_or_default().trim().to_uppercase();
        let via = q.card_sent.via;
        let (call, manager) = (upper(Some(&q.call)), upper(q.card_sent.manager.as_deref()));
        Self {
            via: CardVia::ALL.iter().position(|v| Some(*v) == via).unwrap_or(CardVia::ALL.len()),
            recipient: if manager.is_empty() { call.clone() } else { manager.clone() },
            call,
            manager,
            station: upper(q.station.text("station_call")),
            grid: q.station.text("my_grid").unwrap_or_default().trim().to_owned(),
        }
    }

    pub fn via(&self) -> Option<CardVia> {
        CardVia::ALL.get(self.via).copied()
    }
}

/// Wiersz naklejki.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contact {
    pub id: Uuid,
    pub date: String,
    pub utc: String,
    pub band: String,
    pub mode: String,
    pub rst: String,
    /// Karta od korespondenta już jest.
    pub received: bool,
}

impl Contact {
    fn new(q: &Qso) -> Self {
        let band = q.band.clone().or_else(|| q.freq_hz.and_then(oxilog_core::band::band_for_freq).map(str::to_owned));
        Self {
            id: q.id,
            date: q.qso_time.get(..10).unwrap_or_default().to_owned(),
            utc: q.qso_time.get(11..16).unwrap_or_default().to_owned(),
            band: band.unwrap_or_default().to_uppercase(),
            mode: q.mode.clone(),
            rst: q.rst_sent.clone().unwrap_or_default(),
            received: q.qsl.card.received(),
        }
    }
}

/// Karty z tymi samymi danymi: pozycja listy w oknie, jedna albo więcej naklejek.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub key: Key,
    /// Od najstarszej.
    pub contacts: Vec<Contact>,
}

/// Kod QR naklejki, który się na niej mieści.
#[derive(Debug, Clone, PartialEq)]
pub struct Code {
    pub text: String,
    /// Bok modułu w milimetrach.
    pub module: f32,
}

impl Code {
    /// `None`, gdy czytelny kod nie mieści się na naklejce.
    fn new(text: String, sheet: &Sheet) -> Option<Self> {
        // Sam rozmiar, bez rysowania: okno dzieli karty przy każdym odświeżeniu.
        let bits = qrcode::bits::encode_auto(text.as_bytes(), qrcode::EcLevel::L).ok()?;
        let side = usize::try_from(bits.version().width()).ok()? + 2 * QR_QUIET;
        let module = (sheet.height.min(sheet.width * QR_WIDTH) / side as f32).min(QR_MODULE);
        (module >= QR_MODULE_MIN).then_some(Self { text, module })
    }
}

/// Kod QR naklejki.
#[derive(Debug, Clone, PartialEq)]
pub enum Qr {
    Off,
    Code(Code),
    /// Kod się nie zmieścił, więc naklejka ma same teksty.
    TooBig,
}

/// Jedna naklejka.
#[derive(Debug, Clone, PartialEq)]
pub struct Label<'a> {
    pub key: &'a Key,
    pub contacts: &'a [Contact],
    pub qr: Qr,
}

impl Label<'_> {
    /// Tekst kodu QR w formacie programu QSL_QR_Label (add-qsl-label-qr-code D2).
    fn qr_text(key: &Key, contacts: &[Contact]) -> String {
        let Key { station, manager, call, .. } = key;
        let via = if manager.is_empty() { String::new() } else { format!(" Via: {manager}") };
        let mut out = format!("From: {station}{via} To: {call}");
        for c in contacts {
            let part = |r: std::ops::Range<usize>| c.date.get(r).unwrap_or_default();
            let date = format!("{}.{}.{}", part(8..10), part(5..7), part(2..4));
            let qsl = if c.received { "TNX" } else { "PSE" };
            out += &format!("\nDate: {date} Time: {} Band: {} Mode: {} RST: {} QSL: {qsl}", c.utc, c.band.to_lowercase(), c.mode, c.rst);
        }
        out
    }
}

/// Karty pogrupowane w kolejności druku (D2).
pub fn groups(cards: &[Qso]) -> Vec<Group> {
    let mut sorted: Vec<(Key, &Qso)> = cards.iter().map(|q| (Key::new(q), q)).collect();
    sorted.sort_by(|(a, p), (b, q)| (a, &p.qso_time, p.id).cmp(&(b, &q.qso_time, q.id)));
    sorted
        .chunk_by(|a, b| a.0 == b.0)
        .map(|g| Group { key: g[0].0.clone(), contacts: g.iter().map(|(_, q)| Contact::new(q)).collect() })
        .collect()
}

/// Naklejki grup: łączności ponad pojemność przechodzą na następną. Z kodem QR naklejka bierze tyle
/// łączności, ile mieści czytelny kod (add-qsl-label-qr-code D3).
pub fn labels<'a>(groups: impl IntoIterator<Item = &'a Group>, s: &LabelSettings) -> Vec<Label<'a>> {
    let sheet = s.sheet();
    let capacity = sheet.capacity();
    let mut out = Vec::new();
    for Group { key, contacts } in groups {
        if !s.qr {
            out.extend(contacts.chunks(capacity).map(|contacts| Label { key, contacts, qr: Qr::Off }));
            continue;
        }
        let max = crate::qsl_pdf::qr_capacity(sheet.height);
        let code = |contacts: &[Contact]| Code::new(Label::qr_text(key, contacts), &sheet);
        let mut rest = contacts.as_slice();
        while !rest.is_empty() {
            let fitting = (1..=max.min(rest.len())).rev().find_map(|n| Some((n, code(&rest[..n])?)));
            let (n, qr) = match fitting {
                Some((n, code)) => (n, Qr::Code(code)),
                // Same teksty, aż do łączności, której kod się mieści.
                None => (rest.iter().take(capacity).take_while(|c| code(std::slice::from_ref(c)).is_none()).count().max(1), Qr::TooBig),
            };
            let (contacts, next) = rest.split_at(n);
            out.push(Label { key, contacts, qr });
            rest = next;
        }
    }
    out
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use oxilog_core::model::{CardSent, CardState};

    /// Karta w kolejce z łączności `time` (`2026-12-01T12:34`).
    pub fn card(call: &str, time: &str, via: Option<CardVia>, manager: Option<&str>) -> Qso {
        let mut q = crate::clublog::tests::qso(call);
        q.id = Uuid::now_v7();
        q.qso_time = format!("{time}:00Z");
        q.card_sent = CardSent { state: CardState::Queued, date: None, via, manager: manager.map(Into::into) };
        at(q, "SP9XYZ", "JO90")
    }

    pub fn at(mut q: Qso, station: &str, grid: &str) -> Qso {
        q.station.set("station_call", station).unwrap();
        q.station.set("my_grid", grid).unwrap();
        q
    }

    fn calls(groups: &[Group]) -> Vec<&str> {
        groups.iter().map(|g| g.key.call.as_str()).collect()
    }

    /// „Kilka łączności z jedną stacją” i „Kilka łączności z kodem QR”.
    #[test]
    fn nadmiar_na_nastepnej_naklejce() {
        let mut cards: Vec<Qso> = (1..=7).map(|d| card("OK1XYZ", &format!("2026-12-0{d}T10:00"), None, None)).collect();
        cards.reverse();
        let groups = groups(&cards);
        let dates = |qr| -> Vec<Vec<&str>> {
            let labels = labels(&groups, &LabelSettings { qr, ..Default::default() });
            assert!(labels.iter().all(|l| if qr { matches!(l.qr, Qr::Code(_)) } else { l.qr == Qr::Off }));
            labels.iter().map(|l| l.contacts.iter().map(|c| &c.date[8..]).collect()).collect()
        };
        assert_eq!(dates(false), [vec!["01", "02", "03", "04", "05"], vec!["06", "07"]]);
        assert_eq!(dates(true), [vec!["01", "02", "03"], vec!["04", "05", "06"], vec!["07"]]);
    }

    /// „Jedna łączność bez managera” i „Manager i otrzymana karta”.
    #[test]
    fn tekst_kodu_qr() {
        let qso = |time: &str, manager| {
            let mut q = card("dl1abc", time, None, manager);
            (q.band, q.mode, q.rst_sent) = (Some("20M".into()), "CW".into(), Some("599".into()));
            q
        };
        let text = |cards: &[Qso]| {
            let groups = groups(cards);
            let mut labels = labels(&groups, &LabelSettings { qr: true, ..Default::default() });
            assert_eq!(labels.len(), 1);
            let Qr::Code(code) = labels.remove(0).qr else { panic!("bez kodu") };
            code.text
        };
        assert_eq!(text(&[qso("2026-12-01T12:34", None)]), "From: SP9XYZ To: DL1ABC\nDate: 01.12.26 Time: 12:34 Band: 20m Mode: CW RST: 599 QSL: PSE");

        let mut cards = [qso("2026-12-01T12:34", Some("dl9xyz")), qso("2026-12-02T08:05", Some("dl9xyz"))];
        cards[1].qsl.card.rcvd = oxilog_core::model::QslRcvd::Yes;
        assert_eq!(
            text(&cards),
            "From: SP9XYZ Via: DL9XYZ To: DL1ABC\n\
             Date: 01.12.26 Time: 12:34 Band: 20m Mode: CW RST: 599 QSL: PSE\n\
             Date: 02.12.26 Time: 08:05 Band: 20m Mode: CW RST: 599 QSL: TNX"
        );
    }

    /// „Bardzo długi manager”: kod tej naklejki się nie mieści, a drugiej tak.
    #[test]
    fn kod_ktory_sie_nie_miesci() {
        let long = "X".repeat(200);
        let cards = [card("DL1ABC", "2026-12-01T10:00", None, None), card("DL2ABC", "2026-12-01T10:00", None, Some(&long)), card("DL2ABC", "2026-12-02T10:00", None, Some(&long))];
        let small = LabelSettings { format: LabelFormat::Custom, custom: Sheet { width: 40.0, height: 20.0, ..L7160 }, qr: true, ..Default::default() };
        let groups = groups(&cards);
        let fits = |s: &LabelSettings| labels(&groups, s).iter().map(|l| (l.key.call.clone(), l.contacts.len(), matches!(l.qr, Qr::Code(_)))).collect::<Vec<_>>();
        let (one, two) = ("DL1ABC".to_owned(), "DL2ABC".to_owned());
        assert_eq!(fits(&small), [(one, 1, true), (two.clone(), 1, false), (two, 1, false)]);

        // Dłuższa naklejka tej samej wysokości: teksty bez kodu według zwykłej pojemności.
        let huge = [card("DL2ABC", "2026-12-01T10:00", None, Some(&"X".repeat(900))), card("DL2ABC", "2026-12-02T10:00", None, Some(&"X".repeat(900)))];
        let huge = super::groups(&huge);
        let labels = labels(&huge, &LabelSettings { qr: true, ..Default::default() });
        assert_eq!(labels.iter().map(|l| (l.contacts.len(), &l.qr)).collect::<Vec<_>>(), [(2, &Qr::TooBig)]);
    }

    /// Plik ustawień zapisany przed dodaniem kodu QR.
    #[test]
    fn ustawienia_bez_kodu_qr() {
        let s: LabelSettings = ron::from_str("(format: Custom, offset_x: 1.5)").unwrap();
        assert_eq!((s.qr, s.format, s.offset_x), (false, LabelFormat::Custom, 1.5));
        let on = LabelSettings { qr: true, ..s };
        assert_eq!(ron::from_str::<LabelSettings>(&ron::to_string(&on).unwrap()).unwrap(), on);
    }

    /// „Łączność z terenu”: inny znak stacji albo sam lokator daje osobną naklejkę.
    #[test]
    fn osobne_naklejki_znaku_i_lokatora_stacji() {
        let home = card("DL1ABC", "2026-12-01T10:00", None, None);
        let field = at(card("DL1ABC", "2026-12-02T10:00", None, None), "SP9XYZ/P", "JO90");
        let grid = at(card("DL1ABC", "2026-12-03T10:00", None, None), "SP9XYZ", "KN09AB");
        let again = card("dl1abc", "2026-12-04T10:00", None, None);
        let groups = groups(&[home, field, grid, again]);
        let seen: Vec<_> = groups.iter().map(|g| (g.key.station.as_str(), g.key.grid.as_str(), g.contacts.len())).collect();
        assert_eq!(seen, [("SP9XYZ", "JO90", 2), ("SP9XYZ", "KN09AB", 1), ("SP9XYZ/P", "JO90", 1)]);
    }

    /// „Wspólny manager” i kolejność dróg.
    #[test]
    fn kolejnosc_naklejek() {
        let bureau = Some(CardVia::Bureau);
        let day = "2026-12-01T10:00";
        let cards = [
            card("F5ABC", day, bureau, None),
            card("A1AA", day, None, None),
            card("J51A", day, bureau, Some("DL9XYZ")),
            card("A2AA", day, Some(CardVia::Electronic), None),
            card("5X7W", day, bureau, Some("dl9xyz ")),
            card("A3AA", day, Some(CardVia::Direct), Some(" ")),
        ];
        let groups = groups(&cards);
        assert_eq!(calls(&groups), ["5X7W", "J51A", "F5ABC", "A3AA", "A2AA", "A1AA"]);
        assert_eq!(groups[3].key.manager, "", "same spacje to brak managera");
        assert_eq!(groups[5].key.via(), None);
    }

    /// „Własny format” ze specyfikacji i format wbudowany.
    #[test]
    fn miejsca_naklejek() {
        assert_eq!((L7160.check(), L7160.count(), L7160.capacity()), (Ok(()), 21, 5));
        let sheet = Sheet { width: 99.1, height: 33.9, cols: 2, rows: 8, left: 4.65, top: 12.9, step_x: 101.6, step_y: 33.9 };
        assert_eq!((sheet.check(), sheet.count()), (Ok(()), 16));
        assert_eq!(sheet.at(0), (4.65, 12.9));
        let (x, y) = sheet.at(15);
        assert!((x - 106.25).abs() < 0.001 && (y - 250.2).abs() < 0.001, "{x} {y}");
        let settings = LabelSettings { format: LabelFormat::Custom, custom: sheet, offset_x: 1.0, offset_y: -0.5, qr: false };
        assert_eq!(settings.sheet(), sheet);
        let text = ron::to_string(&settings).unwrap();
        assert_eq!(ron::from_str::<LabelSettings>(&text).unwrap(), settings);
    }

    /// „Naklejki poza stroną” i pozostałe przyczyny odrzucenia formatu.
    #[test]
    fn niepoprawny_format() {
        let check = |f: fn(&mut Sheet)| {
            let mut s = L7160;
            f(&mut s);
            s.check()
        };
        assert_eq!(check(|s| s.cols = 4), Err(SheetError::Width));
        assert_eq!(check(|s| s.cols = 0), Err(SheetError::Width));
        assert_eq!(check(|s| s.left = -1.0), Err(SheetError::Width));
        assert_eq!(check(|s| s.rows = 8), Err(SheetError::Height));
        assert_eq!(check(|s| s.rows = u32::MAX), Err(SheetError::Height));
        assert_eq!(check(|s| s.step_x = 60.0), Err(SheetError::Overlap));
        assert_eq!(check(|s| s.step_y = 38.0), Err(SheetError::Overlap));
        assert_eq!(check(|s| s.width = 39.9), Err(SheetError::TooSmall));
        assert_eq!(check(|s| s.height = f32::NAN), Err(SheetError::TooSmall));
        assert_eq!(check(|s| s.step_x = f32::NAN), Err(SheetError::Width));
        let smallest = Sheet { width: 40.0, height: 20.0, cols: 1, rows: 1, left: 0.0, top: 0.0, step_x: 0.0, step_y: 0.0 };
        assert_eq!((smallest.check(), smallest.capacity()), (Ok(()), 1), "krok bez znaczenia przy jednej naklejce");
        for (offset, ok) in [(20.0, true), (-20.0, true), (20.5, false), (f32::NAN, false)] {
            assert_eq!(LabelSettings { offset_y: offset, ..Default::default() }.offset_ok(), ok, "{offset}");
        }
    }

    #[test]
    fn liczba_stron() {
        assert_eq!([L7160.pages(0, 0), L7160.pages(0, 21), L7160.pages(0, 22), L7160.pages(4, 20), L7160.pages(20, 1)], [0, 1, 2, 2, 1]);
    }
}
