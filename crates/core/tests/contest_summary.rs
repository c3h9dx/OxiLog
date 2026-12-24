//! Podsumowanie zawodów z efektywnych danych QSO (add-contest-score-window, 2.1).

mod common;
use common::*;
use oxilog_core::NewQso;
use oxilog_core::contest::{Catalog, ContestState, Definition, Summary};
use oxilog_core::dxcc::CtyList;
use oxilog_core::model::{DxccFields, QsoEdit};

fn sp_dx() -> Definition {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests");
    Catalog::read(&path).definitions.remove("spdxcontest").unwrap()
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

/// Rekord ADIF łączności na 20 m CW z krajem ze znaku i dodatkowymi polami `extra`.
fn adif_contact(cty: &CtyList, call: &str, time: &str, extra: &[(&str, &str)]) -> String {
    let info = cty.lookup(call).unwrap();
    let mut fields = vec![
        ("CALL", call.to_owned()),
        ("QSO_DATE", "20240501".to_owned()),
        ("TIME_ON", time.to_owned()),
        ("BAND", "20m".to_owned()),
        ("MODE", "CW".to_owned()),
        ("DXCC", info.dxcc.to_string()),
        ("CONT", info.cont.clone()),
        ("CQZ", info.cqz.to_string()),
    ];
    fields.extend(extra.iter().map(|(k, v)| (*k, (*v).to_owned())));
    let mut out: String = fields.iter().map(|(k, v)| format!("<{k}:{}>{v}", v.len())).collect();
    out.push_str("<EOR>\n");
    out
}

/// Import rekordów do wskazanego profilu: różne dane stacji zostają wyjątkami w QSO.
async fn import_to(lb: &oxilog_core::Logbook, profile: uuid::Uuid, text: &str) {
    let adif = oxilog_core::adif::parse(text.as_bytes()).unwrap();
    let r = lb.import_adif(&adif, oxilog_core::ImportProfile::Profile(profile), None).await.unwrap();
    assert_eq!(r.imported, adif.records.len() as u64);
}

async fn summary(lb: &oxilog_core::Logbook, profile: uuid::Uuid, def: &Definition, cty: &CtyList) -> Summary {
    let rows = lb.contest_qsos(profile).await.unwrap();
    ContestState::from_qsos(def, None, Some(cty), &rows).summary
}

#[tokio::test]
async fn profil_identyfikator_nadpisania_kolejnosc_i_braki() {
    let (cty, def) = (cty(), sp_dx());
    let mut lb = logbook().await;
    let sp = profile(&lb, "SP DX", &[("station_call", "SP3ABC"), ("contest_id", "spdxcontest")]).await;
    let other = profile(&lb, "Inny", &[("station_call", "SP3ABC"), ("contest_id", "SPDXContest")]).await;

    lb.set_active_profile(other.id).await.unwrap();
    lb.save_qso(contact(&cty, "ZS1ABC", None)).await.unwrap();

    lb.set_active_profile(sp.id).await.unwrap();
    // Dziedziczona stacja SP: Europa 1 punkt, DX 3 punkty, mnożnik DXCC na paśmie.
    lb.save_qso(contact(&cty, "DL1ABC", None)).await.unwrap();
    lb.save_qso(contact(&cty, "JA1ABC", None)).await.unwrap();
    // Duplikat bez danych kraju: o zaliczeniu decyduje kolejność czasu.
    let late = lb.save_qso(NewQso { band: Some("20M".into()), ..qso("DL1ABC") }).await.unwrap();
    // Wyjątki z importu do profilu: identyfikator innych zawodów oraz praca spoza Polski,
    // więc QSO z SP za 3 punkty i mnożnik województwa.
    let cq = adif_contact(&cty, "VK2ABC", "1000", &[("CONTEST_ID", "CQ-WW-CW")]);
    let abroad = adif_contact(&cty, "SP5XYZ", "1001", &[("SRX_STRING", "K"), ("STATION_CALLSIGN", "DL/SP3ABC"), ("MY_DXCC", "230")]);
    import_to(&lb, sp.id, &(cq + &abroad)).await;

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
    let p = profile(&lb, "SP DX", &[("station_call", "DL1ABC"), ("contest_id", "SPDXContest")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    import_to(&lb, p.id, &adif_contact(&cty, "SP3ABC", "1000", &[("SRX_STRING", "P"), ("STX", "7"), ("CONTEST_ID", "TEST")])).await;
    let rows = lb.contest_qsos(p.id).await.unwrap();
    let state = ContestState::from_qsos(&def, None, Some(&cty), &rows);
    assert_eq!(state.summary.qsos, 0);
    assert_eq!(state.next_serial(), Some(8));

    // Samo zero w numerze nadanym: numeracja nadal zaczyna się od 1 (constrain-adif-columns D5).
    let zero = profile(&lb, "Zero", &[("station_call", "DL1ABC"), ("contest_id", "SPDXContest")]).await;
    import_to(&lb, zero.id, &adif_contact(&cty, "SP3ABC", "1100", &[("SRX_STRING", "P"), ("STX", "0")])).await;
    let rows = lb.contest_qsos(zero.id).await.unwrap();
    assert_eq!(rows[0].serial, Some(0));
    assert_eq!(ContestState::from_qsos(&def, None, Some(&cty), &rows).next_serial(), Some(1));
}

/// accept-dxcc-zero, „Korespondent z DXCC 0 w zawodach”: QSO bez mnożnika kraju, także „spoza
/// Polski”, z mnożnikiem strefy; `SameCountry` nie łączy dwóch stacji z zerem.
#[tokio::test]
async fn dxcc_zero_to_nie_kraj() {
    use oxilog_core::contest::{MultKind, Multiplier, Scope, When};
    use oxilog_core::contest::{Cond, PointRule};
    let (cty, mut def) = (cty(), sp_dx());
    let mult = |other, kind| Multiplier { when: When::Any, other, kind, except: Vec::new(), per: Scope::Once };
    def.opponents.clear();
    // Wymiana niezależna od kraju: inaczej QSO bez kraju odpada przed oceną mnożników.
    def.exchange.truncate(1);
    def.exchange[0].when = When::Any;
    def.multipliers = vec![mult(When::Any, MultKind::Dxcc), mult(When::NotDxcc(vec![269]), MultKind::Dxcc), mult(When::Any, MultKind::CqZone)];
    def.scoring = vec![PointRule { when: vec![Cond::SameCountry], points: 5 }, PointRule { when: Vec::new(), points: 1 }];
    let mut lb = logbook().await;
    let station = oxilog_core::StationValues::new()
        .with("station_call", "SP3ABC/MM").unwrap()
        .with("contest_id", "SPDXContest").unwrap()
        .with("my_dxcc", 0_i64).unwrap();
    let p = lb.create_profile("Test", station).await.unwrap();
    lb.set_active_profile(p.id).await.unwrap();
    let dxcc = DxccFields { dxcc: Some(0), cqz: Some(14), ..Default::default() };
    lb.save_qso(NewQso { dxcc, ..contact(&cty, "SP9ABC/MM", Some("B")) }).await.unwrap();
    let s = summary(&lb, p.id, &def, &cty).await;
    assert_eq!((s.qsos, s.points), (1, Some(0)), "SameCountry nierozstrzygnięte");
    let mults: Vec<_> = s.multipliers.iter().map(|m| (m.kind.clone(), m.value.as_str())).collect();
    assert_eq!(mults, [(MultKind::CqZone, "14")]);
}
