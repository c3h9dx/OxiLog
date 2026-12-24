//! Scenariusze ze specyfikacji `adif-exchange` i wymagania „Dodatkowe pola ADIF w QSO”
//! (`qso-logging`), zmiana add-adif-exchange.

mod common;
use common::*;
use oxilog_core::adif::{Duplicate, DuplicateOf, Field, Reject, get, parse};
use oxilog_core::model::{NewQso, QsoRecord};
use oxilog_core::{Error, Logbook, QsoProfile};

async fn z_profilem(pairs: &[(&str, &str)]) -> (Logbook, QsoProfile) {
    let mut lb = logbook().await;
    let p = profile(&lb, "Dom", pairs).await;
    lb.set_active_profile(p.id).await.unwrap();
    (lb, p)
}

async fn import(lb: &Logbook, p: &QsoProfile, text: &str) -> oxilog_core::adif::ImportSummary {
    lb.import_adif(&parse(text.as_bytes()).unwrap(), oxilog_core::ImportProfile::Profile(p.id), None).await.unwrap()
}

async fn export(lb: &Logbook, ids: Option<&[uuid::Uuid]>) -> oxilog_core::adif::Adif {
    let mut out = Vec::new();
    lb.export_adif(ids, &mut out, None).await.unwrap();
    parse(&out).unwrap()
}

const REKORD: &str = "<CALL:6>DL1ABC<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<EOR>\n";

// ---- Import (2.2) ----

#[tokio::test]
async fn import_z_danymi_stacji() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ"), ("my_grid", "JO82")]).await;
    let r = import(&lb, &p, "<CALL:6>DL1ABC<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<MY_GRIDSQUARE:4>JO90<EOR>").await;
    assert_eq!((r.records, r.imported, r.duplicates.len()), (1, 1, 0));
    let q = lb.qsos().await.unwrap().remove(0);
    assert_eq!(q.call, "DL1ABC");
    assert_eq!(q.qso_time, "2024-05-01T18:30:00Z");
    assert_eq!(q.band.as_deref(), Some("20M"));
    assert_eq!(q.mode, "CW");
    assert_eq!(q.profile_id, Some(p.id));
    assert_eq!(q.station.text("my_grid"), Some("JO90"));
    assert!(q.is_overridden("my_grid"));
    assert_eq!(q.station.text("station_call"), Some("SP9XYZ"), "pozostałe pola z Profilu");
    assert!(!q.is_overridden("station_call"));
}

#[tokio::test]
async fn operator_z_pliku() {
    let (mut lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    lb.choose_operator(Some("SQ9OPR")).await.unwrap();
    import(&lb, &p, "<CALL:6>DL1ABC<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<OPERATOR:6>SP9ABC<EOR>\n<CALL:6>DL2ABC<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<EOR>").await;
    let qsos = lb.qsos().await.unwrap();
    assert_eq!(qsos[0].operator.as_deref(), Some("SP9ABC"));
    assert_eq!(qsos[1].operator, None, "bez pola OPERATOR QSO jest bez operatora");
}

#[tokio::test]
async fn ponowny_import_tego_samego_pliku() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let text = format!("{REKORD}<CALL:5>SP9AB<QSO_DATE:8>20240501<TIME_ON:4>1900<FREQ:5>7.030<MODE:2>CW<EOR>");
    assert_eq!(import(&lb, &p, &text).await.imported, 2);
    let r = import(&lb, &p, &text).await;
    assert_eq!((r.imported, r.duplicates.len()), (0, 2));
    assert_eq!(lb.qsos().await.unwrap().len(), 2);
}

/// Rekord z DL1ABC z 2026-12-20 o podanym `TIME_ON`.
fn o_czasie(time: &str, band: &str, mode: &str) -> String {
    format!("<CALL:6>DL1ABC<QSO_DATE:8>20261220<TIME_ON:{}>{time}<BAND:{}>{band}<MODE:{}>{mode}<EOR>\n", time.len(), band.len(), mode.len())
}

/// exact-adif-duplicates 1.2 i 2.1: import kolejnych plików do jednego logu; wynik ostatniego to
/// liczba nowych QSO i duplikaty (numer rekordu, pochodzenie).
async fn importy(files: &[&[&str]]) -> (u64, Vec<(usize, DuplicateOf)>) {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let mut last = Default::default();
    for times in files {
        let text: String = times.iter().map(|t| o_czasie(t, "20m", "CW")).collect();
        last = import(&lb, &p, &text).await;
    }
    (last.imported, last.duplicates.into_iter().map(|d| (d.record, d.of)).collect())
}

fn w_logu(time: &str) -> DuplicateOf {
    DuplicateOf::Log { qso_time: format!("2026-12-20T{time}Z") }
}

#[tokio::test]
async fn duplikat_ma_ten_sam_czas() {
    use DuplicateOf::Record;
    // „Dwa bliskie QSO w pliku” i „Bliskie QSO w logu”; ta sama minuta z sekundami to za mało.
    assert_eq!(importy(&[&["123000", "123300", "123001"]]).await, (3, vec![]));
    assert_eq!(importy(&[&["123000"], &["123001"]]).await, (1, vec![]));
    assert_eq!(importy(&[&["183000", "183000"]]).await, (1, vec![(2, Record(1))]));
    // „Rekord bez sekund”: wystarcza minuta, ale nie sąsiednia.
    assert_eq!(importy(&[&["183042"], &["1830", "1831"]]).await, (1, vec![(1, w_logu("18:30:42"))]));
    assert_eq!(importy(&[&["183059"], &["1831", "1829"]]).await, (2, vec![]));
    // „Rekord bez sekund wcześniej w pliku”, w obu kolejnościach.
    assert_eq!(importy(&[&["1830", "183042"]]).await, (1, vec![(2, Record(1))]));
    assert_eq!(importy(&[&["183042", "1830"]]).await, (1, vec![(2, Record(1))]));
    // Czas `183000` w pliku jest dokładny, więc 18:30:42 to inne QSO.
    assert_eq!(importy(&[&["183000", "183042"]]).await, (2, vec![]));
    // Kilka pasujących QSO: najpierw równy czas, potem najwcześniejsze.
    assert_eq!(importy(&[&["183020", "183010"], &["1830"]]).await, (0, vec![(1, w_logu("18:30:10"))]));
    assert_eq!(importy(&[&["1829", "183020", "183000"], &["183020", "1830"]]).await, (0, vec![(1, w_logu("18:30:20")), (2, w_logu("18:30:00"))]));
}

#[tokio::test]
async fn inne_pasmo_i_emisja_to_nie_duplikat() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let text = [o_czasie("1830", "20m", "CW"), o_czasie("1830", "40m", "CW"), o_czasie("1830", "20m", "SSB")].concat();
    let r = import(&lb, &p, &text).await;
    assert_eq!((r.imported, r.duplicates.len()), (3, 0));
}

/// exact-adif-duplicates 2.1: „Duplikat QSO z logu” i „Duplikat w pliku” z danymi rekordu.
#[tokio::test]
async fn dane_pominietych_duplikatow() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    import(&lb, &p, &o_czasie("183042", "20m", "CW")).await;
    let text = [o_czasie("1900", "20m", "CW"), o_czasie("1830", "20m", "CW"), o_czasie("190015", "20m", "CW")].concat();
    let r = import(&lb, &p, &text).await;
    let duplicate = |record, time: &str, has_seconds, of| Duplicate {
        record,
        call: "DL1ABC".into(),
        band: Some("20M".into()),
        mode: "CW".into(),
        qso_time: format!("2026-12-20T{time}Z"),
        has_seconds,
        of,
    };
    assert_eq!(r.imported, 1);
    assert_eq!(
        r.duplicates,
        [duplicate(2, "18:30:00", false, w_logu("18:30:42")), duplicate(3, "19:00:15", true, DuplicateOf::Record(1))]
    );
}

#[tokio::test]
async fn duplikat_z_istniejacym_qso_bez_pasma() {
    // QSO zapisane w New QSO z samą częstotliwością: pasmo do porównania wynika z niej.
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let q = save(&lb, "DL1ABC").await;
    let (date, time) = (q.qso_time[..10].replace('-', ""), q.qso_time[11..19].replace(':', ""));
    let r = import(&lb, &p, &format!("<CALL:6>DL1ABC<QSO_DATE:8>{date}<TIME_ON:6>{time}<BAND:3>20M<MODE:2>CW<EOR>")).await;
    assert_eq!((r.imported, r.duplicates.len()), (0, 1));
}

#[tokio::test]
async fn rekord_bez_emisji() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let text = "<CALL:5>SP9AA<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<EOR>\n\
                <CALL:5>SP9AB<QSO_DATE:8>20240501<TIME_ON:4>1831<BAND:3>20m<EOR>\n\
                <CALL:5>SP9AC<QSO_DATE:8>20240501<TIME_ON:4>1832<BAND:3>20m<MODE:3>SSB<EOR>";
    let r = import(&lb, &p, text).await;
    assert_eq!(r.imported, 2);
    assert_eq!(r.rejected, vec![(2, Reject::NoMode)]);
    assert_eq!(lb.qsos().await.unwrap().len(), 2);
}

#[tokio::test]
async fn emisja_z_submode_i_pasmo_z_czestotliwosci() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    import(&lb, &p, "<CALL:5>SP9AA<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:4>MFSK<SUBMODE:3>FT4<EOR>\n\
                     <CALL:5>SP9AB<QSO_DATE:8>20240501<TIME_ON:4>1830<FREQ:6>7.0125<MODE:2>CW<EOR>").await;
    let qsos = lb.qsos().await.unwrap();
    assert_eq!(qsos[0].mode, "FT4");
    assert_eq!((qsos[1].freq_hz, qsos[1].band.as_deref()), (Some(7_012_500), Some("40M")));
}

#[tokio::test]
async fn pola_dodatkowe_w_raporcie() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let text = "<CALL:5>SP9AA<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<NOTES:3>tnx<MY_RIG:3>KX2<EOR>\n\
                <CALL:5>SP9AB<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<NOTES:2>73<EOR>\n\
                <CALL:5>SP9AC<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<NOTES:3>Bez<EOR>";
    let r = import(&lb, &p, text).await;
    assert_eq!(r.extra_fields.into_iter().collect::<Vec<_>>(), vec![("MY_RIG".into(), 1), ("NOTES".into(), 2)], "tylko z zaimportowanych QSO");
}

#[tokio::test]
async fn niepoprawny_lokator_z_pliku() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let r = import(&lb, &p, "<CALL:6>DL1ABC<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<GRIDSQUARE:3>JO9<EOR>").await;
    assert_eq!(r.extra_fields.get("GRIDSQUARE"), Some(&1));
    let q = lb.qsos().await.unwrap().remove(0);
    assert_eq!(q.grid, None);
    assert_eq!(lb.adif_extra(q.id).await.unwrap(), vec![Field { name: "GRIDSQUARE".into(), value: "JO9".into() }]);
}

#[tokio::test]
async fn import_do_nieistniejacego_profilu() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let err = lb.import_adif(&parse(REKORD.as_bytes()).unwrap(), oxilog_core::ImportProfile::Profile(uuid::Uuid::now_v7()), None).await.unwrap_err();
    assert!(matches!(err, Error::ProfileNotFound), "{err:?}");
}

#[tokio::test]
async fn blad_zapisu_w_polowie_paczki_zostawia_log_bez_zmian() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let rec = |id, call: &str| QsoRecord {
        id,
        profile_id: Some(p.id),
        qso_time: "2024-05-01T18:30:00Z".into(),
        operator: None,
        qso: NewQso { call: call.into(), band: Some("20M".into()), mode: "CW".into(), ..Default::default() },
        qsl: Default::default(),
        upload: Default::default(),
        card_sent: Default::default(),
        adif_extra: None,
    };
    let id = uuid::Uuid::now_v7();
    // Trzeci rekord ma ten sam identyfikator co pierwszy: zapis kończy się błędem bazy.
    let batch = vec![rec(id, "SP9AA"), rec(uuid::Uuid::now_v7(), "SP9AB"), rec(id, "SP9AC")];
    assert!(matches!(lb.import_qsos(batch, None).await.unwrap_err(), Error::Db(_)));
    assert!(lb.qsos().await.unwrap().is_empty());
    // Niepoprawne QSO w paczce: nic nie jest zapisywane.
    let mut bad = rec(uuid::Uuid::now_v7(), "SP9AD");
    bad.qso.mode = " ".into();
    assert!(matches!(lb.import_qsos(vec![rec(uuid::Uuid::now_v7(), "SP9AE"), bad], None).await, Err(Error::Validation { field: "mode", .. })));
    assert!(lb.qsos().await.unwrap().is_empty());
    assert_eq!(lb.import_qsos(vec![rec(uuid::Uuid::now_v7(), "SP9AF")], None).await.unwrap(), 1);
}

// ---- Pola dodatkowe i Edycja QSO (2.1) ----

#[tokio::test]
async fn edycja_qso_z_polami_dodatkowymi() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    import(&lb, &p, "<CALL:6>DL1ABC<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<NOTES:3>tnx<EOR>").await;
    let q = lb.qsos().await.unwrap().remove(0);
    let mut e = q.to_edit();
    e.rst_rcvd = Some("579".into());
    let q = lb.edit_qso(q.id, e).await.unwrap();
    assert_eq!(q.rst_rcvd.as_deref(), Some("579"));
    assert_eq!(lb.adif_extra(q.id).await.unwrap(), vec![Field { name: "NOTES".into(), value: "tnx".into() }]);
}

// ---- Eksport (2.3) ----

#[tokio::test]
async fn eksport_po_filtrze() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    import(&lb, &p, "<CALL:5>SP9AA<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<EOR>\n\
                     <CALL:5>SP9AB<QSO_DATE:8>20240501<TIME_ON:4>1831<BAND:3>40m<MODE:2>CW<EOR>\n\
                     <CALL:5>SP9AC<QSO_DATE:8>20240501<TIME_ON:4>1832<BAND:3>40m<MODE:2>CW<EOR>").await;
    // Okno Log z filtrem 40M: aplikacja podaje identyfikatory widocznych QSO.
    let ids: Vec<_> = lb.qso_rows().await.unwrap().into_iter().filter(|r| r.band.as_deref() == Some("40M")).map(|r| r.id).collect();
    let a = export(&lb, Some(&ids)).await;
    let calls: Vec<_> = a.records.iter().map(|r| get(r, "CALL").unwrap()).collect();
    assert_eq!(calls, ["SP9AB", "SP9AC"]);
    assert!(a.records.iter().all(|r| get(r, "BAND") == Some("40m")));
    assert_eq!(export(&lb, None).await.records.len(), 3);
    assert_eq!(get(&a.header, "PROGRAMID"), Some("OxiLog"));
    assert_eq!(get(&a.header, "ADIF_VER"), Some("3.1.5"));
}

/// Scenariusz „Import imienia” (adif-exchange, add-callbook-lookup).
#[tokio::test]
async fn import_imienia() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let r = import(&lb, &p, "<CALL:6>DL1ABC<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<NAME:4>Hans<QTH:6>Berlin<EOR>").await;
    let q = lb.qsos().await.unwrap().remove(0);
    assert_eq!((q.name.as_deref(), q.qth.as_deref()), (Some("Hans"), Some("Berlin")));
    assert!(r.extra_fields.is_empty(), "NAME i QTH nie są polami dodatkowymi: {:?}", r.extra_fields);
    assert!(lb.adif_extra(q.id).await.unwrap().is_empty());
}

/// Scenariusz „Eksport imienia”.
#[tokio::test]
async fn eksport_imienia() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    lb.save_qso(NewQso { name: Some("Hans".into()), ..qso("DL1ABC") }).await.unwrap();
    let a = export(&lb, None).await;
    assert_eq!(get(&a.records[0], "NAME"), Some("Hans"));
    assert_eq!(get(&a.records[0], "QTH"), None);
}

#[tokio::test]
async fn import_i_eksport() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    import(&lb, &p, "<CALL:6>DL1ABC<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<NAME:4>Hans<COMMENT:7>tnx QSO<EOR>").await;
    let a = export(&lb, None).await;
    assert_eq!(get(&a.records[0], "NAME"), Some("Hans"));
    assert_eq!(get(&a.records[0], "COMMENT"), Some("tnx QSO"));
    assert_eq!(get(&a.records[0], "STATION_CALLSIGN"), Some("SP9XYZ"), "wartości efektywne pól stacji");
}

#[tokio::test]
async fn eksport_do_pliku() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    import(&lb, &p, REKORD).await;
    let path = std::env::temp_dir().join(format!("oxilog-test-{}.adi", uuid::Uuid::now_v7()));
    let progress = std::sync::atomic::AtomicU64::new(0);
    assert_eq!(lb.export_adif_file(None, &path, Some(&progress)).await.unwrap(), 1);
    assert_eq!(progress.into_inner(), 1);
    let a = parse(&std::fs::read(&path).unwrap()).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(get(&a.records[0], "CALL"), Some("DL1ABC"));
    let bad = std::env::temp_dir().join("brak-katalogu-oxilog").join("x.adi");
    assert!(matches!(lb.export_adif_file(None, &bad, None).await, Err(Error::Io(_))));
}

/// Plik z kilkunastoma rodzajami pól: każde pole wraca z tą samą wartością; częstotliwość,
/// pasmo, emisja i czas (`TIME_ON` z sekundami) mają to samo znaczenie w zapisie kanonicznym.
#[tokio::test]
async fn wymiana_bez_utraty_danych() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ"), ("my_grid", "JO82")]).await;
    let text = "Eksport z innego programu\n<ADIF_VER:5>3.1.4<PROGRAMID:5>Inny <EOH>\n\
        <CALL:6>DL1ABC<QSO_DATE:8>20240501<TIME_ON:4>1830<FREQ:6>14.025<BAND:3>20m<MODE:2>CW\
        <RST_SENT:3>599<RST_RCVD:3>579<GRIDSQUARE:6>JO62QM<NAME:4>Hans<QTH:6>Berlin<COMMENT:7>tnx QSO\
        <QSL_SENT:1>Y<QSL_SENT_VIA:1>B<CONTEST_ID:8>CQ-WW-CW<STX:2>15<SRX_STRING:2>14<DXCC:3>230<CQZ:2>14\
        <SOTA_REF:9>DM/BW-001<TX_PWR:3>100<MY_GRIDSQUARE:4>JO90<MY_LAT:11>N050 03.900<OPERATOR:6>SP9ABC\
        <LOTW_QSL_RCVD:1>Y<LOTW_QSLRDATE:8>20240601<APP_INNY_X:3>abc<GRIDSQUARE_EXT:2>AB<EOR>\n\
        <CALL:6>OK1XYZ<QSO_DATE:8>20240502<TIME_ON:6>070000<FREQ:5>7.074<MODE:4>MFSK<SUBMODE:3>FT4\
        <GRIDSQUARE:3>JO9<NOTES:13>linia1\nlinia2<EOR>\n";
    import(&lb, &p, text).await;
    let original = parse(text.as_bytes()).unwrap();
    let exported = export(&lb, None).await;
    assert_eq!(exported.records.len(), 2);
    for (orig, exp) in original.records.iter().zip(&exported.records) {
        for f in orig {
            let got = get(exp, &f.name);
            match f.name.as_str() {
                "FREQ" => assert_eq!(got.map(|v| v.parse::<f64>().unwrap()), Some(f.value.parse::<f64>().unwrap()), "FREQ"),
                "BAND" | "MODE" | "SUBMODE" => assert_eq!(got.map(str::to_uppercase), Some(f.value.to_uppercase()), "{}", f.name),
                "TIME_ON" => assert_eq!(got.map(|v| &v[..4]), Some(&f.value[..4]), "TIME_ON"),
                _ => assert_eq!(got, Some(f.value.as_str()), "pole {}", f.name),
            }
        }
        // Pole BAND wynika z częstotliwości także tam, gdzie go nie było.
        assert!(get(exp, "BAND").is_some());
    }
}

#[tokio::test]
async fn eksport_pol_zawodow_z_qso_i_profilu() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ"), ("contest_id", "SP-DX")]).await;
    lb.save_qso(NewQso {
        stx: Some(12),
        srx: Some(24),
        stx_string: Some("A".into()),
        srx_string: Some("B".into()),
        state: Some("K".into()),
        dxcc: oxilog_core::model::DxccFields { cqz: Some(15), ..Default::default() },
        ..qso("DL1ABC")
    }).await.unwrap();

    let result = export(&lb, None).await;
    for (field, value) in [
        ("STX", "12"), ("SRX", "24"), ("STX_STRING", "A"), ("SRX_STRING", "B"),
        ("CQZ", "15"), ("STATE", "K"), ("CONTEST_ID", "SP-DX"),
    ] {
        assert_eq!(get(&result.records[0], field), Some(value), "{field}");
    }
}

/// Pomiar z zadania 2.3: `cargo test -p oxilog-core --release --test adif_exchange -- --ignored --nocapture`.
#[tokio::test]
#[ignore]
async fn pomiar_importu_i_eksportu_100000_qso() {
    use std::fmt::Write;
    use std::time::Instant;
    let tmp = TempLog::new();
    let log = oxilog_core::Log::create_sqlite(&tmp.0).await.unwrap();
    let mut lb = Logbook::new(log, false);
    let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    let mut text = String::from("<EOH>\n");
    for i in 0..100_000u32 {
        let (d, s) = (i / 1440, i % 1440);
        let call = format!("DL{}ABC", i % 10_000);
        let date = format!("2024{:02}{:02}", 1 + d % 12, 1 + d % 28);
        let _ = writeln!(
            text,
            "<CALL:{}>{call}<QSO_DATE:8>{date}<TIME_ON:4>{:02}{:02}<FREQ:6>14.025<MODE:2>CW<RST_SENT:3>599<RST_RCVD:3>579<NAME:4>Hans<QTH:6>Berlin<EOR>",
            call.len(),
            s / 60,
            s % 60
        );
    }
    let t = Instant::now();
    let adif = parse(text.as_bytes()).unwrap();
    let parsed = t.elapsed();
    let t = Instant::now();
    let r = lb.import_adif(&adif, oxilog_core::ImportProfile::Profile(p.id), None).await.unwrap();
    let imported = t.elapsed();
    let path = std::env::temp_dir().join(format!("oxilog-test-{}.adi", uuid::Uuid::now_v7()));
    let t = Instant::now();
    let n = lb.export_adif_file(None, &path, None).await.unwrap();
    let exported = t.elapsed();
    let size = std::fs::metadata(&path).unwrap().len();
    let _ = std::fs::remove_file(&path);
    println!(
        "plik {:.1} MB: odczyt {parsed:?}; import {} QSO ({} duplikatów) {imported:?}; eksport {n} QSO ({:.1} MB) {exported:?}",
        text.len() as f64 / 1e6,
        r.imported,
        r.duplicates.len(),
        size as f64 / 1e6
    );
    lb.close().await;
}

/// add-qso-space-weather 2.1: `SFI`, `K_INDEX` i `A_INDEX` w polach QSO, wartość spoza zakresu
/// jako pole dodatkowe, import bez pól bez wartości, Edycja QSO zachowuje wartości.
#[tokio::test]
async fn pogoda_kosmiczna_w_imporcie_eksporcie_i_edycji() {
    use oxilog_core::model::SolarIndices;
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let text = "<CALL:6>DL1ABC<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<SFI:3>145<K_INDEX:1>3<A_INDEX:2>12<EOR>\n\
                <CALL:6>DL2ABC<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<K_INDEX:2>12<EOR>\n\
                <CALL:6>DL3ABC<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<EOR>";
    let r = import(&lb, &p, text).await;
    assert_eq!(r.imported, 3);
    assert_eq!(r.extra_fields.into_iter().collect::<Vec<_>>(), vec![("K_INDEX".into(), 1)], "tylko wartość spoza zakresu");
    let qso = |qsos: &[oxilog_core::model::Qso], call: &str| qsos.iter().find(|q| q.call == call).unwrap().clone();
    let qsos = lb.qsos().await.unwrap();
    assert_eq!(qso(&qsos, "DL1ABC").solar, SolarIndices { sfi: Some(145), k_index: Some(3), a_index: Some(12) });
    assert_eq!(qso(&qsos, "DL2ABC").solar, SolarIndices::default());
    assert_eq!(qso(&qsos, "DL3ABC").solar, SolarIndices::default(), "import nie dopisuje wartości");

    let adif = export(&lb, None).await;
    let rec = |call: &str| adif.records.iter().find(|r| get(r, "CALL") == Some(call)).unwrap().clone();
    let first = rec("DL1ABC");
    assert_eq!((get(&first, "SFI"), get(&first, "K_INDEX"), get(&first, "A_INDEX")), (Some("145"), Some("3"), Some("12")));
    assert_eq!(get(&rec("DL2ABC"), "K_INDEX"), Some("12"), "pole dodatkowe wraca w eksporcie");
    let third = rec("DL3ABC");
    assert_eq!((get(&third, "SFI"), get(&third, "K_INDEX"), get(&third, "A_INDEX")), (None, None, None));

    let q = qso(&qsos, "DL1ABC");
    let mut e = q.to_edit();
    e.name = Some("Hans".into());
    let q = lb.edit_qso(q.id, e).await.unwrap();
    assert_eq!(q.name.as_deref(), Some("Hans"));
    assert_eq!(q.solar, SolarIndices { sfi: Some(145), k_index: Some(3), a_index: Some(12) }, "Edycja QSO zachowuje wartości");
}

/// accept-dxcc-zero, „DXCC 0 w ADIF”: zero w kolumnie i raz w eksporcie, brak pola zostaje brakiem,
/// a niepoprawna wartość polem dodatkowym.
#[tokio::test]
async fn dxcc_zero_w_imporcie_i_eksporcie() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let rec = |call: &str, extra: &str| format!("<CALL:{}>{call}<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW{extra}<EOR>\n", call.len());
    let text = [rec("SV1KMK/MM", "<DXCC:1>0<CONT:2>??"), rec("DL1ABC", ""), rec("DL2ABC", "<DXCC:4>1000")].concat();
    let r = import(&lb, &p, &text).await;
    assert_eq!(r.extra_fields.into_iter().collect::<Vec<_>>(), vec![("CONT".into(), 1), ("DXCC".into(), 1)]);
    let qsos = lb.qsos().await.unwrap();
    let adif = export(&lb, None).await;
    for (call, dxcc, exported) in [("SV1KMK/MM", Some(0), vec!["0"]), ("DL1ABC", None, vec![]), ("DL2ABC", None, vec!["1000"])] {
        let q = qsos.iter().find(|q| q.call == call).unwrap();
        assert_eq!((q.dxcc.dxcc, q.dxcc.cont.as_deref()), (dxcc, None), "{call}");
        let r = adif.records.iter().find(|r| get(r, "CALL") == Some(call)).unwrap();
        assert_eq!(r.iter().filter(|f| f.name == "DXCC").map(|f| f.value.as_str()).collect::<Vec<_>>(), exported, "{call}");
    }
}

// ---- COUNTRY (remove-qso-country 1.3) ----

/// Rekordy z `COUNTRY`: z numerem DXCC, bez niego i z numerem kraju skreślonego (81).
#[tokio::test]
async fn country_pomijane_w_imporcie_i_eksporcie() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let rec = |call: &str, extra: &str| format!("<CALL:6>{call}<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW{extra}<COUNTRY:7>GERMANY<EOR>\n");
    let r = import(&lb, &p, &[rec("DL1ABC", "<DXCC:3>230"), rec("DL2ABC", ""), rec("DL3ABC", "<DXCC:2>81")].concat()).await;
    assert_eq!(r.imported, 3);
    assert!(r.extra_fields.is_empty(), "raport nie wymienia COUNTRY: {:?}", r.extra_fields);
    let dxcc = |a: &oxilog_core::adif::Adif| a.records.iter().map(|r| get(r, "DXCC").map(str::to_owned)).collect::<Vec<_>>();
    let a = export(&lb, None).await;
    assert_eq!(dxcc(&a), [Some("230".into()), None, Some("81".into())]);
    assert!(a.records.iter().all(|r| get(r, "COUNTRY").is_none()));
    // Przeliczenie uzupełnia kraj ze znaku tylko tam, gdzie numeru nie było.
    let cty = oxilog_core::dxcc::CtyList::parse(include_str!("../testdata/cty.csv")).unwrap();
    assert_eq!(lb.recalc_dxcc(&cty).await.unwrap().filled, 1);
    assert_eq!(dxcc(&export(&lb, None).await), [Some("230".into()), Some("230".into()), Some("81".into())]);
}

/// add-lotw-qso-details 1.2: `CNTY` z kolumny QSO, nie z pól dodatkowych.
#[tokio::test]
async fn hrabstwo_w_imporcie_i_eksporcie() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let r = import(&lb, &p, "<CALL:4>W1AW<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<CNTY:11>CT,HARTFORD<EOR>\n<CALL:5>K1ABC<QSO_DATE:8>20240501<TIME_ON:4>1831<BAND:3>20m<MODE:2>CW<EOR>").await;
    assert!(r.extra_fields.is_empty(), "{:?}", r.extra_fields);
    let qsos = lb.qsos().await.unwrap();
    assert_eq!((qsos[0].cnty.as_deref(), qsos[1].cnty.as_deref()), (Some("CT,HARTFORD"), None));
    let a = export(&lb, None).await;
    assert_eq!((get(&a.records[0], "CNTY"), get(&a.records[1], "CNTY")), (Some("CT,HARTFORD"), None));
}

// ---- Moc i nieobsługiwane dane stacji (trim-station-fields 2.1) ----

fn rekord(extra: &[(&str, &str)]) -> String {
    let fields: String = extra.iter().map(|(n, v)| format!("<{n}:{}>{v}", v.len())).collect();
    REKORD.replace("<EOR>", &format!("{fields}<EOR>"))
}

/// Scenariusze „Import i eksport mocy” i „Moc tekstem”; wartość z pól dodatkowych znika, gdy
/// użytkownik wpisze moc.
#[tokio::test]
async fn moc_w_adif() {
    for (value, power) in [("5.5", Some(5.5)), ("0", Some(0.0)), ("QRP", None), ("-5", None), ("inf", None)] {
        let (lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
        let r = import(&lb, &p, &rekord(&[("TX_PWR", value)])).await;
        assert_eq!((r.imported, r.warnings.len()), (1, 0));
        assert_eq!(r.extra_fields.contains_key("TX_PWR"), power.is_none(), "{value}");
        let q = lb.qsos().await.unwrap().remove(0);
        assert_eq!(q.tx_pwr, power, "{value}");
        assert!(q.overridden.is_empty());
        assert_eq!(get(&export(&lb, None).await.records[0], "TX_PWR"), Some(value));

        let q = lb.edit_qso(q.id, oxilog_core::QsoEdit { tx_pwr: Some(10.0), ..q.to_edit() }).await.unwrap();
        assert_eq!(get(&export(&lb, None).await.records[0], "TX_PWR"), Some("10"));
        lb.edit_qso(q.id, oxilog_core::QsoEdit { tx_pwr: None, ..q.to_edit() }).await.unwrap();
        assert_eq!(get(&export(&lb, None).await.records[0], "TX_PWR"), None, "{value} nie wraca po wyczyszczeniu mocy");
    }
}

/// Scenariusze „Sprzęt i współrzędne z innego programu” i „Różny sprzęt w jednym profilu”.
#[tokio::test]
async fn nieobslugiwane_dane_stacji() {
    const FIELDS: [(&str, &str); 5] =
        [("MY_RIG", "IC-7300"), ("MY_ANTENNA", "Dipole"), ("MY_LAT", "N050 03.900"), ("MY_LON", "E019 56.400"), ("MY_ALTITUDE", "219")];
    let lb = logbook().await;
    let mut all = vec![("STATION_CALLSIGN", "SP9XYZ")];
    all.extend(FIELDS);
    let text = rekord(&all) + &rekord(&[("STATION_CALLSIGN", "SP9XYZ"), ("MY_RIG", "KX2")]).replace("DL1ABC", "DL2ABC");
    let r = lb.import_adif(&parse(text.as_bytes()).unwrap(), oxilog_core::ImportProfile::Auto, None).await.unwrap();
    assert_eq!((r.imported, r.profiles_created), (2, 1));
    let names: Vec<_> = r.extra_fields.keys().map(String::as_str).collect();
    assert_eq!(names, ["MY_ALTITUDE", "MY_ANTENNA", "MY_LAT", "MY_LON", "MY_RIG"]);
    let out = export(&lb, None).await;
    let rec = |call: &str| out.records.iter().find(|r| get(r, "CALL") == Some(call)).unwrap();
    for (name, value) in FIELDS {
        assert_eq!(get(rec("DL1ABC"), name), Some(value));
    }
    assert_eq!(get(rec("DL2ABC"), "MY_RIG"), Some("KX2"));
}
