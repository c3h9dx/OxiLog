//! Scenariusze ze specyfikacji `log-storage`.

mod common;
use common::*;
use oxilog_core::{Backend, Error, Log, Logbook};

// ---- Tworzenie logu (4.1) ----

#[tokio::test]
async fn utworzenie_logu_sqlite() {
    let tmp = TempLog::new();
    let log = Log::create_sqlite(&tmp.0).await.unwrap();
    assert!(tmp.0.is_file());
    assert_eq!(log.info().backend, Backend::Sqlite);
    let lb = Logbook::new(log, false);
    assert!(lb.profiles().await.unwrap().is_empty());
    assert!(lb.qsos().await.unwrap().is_empty());
    lb.close().await;
}

#[tokio::test]
async fn istniejacy_plik_nie_jest_nadpisywany() {
    let tmp = TempLog::new();
    std::fs::write(&tmp.0, b"cos").unwrap();
    assert!(matches!(Log::create_sqlite(&tmp.0).await, Err(Error::LogExists(_))));
    assert_eq!(std::fs::read(&tmp.0).unwrap(), b"cos");
}

#[tokio::test]
async fn brak_zmiany_backendu() {
    // API nie ma operacji zmiany backendu (LogInfo jest tylko do odczytu),
    // a baza odrzuca zmianę zapisanego backendu.
    let tmp = TempLog::new();
    let log = Log::create_sqlite(&tmp.0).await.unwrap();
    log.close().await;
    let pool = oxilog_core::db::connect_sqlite_file(&tmp.0, false).await.unwrap();
    assert!(sqlx::query("UPDATE log_meta SET backend = 'postgres'").execute(&pool).await.is_err());
    pool.close().await;
    assert_eq!(Log::open_sqlite(&tmp.0).await.unwrap().info().backend, Backend::Sqlite);
}

// ---- Otwieranie logu (4.2) ----

#[tokio::test]
async fn ponowne_otwarcie_logu() {
    let tmp = TempLog::new();
    let mut lb = Logbook::new(Log::create_sqlite(&tmp.0).await.unwrap(), false);
    let info = lb.info().clone();
    let p = profile(&lb, "SOTA", &[("station_call", "SP9XYZ/P"), ("my_sota_ref", "SP/BZ-001")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    lb.choose_operator(Some("SP9ABC")).await.unwrap();
    let mut q = qso("DL1ABC");
    q.overrides.set("my_grid", "KN09AC").unwrap();
    save_imported(&lb, q).await;
    save(&lb, "DL2ABC").await;
    let profiles = lb.profiles().await.unwrap();
    let qsos = lb.qsos().await.unwrap();
    let ops = lb.known_operators().await.unwrap();
    lb.close().await;

    let lb = Logbook::new(Log::open_sqlite(&tmp.0).await.unwrap(), false);
    assert_eq!(lb.info(), &info);
    assert_eq!(lb.profiles().await.unwrap(), profiles);
    assert_eq!(lb.qsos().await.unwrap(), qsos);
    assert_eq!(lb.known_operators().await.unwrap(), ops);
    lb.close().await;
}

#[tokio::test]
async fn otwarcie_pliku_ktory_nie_jest_logiem() {
    let tmp = TempLog::new();
    assert!(matches!(Log::open_sqlite(&tmp.0).await, Err(Error::LogNotFound(_))));
    std::fs::write(&tmp.0, b"").unwrap();
    assert!(matches!(Log::open_sqlite(&tmp.0).await, Err(Error::NotALog)));
}

// ---- Identyfikatory (4.3) ----

#[tokio::test]
async fn identyfikatory_nie_koliduja_miedzy_logami() {
    let mut ids = std::collections::HashSet::new();
    for _ in 0..2 {
        let mut lb = logbook().await;
        let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ")]).await;
        lb.set_active_profile(p.id).await.unwrap();
        let q = save(&lb, "DL1ABC").await;
        assert!(ids.insert(p.id) && ids.insert(q.id));
        assert_eq!(q.id.get_version_num(), 7, "UUID v7");
    }
}

#[tokio::test]
async fn identyfikator_nie_zmienia_sie_przy_edycji() {
    let mut lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ"), ("my_grid", "KN09AB")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    let q = save_imported(&lb, oxilog_core::NewQso { overrides: station(&[("my_grid", "KN09AC")]), ..qso("DL1ABC") }).await;
    let edited = lb.edit_qso(q.id, oxilog_core::QsoEdit { tx_pwr: Some(5.0), ..q.to_edit() }).await.unwrap();
    assert_eq!(edited.id, q.id);
    let st = station(&[("station_call", "SP9XYZ"), ("my_grid", "KN09AD")]);
    lb.edit_profile(p.id, "Dom 2", st, oxilog_core::Confirm::No).await.unwrap();
    assert_eq!(lb.profile(p.id).await.unwrap().id, p.id);
    assert_eq!(lb.qsos().await.unwrap()[0].id, q.id);
}
