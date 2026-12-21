//! Podpis QSO przez tqsllib (add-lotw-sync D2, D3).
//!
//! Konwerter tqsllib czyta ADIF z pliku, więc QSO trafiają do pliku tymczasowego: nagłówek w
//! dwóch pierwszych wierszach, potem jedno QSO w wierszu. Konwerter przetwarza rekordy po kolei
//! i dla każdego zwraca podpisany rekord `tCONTACT` albo duplikat, a przy błędzie przerywa.
//! Wyniki przypisujemy więc QSO według kolejności, a wiersz pliku służy do opisu błędu.
//!
//! Po udanym podpisie konwerter zostaje otwarty: QSO są już w bazie duplikatów, ale czekają na
//! `commit` (LoTW przyjął plik) albo `rollback` (odrzucenie, błąd sieci), D3.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::write::GzEncoder;

use crate::engine::{Engine, LibError, Step};
use crate::ffi::code;

/// Liczba wierszy pliku ADIF przed pierwszym QSO.
const HEADER_LINES: u32 = 2;
const CONTACT: &str = "<Rec_Type:8>tCONTACT";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QsoResult {
    /// Podpisane, w pliku `.tq8`.
    Signed,
    /// Już wysłane wcześniej (baza duplikatów TQSL); nie ma go w pliku.
    Duplicate,
}

/// Podpisany plik i wynik dla każdego QSO, w kolejności podanych rekordów.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signed {
    /// Plik `.tq8`: rekordy GABBI skompresowane gzipem. Pusty, gdy nic nie podpisano.
    pub tq8: Vec<u8>,
    pub results: Vec<QsoResult>,
}

impl Signed {
    pub fn signed_count(&self) -> usize {
        self.results.iter().filter(|r| **r == QsoResult::Signed).count()
    }

    pub fn duplicate_count(&self) -> usize {
        self.results.iter().filter(|r| **r == QsoResult::Duplicate).count()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SignError {
    /// Brak hasła albo złe hasło klucza prywatnego.
    #[error("the private key password is missing or wrong")]
    KeyPassword,
    #[error("station location not found: {message}")]
    Location { message: String },
    #[error("no certificate for the station location: {message}")]
    NoCertificate { message: String },
    /// Błąd tqsllib przy QSO o indeksie `qso` (jeśli wiadomo) albo przed nim.
    #[error("TQSL error {code}: {message}")]
    Tqsl { code: i32, message: String, qso: Option<usize> },
    #[error("temporary ADIF file: {0}")]
    File(String),
    #[error("TQSL returned {got} results for {expected} QSOs")]
    Mismatch { expected: usize, got: usize },
    #[error("signing is not available with this TQSL installation")]
    NotSupported,
    #[error("the TQSL worker thread stopped")]
    Worker,
}

/// Plik ADIF dla konwertera: rekordy bez `<EOR>`, każdy w jednym wierszu.
pub fn adif_file(records: &[String]) -> String {
    let mut out = String::from("OxiLog LoTW upload\n<ADIF_VER:5>3.1.4<PROGRAMID:6>OxiLog<EOH>\n");
    for r in records {
        out.extend(r.chars().map(|c| if c == '\r' || c == '\n' { ' ' } else { c }));
        out.push_str("<EOR>\n");
    }
    out
}

fn qso_index(line: Option<u32>, count: usize) -> Option<usize> {
    let i = line?.checked_sub(HEADER_LINES + 1)? as usize;
    (i < count).then_some(i)
}

/// Usuwa plik tymczasowy przy wyjściu z podpisu.
struct TempFile(PathBuf);

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn temp_path() -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("oxilog-lotw-{}-{n}.adi", std::process::id()))
}

/// Podpisuje `records`. Przy sukcesie konwersja zostaje otwarta do `commit` albo `rollback`;
/// przy błędzie jest już wycofana i zamknięta.
pub fn sign(engine: &mut dyn Engine, location: &str, password: Option<&str>, records: &[String]) -> Result<Signed, SignError> {
    let file = TempFile(temp_path());
    fs::write(&file.0, adif_file(records)).map_err(|e| SignError::File(e.to_string()))?;
    let mut attempt = 0;
    loop {
        match run(engine, &file.0, location, password, records.len()) {
            // Nowa baza duplikatów: tqsllib każe zacząć od nowa (spike, macOS).
            Err(Failure::Lib(e)) if e.code == code::NEW_UPLOAD_DB && attempt == 0 => {
                abort(engine);
                attempt += 1;
            }
            Err(e) => {
                abort(engine);
                return Err(e.classify(records.len()));
            }
            Ok(signed) if signed.results.len() != records.len() => {
                abort(engine);
                return Err(SignError::Mismatch { expected: records.len(), got: signed.results.len() });
            }
            Ok(signed) => return Ok(signed),
        }
    }
}

fn abort(engine: &mut dyn Engine) {
    let _ = engine.rollback();
    engine.end();
}

enum Failure {
    Lib(LibError),
    /// Błąd `tqsl_beginSigning`: odblokowanie klucza prywatnego.
    Signing(LibError),
}

impl Failure {
    fn classify(self, count: usize) -> SignError {
        match self {
            Failure::Signing(e) if e.code == code::PASSWORD || e.code == code::OPERATOR_ABORT => SignError::KeyPassword,
            Failure::Signing(e) => SignError::Tqsl { code: e.code, message: e.message, qso: None },
            Failure::Lib(e) => match e.code {
                code::NAME_NOT_FOUND | code::LOCATION_NOT_FOUND => SignError::Location { message: e.message },
                code::CERT_NOT_FOUND => SignError::NoCertificate { message: e.message },
                c => SignError::Tqsl { code: c, message: e.message, qso: qso_index(e.line, count) },
            },
        }
    }
}

fn run(engine: &mut dyn Engine, adif: &Path, location: &str, password: Option<&str>, count: usize) -> Result<Signed, Failure> {
    engine.begin(location, adif).map_err(Failure::Lib)?;
    let mut gabbi = String::new();
    let mut results = Vec::with_capacity(count);
    loop {
        match engine.next() {
            Step::Record { gabbi: g, .. } => {
                if g.contains(CONTACT) {
                    results.push(QsoResult::Signed);
                }
                gabbi.push_str(&g);
            }
            Step::Duplicate { .. } => results.push(QsoResult::Duplicate),
            Step::NeedSigning => engine.begin_signing(password).map_err(Failure::Signing)?,
            Step::End => break,
            Step::Error(e) => return Err(Failure::Lib(e)),
        }
    }
    let tq8 = if results.contains(&QsoResult::Signed) {
        let mut gz = GzEncoder::new(Vec::new(), Compression::default());
        gz.write_all(gabbi.as_bytes()).and_then(|_| gz.finish()).map_err(|e| {
            Failure::Lib(LibError { code: 1, message: format!("gzip: {e}"), line: None })
        })?
    } else {
        Vec::new()
    };
    Ok(Signed { tq8, results })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{FakeEngine, FakeEvent};
    use std::io::Read;

    fn records(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("<CALL:4>SP9{i}<QSO_DATE:8>20240115<TIME_ON:4>1200<BAND:3>20M<MODE:2>CW")).collect()
    }

    fn gunzip(data: &[u8]) -> String {
        let mut s = String::new();
        flate2::read::GzDecoder::new(data).read_to_string(&mut s).unwrap();
        s
    }

    #[test]
    fn plik_adif_ma_jedno_qso_w_wierszu() {
        let text = adif_file(&["<CALL:2>AB\n<X:1>y".into(), "<CALL:2>CD".into()]);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 4);
        assert!(lines[1].ends_with("<EOH>"));
        assert_eq!(lines[2], "<CALL:2>AB <X:1>y<EOR>");
        assert_eq!(qso_index(Some(4), 2), Some(1));
        assert_eq!(qso_index(Some(2), 2), None);
    }

    #[test]
    fn podpis_i_duplikat() {
        let mut fake = FakeEngine::new([FakeEvent::Signed, FakeEvent::Duplicate, FakeEvent::Signed]);
        let signed = sign(&mut fake, "Dom", None, &records(3)).unwrap();
        assert_eq!(signed.results, vec![QsoResult::Signed, QsoResult::Duplicate, QsoResult::Signed]);
        assert_eq!((signed.signed_count(), signed.duplicate_count()), (2, 1));
        let text = gunzip(&signed.tq8);
        assert!(text.starts_with("<Rec_Type:5>tCERT"));
        assert_eq!(text.matches(CONTACT).count(), 2);
        let log = fake.log();
        assert!(log.contains(&"begin Dom".to_string()));
        assert!(log.contains(&"begin_signing none".to_string()));
        assert!(!log.contains(&"rollback".to_string()), "konwersja czeka na commit albo rollback");
        assert!(fake.adif().unwrap().contains("<CALL:4>SP91"), "konwerter dostał plik z QSO");
    }

    #[test]
    fn same_duplikaty_bez_pliku() {
        let mut fake = FakeEngine::new([FakeEvent::Duplicate]);
        let signed = sign(&mut fake, "Dom", None, &records(1)).unwrap();
        assert!(signed.tq8.is_empty());
        assert_eq!(signed.duplicate_count(), 1);
    }

    #[test]
    fn haslo_klucza() {
        let mut fake = FakeEngine::new([FakeEvent::Signed]).with_password("tajne");
        assert_eq!(sign(&mut fake, "Dom", Some("zle"), &records(1)), Err(SignError::KeyPassword));
        assert!(fake.log().contains(&"rollback".to_string()));
        let mut fake = FakeEngine::new([FakeEvent::Signed]).with_password("tajne");
        assert_eq!(sign(&mut fake, "Dom", None, &records(1)), Err(SignError::KeyPassword));
        let mut fake = FakeEngine::new([FakeEvent::Signed]).with_password("tajne");
        assert!(sign(&mut fake, "Dom", Some("tajne"), &records(1)).is_ok());
        assert!(fake.log().contains(&"begin_signing ***".to_string()), "hasła nie ma w logu atrapy");
    }

    #[test]
    fn blad_przy_qso_wycofuje() {
        let mut fake = FakeEngine::new([
            FakeEvent::Signed,
            FakeEvent::Error(LibError { code: code::CERT_DATE_MISMATCH, message: "QSO date".into(), line: Some(4) }),
        ]);
        let err = sign(&mut fake, "Dom", None, &records(3)).unwrap_err();
        assert_eq!(err, SignError::Tqsl { code: code::CERT_DATE_MISMATCH, message: "QSO date".into(), qso: Some(1) });
        let log = fake.log();
        assert_eq!(&log[log.len() - 2..], ["rollback".to_string(), "end".to_string()]);
    }

    #[test]
    fn nowa_baza_duplikatow_ponawia_raz() {
        let mut fake = FakeEngine::new([FakeEvent::Signed]).with_new_upload_db(1);
        let signed = sign(&mut fake, "Dom", None, &records(1)).unwrap();
        assert_eq!(signed.signed_count(), 1);
        assert_eq!(fake.log().iter().filter(|l| l.starts_with("begin ")).count(), 2);

        let mut fake = FakeEngine::new([FakeEvent::Signed]).with_new_upload_db(2);
        assert!(matches!(sign(&mut fake, "Dom", None, &records(1)), Err(SignError::Tqsl { code: code::NEW_UPLOAD_DB, .. })));
    }

    #[test]
    fn bledy_otwarcia() {
        let mut fake = FakeEngine::new([]).with_begin_error(LibError { code: code::NAME_NOT_FOUND, message: "x".into(), line: None });
        assert!(matches!(sign(&mut fake, "Nie ma", None, &records(1)), Err(SignError::Location { .. })));
        let mut fake = FakeEngine::new([]).with_begin_error(LibError { code: code::CERT_NOT_FOUND, message: "x".into(), line: None });
        assert!(matches!(sign(&mut fake, "Dom", None, &records(1)), Err(SignError::NoCertificate { .. })));
    }

    #[test]
    fn rozbiezna_liczba_wynikow() {
        let mut fake = FakeEngine::new([FakeEvent::Signed]);
        assert_eq!(sign(&mut fake, "Dom", None, &records(2)), Err(SignError::Mismatch { expected: 2, got: 1 }));
    }

    #[test]
    fn plik_tymczasowy_usuniety() {
        let mut fake = FakeEngine::new([FakeEvent::Signed]);
        sign(&mut fake, "Dom", None, &records(1)).unwrap();
        let path = fake.adif_path().unwrap();
        assert!(!path.exists());
    }
}
