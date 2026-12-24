//! Scenariusze ze specyfikacji `dxcc-data` i `qsl-confirmations` (add-dxcc 2.1, 2.3).

mod common;
use common::*;
use oxilog_core::dxcc::CtyList;
use oxilog_core::model::{Confirmation, Confirmations, DxccFields};
use oxilog_core::{Error, Invalid, NewQso, QsoEdit};

fn cty() -> CtyList {
    CtyList::parse(include_str!("../testdata/cty.csv")).unwrap()
}

async fn z_profilem() -> oxilog_core::Logbook {
    let mut lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    lb
}

#[tokio::test]
async fn zapis_qso_z_krajem() {
    let lb = z_profilem().await;
    let d = DxccFields::from_info(&cty().lookup("DL1ABC").unwrap());
    let q = lb.save_qso(NewQso { dxcc: d, ..qso("DL1ABC") }).await.unwrap();
    let r = lb.qso(q.id).await.unwrap();
    assert_eq!(r.dxcc.dxcc, Some(230));
    assert_eq!((r.dxcc.cont.as_deref(), r.dxcc.cqz, r.dxcc.ituz), (Some("EU"), Some(14), Some(28)));
}

#[tokio::test]
async fn qso_bez_listy_krajow_zapisuje_sie_bez_dxcc() {
    let lb = z_profilem().await;
    let q = save(&lb, "DL1ABC").await;
    assert_eq!(lb.qso(q.id).await.unwrap().dxcc, DxccFields::default());
}

#[tokio::test]
async fn nowe_qso_bez_potwierdzen() {
    let lb = z_profilem().await;
    let q = save(&lb, "DL1ABC").await;
    assert_eq!(lb.qso(q.id).await.unwrap().qsl, Confirmations::default());
}

#[tokio::test]
async fn otrzymana_karta_qsl_z_dzisiejsza_data() {
    let lb = z_profilem().await;
    let q = save(&lb, "DL1ABC").await;
    let today = oxilog_core::time::today_adif();
    let qsl = Confirmations { card: Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: None }, ..Default::default() };
    let e = lb.edit_qso(q.id, QsoEdit { qsl, ..q.to_edit() }).await.unwrap();
    assert_eq!(e.qsl.card, Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: Some(today) });
    assert_eq!(lb.qso(q.id).await.unwrap().qsl, e.qsl);
    // Podana data zostaje; odznaczenie usuwa datę.
    let qsl = Confirmations { lotw: Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: Some("20261210".into()) }, ..Default::default() };
    let e = lb.edit_qso(q.id, QsoEdit { qsl, ..e.to_edit() }).await.unwrap();
    assert_eq!(e.qsl.lotw.date.as_deref(), Some("20261210"));
    assert_eq!(e.qsl.card, Confirmation::default());
    let bad = Confirmations { eqsl: Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: Some("20261340".into()) }, ..Default::default() };
    let err = lb.edit_qso(q.id, QsoEdit { qsl: bad, ..e.to_edit() }).await.unwrap_err();
    assert!(matches!(err, Error::Validation { field: "eqsl_qslrdate", kind: Invalid::NotADate }), "{err:?}");
}

#[tokio::test]
async fn poprawka_strefy_w_edycji() {
    let lb = z_profilem().await;
    let d = DxccFields::from_info(&cty().lookup("W1ABC").unwrap());
    assert_eq!(d.cqz, Some(5));
    let q = lb.save_qso(NewQso { dxcc: d, ..qso("W1ABC") }).await.unwrap();
    let dxcc = DxccFields { cqz: Some(4), cont: Some(" na ".into()), ..q.dxcc.clone() };
    let e = lb.edit_qso(q.id, QsoEdit { dxcc, ..q.to_edit() }).await.unwrap();
    assert_eq!((e.dxcc.cqz, e.dxcc.cont.as_deref()), (Some(4), Some("NA")));
    for (dxcc, field) in [
        (DxccFields { cqz: Some(41), ..e.dxcc.clone() }, "cqz"),
        (DxccFields { ituz: Some(0), ..e.dxcc.clone() }, "ituz"),
        (DxccFields { dxcc: Some(1000), ..e.dxcc.clone() }, "dxcc"),
        (DxccFields { cont: Some("XX".into()), ..e.dxcc.clone() }, "cont"),
    ] {
        let err = lb.edit_qso(q.id, QsoEdit { dxcc, ..e.to_edit() }).await.unwrap_err();
        assert!(matches!(err, Error::Validation { field: f, kind: Invalid::OutOfRange } if f == field), "{field}: {err:?}");
    }
}

#[tokio::test]
async fn przeliczenie_starego_logu() {
    let lb = z_profilem().await;
    for i in 0..997 {
        save(&lb, &format!("DL{}ABC", i % 10)).await;
    }
    for _ in 0..3 {
        save(&lb, "SP9ABC/MM").await;
    }
    let r = lb.recalc_dxcc(&cty()).await.unwrap();
    assert_eq!(r, oxilog_core::DxccRecalc { filled: 997, unassigned: 3 });
    let qs = lb.qsos().await.unwrap();
    assert!(qs.iter().filter(|q| q.call.starts_with("DL")).all(|q| q.dxcc.dxcc == Some(230) && q.dxcc.cqz == Some(14)));
    assert!(qs.iter().filter(|q| q.call.ends_with("/MM")).all(|q| q.dxcc.dxcc.is_none()));
    // Ponowne przeliczenie: nic do uzupełnienia poza /MM.
    assert_eq!(lb.recalc_dxcc(&cty()).await.unwrap(), oxilog_core::DxccRecalc { filled: 0, unassigned: 3 });
}

#[tokio::test]
async fn przeliczenie_nie_zmienia_recznej_poprawki() {
    let lb = z_profilem().await;
    let q = save(&lb, "W1ABC").await;
    let dxcc = DxccFields { dxcc: Some(291), cqz: Some(4), ituz: Some(7), cont: Some("NA".into()) };
    lb.edit_qso(q.id, QsoEdit { dxcc: dxcc.clone(), ..q.to_edit() }).await.unwrap();
    let r = lb.recalc_dxcc(&cty()).await.unwrap();
    assert_eq!(r.filled, 0);
    assert_eq!(lb.qso(q.id).await.unwrap().dxcc, dxcc);
}

/// remove-qso-country: numer kraju skreślonego (spoza listy) zostaje po edycji innego pola.
#[tokio::test]
async fn kraj_skreslony_zostaje_po_edycji() {
    let lb = z_profilem().await;
    let dxcc = DxccFields { dxcc: Some(81), ..Default::default() };
    let q = lb.save_qso(NewQso { dxcc: dxcc.clone(), ..qso("DL1ABC") }).await.unwrap();
    lb.edit_qso(q.id, QsoEdit { rst_rcvd: Some("579".into()), ..q.to_edit() }).await.unwrap();
    assert_eq!(lb.qso(q.id).await.unwrap().dxcc, dxcc);
}

/// explain-dxcc-callsign-matches 2.2: uzupełnienie bierze regułę pełnego znaku, pomija
/// RA0LQ/MM i nie przepisuje QSO z już przypisanym krajem.
#[tokio::test]
async fn przeliczenie_z_pelnym_znakiem_i_stacja_morska() {
    let lb = z_profilem().await;
    let empty = save(&lb, "KL7AR").await;
    let maritime = save(&lb, "RA0LQ/MM").await;
    let alaska = DxccFields::from_info(&cty().lookup("KL7").unwrap());
    let kept = lb.save_qso(NewQso { dxcc: alaska.clone(), ..qso("KL7S") }).await.unwrap();
    let r = lb.recalc_dxcc(&cty()).await.unwrap();
    assert_eq!(r, oxilog_core::DxccRecalc { filled: 1, unassigned: 1 });
    let d = lb.qso(empty.id).await.unwrap().dxcc;
    assert_eq!((d.dxcc, d.cont.as_deref(), d.cqz, d.ituz), (Some(291), Some("NA"), Some(4), Some(7)));
    assert_eq!(lb.qso(maritime.id).await.unwrap().dxcc.dxcc, None);
    assert_eq!(lb.qso(kept.id).await.unwrap().dxcc, alaska, "przypisany kraj bez zmian");
}

// ---- DXCC 0 (accept-dxcc-zero) ----

/// „Wpisanie zera” i „QSO z DXCC 0”: zero zapisane w Edycji QSO zostaje po przeliczeniu.
#[tokio::test]
async fn zero_z_edycji_zostaje_po_przeliczeniu() {
    let lb = z_profilem().await;
    let zero = save(&lb, "EA5HRT/P").await;
    let empty = save(&lb, "EA5ABC").await;
    let dxcc = DxccFields { dxcc: Some(0), ..Default::default() };
    lb.edit_qso(zero.id, QsoEdit { dxcc: dxcc.clone(), ..zero.to_edit() }).await.unwrap();
    let r = lb.recalc_dxcc(&cty()).await.unwrap();
    assert_eq!(r, oxilog_core::DxccRecalc { filled: 1, unassigned: 0 });
    assert_eq!(lb.qso(zero.id).await.unwrap().dxcc, dxcc);
    assert_eq!(lb.qso(empty.id).await.unwrap().dxcc.dxcc, Some(281));
}

/// Wymaganie „DXCC 0 w potwierdzeniach LoTW”: zero zastępuje kraj i odwrotnie, a rekord bez
/// `DXCC` niczego nie zmienia. Nadpisania trafiają do Dziennika jako WARN.
#[tokio::test]
async fn zero_w_potwierdzeniach_lotw() {
    let lb = z_profilem().await;
    let some = |n: u16, cont: Option<&str>| DxccFields { dxcc: Some(n), cont: cont.map(str::to_owned), ..Default::default() };
    for (call, before, field, after, overwritten) in [
        ("SP9ABC/MM", some(269, Some("EU")), "<DXCC:1>0", some(0, None), Some((269, 0))),
        ("SP8ABC/MM", DxccFields::default(), "<DXCC:1>0", some(0, None), None),
        ("EA5HRT/P", some(0, None), "<DXCC:3>281", some(281, Some("EU")), Some((0, 281))),
        ("DL1ABC", some(230, Some("EU")), "", some(230, Some("EU")), None),
        ("DL2ABC", some(230, Some("EU")), "<DXCC:4>1000", some(230, Some("EU")), None),
    ] {
        let q = qso_o(&lb, call, "2026-02-15T09:14:00Z", "20M", "CW").await;
        lb.edit_qso(q.id, QsoEdit { dxcc: before, ..q.to_edit() }).await.unwrap();
        let f = format!("<eoh><CALL:{}>{call}<BAND:3>20M<MODE:2>CW<QSO_DATE:8>20260215<TIME_ON:4>0914<QSL_RCVD:1>Y{field}<EOR>", call.len());
        let r = lb.import_confirmations(QslSource::Lotw, f.as_bytes(), Some(&cty())).await.unwrap();
        assert_eq!(r.confirmed, 1, "{call}");
        let q = lb.qso(q.id).await.unwrap();
        assert_eq!((q.qsl.lotw.received(), q.dxcc), (true, after), "{call}");
        assert_eq!(r.overwritten.iter().map(|o| (o.field, o.old, o.new)).collect::<Vec<_>>(), overwritten.map(|(a, b)| ("DXCC", a, b)).into_iter().collect::<Vec<_>>(), "{call}");
    }
}

// ---- Import potwierdzeń (2.4) ----

use oxilog_core::qsl::QslSource;

/// QSO z czasem ustawionym ręcznie (zapis bierze bieżący czas).
async fn qso_o(lb: &oxilog_core::Logbook, call: &str, time: &str, band: &str, mode: &str) -> oxilog_core::Qso {
    let q = lb.save_qso(NewQso { band: Some(band.into()), freq_hz: None, mode: mode.into(), ..qso(call) }).await.unwrap();
    lb.edit_qso(q.id, QsoEdit { qso_time: time.into(), freq_hz: None, ..q.to_edit() }).await.unwrap()
}

#[tokio::test]
async fn import_raportu_lotw_zmienia_tylko_potwierdzenie() {
    let lb = z_profilem().await;
    let q = qso_o(&lb, "DL1ABC", "2026-12-01T12:34:00Z", "20M", "CW").await;
    let before = lb.qso(q.id).await.unwrap();
    let f = b"<eoh><CALL:6>DL1ABC<BAND:3>20M<MODE:2>CW<QSO_DATE:8>20261201<TIME_ON:4>1240<QSL_RCVD:1>Y<QSLRDATE:8>20261210<EOR>";
    let r = lb.import_confirmations(QslSource::Lotw, f, None).await.unwrap();
    assert_eq!((r.records, r.confirmed, r.already), (1, 1, 0));
    let after = lb.qso(q.id).await.unwrap();
    assert_eq!(after.qsl.lotw, Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: Some("20261210".into()) });
    assert_eq!(after.qsl.eqsl, Confirmation::default());
    assert_eq!(QsoEdit { qsl: before.qsl.clone(), ..after.to_edit() }, before.to_edit(), "inne pola bez zmian");
    // Ponowny import: rekord już potwierdzony.
    let r = lb.import_confirmations(QslSource::Lotw, f, None).await.unwrap();
    assert_eq!((r.confirmed, r.already), (0, 1));
}

/// add-lotw-qso-details 2.2, scenariusz „Dane z LoTW w raporcie”: dane korespondenta zapisane
/// razem z potwierdzeniem, stany wysłania bez zmian, ponowny import bez zmian.
#[tokio::test]
async fn dane_korespondenta_z_raportu_lotw() {
    use oxilog_core::model::UploadService;
    let lb = z_profilem().await;
    let dxcc = DxccFields { dxcc: Some(96), cont: Some("SA".into()), cqz: Some(9), ituz: None };
    let a = qso_o(&lb, "J61SY", "2026-11-10T22:15:00Z", "160M", "FT8").await;
    let a = lb.edit_qso(a.id, QsoEdit { dxcc, state: Some("XX".into()), grid: None, ..a.to_edit() }).await.unwrap();
    let b = qso_o(&lb, "DL1ABC", "2026-12-01T12:34:00Z", "20M", "CW").await;
    lb.mark_uploaded(UploadService::ClubLog, &[a.id, b.id], "20261202").await.unwrap();
    let b = lb.qso(b.id).await.unwrap();
    let f = b"<eoh><CALL:5>J61SY<BAND:4>160M<MODE:3>FT8<QSO_DATE:8>20261110<TIME_ON:6>221500<QSL_RCVD:1>Y<QSLRDATE:8>20261220\
        <DXCC:3>097<COUNTRY:9>ST. LUCIA<CQZ:2>08<ITUZ:2>11<GRIDSQUARE:4>FK93<STATE:2>YY<CNTY:3>ABC<IOTA:6>NA-108<EOR>\
        <CALL:6>DL1ABC<BAND:3>20M<MODE:2>CW<QSO_DATE:8>20261201<TIME_ON:4>1234<QSL_RCVD:1>Y<QSLRDATE:8>20261220<EOR>";
    let r = lb.import_downloaded_confirmations(QslSource::Lotw, "lotw", f, "20261221", Some(&cty())).await.unwrap();
    assert_eq!((r.confirmed, r.details_changed), (2, Some(1)));
    let after = lb.qso(a.id).await.unwrap();
    assert_eq!(after.dxcc, DxccFields { dxcc: Some(97), cont: Some("NA".into()), cqz: Some(8), ituz: Some(11) });
    assert_eq!((after.grid.as_deref(), after.state.as_deref(), after.cnty.as_deref(), after.refs.iota.as_deref()), (Some("FK93"), Some("XX"), Some("ABC"), Some("NA-108")));
    assert_eq!(after.qsl.lotw, Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: Some("20261220".into()) });
    let b2 = lb.qso(b.id).await.unwrap();
    assert_eq!(QsoEdit { qsl: b.qsl.clone(), ..b2.to_edit() }, b.to_edit(), "rekord bez danych korespondenta");
    assert!([&after, &b2].iter().all(|q| q.upload == b.upload && q.upload.clublog.code == Some('Y')));
    // Ten sam plik jeszcze raz: nic nowego.
    let r = lb.import_confirmations(QslSource::Lotw, f, Some(&cty())).await.unwrap();
    assert_eq!((r.confirmed, r.already, r.details_changed, r.overwritten.len()), (0, 2, Some(0), 0));
    assert_eq!(lb.qso(a.id).await.unwrap(), after);
    // DXCC spoza listy: nowy numer i pusty kontynent.
    let g = String::from_utf8_lossy(f).replace("<DXCC:3>097", "<DXCC:3>081");
    lb.import_confirmations(QslSource::Lotw, g.as_bytes(), Some(&cty())).await.unwrap();
    let d = lb.qso(a.id).await.unwrap().dxcc;
    assert_eq!((d.dxcc, d.cont, d.cqz), (Some(81), None, Some(8)));
}

/// exact-adif-duplicates 1.3, „Potwierdzenie z innym czasem”: reguła duplikatów importu ADIF nie
/// dotyczy potwierdzeń.
#[tokio::test]
async fn potwierdzenie_eqsl_z_innym_czasem() {
    let lb = z_profilem().await;
    let q = qso_o(&lb, "DL1ABC", "2026-12-01T12:30:00Z", "20M", "CW").await;
    let f = b"<CALL:6>DL1ABC<BAND:3>20M<MODE:2>CW<QSO_DATE:8>20261201<TIME_ON:4>1240<EOR>";
    let r = lb.import_confirmations(QslSource::Eqsl, f, None).await.unwrap();
    assert!(r.unmatched.is_empty(), "{:?}", r.unmatched);
    assert!(lb.qso(q.id).await.unwrap().qsl.eqsl.received());
}

#[tokio::test]
async fn import_bez_pasujacego_qso_i_plik_innego_rodzaju() {
    let lb = z_profilem().await;
    let q = qso_o(&lb, "DL1ABC", "2026-12-01T12:34:00Z", "20M", "CW").await;
    let f = b"<CALL:6>OK1XYZ<BAND:3>40M<MODE:3>SSB<QSO_DATE:8>20261201<TIME_ON:4>0815<EOR>";
    let r = lb.import_confirmations(QslSource::Eqsl, f, None).await.unwrap();
    let [u] = r.unmatched.as_slice() else { panic!("{:?}", r.unmatched) };
    assert_eq!((u.record, u.description.as_str()), (1, "OK1XYZ 40M SSB 2026-12-01 08:15"));
    assert_eq!(u.fields, oxilog_core::adif::parse(f).unwrap().records[0]);
    assert_eq!(lb.qso(q.id).await.unwrap().qsl, Confirmations::default());
    let err = lb.import_confirmations(QslSource::Lotw, b"zwykly tekst, nie ADIF", None).await.unwrap_err();
    assert!(matches!(err, Error::NotAdif), "{err:?}");
    assert_eq!(lb.qso(q.id).await.unwrap().qsl, Confirmations::default());
}

/// Pomiar z zadania 2.4: `cargo test -p oxilog-core --release --test dxcc -- --ignored --nocapture`.
#[tokio::test]
#[ignore]
async fn pomiar_importu_20k_na_logu_100k() {
    let lb = z_profilem().await;
    let calls: Vec<String> = (0..100_000).map(|i| format!("DL{}A{:04}", i % 10, i / 10)).collect();
    let mut adi = String::from("<eoh>\n");
    let t = std::time::Instant::now();
    for (i, c) in calls.iter().enumerate() {
        lb.save_qso(NewQso { band: Some("20M".into()), ..qso(c) }).await.unwrap();
        if i % 5 == 0 {
            adi.push_str(&format!("<CALL:{}>{c}<BAND:3>20M<MODE:2>CW<QSO_DATE:8>{}<TIME_ON:4>{}<QSL_RCVD:1>Y<EOR>\n", c.len(), oxilog_core::time::today_adif(), oxilog_core::time::now_utc()[11..16].replace(':', "")));
        }
    }
    eprintln!("100 000 QSO zapisane w {:?}", t.elapsed());
    let t = std::time::Instant::now();
    let r = lb.import_confirmations(QslSource::Lotw, adi.as_bytes(), None).await.unwrap();
    eprintln!("import 20 000 rekordów: {:?}, potwierdzone {}, bez QSO {}", t.elapsed(), r.confirmed, r.unmatched.len());
    assert_eq!(r.records, 20_000);
}

/// add-awards D1: zestawienie liczy QSO w grupie i podaje najwcześniejszy czas.
#[tokio::test]
async fn zestawienie_z_liczba_qso_i_pierwszym_czasem() {
    let lb = z_profilem().await;
    qso_o(&lb, "DL1ABC", "2026-03-02T10:00:00Z", "20M", "CW").await;
    qso_o(&lb, "DL2ABC", "2025-06-14T08:30:00Z", "20M", "CW").await;
    let rows = lb.worked_summary().await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].qsos, 2);
    assert_eq!(rows[0].first.as_deref(), Some("2025-06-14T08:30:00Z"));
}

#[tokio::test]
async fn zestawienie_z_kontynentem_i_stanem() {
    let lb = z_profilem().await;
    let d = DxccFields::from_info(&cty().lookup("W1ABC").unwrap());
    for (call, state) in [("W1ABC", " ny"), ("W2ABC", "NY"), ("W3ABC", " ")] {
        let n = NewQso { band: Some("20M".into()), mode: "CW".into(), state: Some(state.into()), dxcc: d.clone(), ..qso(call) };
        lb.save_qso(n).await.unwrap();
    }
    let mut rows = lb.worked_summary().await.unwrap();
    rows.sort_by(|a, b| a.state.cmp(&b.state));
    let got: Vec<_> = rows.iter().map(|r| (r.state.as_deref(), r.cont.as_deref(), r.qsos)).collect();
    assert_eq!(got, [(None, Some("NA"), 1), (Some("NY"), Some("NA"), 2)]);
}
