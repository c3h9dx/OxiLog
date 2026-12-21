//! Testy z zainstalowanym TQSL, uruchamiane ręcznie (`cargo test -p oxilog-tqsl -- --ignored`).
//!
//! `podpis_duplikat_wycofanie` zapisuje bazę duplikatów, więc działa tylko na KOPII katalogu
//! danych TQSL: `TQSLDIR` musi być ustawione i różne od domyślnego katalogu. Lokalizację podaje
//! `OXILOG_TEST_LOCATION`. Plik nie jest wysyłany do LoTW.

use oxilog_tqsl::{Date, Method, QsoResult, SignError, Tqsl, code, data};

/// Testy podpisu używają jednego wątku TQSL w procesie, a nowy podpis wycofuje niezatwierdzony
/// podpis innego testu, więc idą po kolei.
static SIGNING: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
#[ignore = "wymaga zainstalowanego TQSL"]
fn lokalizacje_z_zainstalowanego_tqsl() {
    let tqsl = Tqsl::open(None).expect("zainstalowany TQSL");
    println!("TQSL {} ({:?}) {}", tqsl.version(), tqsl.method(), tqsl.path().display());
    let dir = data::data_dir().expect("katalog danych TQSL");
    let locations = data::read_locations(&dir).unwrap();
    let certs = data::read_certificates(&dir).unwrap();
    for l in &locations {
        let cert = data::certificate_for(&certs, l, Date::today_utc());
        println!("  {:?} {} {} dxcc={} certyfikat={:?}", l.name, l.call, l.grid, l.dxcc, cert.map(|c| (c.qso_from, c.qso_to)));
    }
    assert!(!locations.is_empty(), "TQSL bez lokalizacji stacji");
}

fn rec(call: &str, date: &str) -> String {
    format!("<CALL:{}>{call}<QSO_DATE:8>{date}<TIME_ON:6>120000<BAND:3>20M<MODE:2>CW", call.len())
}

#[test]
#[ignore = "wymaga TQSL, kopii katalogu danych z kluczem (TQSLDIR) i OXILOG_TEST_LOCATION"]
fn podpis_duplikat_wycofanie() {
    let _one = SIGNING.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::var_os("TQSLDIR").expect("TQSLDIR z kopią katalogu TQSL");
    let default = dirs::home_dir().unwrap().join(".tqsl");
    assert_ne!(std::path::Path::new(&dir), default, "nie na prawdziwym katalogu TQSL");
    let location = std::env::var("OXILOG_TEST_LOCATION").expect("OXILOG_TEST_LOCATION");
    let tqsl = Tqsl::open(None).unwrap();
    assert_eq!(tqsl.method(), Method::Library);
    // Znak zależny od czasu, żeby powtórne uruchomienie na tej samej kopii nie dało duplikatu.
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 1000;
    let a = rec(&format!("SP9X{n:03}"), "20240115");
    let b = rec(&format!("SP9Y{n:03}"), "20240116");

    let signed = tqsl.sign(&location, None, vec![a.clone()]).unwrap();
    assert_eq!(signed.results, [QsoResult::Signed]);
    assert!(signed.tq8.starts_with(&[0x1f, 0x8b]), "gzip");
    tqsl.commit().unwrap();

    let again = tqsl.sign(&location, None, vec![b.clone(), a.clone()]).unwrap();
    assert_eq!(again.results, [QsoResult::Signed, QsoResult::Duplicate]);
    tqsl.rollback().unwrap();

    let after = tqsl.sign(&location, None, vec![b.clone()]).unwrap();
    assert_eq!(after.results, [QsoResult::Signed], "po wycofaniu QSO podpisuje się ponownie");
    tqsl.rollback().unwrap();

    // QSO sprzed certyfikatu na drugiej pozycji: błąd wskazuje to QSO, konwersja wycofana.
    let err = tqsl.sign(&location, None, vec![b.clone(), rec("SP9OLD", "19900101")]).unwrap_err();
    match err {
        SignError::Tqsl { code: c, qso, .. } => {
            assert_eq!(c, code::CERT_DATE_MISMATCH);
            println!("błąd przy QSO {qso:?}");
            assert_eq!(qso, Some(1), "numer wiersza wskazuje drugie QSO");
        }
        other => panic!("oczekiwano błędu daty, jest {other:?}"),
    }
    let last = tqsl.sign(&location, None, vec![b]).unwrap();
    assert_eq!(last.results, [QsoResult::Signed], "błąd nie zostawił QSO w bazie duplikatów");
    tqsl.rollback().unwrap();

    let err = tqsl.sign("OxiLog-nie-ma-takiej", None, vec![a]).unwrap_err();
    assert!(matches!(err, SignError::Location { .. }), "{err:?}");
}

/// Tryb „zgłaszaj” (add-lotw-sync D2): QSO z `MY_GRIDSQUARE` innym niż lokator lokalizacji jest
/// błędem niezgodności, a zgodne dane stacji podpisują się. Jak wyżej: tylko na kopii (`TQSLDIR`).
#[test]
#[ignore = "wymaga TQSL, kopii katalogu danych z kluczem (TQSLDIR) i OXILOG_TEST_LOCATION z lokatorem"]
fn niezgodny_lokator_w_trybie_zglaszaj() {
    let _one = SIGNING.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::var_os("TQSLDIR").expect("TQSLDIR z kopią katalogu TQSL");
    assert_ne!(std::path::Path::new(&dir), dirs::home_dir().unwrap().join(".tqsl"), "nie na prawdziwym katalogu TQSL");
    let name = std::env::var("OXILOG_TEST_LOCATION").expect("OXILOG_TEST_LOCATION");
    let loc = data::read_locations(std::path::Path::new(&dir)).unwrap().into_iter().find(|l| l.name == name).expect("lokalizacja");
    assert!(loc.grid.len() >= 4, "lokalizacja z lokatorem");
    let tqsl = Tqsl::open(None).unwrap();
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 1000;
    let with_station = |grid: &str| {
        format!("{}<STATION_CALLSIGN:{}>{}<MY_GRIDSQUARE:{}>{grid}", rec(&format!("SP9G{n:03}"), "20240115"), loc.call.len(), loc.call, grid.len())
    };

    let same = tqsl.sign(&name, None, vec![with_station(&loc.grid)]).unwrap();
    assert_eq!(same.results, [QsoResult::Signed]);
    tqsl.rollback().unwrap();

    let other = if loc.grid[..2].eq_ignore_ascii_case("AA") { "BB00" } else { "AA00" };
    match tqsl.sign(&name, None, vec![with_station(other)]).unwrap_err() {
        SignError::Tqsl { code: c, message, qso } => {
            println!("niezgodność: {c} {message} (QSO {qso:?})");
            assert_eq!(c, code::LOCATION_MISMATCH, "{message}");
        }
        e => panic!("oczekiwano niezgodności lokalizacji, jest {e:?}"),
    }
}
