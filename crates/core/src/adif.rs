//! Odczyt plików ADIF `.adi` (add-adif-exchange, design.md D1; pierwszy użytkownik:
//! import potwierdzeń w add-dxcc, D5). Zapis dochodzi w add-adif-exchange.
//!
//! Odczyt jest tolerancyjny: tekst poza znacznikami jest pomijany, typ pola (`<NAME:5:S>`)
//! czytany i pomijany, nazwy pól zamieniane na wielkie litery. Długość pola jest liczona
//! w bajtach (specyfikacja ADIF); gdy odczyt w bajtach przecina znak UTF-8, pole jest
//! czytane według długości w znakach (pliki niektórych programów). Tekst niebędący UTF-8
//! jest dekodowany jako Latin-1.

/// Pole ADIF: nazwa wielkimi literami i wartość.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub value: String,
}

/// Odczytany plik: pola nagłówka i rekordy.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Adif {
    pub header: Vec<Field>,
    pub records: Vec<Vec<Field>>,
}

/// Błąd odczytu pliku ADIF.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AdifError {
    /// Plik nie ma żadnego rekordu zakończonego `<EOR>`.
    #[error("plik nie jest plikiem ADIF (brak rekordów <EOR>)")]
    NotAdif,
}

/// Wartość pola o podanej nazwie (wielkość liter dowolna) w rekordzie.
pub fn get<'a>(record: &'a [Field], name: &str) -> Option<&'a str> {
    record.iter().find(|f| f.name.eq_ignore_ascii_case(name)).map(|f| f.value.as_str())
}

fn decode(b: &[u8]) -> String {
    match std::str::from_utf8(b) {
        Ok(s) => s.to_owned(),
        Err(_) => b.iter().map(|&c| char::from(c)).collect(),
    }
}

/// Za polem (po odstępach) jest następny znacznik albo koniec pliku.
fn ends_field(data: &[u8], at: usize) -> bool {
    data.get(at..).is_none_or(|rest| rest.iter().find(|c| !c.is_ascii_whitespace()).is_none_or(|&c| c == b'<'))
}

/// Wartość pola od bajtu `start`: `len` bajtów, a gdy taki odczyt przecina znak UTF-8 albo
/// nie kończy się przed następnym znacznikiem, `len` znaków UTF-8. Zwraca wartość i pozycję
/// za nią.
fn value_at(data: &[u8], start: usize, len: usize) -> (String, usize) {
    let end = (start + len).min(data.len());
    let bytes = &data[start..end];
    if std::str::from_utf8(bytes).is_ok() && ends_field(data, end) {
        return (decode(bytes), end);
    }
    let stop = data[start..].iter().position(|&c| c == b'<').map_or(data.len(), |p| start + p);
    if let Ok(s) = std::str::from_utf8(&data[start..stop]) {
        let chars: String = s.chars().take(len).collect();
        let next = start + chars.len();
        if chars.chars().count() == len && ends_field(data, next) {
            return (chars, next);
        }
    }
    (decode(bytes), end)
}

/// Odczyt pliku ADIF.
pub fn parse(data: &[u8]) -> Result<Adif, AdifError> {
    let mut out = Adif::default();
    let mut current: Vec<Field> = Vec::new();
    let mut in_header = !data.iter().find(|c| !c.is_ascii_whitespace()).is_some_and(|&c| c == b'<');
    let mut saw_eor = false;
    let mut i = 0;
    while let Some(p) = data[i..].iter().position(|&c| c == b'<') {
        let open = i + p;
        let Some(q) = data[open..].iter().position(|&c| c == b'>') else { break };
        let close = open + q;
        let tag = String::from_utf8_lossy(&data[open + 1..close]).into_owned();
        let mut parts = tag.split(':');
        let name = parts.next().unwrap_or_default().trim().to_uppercase();
        let len = parts.next().and_then(|l| l.trim().parse::<usize>().ok());
        i = close + 1;
        match (name.as_str(), len) {
            ("EOH", _) => {
                out.header.append(&mut current);
                in_header = false;
            }
            ("EOR", _) => {
                if in_header {
                    // Plik bez `<EOH>`, ale z tekstem przed pierwszym znacznikiem.
                    in_header = false;
                }
                saw_eor = true;
                if !current.is_empty() {
                    out.records.push(std::mem::take(&mut current));
                }
            }
            (n, Some(len)) if !n.is_empty() => {
                let (value, next) = value_at(data, i, len);
                i = next;
                current.push(Field { name: n.to_owned(), value });
            }
            _ => {}
        }
    }
    if !saw_eor {
        return Err(AdifError::NotAdif);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(name: &str, value: &str) -> Field {
        Field { name: name.into(), value: value.into() }
    }

    #[test]
    fn naglowek_i_rekordy() {
        let a = parse(
            b"ARRL Logbook of the World Status Report\n<PROGRAMID:4>LoTW\n<eoh>\n\
              <CALL:6>DL1ABC <band:3>20M <MODE:2>CW <QSO_DATE:8:D>20261201\n<QSL_RCVD:1>Y <EOR>\n\
              <CALL:6>OK1XYZ<BAND:3>40m<EOR>",
        )
        .unwrap();
        assert_eq!(a.header, vec![f("PROGRAMID", "LoTW")]);
        assert_eq!(a.records.len(), 2);
        assert_eq!(a.records[0], vec![f("CALL", "DL1ABC"), f("BAND", "20M"), f("MODE", "CW"), f("QSO_DATE", "20261201"), f("QSL_RCVD", "Y")]);
        assert_eq!(get(&a.records[1], "band"), Some("40m"));
    }

    #[test]
    fn plik_bez_naglowka() {
        let a = parse(b"<CALL:5>SP9AB<EOR>").unwrap();
        assert!(a.header.is_empty());
        assert_eq!(a.records, vec![vec![f("CALL", "SP9AB")]]);
    }

    #[test]
    fn dlugosci_w_bajtach_i_w_znakach() {
        // „Kraków” ma 7 bajtów UTF-8 i 6 znaków.
        let bytes = parse("<QTH:7>Kraków<CALL:5>SP9AB<EOR>".as_bytes()).unwrap();
        assert_eq!(get(&bytes.records[0], "QTH"), Some("Kraków"));
        assert_eq!(get(&bytes.records[0], "CALL"), Some("SP9AB"));
        let chars = parse("<QTH:6>Kraków<CALL:5>SP9AB<EOR>".as_bytes()).unwrap();
        assert_eq!(get(&chars.records[0], "QTH"), Some("Kraków"));
        assert_eq!(get(&chars.records[0], "CALL"), Some("SP9AB"));
        // Latin-1: „ó” to jeden bajt 0xF3.
        let latin = parse(b"<QTH:6>Krak\xf3w<EOR>").unwrap();
        assert_eq!(get(&latin.records[0], "QTH"), Some("Kraków"));
    }

    #[test]
    fn plik_innego_rodzaju() {
        assert_eq!(parse(b"To jest zwykly tekst.\nBez znacznikow.").unwrap_err(), AdifError::NotAdif);
        assert_eq!(parse(b"<html><body>x</body></html>").unwrap_err(), AdifError::NotAdif);
        assert_eq!(parse(b"").unwrap_err(), AdifError::NotAdif);
    }
}
