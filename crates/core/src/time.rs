//! Czas UTC w formacie z kontraktu schematu: `YYYY-MM-DDTHH:MM:SSZ` (design.md, D4).

use std::time::{SystemTime, UNIX_EPOCH};

/// Bieżący czas UTC.
pub fn now_utc() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    format_utc(secs)
}

/// Sekundy od 1970-01-01 UTC jako tekst `YYYY-MM-DDTHH:MM:SSZ`.
pub fn format_utc(secs: i64) -> String {
    let (y, m, d) = civil_from_days(secs.div_euclid(86_400));
    let s = secs.rem_euclid(86_400);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", s / 3600, s % 3600 / 60, s % 60)
}

/// Sprawdza, czy tekst jest poprawnym czasem UTC w formacie `YYYY-MM-DDTHH:MM:SSZ`.
pub fn is_utc(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' || b[19] != b'Z' {
        return false;
    }
    let num = |r: std::ops::Range<usize>| -> Option<u32> {
        let part = &s[r];
        part.bytes().all(|c| c.is_ascii_digit()).then(|| part.parse().ok()).flatten()
    };
    let (Some(y), Some(m), Some(d), Some(h), Some(mi), Some(se)) =
        (num(0..4), num(5..7), num(8..10), num(11..13), num(14..16), num(17..19))
    else {
        return false;
    };
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days_in_month = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days_in_month).contains(&d) && h < 24 && mi < 60 && se < 60
}

/// Bieżąca data UTC w formacie ADIF `YYYYMMDD`.
pub fn today_adif() -> String {
    now_utc()[..10].replace('-', "")
}

/// Sprawdza datę w formacie ADIF `YYYYMMDD`.
pub fn is_adif_date(s: &str) -> bool {
    s.len() == 8 && s.bytes().all(|c| c.is_ascii_digit()) && is_utc(&format!("{}-{}-{}T00:00:00Z", &s[..4], &s[4..6], &s[6..]))
}

/// Liczba dni od 1970-01-01 dla daty kalendarza gregoriańskiego (algorytm H. Hinnanta).
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = i64::from((m + 9) % 12);
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Sekundy od 1970-01-01 UTC z tekstu `YYYY-MM-DDTHH:MM:SSZ`; `None`, gdy format jest błędny.
pub fn parse_utc(s: &str) -> Option<i64> {
    if !is_utc(s) {
        return None;
    }
    let n = |r: std::ops::Range<usize>| s[r].parse::<i64>().ok();
    let days = days_from_civil(n(0..4)?, n(5..7)? as u32, n(8..10)? as u32);
    Some(days * 86_400 + n(11..13)? * 3600 + n(14..16)? * 60 + n(17..19)?)
}

/// Data kalendarza gregoriańskiego z liczby dni od 1970-01-01 (algorytm H. Hinnanta).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_zgodny_z_kontraktem() {
        assert_eq!(format_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(format_utc(1_766_000_000), "2025-12-17T19:33:20Z");
    }

    #[test]
    fn sprawdzanie_czasu_utc() {
        assert!(is_utc("2026-12-17T16:29:34Z"));
        assert!(is_utc("2024-02-29T00:00:00Z"));
        assert!(!is_utc("2025-02-29T00:00:00Z"), "rok nieprzestępny");
        assert!(!is_utc("2026-13-01T00:00:00Z"));
        assert!(!is_utc("2026-12-17T24:00:00Z"));
        assert!(!is_utc("2026-12-17 16:29:34Z"));
        assert!(!is_utc("2026-12-17T16:29:34"));
        assert!(!is_utc("2026-1a-17T16:29:34Z"));
    }

    #[test]
    fn czas_w_obie_strony() {
        for secs in [0, 951_782_400, 1_766_000_000, 1_798_070_399, -86_400] {
            assert_eq!(parse_utc(&format_utc(secs)), Some(secs), "{secs}");
        }
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(parse_utc("2026-02-30T00:00:00Z"), None);
    }

    #[test]
    fn biezacy_czas_ma_format_utc() {
        let t = now_utc();
        assert_eq!(t.len(), 20);
        assert!(t.ends_with('Z') && t.as_bytes()[10] == b'T', "{t}");
    }
}
