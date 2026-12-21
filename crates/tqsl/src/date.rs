//! Data kalendarzowa (UTC) do porównań okresu certyfikatu z datą QSO.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl Date {
    pub fn new(year: u16, month: u8, day: u8) -> Option<Date> {
        let max = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap(year) => 29,
            2 => 28,
            _ => return None,
        };
        (1..=max).contains(&day).then_some(Date { year, month, day })
    }

    /// `YYYY-MM-DD`, jak w rozszerzeniach certyfikatu LoTW.
    pub fn parse_iso(text: &str) -> Option<Date> {
        let t = text.trim();
        let b = t.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return None;
        }
        Date::new(t[..4].parse().ok()?, t[5..7].parse().ok()?, t[8..].parse().ok()?)
    }

    /// `YYYYMMDD`, jak w polu ADIF `QSO_DATE`.
    pub fn parse_adif(text: &str) -> Option<Date> {
        let t = text.trim();
        if t.len() != 8 || !t.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        Date::new(t[..4].parse().ok()?, t[4..6].parse().ok()?, t[6..].parse().ok()?)
    }

    /// Data z liczby dni od 1970-01-01 (algorytm „civil from days”).
    pub fn from_unix_days(days: i64) -> Date {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as u16;
        Date { year, month, day }
    }

    pub fn today_utc() -> Date {
        let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        Date::from_unix_days((secs / 86_400) as i64)
    }
}

fn leap(year: u16) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odczyt_i_porownanie() {
        let a = Date::parse_iso("2011-07-01").unwrap();
        assert_eq!(a, Date { year: 2011, month: 7, day: 1 });
        assert_eq!(Date::parse_adif("20240115"), Date::new(2024, 1, 15));
        assert!(Date::parse_iso("2011-02-30").is_none());
        assert!(Date::parse_adif("2024011").is_none());
        assert!(a < Date::parse_iso("2011-07-02").unwrap());
        assert_eq!(a.to_string(), "2011-07-01");
        assert_eq!(Date::new(2024, 2, 29).map(|d| d.day), Some(29));
        assert!(Date::new(2023, 2, 29).is_none());
    }

    #[test]
    fn dni_od_1970() {
        assert_eq!(Date::from_unix_days(0), Date::new(1970, 1, 1).unwrap());
        assert_eq!(Date::from_unix_days(19_737), Date::new(2024, 1, 15).unwrap());
        assert_eq!(Date::from_unix_days(11_016), Date::new(2000, 2, 29).unwrap());
    }
}
