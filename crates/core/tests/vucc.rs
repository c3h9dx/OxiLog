//! Scenariusze add-vucc-award: pola propagacji i lokatorów granicznych, dane z LoTW, dane do VUCC.

mod common;
use common::*;
use oxilog_core::adif::{Adif, get, parse};
use oxilog_core::model::{Confirmation, Confirmations, Propagation, UploadService};
use oxilog_core::qsl::QslSource;
use oxilog_core::vucc::{CATEGORIES, VuccState};
use oxilog_core::{Error, ImportProfile, Invalid, Logbook, Qso, QsoEdit, QsoProfile, field};

async fn z_profilem() -> (Logbook, QsoProfile) {
    let mut lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ"), ("my_grid", "KN09AB")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    (lb, p)
}

/// Import rekordów `ZNAK MMSS, pola` na 2M w CW z 2026-11-10 22 UTC.
async fn import(lb: &Logbook, p: &QsoProfile, records: &[(&str, &str)]) -> oxilog_core::adif::ImportSummary {
    let text: String = records
        .iter()
        .enumerate()
        .map(|(i, (call, fields))| {
            let band = if fields.contains("<BAND:") { "" } else { "<BAND:2>2m" };
            format!("<CALL:{}>{call}<QSO_DATE:8>20261110<TIME_ON:4>22{:02}<MODE:2>CW{band}{fields}<EOR>\n", call.len(), i + 15)
        })
        .collect();
    lb.import_adif(&parse(text.as_bytes()).unwrap(), ImportProfile::Profile(p.id), None).await.unwrap()
}

async fn by_call(lb: &Logbook, call: &str) -> Qso {
    lb.qsos().await.unwrap().into_iter().find(|q| q.call == call).unwrap()
}

async fn export(lb: &Logbook) -> Adif {
    let mut out = Vec::new();
    lb.export_adif(None, &mut out, None).await.unwrap();
    parse(&out).unwrap()
}

/// Raport LoTW z jednym potwierdzeniem QSO z 22:15 UTC.
fn lotw(call: &str, band: &str, fields: &str) -> Vec<u8> {
    format!(
        "<eoh><CALL:{}>{call}<BAND:{}>{band}<MODE:2>CW<QSO_DATE:8>20261110<TIME_ON:6>221500<QSL_RCVD:1>Y<QSLRDATE:8>20261220{fields}<EOR>",
        call.len(),
        band.len()
    )
    .into_bytes()
}

async fn state(lb: &Logbook) -> VuccState {
    VuccState::from_rows(&lb.vucc_rows().await.unwrap())
}

/// Lokatory kategorii ze stanem potwierdzenia.
fn list(s: &VuccState, name: &str) -> Vec<(String, bool)> {
    let i = CATEGORIES.iter().position(|c| c.name == name).unwrap();
    s.squares(i).iter().map(|(g, c)| (g.clone(), *c)).collect()
}

/// 1.3, 1.4: każda kolumna zapisana, odczytana i wyeksportowana; raport bez pól dodatkowych.
#[tokio::test]
async fn nowe_pola_w_bazie_i_adif() {
    let (lb, p) = z_profilem().await;
    let fields = "<BAND_RX:4>70cm<FREQ_RX:6>435.65<PROP_MODE:3>SAT<SAT_NAME:5>RS-44<VUCC_GRIDS:9>JO90,JO91<MY_VUCC_GRIDS:9>KN09,KN19";
    let r = import(&lb, &p, &[("DL1ABC", fields), ("DL2ABC", "")]).await;
    assert_eq!((r.imported, r.extra_fields.len()), (2, 0), "{:?}", r.extra_fields);
    let q = by_call(&lb, "DL1ABC").await;
    let expected = Propagation {
        prop_mode: Some("SAT".into()),
        sat_name: Some("RS-44".into()),
        band_rx: Some("70CM".into()),
        freq_rx: Some(435_650_000),
        vucc_grids: Some("JO90,JO91".into()),
        my_vucc_grids: Some("KN09,KN19".into()),
    };
    assert_eq!(q.prop, expected);
    assert_eq!(by_call(&lb, "DL2ABC").await.prop, Propagation::default());
    let a = export(&lb).await;
    let got = |r: usize| ["BAND_RX", "FREQ_RX", "PROP_MODE", "SAT_NAME", "VUCC_GRIDS", "MY_VUCC_GRIDS"].map(|f| get(&a.records[r], f));
    assert_eq!(got(0), [Some("70cm"), Some("435.65"), Some("SAT"), Some("RS-44"), Some("JO90,JO91"), Some("KN09,KN19")]);
    assert_eq!(got(1), [None; 6]);
    // Edycja innego pola nie rusza pól, których Edycja QSO nie ma.
    let q = lb.edit_qso(q.id, QsoEdit { name: Some("Hans".into()), ..q.to_edit() }).await.unwrap();
    assert_eq!(q.prop, expected);
}

/// „Niepoprawna lista graniczna” i nieznana propagacja: pola dodatkowe, wymienione w raporcie.
#[tokio::test]
async fn niepoprawne_wartosci_jako_pola_dodatkowe() {
    let (lb, p) = z_profilem().await;
    let r = import(&lb, &p, &[("DL1ABC", "<VUCC_GRIDS:9>JO90,JO92<PROP_MODE:3>XYZ")]).await;
    assert_eq!(r.extra_fields.keys().map(String::as_str).collect::<Vec<_>>(), ["PROP_MODE", "VUCC_GRIDS"]);
    assert_eq!(by_call(&lb, "DL1ABC").await.prop, Propagation::default());
    let a = export(&lb).await;
    assert_eq!((get(&a.records[0], "VUCC_GRIDS"), get(&a.records[0], "PROP_MODE")), (Some("JO90,JO92"), Some("XYZ")));
}

/// 1.4: propagacja i satelita z `LoggedADIF` WSJT-X.
#[tokio::test]
async fn propagacja_z_wsjtx() {
    let (lb, p) = z_profilem().await;
    let adif = "<EOH><call:6>DL1ABC<mode:3>FT8<qso_date:8>20261218<time_on:6>123445<band:2>2m<prop_mode:3>SAT<sat_name:5>RS-44<EOR>";
    let q = lb.save_logged_adif(adif, Some(p.id), None).await.unwrap().unwrap().qso;
    assert_eq!((q.prop.prop_mode.as_deref(), q.prop.sat_name.as_deref()), (Some("SAT"), Some("RS-44")));
}

/// Scenariusze delty `qso-logging`: oznaczenie satelity, wyczyszczenie, wartość z importu.
#[tokio::test]
async fn edycja_propagacji_i_satelity() {
    let (lb, p) = z_profilem().await;
    import(&lb, &p, &[("DL1ABC", "<GRIDSQUARE:4>JO90"), ("DL2ABC", "<PROP_MODE:3>XYZ<QSL_VIA:3>tnx")]).await;
    let q = by_call(&lb, "DL1ABC").await;
    assert_eq!(list(&state(&lb).await, "144 MHz"), [("JO90".into(), false)]);
    let edit = QsoEdit { prop_mode: Some("SAT".into()), sat_name: Some("RS-44 ".into()), ..q.to_edit() };
    let q = lb.edit_qso(q.id, edit).await.unwrap();
    assert_eq!((q.prop.prop_mode.as_deref(), q.prop.sat_name.as_deref()), (Some("SAT"), Some("RS-44")));
    let s = state(&lb).await;
    assert_eq!((list(&s, "144 MHz"), list(&s, "Satellite")), (vec![], vec![("JO90".into(), false)]));

    let q = lb.edit_qso(q.id, QsoEdit { prop_mode: None, sat_name: Some(" ".into()), ..q.to_edit() }).await.unwrap();
    assert_eq!(q.prop, Propagation::default());
    assert_eq!(get(&export(&lb).await.records[0], "PROP_MODE"), None);

    // Niepoprawna wartość z pliku znika po zmianie propagacji, inne pola dodatkowe zostają.
    let extra = |f: Vec<oxilog_core::adif::Field>| f.into_iter().map(|f| f.name).collect::<Vec<_>>();
    let b = by_call(&lb, "DL2ABC").await;
    let b = lb.edit_qso(b.id, QsoEdit { name: Some("Ewa".into()), ..b.to_edit() }).await.unwrap();
    assert_eq!(extra(lb.adif_extra(b.id).await.unwrap()), ["PROP_MODE", "QSL_VIA"], "edycja innego pola nic nie usuwa");
    let b = lb.edit_qso(b.id, QsoEdit { prop_mode: Some("SAT".into()), ..b.to_edit() }).await.unwrap();
    assert_eq!(extra(lb.adif_extra(b.id).await.unwrap()), ["QSL_VIA"]);

    let err = lb.edit_qso(b.id, QsoEdit { prop_mode: Some("XYZ".into()), ..b.to_edit() }).await.unwrap_err();
    assert!(matches!(err, Error::Validation { field: field::PROP_MODE, kind: Invalid::OutOfRange }), "{err:?}");
}

/// „Zmiana propagacji po wysłaniu”: stan Club Log zostaje „wysłane”.
#[tokio::test]
async fn propagacja_bez_zmiany_stanu_club_log() {
    let (lb, p) = z_profilem().await;
    import(&lb, &p, &[("DL1ABC", "")]).await;
    let q = by_call(&lb, "DL1ABC").await;
    lb.mark_uploaded(UploadService::ClubLog, &[q.id], "20261202").await.unwrap();
    let edit = QsoEdit { prop_mode: Some("SAT".into()), sat_name: Some("RS-44".into()), ..q.to_edit() };
    let e = lb.edit_qso_checked(q.id, edit).await.unwrap();
    assert!(!e.clublog_modified);
    assert_eq!(e.qso.upload.clublog.code, Some('Y'));
}

/// 3.1: dane z LoTW zapisane razem z potwierdzeniem; eQSL ich nie zmienia.
#[tokio::test]
async fn dane_z_lotw_w_bazie() {
    let (lb, p) = z_profilem().await;
    import(&lb, &p, &[("DL1ABC", "<GRIDSQUARE:6>JO90ab")]).await;
    let fields = "<PROP_MODE:3>SAT<SAT_NAME:5>RS-44<VUCC_GRIDS:9>JO90,JO91";
    let r = lb.import_confirmations(QslSource::Eqsl, &lotw("DL1ABC", "2M", fields), None).await.unwrap();
    assert_eq!((r.confirmed, r.details_changed), (1, None));
    assert_eq!(by_call(&lb, "DL1ABC").await.prop, Propagation::default());
    let r = lb.import_downloaded_confirmations(QslSource::Lotw, "lotw", &lotw("DL1ABC", "2M", fields), "20261221", None).await.unwrap();
    assert_eq!((r.confirmed, r.details_changed, r.grid_mismatches.len()), (1, Some(1), 0));
    let q = by_call(&lb, "DL1ABC").await;
    let expected =
        Propagation { prop_mode: Some("SAT".into()), sat_name: Some("RS-44".into()), vucc_grids: Some("JO90,JO91".into()), ..Default::default() };
    assert_eq!((q.prop, q.grid.as_deref()), (expected, Some("JO90AB")));
    let r = lb.import_confirmations(QslSource::Lotw, &lotw("DL1ABC", "2M", fields), None).await.unwrap();
    assert_eq!((r.already, r.details_changed), (1, Some(0)), "ponowny import bez zmian");
}

/// 4.1: własny lokator z profilu i nadpisany w QSO, każda z flag potwierdzenia.
#[tokio::test]
async fn dane_do_vucc_z_bazy() {
    let (lb, p) = z_profilem().await;
    let qsl = |f: &str| format!("<GRIDSQUARE:4>JO90<{f}:1>Y");
    let (l, c, e) = (qsl("LOTW_QSL_RCVD"), qsl("QSL_RCVD"), qsl("EQSL_QSL_RCVD"));
    import(&lb, &p, &[("DL1ABC", &l), ("DL2ABC", &c), ("DL3ABC", &e), ("DL4ABC", "<MY_GRIDSQUARE:4>JO82")]).await;
    let mut rows = lb.vucc_rows().await.unwrap();
    rows.sort_by(|a, b| a.qso_time.cmp(&b.qso_time));
    assert_eq!(rows.iter().map(|r| r.confirmed).collect::<Vec<_>>(), [true, true, false, false], "LoTW, karta, eQSL, nic");
    assert_eq!(rows.iter().map(|r| r.my_grid.as_deref()).collect::<Vec<_>>(), [Some("KN09AB"), Some("KN09AB"), Some("KN09AB"), Some("JO82")]);
    assert!(rows.iter().all(|r| r.profile_id == Some(p.id)));
    // Wiersz z bazy jest taki sam jak wiersz zapisanego QSO dopisywany przyrostowo.
    let mut qsos = lb.qsos().await.unwrap();
    qsos.sort_by(|a, b| a.qso_time.cmp(&b.qso_time));
    assert_eq!(rows, qsos.iter().map(Into::into).collect::<Vec<_>>());
}

/// „Lokator poprawiony według karty”.
#[tokio::test]
async fn lokator_poprawiony_wedlug_karty() {
    let (lb, p) = z_profilem().await;
    import(&lb, &p, &[("DL1ABC", "<GRIDSQUARE:4>JO90")]).await;
    let q = by_call(&lb, "DL1ABC").await;
    let qsl = Confirmations { card: Confirmation { rcvd: true, date: None }, ..Default::default() };
    lb.edit_qso(q.id, QsoEdit { grid: Some("JO91".into()), qsl, ..q.to_edit() }).await.unwrap();
    assert_eq!(list(&state(&lb).await, "144 MHz"), [("JO91".into(), true)]);
}

/// „Inny lokator w LoTW” i „Samo eQSL”: liczy się lokator z QSO.
#[tokio::test]
async fn inny_lokator_w_lotw() {
    let (lb, p) = z_profilem().await;
    import(&lb, &p, &[("DL1ABC", "<GRIDSQUARE:4>JO91")]).await;
    lb.import_confirmations(QslSource::Eqsl, &lotw("DL1ABC", "2M", ""), None).await.unwrap();
    assert_eq!(list(&state(&lb).await, "144 MHz"), [("JO91".into(), false)], "samo eQSL nie potwierdza");
    let r = lb.import_confirmations(QslSource::Lotw, &lotw("DL1ABC", "2M", "<GRIDSQUARE:4>JO90"), None).await.unwrap();
    assert_eq!(r.grid_mismatches.len(), 1);
    assert_eq!(list(&state(&lb).await, "144 MHz"), [("JO91".into(), true)]);
    assert_eq!(by_call(&lb, "DL1ABC").await.grid.as_deref(), Some("JO91"));
}
