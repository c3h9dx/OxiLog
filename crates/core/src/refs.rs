//! Referencje programów dyplomowych korespondenta: SOTA, POTA, WWFF, IOTA
//! (zmiana `add-dx-cluster`, design.md D4). Formaty sprawdzane na tekście wielkimi literami.

/// `A–Z` i `0–9`, od `min` do `max` znaków.
fn alnum(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

fn digits(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
}

/// SOTA: `^[A-Z0-9]{1,4}/[A-Z]{2}-[0-9]{3}$`, np. `OK/KR-001`.
pub fn is_sota(s: &str) -> bool {
    let Some((assoc, rest)) = s.split_once('/') else { return false };
    let Some((region, num)) = rest.split_once('-') else { return false };
    alnum(assoc, 1, 4) && region.len() == 2 && region.bytes().all(|b| b.is_ascii_uppercase()) && digits(num, 3, 3)
}

/// Jedna referencja POTA: `^[A-Z0-9]{1,4}-[0-9]{4,5}$`, np. `SP-0001`.
pub fn is_pota_one(s: &str) -> bool {
    s.split_once('-').is_some_and(|(pfx, num)| alnum(pfx, 1, 4) && digits(num, 4, 5))
}

/// POTA: jedna albo kilka referencji rozdzielonych przecinkiem (jak w ADIF).
pub fn is_pota(s: &str) -> bool {
    s.split(',').all(is_pota_one)
}

/// WWFF: `^[A-Z0-9]{1,4}FF-[0-9]{4}$`, np. `SPFF-0001`.
pub fn is_wwff(s: &str) -> bool {
    s.split_once('-').is_some_and(|(pfx, num)| {
        pfx.strip_suffix("FF").is_some_and(|p| alnum(p, 1, 4)) && digits(num, 4, 4)
    })
}

/// IOTA: `^(AF|AN|AS|EU|NA|OC|SA)-[0-9]{3}$`, np. `EU-024`.
pub fn is_iota(s: &str) -> bool {
    s.split_once('-')
        .is_some_and(|(cont, num)| matches!(cont, "AF" | "AN" | "AS" | "EU" | "NA" | "OC" | "SA") && digits(num, 3, 3))
}

/// Postać do zapisu: wielkie litery, bez spacji na brzegach; dla POTA bez spacji wokół przecinków.
pub fn normalize(s: &str) -> String {
    s.split(',').map(str::trim).collect::<Vec<_>>().join(",").trim().to_uppercase()
}

/// Pierwsza referencja SOTA w tekście jako osobne słowo (np. w komentarzu spotu
/// „SOTA OK/KR-001 CW”), wielkimi literami.
pub fn find_sota(text: &str) -> Option<String> {
    text.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')' | '[' | ']'))
        .map(|w| w.trim_end_matches(['.', ':']).to_uppercase())
        .find(|w| is_sota(w))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sota() {
        for ok in ["OK/KR-001", "SP/BZ-001", "W7/WE-123", "VK1/AC-040", "3Y/BV-001", "DM/BW-001"] {
            assert!(is_sota(ok), "{ok}");
        }
        for bad in ["OKKR001", "OK/KR-01", "OK/K1-001", "OK/KR-0011", "TOOLONG/KR-001", "/KR-001", "ok/kr-001"] {
            assert!(!is_sota(bad), "{bad}");
        }
    }

    #[test]
    fn pota() {
        for ok in ["SP-0001", "K-12345", "VE-1234", "SP-0001,SP-0002"] {
            assert!(is_pota(ok), "{ok}");
        }
        for bad in ["SP-001", "SP-123456", "SP0001", "SP-0001,", "SP-0001, SP-0002", ""] {
            assert!(!is_pota(bad), "{bad}");
        }
        assert_eq!(normalize(" sp-0001 , sp-0002 "), "SP-0001,SP-0002");
    }

    #[test]
    fn wwff() {
        for ok in ["SPFF-0001", "KFF-1234", "ONFF-0123", "DLFF-0001"] {
            assert!(is_wwff(ok), "{ok}");
        }
        for bad in ["SPF-0001", "SPFF-001", "FF-0001", "SPFF0001", "SP-0001"] {
            assert!(!is_wwff(bad), "{bad}");
        }
    }

    #[test]
    fn iota() {
        for ok in ["EU-024", "NA-001", "OC-123", "AN-016"] {
            assert!(is_iota(ok), "{ok}");
        }
        for bad in ["EU-24", "XX-024", "EU024", "EU-0244"] {
            assert!(!is_iota(bad), "{bad}");
        }
    }

    #[test]
    fn sota_w_tekscie() {
        assert_eq!(find_sota("SOTA OK/KR-001 CW").as_deref(), Some("OK/KR-001"));
        assert_eq!(find_sota("tnx [sp/bz-001] 599").as_deref(), Some("SP/BZ-001"));
        assert_eq!(find_sota("ref: W7/WE-123."), Some("W7/WE-123".into()));
        assert_eq!(find_sota("CW up 1"), None);
        assert_eq!(find_sota("OKKR001"), None);
    }
}
