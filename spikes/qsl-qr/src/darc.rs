//! Kod QR według propozycji DARC dla IARU R1: dokument VA14_C3_31 (2014), „Proposal protocol
//! version 0”, autor DG5MQ. Dwa bajty wersji, a potem pola: numer pola i dane.
//!
//! Propozycja nie została dokończona. Luki wypełnione tutaj założeniami:
//! - kolejność bajtów liczb: od najstarszego, jak w tekstach Unicode („MSB”, „LSB”);
//! - „length-1” przy znaku obejmuje bajt „Station-Info” i tekst;
//! - „QSL Via” to 63 (sześć jedynek), choć opis mówi o bitach 0-6.
//!
//! Czego nie da się zapisać: emisji (tabela bez CW i FT8, a pole bez numeru), tonu z RST (też bez
//! numeru) i raportów w dB. Tabela pasm jest pusta, więc zamiast pasma jest częstotliwość.

const SOURCE: u8 = 0;
const DESTINATION: u8 = 1;
const VIA: u8 = 5;
const LOCATOR: u8 = 7;
/// Pierwsze pole pierwszego QSO i odległość do pól następnego.
const QSO: usize = 128;
const QSO_STEP: usize = 24;
const TIME: usize = 0;
const QRG_KHZ: usize = 4;
const QRG_MHZ: usize = 5;
const RS_TX: usize = 10;
/// Numery pól mają jeden bajt, a szóste QSO wychodziłoby poza 255.
pub const QSO_MAX: usize = 5;

pub struct Card<'a> {
    pub station: &'a str,
    pub call: &'a str,
    pub via: &'a str,
    pub grid: &'a str,
    pub band: &'a str,
    pub rst: &'a str,
    /// Początki QSO, sekundy od 1970.
    pub times: Vec<u32>,
}

/// Dolna granica pasma w kHz.
fn khz(band: &str) -> Option<u32> {
    Some(match band {
        "2200M" => 136,
        "630M" => 472,
        "160M" => 1_810,
        "80M" => 3_500,
        "60M" => 5_351,
        "40M" => 7_000,
        "30M" => 10_100,
        "20M" => 14_000,
        "17M" => 18_068,
        "15M" => 21_000,
        "12M" => 24_890,
        "10M" => 28_000,
        "6M" => 50_000,
        "4M" => 70_000,
        "2M" => 144_000,
        "70CM" => 430_000,
        "23CM" => 1_240_000,
        _ => return None,
    })
}

fn station_info(call: &str) -> u8 {
    match call.rsplit_once('/').map(|(_, suffix)| suffix) {
        Some("M") => 1,
        Some("AM") => 2,
        Some("MM") => 3,
        Some("P") => 4,
        _ => 0,
    }
}

/// R i S w jednym bajcie; `None`, gdy raport nie jest w skali RS(T).
fn rs(rst: &str) -> Option<u8> {
    let b = rst.as_bytes();
    let digits = (b.len() == 2 || b.len() == 3) && b.iter().all(u8::is_ascii_digit);
    (digits && (b'1'..=b'5').contains(&b[0]) && b[1] >= b'1').then(|| (b[0] - b'1') | (b[1] - b'1') << 3)
}

fn length(n: usize) -> Result<u8, String> {
    u8::try_from(n - 1).map_err(|_| "darc: za długi tekst".into())
}

pub fn encode(card: &Card) -> Result<Vec<u8>, String> {
    let Card { station, call, via, grid, band, rst, times } = card;
    if times.len() > QSO_MAX {
        return Err(format!("format darc mieści najwyżej {QSO_MAX} QSO"));
    }
    let mut out = vec![0, 0];
    let calls = [(SOURCE, *station, station_info(station)), (DESTINATION, *call, station_info(call)), (VIA, *via, 63)];
    for (field, text, info) in calls.into_iter().filter(|(_, text, _)| !text.is_empty()) {
        out.extend([field, length(text.len() + 1)?, info]);
        out.extend(text.bytes());
    }
    if !grid.is_empty() {
        out.extend([LOCATOR, length(grid.len())?]);
        out.extend(grid.bytes());
    }
    let khz = khz(band).ok_or_else(|| format!("darc: nieznane pasmo {band}"))?;
    // Częstotliwość ma dwa bajty, więc od 65,5 MHz w górę jest w MHz.
    let (qrg, value) = u16::try_from(khz).map_or((QRG_MHZ, (khz / 1000) as u16), |v| (QRG_KHZ, v));
    for (n, time) in times.iter().enumerate() {
        let field = |f: usize| (QSO + n * QSO_STEP + f) as u8;
        out.push(field(TIME));
        out.extend(time.to_be_bytes());
        out.push(field(qrg));
        out.extend(value.to_be_bytes());
        if let Some(rs) = rs(rst) {
            out.extend([field(RS_TX), rs]);
        }
    }
    Ok(out)
}

/// Pola odczytane z kodu, po jednym w wierszu. Zna tylko te, które zapisuje [`encode`].
pub fn describe(data: &[u8]) -> Option<String> {
    let mut rest = data.strip_prefix(&[0, 0])?;
    let mut take = |n: usize| {
        let (head, tail) = rest.split_at_checked(n)?;
        rest = tail;
        Some(head)
    };
    let mut out = String::from("wersja 0");
    while let Some(field) = take(1).map(|b| usize::from(b[0])) {
        let line = if field < QSO {
            let len = usize::from(take(1)?[0]) + 1;
            let data = take(len)?;
            let (info, text) = if field == usize::from(LOCATOR) { (None, data) } else { (Some(data[0]), &data[1..]) };
            let name = ["Source Call", "Destination Call", "", "", "", "QSL VIA", "", "Locator"].get(field)?;
            format!("{name}: {}{}", std::str::from_utf8(text).ok()?, info.map_or(String::new(), |i| format!(" (Station-Info {i})")))
        } else {
            let (n, field) = ((field - QSO) / QSO_STEP + 1, (field - QSO) % QSO_STEP);
            let number = |b: &[u8]| b.iter().fold(0u32, |v, b| v << 8 | u32::from(*b));
            match field {
                TIME => format!("QSO{n}-Start-Time: {}", number(take(4)?)),
                QRG_KHZ => format!("QSO{n}-QRG-KHz: {}", number(take(2)?)),
                QRG_MHZ => format!("QSO{n}-QRG-MHz: {}", number(take(2)?)),
                RS_TX => take(1).map(|b| format!("QSO{n}-RS-TX: {}{}", (b[0] & 7) + 1, (b[0] >> 3) + 1))?,
                _ => return None,
            }
        };
        out += "\n";
        out += &line;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bajty ułożone ręcznie według tabel z dokumentu.
    #[test]
    fn bajty_wedlug_dokumentu() {
        let card = Card { station: "SP9XYZ/P", call: "DL1ABC", via: "DL9XYZ", grid: "JO90", band: "20M", rst: "599", times: vec![0x6930_0000, 0x6930_003C] };
        let mut expected = vec![0, 0, 0, 8, 4];
        expected.extend(b"SP9XYZ/P\x01\x06\x00DL1ABC\x05\x06\x3FDL9XYZ\x07\x03JO90");
        // 14000 = 0x36B0; R5 = 100, S9 = 01000.
        expected.extend([128, 0x69, 0x30, 0, 0, 132, 0x36, 0xB0, 138, 0b01000_100]);
        expected.extend([152, 0x69, 0x30, 0, 0x3C, 156, 0x36, 0xB0, 162, 0b01000_100]);
        let data = encode(&card).unwrap();
        assert_eq!(data, expected);
        let text = describe(&data).unwrap();
        for line in ["Source Call: SP9XYZ/P (Station-Info 4)", "QSL VIA: DL9XYZ (Station-Info 63)", "Locator: JO90", "QSO2-QRG-KHz: 14000", "QSO2-RS-TX: 59"] {
            assert!(text.contains(line), "{line}: {text}");
        }
    }

    #[test]
    fn granice_formatu() {
        let card = |n: usize, band: &'static str, rst: &'static str| Card { station: "SP9XYZ", call: "DL1ABC", via: "", grid: "", band, rst, times: vec![0; n] };
        assert!(encode(&card(5, "20M", "59")).is_ok());
        assert!(encode(&card(6, "20M", "59")).is_err());
        assert!(encode(&card(1, "11M", "59")).is_err());
        let vhf = describe(&encode(&card(1, "2M", "-12")).unwrap()).unwrap();
        assert!(vhf.contains("QRG-MHz: 144") && !vhf.contains("RS-TX"), "{vhf}");
    }
}
