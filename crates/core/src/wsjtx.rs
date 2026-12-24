//! Protokół UDP WSJT-X (zmiana `add-wsjt-x-udp`, design.md D1, D2): odczyt i kodowanie
//! komunikatów oraz zamiana dekodu na spot. Bez sieci.
//!
//! Komunikat to strumień `QDataStream` (big-endian): magiczna liczba, numer schematu, typ
//! i identyfikator instancji WSJT-X, a po nich pola typu. Tekst to `QByteArray` z UTF-8:
//! długość `u32` (`0xFFFF_FFFF` = brak wartości) i bajty. Opis pól:
//! <https://github.com/saitohirga/WSJT-X/blob/master/Network/NetworkMessage.hpp>.

use crate::band::band_for_freq;
use crate::refs::find_sota;
use crate::spot::{Spot, SpotSource};

pub const MAGIC: u32 = 0xadbc_cbda;
/// Najwyższy obsługiwany numer schematu (WSJT-X 2.x).
pub const MAX_SCHEMA: u32 = 3;

/// Typy komunikatów.
pub mod kind {
    pub const HEARTBEAT: u32 = 0;
    pub const STATUS: u32 = 1;
    pub const DECODE: u32 = 2;
    pub const QSO_LOGGED: u32 = 5;
    pub const CLOSE: u32 = 6;
    pub const LOGGED_ADIF: u32 = 12;
    pub const HIGHLIGHT_CALLSIGN: u32 = 13;
}

/// Odrzucony komunikat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// Inna magiczna liczba: to nie jest komunikat WSJT-X.
    Magic,
    /// Schemat spoza obsługiwanego zakresu.
    Schema(u32),
    /// Komunikat kończy się przed wymaganym polem.
    Truncated,
    /// Długość pola większa niż reszta komunikatu.
    Length,
    /// Tekst nie jest poprawnym UTF-8.
    Utf8,
}

/// `Status`: stan instancji, z którego dekody biorą częstotliwość radia i emisję.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    pub dial_hz: u64,
    pub mode: String,
    pub dx_call: String,
    pub de_call: String,
}

/// `Decode`: jeden dekod z okna Band Activity.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Decode {
    /// Dekod bieżący; `false` to odtworzenie historii po żądaniu `Replay`.
    pub new: bool,
    /// Czas UTC dekodu w ms od północy.
    pub time_ms: u32,
    pub snr: i32,
    pub dt: f64,
    pub df_hz: u32,
    /// Emisja: nazwa albo jednoznakowy skrót protokołu (`~` FT8, `+` FT4…).
    pub mode: String,
    pub message: String,
    pub low_confidence: bool,
    /// Dekod z odtwarzanego pliku audio.
    pub off_air: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    Heartbeat { max_schema: u32, version: String },
    Status(Status),
    Decode(Decode),
    /// `QSOLogged`: OxiLog zapisuje QSO z `LoggedADIF` (D6), więc treść jest pomijana.
    QsoLogged,
    Close,
    LoggedAdif(String),
    /// Typ nieużywany przez integrację (np. `Clear`, `WSPRDecode`); pomijany.
    Other(u32),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub schema: u32,
    /// Identyfikator instancji WSJT-X (np. `WSJT-X` albo `WSJT-X - rig2`).
    pub id: String,
    pub body: Body,
}

/// Czytnik pól; każde pole sprawdza, czy mieści się w reszcie komunikatu.
struct Reader<'a> {
    data: &'a [u8],
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], DecodeError> {
        if self.data.len() < n {
            return Err(DecodeError::Truncated);
        }
        let (head, rest) = self.data.split_at(n);
        self.data = rest;
        Ok(head)
    }

    fn u8(&mut self) -> Result<u8, DecodeError> {
        Ok(self.take(1)?[0])
    }

    fn bool(&mut self) -> Result<bool, DecodeError> {
        Ok(self.u8()? != 0)
    }

    fn u32(&mut self) -> Result<u32, DecodeError> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into().expect("4 bajty")))
    }

    fn i32(&mut self) -> Result<i32, DecodeError> {
        Ok(i32::from_be_bytes(self.take(4)?.try_into().expect("4 bajty")))
    }

    fn u64(&mut self) -> Result<u64, DecodeError> {
        Ok(u64::from_be_bytes(self.take(8)?.try_into().expect("8 bajtów")))
    }

    fn f64(&mut self) -> Result<f64, DecodeError> {
        Ok(f64::from_be_bytes(self.take(8)?.try_into().expect("8 bajtów")))
    }

    /// `QByteArray` z UTF-8; brak wartości jako pusty tekst.
    fn text(&mut self) -> Result<String, DecodeError> {
        let len = self.u32()?;
        if len == u32::MAX {
            return Ok(String::new());
        }
        let len = len as usize;
        if len > self.data.len() {
            return Err(DecodeError::Length);
        }
        String::from_utf8(self.take(len)?.to_vec()).map_err(|_| DecodeError::Utf8)
    }

    /// Pole dopisane w późniejszej wersji WSJT-X: brak na końcu komunikatu to wartość domyślna.
    fn optional<T: Default>(&mut self, read: impl FnOnce(&mut Self) -> Result<T, DecodeError>) -> Result<T, DecodeError> {
        if self.data.is_empty() { Ok(T::default()) } else { read(self) }
    }
}

/// Odczytuje komunikat. Nieznany typ daje [`Body::Other`] i jest pomijany przez odbiornik.
pub fn decode(data: &[u8]) -> Result<Message, DecodeError> {
    let mut r = Reader { data };
    if r.u32()? != MAGIC {
        return Err(DecodeError::Magic);
    }
    let schema = r.u32()?;
    if !(1..=MAX_SCHEMA).contains(&schema) {
        return Err(DecodeError::Schema(schema));
    }
    let ty = r.u32()?;
    let id = r.text()?;
    let body = match ty {
        kind::HEARTBEAT => {
            let max_schema = r.u32()?;
            let version = r.optional(Reader::text)?;
            Body::Heartbeat { max_schema, version }
        }
        kind::STATUS => {
            let dial_hz = r.u64()?;
            let mode = r.text()?;
            let dx_call = r.text()?;
            let _report = r.text()?;
            let _tx_mode = r.text()?;
            let _tx_enabled = r.bool()?;
            let _transmitting = r.bool()?;
            let _decoding = r.bool()?;
            let _rx_df = r.optional(Reader::u32)?;
            let _tx_df = r.optional(Reader::u32)?;
            let de_call = r.optional(Reader::text)?;
            // Dalsze pola (lokatory, tryb specjalny, okres T/R…) nie są potrzebne.
            Body::Status(Status { dial_hz, mode, dx_call, de_call })
        }
        kind::DECODE => {
            let new = r.bool()?;
            let time_ms = r.u32()?;
            let snr = r.i32()?;
            let dt = r.f64()?;
            let df_hz = r.u32()?;
            let mode = r.text()?;
            let message = r.text()?;
            let low_confidence = r.optional(Reader::bool)?;
            let off_air = r.optional(Reader::bool)?;
            Body::Decode(Decode { new, time_ms, snr, dt, df_hz, mode, message, low_confidence, off_air })
        }
        kind::QSO_LOGGED => Body::QsoLogged,
        kind::CLOSE => Body::Close,
        kind::LOGGED_ADIF => Body::LoggedAdif(r.text()?),
        other => Body::Other(other),
    };
    Ok(Message { schema, id, body })
}

/// Pisarz komunikatu z nagłówkiem.
struct Writer(Vec<u8>);

impl Writer {
    fn new(schema: u32, ty: u32, id: &str) -> Self {
        let mut w = Writer(Vec::with_capacity(64));
        w.u32(MAGIC);
        w.u32(schema);
        w.u32(ty);
        w.text(id);
        w
    }

    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }

    fn bool(&mut self, v: bool) {
        self.u8(u8::from(v));
    }

    fn u16(&mut self, v: u16) {
        self.0.extend_from_slice(&v.to_be_bytes());
    }

    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_be_bytes());
    }

    fn i32(&mut self, v: i32) {
        self.0.extend_from_slice(&v.to_be_bytes());
    }

    fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_be_bytes());
    }

    fn f64(&mut self, v: f64) {
        self.0.extend_from_slice(&v.to_be_bytes());
    }

    fn text(&mut self, s: &str) {
        self.u32(s.len() as u32);
        self.0.extend_from_slice(s.as_bytes());
    }

    /// `QColor`: rodzaj (1 = RGB albo 0 = brak koloru), alfa, R, G, B (po 16 bitów) i wypełnienie.
    fn color(&mut self, rgb: Option<[u8; 3]>) {
        match rgb {
            Some([r, g, b]) => {
                self.u8(1);
                self.u16(0xffff);
                for c in [r, g, b] {
                    self.u16(u16::from(c) * 0x101);
                }
            }
            None => {
                self.u8(0);
                for _ in 0..4 {
                    self.u16(0);
                }
            }
        }
        self.u16(0);
    }
}

/// Odpowiedź na `Heartbeat`: OxiLog podaje najwyższy obsługiwany schemat.
pub fn heartbeat(schema: u32, id: &str, version: &str) -> Vec<u8> {
    let mut w = Writer::new(schema, kind::HEARTBEAT, id);
    w.u32(MAX_SCHEMA);
    w.text(version);
    w.text("");
    w.0
}

/// `HighlightCallsign`: wyróżnienie znaku w oknie Band Activity instancji `id`. Kolory
/// `None` usuwają wyróżnienie; `last` wyróżnia tylko ostatnie wystąpienie znaku.
pub fn highlight(schema: u32, id: &str, call: &str, background: Option<[u8; 3]>, foreground: Option<[u8; 3]>, last: bool) -> Vec<u8> {
    let mut w = Writer::new(schema, kind::HIGHLIGHT_CALLSIGN, id);
    w.text(call);
    w.color(background);
    w.color(foreground);
    w.bool(last);
    w.0
}

/// Kodowanie komunikatów wysyłanych przez WSJT-X: dla testów i lokalnego nadawcy próbnego.
pub mod sender {
    use super::{Decode, Status, Writer, kind};

    pub fn heartbeat(schema: u32, id: &str, max_schema: u32) -> Vec<u8> {
        let mut w = Writer::new(schema, kind::HEARTBEAT, id);
        w.u32(max_schema);
        w.text("2.7.0");
        w.text("");
        w.0
    }

    pub fn status(schema: u32, id: &str, s: &Status) -> Vec<u8> {
        let mut w = Writer::new(schema, kind::STATUS, id);
        w.u64(s.dial_hz);
        w.text(&s.mode);
        w.text(&s.dx_call);
        w.text("-10");
        w.text(&s.mode);
        w.bool(false);
        w.bool(false);
        w.bool(true);
        w.u32(1500);
        w.u32(1500);
        w.text(&s.de_call);
        w.text("JO90");
        w.text("");
        w.bool(false);
        w.text("");
        w.bool(false);
        w.u8(0);
        w.u32(u32::MAX);
        w.u32(u32::MAX);
        w.text("Default");
        w.text("");
        w.0
    }

    pub fn decode(schema: u32, id: &str, d: &Decode) -> Vec<u8> {
        let mut w = Writer::new(schema, kind::DECODE, id);
        w.bool(d.new);
        w.u32(d.time_ms);
        w.i32(d.snr);
        w.f64(d.dt);
        w.u32(d.df_hz);
        w.text(&d.mode);
        w.text(&d.message);
        w.bool(d.low_confidence);
        w.bool(d.off_air);
        w.0
    }

    pub fn close(schema: u32, id: &str) -> Vec<u8> {
        Writer::new(schema, kind::CLOSE, id).0
    }

    pub fn logged_adif(schema: u32, id: &str, adif: &str) -> Vec<u8> {
        let mut w = Writer::new(schema, kind::LOGGED_ADIF, id);
        w.text(adif);
        w.0
    }

    /// `QSOLogged` z polami do lokatora korespondenta; reszta pól nie jest czytana przez OxiLog.
    pub fn qso_logged(schema: u32, id: &str, call: &str) -> Vec<u8> {
        let mut w = Writer::new(schema, kind::QSO_LOGGED, id);
        // Czas zakończenia QDateTime: dzień juliański, ms od północy, UTC.
        w.u64(2_461_029);
        w.u32(45_000_000);
        w.u8(1);
        w.text(call);
        w.text("PM95");
        w.0
    }
}

/// Emisja dekodu: nazwa z dekodu, a gdy dekod podaje skrót protokołu, tryb instancji (D2).
pub fn decode_mode(decode_mode: &str, status_mode: &str) -> Option<&'static str> {
    mode_name(decode_mode).or_else(|| mode_name(status_mode))
}

fn mode_name(s: &str) -> Option<&'static str> {
    const MODES: [&str; 11] = ["FT8", "FT4", "JT65", "JT9", "JT4", "Q65", "FST4", "FST4W", "MSK144", "WSPR", "JT9+JT65"];
    let s = s.trim();
    MODES.iter().find(|m| m.eq_ignore_ascii_case(s)).copied()
}

/// Znak stacji: litery, cyfry i `/`, co najmniej jedna litera i cyfra; bez lokatora `AA00`.
fn callsign(word: &str) -> Option<String> {
    let w = word.trim().to_ascii_uppercase();
    let b = w.as_bytes();
    let ok = (3..=20).contains(&b.len())
        && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'/')
        && b.iter().any(u8::is_ascii_digit)
        && b.iter().any(u8::is_ascii_alphabetic);
    let grid = b.len() == 4 && b[..2].iter().all(|c| (b'A'..=b'R').contains(c)) && b[2..].iter().all(u8::is_ascii_digit);
    (ok && !grid && w != "RR73").then_some(w)
}

/// Znak z ewentualnych nawiasów kątowych (`<SP9ABC/P>`); `<...>` to nierozwiązany skrót.
fn call_word(word: &str) -> Option<String> {
    let inner = word.strip_prefix('<').and_then(|w| w.strip_suffix('>')).unwrap_or(word);
    callsign(inner)
}

/// Kwalifikator CQ (`DX`, `NA`, `POTA`, `TEST`, `290`).
fn cq_qualifier(word: &str) -> bool {
    let n = word.len();
    (word.bytes().all(|c| c.is_ascii_alphabetic()) && (1..=4).contains(&n)) || (n == 3 && word.bytes().all(|c| c.is_ascii_digit()))
}

/// Znak nadającej stacji z treści dekodu (D2): `CQ [kwalifikator] ZNAK …`, `QRZ ZNAK …`
/// i `ADRESAT ZNAK …`. Wolny tekst i nierozwiązane skróty znaków dają `None`.
pub fn sender_call(message: &str) -> Option<String> {
    let words: Vec<&str> = message.split_whitespace().collect();
    match words.as_slice() {
        [first, rest @ ..] if first.eq_ignore_ascii_case("CQ") || first.eq_ignore_ascii_case("QRZ") => match rest {
            [q, call, ..] if cq_qualifier(q) && call_word(q).is_none() => call_word(call),
            [call, ..] => call_word(call),
            [] => None,
        },
        [to, from, ..] => {
            call_word(to)?;
            call_word(from)
        }
        _ => None,
    }
}

/// Czas dekodu jako czas UTC (s): ta sama doba co `now`, a godzina z przyszłości
/// (o więcej niż 5 min) to dekod sprzed północy.
pub fn decode_time(time_ms: u32, now: i64) -> i64 {
    let mut t = now.div_euclid(86_400) * 86_400 + i64::from(time_ms / 1000);
    if t > now + 300 {
        t -= 86_400;
    }
    t
}

/// Spot z bieżącego dekodu (D2): wymaga ostatniego `Status` tej samej instancji, znaku
/// nadawcy i dekodu na żywo. Czas jest obcięty do minuty jak w spotach serwerów.
pub fn decode_spot(d: &Decode, status: Option<&Status>, instance: &str, now: i64) -> Option<Spot> {
    if !d.new || d.off_air {
        return None;
    }
    let status = status.filter(|s| s.dial_hz > 0)?;
    let dx_call = sender_call(&d.message)?;
    let freq_hz = i64::try_from(status.dial_hz).ok()? + i64::from(d.df_hz);
    let time = decode_time(d.time_ms, now);
    let mark = if d.low_confidence { " ?" } else { "" };
    let comment = format!("{:+} dB {}{mark}", d.snr, d.message.trim());
    let spotter = if status.de_call.trim().is_empty() { instance.trim() } else { status.de_call.trim() };
    Some(Spot {
        id: 0,
        time: time - time.rem_euclid(60),
        dx_call,
        freq_hz,
        band: band_for_freq(freq_hz),
        mode: decode_mode(&d.mode, &status.mode),
        mode_source: Default::default(),
        outside: false,
        spotter: spotter.to_ascii_uppercase(),
        sota_ref: find_sota(&comment),
        comment,
        info: Default::default(),
        sources: vec![SpotSource::Wsjtx],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        let s: String = s.split_whitespace().collect();
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    /// Komunikaty złożone ręcznie według NetworkMessage.hpp (schemat 2, id „WSJT-X”).
    #[test]
    fn odczyt_bajtow_wsjt_x() {
        let head = |ty: &str| format!("adbccbda 00000002 {ty} 00000006 57534a542d58");
        let hb = decode(&hex(&format!("{} 00000003 00000005 322e372e30 00000006 616263646566", head("00000000")))).unwrap();
        assert_eq!(hb, Message { schema: 2, id: "WSJT-X".into(), body: Body::Heartbeat { max_schema: 3, version: "2.7.0".into() } });

        // Status z WSJT-X 1.x: bez pól dopisanych później.
        let st = hex(&format!(
            "{} 0000000000d6c090 00000003 465438 00000006 4a41314142 43 00000003 2d3130 00000003 465438 00 00 01",
            head("00000001")
        ));
        let Body::Status(s) = decode(&st).unwrap().body else { panic!() };
        assert_eq!((s.dial_hz, s.mode.as_str(), s.dx_call.as_str(), s.de_call.as_str()), (14_074_000, "FT8", "JA1ABC", ""));

        // Decode: nowy, 12:34:45, -12 dB, DT 0,2 s, 1250 Hz, „~”, treść, bez dwóch flag na końcu.
        let msg = "CQ JA1ABC PM95";
        let dec = hex(&format!(
            "{} 01 02b2fe88 fffffff4 3fc999999999999a 000004e2 00000001 7e {:08x} {}",
            head("00000002"),
            msg.len(),
            msg.bytes().map(|b| format!("{b:02x}")).collect::<String>()
        ));
        let Body::Decode(d) = decode(&dec).unwrap().body else { panic!() };
        assert_eq!(d, Decode { new: true, time_ms: 45_285_000, snr: -12, dt: 0.2, df_hz: 1250, mode: "~".into(), message: msg.into(), low_confidence: false, off_air: false });

        assert_eq!(decode(&hex(&head("00000006"))).unwrap().body, Body::Close);
        let adif = decode(&hex(&format!("{} 00000005 3c656f723e", head("0000000c")))).unwrap();
        assert_eq!(adif.body, Body::LoggedAdif("<eor>".into()));
        // Brak wartości QByteArray (0xFFFFFFFF) to pusty tekst.
        assert_eq!(decode(&hex(&format!("{} ffffffff", head("0000000c")))).unwrap().body, Body::LoggedAdif(String::new()));
    }

    #[test]
    fn kodowanie_i_odczyt_tych_samych_pol() {
        for schema in [2, 3] {
            let s = Status { dial_hz: 7_074_000, mode: "FT4".into(), dx_call: "".into(), de_call: "SP9XYZ".into() };
            assert_eq!(decode(&sender::status(schema, "WSJT-X", &s)).unwrap(), Message { schema, id: "WSJT-X".into(), body: Body::Status(s.clone()) });
            let d = Decode { new: true, time_ms: 1000, snr: 5, dt: -0.5, df_hz: 900, mode: "+".into(), message: "SP9ABC JA1ABC -12".into(), low_confidence: true, off_air: false };
            assert_eq!(decode(&sender::decode(schema, "rig2", &d)).unwrap().body, Body::Decode(d));
            assert_eq!(decode(&sender::heartbeat(schema, "x", 3)).unwrap().body, Body::Heartbeat { max_schema: 3, version: "2.7.0".into() });
            assert_eq!(decode(&sender::close(schema, "x")).unwrap().body, Body::Close);
            assert_eq!(decode(&sender::qso_logged(schema, "x", "JA1ABC")).unwrap().body, Body::QsoLogged);
            assert_eq!(decode(&sender::logged_adif(schema, "x", "<call:3>K1A<eor>")).unwrap().body, Body::LoggedAdif("<call:3>K1A<eor>".into()));
            // Odpowiedź OxiLog: Heartbeat z najwyższym schematem.
            assert_eq!(decode(&heartbeat(schema, "WSJT-X", "OxiLog")).unwrap().body, Body::Heartbeat { max_schema: MAX_SCHEMA, version: "OxiLog".into() });
        }
    }

    #[test]
    fn highlight_bajt_w_bajt() {
        let got = highlight(2, "WSJT-X", "JA1ABC", Some([255, 0, 0]), Some([255, 255, 255]), true);
        let want = hex(
            "adbccbda 00000002 0000000d 00000006 57534a542d58 00000006 4a4131414243
             01 ffff ffff 0000 0000 0000
             01 ffff ffff ffff ffff 0000
             01",
        );
        assert_eq!(got, want);
        // Kolor nieważny usuwa wyróżnienie.
        let clear = highlight(3, "a", "K1A", None, None, false);
        assert!(clear.ends_with(&hex("00000003 4b3141 00 0000 0000 0000 0000 0000 00 0000 0000 0000 0000 0000 00")));
    }

    #[test]
    fn odrzucone_komunikaty() {
        let ok = sender::decode(2, "WSJT-X", &Decode { new: true, message: "CQ K1A FN42".into(), ..Default::default() });
        let mut bad = ok.clone();
        bad[0] = 0;
        assert_eq!(decode(&bad), Err(DecodeError::Magic), "obca magiczna liczba");
        for schema in [0, 4, 99] {
            let mut s = ok.clone();
            s[4..8].copy_from_slice(&u32::to_be_bytes(schema));
            assert_eq!(decode(&s), Err(DecodeError::Schema(schema)), "obcy schemat {schema}");
        }
        // Urwany w każdym miejscu przed treścią dekodu.
        let tail = 2; // dwie flagi opcjonalne
        for n in 0..ok.len() - tail {
            let r = decode(&ok[..n]);
            assert!(matches!(r, Err(DecodeError::Truncated | DecodeError::Length)), "urwany po {n} bajtach: {r:?}");
        }
        // Długość pola większa niż reszta komunikatu (bez przydziału pamięci na tę długość).
        let mut long = sender::logged_adif(2, "x", "abc");
        let at = long.len() - 7;
        long[at..at + 4].copy_from_slice(&0x7fff_ffffu32.to_be_bytes());
        assert_eq!(decode(&long), Err(DecodeError::Length));
        let mut id = sender::close(2, "x");
        id[12..16].copy_from_slice(&5u32.to_be_bytes());
        assert_eq!(decode(&id), Err(DecodeError::Length), "identyfikator dłuższy niż komunikat");
        let mut utf = sender::logged_adif(2, "x", "ab");
        let n = utf.len();
        utf[n - 1] = 0xff;
        assert_eq!(decode(&utf), Err(DecodeError::Utf8));
        // Nieznany typ: poprawny nagłówek, treść pomijana.
        let mut unknown = sender::close(3, "x");
        unknown[8..12].copy_from_slice(&3u32.to_be_bytes());
        unknown.extend_from_slice(b"xyz");
        assert_eq!(decode(&unknown).unwrap().body, Body::Other(3));
    }

    #[test]
    fn znak_nadawcy() {
        for (msg, call) in [
            ("CQ JA1ABC PM95", Some("JA1ABC")),
            ("CQ DX JA1ABC PM95", Some("JA1ABC")),
            ("CQ POTA K1ABC FN42", Some("K1ABC")),
            ("CQ 290 K1ABC FN42", Some("K1ABC")),
            ("QRZ JA1ABC", Some("JA1ABC")),
            ("SP9ABC JA1ABC -12", Some("JA1ABC")),
            ("SP9ABC JA1ABC R-12", Some("JA1ABC")),
            ("SP9ABC JA1ABC RR73", Some("JA1ABC")),
            ("<SP9ABC/P> JA1ABC 73", Some("JA1ABC")),
            ("JA1ABC <SP9ABC/P> RR73", Some("SP9ABC/P")),
            ("CQ <VK9/SP9ABC>", Some("VK9/SP9ABC")),
            ("SP9ABC <...> -10", None),
            ("TNX BOB 73 GL", None),
            ("CQ", None),
            ("SP9ABC JO90", None),
            ("", None),
        ] {
            assert_eq!(sender_call(msg).as_deref(), call, "{msg}");
        }
    }

    #[test]
    fn czas_przy_polnocy() {
        let day = 20_000 * 86_400;
        assert_eq!(decode_time(45_000_000, day + 46_000), day + 45_000);
        // Tuż po północy przychodzi dekod z 23:59:45 poprzedniej doby.
        assert_eq!(decode_time(86_385_000, day + 10), day - 15);
        // Zegar WSJT-X nieco przed zegarem OxiLog: ta sama doba.
        assert_eq!(decode_time(15_000, day + 10), day + 15);
    }

    #[test]
    fn spot_z_dekodu() {
        let now = 20_000 * 86_400 + 45_300;
        let st = Status { dial_hz: 14_074_000, mode: "FT8".into(), dx_call: String::new(), de_call: "sp9xyz".into() };
        let d = Decode { new: true, time_ms: 45_285_000, snr: -12, df_hz: 1250, mode: "~".into(), message: "CQ JA1ABC PM95".into(), ..Default::default() };
        let s = decode_spot(&d, Some(&st), "WSJT-X", now).unwrap();
        assert_eq!((s.dx_call.as_str(), s.freq_hz, s.band, s.mode), ("JA1ABC", 14_075_250, Some("20M"), Some("FT8")));
        assert_eq!((s.time, s.spotter.as_str(), s.comment.as_str()), (20_000 * 86_400 + 45_240, "SP9XYZ", "-12 dB CQ JA1ABC PM95"));
        assert_eq!(s.sources, [SpotSource::Wsjtx]);
        // Jawny tryb dekodu wygrywa z trybem instancji.
        let ft4 = Decode { mode: "FT4".into(), ..d.clone() };
        assert_eq!(decode_spot(&ft4, Some(&st), "x", now).unwrap().mode, Some("FT4"));
        let plus = Decode { mode: "+".into(), ..d.clone() };
        let st4 = Status { mode: "FT4".into(), dial_hz: 7_047_500, ..st.clone() };
        let s4 = decode_spot(&plus, Some(&st4), "x", now).unwrap();
        assert_eq!((s4.mode, s4.freq_hz, s4.band), (Some("FT4"), 7_048_750, Some("40M")), "zmiana częstotliwości radia");
        // Niska pewność: spot z oznaczeniem.
        let low = Decode { low_confidence: true, ..d.clone() };
        assert!(decode_spot(&low, Some(&st), "x", now).unwrap().comment.ends_with(" ?"));
        // Brak Status, odtworzenie historii, plik audio, wolny tekst: bez spotu.
        assert_eq!(decode_spot(&d, None, "x", now), None);
        assert_eq!(decode_spot(&Decode { new: false, ..d.clone() }, Some(&st), "x", now), None);
        assert_eq!(decode_spot(&Decode { off_air: true, ..d.clone() }, Some(&st), "x", now), None);
        assert_eq!(decode_spot(&Decode { message: "TNX BOB 73".into(), ..d.clone() }, Some(&st), "x", now), None);
        // Bez znaku stacji w Status zgłaszającym jest instancja.
        let anon = Status { de_call: String::new(), ..st };
        assert_eq!(decode_spot(&d, Some(&anon), "WSJT-X", now).unwrap().spotter, "WSJT-X");
    }
}
