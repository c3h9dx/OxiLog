//! Pasma krótkofalarskie i emisje radia (design.md D4 zmiany `add-rig-control`).
//!
//! Zakresy pasm według specyfikacji ADIF (wyliczenie Band), emisje według nazw Hamlib
//! (`rigctld`, polecenia `m` i `M`).

/// Pasma ADIF od 2190M do SUBMM (wyliczenie Band z ADIF 3.1.8): nazwa (wielkimi literami, jak w logu), dolna i górna
/// granica w Hz (obie włącznie).
pub(crate) const BANDS: [(&str, i64, i64); 33] = [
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
    ("33CM", 902_000_000, 928_000_000),
    ("23CM", 1_240_000_000, 1_300_000_000),
    ("13CM", 2_300_000_000, 2_450_000_000),
    ("9CM", 3_300_000_000, 3_500_000_000),
    ("6CM", 5_650_000_000, 5_925_000_000),
    ("3CM", 10_000_000_000, 10_500_000_000),
    ("1.25CM", 24_000_000_000, 24_250_000_000),
    ("6MM", 47_000_000_000, 47_200_000_000),
    ("4MM", 75_500_000_000, 81_000_000_000),
    ("2.5MM", 119_980_000_000, 123_000_000_000),
    ("2MM", 134_000_000_000, 149_000_000_000),
    ("1MM", 241_000_000_000, 250_000_000_000),
    ("SUBMM", 300_000_000_000, 7_500_000_000_000),
];

/// Kody propagacji ADIF (wyliczenie Propagation Mode z ADIF 3.1.8).
pub const PROP_MODES: [&str; 20] = [
    "AS", "AUE", "AUR", "BS", "ECH", "EME", "ES", "F2", "FAI", "GWAVE", "INTERNET", "ION", "IRL", "LOS", "MS", "RPT", "RS", "SAT", "TEP", "TR",
];

/// Kod propagacji ADIF wielkimi literami; `None` dla nieznanego.
pub fn prop_mode(code: &str) -> Option<&'static str> {
    PROP_MODES.into_iter().find(|p| p.eq_ignore_ascii_case(code.trim()))
}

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

/// Nazwa pasma ADIF wielkimi literami; `None` dla nieznanego.
pub fn band_name(band: &str) -> Option<&'static str> {
    BANDS.iter().find(|(name, ..)| name.eq_ignore_ascii_case(band.trim())).map(|(name, ..)| *name)
}

/// Pasmo z pliku ADIF sprawdzone z częstotliwością (constrain-adif-columns D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileBand {
    Known(&'static str),
    /// Sama liczba uzupełniona do pasma.
    Corrected(&'static str),
    /// Pasmo i częstotliwość wskazują różne pasma ADIF.
    Mismatch,
    Unknown,
}

/// Ustala pasmo z tekstu w pliku i częstotliwości w Hz. Częstotliwość poza wszystkimi pasmami
/// nie przeczy pasmu. Liczbę bez jednostki rozstrzyga najpierw częstotliwość (6 i 5760 MHz to
/// 6CM), a bez niej dopisane `M`.
pub(crate) fn band_from_file(text: &str, hz: Option<i64>) -> FileBand {
    let text = text.trim();
    let freq_band = hz.and_then(band_for_freq);
    if let Some(name) = band_name(text) {
        return if freq_band.is_some_and(|b| b != name) { FileBand::Mismatch } else { FileBand::Known(name) };
    }
    let is_number = text.bytes().any(|c| c.is_ascii_digit()) && text.bytes().all(|c| c.is_ascii_digit() || c == b'.') && text.matches('.').count() <= 1;
    if !is_number {
        return FileBand::Unknown;
    }
    let number = |name: &'static str| name.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    match freq_band {
        Some(b) if number(b) == text => FileBand::Corrected(b),
        Some(_) if BANDS.iter().any(|(name, ..)| number(name) == text) => FileBand::Mismatch,
        Some(_) => FileBand::Unknown,
        None => band_name(&format!("{text}M")).map_or(FileBand::Unknown, FileBand::Corrected),
    }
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

/// Emisje do wyboru na listach programu, w kolejności pokazywanej operatorowi: CW, fonia,
/// cyfrowe (add-bandmap-mode-filter D1). Nazwy takie, jakie zapisują się w QSO.
pub const MODES: [&str; 27] = [
    "CW", "SSB", "USB", "LSB", "AM", "FM", "C4FM", "DMR", "DSTAR", "FREEDV", "FT8", "FT4", "JS8", "RTTY", "PSK31", "PSK63", "PSK125", "JT65", "JT9",
    "JT4", "Q65", "FST4", "MSK144", "MFSK", "OLIVIA", "HELL", "SSTV",
];

/// Emisje z [`MODES`] zaznaczone, dopóki operator nie wybierze własnych.
pub const DEFAULT_MODES: [&str; 11] = ["CW", "SSB", "AM", "FM", "FT8", "FT4", "RTTY", "PSK31", "JT65", "Q65", "MSK144"];

/// Emisja w logu dla emisji radia z Hamlib: wstęga USB/LSB i ogólne SSB bez zmian; `None` dla
/// emisji cyfrowych (PKTUSB, PKTLSB, PKTFM i podobnych) i nieznanych: wtedy pole emisji
/// zostaje bez zmian.
pub fn log_mode_for_hamlib(mode: &str) -> Option<&'static str> {
    match mode.trim().to_ascii_uppercase().as_str() {
        "USB" => Some("USB"),
        "LSB" => Some("LSB"),
        "SSB" => Some("SSB"),
        "CW" | "CWR" => Some("CW"),
        "RTTY" | "RTTYR" => Some("RTTY"),
        "AM" => Some("AM"),
        "FM" | "WFM" => Some("FM"),
        _ => None,
    }
}

/// Emisja Hamlib do przestrojenia radia na emisję z logu: jawne USB i LSB bez zmian na każdym
/// paśmie, ogólne SSB jako USB od 10 MHz w górę i na 60M, poniżej jako LSB; emisje cyfrowe
/// (FT8 i inne) jako PKTUSB.
pub fn hamlib_mode_for_log(mode: &str, hz: i64) -> &'static str {
    match mode.trim().to_ascii_uppercase().as_str() {
        "USB" => "USB",
        "LSB" => "LSB",
        "SSB" => {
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

/// Emisja ogólna ADIF (`MODE`) dla emisji zapisywanej w ADIF jako `SUBMODE`; `None`, gdy
/// emisja jest sama emisją ogólną (CW, FT8, RTTY…).
fn submode_parent(mode: &str) -> Option<&'static str> {
    let m = mode.trim().to_ascii_uppercase();
    let parent = match m.as_str() {
        "FT4" | "FST4" | "FST4W" | "JS8" | "Q65" | "FSQCALL" | "JTMS" => "MFSK",
        "C4FM" | "DMR" | "DSTAR" | "FREEDV" | "M17" => "DIGITALVOICE",
        "DOMINOEX" | "DOMINOF" => "DOMINO",
        "FMHELL" | "FSKHELL" | "HELL80" | "HELLX5" | "HELLX9" | "HFSK" | "PSKHELL" | "SLOWHELL" => "HELL",
        "FSK31" | "SIM31" => "PSK",
        "PCW" => "CW",
        "USB" | "LSB" => "SSB",
        "ASCI" => "RTTY",
        "PAX2" => "PAX",
        m if m.starts_with("MFSK") && m != "MFSK" => "MFSK",
        m if (m.starts_with("PSK") || m.starts_with("QPSK") || m.starts_with("8PSK")) && m != "PSK" => "PSK",
        m if m.starts_with("JT65") && m != "JT65" => "JT65",
        m if m.starts_with("JT9") && m != "JT9" => "JT9",
        m if m.starts_with("JT4") && m != "JT4" => "JT4",
        m if m.starts_with("QRA64") && m != "QRA64" => "QRA64",
        m if m.starts_with("OLIVIA") && m != "OLIVIA" => "OLIVIA",
        m if m.starts_with("CONTESTI") && m != "CONTESTI" => "CONTESTI",
        m if m.starts_with("THOR") && m != "THOR" => "THOR",
        m if m.starts_with("THRBX") => "THRB",
        m if m.starts_with("ISCAT-") => "ISCAT",
        m if m.starts_with("ROS-") => "ROS",
        m if m.starts_with("OPERA-") => "OPERA",
        _ => return None,
    };
    Some(parent)
}

/// Para ADIF `MODE` i `SUBMODE` dla emisji z logu: podtryb (USB, LSB, FT4, PSK31…) pod swoją
/// emisją ogólną, emisja ogólna (SSB, CW, FT8…) bez `SUBMODE`. Odwrotność [`log_mode`].
pub fn adif_mode(mode: &str) -> (String, Option<String>) {
    let mode = mode.trim().to_ascii_uppercase();
    match submode_parent(&mode) {
        Some(parent) => (parent.to_owned(), Some(mode)),
        None => (mode, None),
    }
}

/// Emisja w logu z pól ADIF: niepuste `SUBMODE`, a gdy go brak, `MODE`; `None` bez obu.
pub fn log_mode(mode: Option<&str>, submode: Option<&str>) -> Option<String> {
    [submode, mode].into_iter().flatten().map(str::trim).find(|m| !m.is_empty()).map(str::to_ascii_uppercase)
}

/// Czy emisja z logu spełnia emisję z listy (np. dozwolonych w zawodach): ta sama emisja albo
/// jej emisja ogólna ADIF, więc USB i LSB spełniają SSB, a FT4 spełnia MFSK.
pub fn mode_matches(allowed: &str, mode: &str) -> bool {
    let allowed = allowed.trim();
    allowed.eq_ignore_ascii_case(mode.trim()) || allowed.eq_ignore_ascii_case(&adif_mode(mode).0)
}

/// Emisje z [`MODES`], które spełniają emisję `allowed` według [`mode_matches`]: dla SSB są to
/// SSB, USB i LSB (expand-contest-mode-list D1).
pub fn modes_matching(allowed: &str) -> impl Iterator<Item = &'static str> {
    MODES.into_iter().filter(move |mode| mode_matches(allowed, mode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kolejnosc_pasm() {
        let o = |b| band_order(b).unwrap();
        assert!(o("160M") < o("6M") && o("6M") < o("2m"));
        assert!(o("70CM") < o("33CM") && o("33CM") < o("23CM") && o("1.25CM") < o("6MM") && o("1MM") < o("SUBMM"));
        assert_eq!(band_order("11M"), None);
        assert!(BANDS.windows(2).all(|w| w[0].2 < w[1].1), "pasma rosnąco i rozłącznie");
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

    /// constrain-adif-columns 2.1.
    #[test]
    fn pasmo_z_pliku() {
        use FileBand::*;
        for (text, mhz, expected) in [
            ("20m", None, Known("20M")),
            (" 70cm ", Some(435.0), Known("70CM")),
            ("20M", Some(14.351), Known("20M")),
            ("20M", Some(7.074), Mismatch),
            ("20", Some(14.074), Corrected("20M")),
            ("6", Some(5760.0), Corrected("6CM")),
            ("6", Some(50.1), Corrected("6M")),
            ("1.25", Some(24_048.0), Corrected("1.25CM")),
            ("1.25", None, Corrected("1.25M")),
            ("20", None, Corrected("20M")),
            ("20", Some(27.205), Corrected("20M")),
            ("20", Some(7.074), Mismatch),
            ("70", Some(7.074), Mismatch),
            ("70", None, Unknown),
            ("70", Some(27.205), Unknown),
            ("11", Some(14.074), Unknown),
            ("11m", None, Unknown),
            ("XYZ", Some(14.074), Unknown),
            (".", None, Unknown),
            ("1.2.5", None, Unknown),
            ("", Some(14.074), Unknown),
        ] {
            let hz = mhz.map(|m: f64| (m * 1e6).round() as i64);
            assert_eq!(band_from_file(text, hz), expected, "{text:?} {mhz:?}");
        }
    }

    #[test]
    fn granice_pasma() {
        assert_eq!(band_range_for_freq(14_025_000), Some(("20M", 14_000_000, 14_350_000)));
        assert_eq!(band_range_for_freq(10_000_000), None);
        assert_eq!(band_edges("40m"), Some((7_000_000, 7_300_000)));
        assert_eq!(band_edges("33CM"), Some((902_000_000, 928_000_000)));
        assert_eq!(band_edges("11M"), None);
    }

    #[test]
    fn pasmo_z_czestotliwosci() {
        assert_eq!(band_for_freq(14_025_000), Some("20M"));
        assert_eq!(band_for_freq(7_012_500), Some("40M"));
        assert_eq!(band_for_freq(5_357_000), Some("60M"));
        assert_eq!(band_for_freq(144_300_000), Some("2M"));
        assert_eq!(band_for_freq(10_120_000), Some("30M"));
        assert_eq!(band_for_freq(3_525_000), Some("80M"));
        assert_eq!(band_for_freq(1_296_200_000), Some("23CM"));
        assert_eq!(band_for_freq(10_368_000_000), Some("3CM"));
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
        assert_eq!(log_mode_for_hamlib("USB"), Some("USB"));
        assert_eq!(log_mode_for_hamlib("lsb"), Some("LSB"));
        assert_eq!(log_mode_for_hamlib("SSB"), Some("SSB"));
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
    fn katalog_emisji() {
        let unique: std::collections::BTreeSet<_> = MODES.into_iter().collect();
        assert_eq!(unique.len(), MODES.len(), "bez powtórzeń");
        assert!(MODES.iter().all(|m| *m == m.to_ascii_uppercase()));
        let groups: Vec<_> = MODES.iter().map(|m| mode_group(m).unwrap()).collect();
        assert!(groups.is_sorted(), "CW, fonia, cyfrowe");
        assert!(DEFAULT_MODES.iter().all(|m| MODES.contains(m)));
    }

    #[test]
    fn emisja_i_podtryb_adif() {
        let pair = |m: &str| adif_mode(m);
        assert_eq!(pair("usb"), ("SSB".into(), Some("USB".into())));
        assert_eq!(pair("LSB"), ("SSB".into(), Some("LSB".into())));
        assert_eq!(pair("SSB"), ("SSB".into(), None));
        assert_eq!(pair("FT4"), ("MFSK".into(), Some("FT4".into())));
        assert_eq!(pair("PSK31"), ("PSK".into(), Some("PSK31".into())));
        assert_eq!(pair("JT65B"), ("JT65".into(), Some("JT65B".into())));
        assert_eq!(pair("PSK"), ("PSK".into(), None));
        assert_eq!(pair("FT8"), ("FT8".into(), None));
        assert_eq!(log_mode(Some("SSB"), Some("USB")).as_deref(), Some("USB"));
        assert_eq!(log_mode(Some("SSB"), Some(" ")).as_deref(), Some("SSB"), "puste SUBMODE pomijane");
        assert_eq!(log_mode(None, None), None);
        for m in ["USB", "LSB", "FT4", "PSK31", "SSB", "FT8"] {
            let (mode, sub) = adif_mode(m);
            assert_eq!(log_mode(Some(&mode), sub.as_deref()).as_deref(), Some(m), "tam i z powrotem");
        }
        assert!(mode_matches("SSB", "USB") && mode_matches("ssb", "lsb") && mode_matches("SSB", "SSB"));
        assert!(mode_matches("MFSK", "FT4") && mode_matches("FT4", "FT4"));
        assert!(!mode_matches("SSB", "FT8") && !mode_matches("USB", "LSB") && !mode_matches("CW", "SSB"));
    }

    /// expand-contest-mode-list 1.1.
    #[test]
    fn emisje_do_wyboru_dla_emisji_zawodow() {
        for ssb in ["SSB", " ssb "] {
            assert!(modes_matching(ssb).eq(["SSB", "USB", "LSB"]));
        }
        assert!(modes_matching("PSK").eq(["PSK31", "PSK63", "PSK125"]));
        for mode in ["CW", "RTTY", "FT8", "USB"] {
            assert!(modes_matching(mode).eq([mode]), "{mode}");
        }
    }

    #[test]
    fn emisja_do_radia() {
        assert_eq!(hamlib_mode_for_log("SSB", 7_100_000), "LSB");
        assert_eq!(hamlib_mode_for_log("SSB", 14_200_000), "USB");
        assert_eq!(hamlib_mode_for_log("SSB", 5_357_000), "USB");
        assert_eq!(hamlib_mode_for_log("USB", 7_100_000), "USB", "jawna wstęga wygrywa z pasmem");
        assert_eq!(hamlib_mode_for_log("LSB", 14_200_000), "LSB");
        assert_eq!(hamlib_mode_for_log("lsb", 5_357_000), "LSB");
        assert_eq!(hamlib_mode_for_log("CW", 14_025_000), "CW");
        assert_eq!(hamlib_mode_for_log("FT8", 14_074_000), "PKTUSB");
        assert_eq!(hamlib_mode_for_log("RTTY", 14_080_000), "RTTY");
    }
}
