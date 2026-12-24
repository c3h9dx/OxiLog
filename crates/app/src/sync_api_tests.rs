//! Format synchronizacji (add-log-sync-network 2.1).

use super::*;
use serde_json::{Value as Json, json};

/// Sprawdza `data` ze schematem `name` z `docs/sync-api.json`.
pub(crate) fn assert_schema(name: &str, data: &Json) {
    let api: Json = serde_json::from_str(include_str!("../../../docs/sync-api.json")).unwrap();
    let schema = json!({ "$ref": format!("#/components/schemas/{name}"), "components": api["components"] });
    let validator = jsonschema::draft202012::new(&schema).unwrap();
    let errors: Vec<String> = validator.iter_errors(data).map(|e| format!("{}: {e}", e.instance_path())).collect();
    assert!(errors.is_empty(), "{name}: {errors:?}");
}

/// Profil z wartością każdego pola stacji.
pub(crate) fn full_profile() -> QsoProfile {
    let mut station = StationValues::new();
    for (i, f) in STATION_FIELDS.iter().enumerate() {
        match f.ty {
            FieldType::Text if f.column == "my_grid" => station.set(f.column, "KN09AB"),
            FieldType::Text if f.column == "my_vucc_grids" => Ok(()),
            FieldType::Text => station.set(f.column, format!("X{i}").as_str()),
            FieldType::Integer => station.set(f.column, i as i64),
        }
        .unwrap();
    }
    QsoProfile { id: Uuid::now_v7(), name: "SOTA SP/BZ-001 żółć".into(), locked: true, station }
}

/// QSO z wartością każdego pola.
pub(crate) fn full_qso(profile: &QsoProfile) -> QsoRecord {
    let s = |v: &str| Some(v.to_owned());
    let rcvd = |d: &str| Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: s(d) };
    let sent = |c, d: &str| SentState { code: Some(c), date: s(d) };
    QsoRecord {
        id: Uuid::now_v7(),
        profile_id: Some(profile.id),
        qso_time: "2026-12-20T12:30:00Z".into(),
        operator: s("SP9ABC"),
        qso: NewQso {
            call: "DL1ABC".into(),
            freq_hz: Some(14_025_000),
            band: s("20M"),
            mode: "CW".into(),
            rst_sent: s("599"),
            rst_rcvd: s("579"),
            stx_string: s("15"),
            srx_string: s("14"),
            stx: Some(1),
            srx: Some(2),
            state: s("CT"),
            cnty: s("CT,HARTFORD"),
            grid: s("JO80"),
            name: s("Hans"),
            qth: s("Berlin"),
            comment: s("tnx \"QSO\"\n73"),
            tx_pwr: Some(5.5),
            solar: SolarIndices { sfi: Some(145), k_index: Some(3), a_index: Some(12) },
            prop: Propagation { prop_mode: s("SAT"), sat_name: s("RS-44"), band_rx: s("2M"), freq_rx: Some(145_950_000), vucc_grids: s("JO80,JO81") },
            refs: ContactedRefs { sota_ref: s("DM/BW-001"), pota_ref: s("DE-0001"), wwff_ref: s("DLFF-0001"), iota: s("EU-042") },
            dxcc: DxccFields { dxcc: Some(230), cont: s("EU"), cqz: Some(14), ituz: Some(28) },
            overrides: StationValues::new().with("my_grid", "KN09AC").unwrap().with("my_sig", "WCA").unwrap(),
        },
        qsl: Confirmations { lotw: rcvd("20261221"), eqsl: rcvd("20261222"), card: rcvd("20261223") },
        upload: UploadStatus { lotw: sent('Y', "20261220"), eqsl: sent('I', "20261220"), clublog: sent('M', "20261220") },
        card_sent: CardSent { state: CardState::Sent, date: s("20261221"), via: Some(CardVia::Bureau), manager: s("SP9ZZ") },
        adif_extra: encode_fields(&[Field { name: "NOTES".into(), value: "żółć".into() }, Field { name: "APP_X".into(), value: "1".into() }]),
    }
}

fn empty_qso() -> QsoRecord {
    QsoRecord {
        id: Uuid::now_v7(),
        profile_id: None,
        qso_time: "2026-12-20T12:40:00Z".into(),
        operator: None,
        qso: NewQso { call: "OK1ABC".into(), band: Some("40M".into()), mode: "SSB".into(), ..Default::default() },
        qsl: Default::default(),
        upload: Default::default(),
        card_sent: Default::default(),
        adif_extra: None,
    }
}

fn to_json<T: Serialize>(v: &T) -> Json {
    serde_json::from_slice(&encode(v)).unwrap()
}

#[test]
fn migawka_tam_i_z_powrotem() {
    let p = full_profile();
    let log = LogSnapshot { profiles: vec![p.clone()], qsos: vec![full_qso(&p), empty_qso()] };
    let data = encode(&Snapshot::from(&log));
    assert_schema("Snapshot", &serde_json::from_slice(&data).unwrap());
    assert_eq!(LogSnapshot::from(decode::<Snapshot>(&data).unwrap()), log);

    // Pełne QSO ma wartość w każdym polu, więc żadne nie ginie w zamianie.
    let full = to_json(&Snapshot::from(&log))["qsos"][0].clone();
    let empty: Vec<_> = full.as_object().unwrap().iter().filter(|(_, v)| v.is_null()).map(|(k, _)| k).collect();
    assert!(empty.is_empty(), "{empty:?}");
}

/// Usunięcie każdego pola na każdym poziomie i dodanie nieznanego daje błąd z wersją nadawcy.
#[test]
fn brakujace_i_nieznane_pole() {
    fn walk<T: DeserializeOwned>(root: &Json, path: &str, checked: &mut usize) {
        let node = root.pointer(path).unwrap();
        let bad = |change: &dyn Fn(&mut Json), what: &str| {
            let mut data = root.clone();
            change(data.pointer_mut(path).unwrap());
            let e = decode::<T>(data.to_string().as_bytes()).err().unwrap_or_else(|| panic!("przyjęto {path}: {what}"));
            if !(path.is_empty() && what == "version") {
                assert_eq!(e.version.as_deref(), Some("9.9.9"), "{path}: {what}");
            }
        };
        match node {
            Json::Object(o) => {
                bad(&|n| _ = n.as_object_mut().unwrap().insert("nowe_pole".into(), Json::Null), "nowe pole");
                for key in o.keys() {
                    bad(&|n| _ = n.as_object_mut().unwrap().remove(key), key);
                    *checked += 1;
                    walk::<T>(root, &format!("{path}/{key}"), checked);
                }
            }
            Json::Array(a) if !a.is_empty() => walk::<T>(root, &format!("{path}/0"), checked),
            _ => {}
        }
    }
    let p = full_profile();
    let mut log = to_json(&Snapshot::from(&LogSnapshot { profiles: vec![p.clone()], qsos: vec![full_qso(&p)] }));
    log["version"] = "9.9.9".into();
    let mut checked = 0;
    walk::<Snapshot>(&log, "", &mut checked);
    assert!(checked > 90, "{checked}");

    let question = ProfileQuestion { kind: QuestionKind::Copy, master: p.clone(), slave: p.clone() };
    let mut send = to_json(&SendProfiles { version: VERSION.into(), profiles: vec![(&p).into()], approved: vec![(&question).into()] });
    assert_schema("SendProfiles", &send);
    send["version"] = "9.9.9".into();
    walk::<SendProfiles>(&send, "", &mut checked);

    let diff = ProfileDiff { id: p.id, name: p.name.clone(), differences: vec![FieldDiff { field: "MY_GRIDSQUARE".into(), master: Some("KN09AB".into()), slave: None }] };
    let mut problem = to_json(&Problem { profiles: vec![(&diff).into()], questions: vec![(&question).into()], ..Problem::new(ProblemType::ProfilesDiffer, "") });
    assert_schema("Problem", &problem);
    problem["version"] = "9.9.9".into();
    walk::<Problem>(&problem, "", &mut checked);
}

#[test]
fn niepoprawne_wartosci_pol_stacji() {
    let good = to_json(&Profile::from(&full_profile()));
    assert!(decode::<Profile>(good.to_string().as_bytes()).is_ok());
    for (column, value) in [("my_grid", json!("kn09ab")), ("my_dxcc", json!("269")), ("my_city", json!(5)), ("my_state", json!("")), ("my_rig", json!("KX2"))] {
        let mut data = good.clone();
        data["station"][column] = value;
        let e = decode::<Profile>(data.to_string().as_bytes()).unwrap_err();
        assert!(e.detail.contains(column), "{e:?}");
    }
}

/// constrain-adif-columns 3.5: litera każdego stanu potwierdzenia; „Nieznany stan”.
#[test]
fn stany_potwierdzen() {
    use oxilog_core::model::QslRcvd;
    let p = full_profile();
    for state in QslRcvd::ALL {
        let mut q = full_qso(&p);
        for c in [&mut q.qsl.lotw, &mut q.qsl.eqsl, &mut q.qsl.card] {
            *c = Confirmation { rcvd: state, date: c.date.take().filter(|_| state == QslRcvd::Yes) };
        }
        let log = LogSnapshot { profiles: vec![p.clone()], qsos: vec![q] };
        let json = to_json(&Snapshot::from(&log));
        assert_schema("Snapshot", &json);
        assert_eq!(json["qsos"][0]["lotw_qsl_rcvd"], json!(state.code().to_string()));
        assert_eq!(LogSnapshot::from(decode::<Snapshot>(json.to_string().as_bytes()).unwrap()), log);
    }
    let good = to_json(&Snapshot::from(&LogSnapshot { profiles: vec![p.clone()], qsos: vec![full_qso(&p)] }));
    for column in ["lotw_qsl_rcvd", "eqsl_qsl_rcvd", "qsl_rcvd"] {
        for bad in [json!("X"), json!("y"), json!(true), json!(null)] {
            let mut data = good.clone();
            data["qsos"][0][column] = bad;
            assert!(decode::<Snapshot>(data.to_string().as_bytes()).is_err(), "{column}");
        }
    }
}

/// trim-station-fields 4.2: moc jest wymaganym polem QSO, a nie stacji.
#[test]
fn moc_w_qso() {
    let p = full_profile();
    let good = to_json(&Snapshot::from(&LogSnapshot { profiles: vec![p.clone()], qsos: vec![full_qso(&p)] }));
    assert_eq!(good["qsos"][0]["tx_pwr"], json!(5.5));
    let refused = |change: &dyn Fn(&mut Json)| {
        let mut data = good.clone();
        change(&mut data);
        decode::<Snapshot>(data.to_string().as_bytes()).is_err()
    };
    assert!(refused(&|d| _ = d["qsos"][0].as_object_mut().unwrap().remove("tx_pwr")));
    assert!(refused(&|d| d["qsos"][0]["tx_pwr"] = json!("5")));
    assert!(refused(&|d| d["profiles"][0]["station"]["tx_pwr"] = json!(5)));
}

/// add-qsl-card-sending 3.1: stan karty jest zawsze literą, a wartości spoza listy są odrzucane.
#[test]
fn wlasna_karta_w_qso() {
    let good = to_json(&Snapshot::from(&LogSnapshot { profiles: vec![], qsos: vec![empty_qso()] }));
    assert_eq!((&good["qsos"][0]["qsl_sent"], &good["qsos"][0]["qsl_sent_via"]), (&json!("N"), &Json::Null));
    let accepted = |column: &str, value: Json| {
        let mut data = good.clone();
        data["qsos"][0][column] = value;
        let ok = decode::<Snapshot>(data.to_string().as_bytes()).is_ok();
        if ok {
            assert_schema("Snapshot", &data);
        }
        ok
    };
    for (column, ok, bad) in [
        ("qsl_sent", vec![json!("N"), json!("R"), json!("Q"), json!("Y"), json!("I")], vec![Json::Null, json!("q"), json!("X"), json!("")]),
        ("qsl_sent_via", vec![json!("B"), json!("D"), json!("E"), Json::Null], vec![json!("M"), json!("b"), json!("")]),
    ] {
        for v in ok {
            assert!(accepted(column, v.clone()), "{column} {v}");
        }
        for v in bad {
            assert!(!accepted(column, v.clone()), "{column} {v}");
        }
    }
}

/// Opis zna każdy rodzaj błędu i każdą kolumnę stacji.
#[test]
fn opis_openapi_kompletny() {
    let api: Json = serde_json::from_str(include_str!("../../../docs/sync-api.json")).unwrap();
    let schemas = &api["components"]["schemas"];
    let kinds: Vec<&str> = schemas["Problem"]["properties"]["type"]["enum"].as_array().unwrap().iter().filter_map(Json::as_str).collect();
    assert_eq!(kinds, ProblemType::ALL.map(|t| t.describe().0));
    let columns: std::collections::BTreeSet<&str> = schemas["Station"]["properties"].as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(columns, STATION_FIELDS.iter().map(|f| f.column).collect());
    assert_eq!(api["paths"].as_object().unwrap().len(), 3);
}
