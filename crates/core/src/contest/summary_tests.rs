//! Punktacja dostarczonych definicji na przykładowych logach (add-contest-score-window, 1.2).

use super::tests::{build, repo};
use super::*;
use crate::dxcc::CtyList;

fn cty() -> CtyList {
    CtyList::parse(include_str!("../../testdata/cty.csv")).unwrap()
}

fn station(call: &str) -> StationSide {
    StationSide { call: Some(call.into()), ..StationSide::default() }
}

/// QSO jak zapisane w trybie Contest: kraj ze znaku, strefa z odebranej wymiany.
fn log(cty: &CtyList, me: &StationSide, call: &str, band: &str, mode: &str, exchange: Option<&str>) -> ContestQso {
    let info = cty.lookup(call);
    ContestQso {
        call: call.into(),
        band: Some(band.into()),
        mode: mode.into(),
        dxcc: info.as_ref().map(|i| i.dxcc),
        cont: info.as_ref().map(|i| i.cont.clone()),
        cqz: info.as_ref().map(|i| i.cqz),
        ituz: info.as_ref().map(|i| i.ituz),
        exchange: exchange.map(str::to_owned),
        station: me.clone(),
        ..ContestQso::default()
    }
}

fn definition(id: &str) -> Definition {
    Catalog::read(&repo()).definitions.remove(id).unwrap()
}

fn mults(summary: &Summary) -> Vec<String> {
    summary
        .multipliers
        .iter()
        .map(|m| format!("{}/{}", m.value, m.band.as_deref().unwrap_or("-")))
        .collect()
}

#[test]
fn wszystkie_definicje_maja_punktacje() {
    let catalog = Catalog::read(&repo());
    assert_eq!(catalog.definitions.len(), 8);
    for (id, def) in &catalog.definitions {
        assert!(def.has_scoring(), "{id}");
    }
}

#[test]
fn cq_ww_przypadki_geograficzne() {
    let cty = cty();
    let def = definition("cq-ww-cw");
    let me = station("SP3ABC");
    let mut rows: Vec<_> = [
        ("DL1ABC", "20M", "14"),
        ("JA1ABC", "20M", "25"),
        ("SP5XYZ", "20M", "15"),
        ("IT9ABC", "20M", "15"),
        ("DL1ABC", "20M", "14"),
        ("DL1ABC", "40M", "14"),
        ("K1ABC/MM", "20M", "8"),
    ]
    .iter()
    .map(|(call, band, zone)| {
        let mut qso = log(&cty, &me, call, band, "CW", Some(zone));
        qso.cqz = zone.parse().ok();
        qso
    })
    .collect();
    let s = build(&def, None, Some(&cty), &rows).summary;
    // DL 1, JA 3, SP 0 (mnożnik bez punktów), IT9 1 (osobny kraj WAE), duplikat, DL 40 m 1;
    // stacja morska: tylko mnożnik strefy, punkty nierozstrzygnięte.
    assert_eq!((s.qsos, s.dupes, s.unscored), (6, 1, 1));
    assert_eq!(s.points, Some(6));
    assert_eq!(
        mults(&s),
        ["DL/40M", "DL/20M", "IT9/20M", "JA/20M", "SP/20M", "14/40M", "8/20M", "14/20M", "15/20M", "25/20M"]
    );
    assert_eq!(s.score(), Some(60));
    let band20 = &s.bands[s.bands.iter().position(|b| b.band == "20M").unwrap()];
    assert_eq!((band20.qsos, band20.points, band20.multipliers), (5, 5, 8));
    assert_eq!(s.bands.iter().map(|b| b.band.as_str()).collect::<Vec<_>>(), ["40M", "20M"]);

    // Wyjątek północnoamerykański.
    let me = station("W1AW");
    rows = ["XE1ABC", "VE3ABC", "W2XYZ", "DL1ABC", "LU1ABC"]
        .iter()
        .map(|call| log(&cty, &me, call, "20M", "CW", Some("5")))
        .collect();
    let s = build(&def, None, Some(&cty), &rows).summary;
    assert_eq!(s.points, Some(2 + 2 + 3 + 3));
    assert_eq!(s.unscored, 0);
}

#[test]
fn arrl_dx_obie_strony() {
    let cty = cty();
    let def = definition("arrl-dx-cw");
    let w = station("W1AW");
    let rows = [
        log(&cty, &w, "DL1ABC", "20M", "CW", Some("100")),
        log(&cty, &w, "JA1ABC", "20M", "CW", Some("KW")),
        log(&cty, &w, "DL2XYZ", "20M", "CW", Some("100")),
        log(&cty, &w, "DL1ABC", "20M", "CW", Some("100")),
        log(&cty, &w, "VE3ABC", "20M", "CW", Some("ON")),
    ];
    let s = build(&def, None, Some(&cty), &rows).summary;
    assert_eq!((s.qsos, s.dupes, s.rejected), (3, 1, 1));
    assert_eq!((s.points, s.multiplier_count(), s.score()), (Some(9), 2, Some(18)));
    assert_eq!(mults(&s), ["230/20M", "339/20M"]);

    let sp = station("SP3ABC");
    let rows = [
        log(&cty, &sp, "W1AW", "20M", "CW", Some("CT")),
        log(&cty, &sp, "K2ABC", "20M", "CW", Some("NY")),
        log(&cty, &sp, "W1XYZ", "40M", "CW", Some("CT")),
        log(&cty, &sp, "DL1ABC", "20M", "CW", Some("100")),
        log(&cty, &sp, "W1XYZ", "40M", "CW", Some("XX")),
    ];
    let s = build(&def, None, Some(&cty), &rows).summary;
    // DL to łączność DX–DX, a błędna wymiana odrzuca QSO przed sprawdzeniem duplikatu.
    assert_eq!((s.qsos, s.rejected), (3, 2));
    assert_eq!((s.points, s.score()), (Some(9), Some(27)));
    assert_eq!(mults(&s), ["CT/40M", "CT/20M", "NY/20M"]);
}

#[test]
fn sp_dx_obie_strony() {
    let cty = cty();
    let def = definition("spdxcontest");
    let sp = station("SP3ABC");
    let rows = [
        log(&cty, &sp, "DL1ABC", "20M", "CW", None),
        log(&cty, &sp, "JA1ABC", "20M", "CW", None),
        log(&cty, &sp, "DL1ABC", "20M", "SSB", None),
        log(&cty, &sp, "DL1ABC", "40M", "CW", None),
        log(&cty, &sp, "SP5XYZ", "20M", "CW", Some("K")),
    ];
    let s = build(&def, None, Some(&cty), &rows).summary;
    // Europa 1, DX 3; mnożnik na paśmie niezależnie od emisji.
    assert_eq!((s.qsos, s.dupes, s.rejected, s.unscored), (4, 0, 1, 0));
    assert_eq!((s.points, s.score()), (Some(6), Some(18)));
    assert_eq!(mults(&s), ["230/40M", "230/20M", "339/20M"]);

    let dl = station("DL1ABC");
    let rows = [
        log(&cty, &dl, "SP3ABC", "20M", "CW", Some("P")),
        log(&cty, &dl, "SP5XYZ", "20M", "CW", Some("k")),
        log(&cty, &dl, "SP6ABC", "20M", "CW", Some("P")),
        log(&cty, &dl, "JA1ABC", "20M", "CW", None),
        log(&cty, &dl, "SP7ABC", "40M", "CW", None),
    ];
    let s = build(&def, None, Some(&cty), &rows).summary;
    // QSO bez odebranego województwa liczy się do QSO, ale bez punktów i mnożnika.
    assert_eq!((s.qsos, s.rejected, s.unscored), (4, 1, 1));
    assert_eq!((s.points, s.score()), (Some(9), Some(18)));
    assert_eq!(mults(&s), ["K/20M", "P/20M"]);
    assert!(s.incomplete());
}

#[test]
fn iaru_hf_strefa_hq_i_funkcja() {
    let cty = cty();
    let def = definition("iaru-hf");
    let me = StationSide { ituz: Some(28), ..station("SP3ABC") };
    let rows = [
        log(&cty, &me, "DL1ABC", "20M", "CW", Some("28")),
        log(&cty, &me, "G4ABC", "20M", "CW", Some("27")),
        log(&cty, &me, "JA1ABC", "20M", "CW", Some("45")),
        log(&cty, &me, "DL0HQ", "20M", "CW", Some("DARC")),
        log(&cty, &me, "OE1ABC", "20M", "CW", Some("R1")),
        log(&cty, &me, "DL0HQ", "20M", "SSB", Some("DARC")),
    ];
    let s = build(&def, None, Some(&cty), &rows).summary;
    assert_eq!((s.qsos, s.dupes, s.unscored), (6, 0, 0));
    // 1 + 3 + 5 + 1 + 1 + 1 (HQ na innej emisji to nowe QSO, ale nie nowy mnożnik).
    assert_eq!(s.points, Some(12));
    assert_eq!(mults(&s), ["HQ:DARC/20M", "ITU:27/20M", "ITU:28/20M", "ITU:45/20M", "OFFICIAL:R1/20M"]);
    assert_eq!(s.score(), Some(60));
}

/// preserve-ssb-sideband 3.1: USB i LSB liczą się w zawodach SSB jak SSB, także jako
/// duplikat tej samej emisji; FT8 jest odrzucane.
#[test]
fn wstegi_w_zawodach_ssb() {
    let cty = cty();
    let def = definition("iaru-hf");
    let me = StationSide { ituz: Some(28), ..station("SP3ABC") };
    let rows = [
        log(&cty, &me, "DL1ABC", "20M", "USB", Some("28")),
        log(&cty, &me, "G4ABC", "40M", "LSB", Some("27")),
        log(&cty, &me, "DL1ABC", "20M", "SSB", Some("28")),
        log(&cty, &me, "JA1ABC", "20M", "FT8", Some("45")),
    ];
    let s = build(&def, None, Some(&cty), &rows).summary;
    assert_eq!((s.qsos, s.dupes, s.rejected), (2, 1, 1));
    assert!(def.allows_mode("USB") && def.allows_mode("lsb") && def.allows_mode("SSB") && !def.allows_mode("FT8"));
}

/// add-pga-contests 1.3: bez mnożników w definicji wynik to suma punktów, a z niezdobytymi 0.
#[test]
fn wynik_bez_mnoznikow() {
    let cty = cty();
    let mut def = definition("pga-test");
    let me = station("SP2FAP");
    let rows: Vec<_> = ["SP8OOB", "SP8JMA", "SP4HHI"].map(|call| log(&cty, &me, call, "80M", "CW", Some("KS01"))).into();
    let s = build(&def, None, Some(&cty), &rows).summary;
    assert_eq!((s.qsos, s.points, s.multiplier_count(), s.score()), (3, Some(3), 0, Some(3)));
    def.multipliers = vec![Multiplier { when: When::Dxcc(vec![230]), kind: MultKind::Dxcc, per: Scope::Band }];
    let s = build(&def, None, Some(&cty), &rows).summary;
    assert_eq!((s.points, s.multiplier_count(), s.score()), (Some(3), 0, Some(0)));
    def.scoring.clear();
    assert_eq!(build(&def, None, Some(&cty), &rows).summary.score(), None);
}

/// add-pga-contests 3.2: ta sama stacja na dwóch emisjach.
#[test]
fn duplikaty_pga() {
    let cty = cty();
    let me = station("SP2FAP");
    for (id, modes, expected) in [
        ("pga-test", ["CW", "SSB"], (2, 0, Some(2))),
        ("pga-test", ["SSB", "LSB"], (1, 1, Some(1))),
        ("pga-digi", ["RTTY", "PSK63"], (1, 1, Some(1))),
    ] {
        let rows = modes.map(|mode| log(&cty, &me, "SP8OOB", "80M", mode, Some("KS01")));
        let s = build(&definition(id), None, Some(&cty), &rows).summary;
        assert_eq!((s.qsos, s.dupes, s.score()), expected, "{id} {modes:?}");
    }
    // Inne pasmo i emisja spoza regulaminu nie są zaliczane.
    let rows = [("40M", "RTTY"), ("80M", "FT8"), ("80M", "CW")].map(|(band, mode)| log(&cty, &me, "SP8OOB", band, mode, Some("KS01")));
    let s = build(&definition("pga-digi"), None, Some(&cty), &rows).summary;
    assert_eq!((s.qsos, s.rejected), (0, 3));
}
