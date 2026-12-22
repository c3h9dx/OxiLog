//! Prefiks znaku według zasad WPX (add-uba-ref-contests D2).
use crate::dxcc::CtyList;

/// Początek znaku do ostatniej cyfry włącznie. Cyfra na pierwszym miejscu należy do oznaczenia
/// kraju (`9A`), więc nie wystarcza: bez innej cyfry prefiks to dwa pierwsze znaki i 0.
fn base(part: &str) -> String {
    match part.rfind(|c: char| c.is_ascii_digit()) {
        Some(last) if last > 0 => part[..=last].to_owned(),
        _ => format!("{}0", &part[..part.len().min(2)]),
    }
}

/// Prefiks znaku. Dopisany prefiks innego kraju zastępuje własny, pojedyncza cyfra po ukośniku
/// zastępuje ostatnią cyfrę prefiksu, a dopiski (`/P`, `/MM`, `/QRP`) niczego nie zmieniają.
/// `None` dla wpisu, który nie jest jeszcze znakiem.
pub fn prefix(call: &str, cty: Option<&CtyList>) -> Option<String> {
    let call = call.trim().to_ascii_uppercase();
    if call.len() < 3 || !call.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'/') {
        return None;
    }
    let mut parts: Vec<&str> = Vec::new();
    let mut digit = None;
    for (index, part) in call.split('/').filter(|part| !part.is_empty()).enumerate() {
        match part {
            "P" | "M" | "A" | "MM" | "AM" | "QRP" | "LH" if index > 0 => {}
            _ if index > 0 && part.len() == 1 && part.as_bytes()[0].is_ascii_digit() => digit = Some(part),
            _ => parts.push(part),
        }
    }
    let main = *parts.iter().max_by_key(|part| part.len())?;
    // Krótsza część wskazuje kraj, o ile lista krajów ją zna, tak jak przy ustalaniu DXCC.
    let chosen = parts
        .iter()
        .filter(|part| part.len() < main.len())
        .min_by_key(|part| part.len())
        .filter(|part| cty.is_none_or(|cty| cty.lookup(part).is_some()))
        .copied()
        .unwrap_or(main);
    let mut prefix = base(chosen);
    if let Some(digit) = digit {
        prefix.pop();
        prefix.push_str(digit);
    }
    Some(prefix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefiksy_znakow() {
        let cty = CtyList::parse(include_str!("../../testdata/cty.csv")).unwrap();
        for (call, expected) in [
            ("ON4UN", "ON4"),
            ("OR5EU", "OR5"),
            ("op4k", "OP4"),
            ("ON4UN/P", "ON4"),
            ("ON4UN/5", "ON5"),
            ("ON/DL1ABC", "ON0"),
            ("OR70UBA", "OR70"),
            ("9A1A", "9A1"),
            ("3Z0X", "3Z0"),
            ("PA/ON4UN", "PA0"),
            ("ON4UN/QRP", "ON4"),
            ("ON4UN/MM", "ON4"),
            ("RAEM", "RA0"),
            // Prefiks kraju zaczynający się cyfrą, z własną cyfrą i po znaku.
            ("9A/ON4UN/P", "9A0"),
            ("OT4/DL1ABC", "OT4"),
            ("DL1ABC/ON", "ON0"),
            ("OR70UBA/5", "OR75"),
            // Dopisek, którego lista krajów nie zna.
            ("ON4UN/1234", "ON4"),
        ] {
            assert_eq!(prefix(call, Some(&cty)).as_deref(), Some(expected), "{call}");
        }
        for call in ["", "ON", "/", "///", "ON4UŃ"] {
            assert_eq!(prefix(call, Some(&cty)), None, "{call}");
        }
        assert_eq!(prefix("ON/DL1ABC", None).as_deref(), Some("ON0"));
    }
}
