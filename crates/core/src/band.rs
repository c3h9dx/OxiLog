//! Pasma krótkofalarskie i emisje radia (design.md D4 zmiany `add-rig-control`).
//!
//! Zakresy pasm według specyfikacji ADIF (wyliczenie Band), emisje według nazw Hamlib
//! (`rigctld`, polecenia `m` i `M`).

/// Pasma ADIF od 2190M do 70CM: nazwa (wielkimi literami, jak w logu), dolna i górna
/// granica w Hz (obie włącznie).
const BANDS: [(&str, i64, i64); 20] = [
    ("2190M", 135_700, 137_800),
    ("630M", 472_000, 479_000),
    ("560M", 501_000, 504_000),
    ("160M", 1_800_000, 2_000_000),
    ("80M", 3_500_000, 4_000_000),
    ("60M", 5_060_000, 5_450_000),
    ("40M", 7_000_000, 7_300_000),
    ("30M", 10_100_000, 10_150_000),
    ("20M", 14_000_000, 14_350_000),
    ("17M", 18_068_000, 18_168_000),
    ("15M", 21_000_000, 21_450_000),
    ("12M", 24_890_000, 24_990_000),
    ("10M", 28_000_000, 29_700_000),
    ("8M", 40_000_000, 45_000_000),
    ("6M", 50_000_000, 54_000_000),
    ("5M", 54_000_001, 69_900_000),
    ("4M", 70_000_000, 71_000_000),
    ("2M", 144_000_000, 148_000_000),
    ("1.25M", 222_000_000, 225_000_000),
    ("70CM", 420_000_000, 450_000_000),
];

/// Pasmo, w którym leży częstotliwość; `None` poza pasmami.
pub fn band_for_freq(hz: i64) -> Option<&'static str> {
    BANDS.iter().find(|(_, lo, hi)| (*lo..=*hi).contains(&hz)).map(|(name, ..)| *name)
}

/// Pasmo, w którym leży częstotliwość, z granicami w Hz (obie włącznie); `None` poza pasmami.
pub fn band_range_for_freq(hz: i64) -> Option<(&'static str, i64, i64)> {
    BANDS.iter().find(|(_, lo, hi)| (*lo..=*hi).contains(&hz)).copied()
}

/// Granice pasma o podanej nazwie (wielkość liter dowolna) w Hz, obie włącznie.
pub fn band_edges(band: &str) -> Option<(i64, i64)> {
    BANDS.iter().find(|(name, ..)| name.eq_ignore_ascii_case(band.trim())).map(|(_, lo, hi)| (*lo, *hi))
}

/// Pozycja pasma w kolejności od najdłuższej fali (add-awards D3); `None` dla pasm spoza tabeli.
pub fn band_order(band: &str) -> Option<usize> {
    BANDS.iter().position(|(name, ..)| name.eq_ignore_ascii_case(band.trim()))
}

/// Grupa emisji do zestawień DXCC i dopasowania potwierdzeń (add-dxcc D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ModeGroup {
    Cw,
    Phone,
    Digital,
}

impl ModeGroup {
    pub const ALL: [ModeGroup; 3] = [ModeGroup::Cw, ModeGroup::Phone, ModeGroup::Digital];
}

/// Grupa emisji ADIF: CW, fonia (SSB, AM, FM i fonia cyfrowa) albo cyfrowe (wszystkie
/// pozostałe, np. FT8, RTTY, MFSK/FT4); pusta emisja nie ma grupy.
pub fn mode_group(mode: &str) -> Option<ModeGroup> {
    match mode.trim().to_ascii_uppercase().as_str() {
        "" => None,
        "CW" | "CWR" => Some(ModeGroup::Cw),
        "SSB" | "USB" | "LSB" | "AM" | "FM" | "PHONE" | "DIGITALVOICE" | "C4FM" | "DSTAR" | "DMR" | "FREEDV" => Some(ModeGroup::Phone),
        _ => Some(ModeGroup::Digital),
    }
}

/// Emisja w logu dla emisji radia z Hamlib; `None` dla emisji cyfrowych (PKTUSB, PKTLSB,
/// PKTFM i podobnych) i nieznanych: wtedy pole emisji zostaje bez zmian.
pub fn log_mode_for_hamlib(mode: &str) -> Option<&'static str> {
    match mode.trim().to_ascii_uppercase().as_str() {
        "USB" | "LSB" => Some("SSB"),
        "CW" | "CWR" => Some("CW"),
        "RTTY" | "RTTYR" => Some("RTTY"),
        "AM" => Some("AM"),
        "FM" | "WFM" => Some("FM"),
        _ => None,
    }
}

/// Emisja Hamlib do przestrojenia radia na emisję z logu: SSB jako USB od 10 MHz w górę
/// i na 60M, poniżej jako LSB; emisje cyfrowe (FT8 i inne) jako PKTUSB.
pub fn hamlib_mode_for_log(mode: &str, hz: i64) -> &'static str {
    match mode.trim().to_ascii_uppercase().as_str() {
        "SSB" | "USB" | "LSB" => {
            if hz >= 10_000_000 || band_for_freq(hz) == Some("60M") {
                "USB"
            } else {
                "LSB"
            }
        }
        "CW" => "CW",
        "RTTY" => "RTTY",
        "AM" => "AM",
        "FM" => "FM",
        _ => "PKTUSB",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kolejnosc_pasm() {
        let o = |b| band_order(b).unwrap();
        assert!(o("160M") < o("6M") && o("6M") < o("2m"));
        assert_eq!(band_order("23CM"), None);
    }

    #[test]
    fn grupy_emisji() {
        assert_eq!(mode_group("ft8"), Some(ModeGroup::Digital), "FT8 jako cyfrowe");
        assert_eq!(mode_group("MFSK"), Some(ModeGroup::Digital));
        assert_eq!(mode_group("RTTY"), Some(ModeGroup::Digital));
        assert_eq!(mode_group("CW"), Some(ModeGroup::Cw));
        assert_eq!(mode_group("SSB"), Some(ModeGroup::Phone));
        assert_eq!(mode_group("FM"), Some(ModeGroup::Phone));
        assert_eq!(mode_group(" "), None);
    }

    #[test]
    fn granice_pasma() {
        assert_eq!(band_range_for_freq(14_025_000), Some(("20M", 14_000_000, 14_350_000)));
        assert_eq!(band_range_for_freq(10_000_000), None);
        assert_eq!(band_edges("40m"), Some((7_000_000, 7_300_000)));
        assert_eq!(band_edges("33CM"), None);
    }

    #[test]
    fn pasmo_z_czestotliwosci() {
        assert_eq!(band_for_freq(14_025_000), Some("20M"));
        assert_eq!(band_for_freq(7_012_500), Some("40M"));
        assert_eq!(band_for_freq(5_357_000), Some("60M"));
        assert_eq!(band_for_freq(144_300_000), Some("2M"));
        assert_eq!(band_for_freq(10_120_000), Some("30M"));
        assert_eq!(band_for_freq(3_525_000), Some("80M"));
        // Granice włącznie.
        assert_eq!(band_for_freq(14_000_000), Some("20M"));
        assert_eq!(band_for_freq(14_350_000), Some("20M"));
        // Poza pasmami: 10 MHz to wzorzec czasu, nie pasmo 30M (10,100–10,150 MHz).
        assert_eq!(band_for_freq(10_000_000), None);
        assert_eq!(band_for_freq(15_000_000), None);
        assert_eq!(band_for_freq(0), None);
    }

    #[test]
    fn emisja_z_radia() {
        assert_eq!(log_mode_for_hamlib("USB"), Some("SSB"));
        assert_eq!(log_mode_for_hamlib("LSB"), Some("SSB"));
        assert_eq!(log_mode_for_hamlib("CWR"), Some("CW"));
        assert_eq!(log_mode_for_hamlib("CW"), Some("CW"));
        assert_eq!(log_mode_for_hamlib("RTTYR"), Some("RTTY"));
        assert_eq!(log_mode_for_hamlib("AM"), Some("AM"));
        assert_eq!(log_mode_for_hamlib("WFM"), Some("FM"));
        assert_eq!(log_mode_for_hamlib("PKTUSB"), None);
        assert_eq!(log_mode_for_hamlib("PKTLSB"), None);
        assert_eq!(log_mode_for_hamlib("PKTFM"), None);
        assert_eq!(log_mode_for_hamlib("XYZ"), None);
    }

    #[test]
    fn emisja_do_radia() {
        assert_eq!(hamlib_mode_for_log("SSB", 7_100_000), "LSB");
        assert_eq!(hamlib_mode_for_log("SSB", 14_200_000), "USB");
        assert_eq!(hamlib_mode_for_log("SSB", 5_357_000), "USB");
        assert_eq!(hamlib_mode_for_log("CW", 14_025_000), "CW");
        assert_eq!(hamlib_mode_for_log("FT8", 14_074_000), "PKTUSB");
        assert_eq!(hamlib_mode_for_log("RTTY", 14_080_000), "RTTY");
    }
}
