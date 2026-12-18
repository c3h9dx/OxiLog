//! Zbiór „cty”: lista krajów DXCC z Country Files (add-dxcc, design.md D1), pobierana
//! w tle przez usługę `online` co 7 dni. Kopia lokalna to tekst pliku `cty.csv`
//! sprawdzony parserem rdzenia, więc uszkodzony plik nie zastępuje dobrej kopii.

use std::sync::Arc;
use std::time::Duration;

use hlog_core::dxcc::CtyList;

use crate::online::{Cached, Dataset};

const CTY_URL: &str = "https://www.country-files.com/cty/cty.csv";

/// Odstęp odświeżania listy krajów.
pub const INTERVAL: Duration = Duration::from_secs(7 * 24 * 3600);

/// Zbiór `cty`: tekst `cty.csv`.
pub static DATASET: Dataset<String> = Dataset { id: "cty", urls: &[CTY_URL], interval: INTERVAL, parse };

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

/// Lista z lokalnej kopii przy starcie (także przy wyłączonym pobieraniu).
pub fn load_cached() -> Option<Arc<CtyList>> {
    let dir = crate::online::cache_dir()?;
    list(&crate::online::load::<String>(&dir, DATASET.id)?)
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

    #[test]
    fn odczyt_odrzuca_inny_plik() {
        assert!(parse(&[WZOR.as_bytes().to_vec()]).is_ok());
        assert!(parse(&[b"<html>Service unavailable</html>".to_vec()]).is_err());
        assert!(parse(&[]).is_err());
        let c = Cached { fetched_at: 0, data: WZOR.to_string() };
        assert_eq!(list(&c).unwrap().lookup("SP9ABC").unwrap().dxcc, 269);
    }
}
