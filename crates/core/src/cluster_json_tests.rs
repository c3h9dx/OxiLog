//! Rekordy z dokumentacji i testów GoClustera (`telnet/README.md`, 23.12.2026).

use super::*;
use crate::segments::{BandPlan, Segments};
use crate::spot::{SpotList, SpotSource, parse_line};

const LIVE: &str = r#"["s",42,"1700000000000000000",14025.00,null,"20m","CW",null,18,"CQ",["24 WPM"],[],"RBN",null,false,false,null,null,["W1AW",291,"United States","NA",5,8,"CT","FN31",false,"FN",2],["K1ABC",291,"United States","NA",5,8,"MA","FN42",false,"FN",2],false,null,null,null,null]"#;
const HISTORY: &str = r#"["h",null,"1700000000000000000",14025.00,null,"20m","CW",null,18,"CQ",["24 WPM"],[],"RBN",null,false,false,null,null,["W1AW",291,"United States","NA",5,8,"CT","FN31",false,"FN",2],["K1ABC",291,"United States","NA",5,8,"MA","FN42",false,"FN",2],false,null,null,null,null]"#;
const HUMAN: &str = r#"["s",9007199254740991,"1700000012345678901",14116.19,14116.125,"20m","USB","comment_explicit",null,"雪\n\"trail\"\\path",[],["POTA"],"PEER","W3LPL-2",true,false,"S",42,["N2SZ",291,"United States","NA",3,7,"WA","CN87",true,"CN",2],["VE9JWW-#",1,"Canada","NA",5,11,"ON","FN25",false,"FN",2],true,"HIGH",">",45,"band_mode"]"#;
const MINUTE: i64 = 1_699_999_980;

fn read(line: &str) -> Record {
    JsonReader::default().read(line).unwrap()
}

fn spot(line: &str) -> Spot {
    read(line).spot.unwrap_or_else(|| panic!("{line}"))
}

fn raw(line: &str) {
    assert_eq!(read(line), Record { spot: None, lines: vec![line.into()] });
}

/// Rekord `s`: `mode` i `prov` są w JSON, więc tekst ma cudzysłów.
fn with_mode(khz: &str, mode: &str, prov: &str, human: bool) -> String {
    LIVE.replace("14025.00", khz).replace(r#""CW",null"#, &format!("\"{mode}\",{prov}")).replace("null,false,false,null", &format!("null,{human},false,null"))
}

/// Emisja i jej pochodzenie po dodaniu do listy.
fn listed(line: &str) -> (Option<&'static str>, ModeSource) {
    let mut l = SpotList::default();
    l.add(spot(line), MINUTE);
    (l.spots()[0].mode, l.spots()[0].mode_source)
}

#[test]
fn spot_z_automatu() {
    let s = spot(LIVE);
    assert_eq!((s.dx_call.as_str(), s.spotter.as_str(), s.freq_hz, s.time), ("W1AW", "K1ABC", 14_025_000, MINUTE));
    assert_eq!((s.mode, s.comment.as_str(), s.band), (Some("CW"), "CQ", Some("20M")));
    let grid = |text: &str| Some(Grid { text: text.into(), approx: false });
    let dx = StationInfo { grid: grid("FN31"), state: Some("CT".into()), country: Some("United States".into()), cont: Some("NA".into()), cqz: Some(5), ituz: Some(8) };
    assert_eq!(s.info.de, StationInfo { grid: grid("FN42"), state: Some("MA".into()), ..dx.clone() });
    assert_eq!(s.info.dx, dx);
    let e = &s.info.extra;
    assert_eq!((e.human, e.source.as_deref(), e.report_text().as_deref()), (Some(false), Some("RBN"), Some("18 dB")));
    assert_eq!((e.cw_speeds.as_slice(), e.events.is_empty(), e.confidence, e.path, e.club_rank), (["24 WPM".to_owned()].as_slice(), true, None, None, None));
    assert_eq!(read(LIVE).lines, ["DX de K1ABC:  14025.0  W1AW  CW 18 dB 24 WPM CQ  2213Z"]);
    assert_eq!(spot(HISTORY), s, "wiersz sh/dx");
}

#[test]
fn spot_czlowieka() {
    let s = spot(HUMAN);
    assert_eq!((s.dx_call.as_str(), s.spotter.as_str(), s.freq_hz, s.mode, s.mode_source), ("N2SZ", "VE9JWW", 14_116_190, Some("SSB"), ModeSource::Stated));
    assert_eq!((s.comment.as_str(), s.info.node.as_deref()), (r#"雪 "trail"\path"#, Some("W3LPL-2")));
    assert_eq!(s.info.dx.grid, Some(Grid { text: "CN87".into(), approx: true }), "lokator wyliczony");
    let e = s.info.extra;
    assert_eq!((e.human, e.confidence, e.confidence_pct, e.path), (Some(true), Some('S'), Some(42), Some(PathClass::High)));
    assert_eq!((e.events, e.observed_hz, e.club_rank), (vec!["POTA".to_owned()], Some(14_116_125), Some(ClubRank { rank: 45, world: false })));
    let rst = SpotExtra { report: Some(59), source: Some("PEER".into()), ..Default::default() };
    assert_eq!(rst.report_text().as_deref(), Some("59"), "bez decybeli");
}

/// „Inna kolejność pól”: układ z `schema`, tylko w tym połączeniu.
#[test]
fn uklad_od_serwera() {
    let mut names: Vec<String> = SPOT.map(str::to_owned).into();
    names.insert(18, "nowe".into());
    let mut station: Vec<String> = STATION.map(str::to_owned).into();
    station.insert(0, "nowe".into());
    let schema = |what: &str, names: &[String]| serde_json::json!(["schema", what, 3, names]).to_string();
    let mut r = JsonReader::default();
    assert_eq!(r.read(&schema("s", &names)), Some(Record::default()));
    assert_eq!(r.read(&schema("station", &station)), Some(Record::default()));
    let line = LIVE.replace(r#"["W1AW""#, r#"{"x":1},[7,"W1AW""#).replace(r#"["K1ABC""#, r#"[8,"K1ABC""#).replace("null,null]", "null,null,\"dalsze\"]");
    let s = r.read(&line).unwrap().spot.unwrap();
    assert_eq!((s.dx_call.as_str(), s.spotter.as_str(), s.freq_hz), ("W1AW", "K1ABC", 14_025_000));
    assert!(read(&line).spot.is_none(), "nowe połączenie ma układ domyślny");
    let broken = r#"["schema","s",3,["type",7]]"#;
    assert_eq!(r.read(broken).unwrap().lines, [broken]);
    assert!(r.read(&line).unwrap().spot.is_some(), "zły opis nie zmienia układu");
}

#[test]
fn rekordy_nie_do_odczytania() {
    raw(r#"["s",42,"17"#);
    raw(r#"["nowosc",1]"#);
    raw(r#"["text"]"#);
    raw(r#"["he","busy",null,{}]"#);
    for (from, to) in [(r#""1700000000000000000""#, "null"), ("14025.00", "null"), (r#""W1AW""#, "null"), (r#""K1ABC""#, "7"), ("14025.00", "-1")] {
        raw(&LIVE.replace(from, to));
    }
    let mut r = JsonReader::default();
    for line in ["DX de K1ABC: 14025.0 W1AW CW 2213Z", "CC11^14025.0", "[1,2]", "", "JSON ON 1"] {
        assert_eq!(r.read(line), None, "{line}");
    }
}

/// Dane złego typu albo spoza zakresu są pomijane, a spot zostaje.
#[test]
fn zle_dane_dodatkowe() {
    let line = HUMAN
        .replace(r#""S",42"#, r#""X",420"#)
        .replace(r#""HIGH""#, r#""INSUFFICIENT""#)
        .replace(r#"45,"band_mode""#, r#"0,"world""#)
        .replace(r#"["POTA"]"#, r#""POTA""#)
        .replace(r#"3,7,"WA","CN87""#, r#"300,"7",5,"XX99ZZ""#);
    let s = spot(&line);
    let e = &s.info.extra;
    assert_eq!((e.confidence, e.confidence_pct, e.path, e.club_rank, e.events.len()), (None, None, None, None, 0));
    assert_eq!((s.info.dx.cqz, s.info.dx.ituz, s.info.dx.state.as_deref(), &s.info.dx.grid), (None, None, None, &None));
    let short = r#"["s",null,"1700000000000000000",7010.5,null,"40m","","",null,"",[],[],"","",null,null,null,null,["W1AW"],["K1ABC"]]"#;
    let r = read(short);
    assert_eq!(r.lines, ["DX de K1ABC:  7010.5  W1AW    2213Z"]);
    assert_eq!(r.spot.unwrap().info, SpotInfo::default());
}

/// „Konsola w trybie JSON”.
#[test]
fn tekst_konsoli() {
    let lines = |line: &str| read(line).lines;
    assert_eq!(lines(r#"["text","JSON          On"]"#), ["JSON          On"]);
    assert_eq!(lines(r#"["text",""]"#), [""]);
    assert_eq!(lines(r#"["bulletin","WWV","1700000000000000000","W1AW","WWV de W1AW <00> : SFI=150"]"#), ["WWV de W1AW <00> : SFI=150"]);
    assert_eq!(lines(r#"["notice","refused","JSON REFUSED already on"]"#), ["JSON REFUSED already on"]);
    assert_eq!(lines(r#"["yaml","---\r\ncode: x\r\n...\r\n"]"#), ["---", "code: x", "..."]);
    for silent in [r#"["notice","json-off",""]"#, r#"["keepalive"]"#, r#"["hello",1,{"node":"W1ABC-2"}]"#, r#"["hb",{"count":1,"older":false}]"#, r#"["he","exhausted",null,{}]"#, r#"["he","count","t",{}]"#] {
        assert_eq!(read(silent), Record::default(), "{silent}");
    }
}

/// Każde pochodzenie emisji z dokumentacji GoClustera.
#[test]
fn pochodzenie_emisji() {
    for (prov, expected) in [
        (r#""comment_explicit""#, (Some("RTTY"), ModeSource::Stated)),
        (r#""source_explicit""#, (Some("RTTY"), ModeSource::Reported)),
        (r#""recent_evidence""#, (Some("RTTY"), ModeSource::Recent)),
        ("null", (Some("RTTY"), ModeSource::Unknown)),
        (r#""digital_guard""#, (Some("CW"), ModeSource::Freq)),
        (r#""regional_cw""#, (Some("CW"), ModeSource::Freq)),
        (r#""regional_voice_default""#, (Some("CW"), ModeSource::Freq)),
        (r#""regional_mixed_blank""#, (Some("CW"), ModeSource::Freq)),
        (r#""regional_unknown_blank""#, (Some("CW"), ModeSource::Freq)),
        (r#""cos_nowego""#, (Some("CW"), ModeSource::Freq)),
    ] {
        assert_eq!(listed(&with_mode("14050.00", "RTTY", prov, true)), expected, "{prov}");
    }
    let stated = |mode: &str| listed(&with_mode("14050.00", mode, r#""comment_explicit""#, true));
    for (mode, expected) in [("LSB", "SSB"), ("JS8", "JS8"), ("MSK144", "MSK144"), ("PSK", DIGI), ("FT2", DIGI)] {
        assert_eq!(stated(mode), (Some(expected), ModeSource::Stated), "{mode}");
    }
    for mode in ["UNKNOWN", ""] {
        assert_eq!(stated(mode), (Some("CW"), ModeSource::Freq), "{mode:?}");
    }
}

/// „Emisja JSON bez podanego pochodzenia”.
#[test]
fn emisja_bez_pochodzenia() {
    assert_eq!(listed(HISTORY), (Some("CW"), ModeSource::Unknown));
    assert_eq!(listed(&with_mode("14090.00", "FT8", "null", true)), (Some("FT8"), ModeSource::Unknown));
    assert_eq!(listed(&with_mode("14050.00", "USB", "null", false)), (Some("SSB"), ModeSource::Unknown), "automat");
    assert_eq!(listed(&with_mode("14050.00", "USB", "null", true)), (Some("CW"), ModeSource::Freq), "fonia od człowieka");
}

/// „Emisja zgadnięta przez serwer”: decydują granice operatora, także po zmianie.
#[test]
fn emisja_wedlug_granic() {
    let guessed = spot(&with_mode("14105.00", "USB", r#""regional_voice_default""#, true));
    let plan = |digital_end: i64| BandPlan::with([("20M", Segments { start: 14_000_000, cw_end: 14_070_000, digital_end, end: 14_350_000 })]);
    let mut l = SpotList::default();
    l.set_plan(plan(14_112_000));
    l.add(guessed, MINUTE);
    assert_eq!(l.spots()[0].mode, Some(DIGI));
    l.set_plan(plan(14_100_000));
    assert_eq!(l.spots()[0].mode, Some("SSB"));
}

/// Ten sam spot w JSON i zwykłym tekście: jeden wiersz i ten sam wynik w obu kolejnościach.
#[test]
fn laczenie_z_innym_formatem() {
    let json = spot(&with_mode("14050.00", "RTTY", r#""recent_evidence""#, true));
    let text = |comment: &str| parse_line(&format!("DX de K1ABC: 14050.0 W1AW {comment} 2213Z"), MINUTE).unwrap().0;
    let merged = |first: &Spot, second: &Spot| {
        let mut l = SpotList::default();
        for (n, s) in [first, second].into_iter().enumerate() {
            assert!(l.add(Spot { sources: vec![SpotSource::Server(n as u32)], ..s.clone() }, MINUTE));
        }
        let updated = l.take_updated().len();
        let [s] = l.spots() else { panic!("{:?}", l.spots()) };
        assert_eq!((s.sources.len(), s.info.extra.source.as_deref(), s.info.dx.cont.as_deref()), (2, Some("RBN"), Some("NA")));
        (s.mode, s.mode_source, updated)
    };
    let tnx = text("tnx");
    assert_eq!(merged(&tnx, &json), (Some("RTTY"), ModeSource::Recent, 1));
    assert_eq!(merged(&json, &tnx), (Some("RTTY"), ModeSource::Recent, 0));
    let cw = text("CW");
    assert_eq!(merged(&cw, &json), (Some("CW"), ModeSource::Stated, 0), "komentarz jest pewniejszy");
    assert_eq!(merged(&json, &cw), (Some("CW"), ModeSource::Stated, 1));
    // Dłuższy komentarz bez emisji nie kasuje emisji od serwera.
    assert_eq!(merged(&json, &text("CQ up 5")), (Some("RTTY"), ModeSource::Recent, 0));
}

/// Przykłady z `docs/cluster.md`: ten sam spot w trzech formatach.
#[test]
fn przyklady_z_dokumentacji() {
    let doc = include_str!("../../../docs/cluster.md");
    let example = |start: &str| doc.lines().find(|l| l.starts_with(start)).unwrap();
    let (text, format) = parse_line(example("DX de K1ABC"), MINUTE + 60).unwrap();
    let (cc11, _) = parse_line(example("CC11^"), 0).unwrap();
    let json = spot(example("[\"s\""));
    assert_eq!(format, crate::spot::SpotFormat::Text);
    assert!(text.is_duplicate(&cc11) && cc11.is_duplicate(&json));
    assert_eq!([text.mode, cc11.mode, json.mode], [Some("CW"); 3]);
    assert_eq!(cc11.info.dx, StationInfo { cont: None, ..json.info.dx.clone() });
    assert_eq!((json.mode_source, json.info.node, json.info.extra.path), (ModeSource::Reported, cc11.info.node, Some(PathClass::High)));
}
