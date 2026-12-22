//! Lista krajów DXCC z pliku `cty.csv` (Country Files, AD1C) i ustalanie kraju ze znaku
//! (add-dxcc, design.md D1 i D2).
//!
//! Format wiersza: prefiks główny, nazwa, numer DXCC (ADIF), kontynent, strefa CQ,
//! strefa ITU, szerokość (+ północ), długość (+ ZACHÓD), przesunięcie czasu, lista
//! prefiksów i znaków dokładnych zakończona `;`. Na liście: `=ZNAK` to znak dokładny,
//! `(n)` strefa CQ, `[n]` strefa ITU, `{XX}` kontynent, `<lat/lon>` współrzędne,
//! `~off~` przesunięcie czasu, wszystko dla tego jednego prefiksu albo znaku.
//!
//! Wiersze zaczynające się od `*` to kraje tylko dla dyplomu WAE (np. Sycylia),
//! które należą do osobnej klasyfikacji krajów na potrzeby CQ WW.

use std::collections::HashMap;

use crate::geo::LatLon;

/// Plik, w którym da się odczytać mniej krajów, uznajemy za uszkodzony albo w innym formacie.
pub const MIN_ENTITIES: usize = 300;

/// Kraj DXCC ustalony dla znaku, ze strefami i współrzędnymi właściwymi dla tego znaku.
#[derive(Debug, Clone, PartialEq)]
pub struct DxccInfo {
    /// Numer kraju DXCC według ADIF (pole `DXCC`).
    pub dxcc: u16,
    /// Nazwa kraju z listy (np. „Fed. Rep. of Germany”).
    pub name: String,
    /// Prefiks główny kraju (np. `DL`).
    pub prefix: String,
    /// Kontynent: AF, AN, AS, EU, NA, OC, SA.
    pub cont: String,
    pub cqz: u8,
    pub ituz: u8,
    /// Środek kraju (albo współrzędne podane dla prefiksu).
    pub pos: LatLon,
}

/// Rodzaj dopasowania Country Files (explain-dxcc-callsign-matches).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchKind {
    /// Pełny znak z wpisu `=ZNAK`.
    Exact,
    /// Najdłuższy pasujący prefiks.
    Prefix,
}

/// Wynik rozpoznania znaku z regułą, która go dała.
#[derive(Debug, Clone, PartialEq)]
pub struct CallMatch {
    /// Kraj i strefy zapisywane w QSO.
    pub info: DxccInfo,
    pub kind: MatchKind,
    /// Dopasowany klucz: pełny znak (bez `=`) albo prefiks.
    pub key: String,
    /// Część znaku łamanego, z której pochodzi dopasowanie; `None`, gdy dopasowano cały znak.
    pub part: Option<String>,
    /// Prefiks i kraj z dopasowania prefiksowego, gdy pełny znak wskazuje inny kraj.
    pub by_prefix: Option<(String, DxccInfo)>,
}

#[derive(Debug, Clone)]
struct Entity {
    dxcc: u16,
    name: String,
    prefix: String,
    /// Wartości z wiersza kraju (bez nadpisań prefiksów).
    base: Hit,
}

/// Prefiks albo znak dokładny z wartościami po uwzględnieniu nadpisań.
#[derive(Debug, Clone, Copy)]
struct Hit {
    entity: u16,
    cont: [u8; 2],
    cqz: u8,
    ituz: u8,
    lat: f32,
    lon: f32,
}

/// Wczytana lista krajów.
#[derive(Debug, Clone, Default)]
pub struct CtyList {
    entities: Vec<Entity>,
    exact: HashMap<String, Hit>,
    prefixes: HashMap<String, Hit>,
    contest: Option<Box<CtyList>>,
}

/// Błąd odczytu listy krajów.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CtyError {
    #[error("lista krajów ma tylko {0} czytelnych krajów (oczekiwano co najmniej {MIN_ENTITIES})")]
    TooFew(usize),
}

fn cont_bytes(s: &str) -> Option<[u8; 2]> {
    let b = s.trim().as_bytes();
    (b.len() == 2 && b.iter().all(u8::is_ascii_uppercase)).then(|| [b[0], b[1]])
}

/// Część w nawiasach `open…close` usunięta z `s`; zwraca jej treść.
fn take(s: &mut String, open: char, close: char) -> Option<String> {
    let a = s.find(open)?;
    let b = a + 1 + s[a + 1..].find(close)?;
    let inner = s[a + 1..b].to_string();
    s.replace_range(a..=b, "");
    Some(inner)
}

impl CtyList {
    /// Odczyt `cty.csv`. Wiersze nieczytelne są pomijane; plik z mniej niż
    /// [`MIN_ENTITIES`] krajami jest odrzucany.
    pub fn parse(text: &str) -> Result<Self, CtyError> {
        let ordinary = text.lines().map(str::trim).filter(|line| !line.starts_with('*'));
        let mut list = Self::parse_lines(ordinary.clone())?;
        let exceptions = text.lines().map(str::trim).filter_map(|line| line.strip_prefix('*'));
        list.contest = Some(Box::new(Self::parse_lines(ordinary.chain(exceptions))?));
        Ok(list)
    }

    /// Klasyfikacja podmiotów CQ WW z dodatkowymi wpisami z pliku Country Files.
    pub fn lookup_cq_ww(&self, call: &str) -> Option<DxccInfo> {
        self.contest.as_deref()?.resolve(call, false).map(|m| m.info)
    }

    fn parse_lines<'a>(lines: impl Iterator<Item = &'a str>) -> Result<Self, CtyError> {
        let mut list = CtyList::default();
        for line in lines {
            if line.is_empty() {
                continue;
            }
            let f: Vec<&str> = line.splitn(10, ',').collect();
            if f.len() < 10 {
                continue;
            }
            let (Ok(dxcc), Some(cont), Ok(cqz), Ok(ituz), Ok(lat), Ok(lon_w)) = (
                f[2].trim().parse::<u16>(),
                cont_bytes(f[3]),
                f[4].trim().parse::<u8>(),
                f[5].trim().parse::<u8>(),
                f[6].trim().parse::<f32>(),
                f[7].trim().parse::<f32>(),
            ) else {
                continue;
            };
            let Ok(entity) = u16::try_from(list.entities.len()) else { break };
            let base = Hit { entity, cont, cqz, ituz, lat, lon: -lon_w };
            list.entities.push(Entity { dxcc, name: f[1].trim().to_string(), prefix: f[0].trim().to_string(), base });
            for item in f[9].trim().trim_end_matches(';').split_whitespace() {
                let mut s = item.to_string();
                let mut hit = base;
                if let Some(v) = take(&mut s, '(', ')').and_then(|v| v.parse().ok()) {
                    hit.cqz = v;
                }
                if let Some(v) = take(&mut s, '[', ']').and_then(|v| v.parse().ok()) {
                    hit.ituz = v;
                }
                if let Some(v) = take(&mut s, '{', '}').and_then(|v| cont_bytes(&v)) {
                    hit.cont = v;
                }
                if let Some(v) = take(&mut s, '<', '>')
                    && let Some((a, b)) = v.split_once('/')
                    && let (Ok(a), Ok(b)) = (a.parse::<f32>(), b.parse::<f32>())
                {
                    hit.lat = a;
                    hit.lon = -b;
                }
                let _ = take(&mut s, '~', '~');
                let s = s.to_uppercase();
                if let Some(call) = s.strip_prefix('=') {
                    // `=VERSION` przy Samoa to znacznik wersji listy, nie znak (D1).
                    if !call.is_empty() && call != "VERSION" {
                        list.exact.insert(call.to_string(), hit);
                    }
                } else if !s.is_empty() {
                    list.prefixes.insert(s, hit);
                }
            }
        }
        match list.entities.len() {
            n if n < MIN_ENTITIES => Err(CtyError::TooFew(n)),
            _ => Ok(list),
        }
    }

    /// Liczba krajów DXCC na liście.
    pub fn len(&self) -> usize {
        self.entities.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }

    /// Wszystkie kraje listy (add-awards D5): wartości prefiksu głównego, a gdy prefiks nie
    /// wskazuje kraju (np. `3Y/b`, `CE9`), wartości z wiersza kraju.
    pub fn entities(&self) -> impl Iterator<Item = DxccInfo> + '_ {
        self.entities.iter().map(|e| self.entity(e.dxcc).unwrap_or_else(|| self.info(e.base)))
    }

    /// Kraj o podanym numerze DXCC z wartościami jego prefiksu głównego.
    pub fn entity(&self, dxcc: u16) -> Option<DxccInfo> {
        let e = self.entities.iter().find(|e| e.dxcc == dxcc)?;
        self.lookup(&e.prefix).filter(|info| info.dxcc == dxcc)
    }

    /// Nazwa kraju o podanym numerze DXCC; `None` dla numeru spoza listy (np. kraju skreślonego).
    /// W odróżnieniu od [`CtyList::entity`] działa też dla krajów bez zwykłego prefiksu (`3Y/b`).
    pub fn name(&self, dxcc: u16) -> Option<&str> {
        self.by_number(dxcc).map(|e| e.name.as_str())
    }

    /// Kontynent kraju o podanym numerze DXCC (z wiersza kraju, bez nadpisań prefiksów).
    pub fn cont(&self, dxcc: u16) -> Option<String> {
        self.by_number(dxcc).map(|e| self.info(e.base).cont)
    }

    fn by_number(&self, dxcc: u16) -> Option<&Entity> {
        self.entities.iter().find(|e| e.dxcc == dxcc)
    }

    fn info(&self, h: Hit) -> DxccInfo {
        let e = &self.entities[h.entity as usize];
        DxccInfo {
            dxcc: e.dxcc,
            name: e.name.clone(),
            prefix: e.prefix.clone(),
            cont: String::from_utf8_lossy(&h.cont).into_owned(),
            cqz: h.cqz,
            ituz: h.ituz,
            pos: LatLon::new(f64::from(h.lat), f64::from(h.lon)),
        }
    }

    /// Najdłuższy pasujący prefiks z kluczem (znaki mają najwyżej kilkanaście liter).
    fn longest_prefix_key<'s>(&self, s: &'s str) -> Option<(&'s str, Hit)> {
        (1..=s.len()).rev().filter(|&i| s.is_char_boundary(i)).find_map(|i| self.prefixes.get(&s[..i]).map(|h| (&s[..i], *h)))
    }

    fn longest_prefix(&self, s: &str) -> Option<Hit> {
        self.longest_prefix_key(s).map(|(_, h)| h)
    }

    /// Dopasowanie części `s`: pełny znak, a gdy go nie ma, najdłuższy prefiks.
    fn match_part(&self, s: &str, part: Option<&str>) -> Option<CallMatch> {
        let part = part.map(str::to_owned);
        if let Some(h) = self.exact.get(s) {
            // Prefiks tej samej części dla porównania, gdy wskazuje inny kraj (D1).
            let by_prefix = self
                .longest_prefix_key(s)
                .filter(|(_, p)| self.entities[p.entity as usize].dxcc != self.entities[h.entity as usize].dxcc)
                .map(|(k, p)| (k.to_owned(), self.info(p)));
            return Some(CallMatch { info: self.info(*h), kind: MatchKind::Exact, key: s.to_owned(), part, by_prefix });
        }
        let (key, h) = self.longest_prefix_key(s)?;
        Some(CallMatch { info: self.info(h), kind: MatchKind::Prefix, key: key.to_owned(), part, by_prefix: None })
    }

    /// Kraj DXCC dla znaku (D2): znak dokładny, a dla znaków z ukośnikiem część będąca
    /// prefiksem kraju; przyrostki `/P`, `/M`, `/A`, `/QRP`, `/LH` i pojedyncza cyfra
    /// nie zmieniają kraju, `/MM` i `/AM` dają brak kraju, także przy pełnym znaku z listy.
    pub fn lookup(&self, call: &str) -> Option<DxccInfo> {
        self.resolve(call, true).map(|m| m.info)
    }

    /// Rozpoznanie znaku z regułą dopasowania, jak w [`CtyList::lookup`].
    pub fn explain(&self, call: &str) -> Option<CallMatch> {
        self.resolve(call, true)
    }

    /// Wspólne rozpoznanie. W trybie DXCC (`dxcc`) przyrostki `/MM` i `/AM` wykluczają kraj
    /// przed pełnym znakiem; klasyfikacja CQ WW zachowuje kolejność: najpierw pełny znak.
    fn resolve(&self, call: &str, dxcc: bool) -> Option<CallMatch> {
        let call = call.trim().to_uppercase();
        if call.is_empty() {
            return None;
        }
        let mut parts: Vec<&str> = call.split('/').filter(|p| !p.is_empty()).collect();
        let maritime = parts.iter().skip(1).any(|p| matches!(*p, "MM" | "AM"));
        if dxcc && maritime {
            return None;
        }
        if self.exact.contains_key(&call) {
            return self.match_part(&call, None);
        }
        if maritime {
            return None;
        }
        if parts.len() > 1 {
            let main_len = parts.iter().map(|p| p.len()).max().unwrap_or(0);
            parts.retain(|p| {
                p.len() == main_len
                    || !(matches!(*p, "P" | "M" | "A" | "QRP" | "LH") || (p.len() == 1 && p.as_bytes()[0].is_ascii_digit()))
            });
        }
        let chosen = match parts.as_slice() {
            [] => return None,
            [one] => *one,
            many => {
                // Krótsza część, jeśli jest prefiksem kraju; inaczej główna (najdłuższa) część.
                let main = *many.iter().max_by_key(|p| p.len()).unwrap_or(&many[0]);
                many.iter()
                    .filter(|p| p.len() < main.len())
                    .min_by_key(|p| p.len())
                    .filter(|p| self.longest_prefix(p).is_some())
                    .copied()
                    .unwrap_or(main)
            }
        };
        self.match_part(chosen, call.contains('/').then_some(chosen))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full() -> CtyList {
        CtyList::parse(include_str!("../testdata/cty.csv")).expect("plik wzorcowy")
    }

    #[test]
    fn wszystkie_kraje_z_kontynentem() {
        let l = full();
        let all: Vec<DxccInfo> = l.entities().collect();
        assert_eq!(all.len(), l.len());
        assert!(all.iter().all(|e| ["AF", "AN", "AS", "EU", "NA", "OC", "SA"].contains(&e.cont.as_str())), "każdy kraj z kontynentem");
        let dl = all.iter().find(|e| e.dxcc == 230).unwrap();
        assert_eq!((dl.prefix.as_str(), dl.cont.as_str()), ("DL", "EU"));
        let bouvet = all.iter().find(|e| e.dxcc == 24).expect("kraj bez własnego prefiksu");
        assert_eq!((bouvet.name.as_str(), bouvet.cont.as_str()), ("Bouvet", "AF"));
    }

    const SNIPPET: &str = "\
DL,Fed. Rep. of Germany,230,EU,14,28,51.00,-10.00,-1.0,DA DB DC DD DF DG DH DJ DK DL DM DN DO DP DQ DR;
K,United States,291,NA,5,8,37.60,91.87,5.0,AA K N W =4U1WB(5)[8] KH6XX(3)[6]{OC}<20.00/155.00>~-10.0~;
*IT9,Sicily,248,EU,15,28,37.50,-14.00,-1.0,IT9;
zly wiersz
";

    #[test]
    fn wycinek_z_nadpisaniami() {
        let mut text = String::from(SNIPPET);
        for i in 0..MIN_ENTITIES {
            text.push_str(&format!("X{i},Test {i},{},EU,1,1,0.0,0.0,0.0,Q{i}Q;\n", 1000 + i));
        }
        let l = CtyList::parse(&text).unwrap();
        assert_eq!(l.len(), MIN_ENTITIES + 2, "wiersz WAE i nieczytelny pominięte");
        let dl = l.lookup("dl1abc").unwrap();
        assert_eq!((dl.dxcc, dl.cont.as_str(), dl.cqz, dl.ituz), (230, "EU", 14, 28));
        assert_eq!(dl.pos, LatLon::new(51.0, 10.0), "długość „+ zachód” odwrócona");
        let kh = l.lookup("KH6XXA").unwrap();
        assert_eq!((kh.dxcc, kh.cont.as_str(), kh.cqz, kh.ituz), (291, "OC", 3, 6));
        assert_eq!(kh.pos, LatLon::new(20.0, -155.0));
        assert_eq!(l.lookup("4U1WB").unwrap().dxcc, 291);
        assert!(l.lookup("IT9ABC").is_none(), "kraj WAE nie jest krajem DXCC");
    }

    #[test]
    fn za_malo_krajow_to_blad() {
        assert_eq!(CtyList::parse(SNIPPET).unwrap_err(), CtyError::TooFew(2));
        assert_eq!(CtyList::parse("<html>nie ten plik</html>").unwrap_err(), CtyError::TooFew(0));
    }

    #[test]
    fn plik_wzorcowy() {
        let l = full();
        assert_eq!(l.len(), 340);
        let dl = l.lookup("DL1ABC").unwrap();
        assert_eq!((dl.dxcc, dl.name.as_str(), dl.prefix.as_str()), (230, "Fed. Rep. of Germany", "DL"));
        assert_eq!((dl.cont.as_str(), dl.cqz, dl.ituz), ("EU", 14, 28));
        // Nadpisanie stref dla znaku dokładnego: =AH0AB(3)[6] w USA.
        let ah = l.lookup("AH0AB").unwrap();
        assert_eq!((ah.dxcc, ah.cqz, ah.ituz), (291, 3, 6));
        // Sycylia (WAE) należy do Włoch.
        assert_eq!(l.lookup("IT9ABC").unwrap().dxcc, 248);
        assert!(l.lookup("VERSION").is_none_or(|i| i.dxcc != 190));
    }

    /// remove-qso-country D2: nazwa po numerze, także dla `3Y/b`, i brak kraju skreślonego.
    #[test]
    fn nazwa_po_numerze() {
        let l = full();
        assert_eq!(l.name(230), Some("Fed. Rep. of Germany"));
        assert_eq!(l.name(24), Some("Bouvet"));
        assert_eq!(l.name(81), None);
        assert_eq!((l.cont(230).as_deref(), l.cont(24).as_deref(), l.cont(81)), (Some("EU"), Some("AF"), None));
    }

    #[test]
    fn scenariusze_znakow() {
        let l = full();
        let c = |s: &str| l.lookup(s).map(|i| i.dxcc);
        assert_eq!(c("SP9ABC"), Some(269), "Zwykły znak");
        assert_eq!(c("DL/SP9ABC"), Some(230), "Praca z zagranicy");
        assert_eq!(c("SP9ABC/DL"), Some(230));
        assert_eq!(c("SP9ABC/P"), Some(269), "Praca terenowa");
        assert_eq!(c("SP9ABC/M"), Some(269));
        assert_eq!(c("SP9ABC/QRP"), Some(269));
        assert_eq!(c("SP9ABC/9"), Some(269));
        assert_eq!(c("SP9ABC/MM"), None, "Stacja morska");
        assert_eq!(c("SP9ABC/AM"), None);
        assert_eq!(c("KH6/W1ABC/P"), Some(110), "Hawaje");
        assert_eq!(c("W1ABC"), Some(291));
        assert_eq!(c(""), None);
        assert_eq!(c("/"), None);
        // Znak wyjątkowy: K2GT ma prefiks USA, ale lista przypisuje go Hawajom (=K2GT).
        assert_eq!(c("K2GA"), Some(291));
        assert_eq!(c("K2GT"), Some(110), "Znak wyjątkowy");
        assert_eq!(c("4U1ITU"), Some(117));
    }

    #[test]
    fn dopasowania_kl7_i_wyjatki() {
        let l = full();
        let t = |c: &str| l.lookup(c).map(|i| (i.dxcc, i.cont, i.cqz, i.ituz));
        let na = |d: u16, cq: u8, itu: u8| Some((d, "NA".to_owned(), cq, itu));
        assert_eq!(t("KL7"), na(6, 1, 1));
        assert_eq!(t("KL7S"), na(291, 3, 6));
        assert_eq!(t("KL7AR"), na(291, 4, 7));
        assert_eq!(t("KL7AA"), na(6, 1, 1));
        assert_eq!(t("K2GT").map(|t| t.0), Some(110));
        let ar = l.explain("KL7AR").unwrap();
        assert_eq!((ar.kind, ar.key.as_str(), ar.part.as_deref()), (MatchKind::Exact, "KL7AR", None));
        let (p, alaska) = ar.by_prefix.expect("prefiks KL wskazuje Alaskę");
        assert_eq!((p.as_str(), alaska.dxcc), ("KL", 6));
        assert_eq!((ar.info.cqz, ar.info.ituz), (4, 7), "strefy z pełnego znaku");
        let kl = l.explain("KL7").unwrap();
        assert_eq!((kl.kind, kl.key.as_str(), kl.by_prefix), (MatchKind::Prefix, "KL", None));
        let k2 = l.explain("K2GT").unwrap();
        assert_eq!((k2.kind, k2.info.dxcc, k2.by_prefix.map(|(_, i)| i.dxcc)), (MatchKind::Exact, 110, Some(291)));
        assert_eq!(l.lookup("KL7S"), l.explain("KL7S").map(|m| m.info), "lookup i podgląd z tej samej reguły");
    }

    #[test]
    fn dopasowania_znakow_lamanych() {
        let l = full();
        let m = |c: &str| l.explain(c).map(|m| (m.info.dxcc, m.kind, m.key, m.part));
        let pfx = MatchKind::Prefix;
        assert_eq!(m("DL/SP9ABC/P"), Some((230, pfx, "DL".into(), Some("DL".into()))));
        assert_eq!(m("SP9ABC/DL"), Some((230, pfx, "DL".into(), Some("DL".into()))));
        assert_eq!(m("SP9ABC/P"), Some((269, pfx, "SP".into(), Some("SP9ABC".into()))));
        assert_eq!(m("SP9ABC"), Some((269, pfx, "SP".into(), None)));
    }

    #[test]
    fn stacje_morskie_i_lotnicze() {
        let l = full();
        assert!(l.lookup("RA0LQ/MM").is_none(), "dokładny wpis z /MM bez kraju DXCC");
        assert!(l.explain("RA0LQ/MM").is_none());
        assert_eq!(l.lookup_cq_ww("RA0LQ/MM").map(|i| i.dxcc), Some(15), "CQ WW: pełny znak jak dotąd");
        assert_eq!(l.lookup_cq_ww("4U1VIC").map(|i| i.prefix), Some("4U1V".into()), "WAE w CQ WW");
        assert_eq!(l.lookup("4U1VIC").map(|i| i.dxcc), Some(206));
        assert_eq!(l.lookup_cq_ww("IH9ABC").map(|i| i.prefix), Some("IG9".into()));
        assert_eq!(l.lookup("IH9ABC").map(|i| i.dxcc), Some(248));
        assert_eq!(l.lookup("SP9ABC/P").map(|i| i.dxcc), Some(269));
        let mut text = SNIPPET.replace("=4U1WB(5)[8]", "=4U1WB(5)[8] =W1XX/AM");
        for i in 0..MIN_ENTITIES {
            text.push_str(&format!("X{i},Test {i},{},EU,1,1,0.0,0.0,0.0,Q{i}Q;\n", 1000 + i));
        }
        let syn = CtyList::parse(&text).unwrap();
        assert!(syn.lookup("W1XX/AM").is_none(), "dokładny wpis z /AM");
        assert_eq!(syn.lookup_cq_ww("W1XX/AM").map(|i| i.dxcc), Some(291));
    }

    /// Pomiar z zadania 1.2 (wersja release): `cargo test -p oxilog-core --release -- --ignored`.
    #[test]
    #[ignore]
    fn pomiar_100k_wyszukiwan() {
        let l = full();
        let calls = ["SP9ABC", "DL/SP9ABC", "KH6/W1ABC/P", "JA1XYZ", "VK2ABC/P", "9A1A", "UA9ABC", "LU1ABC"];
        let t = std::time::Instant::now();
        let mut n = 0usize;
        for i in 0..100_000 {
            n += usize::from(l.lookup(calls[i % calls.len()]).is_some());
        }
        let e = t.elapsed();
        eprintln!("100 000 wyszukiwań: {e:?} ({n} trafień)");
        assert!(e.as_secs_f64() < 0.1);
    }

    /// Pomiar porównawczy CTY i Big CTY (use-big-cty-in-standard 3.1), wersja release:
    /// `cargo test -p oxilog-core --release porownanie_cty_big_cty -- --ignored --nocapture`.
    /// Obie listy z przypiętych plików w `testdata` (wydania i licencje w `*.LICENSE.txt`),
    /// ten sam zestaw znaków i ta sama liczba wyszukiwań; wczytanie poza pomiarem.
    #[test]
    #[ignore]
    fn porownanie_cty_big_cty() {
        use std::hint::black_box;
        use std::time::{Duration, Instant};
        const N: usize = 100_000;
        const SERIES: usize = 7;
        // Trafienia po prefiksie, pełne znaki różniące listy, znaki łamane i brak dopasowania.
        const CALLS: [&str; 16] = [
            "SP9ABC", "JA1XYZ", "UA9ABC", "LU1ABC", "9A1A", "OR4TN", "M9YCX", "KL5MM", "WA7NGX",
            "DL/SP9ABC", "KH6/W1ABC/P", "VK2ABC/P", "BD1IIJ/0", "SP9ABC/MM", "Q0XYZ", "1A0ZZZZ",
        ];
        let lists = [
            ("CTY", CtyList::parse(include_str!("../testdata/cty.csv")).unwrap()),
            ("Big CTY", CtyList::parse(include_str!("../testdata/big-cty.csv")).unwrap()),
        ];
        let run = |l: &CtyList| {
            let t = Instant::now();
            let mut hits = 0usize;
            for i in 0..N {
                hits += usize::from(black_box(l.lookup(black_box(CALLS[i % CALLS.len()]))).is_some());
            }
            (t.elapsed(), hits)
        };
        for (_, l) in &lists {
            run(l); // rozgrzewka
        }
        let mut times: [Vec<Duration>; 2] = [Vec::new(), Vec::new()];
        let mut hits = [0usize; 2];
        for s in 0..SERIES {
            // Naprzemiennie: raz jedna lista pierwsza, raz druga.
            for k in [s % 2, 1 - s % 2] {
                let (t, h) = run(&lists[k].1);
                times[k].push(t);
                hits[k] = h;
            }
        }
        for (k, (name, _)) in lists.iter().enumerate() {
            times[k].sort();
            let median = times[k][SERIES / 2];
            eprintln!(
                "{name:8} mediana {N} wyszukiwań: {median:?} ({:.0} ns na znak), trafienia: {}",
                median.as_nanos() as f64 / N as f64,
                hits[k]
            );
            assert!(median.as_secs_f64() < 0.1, "{name}: kryterium okna DXCC");
        }
        let differ: Vec<_> = CALLS
            .iter()
            .filter(|c| lists[0].1.lookup(c).map(|i| i.dxcc) != lists[1].1.lookup(c).map(|i| i.dxcc))
            .collect();
        eprintln!("znaki z różnym krajem: {differ:?}");
        assert!(differ.contains(&&"OR4TN"));
    }
}
