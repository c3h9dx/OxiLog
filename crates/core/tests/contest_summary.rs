//! Podsumowanie zawodów z efektywnych danych QSO (add-contest-score-window, 2.1).

mod common;
use common::*;
use oxilog_core::NewQso;
use oxilog_core::contest::{Catalog, ContestState, Definition, Summary};
use oxilog_core::dxcc::CtyList;
use oxilog_core::model::{DxccFields, QsoEdit};

fn sp_dx() -> Definition {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests");
    Catalog::read(&path).definitions.remove("sp-dx").unwrap()
}

fn cty() -> CtyList {
    CtyList::parse(include_str!("../testdata/cty.csv")).unwrap()
}

/// QSO na 20 m CW z krajem ze znaku i odebraną wymianą.
fn contact(cty: &CtyList, call: &str, exchange: Option<&str>) -> NewQso {
    NewQso {
        band: Some("20M".into()),
        srx_string: exchange.map(str::to_owned),
        dxcc: cty.lookup(call).map(|info| DxccFields::from_info(&info)).unwrap_or_default(),
        ..qso(call)
    }
}

async fn summary(lb: &oxilog_core::Logbook, profile: uuid::Uuid, def: &Definition, cty: &CtyList) -> Summary {
    let rows = lb.contest_qsos(profile).await.unwrap();
    ContestState::from_qsos(def, None, Some(cty), &rows).summary
}

#[tokio::test]
async fn profil_identyfikator_nadpisania_kolejnosc_i_braki() {
    let (cty, def) = (cty(), sp_dx());
    let mut lb = logbook().await;
    let sp = profile(&lb, "SP DX", &[("station_call", "SP3ABC"), ("contest_id", "sp-dx")]).await;
    let other = profile(&lb, "Inny", &[("station_call", "SP3ABC"), ("contest_id", "SP-DX")]).await;

    lb.set_active_profile(other.id).await.unwrap();
    lb.save_qso(contact(&cty, "ZS1ABC", None)).await.unwrap();

    lb.set_active_profile(sp.id).await.unwrap();
    // Dziedziczona stacja SP: Europa 1 punkt, DX 3 punkty, mnożnik DXCC na paśmie.
    lb.save_qso(contact(&cty, "DL1ABC", None)).await.unwrap();
    lb.save_qso(contact(&cty, "JA1ABC", None)).await.unwrap();
    // Duplikat bez danych kraju: o zaliczeniu decyduje kolejność czasu.
    let late = lb.save_qso(NewQso { band: Some("20M".into()), ..qso("DL1ABC") }).await.unwrap();
    // Nadpisany identyfikator innych zawodów.
    let mut cq = contact(&cty, "VK2ABC", None);
    cq.overrides.set("contest_id", "CQ-WW-CW").unwrap();
    lb.save_qso(cq).await.unwrap();
    // Nadpisana stacja: praca spoza Polski, więc QSO z SP za 3 punkty i mnożnik województwa.
    let mut abroad = contact(&cty, "SP5XYZ", Some("K"));
    abroad.overrides.set("station_call", "DL/SP3ABC").unwrap();
    abroad.overrides.set("my_dxcc", 230).unwrap();
    lb.save_qso(abroad).await.unwrap();

    let s = summary(&lb, sp.id, &def, &cty).await;
    assert_eq!((s.qsos, s.dupes, s.rejected, s.unscored), (3, 1, 0, 0));
    assert_eq!((s.points, s.score()), (Some(7), Some(21)));
    let values: Vec<_> = s.multipliers.iter().map(|m| m.value.as_str()).collect();
    assert_eq!(values, ["230", "339", "K"]);

    // Ten sam duplikat przesunięty przed pierwsze QSO: teraz on jest zaliczony, a bez
    // kontynentu korespondenta jego punktów nie da się ustalić.
    let q = lb.qso(late.id).await.unwrap();
    lb.edit_qso(late.id, QsoEdit { qso_time: "2000-01-01T00:00:00Z".into(), ..q.to_edit() })
        .await
        .unwrap();
    let s = summary(&lb, sp.id, &def, &cty).await;
    assert_eq!((s.qsos, s.dupes, s.unscored), (3, 1, 1));
    assert_eq!(s.points, Some(6));
    assert!(s.incomplete());
    assert_eq!(s.multiplier_count(), 2);

    // Drugi profil ma własne podsumowanie.
    let s = summary(&lb, other.id, &def, &cty).await;
    assert_eq!((s.qsos, s.points), (1, Some(3)));
}

#[tokio::test]
async fn numer_nadany_z_calej_sesji() {
    let (cty, def) = (cty(), sp_dx());
    let mut lb = logbook().await;
    let p = profile(&lb, "SP DX", &[("station_call", "DL1ABC"), ("contest_id", "SP-DX")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    let mut first = contact(&cty, "SP3ABC", Some("P"));
    first.stx = Some(7);
    first.overrides.set("contest_id", "TEST").unwrap();
    lb.save_qso(first).await.unwrap();
    let rows = lb.contest_qsos(p.id).await.unwrap();
    let state = ContestState::from_qsos(&def, None, Some(&cty), &rows);
    assert_eq!(state.summary.qsos, 0);
    assert_eq!(state.next_serial(), Some(8));
}
