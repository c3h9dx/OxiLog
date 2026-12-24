//! Spoty DX Cluster: parser linii serwera, emisja spotu i referencja SOTA
//! (zmiana `add-dx-cluster`, design.md D2 i D3). Bez sieci i interfejsu.

use crate::band::band_for_freq;
use crate::refs::find_sota;
use crate::segments::{BandPlan, DIGI};
use crate::time::days_from_civil;

/// Spot DX: kto, gdzie i kiedy jest słyszany.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spot {
    /// Numer nadany przez [`SpotList`] (stały, gdy lista się zmienia); 0 poza listą.
    pub id: u64,
    /// Czas UTC w sekundach od 1970-01-01, z dokładnością do minuty.
    pub time: i64,
    /// Znak DX, wielkimi literami.
    pub dx_call: String,
    pub freq_hz: i64,
    pub band: Option<&'static str>,
    /// Emisja; [`DIGI`] to nieznana emisja cyfrowa. Poza listą tylko podana: w komentarzu, przez
    /// serwer albo przez WSJT-X. Brakującą ustala [`SpotList`] z częstotliwości.
    pub mode: Option<&'static str>,
    /// Skąd znana jest emisja.
    pub mode_source: ModeSource,
    /// Częstotliwość poza granicami pasma z karty QRG: spot jest ukryty. Ustawia [`SpotList`].
    pub outside: bool,
    /// Zgłaszający, bez przyrostków `-#` i `-@`.
    pub spotter: String,
    pub comment: String,
    /// Referencja SOTA z komentarza, wielkimi literami.
    pub sota_ref: Option<String>,
    /// Dane dodatkowe od serwera; większość tylko w formacie CC11 (add-cluster-cc11 D1).
    pub info: SpotInfo,
    /// Źródła spotu w kolejności nadejścia; ustawia program, parser zostawia puste
    /// (`improve-cluster-window`, D2; `add-wsjt-x-udp`, D3).
    pub sources: Vec<SpotSource>,
}

/// Pochodzenie emisji, od najpewniejszego (add-cluster-json D3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum ModeSource {
    /// Komentarz spotu albo WSJT-X.
    #[default]
    Stated,
    /// Źródło spotu, np. automat.
    Reported,
    /// Niedawne spoty tej stacji.
    Recent,
    /// Emisja od serwera, który nie podał, skąd ją zna.
    Unknown,
    /// Częstotliwość: emisja zmienia się razem z granicami pasm (add-band-segments D4).
    /// Ustawia [`SpotList`].
    Freq,
}

/// Dane stacji DX i zgłaszającego podane przez serwer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpotInfo {
    pub dx: StationInfo,
    pub de: StationInfo,
    /// Węzeł, na którym spot powstał.
    pub node: Option<String>,
    /// Dane dostępne tylko w formacie JSON.
    pub extra: SpotExtra,
}

/// Dane spotu z formatu JSON GoClustera (add-cluster-json D5).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpotExtra {
    /// Czy zgłosił człowiek; `false`: automat.
    pub human: Option<bool>,
    /// Skąd serwer ma spot, np. `RBN`.
    pub source: Option<String>,
    pub beacon: bool,
    pub report: Option<i64>,
    /// Prędkości CW z jednostką, np. `24 WPM`.
    pub cw_speeds: Vec<String>,
    /// Pewność znaku: `?`, `S`, `P`, `V`, `C` albo `B`.
    pub confidence: Option<char>,
    pub confidence_pct: Option<u8>,
    /// Ocena propagacji między operatorem a stacją DX.
    pub path: Option<PathClass>,
    /// Programy, np. `POTA`.
    pub events: Vec<String>,
    /// Częstotliwość zmierzona, gdy różni się od podanej.
    pub observed_hz: Option<i64>,
    pub club_rank: Option<ClubRank>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathClass {
    High,
    Medium,
    Low,
    Unlikely,
    Closed,
}

/// Miejsce na liście poszukiwanych Club Log: ogółem albo na paśmie i w emisji spotu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClubRank {
    pub rank: u32,
    pub world: bool,
}

impl SpotExtra {
    /// Raport z jednostką; decybele podają tylko automaty, a inny raport może być RST.
    pub fn report_text(&self) -> Option<String> {
        let report = self.report?;
        let db = matches!(self.source.as_deref(), Some("RBN" | "FT8" | "FT4" | "PSKREPORTER"));
        Some(if db { format!("{report} dB") } else { report.to_string() })
    }

    fn merge(&mut self, new: Self) -> bool {
        let list = |known: &mut Vec<String>, new: Vec<String>| {
            let changed = known.is_empty() && !new.is_empty();
            if changed {
                *known = new;
            }
            changed
        };
        let beacon = new.beacon && !self.beacon;
        self.beacon |= new.beacon;
        beacon
            | fill(&mut self.human, new.human)
            | fill(&mut self.source, new.source)
            | fill(&mut self.report, new.report)
            | list(&mut self.cw_speeds, new.cw_speeds)
            | fill(&mut self.confidence, new.confidence)
            | fill(&mut self.confidence_pct, new.confidence_pct)
            | fill(&mut self.path, new.path)
            | list(&mut self.events, new.events)
            | fill(&mut self.observed_hz, new.observed_hz)
            | fill(&mut self.club_rank, new.club_rank)
    }
}

/// Dane jednej stacji od serwera. Numerów krajów nie ma, bo DXSpider i GoCluster numerują je
/// inaczej.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StationInfo {
    pub grid: Option<Grid>,
    pub state: Option<String>,
    pub country: Option<String>,
    /// Kontynent, np. `EU`; tylko w formacie JSON.
    pub cont: Option<String>,
    pub cqz: Option<u8>,
    pub ituz: Option<u8>,
}

/// Lokator wielkimi literami; `approx`: wyliczony przez serwer (GoCluster pisze go małymi).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    pub text: String,
    pub approx: bool,
}

impl Grid {
    /// Lokator od czterech znaków: krótszy tekst to w spotach stan, np. `CA`.
    pub(crate) fn parse(s: &str) -> Option<Self> {
        let text = s.to_ascii_uppercase();
        (text.len() >= 4 && crate::logbook::is_maidenhead(&text)).then(|| Self { text, approx: s.starts_with(|c: char| c.is_ascii_lowercase()) })
    }
}

/// Uzupełnia puste pole; zwraca, czy coś się zmieniło.
fn fill<T>(known: &mut Option<T>, new: Option<T>) -> bool {
    let changed = known.is_none() && new.is_some();
    if changed {
        *known = new;
    }
    changed
}

impl StationInfo {
    /// Uzupełnia brakujące dane; dokładny lokator zastępuje przybliżony (add-cluster-cc11 D7).
    fn merge(&mut self, new: Self) -> bool {
        if self.grid.as_ref().is_some_and(|g| g.approx) && new.grid.as_ref().is_some_and(|g| !g.approx) {
            self.grid = None;
        }
        // Bez `||`: każde pole ma się uzupełnić.
        fill(&mut self.grid, new.grid)
            | fill(&mut self.state, new.state)
            | fill(&mut self.country, new.country)
            | fill(&mut self.cont, new.cont)
            | fill(&mut self.cqz, new.cqz)
            | fill(&mut self.ituz, new.ituz)
    }
}

/// Format, w którym serwer przysłał spot (add-cluster-cc11 D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpotFormat {
    /// `DX de …` albo odpowiedź `sh/dx`.
    Text,
    Cc11,
    /// Rekord GoClustera (`crate::cluster_json`).
    Json,
}

/// Skąd przyszedł spot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpotSource {
    /// Serwer DX Cluster o podanym numerze.
    Server(u32),
    /// Dekod z lokalnej instancji WSJT-X.
    Wsjtx,
}

impl Spot {
    /// Emisja do wpisania w QSO i ustawienia w radiu: nieznana emisja cyfrowa niczego nie zmienia
    /// (add-band-segments D5).
    pub fn exact_mode(&self) -> Option<&'static str> {
        self.mode.filter(|m| *m != DIGI)
    }

    fn apply_plan(&mut self, plan: &BandPlan) {
        if self.mode_source == ModeSource::Freq {
            self.mode = plan.mode(self.freq_hz);
        }
        self.outside = plan.is_outside(self.freq_hz);
    }

    /// Ten sam spot: ten sam znak DX, zgłaszający i czas, częstotliwość różna najwyżej o 1 kHz.
    /// Dekody WSJT-X o różnych przesunięciach to różne sygnały, więc dla nich częstotliwość
    /// musi być ta sama (`add-wsjt-x-udp`, D3).
    pub fn is_duplicate(&self, other: &Spot) -> bool {
        let wsjtx = self.sources.contains(&SpotSource::Wsjtx) || other.sources.contains(&SpotSource::Wsjtx);
        let tolerance = if wsjtx { 0 } else { 1000 };
        self.dx_call == other.dx_call
            && self.spotter == other.spotter
            && self.time == other.time
            && (self.freq_hz - other.freq_hz).abs() <= tolerance
    }
}

/// Linia serwera jako spot z formatem: `CC11^…`, `DX de …` albo wiersz odpowiedzi `sh/dx`
/// w formacie DXSpider.
/// `now` to bieżący czas UTC w sekundach (do daty spotu z samą godziną).
pub fn parse_line(line: &str, now: i64) -> Option<(Spot, SpotFormat)> {
    let line = line.trim();
    if let Some(rest) = line.strip_prefix("CC11^") {
        return Some((parse_cc11(rest)?, SpotFormat::Cc11));
    }
    let spot = if line.len() > 6 && line[..6].eq_ignore_ascii_case("DX de ") {
        parse_dx_de(&line[6..], now)
    } else {
        parse_show_dx(line)
    };
    Some((spot?, SpotFormat::Text))
}

/// Pola CC11 bez nagłówka (add-cluster-cc11 D1): kHz, DX, data, HHMMZ, komentarz, zgłaszający,
/// numery krajów DX i zgłaszającego, węzeł, ITU i CQ DX, ITU i CQ zgłaszającego, a dalej stany,
/// kraje i lokatory, po dwa w tej samej kolejności. Pola po zgłaszającym mogą nie istnieć.
fn parse_cc11(rest: &str) -> Option<Spot> {
    let fields: Vec<&str> = rest.split('^').map(str::trim).collect();
    let &[khz, call, day, hour, comment, spotter, ref more @ ..] = fields.as_slice() else { return None };
    // `^` w komentarzu przesuwa pola, więc zamiast numeru kraju wypada znak albo tekst.
    if !more.iter().take(2).all(|f| f.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let (h, m) = hhmm(hour)?;
    let time = date(day)? * 86_400 + i64::from(h) * 3600 + i64::from(m) * 60;
    // Odstępy jak w zwykłym tekście, żeby komentarze tego samego spotu dały się porównać.
    let comment = comment.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut spot = build(time, khz, call, &comment, without_ssid(spotter))?;
    let text = |n: usize| more.get(n).filter(|f| !f.is_empty()).map(|f| (*f).to_owned());
    let zone = |n: usize, max: u8| more.get(n)?.parse().ok().filter(|z| (1..=max).contains(z));
    let station = |ituz: usize, cqz: usize, texts: usize| StationInfo {
        grid: more.get(texts + 4).and_then(|g| Grid::parse(g)),
        state: text(texts).map(|s| s.to_uppercase()),
        country: text(texts + 2),
        cont: None,
        cqz: zone(cqz, 40),
        ituz: zone(ituz, 90),
    };
    spot.info = SpotInfo { dx: station(3, 4, 7), de: station(5, 6, 8), node: text(2), extra: SpotExtra::default() };
    Some(spot)
}

/// Zgłaszający bez numeru sesji: GoCluster podaje `VE7XYZ-12`, a DXSpider sam `VE7XYZ`.
pub(crate) fn without_ssid(spotter: &str) -> &str {
    let spotter = without_mark(spotter);
    match spotter.rsplit_once('-') {
        Some((call, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => call,
        _ => spotter,
    }
}

/// Zgłaszający bez przyrostka automatu `-#` albo `-@`.
fn without_mark(spotter: &str) -> &str {
    spotter.strip_suffix("-#").or_else(|| spotter.strip_suffix("-@")).unwrap_or(spotter)
}

/// `<zgłaszający>: <kHz> <znak> <komentarz> <HHMM>Z [<lokator>]`
fn parse_dx_de(rest: &str, now: i64) -> Option<Spot> {
    let (spotter, rest) = rest.split_once(':')?;
    let words: Vec<&str> = rest.split_whitespace().collect();
    // Czas to ostatnie słowo HHMMZ; po nim może być lokator albo stan zgłaszającego.
    let t = words.iter().rposition(|w| hhmm(w).is_some())?;
    if t < 2 {
        return None;
    }
    let (h, m) = hhmm(words[t])?;
    let mut time = now.div_euclid(86_400) * 86_400 + i64::from(h) * 3600 + i64::from(m) * 60;
    // Godzina z przyszłości (o więcej niż 5 min) to spot sprzed północy.
    if time > now + 300 {
        time -= 86_400;
    }
    let mut spot = build(time, words[0], words[1], &words[2..t].join(" "), spotter)?;
    // Strefy CQ i ITU w tym miejscu nie da się odróżnić, więc liczy się tylko lokator.
    spot.info.de.grid = words.get(t + 1).and_then(|w| Grid::parse(w));
    Some(spot)
}

/// `<kHz> <znak> <DD-Mmm-RRRR> <HHMM>Z <komentarz> <<zgłaszający>>`
fn parse_show_dx(line: &str) -> Option<Spot> {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() < 5 {
        return None;
    }
    let spotter = words.last()?.strip_prefix('<')?.strip_suffix('>')?;
    let days = date(words[2])?;
    let (h, m) = hhmm(words[3])?;
    let time = days * 86_400 + i64::from(h) * 3600 + i64::from(m) * 60;
    build(time, words[0], words[1], &words[4..words.len() - 1].join(" "), spotter)
}

pub(crate) fn build(time: i64, khz: &str, call: &str, comment: &str, spotter: &str) -> Option<Spot> {
    let freq_hz = khz_to_hz(khz)?;
    let dx_call = callsign(call)?;
    let spotter = without_mark(spotter.trim());
    // Zgłaszającym bywa też usługa (np. SOTAWATCH), więc cyfra nie jest wymagana.
    let spotter = spotter.to_ascii_uppercase();
    if spotter.is_empty() || spotter.len() > 20 || !spotter.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'/' || b == b'-') {
        return None;
    }
    let comment = comment.trim().to_owned();
    Some(Spot {
        id: 0,
        time,
        dx_call,
        freq_hz,
        band: band_for_freq(freq_hz),
        mode: mode_from_comment(&comment),
        mode_source: ModeSource::Stated,
        outside: false,
        spotter,
        sota_ref: find_sota(&comment),
        comment,
        info: SpotInfo::default(),
        sources: Vec::new(),
    })
}

/// `14025.0` (kHz z kropką dziesiętną) → Hz.
fn khz_to_hz(s: &str) -> Option<i64> {
    if !s.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return None;
    }
    let khz: f64 = s.parse().ok()?;
    (khz > 0.0 && khz < 1e9).then(|| (khz * 1000.0).round() as i64)
}

/// Znak stacji: litery, cyfry i `/`, co najmniej jedna litera i jedna cyfra.
fn callsign(s: &str) -> Option<String> {
    let s = s.to_ascii_uppercase();
    let ok = (3..=20).contains(&s.len())
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'/')
        && s.bytes().any(|b| b.is_ascii_digit())
        && s.bytes().any(|b| b.is_ascii_alphabetic());
    ok.then_some(s)
}

/// `1234Z` → (12, 34).
fn hhmm(w: &str) -> Option<(u32, u32)> {
    let d = w.strip_suffix(['Z', 'z'])?;
    if d.len() != 4 || !d.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (h, m) = (d[..2].parse().ok()?, d[2..].parse().ok()?);
    (h < 24 && m < 60).then_some((h, m))
}

/// `18-Dec-2026` → dni od 1970-01-01.
fn date(w: &str) -> Option<i64> {
    let mut it = w.split('-');
    let (d, mon, y) = (it.next()?, it.next()?, it.next()?);
    const MONTHS: [&str; 12] = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"];
    let m = MONTHS.iter().position(|x| x.eq_ignore_ascii_case(mon))? as u32 + 1;
    let (d, y): (u32, i64) = (d.parse().ok()?, y.parse().ok()?);
    (it.next().is_none() && (1..=31).contains(&d) && y > 1900).then(|| days_from_civil(y, m, d))
}

/// Pierwsza nazwa emisji w komentarzu jako osobne słowo; USB i LSB to SSB.
pub fn mode_from_comment(comment: &str) -> Option<&'static str> {
    comment.split(|c: char| !c.is_ascii_alphanumeric()).find_map(|w| {
        Some(match w.to_ascii_uppercase().as_str() {
            "CW" => "CW",
            "SSB" | "USB" | "LSB" => "SSB",
            "FT8" => "FT8",
            "FT4" => "FT4",
            "RTTY" => "RTTY",
            "PSK31" => "PSK31",
            "JT65" => "JT65",
            "FM" => "FM",
            "AM" => "AM",
            _ => return None,
        })
    })
}

/// Pole, przez które spotu nie można wysłać (add-cluster-spotting D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpotError {
    Call,
    /// Brak częstotliwości albo częstotliwość poza pasmami krótkofalarskimi.
    Freq,
    /// Znak inny niż drukowalny ASCII; koniec linii dopisałby serwerowi drugie polecenie.
    Comment,
}

/// Komentarz spotu: emisja i niepuste referencje, każda po nazwie programu, np.
/// `CW SOTA OK/KR-001` (add-cluster-spotting D4).
pub fn spot_comment<'a>(mode: &'a str, refs: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    let refs = refs.into_iter().filter(|(_, reference)| !reference.trim().is_empty());
    let words = std::iter::once(mode).chain(refs.flat_map(|(programme, reference)| [programme, reference]));
    words.map(str::trim).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// Polecenie `dx <kHz> <znak> <komentarz>` bez końca linii albo pierwsze błędne pole.
pub fn spot_line(call: &str, freq_hz: Option<i64>, comment: &str) -> Result<String, SpotError> {
    let call = callsign(call.trim()).ok_or(SpotError::Call)?;
    let freq_hz = freq_hz.filter(|hz| band_for_freq(*hz).is_some()).ok_or(SpotError::Freq)?;
    let comment = comment.trim();
    if !comment.bytes().all(|b| b == b' ' || b.is_ascii_graphic()) {
        return Err(SpotError::Comment);
    }
    let tenths = (freq_hz + 50) / 100;
    Ok(format!("dx {}.{} {call} {comment}", tenths / 10, tenths % 10).trim_end().to_owned())
}

/// Lista spotów od najnowszych: bez duplikatów, z ostatnich [`SpotList::MAX_AGE`] sekund,
/// najwyżej [`SpotList::MAX_LEN`] (dx-cluster, „Lista spotów”).
#[derive(Debug, Clone, Default)]
pub struct SpotList {
    spots: Vec<Spot>,
    next_id: u64,
    plan: BandPlan,
    /// Spoty ze zmienioną emisją albo referencją SOTA, dla [`SpotList::take_updated`].
    updated: Vec<u64>,
}

impl SpotList {
    pub const MAX_AGE: i64 = 60 * 60;
    pub const MAX_LEN: usize = 1000;

    /// Spoty od najnowszych.
    pub fn spots(&self) -> &[Spot] {
        &self.spots
    }

    pub fn is_empty(&self) -> bool {
        self.spots.is_empty()
    }

    /// Nowe granice pasm: emisja z częstotliwości i ukrycie wszystkich spotów z listy od nowa.
    /// Zwraca, czy granice się zmieniły.
    pub fn set_plan(&mut self, plan: BandPlan) -> bool {
        if self.plan == plan {
            return false;
        }
        self.plan = plan;
        for spot in &mut self.spots {
            spot.apply_plan(&self.plan);
        }
        true
    }

    pub fn plan(&self) -> &BandPlan {
        &self.plan
    }

    /// Dodaje spot, jeśli nie jest duplikatem ani za stary; zwraca, czy lista się zmieniła.
    pub fn add(&mut self, mut spot: Spot, now: i64) -> bool {
        let mut changed = self.expire(now);
        if spot.time < now - Self::MAX_AGE {
            return changed;
        }
        if let Some(known) = self.spots.iter_mut().find(|s| s.is_duplicate(&spot)) {
            // Ten sam spot z innego serwera: dopisanie źródła (D2) i brakujących danych
            // (add-cluster-cc11 D7).
            let before = (known.mode, known.mode_source, known.sota_ref.clone());
            if spot.comment.len() > known.comment.len() && spot.comment.starts_with(&known.comment) {
                known.comment = spot.comment;
                known.sota_ref = spot.sota_ref;
                // Emisja ze skróconego komentarza już się nie liczy, a od serwera zostaje.
                if known.mode_source == ModeSource::Stated {
                    known.mode_source = ModeSource::Freq;
                }
                changed = true;
            }
            // Pewniejsze źródło emisji wygrywa niezależnie od kolejności (add-cluster-json D4).
            if spot.mode.is_some() && spot.mode_source < known.mode_source {
                (known.mode, known.mode_source) = (spot.mode, spot.mode_source);
            }
            known.apply_plan(&self.plan);
            if before != (known.mode, known.mode_source, known.sota_ref.clone()) {
                self.updated.push(known.id);
                changed = true;
            }
            changed |= known.info.dx.merge(spot.info.dx) | known.info.de.merge(spot.info.de) | fill(&mut known.info.node, spot.info.node) | known.info.extra.merge(spot.info.extra);
            for src in spot.sources {
                if !known.sources.contains(&src) {
                    known.sources.push(src);
                    changed = true;
                }
            }
        } else {
            // Odpowiedź `sh/dx` przychodzi od najnowszych, więc miejsce wynika z czasu, nie z kolejności.
            self.next_id += 1;
            spot.id = self.next_id;
            if spot.mode.is_none() {
                spot.mode_source = ModeSource::Freq;
            }
            spot.apply_plan(&self.plan);
            let at = self.spots.partition_point(|s| s.time > spot.time);
            self.spots.insert(at, spot);
            self.spots.truncate(Self::MAX_LEN);
            changed = true;
        }
        changed
    }

    /// Numery spotów, które po uzupełnieniu mają inną emisję albo referencję SOTA; oddaje je raz.
    pub fn take_updated(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.updated)
    }

    /// Usuwa wszystkie spoty; licznik numerów i granice pasm zostają (add-cluster-clear-menu D1).
    pub fn clear(&mut self) {
        self.spots.clear();
    }

    pub fn get(&self, id: u64) -> Option<&Spot> {
        self.spots.iter().find(|s| s.id == id)
    }

    /// Usuwa spoty starsze niż [`SpotList::MAX_AGE`]; zwraca, czy coś usunął.
    pub fn expire(&mut self, now: i64) -> bool {
        let before = self.spots.len();
        self.spots.retain(|s| s.time >= now - Self::MAX_AGE);
        self.spots.len() != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::{format_utc, parse_utc};

    fn at(s: &str) -> i64 {
        parse_utc(s).unwrap()
    }

    const NOW: &str = "2026-12-18T12:50:00Z";

    /// Sam spot, bez formatu.
    fn parse_line(line: &str, now: i64) -> Option<Spot> {
        super::parse_line(line, now).map(|(spot, _)| spot)
    }

    /// Przykładowe sesje w formatach poszczególnych serwerów (`testdata/cluster`).
    fn spots(text: &str) -> Vec<Spot> {
        text.lines().filter_map(|l| parse_line(l, at(NOW))).collect()
    }

    #[test]
    fn nowy_spot() {
        let s = parse_line("DX de SP9XYZ:    14025.0  DL1ABC       CW up 1          1234Z", at(NOW)).unwrap();
        assert_eq!(s.dx_call, "DL1ABC");
        assert_eq!(s.freq_hz, 14_025_000);
        assert_eq!(s.band, Some("20M"));
        assert_eq!(s.spotter, "SP9XYZ");
        assert_eq!(format_utc(s.time), "2026-12-18T12:34:00Z");
        assert_eq!(s.comment, "CW up 1");
        assert_eq!(s.mode, Some("CW"));
        assert_eq!(s.sota_ref, None);
    }

    #[test]
    fn spot_aktywacji_sota() {
        let s = parse_line("DX de SOTAWATCH:  14062.0  OK1ABC/P     SOTA OK/KR-001 CW              1244Z", at(NOW)).unwrap();
        assert_eq!(s.dx_call, "OK1ABC/P");
        assert_eq!(s.sota_ref.as_deref(), Some("OK/KR-001"));
        assert_eq!(s.mode, Some("CW"));
    }

    #[test]
    fn dxspider() {
        let s = spots(include_str!("../testdata/cluster/dxspider.txt"));
        let calls: Vec<&str> = s.iter().map(|s| s.dx_call.as_str()).collect();
        assert_eq!(calls, ["DL1ABC", "JA1NUT", "ZS6CCY", "PY2XYZ", "DL1ABC", "OK1XYZ/P"], "powitanie, ogłoszenia, WWV i zachęta nie są spotami");
        assert_eq!(s[1].spotter, "OH6BG", "bez przyrostka -#");
        assert_eq!(s[2].spotter, "DL8AAM", "bez przyrostka -@");
        assert_eq!(s[2].mode, Some("FT8"));
        assert_eq!(s[2].comment, "FT8 -12dB from KG33", "lokator po czasie nie należy do komentarza");
        assert_eq!(s[3].mode, Some("SSB"), "USB to SSB");
        // Odpowiedź sh/dx: data z linii.
        assert_eq!(format_utc(s[4].time), "2026-12-18T12:30:00Z");
        assert_eq!(s[4].spotter, "SP9XYZ");
        assert_eq!(s[4].comment, "CW up 1");
        assert_eq!(s[5].freq_hz, 7_012_500);
        assert_eq!(s[5].sota_ref.as_deref(), Some("OK/KR-001"));
        assert_eq!(s[5].mode, None, "bez nazwy emisji w komentarzu; ustala ją lista");
    }

    #[test]
    fn arcluster() {
        let s = spots(include_str!("../testdata/cluster/arcluster.txt"));
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].dx_call.as_str(), s[0].spotter.as_str(), s[0].band), ("JA1XYZ", "W3LPL", Some("40M")));
        assert_eq!(s[1].comment, "", "spot bez komentarza");
        assert_eq!(s[1].mode, None);
    }

    #[test]
    fn cccluster() {
        let s = spots(include_str!("../testdata/cluster/cccluster.txt"));
        assert_eq!(s.len(), 3);
        assert_eq!(s[0].mode, Some("FT8"));
        assert_eq!(s[0].comment, "FT8 -12dB from PM95 1234Hz");
        assert_eq!((s[1].band, s[1].mode), (Some("30M"), Some("CW")));
        assert_eq!((s[2].band, s[2].spotter.as_str()), (Some("6M"), "VE7CC"));
    }

    #[test]
    fn cluster_sota() {
        let s = spots(include_str!("../testdata/cluster/sota.txt"));
        let refs: Vec<_> = s.iter().map(|s| s.sota_ref.as_deref()).collect();
        assert_eq!(refs, [Some("OK/KR-001"), Some("SP/BZ-001"), Some("HB/VS-123")]);
        assert_eq!(s[1].mode, Some("SSB"));
        assert_eq!(s[2].dx_call, "HB9/DL1ABC/P");
        assert_eq!(s[2].mode, Some("CW"), "emisja małymi literami");
    }

    #[test]
    fn przejscie_przez_polnoc() {
        let s = parse_line("DX de SP9XYZ:  14025.0  DL1ABC  CW  2358Z", at("2026-12-18T00:02:00Z")).unwrap();
        assert_eq!(format_utc(s.time), "2026-12-17T23:58:00Z");
        // Zegar serwera trochę przed naszym: to wciąż dzisiaj.
        let s = parse_line("DX de SP9XYZ:  14025.0  DL1ABC  CW  1253Z", at(NOW)).unwrap();
        assert_eq!(format_utc(s.time), "2026-12-18T12:53:00Z");
    }

    #[test]
    fn linie_ktore_nie_sa_spotami() {
        for l in [
            "",
            "DX de SP9XYZ: hello",
            "DX de SP9XYZ:    14025.0  DL1ABC       CW up 1",
            "DX de SP9XYZ:    abc  DL1ABC       CW  1234Z",
            "DX de SP9XYZ:    14025.0  ------       CW  1234Z",
            "To ALL de SP5ABC: QRX 1234Z",
            "SP9XYZ de SR9DXC 18-Dec-2026 1236Z dxspider >",
        ] {
            assert_eq!(parse_line(l, at(NOW)), None, "{l:?}");
        }
    }

    // ---- CC11 (add-cluster-cc11) ----

    const CC11: &str = "CC11^14062.0^OK1ABC/P^18-Dec-2026^1234Z^CW SOTA OK/KR-001 POTA OK-0012^SP9ABC^503^269^W1NODE^28^15^29^16^^^Czech Republic^Poland^JN89^KN09";

    fn grid(text: &str, approx: bool) -> Option<Grid> {
        Some(Grid { text: text.into(), approx })
    }

    /// Układ DXSpidera i GoClustera, wszystkie pola.
    #[test]
    fn cc11() {
        let (s, format) = super::parse_line(CC11, at(NOW)).unwrap();
        assert_eq!(format, SpotFormat::Cc11);
        assert_eq!((s.dx_call.as_str(), s.freq_hz, s.band, s.spotter.as_str()), ("OK1ABC/P", 14_062_000, Some("20M"), "SP9ABC"));
        assert_eq!(format_utc(s.time), "2026-12-18T12:34:00Z");
        assert_eq!((s.mode, s.sota_ref.as_deref(), s.comment.as_str()), (Some("CW"), Some("OK/KR-001"), "CW SOTA OK/KR-001 POTA OK-0012"));
        let station = |country: &str, ituz, cqz, grid| StationInfo { grid, state: None, country: Some(country.into()), cont: None, cqz: Some(cqz), ituz: Some(ituz) };
        assert_eq!(s.info, SpotInfo {
            dx: station("Czech Republic", 28, 15, grid("JN89", false)),
            de: station("Poland", 29, 16, grid("KN09", false)),
            node: Some("W1NODE".into()),
            extra: SpotExtra::default(),
        });

        let go = "CC11^14000.0^K1ABC^ 1-Jan-2027^0000Z^CW hello^VE7XYZ-12^291^1^N2WQ-2^8^5^2^3^MA^BC^United States^Canada^FN42^cn89";
        let s = parse_line(go, at(NOW)).unwrap();
        assert_eq!((format_utc(s.time).as_str(), s.spotter.as_str()), ("2027-01-01T00:00:00Z", "VE7XYZ"));
        assert_eq!((s.info.dx.state.as_deref(), s.info.de.state.as_deref(), s.info.node.as_deref()), (Some("MA"), Some("BC"), Some("N2WQ-2")));
        assert_eq!((s.info.dx.grid, s.info.de.grid), (grid("FN42", false), grid("CN89", true)), "małe litery: lokator wyliczony");
        assert_eq!((s.info.dx.ituz, s.info.dx.cqz, s.info.de.ituz, s.info.de.cqz), (Some(8), Some(5), Some(2), Some(3)));
    }

    #[test]
    fn cc11_bez_czesci_pol() {
        let head = "CC11^14062.0^OK1ABC/P^18-Dec-2026^1234Z^CW^SP9ABC";
        for tail in ["", "^503^269", "^^^^^^^^^^^^^", "^503^269^^0^41^x^^^^^^JN8^zz99^dalej"] {
            let s = parse_line(&format!("{head}{tail}"), at(NOW)).unwrap_or_else(|| panic!("{tail}"));
            assert_eq!((s.spotter.as_str(), s.info), ("SP9ABC", SpotInfo::default()), "{tail}");
        }
        for (spotter, expected) in [("DL8LAS-#", "DL8LAS"), ("DL8LAS-2-#", "DL8LAS"), ("SP9ABC-2", "SP9ABC"), ("SOTAWATCH", "SOTAWATCH")] {
            let s = parse_line(&format!("CC11^14062.0^OK1ABC^18-Dec-2026^1234Z^^{spotter}^1^2"), at(NOW)).unwrap();
            assert_eq!((s.spotter.as_str(), s.comment.as_str()), (expected, ""));
        }
    }

    #[test]
    fn cc11_uszkodzony() {
        for l in [
            "CC11^14062.0^OK1ABC/P",
            "CC11^",
            "CC11^14062.0^OK1ABC^18-Dec-2026^1234^CW^SP9ABC^1^2",
            "CC11^14062.0^OK1ABC^18-Xxx-2026^1234Z^CW^SP9ABC^1^2",
            "CC11^14062.0^OK1ABC^18-Dec-2026^1234Z^CW^up 2^SP9ABC^1^2^NODE",
            // Reszta komentarza wygląda jak nazwa zgłaszającego.
            "CC11^14062.0^OK1ABC^18-Dec-2026^1234Z^CW^up^SP9ABC^1^2^NODE",
        ] {
            assert_eq!(parse_line(l, at(NOW)), None, "{l}");
        }
    }

    /// Po godzinie w zwykłym tekście może stać lokator, strefa albo stan.
    #[test]
    fn slowo_po_godzinie() {
        for (word, expected) in [("JO90", grid("JO90", false)), ("JO90XA", grid("JO90XA", false)), ("15", None), ("CA", None), ("MA", None), ("", None)] {
            let line = format!("DX de SP9XYZ:    14025.0  DL1ABC       CW up 1                        1234Z {word}");
            let (s, format) = super::parse_line(&line, at(NOW)).unwrap();
            assert_eq!((s.info, format), (SpotInfo { de: StationInfo { grid: expected, ..Default::default() }, ..Default::default() }, SpotFormat::Text), "{word}");
        }
    }

    const FULL: &str = "CC11^14062.0^OK1ABC/P^18-Dec-2026^1234Z^QRP portable  up 5 SOTA OK/KR-001^SP9ABC-2^503^269^W1NODE^28^15^28^15^^^Czech Republic^Poland^JN89^kn09";
    const SHORT: &str = "DX de SP9ABC:    14062.0  OK1ABC/P     QRP portable up 5 SOTA OK/KR-0 1234Z KN09";

    fn from(line: &str, server: u32) -> Spot {
        Spot { sources: vec![SpotSource::Server(server)], ..parse_line(line, at(NOW)).unwrap() }
    }

    /// Ten sam spot w dwóch formatach: jeden wpis i te same dane w obu kolejnościach.
    #[test]
    fn laczenie_danych() {
        let now = at(NOW);
        for (lines, updated) in [([SHORT, FULL], true), ([FULL, SHORT], false)] {
            let mut l = SpotList::default();
            assert!(l.add(from(lines[0], 1), now));
            assert_eq!(l.spots()[0].sota_ref.is_none(), updated);
            assert!(l.add(from(lines[1], 2), now));
            let [s] = l.spots() else { panic!("{:?}", l.spots()) };
            assert_eq!((s.comment.as_str(), s.sota_ref.as_deref()), ("QRP portable up 5 SOTA OK/KR-001", Some("OK/KR-001")));
            assert_eq!((s.mode, s.mode_source), (Some("CW"), ModeSource::Freq), "emisja nadal z częstotliwości");
            assert_eq!((&s.info.dx.grid, &s.info.de.grid), (&grid("JN89", false), &grid("KN09", false)), "dokładny zastępuje wyliczony");
            assert_eq!((s.info.node.as_deref(), s.info.dx.country.as_deref()), (Some("W1NODE"), Some("Czech Republic")));
            assert_eq!(s.sources, [SpotSource::Server(1), SpotSource::Server(2)]);
            let id = s.id;
            assert_eq!(l.take_updated(), if updated { vec![id] } else { vec![] });
            assert!(l.take_updated().is_empty());
            assert!(!l.add(from(SHORT, 1), now) && !l.add(from(FULL, 2), now), "nic nowego");
        }
    }

    #[test]
    fn laczenie_komentarzy() {
        let now = at(NOW);
        let line = |comment: &str| format!("DX de SP9ABC: 14205.0 OK1ABC {comment} 1234Z");
        let merged = |first: &str, second: &str| {
            let mut l = SpotList::default();
            l.add(from(&line(first), 1), now);
            l.add(from(&line(second), 2), now);
            (l.spots()[0].comment.clone(), l.spots()[0].mode)
        };
        assert_eq!(merged("tnx", "CW up 1"), ("tnx".into(), Some("CW")), "inny komentarz nie zastępuje, a podana emisja tak");
        assert_eq!(merged("", "FT8 -10"), ("FT8 -10".into(), Some("FT8")));
        assert_eq!(merged("tnx AM", "tnx AMATEUR"), ("tnx AMATEUR".into(), Some("SSB")), "ucięte słowo nie jest emisją");
    }

    #[test]
    fn duplikaty() {
        let a = parse_line("DX de SP9XYZ: 14025.0 DL1ABC CW 1234Z", at(NOW)).unwrap();
        let b = parse_line("DX de SP9XYZ: 14025.8 DL1ABC up 2 1234Z", at(NOW)).unwrap();
        let c = parse_line("DX de SP9XYZ: 14027.0 DL1ABC CW 1234Z", at(NOW)).unwrap();
        let d = parse_line("DX de SP5ABC: 14025.0 DL1ABC CW 1234Z", at(NOW)).unwrap();
        assert!(a.is_duplicate(&b));
        assert!(!a.is_duplicate(&c), "inna częstotliwość");
        assert!(!a.is_duplicate(&d), "inny zgłaszający");
    }

    fn spot(call: &str, time: i64) -> Spot {
        Spot {
            id: 0,
            time,
            dx_call: call.into(),
            freq_hz: 14_025_000,
            band: Some("20M"),
            mode: None,
            mode_source: ModeSource::Stated,
            outside: false,
            spotter: "SP9XYZ".into(),
            comment: String::new(),
            sota_ref: None,
            info: SpotInfo::default(),
            sources: Vec::new(),
        }
    }

    #[test]
    fn lista_od_najnowszych_bez_duplikatow() {
        let now = at(NOW);
        let mut l = SpotList::default();
        assert!(l.add(spot("DL1ABC", now - 120), now));
        assert!(l.add(spot("OK1ABC", now - 60), now));
        assert!(l.add(spot("G4ABC", now - 600), now), "starszy spot z sh/dx trafia na swoje miejsce");
        assert!(!l.add(spot("DL1ABC", now - 120), now), "duplikat");
        let calls: Vec<&str> = l.spots().iter().map(|s| s.dx_call.as_str()).collect();
        assert_eq!(calls, ["OK1ABC", "DL1ABC", "G4ABC"]);
        let ok = l.spots()[0].id;
        l.add(spot("SP1ABC", now - 30), now);
        assert_eq!(l.get(ok).unwrap().dx_call, "OK1ABC", "numer spotu nie zmienia się, gdy dochodzą nowe");
    }

    #[test]
    fn zrodla_spotu() {
        let now = at(NOW);
        let mut l = SpotList::default();
        let from = |src: u32| Spot { sources: vec![SpotSource::Server(src)], ..spot("DL1ABC", now - 120) };
        assert!(l.add(from(2), now));
        assert!(l.add(Spot { freq_hz: 14_025_200, ..from(1) }, now), "ten sam spot z drugiego serwera zmienia wiersz");
        assert!(!l.add(from(2), now), "ponowny spot z tego samego serwera niczego nie zmienia");
        assert_eq!(l.spots().len(), 1);
        assert_eq!(l.spots()[0].sources, [SpotSource::Server(2), SpotSource::Server(1)]);
        assert!(l.add(Spot { sources: vec![SpotSource::Server(1)], ..spot("OK1ABC", now - 60) }, now));
        assert_eq!(l.spots()[0].sources, [SpotSource::Server(1)], "inny spot ma jedno źródło");
    }

    #[test]
    fn dekody_wsjtx_o_roznych_przesunieciach() {
        let now = at(NOW);
        let mut l = SpotList::default();
        let wsjtx = |hz: i64| Spot { freq_hz: hz, sources: vec![SpotSource::Wsjtx], ..spot("JA1ABC", now - 60) };
        assert!(l.add(wsjtx(14_075_250), now));
        assert!(l.add(wsjtx(14_075_600), now), "inny sygnał w tolerancji spotu TCP zostaje osobnym wierszem");
        assert!(!l.add(wsjtx(14_075_250), now), "kolejny dekod tego samego sygnału w tej samej minucie");
        assert_eq!(l.spots().len(), 2);
    }

    #[test]
    fn stare_spoty() {
        let now = at(NOW);
        let mut l = SpotList::default();
        assert!(!l.add(spot("DL1ABC", now - 61 * 60), now), "spot sprzed 61 minut nie wchodzi na listę");
        l.add(spot("OK1ABC", now - 59 * 60), now);
        assert!(!l.expire(now));
        assert!(l.expire(now + 120), "po dwóch minutach ma już 61 minut");
        assert!(l.is_empty());
    }

    #[test]
    fn limit_listy() {
        let now = at(NOW);
        let mut l = SpotList::default();
        for i in 0..1100 {
            l.add(Spot { freq_hz: 7_000_000 + i * 2000, ..spot(&format!("DL{i}A"), now - 3000 + i) }, now);
        }
        assert_eq!(l.spots().len(), SpotList::MAX_LEN);
        assert_eq!(l.spots()[0].dx_call, "DL1099A", "zostają najnowsze");
    }

    /// Emisja spotu z listy przy domyślnych granicach pasm.
    fn listed_mode(comment: &str, freq_hz: i64) -> Option<&'static str> {
        let now = at(NOW);
        let line = format!("DX de SP9XYZ: {:.1} DL1ABC {comment} 1249Z", freq_hz as f64 / 1000.0);
        let mut l = SpotList::default();
        assert!(l.add(parse_line(&line, now).unwrap(), now));
        l.spots()[0].mode
    }

    #[test]
    fn emisja() {
        assert_eq!(listed_mode("FT8 -12dB", 14_074_000), Some("FT8"));
        assert_eq!(listed_mode("", 14_205_000), Some("SSB"));
        assert_eq!(listed_mode("tnx", 14_025_000), Some("CW"));
        assert_eq!(listed_mode("", 7_074_000), Some("FT8"), "typowa częstotliwość w segmencie fonii");
        assert_eq!(listed_mode("SSB 59", 7_075_000), Some("SSB"), "komentarz ma pierwszeństwo");
        assert_eq!(listed_mode("USB 59", 7_150_000), Some("SSB"));
        assert_eq!(listed_mode("lsb", 3_700_000), Some("SSB"));
        assert_eq!(listed_mode("RTTY contest", 14_085_000), Some("RTTY"));
        assert_eq!(listed_mode("", 14_085_000), Some(DIGI));
        assert_eq!(listed_mode("SSB", 14_025_000), Some("SSB"), "komentarz ma pierwszeństwo");
        assert_eq!(listed_mode("CQ", 432_200_000), None, "pasmo spoza tabeli");
        assert_eq!(listed_mode("CWT", 14_090_000), Some(DIGI), "tylko całe słowa");
    }

    #[test]
    fn komentarz_wysylanego_spotu() {
        let all = [("SOTA", "SP/BZ-001"), ("POTA", " PL-0001 "), ("WWFF", ""), ("IOTA", "EU-024")];
        assert_eq!(spot_comment("SSB", all), "SSB SOTA SP/BZ-001 POTA PL-0001 IOTA EU-024");
        assert_eq!(spot_comment(" CW ", [("SOTA", " ")]), "CW");
        assert_eq!(spot_comment("", [("WWFF", "SPFF-0001")]), "WWFF SPFF-0001");
        assert_eq!(spot_comment("", []), "");
        // Własny parser odczytuje z podpowiedzi tę samą emisję i referencję.
        let comment = spot_comment("CW", [("SOTA", "OK/KR-001")]);
        let s = parse_line(&format!("DX de SP9XYZ:  14062.0  OK1ABC/P  {comment}  1249Z"), at(NOW)).unwrap();
        assert_eq!((s.mode, s.sota_ref.as_deref(), s.comment.as_str()), (Some("CW"), Some("OK/KR-001"), "CW SOTA OK/KR-001"));
    }

    #[test]
    fn linia_wysylanego_spotu() {
        let line = |hz: i64, comment: &str| spot_line(" ok1abc/p ", Some(hz), comment);
        assert_eq!(line(14_062_000, "CW SOTA OK/KR-001").unwrap(), "dx 14062.0 OK1ABC/P CW SOTA OK/KR-001");
        assert_eq!(line(14_062_049, "").unwrap(), "dx 14062.0 OK1ABC/P", "pusty komentarz");
        assert_eq!(line(14_062_050, " ").unwrap(), "dx 14062.1 OK1ABC/P");
        assert_eq!(line(7_029_960, "up 1").unwrap(), "dx 7030.0 OK1ABC/P up 1");
        for call in ["", "ABC", "123", "OK1 ABC", "OK1ABC\r\n", "OK1ABĆ"] {
            // Odstępy na końcach są obcinane, więc sam koniec linii po znaku nie szkodzi.
            let expected = if call.trim() == "OK1ABC" { Ok("dx 14062.0 OK1ABC".to_owned()) } else { Err(SpotError::Call) };
            assert_eq!(spot_line(call, Some(14_062_000), ""), expected, "{call:?}");
        }
        for hz in [None, Some(0), Some(-7_030_000), Some(14_500_000)] {
            assert_eq!(spot_line("OK1ABC", hz, ""), Err(SpotError::Freq), "{hz:?}");
        }
        for comment in ["głośno", "CW\r\nbye", "CW\ttnx", "CW\u{7f}!", "CW\u{ff}!"] {
            assert_eq!(line(14_062_000, comment), Err(SpotError::Comment), "{comment:?}");
        }
    }

    /// add-cluster-clear-menu 1.1: nowe numery po czyszczeniu, te same granice, spot może wrócić.
    #[test]
    fn czyszczenie_listy() {
        let now = at(NOW);
        let mut l = SpotList::default();
        let plan = BandPlan::with([("40M", [7_000_000, 7_040_000, 7_050_000, 7_300_000].into())]);
        l.set_plan(plan.clone());
        let known = Spot { freq_hz: 7_055_000, mode: None, ..spot("DL1ABC", now - 600) };
        assert!(l.add(known.clone(), now) && l.add(spot("OK1XYZ", now - 60), now));
        let last = l.spots().iter().map(|s| s.id).max().unwrap();

        l.clear();
        assert!(l.is_empty() && l.get(last).is_none());
        assert_eq!(l.plan(), &plan);
        assert!(l.add(known, now), "ten sam spot wraca");
        assert_eq!((l.spots().len(), l.spots()[0].dx_call.as_str(), l.spots()[0].mode), (1, "DL1ABC", Some("SSB")));
        assert!(l.spots()[0].id > last);
    }

    /// add-band-segments 2.1: zmiana granic działa na spoty z listy.
    #[test]
    fn zmiana_granic_pasm() {
        let now = at(NOW);
        let mut l = SpotList::default();
        let add = |l: &mut SpotList, call: &str, hz: i64, mode| l.add(Spot { freq_hz: hz, mode, sources: vec![SpotSource::Wsjtx], ..spot(call, now - 60) }, now);
        add(&mut l, "DL1ABC", 7_055_000, None);
        add(&mut l, "OK1ABC", 7_055_000, Some("RTTY"));
        add(&mut l, "K1ABC", 7_225_000, None);
        let of = |l: &SpotList, call: &str| l.spots().iter().find(|s| s.dx_call == call).map(|s| (s.mode, s.outside)).unwrap();
        assert_eq!((of(&l, "DL1ABC"), of(&l, "OK1ABC"), of(&l, "K1ABC")), ((Some(DIGI), false), (Some("RTTY"), false), (None, true)));
        assert!(!l.set_plan(BandPlan::default()), "bez zmian");
        assert!(l.set_plan(BandPlan::with([("40M", [7_000_000, 7_040_000, 7_050_000, 7_300_000].into())])));
        assert_eq!((of(&l, "DL1ABC"), of(&l, "OK1ABC"), of(&l, "K1ABC")), ((Some("SSB"), false), (Some("RTTY"), false), (Some("SSB"), false)));
        assert!(l.set_plan(BandPlan::default()));
        assert_eq!((of(&l, "DL1ABC"), of(&l, "K1ABC")), ((Some(DIGI), false), (None, true)));
        let exact = |call: &str| l.spots().iter().find(|s| s.dx_call == call).unwrap().exact_mode();
        assert_eq!((exact("DL1ABC"), exact("OK1ABC")), (None, Some("RTTY")), "DIGI nie jest emisją do QSO");
    }
}
