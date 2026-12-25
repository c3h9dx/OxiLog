//! Zapis QSO z `LoggedADIF` WSJT-X (add-wsjt-x-udp, zadanie 3.1).

mod common;
use std::time::Duration;

use common::*;
use oxilog_core::{Error, Log, Logbook, Reply, Request, Service};

/// Rekord ADIF tak, jak wysyła go WSJT-X 2.7 (nagłówek, jeden rekord, `<EOR>`).
fn wsjtx_adif(call: &str, time_on: &str, extra: &str) -> String {
    format!(
        "\n<adif_ver:5>3.1.0\n<programid:6>WSJT-X\n<EOH>\n<call:{}>{call} <gridsquare:4>PM95 <mode:3>FT8 <rst_sent:3>-10 <rst_rcvd:3>-12 \
         <qso_date:8>20261218 <time_on:6>{time_on} <qso_date_off:8>20261218 <time_off:6>123600 <band:3>20m <freq:9>14.075250 \
         {extra}<EOR>",
        call.len()
    )
}

#[tokio::test]
async fn aktywny_profil_czas_z_adif_i_ponowienie() {
    let lb = logbook().await;
    let dom = profile(&lb, "Dom", &[("station_call", "SP9XYZ"), ("my_grid", "JO90")]).await;
    let adif = wsjtx_adif("JA1ABC", "123445", "");
    let q = lb.save_logged_adif(&adif, Some(dom.id), None).await.unwrap().expect("zapisane").qso;
    assert_eq!(q.profile_id, Some(dom.id));
    assert_eq!(q.qso_time, "2026-12-18T12:34:45Z", "czas z ADIF, nie z chwili zapisu");
    assert_eq!((q.call.as_str(), q.band.as_deref(), q.mode.as_str(), q.freq_hz), ("JA1ABC", Some("20M"), "FT8", Some(14_075_250)));
    assert_eq!((q.rst_sent.as_deref(), q.rst_rcvd.as_deref(), q.grid.as_deref()), (Some("-10"), Some("-12"), Some("PM95")));
    assert_eq!(q.station.text("station_call"), Some("SP9XYZ"), "pole stacji dziedziczone z profilu");
    assert!(q.overridden.is_empty());

    // Retransmisja tego samego rekordu (np. po ponownym uruchomieniu WSJT-X).
    assert!(lb.save_logged_adif(&adif, Some(dom.id), None).await.unwrap().is_none());
    assert!(lb.save_logged_adif(&adif.replace("JA1ABC", "ja1abc"), None, None).await.unwrap().is_none(), "wielkość liter bez znaczenia");
    // To samo QSO w innej minucie albo innej emisji to kolejne QSO.
    assert!(lb.save_logged_adif(&wsjtx_adif("JA1ABC", "124515", ""), Some(dom.id), None).await.unwrap().is_some());
    assert!(lb.save_logged_adif(&adif.replace("<mode:3>FT8", "<mode:4>MFSK <submode:3>FT4"), Some(dom.id), None).await.unwrap().is_some());
    assert_eq!(lb.qsos().await.unwrap().len(), 3);
}

#[tokio::test]
async fn kraj_dxcc_z_listy_krajow() {
    let lb = logbook().await;
    let cty = oxilog_core::dxcc::CtyList::parse(include_str!("../testdata/cty.csv")).unwrap();
    let q = lb.save_logged_adif(&wsjtx_adif("JA1ABC", "123445", ""), None, Some(&cty)).await.unwrap().unwrap().qso;
    assert_eq!((q.dxcc.dxcc, q.dxcc.cont.as_deref()), (Some(339), Some("AS")));
    // Kraj z rekordu ma pierwszeństwo.
    let q = lb.save_logged_adif(&wsjtx_adif("JA1ABC", "130000", "<dxcc:3>291 "), None, Some(&cty)).await.unwrap().unwrap().qso;
    assert_eq!(q.dxcc.dxcc, Some(291));
    // Zero z rekordu to stacja poza podmiotem DXCC, a nie brak kraju (accept-dxcc-zero).
    let q = lb.save_logged_adif(&wsjtx_adif("DL1ABC", "130500", "<dxcc:1>0 "), None, Some(&cty)).await.unwrap().unwrap().qso;
    assert_eq!(q.dxcc.dxcc, Some(0));
    // `COUNTRY` z rekordu jest pomijane: kraj daje znak, a w eksporcie pola nie ma (remove-qso-country).
    let q = lb.save_logged_adif(&wsjtx_adif("JA1ABC", "131500", "<country:7>GERMANY "), None, Some(&cty)).await.unwrap().unwrap().qso;
    assert_eq!(q.dxcc.dxcc, Some(339));
    let mut out = Vec::new();
    lb.export_adif(Some(&[q.id]), &mut out, None).await.unwrap();
    assert!(!String::from_utf8(out).unwrap().to_uppercase().contains("COUNTRY"));
}

#[tokio::test]
async fn bez_profilu_i_nadpisanie_danych_stacji() {
    let lb = logbook().await;
    let adif = wsjtx_adif("JA1ABC", "123445", "<station_callsign:6>SP9XYZ <my_gridsquare:6>JO90AB <operator:5>sp9op ");
    let q = lb.save_logged_adif(&adif, None, None).await.unwrap().unwrap().qso;
    assert_eq!(q.profile_id, None);
    assert_eq!(q.station.text("station_call"), Some("SP9XYZ"));
    assert_eq!(q.station.text("my_grid"), Some("JO90AB"));
    assert_eq!(q.operator.as_deref(), Some("SP9OP"), "operator z ADIF");

    // Z profilem: pola chronione zawsze dziedziczą z profilu, a różnice wracają do ostrzeżenia
    // (enforce-qso-profile-fields).
    let dom = profile(&lb, "Dom", &[("station_call", "SP9AAA"), ("my_grid", "JO90"), ("my_city", "Kraków")]).await;
    let saved = lb.save_logged_adif(&adif.replace("123445", "130000"), Some(dom.id), None).await.unwrap().unwrap();
    let q = &saved.qso;
    assert_eq!((q.station.text("station_call"), q.station.text("my_grid"), q.station.text("my_city")), (Some("SP9AAA"), Some("JO90"), Some("Kraków")));
    assert!(q.overridden.is_empty());
    let kept: Vec<_> = saved.kept_profile.iter().map(|d| (d.column, d.profile.as_ref().map(ToString::to_string), d.received.to_string())).collect();
    assert_eq!(kept, [("station_call", Some("SP9AAA".into()), "SP9XYZ".into()), ("my_grid", Some("JO90".into()), "JO90AB".into())]);
    // Dziedziczony lokator odczytany z bazy.
    let stored = lb.qso(q.id).await.unwrap();
    assert_eq!(stored.station.text("my_grid"), Some("JO90"));
    assert!(!stored.is_overridden("my_grid"));
}

#[tokio::test]
async fn pola_zgodne_z_profilem_dziedziczone() {
    let lb = logbook().await;
    let station = station(&[("station_call", "SP9XYZ"), ("my_grid", "JO90"), ("my_city", "Kraków")]);
    let dom = lb.create_profile("Dom", station).await.unwrap();
    // Wszystkie pola zgodne, znak małymi literami.
    let same = "<station_callsign:6>sp9xyz <my_gridsquare:4>JO90 <my_city:7>Kraków ";
    let q = lb.save_logged_adif(&wsjtx_adif("JA1ABC", "123445", same), Some(dom.id), None).await.unwrap().unwrap().qso;
    assert!(q.overridden.is_empty(), "brak nadpisań: {:?}", q.overridden);
    assert_eq!((q.station.text("station_call"), q.station.text("my_grid")), (Some("SP9XYZ"), Some("JO90")));

    // Lokator różny od profilu: QSO dziedziczy lokator profilu, różnica w ostrzeżeniu.
    let diff = "<station_callsign:6>SP9XYZ <my_gridsquare:6>JO90AB ";
    let saved = lb.save_logged_adif(&wsjtx_adif("JA1ABC", "130000", diff), Some(dom.id), None).await.unwrap().unwrap();
    assert!(saved.qso.overridden.is_empty());
    assert_eq!(saved.qso.station.text("my_grid"), Some("JO90"));
    assert_eq!(saved.kept_profile.iter().map(|d| d.column).collect::<Vec<_>>(), ["my_grid"]);

    // MY_SIG nieobecne w profilu i QTH z inną wielkością liter są różnicami, ale QSO
    // dziedziczy z profilu.
    let extra = "<my_sig:3>WCA <my_city:7>KRAKÓW ";
    let saved = lb.save_logged_adif(&wsjtx_adif("JA1ABC", "131500", extra), Some(dom.id), None).await.unwrap().unwrap();
    assert!(saved.qso.overridden.is_empty());
    assert_eq!(saved.qso.station.text("my_sig"), None);
    assert_eq!(saved.kept_profile.iter().map(|d| d.column).collect::<Vec<_>>(), ["my_city", "my_sig"]);
    // Brak pól stacji w komunikacie: bez różnic.
    let none = lb.save_logged_adif(&wsjtx_adif("JA1ABC", "133000", ""), Some(dom.id), None).await.unwrap().unwrap();
    assert!(none.kept_profile.is_empty() && none.qso.overridden.is_empty());
}

/// trim-station-fields 2.3, „Moc i radio w rekordzie”: z profilem i bez niego moc jest polem QSO,
/// a radio polem dodatkowym; bez różnic do ostrzeżenia.
#[tokio::test]
async fn moc_i_radio_z_wsjtx() {
    let lb = logbook().await;
    let dom = profile(&lb, "Dom", &[("station_call", "SP9XYZ")]).await;
    for (time, profile) in [("123445", Some(dom.id)), ("130000", None)] {
        let adif = wsjtx_adif("JA1ABC", time, "<tx_pwr:2>50 <my_rig:6>IC7300 ");
        let saved = lb.save_logged_adif(&adif, profile, None).await.unwrap().unwrap();
        assert_eq!((saved.qso.tx_pwr, saved.kept_profile.len(), saved.qso.overridden.len()), (Some(50.0), 0, 0));
        let extra = lb.adif_extra(saved.qso.id).await.unwrap();
        assert!(extra.iter().any(|f| f.name == "MY_RIG" && f.value == "IC7300"), "{extra:?}");
        assert!(extra.iter().all(|f| f.name != "TX_PWR"));
    }
}

/// enforce-qso-profile-fields 2.1: jawna wartość przy pustym polu profilu jest różnicą, a QSO
/// dziedziczy pustą wartość; retransmisja nie daje drugiego zapisu.
#[tokio::test]
async fn pusta_wartosc_profilu_i_retransmisja() {
    let lb = logbook().await;
    let dom = profile(&lb, "Dom", &[("station_call", "SP9XYZ")]).await;
    let adif = wsjtx_adif("JA1ABC", "123445", "<my_gridsquare:4>JO90 ");
    let saved = lb.save_logged_adif(&adif, Some(dom.id), None).await.unwrap().unwrap();
    assert_eq!(saved.qso.station.text("my_grid"), None, "pusta wartość z profilu");
    let diff = &saved.kept_profile[0];
    assert_eq!((diff.column, diff.profile.clone(), diff.received.to_string()), ("my_grid", None, "JO90".to_owned()));
    assert!(lb.save_logged_adif(&adif, Some(dom.id), None).await.unwrap().is_none(), "duplikat bez drugiego zapisu");
}

#[tokio::test]
async fn rekord_niepoprawny() {
    let lb = logbook().await;
    let no_call = wsjtx_adif("JA1ABC", "123445", "").replace("<call:6>JA1ABC ", "");
    assert!(matches!(lb.save_logged_adif(&no_call, None, None).await, Err(Error::Validation { field: "call", .. })));
    let bad_time = wsjtx_adif("JA1ABC", "126099", "");
    assert!(matches!(lb.save_logged_adif(&bad_time, None, None).await, Err(Error::Validation { field: "qso_time", .. })));
    let two = format!("{}<call:4>K1AB<qso_date:8>20261218<time_on:4>1300<band:3>20m<mode:3>FT8<eor>", wsjtx_adif("JA1ABC", "123445", ""));
    assert!(matches!(lb.save_logged_adif(&two, None, None).await, Err(Error::NotAdif)), "dokładnie jeden rekord");
    assert!(matches!(lb.save_logged_adif("bez rekordu", None, None).await, Err(Error::NotAdif)));
    let missing = uuid::Uuid::max();
    assert!(lb.save_logged_adif(&wsjtx_adif("JA1ABC", "123445", ""), Some(missing), None).await.is_err(), "usunięty profil");
    assert!(lb.qsos().await.unwrap().is_empty());
}

#[tokio::test]
async fn rownoczesny_odbior_tego_samego_rekordu() {
    let tmp = TempLog::new();
    // Plik, a nie pamięć: tylko on ma kilka połączeń.
    let log = match postgres::empty().await {
        Some(c) => Log::create_postgres(&c, &common::postgres::copies()).await.unwrap(),
        None => Log::create_sqlite(&tmp.0).await.unwrap(),
    };
    let a = Logbook::new(log.clone(), false);
    let b = Logbook::new(log, false);
    let adif = wsjtx_adif("JA1ABC", "123445", "");
    let (ra, rb) = tokio::join!(a.save_logged_adif(&adif, None, None), b.save_logged_adif(&adif, None, None));
    let saved = [ra.unwrap(), rb.unwrap()].iter().filter(|r| r.is_some()).count();
    assert_eq!(saved, 1, "jedno QSO z dwóch równoczesnych zapisów");
    assert_eq!(a.qsos().await.unwrap().len(), 1);
}

#[test]
fn zmiana_logu_lub_profilu_i_brak_logu() {
    let (first, second) = (TempLog::new(), TempLog::new());
    let mut svc = Service::start(|| {}).unwrap();
    let mut call = |req: Request| {
        svc.send(req);
        svc.recv_timeout(Duration::from_secs(10)).expect("brak wyniku").1
    };
    let adif = wsjtx_adif("JA1ABC", "123445", "");
    let r = call(Request::SaveLoggedAdif { log_id: uuid::Uuid::max(), profile: None, adif: adif.clone(), cty: None, solar: Default::default() });
    assert!(matches!(r, Err(Error::NoLogOpen)), "brak otwartego logu");

    let Ok(Reply::Opened { info, .. }) = call(Request::CreateLog { path: first.0.clone(), multi_op: false }) else { panic!() };
    let Ok(Reply::Profile(dom)) = call(Request::CreateProfile { name: "Dom".into(), station: station(&[("station_call", "SP9XYZ")]) }) else { panic!() };
    let Ok(Reply::Profile(cw)) = call(Request::CreateProfile { name: "CW".into(), station: station(&[("station_call", "SP9CW")]) }) else { panic!() };
    // Profil z chwili odbioru, choć przed zapisem aktywny jest już inny.
    call(Request::SetActiveProfile { id: cw.id }).unwrap();
    let Ok(Reply::LoggedAdif(Some(q))) = call(Request::SaveLoggedAdif { log_id: info.log_id, profile: Some(dom.id), adif: adif.clone(), cty: None, solar: Default::default() }) else { panic!() };
    assert_eq!(q.qso.profile_id, Some(dom.id));
    assert!(matches!(call(Request::SaveLoggedAdif { log_id: info.log_id, profile: Some(dom.id), adif: adif.clone(), cty: None, solar: Default::default() }), Ok(Reply::LoggedAdif(None))));

    // Komunikat przyjęty przy pierwszym logu, a przed zapisem otwarto drugi.
    call(Request::CreateLog { path: second.0.clone(), multi_op: false }).unwrap();
    let r = call(Request::SaveLoggedAdif { log_id: info.log_id, profile: Some(dom.id), adif: wsjtx_adif("K1ABC", "130000", ""), cty: None, solar: Default::default() });
    assert!(matches!(r, Err(Error::LogChanged)));
    let Ok(Reply::Qsos(qsos)) = call(Request::ListQsos) else { panic!() };
    assert!(qsos.is_empty(), "nic nie trafiło do drugiego logu");
}
