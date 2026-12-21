//! Scenariusze ze specyfikacji `qso-profiles`.

mod common;
use common::*;
use oxilog_core::{Confirm, DeleteMode, Error, Invalid, Value};

// ---- Pola Profilu QSO (5.1) ----

#[tokio::test]
async fn utworzenie_profilu_qso_aktywacji() {
    let lb = logbook().await;
    let mut st = station(&[("station_call", "SP9XYZ/P"), ("my_grid", "KN09ab"), ("my_sota_ref", "SP/BZ-001")]);
    st.set("tx_pwr", 5.0).unwrap();
    let p = lb.create_profile("SOTA SP/BZ-001", st).await.unwrap();

    let list = lb.profiles().await.unwrap();
    assert_eq!(list.len(), 1);
    let saved = &list[0];
    assert_eq!(saved, &p);
    assert_eq!(saved.name, "SOTA SP/BZ-001");
    assert_eq!(saved.station.text("station_call"), Some("SP9XYZ/P"));
    assert_eq!(saved.station.text("my_grid"), Some("KN09AB"));
    assert_eq!(saved.station.text("my_sota_ref"), Some("SP/BZ-001"));
    assert_eq!(saved.station.get("tx_pwr"), Some(&Value::Real(5.0)));
}

#[tokio::test]
async fn profil_qso_nie_zawiera_operatora() {
    let mut lb = logbook().await;
    lb.choose_operator(Some("SP9ABC")).await.unwrap();
    let p = profile(&lb, "Domyślny", &[("station_call", "SP9XYZ")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    assert!(oxilog_core::station_fields::by_column("operator").is_none(), "profil nie ma pola operatora");
    assert_eq!(lb.session().operator(), Some("SP9ABC"));
}

#[tokio::test]
async fn brak_znaku_stacji() {
    let lb = logbook().await;
    let err = lb.create_profile("Bez znaku", station(&[("my_grid", "KN09AB")])).await.unwrap_err();
    assert!(matches!(err, Error::Validation { field: "station_call", kind: Invalid::Required }), "{err:?}");
    assert!(lb.profiles().await.unwrap().is_empty());
}

// ---- Edycja (5.2) ----

/// Profil z lokatorem KN09AB i 30 QSO, z których 2 mają nadpisany lokator.
async fn profil_z_30_qso(lb: &mut oxilog_core::Logbook) -> oxilog_core::QsoProfile {
    let p = profile(lb, "Aktywacja", &[("station_call", "SP9XYZ/P"), ("my_grid", "KN09AB")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    for i in 0..30 {
        let mut q = qso(&format!("DL{i}ABC"));
        if i < 2 {
            q.overrides.set("my_grid", "JO90AA").unwrap();
            save_imported(lb, q).await;
        } else {
            lb.save_qso(q).await.unwrap();
        }
    }
    p
}

#[tokio::test]
async fn poprawka_lokatora_po_aktywacji() {
    let mut lb = logbook().await;
    let p = profil_z_30_qso(&mut lb).await;
    let mut st = p.station.clone();
    st.set("my_grid", "KN09ac").unwrap();

    let err = lb.edit_profile(p.id, &p.name, st.clone(), Confirm::No).await.unwrap_err();
    assert!(matches!(err, Error::NeedsConfirmation { affected: 28 }), "{err:?}");
    assert_eq!(lb.edit_profile(p.id, &p.name, st, Confirm::Yes { affected: 28 }).await.unwrap().affected, 28);

    let grids: Vec<_> = lb.qsos().await.unwrap().into_iter().map(|q| q.station.text("my_grid").unwrap().to_owned()).collect();
    assert_eq!(grids.iter().filter(|g| *g == "KN09AC").count(), 28);
    assert_eq!(grids.iter().filter(|g| *g == "JO90AA").count(), 2);
}

#[tokio::test]
async fn rezygnacja_po_ostrzezeniu() {
    let mut lb = logbook().await;
    let p = profil_z_30_qso(&mut lb).await;
    let before = lb.qsos().await.unwrap();
    let mut st = p.station.clone();
    st.set("my_grid", "KN09ac").unwrap();

    assert!(matches!(
        lb.edit_profile(p.id, &p.name, st, Confirm::No).await,
        Err(Error::NeedsConfirmation { affected: 28 })
    ));
    // Użytkownik nie potwierdza: nie ma drugiego wywołania.
    assert_eq!(lb.profile(p.id).await.unwrap(), p);
    assert_eq!(lb.qsos().await.unwrap(), before);
}

#[tokio::test]
async fn potwierdzenie_nieaktualnej_liczby_qso_jest_odrzucane() {
    let mut lb = logbook().await;
    let p = profil_z_30_qso(&mut lb).await;
    let mut st = p.station.clone();
    st.set("my_grid", "KN09ac").unwrap();
    let err = lb.edit_profile(p.id, &p.name, st, Confirm::Yes { affected: 27 }).await.unwrap_err();
    assert!(matches!(err, Error::NeedsConfirmation { affected: 28 }));
}

#[tokio::test]
async fn edycja_bez_powiazanych_qso_nie_wymaga_potwierdzenia() {
    let lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ")]).await;
    let st = station(&[("station_call", "SP9XYZ"), ("my_grid", "KN09AB")]);
    assert_eq!(lb.edit_profile(p.id, "Dom", st, Confirm::No).await.unwrap().affected, 0);
    assert_eq!(lb.profile(p.id).await.unwrap().station.text("my_grid"), Some("KN09AB"));
}

// ---- Przywracanie danych z profilu (5.3) ----

#[tokio::test]
async fn usuniecie_nadpisan() {
    let mut lb = logbook().await;
    let p = profile(&lb, "SOTA", &[("station_call", "SP9XYZ/P"), ("my_sota_ref", "SP/BZ-001")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    let mut q = qso("DL1ABC");
    q.overrides.set("my_sota_ref", "SP/BZ-002").unwrap();
    let q = save_imported(&lb, q).await;
    save(&lb, "DL2ABC").await;

    assert!(matches!(
        lb.restore_profile_data(p.id, Confirm::No).await,
        Err(Error::NeedsConfirmation { affected: 1 })
    ));
    assert_eq!(lb.restore_profile_data(p.id, Confirm::Yes { affected: 1 }).await.unwrap(), 1);
    let q = lb.qso(q.id).await.unwrap();
    assert_eq!(q.station.text("my_sota_ref"), Some("SP/BZ-001"));
    assert!(!q.is_overridden("my_sota_ref"));
}

// ---- Blokada (5.4) ----

#[tokio::test]
async fn proba_edycji_zablokowanego_profilu() {
    let mut lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ"), ("my_grid", "KN09AB")]).await;
    lb.set_profile_locked(p.id, true).await.unwrap();
    let st = station(&[("station_call", "SP9XYZ"), ("my_grid", "KN09AC")]);

    let err = lb.edit_profile(p.id, "Dom", st, Confirm::Yes { affected: 0 }).await.unwrap_err();
    assert!(matches!(err, Error::ProfileLocked), "{err:?}");
    assert!(matches!(lb.restore_profile_data(p.id, Confirm::No).await, Err(Error::ProfileLocked)));
    assert!(matches!(lb.delete_profile(p.id, DeleteMode::KeepQsos, Confirm::No).await, Err(Error::ProfileLocked)));
    assert!(matches!(lb.delete_profile(p.id, DeleteMode::WithQsos, Confirm::No).await, Err(Error::ProfileLocked)));
    assert_eq!(lb.profile(p.id).await.unwrap().station.text("my_grid"), Some("KN09AB"));
}

#[tokio::test]
async fn zdjecie_blokady() {
    let lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ"), ("my_grid", "KN09AB")]).await;
    lb.set_profile_locked(p.id, true).await.unwrap();
    lb.set_profile_locked(p.id, false).await.unwrap();
    let st = station(&[("station_call", "SP9XYZ"), ("my_grid", "KN09AC")]);
    lb.edit_profile(p.id, "Dom", st, Confirm::No).await.unwrap();
    assert_eq!(lb.profile(p.id).await.unwrap().station.text("my_grid"), Some("KN09AC"));
}

#[tokio::test]
async fn logowanie_na_zablokowanym_profilu() {
    let mut lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    lb.set_profile_locked(p.id, true).await.unwrap();
    let q = save(&lb, "DL1ABC").await;
    assert_eq!(q.profile_id, Some(p.id));
}

// ---- Usuwanie (5.5) ----

#[tokio::test]
async fn usuniecie_profilu_testowego() {
    let mut lb = logbook().await;
    let keep = profile(&lb, "Dom", &[("station_call", "SP9XYZ")]).await;
    lb.set_active_profile(keep.id).await.unwrap();
    let other = save(&lb, "OK1ABC").await;
    let p = profile(&lb, "Test", &[("station_call", "SP9XYZ")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    for i in 0..5 {
        save(&lb, &format!("DL{i}ABC")).await;
    }

    assert!(matches!(
        lb.delete_profile(p.id, DeleteMode::WithQsos, Confirm::No).await,
        Err(Error::NeedsConfirmation { affected: 5 })
    ));
    assert_eq!(lb.delete_profile(p.id, DeleteMode::WithQsos, Confirm::Yes { affected: 5 }).await.unwrap(), 5);
    assert!(matches!(lb.profile(p.id).await, Err(Error::ProfileNotFound)));
    let left = lb.qsos().await.unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].id, other.id);
}

#[tokio::test]
async fn qso_zachowuja_dane_usunietego_profilu() {
    let mut lb = logbook().await;
    let p = profile(&lb, "Aktywacja", &[("station_call", "SP9XYZ/P"), ("my_grid", "KN09AB")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    let mut q = qso("DL1ABC");
    q.overrides.set("my_grid", "KN09AC").unwrap();
    let q = save_imported(&lb, q).await;

    assert_eq!(lb.delete_profile(p.id, DeleteMode::KeepQsos, Confirm::No).await.unwrap(), 1);
    let q = lb.qso(q.id).await.unwrap();
    assert_eq!(q.station.text("station_call"), Some("SP9XYZ/P"));
    assert_eq!(q.station.text("my_grid"), Some("KN09AC"));
    assert_eq!(q.profile_id, None);
    assert!(matches!(lb.profile(p.id).await, Err(Error::ProfileNotFound)));
}

// ---- Aktywny profil (5.6) ----

#[tokio::test]
async fn przelaczenie_na_profil_aktywacji_i_z_powrotem() {
    let mut lb = logbook().await;
    let dom = profile(&lb, "Domyślny", &[("station_call", "SP9XYZ")]).await;
    let sota = profile(&lb, "SOTA SP/BZ-001", &[("station_call", "SP9XYZ/P")]).await;
    lb.set_active_profile(dom.id).await.unwrap();
    lb.set_active_profile(sota.id).await.unwrap();
    let first = save(&lb, "DL1ABC").await;
    lb.set_active_profile(dom.id).await.unwrap();
    let second = save(&lb, "DL2ABC").await;
    assert_eq!(first.profile_id, Some(sota.id));
    assert_eq!(second.profile_id, Some(dom.id));
}

#[tokio::test]
async fn profil_nie_moze_byc_aktywny_po_usunieciu() {
    for mode in [DeleteMode::WithQsos, DeleteMode::KeepQsos] {
        let mut lb = logbook().await;
        let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ")]).await;
        lb.set_active_profile(p.id).await.unwrap();
        lb.delete_profile(p.id, mode, Confirm::No).await.unwrap();
        assert_eq!(lb.session().active_profile(), None);
        assert!(matches!(lb.save_qso(qso("DL1ABC")).await, Err(Error::NoActiveProfile)));
        let other = profile(&lb, "Inny", &[("station_call", "SP9XYZ")]).await;
        lb.set_active_profile(other.id).await.unwrap();
        save(&lb, "DL1ABC").await;
    }
}
