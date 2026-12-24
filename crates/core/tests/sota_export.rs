//! Eksport QSO SOTA do pliku CSV V2 (add-sota-csv-export 1.2).

mod common;

use common::*;
use oxilog_core::adif::parse;
use oxilog_core::sota::{Skip, Skipped};
use oxilog_core::{Error, ImportProfile, Logbook};

async fn z_profilem(pairs: &[(&str, &str)]) -> Logbook {
    let mut lb = logbook().await;
    let p = profile(&lb, "Szczyt", pairs).await;
    lb.set_active_profile(p.id).await.unwrap();
    lb
}

async fn import(lb: &Logbook, text: &str) {
    let p = lb.session().active_profile().unwrap();
    lb.import_adif(&parse(text.as_bytes()).unwrap(), ImportProfile::Profile(p), None).await.unwrap();
}

fn path() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("oxilog-test-{}.csv", uuid::Uuid::now_v7()))
}

fn read(path: &std::path::Path) -> String {
    let s = std::fs::read_to_string(path).unwrap();
    let _ = std::fs::remove_file(path);
    s
}

/// Scenariusze „Aktywacja, łów i S2S”, „Szczyt z profilu”, „Wiersz aktywacji”, „Log
/// posortowany malejąco” i „Komentarz z przecinkiem”: szczyt z profilu i nadpisany w QSO,
/// QSO bez referencji poza plikiem, kolejność czasu, CR LF.
#[tokio::test]
async fn aktywacja_low_i_s2s() {
    let lb = z_profilem(&[("station_call", "SP9ABC/P"), ("my_sota_ref", "SP/BZ-001")]).await;
    import(
        &lb,
        "<CALL:6>DL1ABC<QSO_DATE:8>20261220<TIME_ON:4>1210<BAND:3>20m<FREQ:6>14.062<MODE:2>CW<SOTA_REF:9>OK/KR-001<EOR>\n\
         <CALL:5>G4ELZ<QSO_DATE:8>20261220<TIME_ON:4>1202<BAND:3>40m<FREQ:5>7.032<MODE:2>CW<COMMENT:20>Dave, PSE QSL direct<EOR>\n\
         <CALL:6>G3NOH2<QSO_DATE:8>20261220<TIME_ON:4>1205<BAND:2>2m<MODE:2>FM<MY_SOTA_REF:9>SP/BZ-002<EOR>",
    )
    .await;
    // QSO bez referencji SOTA: z profilu bez szczytu.
    let mut lb = lb;
    let home = profile(&lb, "Dom", &[("station_call", "SP9ABC")]).await;
    lb.set_active_profile(home.id).await.unwrap();
    import(&lb, "<CALL:6>OK1XYZ<QSO_DATE:8>20261220<TIME_ON:4>1300<BAND:3>20m<MODE:2>CW<EOR>").await;

    let p = path();
    let r = lb.export_sota_file(None, &p).await.unwrap();
    assert_eq!((r.written, r.skipped.len()), (3, 0));
    assert!(r.multi_day.is_empty());
    assert_eq!(
        read(&p),
        "V2,SP9ABC/P,SP/BZ-001,20/12/26,1202,7.032MHz,CW,G4ELZ,,\"Dave, PSE QSL direct\"\r\n\
         V2,SP9ABC/P,SP/BZ-002,20/12/26,1205,144MHz,FM,G3NOH2,,\r\n\
         V2,SP9ABC/P,SP/BZ-001,20/12/26,1210,14.062MHz,CW,DL1ABC,OK/KR-001,\r\n"
    );
}

/// Zakres po identyfikatorach (okno Log po filtrze) i łów bez własnego szczytu.
#[tokio::test]
async fn zakres_po_identyfikatorach() {
    let lb = z_profilem(&[("station_call", "SP9ABC")]).await;
    import(
        &lb,
        "<CALL:8>OK1ABC/P<QSO_DATE:8>20261220<TIME_ON:4>1000<BAND:3>20m<MODE:3>USB<SOTA_REF:9>OK/KR-001<EOR>\n\
         <CALL:8>OK2ABC/P<QSO_DATE:8>20261220<TIME_ON:4>1005<BAND:3>40m<MODE:3>FT8<SOTA_REF:9>OK/KR-002<EOR>",
    )
    .await;
    let ids: Vec<_> = lb.qso_rows().await.unwrap().into_iter().filter(|r| r.band.as_deref() == Some("20M")).map(|r| r.id).collect();
    let p = path();
    assert_eq!(lb.export_sota_file(Some(&ids), &p).await.unwrap().written, 1);
    assert_eq!(read(&p), "V2,SP9ABC,,20/12/26,1000,14MHz,SSB,OK1ABC/P,OK/KR-001,\r\n");
}

/// Scenariusze „Ten sam szczyt w dwa dni” i „Różne szczyty w różne dni”.
#[tokio::test]
async fn aktywacje_w_kilku_dniach() {
    let lb = z_profilem(&[("station_call", "SP9ABC/P"), ("my_sota_ref", "SP/BZ-001")]).await;
    import(
        &lb,
        "<CALL:5>G4ELZ<QSO_DATE:8>20261220<TIME_ON:4>1202<BAND:3>40m<MODE:2>CW<EOR>\n\
         <CALL:5>G3NOH<QSO_DATE:8>20261221<TIME_ON:4>0900<BAND:3>40m<MODE:2>CW<EOR>\n\
         <CALL:6>DL1ABC<QSO_DATE:8>20261222<TIME_ON:4>0900<BAND:3>40m<MODE:2>CW<MY_SOTA_REF:9>SP/BZ-002<EOR>\n\
         <CALL:6>DL2ABC<QSO_DATE:8>20261223<TIME_ON:4>0900<BAND:3>40m<MODE:2>CW<MY_SOTA_REF:9>SP/BZ-003<EOR>",
    )
    .await;
    let p = path();
    let r = lb.export_sota_file(None, &p).await.unwrap();
    let _ = read(&p);
    assert_eq!(r.written, 4);
    assert_eq!(r.multi_day, vec![("SP/BZ-001".to_owned(), vec!["20/12/26".to_owned(), "21/12/26".to_owned()])]);
}

/// Scenariusze „QSO bez własnego znaku” i „Brak QSO SOTA”, oraz błąd zapisu bez pliku.
#[tokio::test]
async fn pominiecia_brak_qso_i_blad_zapisu() {
    let mut lb = logbook().await;
    // QSO bez Profilu QSO i bez znaku stacji, np. ze starego importu.
    let record = oxilog_core::model::QsoRecord {
        id: uuid::Uuid::now_v7(),
        profile_id: None,
        qso_time: "2026-12-20T12:02:00Z".into(),
        operator: None,
        qso: oxilog_core::NewQso {
            call: "G4ELZ".into(),
            band: Some("40M".into()),
            mode: "CW".into(),
            overrides: station(&[("my_sota_ref", "SP/BZ-001")]),
            ..Default::default()
        },
        qsl: Default::default(),
        upload: Default::default(),
        card_sent: Default::default(),
        adif_extra: None,
    };
    lb.import_qsos(vec![record], None).await.unwrap();
    let p1 = profile(&lb, "Szczyt", &[("station_call", "SP9ABC/P"), ("my_sota_ref", "SP/BZ-001")]).await;
    lb.set_active_profile(p1.id).await.unwrap();
    import(&lb, "<CALL:5>G3NOH<QSO_DATE:8>20261220<TIME_ON:4>1205<BAND:3>40m<MODE:2>CW<EOR>").await;
    let p = path();
    let r = lb.export_sota_file(None, &p).await.unwrap();
    assert_eq!(r.written, 1);
    assert_eq!(r.skipped, vec![Skipped { call: "G4ELZ".into(), time: "2026-12-20T12:02:00Z".into(), skip: Skip::NoStationCall }]);
    assert_eq!(read(&p).lines().count(), 1);

    let p2 = profile(&lb, "Dom", &[("station_call", "SP9ABC")]).await;
    lb.set_active_profile(p2.id).await.unwrap();
    import(&lb, "<CALL:6>OK1XYZ<QSO_DATE:8>20261221<TIME_ON:4>1000<BAND:3>20m<MODE:2>CW<EOR>").await;
    let ids: Vec<_> = lb.qso_rows().await.unwrap().into_iter().filter(|r| r.call == "OK1XYZ").map(|r| r.id).collect();
    let p = path();
    std::fs::write(&p, "stary").unwrap();
    assert_eq!(lb.export_sota_file(Some(&ids), &p).await.unwrap().written, 0);
    assert!(!p.exists(), "przy zerze QSO SOTA pliku nie ma");

    let bad = std::env::temp_dir().join("brak-katalogu-oxilog-sota").join("x.csv");
    assert!(matches!(lb.export_sota_file(None, &bad).await, Err(Error::Io(_))));
    assert!(!bad.exists());
}
