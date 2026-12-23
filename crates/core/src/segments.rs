//! Granice pasm i segmentów z karty QRG (zmiana `add-band-segments`, design.md D1–D3): emisja
//! spotu z częstotliwości i to, które częstotliwości program pokazuje. Pasmo w logu wynika
//! nadal z zakresów ADIF w [`crate::band`].

use serde::{Deserialize, Serialize};

use crate::band::{band_edges, band_for_freq};

/// Emisja spotu z segmentu cyfrowego, gdy dokładna nie jest znana. Nie trafia do QSO (D5).
pub const DIGI: &str = "DIGI";

/// Granice jednego pasma w Hz. Dwie równe sąsiednie wartości to pusty segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Segments {
    pub start: i64,
    /// Koniec CW i początek emisji cyfrowych.
    pub cw_end: i64,
    /// Koniec emisji cyfrowych i początek fonii.
    pub digital_end: i64,
    pub end: i64,
}

/// Dlaczego wartość granicy jest niepoprawna.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitError {
    /// Poza zakresem pasma w ADIF.
    OutOfBand,
    /// Mniejsza od poprzedniej, a koniec pasma także równy początkowi.
    Order,
}

impl From<[i64; 4]> for Segments {
    fn from([start, cw_end, digital_end, end]: [i64; 4]) -> Self {
        Self { start, cw_end, digital_end, end }
    }
}

impl Segments {
    pub fn values(&self) -> [i64; 4] {
        [self.start, self.cw_end, self.digital_end, self.end]
    }

    /// Kontrola granic pasma `band`; błąd podaje numer pierwszej niepoprawnej wartości (0–3).
    pub fn check(&self, band: &str) -> Result<(), (usize, LimitError)> {
        let values = self.values();
        let (lo, hi) = band_edges(band).ok_or((0, LimitError::OutOfBand))?;
        if let Some(i) = values.iter().position(|v| !(lo..=hi).contains(v)) {
            return Err((i, LimitError::OutOfBand));
        }
        if let Some(i) = (1..4).find(|i| values[*i] < values[i - 1]) {
            return Err((i, LimitError::Order));
        }
        if self.start == self.end { Err((3, LimitError::Order)) } else { Ok(()) }
    }

    /// Emisja segmentu. Koniec pasma należy do ostatniego niepustego segmentu (D2).
    fn mode(&self, hz: i64) -> &'static str {
        let hz = hz.min(self.end - 1);
        if hz < self.cw_end {
            "CW"
        } else if hz < self.digital_end {
            DIGI
        } else {
            "SSB"
        }
    }
}

const fn khz(start: f64, cw_end: f64, digital_end: f64, end: f64) -> Segments {
    const fn hz(khz: f64) -> i64 {
        (khz * 1000.0) as i64
    }
    Segments { start: hz(start), cw_end: hz(cw_end), digital_end: hz(digital_end), end: hz(end) }
}

/// Plan 1. Regionu IARU od 160 m do 2 m.
pub const DEFAULTS: [(&str, Segments); 13] = [
    ("160M", khz(1810.0, 1838.0, 1843.0, 2000.0)),
    ("80M", khz(3500.0, 3570.0, 3600.0, 3800.0)),
    ("60M", khz(5351.5, 5354.0, 5354.0, 5366.5)),
    ("40M", khz(7000.0, 7040.0, 7060.0, 7200.0)),
    ("30M", khz(10100.0, 10130.0, 10150.0, 10150.0)),
    ("20M", khz(14000.0, 14070.0, 14112.0, 14350.0)),
    ("17M", khz(18068.0, 18095.0, 18111.0, 18168.0)),
    ("15M", khz(21000.0, 21070.0, 21151.0, 21450.0)),
    ("12M", khz(24890.0, 24915.0, 24931.0, 24990.0)),
    ("10M", khz(28000.0, 28070.0, 28300.0, 29700.0)),
    ("6M", khz(50000.0, 50100.0, 50100.0, 52000.0)),
    ("4M", khz(70000.0, 70100.0, 70100.0, 70500.0)),
    ("2M", khz(144000.0, 144100.0, 144150.0, 146000.0)),
];

/// Domyślne granice pasma; `None` dla pasm spoza tabeli.
pub fn default_segments(band: &str) -> Option<Segments> {
    DEFAULTS.iter().find(|(name, _)| *name == band).map(|(_, s)| *s)
}

/// Obowiązujące granice wszystkich pasm z tabeli.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BandPlan([(&'static str, Segments); DEFAULTS.len()]);

impl Default for BandPlan {
    fn default() -> Self {
        Self(DEFAULTS)
    }
}

impl BandPlan {
    /// Plan domyślny ze zmienionymi pasmami.
    pub fn with<'a>(changed: impl IntoIterator<Item = (&'a str, Segments)>) -> Self {
        let mut plan = Self::default();
        for (band, segments) in changed {
            if let Some(row) = plan.0.iter_mut().find(|(name, _)| *name == band) {
                row.1 = segments;
            }
        }
        plan
    }

    pub fn iter(&self) -> impl Iterator<Item = (&'static str, Segments)> + '_ {
        self.0.iter().copied()
    }

    pub fn get(&self, band: &str) -> Option<Segments> {
        self.0.iter().find(|(name, _)| *name == band).map(|(_, s)| *s)
    }

    /// Czy częstotliwość jest poza granicami swojego pasma. Pasma spoza tabeli nie mają granic.
    pub fn is_outside(&self, hz: i64) -> bool {
        band_for_freq(hz).and_then(|band| self.get(band)).is_some_and(|s| !(s.start..=s.end).contains(&hz))
    }

    /// Emisja z samej częstotliwości: typowa częstotliwość FT8 albo FT4, potem segment pasma (D3).
    pub fn mode(&self, hz: i64) -> Option<&'static str> {
        ft_mode(hz).or_else(|| {
            let segments = self.get(band_for_freq(hz)?)?;
            (segments.start..=segments.end).contains(&hz).then(|| segments.mode(hz))
        })
    }
}

/// Typowe częstotliwości radia dla FT8 i FT4 w Hz, rosnąco.
const FT_DIALS: [(i64, &str); 23] = [
    (1_840_000, "FT8"),
    (3_573_000, "FT8"),
    (3_575_000, "FT4"),
    (5_357_000, "FT8"),
    (7_047_500, "FT4"),
    (7_074_000, "FT8"),
    (10_136_000, "FT8"),
    (10_140_000, "FT4"),
    (14_074_000, "FT8"),
    (14_080_000, "FT4"),
    (18_100_000, "FT8"),
    (18_104_000, "FT4"),
    (21_074_000, "FT8"),
    (21_140_000, "FT4"),
    (24_915_000, "FT8"),
    (24_919_000, "FT4"),
    (28_074_000, "FT8"),
    (28_180_000, "FT4"),
    (50_313_000, "FT8"),
    (50_318_000, "FT4"),
    (70_154_000, "FT8"),
    (144_170_000, "FT4"),
    (144_174_000, "FT8"),
];
/// Spotter podaje częstotliwość radia albo sygnału, który leży do 3 kHz wyżej.
const FT_WIDTH: i64 = 3_000;

fn ft_mode(hz: i64) -> Option<&'static str> {
    FT_DIALS.iter().rev().find(|(dial, _)| *dial <= hz).filter(|(dial, _)| hz <= dial + FT_WIDTH).map(|(_, mode)| *mode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domyslne_granice_sa_poprawne() {
        for (band, s) in DEFAULTS {
            assert_eq!(s.check(band), Ok(()), "{band}");
        }
        assert_eq!(default_segments("40M").unwrap().values(), [7_000_000, 7_040_000, 7_060_000, 7_200_000]);
        assert_eq!(default_segments("20M").unwrap().values(), [14_000_000, 14_070_000, 14_112_000, 14_350_000]);
        assert_eq!(default_segments("30M").unwrap().values(), [10_100_000, 10_130_000, 10_150_000, 10_150_000]);
        assert_eq!(default_segments("60M").unwrap().values(), [5_351_500, 5_354_000, 5_354_000, 5_366_500]);
        assert_eq!(default_segments("70CM"), None);
    }

    #[test]
    fn segment_z_czestotliwosci() {
        let plan = BandPlan::default();
        assert_eq!([7_000_000, 7_039_900, 7_040_000, 7_059_900, 7_060_000, 7_200_000].map(|f| plan.mode(f).unwrap()), ["CW", "CW", DIGI, DIGI, "SSB", "SSB"]);
        assert_eq!(plan.mode(10_150_000), Some(DIGI), "pasmo bez fonii");
        assert_eq!(plan.mode(5_354_000), Some("SSB"), "pasmo bez segmentu cyfrowego");
        assert_eq!((plan.mode(7_225_000), plan.mode(432_200_000), plan.mode(6_000_000)), (None, None, None));
        let only_cw = BandPlan::with([("30M", [10_100_000, 10_150_000, 10_150_000, 10_150_000].into())]);
        assert_eq!(only_cw.mode(10_150_000), Some("CW"));
        // Między granicami każda częstotliwość ma emisję.
        for (band, s) in DEFAULTS {
            assert!((s.start..=s.end).step_by(500).all(|f| plan.mode(f).is_some()), "{band}");
        }
    }

    #[test]
    fn poza_granicami() {
        let plan = BandPlan::default();
        assert_eq!([6_999_000, 7_000_000, 7_200_000, 7_200_100, 7_225_000, 432_200_000].map(|f| plan.is_outside(f)), [false, false, false, true, true, false]);
        let wide = BandPlan::with([("40M", [7_000_000, 7_040_000, 7_060_000, 7_300_000].into()), ("70CM", [1, 2, 3, 4].into())]);
        assert!(!wide.is_outside(7_225_000));
        assert_eq!(wide.mode(7_225_000), Some("SSB"));
        assert!(!wide.is_outside(432_200_000), "pasmo spoza tabeli");
    }

    #[test]
    fn kontrola_granic() {
        let check = |v: [i64; 4]| Segments::from(v.map(|khz| khz * 1000)).check("20M");
        assert_eq!(check([14_000, 14_070, 14_112, 14_350]), Ok(()));
        assert_eq!(check([14_000, 14_120, 14_112, 14_350]), Err((2, LimitError::Order)));
        assert_eq!(check([14_000, 14_070, 14_112, 14_400]), Err((3, LimitError::OutOfBand)));
        assert_eq!(check([14_100, 14_100, 14_100, 14_100]), Err((3, LimitError::Order)), "puste pasmo");
        assert_eq!(check([14_350, 14_070, 14_112, 14_350]), Err((1, LimitError::Order)));
        assert_eq!(Segments::from([1, 2, 3, 4]).check("XX"), Err((0, LimitError::OutOfBand)));
    }

    #[test]
    fn czestotliwosci_ft8_i_ft4() {
        let plan = BandPlan::default();
        assert!(FT_DIALS.windows(2).all(|w| w[0].0 < w[1].0), "rosnąco");
        for (dial, mode) in FT_DIALS {
            assert_eq!((plan.mode(dial), plan.is_outside(dial)), (Some(mode), false), "{dial}");
        }
        assert_eq!((plan.mode(3_574_000), plan.mode(3_575_500)), (Some("FT8"), Some("FT4")));
        assert_eq!((plan.mode(7_077_000), plan.mode(7_077_100), plan.mode(7_073_900)), (Some("FT8"), Some("SSB"), Some("SSB")));
        assert_eq!(plan.mode(7_047_500), Some("FT4"));
    }
}
