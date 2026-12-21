mod common;
use common::*;
use oxilog_core::{
    Qso, QsoProfile, StationValues,
    cabrillo::{Entry, save as save_file},
    contest::{Catalog, Definition},
};
use std::path::Path;

fn render(d: &Definition, p: &QsoProfile, e: &Entry, rows: &[Qso]) -> Result<String, String> {
    oxilog_core::cabrillo::render(d, p, e, rows, None)
}

fn definitions() -> Catalog {
    Catalog::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests"))
}
async fn sample(d: &Definition) -> (QsoProfile, Qso, Entry) {
    let mut book = logbook().await;
    let station = StationValues::new()
        .with("station_call", "SP1ABC")
        .unwrap()
        .with("contest_id", d.contest_id.as_str())
        .unwrap()
        .with("my_dxcc", 269_i64)
        .unwrap();
    let p = book.create_profile("test", station).await.unwrap();
    book.set_active_profile(p.id).await.unwrap();
    let mut new = qso("W1AAA");
    new.mode = d.modes[0].clone();
    let rst = if new.mode == "SSB" { "59" } else { "599" };
    new.rst_sent = Some(rst.into());
    new.rst_rcvd = Some(rst.into());
    new.dxcc.dxcc = Some(291);
    let (sent, got) = match d.contest_id.as_str() {
        "SP-DX" => {
            new.srx = Some(17);
            ("F", None)
        }
        "IARU-HF" => ("28", Some("ARRL")),
        s if s.starts_with("ARRL") => ("100", Some("MA")),
        _ => ("15", Some("5")),
    };
    new.stx_string = Some(sent.into());
    new.srx_string = got.map(str::to_string);
    let mut q = book.save_qso(new).await.unwrap();
    assert_eq!(book.profile_qsos(p.id).await.unwrap()[0].id, q.id);
    q.qso_time = "2026-04-04T15:12:34Z".into();
    let mut e = Entry::default();
    e.select(
        d.cabrillo
            .as_ref()
            .unwrap()
            .categories
            .iter()
            .find(|c| c.name == "CHECKLOG")
            .unwrap(),
    );
    for (key, value) in [
        ("LOCATION", "DX"),
        ("NAME", "Jan"),
        ("EMAIL", "test@example.org"),
        ("ADDRESS-COUNTRY", "POLAND"),
    ] {
        e.values.insert(key.into(), value.into());
    }
    (p, q, e)
}
#[tokio::test]
async fn szesc_pelnych_plikow() {
    let catalog = definitions();
    assert!(catalog.errors.is_empty(), "{:?}", catalog.errors);
    assert_eq!(catalog.definitions.len(), 6);
    for (key, d) in catalog.definitions {
        let (p, mut q, mut e) = sample(&d).await;
        let date = match key.as_str() {
            "cq-ww-cw" => "2026-11-28",
            "cq-ww-ssb" => "2026-10-24",
            "arrl-dx-cw" => "2026-02-21",
            "arrl-dx-ssb" => "2026-03-07",
            "iaru-hf" => "2026-07-11",
            _ => "2026-04-04",
        };
        q.qso_time = format!("{date}T15:12:34Z");
        if key.ends_with("ssb") {
            q.freq_hz = Some(14_250_000);
            let format = d.cabrillo.as_ref().unwrap();
            e.select(
                format
                    .categories
                    .iter()
                    .find(|c| c.name == "SINGLE-OP NON-ASSISTED")
                    .unwrap(),
            );
            e.values.insert("CATEGORY-BAND".into(), "20M".into());
            e.values.insert("CATEGORY-POWER".into(), "LOW".into());
        }
        let output = render(&d, &p, &e, &[q]).unwrap();
        let file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("tests/fixtures/cabrillo/{key}.cbr"));
        let expected = std::fs::read_to_string(file)
            .unwrap()
            .lines()
            .collect::<Vec<_>>()
            .join("\r\n")
            + "\r\n";
        assert_eq!(output, expected, "{key}");
    }
}
#[tokio::test]
async fn walidacja_i_zakres() {
    let d = &definitions().definitions["sp-dx"];
    let (p, mut q, mut e) = sample(d).await;
    let mut other = q.clone();
    other.profile_id = None;
    assert_eq!(render(d, &p, &e, &[other.clone()]).unwrap_err(), "QSO");
    q.srx = None;
    q.srx_string = Some("17".into());
    assert!(
        render(d, &p, &e, &[q.clone()])
            .unwrap_err()
            .contains("W1AAA 2026-04-04T15:12:34Z — SRX")
    );
    q.srx = Some(91);
    q.station.set("station_call", "SP2ABC").unwrap();
    assert!(
        render(d, &p, &e, &[q.clone()])
            .unwrap_err()
            .contains("STATION_CALLSIGN")
    );
    q.station.set("station_call", "SP1ABC").unwrap();
    q.station.set("contest_id", "IARU-HF").unwrap();
    assert!(
        render(d, &p, &e, &[q.clone()])
            .unwrap_err()
            .contains("CONTEST_ID")
    );
    q.station.set("contest_id", "SP-DX").unwrap();
    e.category = "SWL MIXED".into();
    assert_eq!(render(d, &p, &e, &[q.clone()]).unwrap_err(), "CATEGORY");
    e.category = "CHECKLOG".into();
    let mut earlier = q.clone();
    earlier.qso_time = "2026-04-04T15:01:00Z".into();
    earlier.srx = Some(17);
    let file = render(d, &p, &e, &[q, other, earlier]).unwrap();
    let lines = file
        .lines()
        .filter(|l| l.starts_with("QSO:"))
        .collect::<Vec<_>>();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].ends_with("017"));
    assert!(lines[1].ends_with("091"));
}
#[tokio::test]
async fn dx_nadaje_numer_i_odbiera_wojewodztwo() {
    let d = &definitions().definitions["sp-dx"];
    let (mut p, mut q, e) = sample(d).await;
    p.station.set("station_call", "W1AAA").unwrap();
    p.station.set("my_dxcc", 291_i64).unwrap();
    q.station = p.station.clone();
    q.call = "SP1ABC".into();
    q.dxcc.dxcc = Some(269);
    q.stx = Some(23);
    q.stx_string = None;
    q.srx = None;
    q.srx_string = Some("B".into());
    let file = render(d, &p, &e, &[q]).unwrap();
    assert!(file.contains("W1AAA         599 023    SP1ABC        599 B"));
}
#[tokio::test]
async fn wymagany_nadajnik_i_kategoria() {
    let d = &definitions().definitions["cq-ww-cw"];
    let (p, q, mut e) = sample(d).await;
    e.select(
        d.cabrillo
            .as_ref()
            .unwrap()
            .categories
            .iter()
            .find(|c| c.name == "MULTI-OP TWO")
            .unwrap(),
    );
    e.values.insert("OPERATORS".into(), "SP1AAA SP1BBB".into());
    let rows = std::slice::from_ref(&q);
    assert!(render(d, &p, &e, rows).unwrap_err().ends_with("TX-ID"));
    e.transmitters.insert(q.id, "1".into());
    assert!(
        render(d, &p, &e, rows)
            .unwrap()
            .lines()
            .any(|line| line.starts_with("QSO:") && line.as_bytes()[80] == b'1')
    );
    e.values.insert("CATEGORY-POWER".into(), "QRP".into());
    assert_eq!(render(d, &p, &e, rows).unwrap_err(), "CATEGORY-POWER");
}
#[tokio::test]
async fn mieszana_grupa_i_atomowy_zapis() {
    use oxilog_core::contest::Field;
    let mut d = definitions().definitions.remove("sp-dx").unwrap();
    let (p, mut q, e) = sample(&d).await;
    d.exchange[0].sent.push(Field::Serial);
    d.exchange[1].rcvd.push(Field::Text {
        name: "section".into(),
        adif: None,
        from_profile: None,
        check: None,
    });
    q.stx = Some(31);
    q.srx_string = Some("42".into());
    let file = render(&d, &p, &e, &[q]).unwrap();
    assert!(file.contains("599 F 031  W1AAA         599 017 42"));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("entry.log");
    std::fs::write(&path, "previous").unwrap();
    save_file(&path, &file).unwrap();
    assert_eq!(std::fs::read_to_string(path).unwrap(), file);
    assert!(save_file(dir.path(), &file).is_err());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[tokio::test]
async fn pasma_z_listy_po_zmianie_kategorii_sp_dx() {
    let def = &definitions().definitions["sp-dx"];
    let categories = &def.cabrillo.as_ref().unwrap().categories;
    let category = |name| categories.iter().find(|c| c.name == name).unwrap();
    let (profile, qso, mut entry) = sample(def).await;
    let rows = std::slice::from_ref(&qso);
    entry.select(category("SOTB MIXED"));
    entry.bands[2] = Some("20M".into());
    assert_eq!(render(def, &profile, &entry, rows).unwrap_err(), "BANDS");
    entry.bands[0] = Some("80M".into());
    entry.bands[1] = Some("40M".into());
    let file = render(def, &profile, &entry, rows).unwrap();
    assert!(file.lines().any(|line| line == "CATEGORY: SOTB MIXED 80M 40M 20M"));
    entry.select(category("SOSB CW"));
    assert_eq!(entry.bands, [None]);
    entry.bands[0] = Some("40M".into());
    assert!(render(def, &profile, &entry, rows).unwrap().lines().any(|line| line == "CATEGORY-BAND: 40M"));
    entry.select(category("CHECKLOG"));
    assert!(entry.bands.is_empty());
    assert!(!render(def, &profile, &entry, rows).unwrap().contains("CATEGORY-BAND:"));
}
