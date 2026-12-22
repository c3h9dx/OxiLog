//! Ekspedycje DX z kanału RSS ADXO (add-dxpedition-window): odczyt kanału, wybór wierszy
//! okna DX-pedition i dopasowanie spotów. Wszystko poza [`stream`] i [`load_cached`] to
//! czyste funkcje z czasem podanym z zewnątrz.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::online::{Cached, Dataset};

const ADXO_URL: &str = "https://www.ng3k.com/adxo.xml";

/// Największa przyjmowana odpowiedź; kanał ma około 22 KB.
const MAX_FEED: usize = 1024 * 1024;

/// Ile dni naprzód sięga lista.
pub const DAYS_AHEAD: i64 = 60;

/// Zbiór `adxo`, odświeżany raz na dobę.
pub static DATASET: Dataset<Vec<Expedition>> = Dataset {
    id: "adxo",
    log_name: "DXpeditions (ADXO)",
    log_describe: describe,
    urls: &[ADXO_URL],
    interval: Duration::from_secs(24 * 3600),
    parse,
};

/// Jeden wpis ADXO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Expedition {
    /// Podmiot z nazwą podaną przez ADXO (D4).
    pub entity: String,
    /// Pełne znaki ekspedycji; puste, gdy wpis podaje tylko prefiks.
    pub calls: Vec<String>,
    /// Pierwszy i ostatni dzień UTC jako `RRRR-MM-DD`: porównanie tekstów to porównanie dat.
    pub start: String,
    pub end: String,
}

// Typ wymagany przez `Dataset<Vec<Expedition>>::log_describe`.
#[allow(clippy::ptr_arg)]
fn describe(list: &Vec<Expedition>) -> String {
    format!("{} entries", list.len())
}

/// Lista z lokalnej kopii przy starcie (także przy wyłączonym pobieraniu), z wpisem w Dzienniku.
pub fn load_cached() -> Option<Vec<Expedition>> {
    crate::online::load_logged(&DATASET, crate::online::cache_dir().as_deref(), |_| true).map(|c| c.data)
}

/// Strumień kopii i pobrań dla subskrypcji.
pub fn stream() -> impl iced::futures::Stream<Item = Cached<Vec<Expedition>>> {
    crate::online::stream_with(&DATASET, fetch)
}

async fn fetch(client: reqwest::Client, urls: &'static [&'static str]) -> Result<Vec<Vec<u8>>, String> {
    let url = urls.first().ok_or("no feed address")?;
    Ok(vec![crate::online::get_limited(&client, url, MAX_FEED).await?])
}

// ---- Odczyt kanału (D2) ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct Item {
    title: Option<String>,
    link: Option<String>,
    description: Option<String>,
}

/// Wpisy kanału; nieczytelne są pomijane z jednym WARN, a kanał bez czytelnych to błąd pobrania.
/// Każdy wpis jest czytany osobno, żeby błąd XML w jednym nie unieważnił pozostałych.
fn parse(bodies: &[Vec<u8>]) -> Result<Vec<Expedition>, String> {
    let body = bodies.first().ok_or("no response")?;
    let feed = String::from_utf8_lossy(body);
    let items: Vec<&str> = feed.split("<item>").skip(1).map(|s| s.split("</item>").next().unwrap_or(s)).collect();
    let list: Vec<Expedition> = items.iter().filter_map(|s| expedition(s)).collect();
    if list.is_empty() {
        return Err("unknown format: no readable entries".to_owned());
    }
    let skipped = items.len() - list.len();
    if skipped > 0 {
        crate::applog::warn(crate::online::SOURCE, format!("ADXO: skipped {skipped} of {} unreadable entries", items.len()));
    }
    Ok(list)
}

/// Wpis z tytułem `<podmiot>: <daty> -- <znak> -- QSL via: <trasa>`.
fn expedition(xml: &str) -> Option<Expedition> {
    let item: Item = quick_xml::de::from_str(&format!("<item>{xml}</item>")).ok()?;
    let title = item.title?;
    let mut parts = title.split(" -- ");
    let (entity, dates) = parts.next()?.rsplit_once(": ")?;
    let entity = entity.trim();
    if entity.is_empty() {
        return None;
    }
    let (start, end) = date_range(dates)?;
    let calls = calls(parts.next().unwrap_or_default(), &item.link.unwrap_or_default(), &item.description.unwrap_or_default());
    Some(Expedition { entity: entity.to_owned(), calls, start, end })
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// Zakres dat: `Jan 9-17, 2027`, `Nov 8-Dec 29, 2026`, `Nov 26, 2026-Jan 6, 2027` albo jeden
/// dzień `Jan 5, 2027`. `None` także dla dat niemożliwych i końca przed początkiem.
fn date_range(s: &str) -> Option<(String, String)> {
    /// Miesiąc (jeśli podany), dzień i rok (jeśli podany).
    fn side(s: &str) -> Option<(Option<usize>, u32, Option<u32>)> {
        let (day, year) = match s.split_once(',') {
            Some((d, y)) => (d.trim(), Some(y.trim().parse().ok()?)),
            None => (s.trim(), None),
        };
        match day.split_once(' ') {
            Some((m, d)) => Some((Some(MONTHS.iter().position(|n| *n == m)? + 1), d.trim().parse().ok()?, year)),
            None => Some((None, day.parse().ok()?, year)),
        }
    }
    let date = |y: u32, m: usize, d: u32| {
        let s = format!("{y:04}-{m:02}-{d:02}");
        oxilog_core::time::is_utc(&format!("{s}T00:00:00Z")).then_some(s)
    };
    let (from, to) = s.split_once('-').unwrap_or((s, s));
    let (from_month, from_day, from_year) = side(from)?;
    let (to_month, to_day, to_year) = side(to)?;
    let (from_month, to_year) = (from_month?, to_year?);
    let start = date(from_year.unwrap_or(to_year), from_month, from_day)?;
    let end = date(to_year, to_month.unwrap_or(from_month), to_day)?;
    (start <= end).then_some((start, end))
}

// ---- Znaki ekspedycji (D3) ------------------------------------------------------------------------

/// Pełny znak: któraś część ma cyfrę, przed nią literę, a na końcu literę (`5H1RK`,
/// `EA8/M9WHU`). `EA8`, `S79` i `JD1` to same prefiksy.
fn is_full_call(call: &str) -> bool {
    let full = |p: &str| {
        p.ends_with(|c: char| c.is_ascii_uppercase())
            && p.rfind(|c: char| c.is_ascii_digit()).is_some_and(|i| p[..i].contains(|c: char| c.is_ascii_uppercase()))
    };
    let valid = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    call.split('/').all(valid) && call.split('/').any(full)
}

/// Słowa, które mogą być znakami. `@`, `-` i małe litery zostają częścią słowa, więc `@J68HZ`
/// (stacja goszcząca), `AF-032` i `KH70je` nie są brane za znak.
fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !(c.is_alphanumeric() || matches!(c, '/' | '@' | '-'))).filter(|w| !w.is_empty())
}

/// Pełne znaki ekspedycji z tytułu, linku do QRZ i opisu, bez powtórzeń.
fn calls(title: &str, link: &str, description: &str) -> Vec<String> {
    let mut found: Vec<&str> = words(title).filter(|w| is_full_call(w)).collect();
    let only_prefix = found.is_empty();
    found.extend(link.split_once("aliasFrom=").map(|(_, a)| a.split('&').next().unwrap_or(a).trim()));
    let prefix = title.trim();
    if only_prefix && !prefix.is_empty() {
        found.extend(words(description).filter(|w| w.split('/').any(|p| p == prefix) || (!w.contains('/') && w.starts_with(prefix))));
    }
    found.extend(description.split("also using ").skip(1).filter_map(|rest| words(rest).next()));
    let mut calls: Vec<String> = Vec::new();
    for call in found {
        if is_full_call(call) && !calls.iter().any(|c| c == call) {
            calls.push(call.to_owned());
        }
    }
    calls
}

// ---- Wiersze okna ---------------------------------------------------------------------------------

/// Wiersz tabeli.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Row<'a> {
    pub expedition: &'a Expedition,
    /// Bieżący dzień UTC jest w zakresie dat.
    pub active: bool,
    /// Znak ekspedycji jest na liście spotów.
    pub spotted: bool,
}

impl Row<'_> {
    pub fn dates(&self) -> String {
        format!("{} – {}", self.expedition.start, self.expedition.end)
    }
}

/// Wiersze w chwili `now` (sekundy UTC): ekspedycje trwające i zaczynające się w ciągu
/// [`DAYS_AHEAD`] dni, od najwcześniejszej, ze znacznikami „trwa” i „jest w spotach”.
/// Trwająca bez znanego znaku jest pomijana: nie da się jej rozpoznać na paśmie.
pub fn rows<'a, 's>(list: &'a [Expedition], now: i64, spots: impl IntoIterator<Item = &'s str>) -> Vec<Row<'a>> {
    let day = |t: i64| oxilog_core::time::format_utc(t)[..10].to_owned();
    let (today, last) = (day(now), day(now + DAYS_AHEAD * 86_400));
    let mut rows: Vec<Row<'a>> = list
        .iter()
        .filter(|e| e.end >= today && e.start <= last)
        .map(|expedition| Row { expedition, active: expedition.start <= today, spotted: false })
        .filter(|r| !(r.active && r.expedition.calls.is_empty()))
        .collect();
    rows.sort_by(|a, b| (&a.expedition.start, &a.expedition.end).cmp(&(&b.expedition.start, &b.expedition.end)));

    // Znak z kilku wierszy wskazuje pierwszy z nich: trwające są przed nadchodzącymi (D5).
    let mut by_call: HashMap<String, usize> = HashMap::new();
    for (i, row) in rows.iter().enumerate() {
        for call in &row.expedition.calls {
            by_call.entry(call_key(call)).or_insert(i);
        }
    }
    let spotted: HashSet<usize> = spots.into_iter().filter_map(|call| by_call.get(&call_key(call)).copied()).collect();
    for i in spotted {
        rows[i].spotted = true;
    }
    rows
}

/// Klucz porównania znaków: bez kolejności części i bez dodatków `/P`, `/M` i `/QRP`.
fn call_key(call: &str) -> String {
    let call = call.trim().to_uppercase();
    let mut parts: Vec<&str> = call.split('/').filter(|p| !matches!(*p, "" | "P" | "M" | "QRP")).collect();
    parts.sort_unstable();
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::applog::Level;
    use crate::online::{Schedule, load, logged_attempt, save};

    /// Wpisy z kanału pobranego 2026-12-22, skrócone do użytych w testach.
    const FEED: &[u8] = include_bytes!("../tests/data/adxo.xml");

    fn feed() -> Vec<Expedition> {
        parse(&[FEED.to_vec()]).unwrap()
    }

    /// Południe UTC podanego dnia.
    fn noon(day: &str) -> i64 {
        oxilog_core::time::parse_utc(&format!("{day}T12:00:00Z")).unwrap()
    }

    fn exp(call: &str, start: &str, end: &str) -> Expedition {
        Expedition { entity: "Test".into(), calls: vec![call.into()], start: start.into(), end: end.into() }
    }

    fn item(title: &str) -> String {
        format!("<item>\n<title>{title}</title>\n<description>x</description>\n<link>https://www.qrz.com/db/X</link>\n</item>\n")
    }

    fn entries(level: Level, text: &str) -> usize {
        crate::applog::with(|l| {
            l.shown(Level::Debug).filter(|e| e.level == level && e.source == crate::online::SOURCE && e.text.contains(text)).count()
        })
    }

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("oxilog-adxo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn postaci_dat() {
        let range = |s| date_range(s).map(|(a, b)| format!("{a} {b}"));
        assert_eq!(range("Jan 9-17, 2027").as_deref(), Some("2027-01-09 2027-01-17"));
        assert_eq!(range("Nov 8-Dec 29, 2026").as_deref(), Some("2026-11-08 2026-12-29"));
        assert_eq!(range("Nov 26, 2026-Jan 6, 2027").as_deref(), Some("2026-11-26 2027-01-06"));
        assert_eq!(range("Jan 5, 2027").as_deref(), Some("2027-01-05 2027-01-05"));
        for bad in ["Feb 30-Mar 2, 2027", "Jan 17-9, 2027", "Jan 9-17", "Foo 9-17, 2027", "9-17, 2027", "2027", "", "TBA"] {
            assert_eq!(range(bad), None, "{bad}");
        }
    }

    #[test]
    fn wpis_z_kanalu() {
        let list = feed();
        assert_eq!(list.len(), 15);
        let tz = list.iter().find(|e| e.entity == "Tanzania").unwrap();
        assert_eq!(*tz, Expedition { entity: "Tanzania".into(), calls: vec!["5H1RK".into()], start: "2026-12-23".into(), end: "2027-01-06".into() });
        let rows = rows(&list, noon("2026-12-22"), []);
        let row = rows.iter().find(|r| r.expedition == tz).unwrap();
        assert_eq!(row.dates(), "2026-12-23 – 2027-01-06");
    }

    /// Scenariusz „Jeden błędny wpis”; błąd XML w jednym wpisie też pomija tylko ten wpis.
    #[test]
    fn bledny_wpis_pominiety() {
        for (broken, total) in [("Fiji: dates TBA -- 3D2XX -- QSL via: LoTW", 62), ("Fiji: Jan 1-2, 2027 -- 3D2XX -- QSL via: A & B", 63)] {
            let good = item("Fiji: Jan 1-2, 2027 -- 3D2XX -- QSL via: LoTW");
            let xml = format!("<rss><channel>{}{}</channel></rss>", item(broken), good.repeat(total - 1));
            assert_eq!(parse(&[xml.into_bytes()]).unwrap().len(), total - 1);
            assert_eq!(entries(Level::Warn, &format!("ADXO: skipped 1 of {total} unreadable entries")), 1);
        }
    }

    #[test]
    fn znaki_ekspedycji() {
        let list = feed();
        let calls = |entity: &str, start: &str| {
            list.iter().find(|e| e.entity == entity && e.start == start).unwrap_or_else(|| panic!("{entity} {start}")).calls.join(" ")
        };
        assert_eq!(calls("Canary Is", "2026-12-22"), "EA8/M9WHU");
        assert_eq!(calls("St Kitts and Nevis", "2027-02-03"), "V47YA V47RCX");
        assert_eq!(calls("Sri Lanka", "2026-12-17"), "");
        assert_eq!(calls("Palau", "2027-01-07"), "JD1/JI1IZS");
        assert_eq!(calls("Ogasawara", "2027-01-15"), "JJ0XMT/JD1");
        assert_eq!(calls("Minami Torishima", "2027-01-06"), "JG8NQJ/JD1");
        assert_eq!(calls("Uganda", "2026-11-08"), "5X7W 5X1Q");
        assert_eq!(calls("French Guiana", "2027-01-10"), "TO2FY FY/F4GPK");
        assert_eq!(calls("St Lucia", "2027-03-09"), "J6/KB4YKC J6/KB4PML", "bez stacji goszczącej J68HZ");
        assert_eq!(calls("Falkland Is", "2026-11-26"), "VP8TAA", "bez menedżera QSL");
        let t8 = list.iter().find(|e| e.calls.iter().any(|c| c == "T88RU")).unwrap();
        assert_eq!(t8.calls, ["T88RU", "T88SM", "T88HS"]);
    }

    #[test]
    fn pelny_znak_i_prefiks() {
        for call in ["5H1RK", "V47YA", "EA8/M9WHU", "JG8NQJ/JD1", "W1AW"] {
            assert!(is_full_call(call), "{call}");
        }
        for call in ["EA8", "S79", "JD1", "TBA", "100W", "FT8", "", "/", "B/d", "@J68HZ", "KH70je"] {
            assert!(!is_full_call(call), "{call}");
        }
    }

    #[test]
    fn zapytanie_o_kanal() {
        assert_eq!(DATASET.urls, [ADXO_URL]);
        assert_eq!(DATASET.interval, Duration::from_secs(86_400));
        let req = crate::online::request(&reqwest::Client::new(), ADXO_URL).unwrap();
        assert_eq!((req.url().scheme(), req.url().query()), ("https", None));
        let names: Vec<_> = req.headers().keys().map(|k| k.as_str().to_owned()).collect();
        assert_eq!(names, ["user-agent"], "bez danych użytkownika");
    }

    /// Scenariusze „Aktualizacja ekspedycji”, „Nieudane pobranie” i „Zmieniony format kanału”.
    #[test]
    fn pobranie_kopia_i_wpisy() {
        let d = tmp("pobranie");
        let mut s = Schedule::default();
        let feed: String = (0..62).map(|_| item("Fiji: Jan 1-2, 2027 -- 3D2XX -- QSL via: LoTW")).collect();
        let got = logged_attempt(&DATASET, Some(&d), Ok(vec![feed.into_bytes()]), 1000, &mut s, DATASET.interval).unwrap();
        assert_eq!(got.data.len(), 62);
        assert_eq!(entries(Level::Info, "Updated DXpeditions (ADXO): 62 entries; copy saved"), 1);

        assert!(logged_attempt(&DATASET, Some(&d), Err("no network adxo".into()), 2000, &mut s, DATASET.interval).is_none());
        let next = oxilog_core::time::format_utc(2000 + 5 * 60);
        assert_eq!(entries(Level::Warn, &format!("Downloading DXpeditions (ADXO) failed: no network adxo. Next attempt: {next}")), 1);
        let html = b"<!DOCTYPE html><html><body>Moved</body></html>".to_vec();
        assert!(logged_attempt(&DATASET, Some(&d), Ok(vec![html]), 3000, &mut s, DATASET.interval).is_none());
        assert_eq!(entries(Level::Warn, "Downloading DXpeditions (ADXO) failed: unknown format: no readable entries. Next attempt: "), 1);
        assert_eq!(load::<Vec<Expedition>>(&d, DATASET.id).unwrap(), got, "poprzednia kopia zostaje");
    }

    /// Scenariusz „Nieudane pobranie ekspedycji”: wpis INFO o próbie z pętli pobierania.
    #[tokio::test]
    async fn wpis_o_probie() {
        let d = tmp("proba");
        save(&d, DATASET.id, &Cached { fetched_at: 0, data: vec![exp("5X7W", "2026-11-08", "2026-12-29")] }).unwrap();
        let mut n = 0;
        crate::online::run(&DATASET, Some(d), |_| async { Ok(vec![FEED.to_vec()]) }, |_| {
            n += 1;
            n < 2
        })
        .await;
        assert_eq!(entries(Level::Info, "Downloading: DXpeditions (ADXO)"), 1);
    }

    #[test]
    fn zakres_i_kolejnosc() {
        let list = [
            exp("A1A", "2027-01-09", "2027-01-17"),
            exp("B1B", "2026-11-08", "2026-12-29"),
            exp("C1C", "2026-12-26", "2027-01-01"),
            exp("D1D", "2027-02-20", "2027-02-25"),
            exp("E1E", "2027-02-21", "2027-02-25"),
            exp("F1F", "2026-12-01", "2026-12-21"),
            exp("G1G", "2026-12-26", "2026-12-28"),
        ];
        let calls: Vec<_> = rows(&list, noon("2026-12-22"), []).iter().map(|r| r.expedition.calls[0].clone()).collect();
        assert_eq!(calls, ["B1B", "G1G", "C1C", "A1A", "D1D"]);
    }

    #[test]
    fn trwajace_i_zakonczone() {
        let list = [exp("A1A", "2026-12-22", "2027-01-03"), exp("B1B", "2026-12-23", "2027-01-06"), exp("C1C", "2026-12-01", "2026-12-22")];
        let active = |now| rows(&list, now, []).iter().map(|r| (r.expedition.calls[0].clone(), r.active)).collect::<Vec<_>>();
        let midnight = oxilog_core::time::parse_utc("2026-12-23T00:00:00Z").unwrap();
        assert_eq!(active(midnight - 1), [("C1C".into(), true), ("A1A".into(), true), ("B1B".into(), false)]);
        assert_eq!(active(midnight), [("A1A".into(), true), ("B1B".into(), true)]);
    }

    /// Bez znaku: nadchodząca jest na liście, a od dnia rozpoczęcia znika.
    #[test]
    fn trwajaca_bez_znaku_pominieta() {
        let list = feed();
        let shown = |day| rows(&list, noon(day), []).iter().any(|r| r.expedition.entity == "Sri Lanka");
        assert!(shown("2026-12-16"));
        assert!(!shown("2026-12-17") && !shown("2026-12-22"));
    }

    /// Numery wierszy ze spotem.
    fn spotted(list: &[Expedition], day: &str, spots: &[&str]) -> Vec<usize> {
        rows(list, noon(day), spots.iter().copied()).iter().enumerate().filter(|(_, r)| r.spotted).map(|(i, _)| i).collect()
    }

    #[test]
    fn dopasowanie_znaku_spotu() {
        let jd1 = [exp("JG8NQJ/JD1", "2027-01-06", "2027-01-31")];
        let hit = |list: &[Expedition], call: &str| !spotted(list, "2027-01-08", &[call]).is_empty();
        assert!(hit(&jd1, "JD1/JG8NQJ") && hit(&jd1, "JG8NQJ/JD1") && hit(&jd1, "jg8nqj/jd1/p"));
        assert!(!hit(&jd1, "JG8NQJ") && !hit(&jd1, "JD1") && !hit(&jd1, "JD1ABC"));
        let ea8 = [exp("EA8/M9WHU", "2026-12-22", "2027-01-10")];
        assert!(!hit(&ea8, "M9WHU") && !hit(&ea8, "EA8ABC") && hit(&ea8, "EA8/M9WHU"));
        let tz = [exp("5H1RK", "2026-12-23", "2027-01-20")];
        for call in ["5H1RK/P", "5H1RK/M", "5H1RK/QRP"] {
            assert!(hit(&tz, call), "{call}");
        }
        assert!(!hit(&tz, "5H1RK/3"));
        assert_eq!(spotted(&tz, "2026-12-22", &["5H1RK"]), [0], "przed datą rozpoczęcia");
        assert!(!rows(&tz, noon("2026-12-22"), ["5H1RK"])[0].active);
    }

    /// Dwa pobyty 3D2GE: dwa wiersze, wyróżniony tylko trwający albo najbliższy.
    #[test]
    fn znak_w_dwoch_wierszach() {
        let fiji: Vec<_> = feed().into_iter().filter(|e| e.calls == ["3D2GE"]).collect();
        assert_eq!(rows(&fiji, noon("2026-12-22"), []).len(), 2);
        assert_eq!(spotted(&fiji, "2026-12-22", &["3D2GE"]), [0]);
        assert_eq!(spotted(&fiji, "2027-01-01", &["3D2GE"]), [0]);
        let long = [exp("3D2GE", "2026-12-26", "2027-01-20"), exp("3D2GE", "2026-12-20", "2026-12-24")];
        let hits = rows(&long, noon("2026-12-22"), ["3D2GE"]);
        assert_eq!(hits.iter().map(|r| (r.active, r.spotted)).collect::<Vec<_>>(), [(true, true), (false, false)], "tylko trwający");
        // Pierwszy pobyt się skończył: wyróżniony drugi.
        let rows = rows(&fiji, noon("2027-01-08"), ["3D2GE"]);
        assert_eq!(rows.iter().map(|r| (r.expedition.start.as_str(), r.active, r.spotted)).collect::<Vec<_>>(), [("2027-01-07", true, true)]);
    }
}
