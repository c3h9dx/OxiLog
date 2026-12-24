//! Import ADIF w trybie Auto i do wskazanego profilu (enforce-qso-profile-fields, 3.1–3.4).

mod common;
use common::*;
use oxilog_core::adif::{PROFILE_NAME_FIELD, get, parse};
use oxilog_core::model::{ImportItem, QsoRecord};
use oxilog_core::{Error, ImportProfile, Logbook, NewQso};

/// 16 pól stacji: pole ADIF, wartość bazowa i wartość różna.
const STATION: [(&str, &str, &str); 16] = [
    ("STATION_CALLSIGN", "SP9XYZ", "SP9XYZ/P"),
    ("CONTEST_ID", "SP-DX", "CQ-WW-CW"),
    ("MY_GRIDSQUARE", "JO90", "JO91"),
    ("MY_VUCC_GRIDS", "JO90,JO91", "JO90,JO91,KO00,KO01"),
    ("MY_CITY", "Krakow", "Tarnow"),
    ("MY_DXCC", "269", "230"),
    ("MY_CQ_ZONE", "15", "14"),
    ("MY_ITU_ZONE", "28", "27"),
    ("MY_STATE", "K", "D"),
    ("MY_CNTY", "KR", "TA"),
    ("MY_SOTA_REF", "SP/BZ-001", "SP/BZ-002"),
    ("MY_POTA_REF", "SP-0001", "SP-0002"),
    ("MY_WWFF_REF", "SPFF-0001", "SPFF-0002"),
    ("MY_IOTA", "EU-001", "EU-002"),
    ("MY_SIG", "WCA", "ILLW"),
    ("MY_SIG_INFO", "SP-00123", "SP-00124"),
];

/// Rekord ADIF z łącznością `call` w minucie `minute` i polami stacji `fields`.
fn record(call: &str, minute: u32, fields: &[(&str, &str)]) -> String {
    let mut out = format!("<CALL:{}>{call}<QSO_DATE:8>20240501<TIME_ON:4>18{minute:02}<BAND:3>20m<MODE:2>CW", call.len());
    for (name, value) in fields {
        out.push_str(&format!("<{name}:{}>{value}", value.len()));
    }
    out.push_str("<EOR>\n");
    out
}

fn base() -> Vec<(&'static str, &'static str)> {
    STATION.iter().map(|(name, value, _)| (*name, *value)).collect()
}

async fn import(lb: &Logbook, target: ImportProfile, text: &str) -> oxilog_core::Result<oxilog_core::adif::ImportSummary> {
    lb.import_adif(&parse(text.as_bytes()).unwrap(), target, None).await
}

async fn counts(lb: &Logbook) -> (usize, usize) {
    (lb.profiles().await.unwrap().len(), lb.qsos().await.unwrap().len())
}

/// 3.1 i 3.2: Auto w logu bez profili; każde z 16 pól różnicuje profil, rekordy z tym samym
/// nowym kluczem dzielą jeden profil, a duplikat i ponowienie niczego nie tworzą.
#[tokio::test]
async fn auto_dopasowanie_po_16_polach() {
    let lb = logbook().await;
    let mut text = record("DL0ABC", 0, &base());
    for (i, (name, _, other)) in STATION.iter().enumerate() {
        let fields: Vec<_> = base().into_iter().map(|(n, v)| if n == *name { (n, *other) } else { (n, v) }).collect();
        text.push_str(&record(&format!("DL{}ABC", i + 1), i as u32 + 1, &fields));
    }
    // Ten sam nowy klucz co pierwszy rekord i duplikat pierwszego rekordu w pliku.
    text.push_str(&record("OK1ABC", 30, &base()));
    text.push_str(&record("DL0ABC", 0, &base()));
    let r = import(&lb, ImportProfile::Auto, &text).await.unwrap();
    assert_eq!((r.imported, r.duplicates.len(), r.profiles_created, r.auto), (18, 1, 17, true));
    assert!(r.warnings.is_empty());
    assert_eq!(counts(&lb).await, (17, 18));

    let profiles = lb.profiles().await.unwrap();
    let names: Vec<_> = profiles.iter().map(|p| p.name.as_str()).collect();
    assert!(["SP-DX", "SP-DX SP9XYZ JO90 2", "SP-DX SP9XYZ/P JO90", "CQ-WW-CW"].iter().all(|n| names.contains(n)), "{names:?}");
    for q in lb.qsos().await.unwrap() {
        assert!(q.profile_id.is_some() && q.overridden.is_empty(), "{} dziedziczy z profilu: {:?}", q.call, q.overridden);
    }
    // Ponowienie importu: same duplikaty, bez nowych profili.
    let r = import(&lb, ImportProfile::Auto, &text).await.unwrap();
    assert_eq!((r.imported, r.profiles_created), (0, 0));
    assert_eq!(counts(&lb).await, (17, 18));
}

/// 3.2: brak pola ma znaczenie (brak kontra wartość, brak kontra brak), moc nie uczestniczy
/// w dopasowaniu, a z dwóch zgodnych profili wybierany jest pierwszy według identyfikatora.
#[tokio::test]
async fn auto_brak_wartosci_moc_i_dwa_profile() {
    let lb = logbook().await;
    let pota = profile(&lb, "POTA", &[("station_call", "SP9XYZ"), ("my_pota_ref", "SP-0001")]).await;
    let first = profile(&lb, "Dom", &[("station_call", "SP9XYZ")]).await;
    let second = profile(&lb, "Dom kopia", &[("station_call", "SP9XYZ")]).await;
    assert!(first.id < second.id);

    // Dwa QSO bez referencji POTA: nie pasują do profilu z referencją, pasują do „Dom”.
    let text = record("DL1ABC", 1, &[("STATION_CALLSIGN", "SP9XYZ"), ("TX_PWR", "5")]) + &record("DL2ABC", 2, &[("STATION_CALLSIGN", "SP9XYZ"), ("TX_PWR", "100")]);
    let r = import(&lb, ImportProfile::Auto, &text).await.unwrap();
    assert_eq!((r.imported, r.profiles_created), (2, 0));
    let qsos = lb.qsos().await.unwrap();
    assert!(qsos.iter().all(|q| q.profile_id == Some(first.id)), "pierwszy z dwóch zgodnych profili");
    let power: Vec<_> = qsos.iter().map(|q| (q.call.as_str(), q.tx_pwr, q.overridden.len())).collect();
    assert_eq!(power, [("DL1ABC", Some(5.0), 0), ("DL2ABC", Some(100.0), 0)], "moc z rekordu");
    assert_eq!(lb.profile(pota.id).await.unwrap().station.text("my_pota_ref"), Some("SP-0001"));

    // Wartość przy pustym polu profilu: nowy profil.
    let r = import(&lb, ImportProfile::Auto, &record("DL3ABC", 3, &[("STATION_CALLSIGN", "SP9XYZ"), ("MY_POTA_REF", "SP-0002")])).await.unwrap();
    assert_eq!(r.profiles_created, 1);
}

/// 3.3: rekord bez STATION_CALLSIGN (także pusty, także duplikat) odrzuca cały plik Auto bez
/// zmian w logu; ten sam plik przechodzi ze wskazanym profilem.
#[tokio::test]
async fn auto_bez_znaku_stacji_odrzuca_plik() {
    let lb = logbook().await;
    let good = record("DL1ABC", 1, &[("STATION_CALLSIGN", "SP9NEW")]);
    for last in [
        record("DL2ABC", 2, &[("OPERATOR", "SP9OP")]),
        record("DL2ABC", 2, &[("STATION_CALLSIGN", " ")]),
        record("DL1ABC", 1, &[("OPERATOR", "SP9OP")]),
    ] {
        let text = good.clone() + &last;
        let err = import(&lb, ImportProfile::Auto, &text).await.unwrap_err();
        assert!(matches!(&err, Error::MissingStationCall { records } if *records == [2]), "{err:?}");
        assert_eq!(counts(&lb).await, (0, 0), "bez profili i QSO");
    }
    // Brakujące i puste pole w kilku rekordach: wszystkie numery w kolejności z pliku.
    let text = record("DL2ABC", 2, &[]) + &good + &record("DL3ABC", 3, &[("STATION_CALLSIGN", " ")]) + &good + &record("DL4ABC", 4, &[]);
    let err = import(&lb, ImportProfile::Auto, &text).await.unwrap_err();
    assert!(matches!(&err, Error::MissingStationCall { records } if *records == [1, 3, 5]), "{err:?}");
    assert_eq!(counts(&lb).await, (0, 0), "bez profili i QSO");
    let dom = profile(&lb, "Dom", &[("station_call", "SP9XYZ")]).await;
    let text = good + &record("DL2ABC", 2, &[("OPERATOR", "SP9OP")]);
    let r = import(&lb, ImportProfile::Profile(dom.id), &text).await.unwrap();
    assert_eq!((r.imported, r.profiles_created), (2, 0));
    let no_call = lb.qsos().await.unwrap().into_iter().find(|q| q.call == "DL2ABC").unwrap();
    assert_eq!(no_call.station.text("station_call"), Some("SP9XYZ"), "znak stacji ze wskazanego profilu");
}

/// 3.3: błąd zapisu po utworzeniu profilu wycofuje profil i QSO.
#[tokio::test]
async fn blad_zapisu_wycofuje_profil() {
    let lb = logbook().await;
    let rec = |id, call: &str| ImportItem {
        auto: true,
        profile_name: None,
        record: QsoRecord {
            id,
            profile_id: None,
            qso_time: "2024-05-01T18:30:00Z".into(),
            operator: None,
            qso: NewQso { call: call.into(), band: Some("20M".into()), mode: "CW".into(), overrides: station(&[("station_call", "SP9NEW")]), ..Default::default() },
            qsl: Default::default(),
            upload: Default::default(),
            card_sent: Default::default(),
            adif_extra: None,
        },
    };
    let id = uuid::Uuid::now_v7();
    let err = lb.import_items(vec![rec(id, "DL1ABC"), rec(id, "DL2ABC")], None).await.unwrap_err();
    assert!(matches!(err, Error::Db(_)), "{err:?}");
    assert_eq!(counts(&lb).await, (0, 0));
}

/// 3.4: wskazany profil: tylko różne, podane dane stacji są nadpisaniami (wartości surowe
/// i efektywne, eksport), z ostrzeżeniem tylko dla zapisanych różnic pól stacji.
#[tokio::test]
async fn wskazany_profil_zapisuje_roznice() {
    let mut lb = logbook().await;
    let dom = profile(&lb, "Dom", &[("station_call", "SP9XYZ"), ("my_grid", "JO82"), ("my_city", "Krakow")]).await;
    lb.set_active_profile(dom.id).await.unwrap();
    let text = record("DL1ABC", 1, &[("STATION_CALLSIGN", "SP9XYZ"), ("MY_GRIDSQUARE", "JO90"), ("MY_SIG", "WCA"), ("MY_RIG", "IC7300"), ("TX_PWR", "50")])
        + &record("DL2ABC", 2, &[("STATION_CALLSIGN", "SP9XYZ"), ("MY_GRIDSQUARE", "JO82")])
        + &record("DL1ABC", 1, &[("MY_GRIDSQUARE", "JO91")]);
    let r = import(&lb, ImportProfile::Profile(dom.id), &text).await.unwrap();
    assert_eq!((r.imported, r.duplicates.len(), r.profiles_created, r.auto), (2, 1, 0, false));
    assert_eq!(
        r.warnings,
        [
            "ADIF import: record 1, profile Dom, MY_GRIDSQUARE: profile JO82, imported JO90",
            "ADIF import: record 1, profile Dom, MY_SIG: profile none, imported WCA",
        ],
        "bez ostrzeżeń dla zgodnych pól, mocy, sprzętu i duplikatu"
    );

    let qsos = lb.qsos().await.unwrap();
    let diff = qsos.iter().find(|q| q.call == "DL1ABC").unwrap();
    assert_eq!(diff.overridden.iter().copied().collect::<Vec<_>>(), ["my_grid", "my_sig"]);
    assert_eq!((diff.station.text("my_grid"), diff.station.text("my_city")), (Some("JO90"), Some("Krakow")));
    let same = qsos.iter().find(|q| q.call == "DL2ABC").unwrap();
    assert!(same.overridden.is_empty());

    // Zmiana profilu nie zmienia wyjątku; eksport ma wartość efektywną.
    lb.edit_profile(dom.id, "Dom", station(&[("station_call", "SP9XYZ"), ("my_grid", "JO83")]), oxilog_core::Confirm::Yes { affected: 2 }).await.unwrap();
    let mut out = Vec::new();
    lb.export_adif(None, &mut out, None).await.unwrap();
    let exported = parse(&out).unwrap();
    let grids: Vec<_> = exported.records.iter().map(|r| (get(r, "CALL").unwrap(), get(r, "MY_GRIDSQUARE").unwrap())).collect();
    assert!(grids.contains(&("DL1ABC", "JO90")) && grids.contains(&("DL2ABC", "JO83")), "{grids:?}");
}

/// name-import-profiles-by-contest 1.1: nazwa zawodów z definicji albo sam identyfikator,
/// przy zajętej nazwie znak i lokator, na końcu numer; QSO spoza zawodów jak dotąd.
#[tokio::test]
async fn nazwa_profilu_z_zawodow() {
    let lb = logbook().await;
    let names = [("CQ-WW-CW".to_owned(), "CQ WW DX CW".to_owned())].into();
    let home = [("STATION_CALLSIGN", "SP9ABC"), ("MY_GRIDSQUARE", "JO90")];
    let away = [("STATION_CALLSIGN", "SP9ABC/P"), ("MY_GRIDSQUARE", "JO91")];
    let with = |station: &[(&'static str, &'static str)], more: &[(&'static str, &'static str)]| [station, more].concat();
    let text = [
        with(&home, &[("CONTEST_ID", "cq-ww-cw")]),
        with(&home, &[("CONTEST_ID", "SAC-CW")]),
        with(&away, &[("CONTEST_ID", "CQ-WW-CW")]),
        with(&home, &[("CONTEST_ID", "CQ-WW-CW"), ("MY_CITY", "Krakow")]),
        with(&home, &[("CONTEST_ID", "CQ-WW-CW"), ("MY_CITY", "Tarnow")]),
        with(&home, &[]),
        // Ten sam zestaw co pierwszy: bez nowego profilu.
        with(&home, &[("CONTEST_ID", "CQ-WW-CW")]),
    ]
    .iter()
    .enumerate()
    .map(|(i, fields)| record(&format!("DL{i}ABC"), i as u32, fields))
    .collect::<String>();
    let r = lb.import_adif_named(&parse(text.as_bytes()).unwrap(), ImportProfile::Auto, &names, None).await.unwrap();
    assert_eq!((r.imported, r.profiles_created), (7, 6));
    let mut profiles: Vec<_> = lb.profiles().await.unwrap().into_iter().map(|p| p.name).collect();
    profiles.sort();
    assert_eq!(
        profiles,
        ["CQ WW DX CW", "CQ WW DX CW SP9ABC JO90", "CQ WW DX CW SP9ABC JO90 2", "CQ WW DX CW SP9ABC/P JO91", "SAC-CW", "SP9ABC JO90"]
    );
    let first = lb.qsos().await.unwrap().into_iter().find(|q| q.call == "DL0ABC").unwrap();
    let named = lb.profile(first.profile_id.unwrap()).await.unwrap();
    assert_eq!((named.name.as_str(), first.station.text("contest_id")), ("CQ WW DX CW", Some("CQ-WW-CW")));
}

// ---- Nazwa Profilu QSO w pliku (add-adif-profile-name) ----

/// Rekord ze stacją SP9XYZ, lokatorem `grid` i nazwą profilu `name`.
fn named(call: &str, minute: u32, grid: &str, name: &str) -> String {
    record(call, minute, &[("STATION_CALLSIGN", "SP9XYZ"), ("MY_GRIDSQUARE", grid), (PROFILE_NAME_FIELD, name)])
}

/// Profile jako (nazwa, lokator), w kolejności identyfikatorów.
async fn profile_grids(lb: &Logbook) -> Vec<(String, String)> {
    let mut profiles = lb.profiles().await.unwrap();
    profiles.sort_by_key(|p| p.id);
    profiles.into_iter().map(|p| (p.name, p.station.text("my_grid").unwrap_or_default().to_owned())).collect()
}

async fn profile_of(lb: &Logbook, call: &str) -> uuid::Uuid {
    lb.qsos().await.unwrap().into_iter().find(|q| q.call == call).unwrap().profile_id.unwrap()
}

fn owned(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect()
}

/// „Zawody z dwóch lat”; rekord bez nazwy trafia do pierwszego profilu o tych danych.
#[tokio::test]
async fn auto_zawody_z_dwoch_lat() {
    let lb = logbook().await;
    let text = named("DL1ABC", 1, "JO90", "SP DX 2025")
        + &named("DL2ABC", 2, "JO90", "SP DX 2026")
        + &named("DL3ABC", 3, "JO90", " SP DX 2025 ")
        + &named("DL4ABC", 4, "JO90", "");
    let r = import(&lb, ImportProfile::Auto, &text).await.unwrap();
    assert_eq!((r.imported, r.profiles_created), (4, 2));
    assert!(r.extra_fields.is_empty(), "{:?}", r.extra_fields);
    assert_eq!(profile_grids(&lb).await, owned(&[("SP DX 2025", "JO90"), ("SP DX 2026", "JO90")]));
    for (call, name) in [("DL1ABC", "SP DX 2025"), ("DL2ABC", "SP DX 2026"), ("DL3ABC", "SP DX 2025"), ("DL4ABC", "SP DX 2025")] {
        assert_eq!(lb.profile(profile_of(&lb, call).await).await.unwrap().name, name, "{call}");
    }
}

/// „Istniejący profil o tej samej nazwie i danych”, „Rekord bez nazwy”, „Te same dane pod inną
/// nazwą” (także inną wielkością liter) i „Ta sama nazwa i inne dane”.
#[tokio::test]
async fn auto_nazwa_i_istniejace_profile() {
    let lb = logbook().await;
    let dom = profile(&lb, "Dom", &[("station_call", "SP9XYZ"), ("my_grid", "JO82")]).await;
    let text = named("DL1ABC", 1, "JO82", "Dom") + &record("DL2ABC", 2, &[("STATION_CALLSIGN", "SP9XYZ"), ("MY_GRIDSQUARE", "JO82")]);
    let r = import(&lb, ImportProfile::Auto, &text).await.unwrap();
    assert_eq!((r.imported, r.profiles_created), (2, 0));
    assert_eq!((profile_of(&lb, "DL1ABC").await, profile_of(&lb, "DL2ABC").await), (dom.id, dom.id));

    let text = named("DL3ABC", 3, "JO82", "dom") + &named("DL4ABC", 4, "JO90", "Dom") + &named("DL5ABC", 5, "JO90", "Dom");
    let r = import(&lb, ImportProfile::Auto, &text).await.unwrap();
    assert_eq!((r.imported, r.profiles_created), (3, 2));
    assert_eq!(profile_of(&lb, "DL4ABC").await, profile_of(&lb, "DL5ABC").await);
    // Następny plik z zajętą nazwą i tymi samymi danymi: bez kolejnej kopii.
    let r = import(&lb, ImportProfile::Auto, &named("DL6ABC", 6, "JO90", "Dom")).await.unwrap();
    assert_eq!((r.imported, r.profiles_created), (1, 0));
    assert_eq!(profile_of(&lb, "DL6ABC").await, profile_of(&lb, "DL4ABC").await);
    assert_eq!(profile_grids(&lb).await, owned(&[("Dom", "JO82"), ("dom", "JO82"), ("Dom", "JO90")]));
    assert_eq!(lb.profile(dom.id).await.unwrap(), dom, "istniejący profil bez zmian");
}

async fn exported(lb: &Logbook, ids: Option<&[uuid::Uuid]>) -> Vec<Vec<oxilog_core::adif::Field>> {
    let mut out = Vec::new();
    lb.export_adif(ids, &mut out, None).await.unwrap();
    parse(&out).unwrap().records
}

/// „Wskazany profil”: nazwa z pliku pominięta, bez pola dodatkowego i ostrzeżenia, a eksport ma
/// nazwę profilu z logu.
#[tokio::test]
async fn wskazany_profil_pomija_nazwe_z_pliku() {
    let lb = logbook().await;
    let dom = profile(&lb, "Dom", &[("station_call", "SP9XYZ"), ("my_grid", "JO90")]).await;
    let r = import(&lb, ImportProfile::Profile(dom.id), &named("DL1ABC", 1, "JO90", "SP DX 2025")).await.unwrap();
    assert_eq!((r.imported, r.profiles_created, r.warnings.len()), (1, 0, 0));
    assert!(r.extra_fields.is_empty(), "{:?}", r.extra_fields);
    assert_eq!(profile_of(&lb, "DL1ABC").await, dom.id);
    let names: Vec<_> = exported(&lb, None).await[0].iter().filter(|f| f.name == PROFILE_NAME_FIELD).map(|f| f.value.clone()).collect();
    assert_eq!(names, ["Dom"]);
}

/// „Eksport QSO z profilem i bez profilu”: polskie litery z długością w bajtach, cały log
/// i wybrane QSO; rekord dla serwisów (`from_qso`) nie ma nazwy.
#[tokio::test]
async fn eksport_nazwy_profilu() {
    let lb = logbook().await;
    let gory = profile(&lb, "Góry Świętokrzyskie", &[("station_call", "SP9XYZ")]).await;
    let rec = |call: &str, profile_id| QsoRecord {
        id: uuid::Uuid::now_v7(),
        profile_id,
        qso_time: "2024-05-01T18:30:00Z".into(),
        operator: None,
        qso: NewQso { call: call.into(), band: Some("20M".into()), mode: "CW".into(), ..Default::default() },
        qsl: Default::default(),
        upload: Default::default(),
        card_sent: Default::default(),
        adif_extra: None,
    };
    let (with, without) = (rec("DL1ABC", Some(gory.id)), rec("DL2ABC", None));
    let id = with.id;
    lb.import_qsos(vec![with, without], None).await.unwrap();

    let all = exported(&lb, None).await;
    let name = |call: &str| get(all.iter().find(|r| get(r, "CALL") == Some(call)).unwrap(), PROFILE_NAME_FIELD);
    assert_eq!((name("DL1ABC"), name("DL2ABC")), (Some("Góry Świętokrzyskie"), None));
    let mut out = Vec::new();
    lb.export_adif(Some(&[id]), &mut out, None).await.unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains(&format!("<{PROFILE_NAME_FIELD}:{}>Góry Świętokrzyskie", "Góry Świętokrzyskie".len())), "{text}");

    let q = lb.qso(id).await.unwrap();
    assert!(oxilog_core::adif::from_qso(&q).iter().all(|f| f.name != PROFILE_NAME_FIELD));
}
