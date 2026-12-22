//! Dane z internetu pobierane w tle (add-space-weather D3, D4).
//!
//! Zbiór danych ([`Dataset`]) ma adresy, odstęp odświeżania i parser. Harmonogram
//! ([`next_fetch`]) i obsługa jednej próby ([`attempt`]) są czystymi funkcjami z czasem
//! podanym z zewnątrz, więc testy nie potrzebują sieci ani czekania. Kopia lokalna to plik
//! `<katalog danych>/oxilog/cache/<id>.json` zapisywany atomowo.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Opis zbioru danych.
pub struct Dataset<T> {
    /// Nazwa pliku kopii (`cache/<id>.json`).
    pub id: &'static str,
    /// Nazwa zbioru we wpisach Dziennika, po angielsku.
    pub log_name: &'static str,
    /// Opis nowych wartości do wpisu o aktualizacji, po angielsku.
    pub log_describe: fn(&T) -> String,
    /// Adresy pobierane przy każdej próbie, w tej kolejności.
    pub urls: &'static [&'static str],
    /// Zwykły odstęp odświeżania.
    pub interval: Duration,
    /// Odczyt odpowiedzi (po jednej na adres) do wartości zapisywanej w kopii.
    pub parse: fn(&[Vec<u8>]) -> Result<T, String>,
}

/// Wartości zbioru z chwilą pobrania (sekundy od 1970-01-01 UTC).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cached<T> {
    pub fetched_at: i64,
    pub data: T,
}

/// Stan harmonogramu jednego zbioru.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Schedule {
    /// Chwila ostatniego udanego pobrania (albo pobrania kopii wczytanej przy starcie).
    pub last_ok: Option<i64>,
    /// Kolejne nieudane próby od ostatniego sukcesu.
    pub failures: u32,
    /// Chwila ostatniej próby.
    pub last_try: Option<i64>,
}

/// Odstęp ponowienia po `failures` nieudanych próbach: 5, 15, 30, 60 min, potem dwa razy
/// dłużej, ale nigdy dłużej niż zwykły odstęp zbioru.
pub fn backoff(failures: u32, interval: Duration) -> Duration {
    const MIN: u64 = 60;
    let secs = match failures {
        0 => return interval,
        1 => 5 * MIN,
        2 => 15 * MIN,
        3 => 30 * MIN,
        n => (60 * MIN).saturating_mul(1u64 << (n - 4).min(16)),
    };
    Duration::from_secs(secs).min(interval)
}

/// Chwila następnego pobrania. Bez kopii i bez prób: od razu (`now`).
pub fn next_fetch(now: i64, s: &Schedule, interval: Duration) -> i64 {
    if s.failures > 0
        && let Some(t) = s.last_try
    {
        return t + backoff(s.failures, interval).as_secs() as i64;
    }
    s.last_ok.map_or(now, |t| t + interval.as_secs() as i64)
}

/// Odstęp zbioru; w wersji debug można go skrócić zmienną `OXILOG_ONLINE_INTERVAL_S`
/// (sekundy) do ręcznego sprawdzania odświeżania.
fn effective_interval(interval: Duration) -> Duration {
    if cfg!(debug_assertions)
        && let Some(secs) = std::env::var("OXILOG_ONLINE_INTERVAL_S").ok().and_then(|v| v.parse::<u64>().ok())
    {
        return Duration::from_secs(secs.max(10));
    }
    interval
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// Katalog kopii: `<katalog danych>/oxilog/cache`.
pub fn cache_dir() -> Option<PathBuf> {
    crate::store::dir().map(|d| d.join("cache"))
}

fn cache_file(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.json"))
}

/// Kopia z katalogu; brak pliku albo plik uszkodzony to brak kopii.
pub fn load<T: DeserializeOwned>(dir: &Path, id: &str) -> Option<Cached<T>> {
    let text = fs::read(cache_file(dir, id)).ok()?;
    serde_json::from_slice(&text).ok()
}

/// Zapis atomowy: plik tymczasowy i zmiana nazwy, więc przerwany zapis nie psuje kopii.
pub fn save<T: Serialize>(dir: &Path, id: &str, c: &Cached<T>) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let text = serde_json::to_vec(c).map_err(io::Error::other)?;
    let tmp = dir.join(format!("{id}.json.tmp"));
    fs::write(&tmp, text)?;
    fs::rename(tmp, cache_file(dir, id))
}

/// Udana próba: nowe wartości i ewentualny błąd zapisu kopii.
#[derive(Debug)]
pub struct Fetched<T> {
    pub cached: Cached<T>,
    pub save_error: Option<String>,
}

/// Jedna próba pobrania: wynik pobrania (`Err` dla błędu sieci) → nowe wartości albo błąd.
/// Sukces zapisuje kopię i zeruje licznik błędów; błąd sieci albo odczytu zostawia
/// poprzednią kopię i wydłuża odstęp ponowienia.
pub fn attempt<T: Serialize>(
    ds: &Dataset<T>,
    dir: Option<&Path>,
    fetched: Result<Vec<Vec<u8>>, String>,
    now: i64,
    s: &mut Schedule,
) -> Result<Fetched<T>, String> {
    s.last_try = Some(now);
    let data = fetched.and_then(|bodies| (ds.parse)(&bodies));
    match data {
        Ok(data) => {
            let c = Cached { fetched_at: now, data };
            // Brak zapisu kopii nie unieważnia świeżych danych; spróbujemy przy następnym pobraniu.
            let save_error = dir.and_then(|dir| save(dir, ds.id, &c).err()).map(|e| e.to_string());
            s.last_ok = Some(now);
            s.failures = 0;
            Ok(Fetched { cached: c, save_error })
        }
        Err(e) => {
            s.failures = s.failures.saturating_add(1);
            Err(e)
        }
    }
}

/// Pętla zbioru: wczytuje kopię i przekazuje ją od razu, potem śpi do terminu, pobiera,
/// odczytuje i przekazuje nowe wartości. Pobieranie jest wstrzykiwane; uśpiona pętla nie
/// zużywa procesora (D3).
pub async fn run<T, F, Fut>(ds: &Dataset<T>, dir: Option<PathBuf>, mut fetch: F, mut emit: impl FnMut(Cached<T>) -> bool)
where
    T: Serialize + DeserializeOwned + Clone,
    F: FnMut(&'static [&'static str]) -> Fut,
    Fut: Future<Output = Result<Vec<Vec<u8>>, String>>,
{
    let interval = effective_interval(ds.interval);
    let mut s = Schedule::default();
    if let Some(c) = dir.as_deref().and_then(|d| load::<T>(d, ds.id)) {
        s.last_ok = Some(c.fetched_at);
        if !emit(c) {
            return;
        }
    }
    loop {
        let wait = next_fetch(now(), &s, interval) - now();
        if wait > 0 {
            tokio::time::sleep(Duration::from_secs(wait as u64)).await;
        }
        crate::applog::info(SOURCE, format!("Downloading: {}", ds.log_name));
        let fetched = fetch(ds.urls).await;
        if let Some(c) = logged_attempt(ds, dir.as_deref(), fetched, now(), &mut s, interval)
            && !emit(c)
        {
            return;
        }
    }
}

/// Próba z wpisami w Dzienniku: aktualizacja (INFO), błąd zapisu kopii (WARN) albo błąd
/// pobrania z czasem następnej próby (WARN).
pub fn logged_attempt<T: Serialize>(
    ds: &Dataset<T>,
    dir: Option<&Path>,
    fetched: Result<Vec<Vec<u8>>, String>,
    now: i64,
    s: &mut Schedule,
    interval: Duration,
) -> Option<Cached<T>> {
    let name = ds.log_name;
    match attempt(ds, dir, fetched, now, s) {
        Ok(f) => {
            let details = (ds.log_describe)(&f.cached.data);
            match (f.save_error, dir.is_some()) {
                (None, true) => crate::applog::info(SOURCE, format!("Updated {name}: {details}; copy saved")),
                (None, false) => crate::applog::info(SOURCE, format!("Updated {name}: {details}")),
                (Some(e), _) => {
                    crate::applog::info(SOURCE, format!("Updated {name}: {details}"));
                    crate::applog::warn(SOURCE, format!("Could not save the {name} copy: {e}"));
                }
            }
            Some(f.cached)
        }
        Err(e) => {
            let next = oxilog_core::time::format_utc(next_fetch(now, s, interval));
            crate::applog::warn(SOURCE, format!("Downloading {name} failed: {e}. Next attempt: {next}"));
            None
        }
    }
}

/// Źródło wpisów Dziennika o danych z internetu.
pub const SOURCE: &str = "online";

/// Kopia zbioru wczytana przy starcie, z jednym wpisem w Dzienniku: data kopii, brak kopii
/// albo kopia nieczytelna. Kopia, której `check` nie przyjmuje, też jest nieczytelna.
pub fn load_logged<T: DeserializeOwned>(ds: &Dataset<T>, dir: Option<&Path>, check: impl FnOnce(&Cached<T>) -> bool) -> Option<Cached<T>> {
    let name = ds.log_name;
    let file = dir.map(|d| cache_file(d, ds.id));
    let exists = file.as_ref().is_some_and(|f| f.exists());
    match dir.and_then(|d| load::<T>(d, ds.id)).filter(|c| check(c)) {
        Some(c) => {
            crate::applog::info(SOURCE, format!("Loaded the {name} copy from {}", oxilog_core::time::format_utc(c.fetched_at)));
            Some(c)
        }
        None if exists => {
            crate::applog::warn(SOURCE, format!("The local copy of {name} is unreadable"));
            None
        }
        None => {
            crate::applog::info(SOURCE, format!("No local copy of {name}"));
            None
        }
    }
}

/// Limit czasu jednego zapytania (D2).
const TIMEOUT: Duration = Duration::from_secs(20);

/// Nagłówek `User-Agent`: nazwa i wersja programu, nic więcej (wymaganie „Zapytania bez
/// danych użytkownika”).
fn user_agent() -> String {
    format!("OxiLog/{}", env!("CARGO_PKG_VERSION"))
}

/// Zapytanie o jeden adres: tylko adres i `User-Agent`.
pub(crate) fn request(client: &reqwest::Client, url: &str) -> reqwest::Result<reqwest::Request> {
    client.get(url).header(reqwest::header::USER_AGENT, user_agent()).timeout(TIMEOUT).build()
}

/// Pobiera kolejno wszystkie adresy zbioru przez HTTPS. Błąd któregokolwiek to błąd próby.
pub async fn fetch_https(client: reqwest::Client, urls: &'static [&'static str]) -> Result<Vec<Vec<u8>>, String> {
    let mut bodies = Vec::with_capacity(urls.len());
    for url in urls {
        let req = request(&client, url).map_err(|e| e.to_string())?;
        let resp = client.execute(req).await.and_then(reqwest::Response::error_for_status).map_err(|e| e.to_string())?;
        bodies.push(resp.bytes().await.map_err(|e| e.to_string())?.to_vec());
    }
    Ok(bodies)
}

/// Pobiera jeden adres z limitem rozmiaru odpowiedzi (use-big-cty-in-standard): większa
/// odpowiedź to błąd próby, a nie zapełniona pamięć.
pub async fn get_limited(client: &reqwest::Client, url: &str, max: usize) -> Result<Vec<u8>, String> {
    let req = request(client, url).map_err(|e| e.to_string())?;
    let mut resp = client.execute(req).await.and_then(reqwest::Response::error_for_status).map_err(|e| e.to_string())?;
    if resp.content_length().is_some_and(|n| n > max as u64) {
        return Err(format!("response larger than {max} B"));
    }
    let mut body = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| e.to_string())? {
        if body.len() + chunk.len() > max {
            return Err(format!("response larger than {max} B"));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// Strumień nowych wartości zbioru dla subskrypcji iced: najpierw kopia lokalna, potem
/// kolejne pobrania. Usunięcie subskrypcji (wyłączenie pobierania) kończy pętlę (D3).
pub fn stream<T>(ds: &'static Dataset<T>) -> impl iced::futures::Stream<Item = Cached<T>> + use<T>
where
    T: Serialize + DeserializeOwned + Clone + Send + 'static,
{
    stream_with(ds, fetch_https)
}

/// Jak [`stream`], z własnym pobieraniem (np. kilka kroków zależnych od odpowiedzi).
pub fn stream_with<T, F, Fut>(ds: &'static Dataset<T>, fetch: F) -> impl iced::futures::Stream<Item = Cached<T>> + use<T, F, Fut>
where
    T: Serialize + DeserializeOwned + Clone + Send + 'static,
    F: Fn(reqwest::Client, &'static [&'static str]) -> Fut + Send + 'static,
    Fut: Future<Output = Result<Vec<Vec<u8>>, String>> + Send + 'static,
{
    iced::stream::channel(4, async move |mut out: iced::futures::channel::mpsc::Sender<Cached<T>>| {
        let client = reqwest::Client::new();
        let fetch = move |urls| fetch(client.clone(), urls);
        // Pełny kanał (aplikacja zajęta) gubi tę wartość, ale nie kończy pętli; koniec tylko po
        // zamknięciu kanału, czyli usunięciu subskrypcji.
        run(ds, cache_dir(), fetch, move |c| out.try_send(c).map_or_else(|e| !e.is_disconnected(), |()| true)).await;
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: i64 = 3600;
    const M: i64 = 60;

    fn parse_num(bodies: &[Vec<u8>]) -> Result<u32, String> {
        std::str::from_utf8(&bodies[0]).ok().and_then(|t| t.trim().parse().ok()).ok_or_else(|| "bad format".to_owned())
    }

    fn describe_num(n: &u32) -> String {
        format!("value {n}")
    }

    const DS: Dataset<u32> = Dataset {
        id: "test",
        log_name: "test set",
        log_describe: describe_num,
        urls: &["https://example.invalid/x"],
        interval: Duration::from_secs(3 * 3600),
        parse: parse_num,
    };

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("oxilog-online-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn start_ze_swieza_kopia_bez_pobrania() {
        let d = tmp("swieza");
        save(&d, DS.id, &Cached { fetched_at: 1000 * H, data: 7u32 }).unwrap();
        let c: Cached<u32> = load(&d, DS.id).unwrap();
        let s = Schedule { last_ok: Some(c.fetched_at), ..Schedule::default() };
        // Godzina po pobraniu: następne pobranie dopiero 3 h po kopii.
        assert_eq!(next_fetch(1001 * H, &s, DS.interval), 1003 * H);
    }

    #[test]
    fn start_ze_stara_kopia_pobiera_od_razu() {
        let s = Schedule { last_ok: Some(1000 * H), ..Schedule::default() };
        let now = 1005 * H;
        assert!(next_fetch(now, &s, DS.interval) <= now);
        assert_eq!(next_fetch(now, &Schedule::default(), DS.interval), now, "bez kopii od razu");
    }

    #[test]
    fn nieudane_proby_wydluzaja_odstep() {
        let mut s = Schedule::default();
        let mut now = 0;
        let mut gaps = Vec::new();
        for _ in 0..8 {
            assert!(attempt(&DS, None, Err("brak sieci".into()), now, &mut s).is_err());
            let next = next_fetch(now, &s, DS.interval);
            gaps.push((next - now) / M);
            now = next;
        }
        assert_eq!(gaps, [5, 15, 30, 60, 120, 180, 180, 180]);
        // Pierwsze ponowienie najpóźniej po 15 min (wymaganie „Ponawianie po błędzie”).
        assert!(gaps[0] <= 15);
        // Sukces zeruje licznik: następne pobranie po zwykłym odstępie.
        let body = b"4".to_vec();
        assert_eq!(attempt(&DS, None, Ok(vec![body]), now, &mut s).unwrap().cached.data, 4);
        assert_eq!(next_fetch(now, &s, DS.interval) - now, 3 * H);
    }

    #[test]
    fn blad_odczytu_zachowuje_kopie() {
        let d = tmp("blad");
        let mut s = Schedule::default();
        attempt(&DS, Some(&d), Ok(vec![b"12".to_vec()]), 100, &mut s).unwrap();
        assert!(attempt(&DS, Some(&d), Ok(vec![b"<html>".to_vec()]), 200, &mut s).is_err());
        assert_eq!(s.failures, 1);
        assert_eq!(load::<u32>(&d, DS.id), Some(Cached { fetched_at: 100, data: 12 }));
    }

    #[test]
    fn uszkodzona_kopia_to_brak_kopii() {
        let d = tmp("uszkodzona");
        fs::create_dir_all(&d).unwrap();
        fs::write(cache_file(&d, DS.id), "{\"fetched_at\": 1, \"da").unwrap();
        assert_eq!(load::<u32>(&d, DS.id), None);
        assert_eq!(load::<u32>(&tmp("brak"), DS.id), None);
    }

    #[tokio::test]
    async fn petla_przekazuje_kopie_i_nowe_dane() {
        let d = tmp("petla");
        // Kopia sprzed 5 h: pętla przekazuje ją, a potem od razu pobiera.
        save(&d, DS.id, &Cached { fetched_at: now() - 5 * H, data: 1u32 }).unwrap();
        let mut got = Vec::new();
        run(&DS, Some(d.clone()), |_| async { Ok(vec![b"2".to_vec()]) }, |c| {
            got.push(c.data);
            got.len() < 2
        })
        .await;
        assert_eq!(got, [1, 2]);
        assert_eq!(load::<u32>(&d, DS.id).unwrap().data, 2);
    }

    use crate::applog::Level;

    /// Wpisy źródła `online` zawierające wszystkie fragmenty.
    fn entries(level: Level, parts: &[&str]) -> usize {
        crate::applog::with(|l| {
            l.shown(Level::Debug).filter(|e| e.level == level && e.source == SOURCE && parts.iter().all(|p| e.text.contains(p))).count()
        })
    }

    #[test]
    fn wpisy_proby_sukcesu_i_bledu() {
        // Wpisy tylko do Dziennika są po angielsku także przy polskim interfejsie (english-app-log).
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let d = tmp("wpisy");
        let mut s = Schedule::default();
        // Sukces z zapisem kopii.
        let c = logged_attempt(&DS, Some(&d), Ok(vec![b"7101".to_vec()]), 100 * H, &mut s, DS.interval).unwrap();
        assert_eq!(c.data, 7101);
        assert_eq!(entries(Level::Info, &["Updated test set: value 7101; copy saved"]), 1);
        // Błąd sieci: WARN z przyczyną i czasem ponowienia po 5 min, kopia bez zmian.
        let err = format!("no network {}", std::process::id());
        assert!(logged_attempt(&DS, Some(&d), Err(err.clone()), 200 * H, &mut s, DS.interval).is_none());
        let next = oxilog_core::time::format_utc(200 * H + 5 * M);
        assert_eq!(entries(Level::Warn, &[&format!("Downloading test set failed: {err}. Next attempt: {next}")]), 1);
        // Odrzucone dane przy ponowieniu: kolejny WARN z przyczyną i dłuższym odstępem.
        assert!(logged_attempt(&DS, Some(&d), Ok(vec![b"<html>".to_vec()]), 201 * H, &mut s, DS.interval).is_none());
        let next = oxilog_core::time::format_utc(201 * H + 15 * M);
        assert_eq!(entries(Level::Warn, &["Downloading test set failed: bad format", &next]), 1);
        assert_eq!(load::<u32>(&d, DS.id).unwrap().data, 7101);
        // Sukces po ponowieniu.
        logged_attempt(&DS, Some(&d), Ok(vec![b"7102".to_vec()]), 202 * H, &mut s, DS.interval).unwrap();
        assert_eq!(entries(Level::Info, &["value 7102"]), 1);
        // Nieudany zapis kopii: dane są, a w Dzienniku WARN.
        let file = tmp("plik-zamiast-katalogu");
        fs::write(&file, "x").unwrap();
        logged_attempt(&DS, Some(&file), Ok(vec![b"7103".to_vec()]), 203 * H, &mut s, DS.interval).unwrap();
        assert_eq!(entries(Level::Info, &["Updated test set: value 7103"]), 1);
        assert_eq!(entries(Level::Warn, &["Could not save the test set copy: "]), 1);
        assert_eq!(entries(Level::Warn, &["test set"]), 3);
    }

    #[tokio::test]
    async fn swieza_kopia_bez_proby_a_stara_z_proba() {
        let ds = Dataset { log_name: "fresh set", ..DS };
        let d = tmp("swieza-wpisy");
        // Świeża kopia: przekazana od razu, bez próby pobrania.
        save(&d, ds.id, &Cached { fetched_at: now() - H, data: 7201u32 }).unwrap();
        run(&ds, Some(d.clone()), |_| async { Ok(vec![b"7202".to_vec()]) }, |_| false).await;
        assert_eq!(entries(Level::Info, &["fresh set"]), 0);
        // Stara kopia: próba i aktualizacja.
        save(&d, ds.id, &Cached { fetched_at: now() - 5 * H, data: 7201u32 }).unwrap();
        let mut n = 0;
        run(&ds, Some(d.clone()), |_| async { Ok(vec![b"7203".to_vec()]) }, |_| {
            n += 1;
            n < 2
        })
        .await;
        assert_eq!(entries(Level::Info, &["fresh set"]), 2, "próba i aktualizacja");
        assert_eq!(entries(Level::Info, &["Downloading: fresh set"]), 1);
        assert_eq!(entries(Level::Info, &["Updated fresh set: value 7203"]), 1);
    }

    #[test]
    fn kopia_przy_starcie() {
        let ds = Dataset { log_name: "start set", ..DS };
        let d = tmp("start");
        assert!(load_logged(&ds, Some(&d), |_| true).is_none());
        assert_eq!(entries(Level::Info, &["No local copy of start set"]), 1, "brak kopii");
        save(&d, ds.id, &Cached { fetched_at: 1_766_000_000, data: 1u32 }).unwrap();
        assert_eq!(load_logged(&ds, Some(&d), |_| true).unwrap().data, 1);
        assert_eq!(entries(Level::Info, &[&format!("Loaded the start set copy from {}", oxilog_core::time::format_utc(1_766_000_000))]), 1);
        fs::write(cache_file(&d, ds.id), "{uszkodzona").unwrap();
        assert!(load_logged(&ds, Some(&d), |_| true).is_none());
        assert_eq!(entries(Level::Warn, &["The local copy of start set is unreadable"]), 1, "kopia nieczytelna");
        assert_eq!(entries(Level::Info, &["start set"]), 2);
    }

    #[test]
    fn zapytanie_bez_danych_uzytkownika() {
        let client = reqwest::Client::new();
        let req = request(&client, "https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json").unwrap();
        assert_eq!(req.url().as_str(), "https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json");
        assert_eq!(req.url().query(), None);
        let names: Vec<_> = req.headers().keys().map(|k| k.as_str().to_owned()).collect();
        assert_eq!(names, ["user-agent"]);
        assert_eq!(req.headers()["user-agent"], format!("OxiLog/{}", env!("CARGO_PKG_VERSION")).as_str());
        assert_eq!(req.timeout(), Some(&TIMEOUT));
    }
}
