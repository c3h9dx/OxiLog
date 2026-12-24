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
        "SPDXContest" => {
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
    assert_eq!(catalog.definitions.len(), 12);
    // Zgłoszenia PGA, REF i UBA DX mają osobne testy z przykładami organizatorów.
    let separate = |key: &str| ["pga-", "ref-", "uba-"].iter().any(|start| key.starts_with(start));
    for (key, d) in catalog.definitions.into_iter().filter(|(key, _)| !separate(key)) {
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
    let d = &definitions().definitions["spdxcontest"];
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
    q.station.set("contest_id", "SPDXContest").unwrap();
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
    let d = &definitions().definitions["spdxcontest"];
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
    let mut d = definitions().definitions.remove("spdxcontest").unwrap();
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
    let def = &definitions().definitions["spdxcontest"];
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

/// Wiersze QSO z przykładów w regulaminach PGA-TEST i PGA-DIGI 2026.
const PGA_TEST: &[&str] = &[
    "QSO: 3500 CW 2026-01-08 0709 SP2FAP 599 001EL09 SP8OOB 599 004KS01",
    "QSO: 3500 CW 2026-01-08 0726 SP2FAP 599 002EL09 SP8JMA 599 007LN02",
    "QSO: 3500 CW 2026-01-08 0728 SP2FAP 599 003EL09 SP4HHI 599 012OU01",
    "QSO: 3500 CW 2026-01-08 0745 SP2FAP 599 005EL09 SP5DRR 599 034WM01",
    "QSO: 3500 CW 2026-01-08 0758 SP2FAP 599 006EL09 SQ9XTX 599 123CZ03",
    "QSO: 3500 CW 2026-01-08 0759 SP2FAP 599 007EL09 DL8UAA 599 031",
];
const PGA_DIGI: &[&str] = &[
    "QSO: 3500 RY 2026-01-22 0709 SP2FAP 599 001EL09 SP8OOB 599 003KS01",
    "QSO: 3500 RY 2026-01-22 0726 SP2FAP 599 002EL09 SP8JMA 599 005LN02",
    "QSO: 3500 RY 2026-01-22 0728 SP2FAP 599 003EL09 SP4HHI 599 015OU01",
    "QSO: 3500 RY 2026-01-22 0740 SP2FAP 599 004EL09 SP2IU 599 017BY08",
    "QSO: 3500 RY 2026-01-22 0745 SP2FAP 599 005EL09 SP5DRR 599 024WM01",
    "QSO: 3500 RY 2026-01-22 0758 SP2FAP 599 006EL09 DL8UAA 599 019",
];

/// Zgłoszenie SP2FAP z gminy EL09 z łącznościami odczytanymi z wierszy przykładu.
async fn pga(d: &Definition, category: &str, rows: &[&str]) -> (QsoProfile, Vec<Qso>, Entry) {
    let mut book = logbook().await;
    let p = profile(&book, "PGA", &[("station_call", "SP2FAP"), ("contest_id", &d.contest_id), ("my_cnty", "EL09")]).await;
    book.set_active_profile(p.id).await.unwrap();
    let group = |text: &str| (text[..3].parse().ok(), Some(text[3..].to_owned()).filter(|t| !t.is_empty()));
    let mut qsos = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let part: Vec<&str> = row.split_whitespace().collect();
        let mut new = qso(part[8]);
        new.freq_hz = Some(part[1].parse::<i64>().unwrap() * 1000);
        // W PGA-DIGI na zmianę RTTY i PSK63: obie emisje mają w pliku RY.
        new.mode = match part[2] {
            "RY" => ["RTTY", "PSK63"][index % 2],
            mode => mode,
        }
        .into();
        new.rst_rcvd = Some(part[9].into());
        (new.stx, new.stx_string) = group(part[7]);
        (new.srx, new.srx_string) = group(part[10]);
        let mut saved = book.save_qso(new).await.unwrap();
        saved.qso_time = format!("{}T{}:{}:00Z", part[3], &part[4][..2], &part[4][2..]);
        qsos.push(saved);
    }
    let mut e = Entry::default();
    e.select(d.cabrillo.as_ref().unwrap().categories.iter().find(|c| c.name == category).unwrap());
    e.values.insert("NAME".into(), "Jan".into());
    (p, qsos, e)
}

fn cty() -> oxilog_core::dxcc::CtyList {
    oxilog_core::dxcc::CtyList::parse(include_str!("../testdata/cty.csv")).unwrap()
}

/// add-pga-contests 3.3: całe pliki i wiersze identyczne z przykładami organizatora.
#[tokio::test]
async fn zgloszenia_pga() {
    let catalog = definitions();
    for (key, category, rows) in [("pga-test", "SO-CW", PGA_TEST), ("pga-digi", "SO-DIGI", PGA_DIGI)] {
        let d = &catalog.definitions[key];
        let (p, qsos, e) = pga(d, category, rows).await;
        let output = oxilog_core::cabrillo::render(d, &p, &e, &qsos, Some(&cty())).unwrap();
        let lines: Vec<String> = output
            .lines()
            .filter(|l| l.starts_with("QSO:"))
            .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect();
        assert_eq!(lines, rows, "{key}");
        assert!(output.starts_with(&format!("START-OF-LOG: 2.0\r\nCONTEST: {}\r\nCALLSIGN: SP2FAP\r\nCATEGORY: {category}\r\n", d.contest_id)));
        assert!(!output.contains("CATEGORY-"));
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/fixtures/cabrillo/{key}.cbr"));
        let expected = std::fs::read_to_string(file).unwrap().lines().collect::<Vec<_>>().join("\r\n") + "\r\n";
        assert_eq!(output, expected, "{key}");
    }
}

/// accept-dxcc-zero D2: DXCC 0 daje ten sam wynik co brak DXCC, także z krajem ze znaku.
#[tokio::test]
async fn dxcc_zero_jak_brak_kraju() {
    let d = definitions().definitions.remove("spdxcontest").unwrap();
    let (p, q, e) = sample(&d).await;
    let cty = cty();
    let result = |dxcc: Option<u16>, list: Option<&oxilog_core::dxcc::CtyList>| {
        let mut q = q.clone();
        q.dxcc.dxcc = dxcc;
        oxilog_core::cabrillo::render(&d, &p, &e, &[q], list)
    };
    assert!(result(Some(0), None).unwrap_err().contains("DXCC"));
    assert_eq!(result(Some(0), None), result(None, None));
    assert!(result(Some(0), Some(&cty)).is_ok());
    assert_eq!(result(Some(0), Some(&cty)), result(None, Some(&cty)));
}

/// add-pga-contests 3.1: oznaczenia emisji, wersja formatu i grupa z odstępem bez `joined`.
#[tokio::test]
async fn wersja_emisje_i_grupa_z_odstepem() {
    let mut d = definitions().definitions.remove("pga-digi").unwrap();
    let (p, mut qsos, e) = pga(&d, "SO-DIGI", &PGA_DIGI[..1]).await;
    let render = |d: &Definition, qsos: &[Qso]| oxilog_core::cabrillo::render(d, &p, &e, qsos, Some(&cty()));
    d.joined = false;
    assert!(render(&d, &qsos).unwrap().contains("599 001 EL09 SP8OOB        599 003 KS01"));
    // Emisja dozwolona w zawodach, ale bez oznaczenia w Cabrillo.
    d.modes.push("FT8".into());
    qsos[0].mode = "FT8".into();
    assert!(render(&d, &qsos).unwrap_err().ends_with("SP8OOB 2026-01-22T07:09:00Z — MODE"));

    let source = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests/pga-digi.ron")).unwrap();
    for (from, to, message) in [
        ("version: \"2.0\"", "version: \"2\"", "version"),
        ("\"RTTY\": \"RY\"", "\"RTTY\": \"R\"", "RTTY"),
        ("\"RTTY\": \"RY\"", "\"RTTY\": \"ry\"", "RTTY"),
        ("\"PSK\": \"RY\"", "\"PSK63\": \"RY\"", "PSK63"),
        ("\"PSK\": \"RY\"", "\"CW\": \"RY\"", "CW"),
    ] {
        assert!(source.contains(from));
        let error = Definition::parse(&source.replace(from, to)).unwrap_err();
        assert!(error.starts_with("cabrillo: ") && error.contains(message), "{to}: {error}");
    }
}

/// add-pga-contests 3.4: identyfikator SP DX z listy ADIF trafia do eksportu.
#[tokio::test]
async fn identyfikator_sp_dx_w_adif() {
    let d = &definitions().definitions["spdxcontest"];
    let mut book = logbook().await;
    let p = profile(&book, "SP DX", &[("station_call", "SP1ABC"), ("contest_id", &d.contest_id)]).await;
    book.set_active_profile(p.id).await.unwrap();
    save(&book, "DL1ABC").await;
    let mut out = Vec::new();
    book.export_adif(None, &mut out, None).await.unwrap();
    let adif = oxilog_core::adif::parse(&out).unwrap();
    let text = String::from_utf8(out).unwrap().to_ascii_uppercase();
    assert_eq!(adif.records.len(), 1);
    assert!(text.contains("<CONTEST_ID:11>SPDXCONTEST"), "{text}");
}

/// Wiersze z przykładów organizatorów: REF (Cabrillo 3.0 dla stacji zagranicznej) i UBA DX.
const REF_CW: &[&str] = &[
    "QSO: 14000 CW 2008-01-26 1256 K3ZO 599 001 F6KQV 599 67",
    "QSO: 14000 CW 2008-01-26 1257 K3ZO 599 002 F6DQZ 599 02",
    "QSO: 14000 CW 2008-01-26 1258 K3ZO 599 003 F5KEE 599 91",
    "QSO: 14000 CW 2008-01-26 1258 K3ZO 599 004 TM5Z 599 54",
    "QSO: 14000 CW 2008-01-27 1701 K3ZO 599 107 F5SDH 599 35",
    "QSO: 14000 CW 2008-01-27 1704 K3ZO 599 108 F5NQL 599 89",
];
const UBA_CW: &[&str] = &[
    "QSO: 28010 CW 2023-02-25 1302 ON9TT 599 001 ACC OP4K 599 003 ACC",
    "QSO: 28023 CW 2023-02-25 1311 ON9TT 599 002 ACC SV1BJW 599 012",
];
/// Wiersze SSB ułożone do testu: strona francuska i stacja spoza Belgii.
const REF_SSB: &[&str] = &[
    "QSO: 14250 PH 2027-02-27 1512 F5ABC 59 75 F6REF 59 00",
    "QSO: 14250 PH 2027-02-27 1514 F5ABC 59 75 FM5XX 59 FM",
    "QSO: 14250 PH 2027-02-27 1515 F5ABC 59 75 SP1ABC 59 007",
];
const UBA_SSB: &[&str] = &[
    "QSO: 14250 PH 2027-01-30 1512 SP1ABC 59 001 ON4UN 59 017 ACC",
    "QSO: 14250 PH 2027-01-30 1514 SP1ABC 59 002 ON5ABC 59 121 XXX",
    "QSO: 14250 PH 2027-01-30 1515 SP1ABC 59 003 DL1ABC 59 018",
];

/// Zgłoszenie z łącznościami odczytanymi z wierszy; składniki grupy są oddzielone odstępem.
async fn from_rows(d: &Definition, category: &str, rows: &[&str], values: &[(&str, &str)]) -> (QsoProfile, Vec<Qso>, Entry) {
    use oxilog_core::contest::Field;
    let cty = cty();
    let parts = |row: &str| row.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
    let call = parts(rows[0])[5].clone();
    let mut book = logbook().await;
    let p = profile(&book, "test", &[("station_call", &call), ("contest_id", &d.contest_id)]).await;
    book.set_active_profile(p.id).await.unwrap();
    let group = |call: &str, sent: bool, tokens: &[String]| {
        let fields = d.fields(cty.lookup(call).map(|info| info.dxcc), sent);
        let serial = fields.iter().any(|f| matches!(f, Field::Serial)).then(|| tokens[0].parse().unwrap());
        (serial, tokens.get(usize::from(serial.is_some())).cloned())
    };
    let mut qsos = Vec::new();
    for row in rows {
        let part = parts(row);
        let second = part.iter().rposition(|v| *v == part[6]).unwrap() - 1;
        let mut new = qso(&part[second]);
        new.freq_hz = Some(part[1].parse::<i64>().unwrap() * 1000);
        new.mode = d.modes[0].clone();
        new.rst_sent = Some(part[6].clone());
        new.rst_rcvd = Some(part[second + 1].clone());
        (new.stx, new.stx_string) = group(&call, true, &part[7..second]);
        (new.srx, new.srx_string) = group(&part[second], false, &part[second + 2..]);
        let mut saved = book.save_qso(new).await.unwrap();
        saved.qso_time = format!("{}T{}:{}:00Z", part[3], &part[4][..2], &part[4][2..]);
        qsos.push(saved);
    }
    let mut e = Entry::default();
    e.select(d.cabrillo.as_ref().unwrap().categories.iter().find(|c| c.name == category).unwrap());
    for (key, value) in values {
        e.values.insert((*key).into(), (*value).into());
    }
    (p, qsos, e)
}

/// add-uba-ref-contests 2.2, 3.2: całe pliki i wiersze identyczne z przykładami.
#[tokio::test]
async fn zgloszenia_ref_i_uba() {
    let catalog = definitions();
    let high = ("CATEGORY-POWER", "HIGH");
    let low = ("CATEGORY-POWER", "LOW");
    let (name, email, dx) = (("NAME", "Jan"), ("EMAIL", "test@example.org"), ("LOCATION", "DX"));
    let assisted = ("CATEGORY-ASSISTED", "ASSISTED");
    for (key, category, rows, values) in [
        ("ref-cw", "SINGLE-OP", REF_CW, vec![high, name, dx]),
        ("ref-ssb", "F SINGLE-OP YOUTH", REF_SSB, vec![low, name, ("LOCATION", "75")]),
        ("uba-dx-cw", "ON SINGLE-OP", UBA_CW, vec![low, name, email, assisted, ("CATEGORY-TIME", "12-HOURS")]),
        ("uba-dx-ssb", "SINGLE-OP SINGLE-BAND", UBA_SSB, vec![high, name, email, assisted, ("CATEGORY-BAND", "20M")]),
    ] {
        let d = &catalog.definitions[key];
        let (p, qsos, e) = from_rows(d, category, rows, &values).await;
        let output = oxilog_core::cabrillo::render(d, &p, &e, &qsos, Some(&cty())).unwrap();
        let lines: Vec<String> = output
            .lines()
            .filter(|l| l.starts_with("QSO:"))
            .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect();
        assert_eq!(lines, rows, "{key}");
        assert!(output.starts_with(&format!("START-OF-LOG: 3.0\r\nCONTEST: {}\r\n", d.contest_id)));
        assert_eq!(output.contains("CATEGORY-TIME: 12-HOURS\r\n"), key == "uba-dx-cw", "{key}");
        if key == "ref-cw" {
            let headers: Vec<_> = output.lines().filter(|l| l.starts_with("CATEGORY")).collect();
            assert_eq!(headers, [
                "CATEGORY-BAND: ALL",
                "CATEGORY-MODE: CW",
                "CATEGORY-OPERATOR: SINGLE-OP",
                "CATEGORY-POWER: HIGH",
                "CATEGORY-STATION: FIXED",
                "CATEGORY-TRANSMITTER: ONE",
            ]);
        }
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/fixtures/cabrillo/{key}.cbr"));
        let expected = std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{key}: {e}\n{output}"));
        assert_eq!(output, expected.lines().collect::<Vec<_>>().join("\r\n") + "\r\n", "{key}");
    }

    // Brak wymaganych danych zgłoszenia i czasu pracy.
    let d = &catalog.definitions["uba-dx-cw"];
    let (p, qsos, mut e) = from_rows(d, "ON SINGLE-OP", UBA_CW, &[low, name, email, assisted]).await;
    let render = |d: &Definition, e: &Entry| oxilog_core::cabrillo::render(d, &p, e, &qsos, Some(&cty())).unwrap_err();
    assert_eq!(render(d, &e), "CATEGORY-TIME");
    e.values.insert("CATEGORY-TIME".into(), "18-HOURS".into());
    assert_eq!(render(d, &e), "CATEGORY-TIME");
    e.values.insert("CATEGORY-TIME".into(), "24-HOURS".into());
    e.values.remove("EMAIL");
    assert_eq!(render(d, &e), "EMAIL");
    for (key, d) in catalog.definitions.iter().filter(|(key, _)| key.starts_with("ref-") || key.starts_with("uba-")) {
        for c in &d.cabrillo.as_ref().unwrap().categories {
            assert_eq!(c.headers.contains_key("CATEGORY-TIME"), c.name == "ON SINGLE-OP", "{key} {}", c.name);
        }
    }
    let d = &catalog.definitions["ref-cw"];
    let (p, qsos, e) = from_rows(d, "SINGLE-OP", REF_CW, &[high, name]).await;
    assert_eq!(oxilog_core::cabrillo::render(d, &p, &e, &qsos, Some(&cty())).unwrap_err(), "LOCATION");
}
