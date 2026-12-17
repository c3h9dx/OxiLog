//! Scenariusze ze specyfikacji `qso-logging`.

mod common;
use common::*;
use hamlog_core::{Confirm, Error, NewQso, Value};

async fn z_profilem(pairs: &[(&str, &str)]) -> (hamlog_core::Logbook, hamlog_core::QsoProfile) {
    let mut lb = logbook().await;
    let p = profile(&lb, "Dom", pairs).await;
    lb.set_active_profile(p.id).await.unwrap();
    (lb, p)
}

// ---- Zapis QSO (6.1) ----

#[tokio::test]
async fn zapis_kompletnego_qso() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let before = hamlog_core::time::now_utc();
    let q = lb
        .save_qso(NewQso {
            call: "dl1abc".into(),
            freq_hz: Some(14_025_000),
            mode: "cw".into(),
            rst_sent: Some("599".into()),
            rst_rcvd: Some("579".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    let after = hamlog_core::time::now_utc();
    assert_eq!(q.call, "DL1ABC");
    assert_eq!(q.freq_hz, Some(14_025_000));
    assert_eq!(q.mode, "CW");
    assert_eq!(q.rst_sent.as_deref(), Some("599"));
    assert_eq!(q.rst_rcvd.as_deref(), Some("579"));
    assert!(before <= q.qso_time && q.qso_time <= after, "czas UTC chwili zapisu: {}", q.qso_time);
    assert!(q.qso_time.ends_with('Z'));
    assert_eq!(lb.qsos().await.unwrap(), vec![q]);
}

#[tokio::test]
async fn brak_znaku_korespondenta() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let err = lb.save_qso(qso("  ")).await.unwrap_err();
    assert!(matches!(err, Error::Validation { field: "Znak korespondenta", .. }), "{err:?}");
    assert!(lb.qsos().await.unwrap().is_empty());
}

#[tokio::test]
async fn wymagane_pasmo_lub_czestotliwosc_i_emisja() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let mut q = qso("DL1ABC");
    q.freq_hz = None;
    assert!(matches!(lb.save_qso(q.clone()).await, Err(Error::Validation { field: "Pasmo lub częstotliwość", .. })));
    q.band = Some("20m".into());
    assert_eq!(lb.save_qso(q.clone()).await.unwrap().band.as_deref(), Some("20M"));
    q.mode = String::new();
    assert!(matches!(lb.save_qso(q).await, Err(Error::Validation { field: "Emisja", .. })));
}

// ---- Dziedziczenie i nadpisywanie (6.2) ----

#[tokio::test]
async fn qso_dziedziczy_referencje() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ/P"), ("my_sota_ref", "SP/BZ-001")]).await;
    let q = save(&lb, "DL1ABC").await;
    assert_eq!(q.station.text("my_sota_ref"), Some("SP/BZ-001"));
    assert!(!q.is_overridden("my_sota_ref"));

    // Wartość pozostaje powiązana z profilem, a nie skopiowana.
    let mut st = p.station.clone();
    st.set("my_sota_ref", "SP/BZ-003").unwrap();
    lb.edit_profile(p.id, &p.name, st, Confirm::Yes { affected: 1 }).await.unwrap();
    assert_eq!(lb.qso(q.id).await.unwrap().station.text("my_sota_ref"), Some("SP/BZ-003"));
}

#[tokio::test]
async fn nadpisanie_lokatora() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ"), ("my_grid", "KN09ab")]).await;
    let mut q = qso("DL1ABC");
    q.overrides.set("my_grid", "KN09ac").unwrap();
    let q = lb.save_qso(q).await.unwrap();
    assert_eq!(q.station.text("my_grid"), Some("KN09AC"));
    assert_eq!(lb.profile(p.id).await.unwrap().station.text("my_grid"), Some("KN09AB"));

    // Nadpisana wartość nie zmienia się przy edycji profilu.
    let mut st = p.station.clone();
    st.set("my_grid", "JO90AA").unwrap();
    lb.edit_profile(p.id, &p.name, st, Confirm::No).await.unwrap();
    assert_eq!(lb.qso(q.id).await.unwrap().station.text("my_grid"), Some("KN09AC"));
}

#[tokio::test]
async fn nadpisanie_mocy() {
    let mut st = station(&[("station_call", "SP9XYZ")]);
    st.set("tx_pwr", 100.0).unwrap();
    let mut lb = logbook().await;
    let p = lb.create_profile("Dom", st).await.unwrap();
    lb.set_active_profile(p.id).await.unwrap();

    let mut q = qso("DL1ABC");
    q.overrides.set("tx_pwr", 10.0).unwrap();
    let low = lb.save_qso(q).await.unwrap();
    let next = save(&lb, "DL2ABC").await;
    assert_eq!(low.station.get("tx_pwr"), Some(&Value::Real(10.0)));
    assert_eq!(next.station.get("tx_pwr"), Some(&Value::Real(100.0)));
}

#[tokio::test]
async fn rozroznienie_pol_w_podgladzie_qso() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ"), ("my_grid", "KN09AB")]).await;
    let mut q = qso("DL1ABC");
    q.overrides.set("my_grid", "KN09AC").unwrap();
    let q = lb.save_qso(q).await.unwrap();
    let q = lb.qso(q.id).await.unwrap();
    assert_eq!(q.station.text("station_call"), Some("SP9XYZ"));
    assert_eq!(q.station.text("my_grid"), Some("KN09AC"));
    assert!(q.is_overridden("my_grid"));
    assert!(!q.is_overridden("station_call"));
}

// ---- Cofnięcie nadpisania (6.3) ----

#[tokio::test]
async fn powrot_do_wartosci_z_profilu() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ"), ("my_grid", "KN09AB")]).await;
    let q = save(&lb, "DL1ABC").await;
    let q = lb.set_qso_override(q.id, "my_grid", "KN09AC").await.unwrap();
    assert!(q.is_overridden("my_grid"));
    let q = lb.clear_qso_override(q.id, "my_grid").await.unwrap();
    assert_eq!(q.station.text("my_grid"), Some("KN09AB"));
    assert!(!q.is_overridden("my_grid"));
}

#[tokio::test]
async fn cofniecie_nadpisania_bez_profilu_jest_odrzucane() {
    let (mut lb, p) = z_profilem(&[("station_call", "SP9XYZ"), ("my_grid", "KN09AB")]).await;
    let q = save(&lb, "DL1ABC").await;
    lb.delete_profile(p.id, hamlog_core::DeleteMode::KeepQsos, Confirm::No).await.unwrap();
    assert!(matches!(lb.clear_qso_override(q.id, "my_grid").await, Err(Error::Validation { .. })));
    assert_eq!(lb.qso(q.id).await.unwrap().station.text("my_grid"), Some("KN09AB"));
}
