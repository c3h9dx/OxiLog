//! Pasma, zakresy i stany potwierdzeń ADIF w całej drodze przez log (constrain-adif-columns).

mod common;
use common::*;
use oxilog_core::adif::{Adif, ImportSummary, Reject, get, parse};
use oxilog_core::model::{Confirmation, QslRcvd, UploadService};
use oxilog_core::qsl::QslSource;
use oxilog_core::sync::SyncOutcome;
use oxilog_core::{Error, ImportProfile, Invalid, Logbook, NewQso, Qso, QsoEdit, field};

/// Rekord w minucie `minute` z podanymi polami, bez pasma.
fn record(minute: u32, fields: &[(&str, &str)]) -> String {
    let mut out = format!("<CALL:6>DL1ABC<QSO_DATE:8>20261201<TIME_ON:4>12{minute:02}<MODE:2>CW<STATION_CALLSIGN:6>SP9XYZ");
    for (name, value) in fields {
        out.push_str(&format!("<{name}:{}>{value}", value.len()));
    }
    out + "<EOR>\n"
}

async fn import(lb: &Logbook, text: &str) -> ImportSummary {
    lb.import_adif(&parse(text.as_bytes()).unwrap(), ImportProfile::Auto, None).await.unwrap()
}

async fn export(lb: &Logbook) -> Adif {
    let mut out = Vec::new();
    lb.export_adif(None, &mut out, None).await.unwrap();
    parse(&out).unwrap()
}

/// Import jednego rekordu z pasmem 20M do pustego logu.
async fn one(fields: &[(&str, &str)]) -> (Logbook, Qso, ImportSummary) {
    let lb = logbook().await;
    let r = import(&lb, &record(0, &[&[("BAND", "20m")], fields].concat())).await;
    let q = lb.qsos().await.unwrap().remove(0);
    (lb, q, r)
}

/// „Różne pasma”, „Nieznane pasmo bez częstotliwości”, „Pasmo z częstotliwości” i liczba poprawek.
#[tokio::test]
async fn pasma_w_imporcie() {
    let lb = logbook().await;
    let text = record(0, &[("BAND", "20"), ("FREQ", "14.074"), ("BAND_RX", "70"), ("FREQ_RX", "435.640")])
        + &record(1, &[("BAND", "20m"), ("FREQ", "7.074")])
        + &record(2, &[("BAND", "11m")])
        + &record(3, &[("BAND", "XYZ"), ("FREQ", "14.074")]);
    let r = import(&lb, &text).await;
    assert_eq!(r.rejected, [(2, Reject::BandMismatch { band: "20M".into(), freq_hz: 7_074_000 }), (3, Reject::UnknownBand)]);
    assert_eq!((r.imported, r.bands_corrected), (2, 2));
    assert_eq!(r.extra_fields.into_iter().collect::<Vec<_>>(), [("BAND".to_owned(), 1)]);
    let qsos = lb.qsos().await.unwrap();
    assert!(qsos.iter().all(|q| q.band.as_deref() == Some("20M") && q.freq_hz == Some(14_074_000)));
    let out = export(&lb).await;
    assert!(out.records.iter().all(|r| r.iter().filter(|f| f.name == "BAND").count() == 1 && get(r, "BAND") == Some("20m")));
}

/// Zapis i edycja: nieznane pasmo i pasmo niezgodne z częstotliwością są odrzucane.
#[tokio::test]
async fn walidacja_pasma() {
    let mut lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    let entry = |band: Option<&str>, freq_hz| NewQso { band: band.map(str::to_owned), freq_hz, ..qso("DL1ABC") };
    for (band, freq, wrong, reason) in [
        ("20", None, field::BAND, Invalid::UnknownBand),
        ("11M", Some(27_205_000), field::BAND, Invalid::UnknownBand),
        ("40M", Some(14_025_000), field::FREQ, Invalid::OutsideTxBand),
    ] {
        let e = lb.save_qso(entry(Some(band), freq)).await.unwrap_err();
        assert!(matches!(e, Error::Validation { field, kind } if (field, kind) == (wrong, reason)), "{band}: {e}");
    }
    let q = lb.save_qso(entry(Some("70cm"), None)).await.unwrap();
    assert_eq!(q.band.as_deref(), Some("70CM"));
    assert_eq!(lb.save_qso(entry(None, Some(27_205_000))).await.unwrap().band, None);
    assert_eq!(lb.save_qso(entry(Some("20M"), Some(14_351_000))).await.unwrap().freq_hz, Some(14_351_000));
    assert!(lb.edit_qso(q.id, QsoEdit { band: Some("11M".into()), ..q.to_edit() }).await.is_err());
    assert_eq!(lb.qso(q.id).await.unwrap(), q);
}

/// „Strefa spoza zakresu”: wartość jest polem dodatkowym i nie trafia do nowego profilu.
#[tokio::test]
async fn strefa_stacji_spoza_zakresu() {
    let (lb, _, r) = one(&[("MY_CQ_ZONE", "99")]).await;
    let profiles = lb.profiles().await.unwrap();
    assert_eq!((profiles.len(), r.profiles_created), (1, 1));
    assert_eq!((profiles[0].station.text("station_call"), profiles[0].station.get("my_cq_zone")), (Some("SP9XYZ"), None));
    assert_eq!(r.extra_fields.keys().collect::<Vec<_>>(), ["MY_CQ_ZONE"]);
}

/// „Stany potwierdzeń w ADIF”: wszystkie cztery scenariusze.
#[tokio::test]
async fn stany_potwierdzen() {
    let (lb, q, r) = one(&[("QSL_RCVD", "R"), ("LOTW_QSL_RCVD", "i")]).await;
    assert_eq!((q.qsl.card.rcvd, q.qsl.lotw.rcvd, q.qsl.eqsl.rcvd), (QslRcvd::Requested, QslRcvd::Ignored, QslRcvd::No));
    assert!(r.extra_fields.is_empty(), "{:?}", r.extra_fields);
    let rec = export(&lb).await.records.remove(0);
    assert_eq!((get(&rec, "QSL_RCVD"), get(&rec, "LOTW_QSL_RCVD"), get(&rec, "EQSL_QSL_RCVD")), (Some("R"), Some("I"), None));

    let (lb, q, _) = one(&[("LOTW_QSL_RCVD", "V"), ("LOTW_QSLRDATE", "20261201")]).await;
    assert_eq!(q.qsl.lotw, Confirmation { rcvd: QslRcvd::Yes, date: Some("20261201".into()) });
    assert_eq!(get(&export(&lb).await.records[0], "LOTW_QSL_RCVD"), Some("Y"));

    for (field, value, extra) in [("QSL_RCVD", "I", "QSLRDATE"), ("EQSL_QSL_RCVD", "X", "EQSL_QSL_RCVD")] {
        let (lb, q, r) = one(&[(field, value), ("QSLRDATE", "20261201")][..if value == "I" { 2 } else { 1 }]).await;
        assert!([&q.qsl.card, &q.qsl.eqsl].into_iter().all(|c| !c.received() && c.date.is_none()));
        assert_eq!(r.extra_fields.keys().collect::<Vec<_>>(), [extra]);
        let rec = export(&lb).await.records.remove(0);
        assert_eq!(get(&rec, field), Some(value));
    }
}

/// „Domyślne stany serwisów”; QSO z N w bazie czeka na wysłanie do LoTW i eQSL.
#[tokio::test]
async fn domyslne_stany_serwisow() {
    let names = ["LOTW_QSL_SENT", "LOTW_QSL_RCVD", "EQSL_QSL_SENT", "EQSL_QSL_RCVD"];
    let (lb, q, r) = one(&names.map(|n| (n, "N"))).await;
    assert!(r.extra_fields.is_empty(), "{:?}", r.extra_fields);
    let rec = export(&lb).await.records.remove(0);
    assert!(names.iter().all(|n| get(&rec, n).is_none()));
    assert_eq!(q.upload, Default::default());
    for service in UploadService::ALL {
        assert_eq!(lb.pending_uploads(service, None).await.unwrap().qsos.len(), 1, "{service:?}");
    }
}

/// „Zamówiona karta w dyplomach” i „Potwierdzenie z LoTW”.
#[tokio::test]
async fn zamowione_nie_potwierdza_a_lotw_zastepuje() {
    let (lb, q, _) = one(&[("DXCC", "230"), ("QSL_RCVD", "R"), ("LOTW_QSL_RCVD", "R")]).await;
    let worked = lb.worked_summary().await.unwrap();
    assert_eq!((worked.len(), worked[0].dxcc, worked[0].confirmed), (1, Some(230), false));
    let report = b"<EOH><CALL:6>DL1ABC<BAND:3>20M<MODE:2>CW<QSO_DATE:8>20261201<TIME_ON:4>1200<QSL_RCVD:1>Y<QSLRDATE:8>20261210<EOR>";
    assert_eq!(lb.import_confirmations(QslSource::Lotw, report, None).await.unwrap().confirmed, 1);
    let after = lb.qso(q.id).await.unwrap().qsl;
    assert_eq!(after.lotw, Confirmation { rcvd: QslRcvd::Yes, date: Some("20261210".into()) });
    assert_eq!(after.card.rcvd, QslRcvd::Requested);
    assert!(lb.worked_summary().await.unwrap()[0].confirmed);
}

/// log-sync „Zamówiona karta na slave”.
#[tokio::test]
async fn zamowiona_karta_ze_slave() {
    let (slave, q, _) = one(&[("QSL_RCVD", "R"), ("EQSL_QSL_RCVD", "I")]).await;
    let master = logbook().await;
    let r = master.sync_import(&slave.snapshot().await.unwrap(), &[]).await.unwrap();
    assert!(matches!(r, SyncOutcome::Done(r) if r.new == 1));
    assert_eq!(master.qso(q.id).await.unwrap().qsl, q.qsl);
    assert_eq!(q.qsl.card.rcvd, QslRcvd::Requested);
}
