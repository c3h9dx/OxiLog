//! Scenariusze ze specyfikacji `operator-session` (reguły w rdzeniu).

mod common;
use common::*;
use oxilog_core::{Error, Log, Logbook};

async fn z_profilem(multi_op: bool) -> Logbook {
    let mut lb = Logbook::new(Log::create_in_memory().await.unwrap(), multi_op);
    let p = profile(&lb, "Domyślny", &[("station_call", "SP9XYZ")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    lb
}

// ---- Operator zapisywany w QSO (7.1) ----

#[tokio::test]
async fn qso_zapamietuje_operatora() {
    let mut lb = z_profilem(false).await;
    lb.choose_operator(Some("SP9ABC")).await.unwrap();
    assert_eq!(save(&lb, "DL1ABC").await.operator.as_deref(), Some("SP9ABC"));
}

#[tokio::test]
async fn qso_bez_operatora() {
    let lb = z_profilem(false).await;
    assert_eq!(lb.session().operator(), None);
    assert_eq!(save(&lb, "DL1ABC").await.operator, None);
}

#[tokio::test]
async fn zmiana_operatora_nie_zmienia_zapisanych_qso() {
    let mut lb = z_profilem(false).await;
    lb.choose_operator(Some("SP9ABC")).await.unwrap();
    let q = save(&lb, "DL1ABC").await;
    lb.request_operator_change();
    lb.choose_operator(Some("SP9DEF")).await.unwrap();
    assert_eq!(lb.qso(q.id).await.unwrap().operator.as_deref(), Some("SP9ABC"));
    assert_eq!(save(&lb, "DL2ABC").await.operator.as_deref(), Some("SP9DEF"));
}

#[tokio::test]
async fn zmiana_profilu_qso() {
    let mut lb = z_profilem(false).await;
    lb.choose_operator(Some("SP9ABC")).await.unwrap();
    let sota = profile(&lb, "SOTA SP/BZ-001", &[("station_call", "SP9XYZ/P")]).await;
    lb.set_active_profile(sota.id).await.unwrap();
    assert_eq!(lb.session().operator(), Some("SP9ABC"));
}

// ---- Start sesji i „brak operatora” (7.2) ----

#[tokio::test]
async fn start_z_wlaczonym_multi_op() {
    let mut lb = z_profilem(true).await;
    assert!(lb.session().operator_pending());
    assert!(matches!(lb.save_qso(qso("DL1ABC")).await, Err(Error::OperatorNotChosen)));
    lb.choose_operator(Some("SP9ABC")).await.unwrap();
    assert_eq!(save(&lb, "DL1ABC").await.operator.as_deref(), Some("SP9ABC"));
}

#[tokio::test]
async fn start_z_wylaczonym_multi_op() {
    let lb = z_profilem(false).await;
    assert!(!lb.session().operator_pending());
    assert_eq!(lb.session().operator(), None);
    save(&lb, "DL1ABC").await;
}

#[tokio::test]
async fn powrot_do_pustego_operatora() {
    let mut lb = z_profilem(false).await;
    lb.choose_operator(Some("SP9ABC")).await.unwrap();
    lb.request_operator_change();
    assert!(lb.session().allows_no_operator());
    lb.choose_operator(None).await.unwrap();
    assert_eq!(lb.session().operator(), None);
}

#[tokio::test]
async fn multi_op_wymaga_operatora() {
    let mut lb = z_profilem(true).await;
    assert!(!lb.session().allows_no_operator());
    assert!(matches!(lb.choose_operator(None).await, Err(Error::OperatorRequired)));
    assert!(lb.session().operator_pending(), "odrzucony wybór nie zamyka okna");
}

#[tokio::test]
async fn proba_anulowania_blokuje_zapis_do_wyboru() {
    let mut lb = z_profilem(false).await;
    lb.choose_operator(Some("SP9ABC")).await.unwrap();
    lb.request_operator_change();
    // Okno otwarte: nie ma sposobu, by je zamknąć inaczej niż wyborem.
    assert!(matches!(lb.save_qso(qso("DL1ABC")).await, Err(Error::OperatorNotChosen)));
    // Świadomy wybór tego samego operatora.
    lb.choose_operator(Some("SP9ABC")).await.unwrap();
    assert!(!lb.session().operator_pending());
    assert_eq!(lb.session().operator(), Some("SP9ABC"));
    save(&lb, "DL1ABC").await;
}

#[tokio::test]
async fn ustawienie_multi_op_dotyczy_kopii_programu() {
    let tmp = TempLog::new();
    let log = Log::create_sqlite(&tmp.0).await.unwrap();
    let mut first = Logbook::new(log, false);
    let second = Logbook::new(Log::open_sqlite(&tmp.0).await.unwrap(), false);
    first.set_multi_op(true);
    assert!(first.session().multi_op());
    assert!(!second.session().multi_op(), "opcja nie jest zapisywana w logu");
    first.close().await;
    second.close().await;
}

// ---- Znani operatorzy (7.3) ----

#[tokio::test]
async fn nowy_operator() {
    let mut lb = z_profilem(false).await;
    lb.choose_operator(Some("SP9ABC")).await.unwrap();
    assert_eq!(lb.known_operators().await.unwrap(), ["SP9ABC"]);
    lb.request_operator_change();
    lb.choose_operator(Some("sp9ghi")).await.unwrap();
    assert_eq!(lb.session().operator(), Some("SP9GHI"));
    assert_eq!(lb.known_operators().await.unwrap(), ["SP9ABC", "SP9GHI"]);
    // Ponowny wybór znanego operatora nie tworzy duplikatu.
    lb.choose_operator(Some("SP9ABC")).await.unwrap();
    assert_eq!(lb.known_operators().await.unwrap().len(), 2);
}
