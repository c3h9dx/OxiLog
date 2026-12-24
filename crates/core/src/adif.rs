//! Odczyt i zapis plików ADIF `.adi` (add-adif-exchange, design.md D1; pierwszy użytkownik
//! odczytu: import potwierdzeń w add-dxcc, D5) oraz odwzorowanie rekordu na QSO (D2).
//!
//! Odczyt jest tolerancyjny: tekst poza znacznikami jest pomijany, typ pola (`<NAME:5:S>`)
//! czytany i pomijany, nazwy pól zamieniane na wielkie litery. Długość pola jest liczona
//! w bajtach (specyfikacja ADIF); gdy odczyt w bajtach przecina znak UTF-8, pole jest
//! czytane według długości w znakach (pliki niektórych programów). Tekst niebędący UTF-8
//! jest dekodowany jako Latin-1.

mod map;

pub(crate) use map::int_in;
pub use map::{ImportedQso, PROFILE_NAME_FIELD, Reject, decode_fields, encode_fields, export_record, format_mhz, from_qso, to_qso};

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

/// Wynik importu pliku ADIF do logu (add-adif-exchange, „Raport importu”).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportSummary {
    /// Liczba rekordów w pliku.
    pub records: usize,
    pub imported: u64,
    /// Pominięte duplikaty w kolejności z pliku.
    pub duplicates: Vec<Duplicate>,
    /// Rekordy pominięte: numer rekordu (od 1) i powód.
    pub rejected: Vec<(usize, Reject)>,
    /// Pola zachowane jako dodatkowe w zaimportowanych QSO, z liczbą wystąpień.
    pub extra_fields: std::collections::BTreeMap<String, u64>,
    /// Pasma podane bez jednostki i poprawione w zaimportowanych QSO.
    pub bands_corrected: u64,
    /// Import w trybie Auto (bez wskazanego profilu).
    pub auto: bool,
    /// Profile utworzone przez import Auto.
    pub profiles_created: u64,
    /// Zapisane różnice danych stacji od wskazanego profilu (wpisy WARN Dziennika, po
    /// angielsku), np. `ADIF import: record 1, profile Dom, MY_GRIDSQUARE: profile JO82, imported JO90`.
    pub warnings: Vec<String>,
}

/// Rekord pominięty przy imporcie jako duplikat (exact-adif-duplicates D4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Duplicate {
    /// Numer rekordu (od 1).
    pub record: usize,
    pub call: String,
    pub band: Option<String>,
    pub mode: String,
    /// Czas UTC rekordu; bez sekund w pliku ma sekundy `00` i `has_seconds` = `false`.
    pub qso_time: String,
    pub has_seconds: bool,
    pub of: DuplicateOf,
}

/// QSO, z którym powtarza się pominięty rekord.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DuplicateOf {
    /// QSO z logu o podanym czasie UTC.
    Log { qso_time: String },
    /// Wcześniejszy rekord pliku o podanym numerze (od 1).
    Record(usize),
}

/// Problematyczny wpis importu (add-import-problems-window D1): rekord, którego dane nie trafiły
/// do logu, z wyjaśnieniem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub comment: String,
    pub record: Vec<Field>,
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
    // Ostatni rekord bez `<EOR>` (plik ucięty albo zapisany niestarannie) też jest rekordem.
    if !current.is_empty() && !in_header {
        out.records.push(current);
    }
    if out.records.is_empty() && !saw_eor {
        return Err(AdifError::NotAdif);
    }
    Ok(out)
}

/// Dopisuje pole `<NAME:len>value` z długością w bajtach UTF-8.
pub fn write_field(out: &mut String, f: &Field) {
    use std::fmt::Write;
    let _ = write!(out, "<{}:{}>{}", f.name, f.value.len(), f.value);
}

/// Dopisuje rekord w jednej linii zakończonej `<EOR>`.
pub fn write_record(out: &mut String, record: &[Field]) {
    for (i, f) in record.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        write_field(out, f);
    }
    out.push_str(" <EOR>\n");
}

/// Dopisuje nagłówek: linię opisu, pola (każde w osobnej linii) i `<EOH>`.
pub fn write_header(out: &mut String, header: &[Field]) {
    out.push_str("OxiLog ADIF export\n");
    for f in header {
        write_field(out, f);
        out.push('\n');
    }
    out.push_str("<EOH>\n");
}

/// Pola nagłówka pliku z OxiLog: wersja ADIF, program, jego wersja i czas utworzenia (UTC).
pub fn header_fields(created_utc: &str) -> Vec<Field> {
    // `YYYY-MM-DDTHH:MM:SSZ` → `YYYYMMDD HHMMSS`.
    let ts = format!("{} {}", created_utc.get(..10).unwrap_or_default().replace('-', ""), created_utc.get(11..19).unwrap_or_default().replace(':', ""));
    vec![
        Field { name: "ADIF_VER".into(), value: "3.1.5".into() },
        Field { name: "PROGRAMID".into(), value: "OxiLog".into() },
        Field { name: "PROGRAMVERSION".into(), value: env!("CARGO_PKG_VERSION").into() },
        Field { name: "CREATED_TIMESTAMP".into(), value: ts },
    ]
}

/// Cały plik: nagłówek i rekordy.
pub fn write(header: &[Field], records: &[Vec<Field>]) -> String {
    let mut out = String::new();
    write_header(&mut out, header);
    for r in records {
        write_record(&mut out, r);
    }
    out
}

/// Plik ADIF z problematycznymi wpisami: nagłówek, a potem komentarz, rekord i pusta linia dla
/// każdego wpisu. Komentarz to tekst poza znacznikami, więc nie może mieć `<` ani nowej linii.
pub fn write_problems(header: &[Field], problems: &[Problem]) -> String {
    let mut out = String::new();
    write_header(&mut out, header);
    for p in problems {
        out.extend(p.comment.chars().map(|c| match c {
            '<' => '(',
            '>' => ')',
            '\n' | '\r' => ' ',
            c => c,
        }));
        out.push('\n');
        write_record(&mut out, &p.record);
        out.push('\n');
    }
    out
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
        assert_eq!(parse(b"  \n ").unwrap_err(), AdifError::NotAdif);
    }

    #[test]
    fn tekst_miedzy_znacznikami_i_typy() {
        let a = parse(b"<call:5:s>SP9AB komentarz <Band:3>20M\r\n<x>\n<MODE:2>CW<eor>").unwrap();
        assert_eq!(a.records, vec![vec![f("CALL", "SP9AB"), f("BAND", "20M"), f("MODE", "CW")]]);
    }

    #[test]
    fn rekord_bez_eor_na_koncu() {
        let a = parse(b"<EOH><CALL:5>SP9AB<EOR><CALL:6>DL1ABC<BAND:3>20M\n").unwrap();
        assert_eq!(a.records.len(), 2);
        assert_eq!(a.records[1], vec![f("CALL", "DL1ABC"), f("BAND", "20M")]);
        let one = parse(b"<CALL:5>SP9AB").unwrap();
        assert_eq!(one.records, vec![vec![f("CALL", "SP9AB")]]);
        // Plik z samym nagłówkiem nie ma rekordów, ale jest plikiem ADIF.
        let head = parse(b"opis\n<PROGRAMID:4>Test<EOH>\n").unwrap_err();
        assert_eq!(head, AdifError::NotAdif);
    }

    #[test]
    fn zapis_i_odczyt_daja_te_same_pola() {
        let header = header_fields("2026-12-19T10:20:30Z");
        assert!(header.contains(&f("CREATED_TIMESTAMP", "20261219 102030")));
        assert!(header.contains(&f("ADIF_VER", "3.1.5")) && header.contains(&f("PROGRAMID", "OxiLog")));
        let records = vec![
            vec![f("CALL", "DL1ABC"), f("QTH", "Kraków"), f("COMMENT", "a <b> c"), f("NAME", "Zoë")],
            vec![f("CALL", "SP9AB"), f("NOTES", "linia 1\nlinia 2")],
        ];
        let text = write(&header, &records);
        assert!(text.starts_with("OxiLog ADIF export\n"));
        assert!(text.contains("<QTH:7>Kraków"), "długość w bajtach UTF-8: {text}");
        let back = parse(text.as_bytes()).unwrap();
        assert_eq!(back.header, header);
        assert_eq!(back.records, records);
    }

    /// add-import-problems-window 1.1, „Ponowny odczyt”.
    #[test]
    fn problematyczne_wpisy_wracaja_bez_komentarzy() {
        let records = vec![
            vec![f("CALL", "DL1ABC"), f("BAND", "20M")],
            vec![f("CALL", "SP9AB"), f("QTH", "Świętochłowice"), f("NOTES", "linia 1\nlinia <2>")],
            vec![f("CALL", "OK1XYZ"), f("RST_SENT", " 599 ")],
        ];
        let problems: Vec<_> = records.iter().map(|r| Problem { comment: "rekord 17:\r\nbrak emisji".into(), record: r.clone() }).collect();
        let header = header_fields("2026-12-19T10:20:30Z");
        let text = write_problems(&header, &problems);
        assert!(text.contains("<EOH>\nrekord 17:  brak emisji\n<CALL:6>DL1ABC <BAND:3>20M <EOR>\n\nrekord 17:"), "{text}");
        assert_eq!(parse(text.as_bytes()).unwrap(), Adif { header, records });
    }

    /// „Znak specjalny w danych”.
    #[test]
    fn znacznik_w_komentarzu_problemu() {
        let bad = Problem { comment: "rekord 1: <EOR> <CALL:3>".into(), record: vec![f("CALL", "<EOR>"), f("BAND", "20M")] };
        let good = Problem { comment: "rekord 2".into(), record: vec![f("CALL", "DL1ABC")] };
        let text = write_problems(&[], &[bad.clone(), good.clone()]);
        assert!(text.contains("\nrekord 1: (EOR) (CALL:3)\n<CALL:5><EOR> <BAND"), "{text}");
        assert_eq!(parse(text.as_bytes()).unwrap().records, [bad.record, good.record]);
    }
}
