//! Listy krajów DXCC z Country Files (add-dxcc, design.md D1), pobierane w tle przez
//! usługę `online` co 7 dni, każda niezależnie (use-big-cty-in-standard):
//! - „cty”: `cty.csv` z adresu stałego, lista trybu Contest;
//! - „big-cty”: `cty.csv` z archiwum najnowszego wydania Big CTY, lista trybu Standard.
//!
//! Kopia lokalna to tekst `cty.csv` sprawdzony parserem rdzenia, więc uszkodzony plik nie
//! zastępuje dobrej kopii.

use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use oxilog_core::dxcc::CtyList;
use serde::{Deserialize, Serialize};

use crate::online::{Cached, Dataset};
use crate::settings::WorkMode;

const CTY_URL: &str = "https://www.country-files.com/cty/cty.csv";

/// Odstęp odświeżania listy krajów.
pub const INTERVAL: Duration = Duration::from_secs(7 * 24 * 3600);

/// Zbiór `cty`: tekst `cty.csv`.
pub static DATASET: Dataset<String> = Dataset { id: "cty", name: cty_name, describe: describe_cty, urls: &[CTY_URL], interval: INTERVAL, parse };

fn cty_name() -> String {
    tr!("online-name-cty")
}

fn big_name() -> String {
    tr!("online-name-big-cty")
}

/// Liczba krajów odczytana z tekstu listy (0 dla tekstu nieczytelnego).
fn entities(text: &str) -> usize {
    CtyList::parse(text).map_or(0, |l| l.len())
}

// Typ wymagany przez `Dataset<String>::describe`.
#[allow(clippy::ptr_arg)]
fn describe_cty(text: &String) -> String {
    tr!("online-cty-details", entities = entities(text))
}

fn describe_big(b: &BigCty) -> String {
    tr!("online-big-cty-details", release = b.release.as_str(), entities = entities(&b.csv))
}

/// Tekst pliku przyjmowany tylko wtedy, gdy parser rdzenia odczyta z niego listę krajów.
fn parse(bodies: &[Vec<u8>]) -> Result<String, String> {
    let body = bodies.first().ok_or("brak odpowiedzi")?;
    let text = String::from_utf8_lossy(body).into_owned();
    CtyList::parse(&text).map_err(|e| e.to_string())?;
    Ok(text)
}

/// Lista krajów z kopii albo z pobranego zbioru; `None`, gdy tekst jest nieczytelny.
pub fn list(c: &Cached<String>) -> Option<Arc<CtyList>> {
    CtyList::parse(&c.data).ok().map(Arc::new)
}

/// Lista z lokalnej kopii przy starcie (także przy wyłączonym pobieraniu), z wpisem w Dzienniku.
pub fn load_cached() -> Option<Arc<CtyList>> {
    load_cached_from(crate::online::cache_dir().as_deref())
}

fn load_cached_from(dir: Option<&std::path::Path>) -> Option<Arc<CtyList>> {
    let mut found = None;
    crate::online::load_logged(&DATASET, dir, |c| {
        found = list(c);
        found.is_some()
    });
    found
}

/// Źródło listy krajów, wybierane według trybu pracy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Cty,
    BigCty,
}

impl Source {
    /// Big CTY w trybie Standard, CTY w trybie Contest.
    pub fn for_mode(mode: WorkMode) -> Self {
        match mode {
            WorkMode::Standard => Source::BigCty,
            WorkMode::Contest => Source::Cty,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Source::Cty => "CTY",
            Source::BigCty => "Big CTY",
        }
    }
}

// ---- Big CTY ---------------------------------------------------------------------------------

/// Kanał wydań Big CTY.
const BIG_FEED_URL: &str = "https://www.country-files.com/category/big-cty/feed/";
/// Każdy adres w łańcuchu pobrania musi być w tej witrynie.
const SITE: &str = "https://www.country-files.com/";
/// Początek adresu archiwum wydania: `…/bigcty/download/RRRR/bigcty-RRRRMMDD.zip`.
const ARCHIVE_PREFIX: &str = "https://www.country-files.com/bigcty/download/";
/// Limity: kanał i strona wydania, archiwum, rozpakowany `cty.csv`.
const MAX_PAGE: usize = 2 << 20;
const MAX_ZIP: usize = 8 << 20;
const MAX_CSV: usize = 4 << 20;

/// Kopia Big CTY: identyfikator wydania (np. `bigcty-20261130`) i tekst `cty.csv`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BigCty {
    pub release: String,
    pub csv: String,
}

/// Zbiór `big-cty`. Pobranie robi [`fetch_big`]: odpowiedzi to archiwum i jego adres.
pub static BIG_DATASET: Dataset<BigCty> =
    Dataset { id: "big-cty", name: big_name, describe: describe_big, urls: &[BIG_FEED_URL], interval: INTERVAL, parse: parse_big };

/// Adres w witrynie Country Files, bez znaków, które nie należą do adresu.
fn site_url(url: &str) -> Result<&str, String> {
    let ok = url.starts_with(SITE) && url.bytes().all(|c| c.is_ascii_graphic() && !matches!(c, b'"' | b'<' | b'>' | b'\\'));
    if ok { Ok(url) } else { Err(format!("adres spoza Country Files: {url}")) }
}

/// Adres strony najnowszego wydania: `<link>` pierwszego `<item>` kanału.
pub fn release_link(feed: &str) -> Result<String, String> {
    let item = feed.split("<item>").nth(1).ok_or("kanał bez wydań")?;
    let link = item.split("<link>").nth(1).and_then(|l| l.split("</link>").next()).ok_or("wydanie bez odnośnika")?;
    site_url(link.trim()).map(str::to_owned)
}

/// Adres archiwum ze strony wydania: `…/bigcty/download/RRRR/bigcty-RRRRMMDD.zip`.
pub fn archive_link(page: &str) -> Result<String, String> {
    for (i, _) in page.match_indices(ARCHIVE_PREFIX) {
        let rest = &page[i + ARCHIVE_PREFIX.len()..];
        let Some(end) = rest.find(".zip") else { continue };
        let tail = &rest[..end];
        let ok = tail.len() == 20
            && tail.as_bytes()[..4].iter().all(u8::is_ascii_digit)
            && tail[4..12] == *"/bigcty-"
            && tail.as_bytes()[12..].iter().all(u8::is_ascii_digit);
        if ok {
            return Ok(format!("{ARCHIVE_PREFIX}{tail}.zip"));
        }
    }
    Err("strona wydania bez odnośnika do archiwum Big CTY".into())
}

/// Identyfikator wydania z adresu archiwum (`bigcty-20261130`).
fn release_id(url: &str) -> String {
    url.rsplit('/').next().unwrap_or(url).trim_end_matches(".zip").to_owned()
}

fn u16_at(b: &[u8], i: usize) -> Result<usize, String> {
    b.get(i..i + 2).map(|x| usize::from(u16::from_le_bytes([x[0], x[1]]))).ok_or_else(|| "uszkodzone archiwum".into())
}

fn u32_at(b: &[u8], i: usize) -> Result<u32, String> {
    b.get(i..i + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]])).ok_or_else(|| "uszkodzone archiwum".into())
}

/// Plik `cty.csv` z archiwum ZIP (bez katalogów): odczyt katalogu centralnego, zapis
/// bez kompresji albo deflate, limit rozmiaru i suma CRC-32.
pub fn extract_cty_csv(zip: &[u8]) -> Result<String, String> {
    if zip.len() > MAX_ZIP {
        return Err("archiwum za duże".into());
    }
    // Koniec katalogu centralnego: sygnatura w ostatnich 64 KiB + 22 B.
    let from = zip.len().saturating_sub(22 + 0xFFFF);
    let eocd = (from..zip.len().saturating_sub(21)).rev().find(|&i| zip[i..i + 4] == [0x50, 0x4b, 0x05, 0x06]).ok_or("to nie jest archiwum ZIP")?;
    let count = u16_at(zip, eocd + 10)?;
    let mut at = u32_at(zip, eocd + 16)? as usize;
    for _ in 0..count {
        if u32_at(zip, at)? != 0x0201_4b50 {
            return Err("uszkodzone archiwum".into());
        }
        let method = u16_at(zip, at + 10)?;
        let crc = u32_at(zip, at + 16)?;
        let packed = u32_at(zip, at + 20)? as usize;
        let size = u32_at(zip, at + 24)? as usize;
        let (name_len, extra_len, comment_len) = (u16_at(zip, at + 28)?, u16_at(zip, at + 30)?, u16_at(zip, at + 32)?);
        let local = u32_at(zip, at + 42)? as usize;
        let name = zip.get(at + 46..at + 46 + name_len).ok_or("uszkodzone archiwum")?;
        at += 46 + name_len + extra_len + comment_len;
        if !name.eq_ignore_ascii_case(b"cty.csv") {
            continue;
        }
        if size > MAX_CSV || packed > MAX_ZIP {
            return Err("cty.csv w archiwum za duży".into());
        }
        if u32_at(zip, local)? != 0x0403_4b50 {
            return Err("uszkodzone archiwum".into());
        }
        let start = local + 30 + u16_at(zip, local + 26)? + u16_at(zip, local + 28)?;
        let data = zip.get(start..start + packed).ok_or("uszkodzone archiwum")?;
        let mut out = Vec::with_capacity(size);
        match method {
            0 => out.extend_from_slice(data),
            8 => {
                flate2::read::DeflateDecoder::new(data).take(MAX_CSV as u64 + 1).read_to_end(&mut out).map_err(|_| "uszkodzone archiwum")?;
            }
            m => return Err(format!("nieobsługiwana kompresja {m}")),
        }
        let mut sum = flate2::Crc::new();
        sum.update(&out);
        if out.len() != size || sum.sum() != crc {
            return Err("uszkodzone archiwum (rozmiar albo CRC)".into());
        }
        return Ok(String::from_utf8_lossy(&out).into_owned());
    }
    Err("archiwum bez cty.csv".into())
}

/// Odczyt pobrania Big CTY: archiwum i jego adres; przyjęte tylko, gdy parser rdzenia
/// odczyta listę krajów.
fn parse_big(bodies: &[Vec<u8>]) -> Result<BigCty, String> {
    let [zip, url] = bodies else { return Err("niepełne pobranie Big CTY".into()) };
    let url = std::str::from_utf8(url).map_err(|e| e.to_string())?;
    let csv = extract_cty_csv(zip)?;
    CtyList::parse(&csv).map_err(|e| e.to_string())?;
    Ok(BigCty { release: release_id(url), csv })
}

/// Pobranie Big CTY w trzech krokach: kanał, strona wydania, archiwum. Każdy adres musi być
/// w witrynie Country Files, a każda odpowiedź mieścić się w limicie.
pub async fn fetch_big(client: reqwest::Client, urls: &'static [&'static str]) -> Result<Vec<Vec<u8>>, String> {
    let feed_url = urls.first().ok_or("brak adresu kanału")?;
    let feed = crate::online::get_limited(&client, feed_url, MAX_PAGE).await?;
    let page_url = release_link(&String::from_utf8_lossy(&feed))?;
    crate::applog::debug(crate::online::SOURCE, format!("Big CTY: strona wydania {page_url}"));
    let page = crate::online::get_limited(&client, &page_url, MAX_PAGE).await?;
    let zip_url = archive_link(&String::from_utf8_lossy(&page))?;
    crate::applog::debug(crate::online::SOURCE, format!("Big CTY: archiwum {zip_url}"));
    let zip = crate::online::get_limited(&client, &zip_url, MAX_ZIP).await?;
    Ok(vec![zip, zip_url.into_bytes()])
}

/// Lista Big CTY z kopii albo z pobranego zbioru.
pub fn big_list(c: &Cached<BigCty>) -> Option<Arc<CtyList>> {
    CtyList::parse(&c.data.csv).ok().map(Arc::new)
}

/// Lista Big CTY z lokalnej kopii przy starcie, z wpisem w Dzienniku.
pub fn load_cached_big() -> Option<Arc<CtyList>> {
    load_cached_big_from(crate::online::cache_dir().as_deref())
}

fn load_cached_big_from(dir: Option<&std::path::Path>) -> Option<Arc<CtyList>> {
    let mut found = None;
    crate::online::load_logged(&BIG_DATASET, dir, |c| {
        found = big_list(c);
        found.is_some()
    });
    found
}

/// Strumień kopii i pobrań Big CTY dla subskrypcji.
pub fn big_stream() -> impl iced::futures::Stream<Item = Cached<BigCty>> {
    crate::online::stream_with(&BIG_DATASET, fetch_big)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::online::{Schedule, next_fetch};

    const WZOR: &str = include_str!("../../core/testdata/cty.csv");

    #[test]
    fn harmonogram_co_7_dni() {
        let day = 24 * 3600;
        let s = Schedule { last_ok: Some(1_000_000), ..Default::default() };
        assert_eq!(next_fetch(1_000_000 + day, &s, DATASET.interval), 1_000_000 + 7 * day);
        // Kopia starsza niż 7 dni: pobranie od razu przy starcie.
        let now = 1_000_000 + 8 * day;
        assert!(next_fetch(now, &s, DATASET.interval) <= now);
        // Brak kopii: od razu.
        assert!(next_fetch(now, &Schedule::default(), DATASET.interval) <= now);
    }

    /// Archiwum ZIP z plików (nazwa, treść, kompresja deflate).
    fn zip(files: &[(&str, &[u8], bool)]) -> Vec<u8> {
        use std::io::Write;
        let (mut out, mut central) = (Vec::new(), Vec::new());
        for (name, data, deflate) in files {
            let packed = if *deflate {
                let mut e = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
                e.write_all(data).unwrap();
                e.finish().unwrap()
            } else {
                data.to_vec()
            };
            let mut crc = flate2::Crc::new();
            crc.update(data);
            let method: u16 = if *deflate { 8 } else { 0 };
            let offset = out.len() as u32;
            let common = |b: &mut Vec<u8>| {
                b.extend_from_slice(&method.to_le_bytes());
                b.extend_from_slice(&[0, 0, 0, 0]);
                b.extend_from_slice(&crc.sum().to_le_bytes());
                b.extend_from_slice(&(packed.len() as u32).to_le_bytes());
                b.extend_from_slice(&(data.len() as u32).to_le_bytes());
                b.extend_from_slice(&(name.len() as u16).to_le_bytes());
                b.extend_from_slice(&[0, 0]);
            };
            out.extend_from_slice(&[0x50, 0x4b, 3, 4, 20, 0, 0, 0]);
            common(&mut out);
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(&packed);
            central.extend_from_slice(&[0x50, 0x4b, 1, 2, 20, 0, 20, 0, 0, 0]);
            common(&mut central);
            central.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            central.extend_from_slice(&offset.to_le_bytes());
            central.extend_from_slice(name.as_bytes());
        }
        let (dir_at, dir_len) = (out.len() as u32, central.len() as u32);
        out.extend_from_slice(&central);
        out.extend_from_slice(&[0x50, 0x4b, 5, 6, 0, 0, 0, 0]);
        out.extend_from_slice(&(files.len() as u16).to_le_bytes());
        out.extend_from_slice(&(files.len() as u16).to_le_bytes());
        out.extend_from_slice(&dir_len.to_le_bytes());
        out.extend_from_slice(&dir_at.to_le_bytes());
        out.extend_from_slice(&[0, 0]);
        out
    }

    const ARCHIVE: &str = "https://www.country-files.com/bigcty/download/2026/bigcty-20261130.zip";

    #[test]
    fn odczyt_wydania_big_cty() {
        let feed = "<rss><channel><link>https://www.country-files.com</link>\
            <item><title>Big CTY – 30 November 2026</title><link>https://www.country-files.com/big-cty-30-november-2026/</link></item>\
            <item><link>https://www.country-files.com/big-cty-26-november-2026/</link></item></channel></rss>";
        assert_eq!(release_link(feed).unwrap(), "https://www.country-files.com/big-cty-30-november-2026/");
        let page = format!("<a href=\"https://www.country-files.com/bigcty/download/bigcty.zip\">x</a> <a href=\"{ARCHIVE}\">download</a>");
        assert_eq!(archive_link(&page).unwrap(), ARCHIVE);
        let z = zip(&[("README.TXT", b"Big CTY", false), ("cty.csv", WZOR.as_bytes(), true), ("cty.dat", b"x", true)]);
        let big = parse_big(&[z, ARCHIVE.as_bytes().to_vec()]).unwrap();
        assert_eq!(big.release, "bigcty-20261130");
        assert_eq!(big.csv, WZOR);
        let c = Cached { fetched_at: 0, data: big };
        assert_eq!(big_list(&c).unwrap().lookup("SP9ABC").unwrap().dxcc, 269);
        // Bez kompresji też.
        assert!(extract_cty_csv(&zip(&[("CTY.CSV", WZOR.as_bytes(), false)])).is_ok());
    }

    #[test]
    fn odrzucenie_obcej_domeny() {
        let feed = "<item><link>https://evil.example/big-cty/</link></item>";
        assert!(release_link(feed).is_err());
        assert!(release_link("<item><link>http://www.country-files.com/big-cty/</link></item>").is_err(), "bez HTTPS");
        assert!(release_link("<rss></rss>").is_err());
        assert!(archive_link("<a href=\"https://evil.example/bigcty/download/2026/bigcty-20261130.zip\">").is_err());
        assert!(archive_link("<a href=\"https://www.country-files.com/bigcty/download/2026/../../x/bigcty-20261130.zip\">").is_err());
    }

    #[test]
    fn uszkodzone_duze_i_bez_cty_csv() {
        assert_eq!(extract_cty_csv(&zip(&[("cty.dat", b"x", true)])).unwrap_err(), "archiwum bez cty.csv");
        assert!(extract_cty_csv(b"<html>nie archiwum</html>").is_err());
        let mut z = zip(&[("cty.csv", WZOR.as_bytes(), true)]);
        z[60] ^= 0xff;
        assert!(extract_cty_csv(&z).is_err(), "uszkodzone dane");
        assert!(extract_cty_csv(&z[..z.len() / 2]).is_err(), "ucięte archiwum");
        assert!(extract_cty_csv(&vec![0u8; MAX_ZIP + 1]).unwrap_err().contains("za duże"));
        let big = vec![b' '; MAX_CSV + 1];
        assert!(extract_cty_csv(&zip(&[("cty.csv", &big, true)])).unwrap_err().contains("za duży"));
        // Archiwum z innym plikiem zamiast listy krajów.
        let z = zip(&[("cty.csv", b"<html>Service unavailable</html>", true)]);
        assert!(parse_big(&[z, ARCHIVE.as_bytes().to_vec()]).is_err());
        assert!(parse_big(&[]).is_err());
    }

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("oxilog-cty-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn dwie_niezalezne_kopie() {
        use crate::online::{attempt, load};
        let d = tmp("kopie");
        // Kopia CTY w dotychczasowym formacie i nazwie: `cty.json` z tekstem pliku.
        std::fs::create_dir_all(&d).unwrap();
        let old = serde_json::json!({ "fetched_at": 100, "data": WZOR }).to_string();
        std::fs::write(d.join("cty.json"), old).unwrap();
        let c = load::<String>(&d, DATASET.id).unwrap();
        assert_eq!(list(&c).unwrap().lookup("SP9ABC").unwrap().dxcc, 269);
        assert_ne!(DATASET.id, BIG_DATASET.id);

        // Udane pobranie Big CTY zapisuje własną kopię i nie dotyka CTY.
        let (mut s_cty, mut s_big) = (Schedule { last_ok: Some(100), ..Default::default() }, Schedule::default());
        let good = vec![zip(&[("cty.csv", WZOR.as_bytes(), true)]), ARCHIVE.as_bytes().to_vec()];
        attempt(&BIG_DATASET, Some(&d), Ok(good), 200, &mut s_big).unwrap();
        assert_eq!(load::<BigCty>(&d, BIG_DATASET.id).unwrap().data.release, "bigcty-20261130");

        // Błąd Big CTY (sieć albo uszkodzone archiwum): poprzednia kopia zostaje, harmonogram
        // Big CTY się wydłuża, a CTY bez zmian.
        let bad = vec![b"<html>".to_vec(), ARCHIVE.as_bytes().to_vec()];
        assert!(attempt(&BIG_DATASET, Some(&d), Ok(bad), 300, &mut s_big).is_err());
        assert!(attempt(&BIG_DATASET, Some(&d), Err("brak sieci".into()), 400, &mut s_big).is_err());
        assert_eq!(s_big.failures, 2);
        let kept = load::<BigCty>(&d, BIG_DATASET.id).unwrap();
        assert_eq!((kept.fetched_at, kept.data.csv.as_str()), (200, WZOR));
        assert_eq!(load::<String>(&d, DATASET.id).unwrap().fetched_at, 100);
        assert_eq!(s_cty.failures, 0);
        assert_eq!(next_fetch(400, &s_cty, DATASET.interval), 100 + DATASET.interval.as_secs() as i64);
        assert!(next_fetch(400, &s_big, BIG_DATASET.interval) < 400 + 3600, "ponowienie Big CTY wkrótce");

        // Udane pobranie CTY nie zmienia kopii Big CTY.
        attempt(&DATASET, Some(&d), Ok(vec![WZOR.as_bytes().to_vec()]), 500, &mut s_cty).unwrap();
        assert_eq!(load::<BigCty>(&d, BIG_DATASET.id).unwrap().fetched_at, 200);
    }

    #[test]
    fn opisy_do_dziennika() {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        assert_eq!(cty_name(), "CTY");
        assert_eq!(big_name(), "Big CTY");
        let n = CtyList::parse(WZOR).unwrap().len();
        assert!(n >= 300);
        assert_eq!(describe_cty(&WZOR.to_owned()), format!("{n} krajów"));
        let big = BigCty { release: "bigcty-20261130".into(), csv: include_str!("../../core/testdata/big-cty.csv").into() };
        let nb = CtyList::parse(&big.csv).unwrap().len();
        assert_eq!(describe_big(&big), format!("wydanie bigcty-20261130, {nb} krajów"));
        crate::i18n::set_lang(crate::i18n::Lang::En);
        assert_eq!(describe_cty(&WZOR.to_owned()), format!("{n} entities"));
    }

    #[test]
    fn kopie_przy_starcie_z_wpisem() {
        let d = tmp("start");
        assert!(load_cached_from(Some(&d)).is_none() && load_cached_big_from(Some(&d)).is_none());
        crate::online::save(&d, DATASET.id, &Cached { fetched_at: 100, data: WZOR.to_owned() }).unwrap();
        let big = BigCty { release: "bigcty-20261130".into(), csv: WZOR.to_owned() };
        crate::online::save(&d, BIG_DATASET.id, &Cached { fetched_at: 100, data: big }).unwrap();
        assert!(load_cached_from(Some(&d)).is_some() && load_cached_big_from(Some(&d)).is_some());
        // Kopia z tekstem, którego parser nie przyjmuje, jest nieczytelna.
        crate::online::save(&d, DATASET.id, &Cached { fetched_at: 100, data: "<html>".to_owned() }).unwrap();
        assert!(load_cached_from(Some(&d)).is_none());
        let warn = crate::applog::with(|l| {
            l.shown(crate::applog::Level::Warn).any(|e| e.source == crate::online::SOURCE && e.text.contains("CTY") && !e.text.contains("Big"))
        });
        assert!(warn);
    }

    #[test]
    fn zrodlo_wedlug_trybu() {
        assert_eq!(Source::for_mode(WorkMode::Standard), Source::BigCty);
        assert_eq!(Source::for_mode(WorkMode::Contest), Source::Cty);
    }

    #[test]
    fn odczyt_odrzuca_inny_plik() {
        assert!(parse(&[WZOR.as_bytes().to_vec()]).is_ok());
        assert!(parse(&[b"<html>Service unavailable</html>".to_vec()]).is_err());
        assert!(parse(&[]).is_err());
        let c = Cached { fetched_at: 0, data: WZOR.to_string() };
        assert_eq!(list(&c).unwrap().lookup("SP9ABC").unwrap().dxcc, 269);
    }
}
