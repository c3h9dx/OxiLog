//! Scenariusze ze specyfikacji `qso-logging`.

mod common;
use common::*;
use oxilog_core::model::ContactedRefs;
use oxilog_core::{Confirm, Error, Invalid, NewQso, QsoEdit, Value};

async fn z_profilem(pairs: &[(&str, &str)]) -> (oxilog_core::Logbook, oxilog_core::QsoProfile) {
    let mut lb = logbook().await;
    let p = profile(&lb, "Dom", pairs).await;
    lb.set_active_profile(p.id).await.unwrap();
    (lb, p)
}

// ---- Zapis QSO (6.1) ----

#[tokio::test]
async fn zapis_kompletnego_qso() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let before = oxilog_core::time::now_utc();
    let q = lb
        .save_qso(NewQso {
            call: "dl1abc".into(),
            freq_hz: Some(14_025_000),
            mode: "cw".into(),
            rst_sent: Some("599".into()),
            rst_rcvd: Some("579".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    let after = oxilog_core::time::now_utc();
    assert_eq!(q.call, "DL1ABC");
    assert_eq!(q.freq_hz, Some(14_025_000));
    assert_eq!(q.mode, "CW");
    assert_eq!(q.rst_sent.as_deref(), Some("599"));
    assert_eq!(q.rst_rcvd.as_deref(), Some("579"));
    assert!(before <= q.qso_time && q.qso_time <= after, "czas UTC chwili zapisu: {}", q.qso_time);
    assert!(q.qso_time.ends_with('Z'));
    assert_eq!(lb.qsos().await.unwrap(), vec![q]);
}

/// add-manual-qso-time 1.1: czas podany przez operatora.
#[tokio::test]
async fn zapis_z_podanym_czasem() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let now = oxilog_core::time::parse_utc(&oxilog_core::time::now_utc()).unwrap();
    let ahead = |secs| oxilog_core::time::format_utc(now + secs);
    for time in ["1986-12-20T18:45:00Z".to_owned(), ahead(4 * 60)] {
        assert_eq!(lb.save_qso_at(qso("DL1ABC"), Some(time.clone())).await.unwrap().qso_time, time);
    }
    let before = lb.qsos().await.unwrap();
    for (time, expected) in [
        ("2026-02-30T18:45:00Z".to_owned(), Invalid::NotAUtcTime),
        ("2026-12-20 18:45".to_owned(), Invalid::NotAUtcTime),
        (String::new(), Invalid::NotAUtcTime),
        (ahead(3600), Invalid::InFuture),
    ] {
        let err = lb.save_qso_at(qso("DL2ABC"), Some(time.clone())).await.unwrap_err();
        assert!(matches!(err, Error::Validation { field: oxilog_core::field::QSO_TIME, kind } if kind == expected), "{time}: {err:?}");
    }
    assert_eq!(lb.qsos().await.unwrap(), before, "log bez zmian");
}

#[tokio::test]
async fn brak_znaku_korespondenta() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let err = lb.save_qso(qso("  ")).await.unwrap_err();
    assert!(matches!(err, Error::Validation { field: "call", kind: Invalid::Required }), "{err:?}");
    assert!(lb.qsos().await.unwrap().is_empty());
}

#[tokio::test]
async fn wymagane_pasmo_lub_czestotliwosc_i_emisja() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let mut q = qso("DL1ABC");
    q.freq_hz = None;
    assert!(matches!(lb.save_qso(q.clone()).await, Err(Error::Validation { field: "band_or_freq", kind: Invalid::Required })));
    q.band = Some("20m".into());
    assert_eq!(lb.save_qso(q.clone()).await.unwrap().band.as_deref(), Some("20M"));
    q.mode = String::new();
    assert!(matches!(lb.save_qso(q).await, Err(Error::Validation { field: "mode", kind: Invalid::Required })));
}

// ---- Dziedziczenie i nadpisywanie (6.2) ----

#[tokio::test]
async fn qso_dziedziczy_referencje() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ/P"), ("my_sota_ref", "SP/BZ-001")]).await;
    let q = save(&lb, "DL1ABC").await;
    assert_eq!(q.station.text("my_sota_ref"), Some("SP/BZ-001"));
    assert!(!q.is_overridden("my_sota_ref"));

    // Wartość pozostaje powiązana z profilem, a nie skopiowana.
    let mut st = p.station.clone();
    st.set("my_sota_ref", "SP/BZ-003").unwrap();
    lb.edit_profile(p.id, &p.name, st, Confirm::Yes { affected: 1 }).await.unwrap();
    assert_eq!(lb.qso(q.id).await.unwrap().station.text("my_sota_ref"), Some("SP/BZ-003"));
}

#[tokio::test]
async fn nadpisanie_lokatora() {
    let (lb, p) = z_profilem(&[("station_call", "SP9XYZ"), ("my_grid", "KN09ab")]).await;
    let mut q = qso("DL1ABC");
    q.overrides.set("my_grid", "KN09ac").unwrap();
    // Ręczny zapis odrzuca pole chronione; wyjątek pochodzi z importu.
    assert!(matches!(lb.save_qso(q.clone()).await, Err(Error::Validation { field: "my_grid", kind: Invalid::ProtectedByProfile })));
    let q = save_imported(&lb, q).await;
    assert_eq!(q.station.text("my_grid"), Some("KN09AC"));
    assert_eq!(lb.profile(p.id).await.unwrap().station.text("my_grid"), Some("KN09AB"));

    // Nadpisana wartość nie zmienia się przy edycji profilu.
    let mut st = p.station.clone();
    st.set("my_grid", "JO90AA").unwrap();
    lb.edit_profile(p.id, &p.name, st, Confirm::No).await.unwrap();
    assert_eq!(lb.qso(q.id).await.unwrap().station.text("my_grid"), Some("KN09AC"));
}

/// trim-station-fields 1.2: „Nadpisanie mocy”, „Moc wpisana przy QSO”, „Poprawka mocy w Edycji
/// QSO”, „Niepoprawna moc” i „Moc przy operacjach na profilu”.
#[tokio::test]
async fn moc_w_qso() {
    let (mut lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let low = lb.save_qso(NewQso { tx_pwr: Some(10.0), ..qso("DL1ABC") }).await.unwrap();
    let next = save(&lb, "DL2ABC").await;
    assert_eq!((low.tx_pwr, next.tx_pwr), (Some(10.0), None));
    assert!(low.overridden.is_empty());

    let q = lb.edit_qso(low.id, QsoEdit { tx_pwr: Some(5.5), ..low.to_edit() }).await.unwrap();
    assert_eq!((q.tx_pwr, q.profile_id, q.overridden.is_empty()), (Some(5.5), Some(p.id), true));
    for bad in [-5.0, f64::NAN, f64::INFINITY] {
        let invalid = |r: oxilog_core::Result<oxilog_core::Qso>| matches!(r, Err(Error::Validation { field: "tx_pwr", kind: Invalid::OutOfRange }));
        assert!(invalid(lb.save_qso(NewQso { tx_pwr: Some(bad), ..qso("DL3ABC") }).await));
        assert!(invalid(lb.edit_qso(q.id, QsoEdit { tx_pwr: Some(bad), ..q.to_edit() }).await));
    }
    assert_eq!(lb.qsos().await.unwrap().len(), 2);

    lb.restore_profile_data(p.id, Confirm::No).await.unwrap();
    assert_eq!(lb.qso(q.id).await.unwrap().tx_pwr, Some(5.5));
    lb.delete_profile(p.id, oxilog_core::DeleteMode::KeepQsos, Confirm::No).await.unwrap();
    let q = lb.qso(q.id).await.unwrap();
    assert_eq!((q.tx_pwr, q.profile_id), (Some(5.5), None));
    let q = lb.edit_qso(q.id, QsoEdit { tx_pwr: None, ..q.to_edit() }).await.unwrap();
    assert_eq!(q.tx_pwr, None);
}

#[tokio::test]
async fn rozroznienie_pol_w_podgladzie_qso() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ"), ("my_grid", "KN09AB")]).await;
    let mut q = qso("DL1ABC");
    q.overrides.set("my_grid", "KN09AC").unwrap();
    let q = save_imported(&lb, q).await;
    let q = lb.qso(q.id).await.unwrap();
    assert_eq!(q.station.text("station_call"), Some("SP9XYZ"));
    assert_eq!(q.station.text("my_grid"), Some("KN09AC"));
    assert!(q.is_overridden("my_grid"));
    assert!(!q.is_overridden("station_call"));
}

// ---- Pola stacji tylko do odczytu ----

/// enforce-qso-profile-fields 1.2: w QSO z profilem pól chronionych nie da się nadpisać ani
/// cofnąć ich wyjątku; edycja raportu zachowuje wyjątek z importu, a QSO bez profilu
/// pozostaje edytowalne.
#[tokio::test]
async fn pola_chronione_w_pojedynczym_qso() {
    let (mut lb, p) = z_profilem(&[("station_call", "SP9XYZ"), ("my_grid", "KN09AB")]).await;
    let protected = |r: oxilog_core::Result<oxilog_core::Qso>| matches!(r, Err(Error::Validation { kind: Invalid::ProtectedByProfile, .. }));
    let q = save(&lb, "DL1ABC").await;
    assert!(protected(lb.set_qso_override(q.id, "my_grid", "KN09AC").await));
    assert!(protected(lb.set_qso_override(q.id, "station_call", "SP9XYZ/P").await));

    // Wyjątek z importu zostaje po edycji raportu i nie da się go cofnąć ręcznie.
    let imported = save_imported(&lb, NewQso { overrides: station(&[("my_grid", "JO90")]), ..qso("DL2ABC") }).await;
    assert!(protected(lb.clear_qso_override(imported.id, "my_grid").await));
    let edited = lb.edit_qso(imported.id, QsoEdit { rst_rcvd: Some("559".into()), ..imported.to_edit() }).await.unwrap();
    assert_eq!((edited.station.text("my_grid"), edited.is_overridden("my_grid")), (Some("JO90"), true));
    assert_eq!(edited.rst_rcvd.as_deref(), Some("559"));

    // Zmiana profilu: QSO bez wyjątku dziedziczy nowy lokator, wyjątek zostaje.
    let st = station(&[("station_call", "SP9XYZ"), ("my_grid", "KN09AD")]);
    lb.edit_profile(p.id, &p.name, st, Confirm::Yes { affected: 1 }).await.unwrap();
    assert_eq!(lb.qso(q.id).await.unwrap().station.text("my_grid"), Some("KN09AD"));
    assert_eq!(lb.qso(imported.id).await.unwrap().station.text("my_grid"), Some("JO90"));

    // QSO bez profilu: pola własnej stacji edytowalne.
    lb.delete_profile(p.id, oxilog_core::DeleteMode::KeepQsos, Confirm::Yes { affected: 2 }).await.unwrap();
    let free = lb.set_qso_override(q.id, "my_grid", "JO91").await.unwrap();
    assert_eq!(free.station.text("my_grid"), Some("JO91"));
}

/// trim-station-fields 1.1: żadnego z 16 pól nie da się nadpisać w QSO z profilem, ani w nowym,
/// ani w zapisanym; „Inny program z profilu”.
#[tokio::test]
async fn zadnego_pola_stacji_nie_da_sie_nadpisac() {
    let (mut lb, p) = z_profilem(&[("station_call", "SP9XYZ"), ("my_sig", "wca"), ("my_sig_info", "SP-00123")]).await;
    let q = save(&lb, "DL1ABC").await;
    assert_eq!((q.station.text("my_sig"), q.station.text("my_sig_info")), (Some("WCA"), Some("SP-00123")));
    assert!(q.overridden.is_empty());
    for f in oxilog_core::station_fields::STATION_FIELDS {
        let value = match f.ty {
            oxilog_core::station_fields::FieldType::Integer => Value::Integer(5),
            _ if f.column == "my_vucc_grids" => "KN09,KN19".into(),
            _ => "KN09".into(),
        };
        let refused = |r: oxilog_core::Result<oxilog_core::Qso>| {
            matches!(r, Err(Error::Validation { field, kind: Invalid::ProtectedByProfile }) if field == f.column)
        };
        let overrides = oxilog_core::StationValues::new().with(f.column, value.clone()).unwrap();
        assert!(refused(lb.save_qso(NewQso { overrides, ..qso("DL2ABC") }).await), "{}", f.column);
        assert!(refused(lb.set_qso_override(q.id, f.column, value).await), "{}", f.column);
        assert!(refused(lb.clear_qso_override(q.id, f.column).await), "{}", f.column);
    }
    assert_eq!(lb.qso(q.id).await.unwrap(), q);

    // Bez profilu to zwykłe pole: można je też wyczyścić.
    lb.delete_profile(p.id, oxilog_core::DeleteMode::KeepQsos, Confirm::No).await.unwrap();
    assert_eq!(lb.clear_qso_override(q.id, "my_sig").await.unwrap().station.text("my_sig"), None);
}

// ---- Lokator korespondenta (add-workspace) -------------------------------------------

#[tokio::test]
async fn zapis_lokatora_korespondenta() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let q = lb.save_qso(NewQso { grid: Some(" jo90ab ".into()), ..qso("DL1ABC") }).await.unwrap();
    assert_eq!(q.grid.as_deref(), Some("JO90AB"));
    assert_eq!(lb.qso(q.id).await.unwrap().grid.as_deref(), Some("JO90AB"));
}

#[tokio::test]
async fn niepoprawny_lokator() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let err = lb.save_qso(NewQso { grid: Some("JO9".into()), ..qso("DL1ABC") }).await.unwrap_err();
    assert!(
        matches!(err, Error::Validation { field: oxilog_core::field::GRID, kind: Invalid::NotAGrid }),
        "{err:?}"
    );
    assert!(lb.qsos().await.unwrap().is_empty(), "QSO nie może zostać zapisane");
}

#[tokio::test]
async fn dlugosci_lokatora() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    for ok in ["JO", "JO90", "JO90ab", "JO90AB12", ""] {
        let q = lb.save_qso(NewQso { grid: Some(ok.into()), ..qso("DL1ABC") }).await;
        assert!(q.is_ok(), "{ok}: {q:?}");
    }
    for bad in ["J", "JO9", "JO90A", "JO90AB1", "JO90AB123", "SO90", "JOAA", "JO90YA", "JO90ABCD", "J090"] {
        let q = lb.save_qso(NewQso { grid: Some(bad.into()), ..qso("DL1ABC") }).await;
        assert!(matches!(q, Err(Error::Validation { kind: Invalid::NotAGrid, .. })), "{bad}: {q:?}");
    }
    let empty = lb.qsos().await.unwrap().into_iter().find(|q| q.grid.is_none());
    assert!(empty.is_some(), "pusty lokator zapisuje się jako brak wartości");
}

// ---- Edycja zapisanego QSO (add-workspace) -------------------------------------------

#[tokio::test]
async fn poprawka_znaku() {
    let (mut lb, p) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    lb.choose_operator(Some("SP9ABC")).await.unwrap();
    let saved = save(&lb, "DL1ABD").await;
    let edit = QsoEdit { call: "dl1abc".into(), ..saved.to_edit() };
    let q = lb.edit_qso(saved.id, edit).await.unwrap();
    assert_eq!(q.call, "DL1ABC");
    assert_eq!(q.operator.as_deref(), Some("SP9ABC"), "operator bez zmian");
    assert_eq!(q.profile_id, Some(p.id), "Profil QSO bez zmian");
    assert_eq!(q.station, saved.station);
    assert_eq!(q.qso_time, saved.qso_time);
}

// ---- Imię i QTH korespondenta (add-callbook-lookup 1.1) ----

#[tokio::test]
async fn zapis_imienia_i_qth() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let q = lb
        .save_qso(NewQso { name: Some("  Hans ".into()), qth: Some(" Berlin  ".into()), ..qso("DL1ABC") })
        .await
        .unwrap();
    assert_eq!((q.name.as_deref(), q.qth.as_deref()), (Some("Hans"), Some("Berlin")), "bez spacji na brzegach, bez zmiany wielkości liter");
    assert_eq!(lb.qsos().await.unwrap(), vec![q.clone()]);
    let row = lb.qso_row(q.id).await.unwrap();
    assert_eq!((row.name.as_deref(), row.qth.as_deref()), (Some("Hans"), Some("Berlin")));
    let empty = lb.save_qso(NewQso { name: Some("   ".into()), ..qso("OK1XYZ") }).await.unwrap();
    assert_eq!((empty.name, empty.qth), (None, None), "puste pola to brak wartości");
}

/// Scenariusz „Poprawka imienia” (qso-logging).
#[tokio::test]
async fn poprawka_imienia() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let saved = lb.save_qso(NewQso { name: Some("Jon".into()), ..qso("DL1ABC") }).await.unwrap();
    let q = lb.edit_qso(saved.id, QsoEdit { name: Some("John".into()), ..saved.to_edit() }).await.unwrap();
    assert_eq!(q.name.as_deref(), Some("John"));
    assert_eq!(lb.qso_row(saved.id).await.unwrap().name.as_deref(), Some("John"), "Log pokazuje nową wartość");
}

/// add-sota-csv-export: komentarz w zapisie i Edycji QSO, jeden wiersz bez spacji na brzegach.
#[tokio::test]
async fn komentarz_w_zapisie_i_edycji() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let saved = lb.save_qso(NewQso { comment: Some("  PSE QSL\r\ndirect ".into()), ..qso("DL1ABC") }).await.unwrap();
    assert_eq!(saved.comment.as_deref(), Some("PSE QSL  direct"));
    let q = lb.edit_qso(saved.id, QsoEdit { comment: Some("tnx".into()), ..saved.to_edit() }).await.unwrap();
    assert_eq!(q.comment.as_deref(), Some("tnx"));
    let q = lb.edit_qso(saved.id, QsoEdit { comment: Some("   ".into()), ..q.to_edit() }).await.unwrap();
    assert_eq!(q.comment, None);
    assert!(lb.adif_extra(saved.id).await.unwrap().is_empty(), "komentarz nie jest polem dodatkowym");
}

#[tokio::test]
async fn edycja_pol_lacznosci() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let saved = save(&lb, "DL1ABC").await;
    let edit = QsoEdit {
        qso_time: "2026-01-02T03:04:05Z".into(),
        freq_hz: Some(7_030_000),
        band: Some("40m".into()),
        mode: "ssb".into(),
        rst_sent: Some("59".into()),
        rst_rcvd: None,
        grid: Some("jo90".into()),
        ..saved.to_edit()
    };
    let q = lb.edit_qso(saved.id, edit).await.unwrap();
    assert_eq!(q.qso_time, "2026-01-02T03:04:05Z");
    assert_eq!(q.freq_hz, Some(7_030_000));
    assert_eq!(q.band.as_deref(), Some("40M"));
    assert_eq!(q.mode, "SSB");
    assert_eq!(q.rst_sent.as_deref(), Some("59"));
    assert_eq!(q.rst_rcvd, None);
    assert_eq!(q.grid.as_deref(), Some("JO90"));
}

#[tokio::test]
async fn usuniecie_wymaganego_pola() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let saved = save(&lb, "DL1ABC").await;
    let err = lb.edit_qso(saved.id, QsoEdit { mode: " ".into(), ..saved.to_edit() }).await.unwrap_err();
    assert!(matches!(err, Error::Validation { field: oxilog_core::field::MODE, kind: Invalid::Required }), "{err:?}");
    assert_eq!(lb.qso(saved.id).await.unwrap(), saved, "QSO pozostaje bez zmian");
}

#[tokio::test]
async fn edycja_odrzuca_bledny_czas_i_lokator() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let saved = save(&lb, "DL1ABC").await;
    let err = lb.edit_qso(saved.id, QsoEdit { qso_time: "2026-02-30T00:00:00Z".into(), ..saved.to_edit() }).await;
    assert!(matches!(err, Err(Error::Validation { kind: Invalid::NotAUtcTime, .. })), "{err:?}");
    let err = lb.edit_qso(saved.id, QsoEdit { grid: Some("XX".into()), ..saved.to_edit() }).await;
    assert!(matches!(err, Err(Error::Validation { kind: Invalid::NotAGrid, .. })), "{err:?}");
    let err = lb.edit_qso(saved.id, QsoEdit { freq_hz: None, band: None, ..saved.to_edit() }).await;
    assert!(matches!(err, Err(Error::Validation { kind: Invalid::Required, .. })), "{err:?}");
    assert_eq!(lb.qso(saved.id).await.unwrap(), saved);
    let missing = lb.edit_qso(oxilog_core::model::new_id(), saved.to_edit()).await;
    assert!(matches!(missing, Err(Error::QsoNotFound)), "{missing:?}");
}

// ---- Lekkie wiersze listy (add-workspace, D6) ------------------------------------------

#[tokio::test]
async fn wiersze_listy_zgodne_z_rekordem() {
    let (mut lb, home) = z_profilem(&[("station_call", "SP9XYZ"), ("my_grid", "KN09AB")]).await;
    lb.choose_operator(Some("SP9ABC")).await.unwrap();
    let a = lb.save_qso(NewQso { grid: Some("JO90".into()), ..qso("DL1ABC") }).await.unwrap();
    let b = save_imported(&lb, NewQso { overrides: station(&[("my_grid", "KN09AC")]), ..qso("OK1XYZ") }).await;
    let c = save_imported(&lb, NewQso { overrides: station(&[("station_call", "SP9XYZ/P")]), ..qso("SP5AAA") }).await;

    let rows = lb.qso_rows().await.unwrap();
    let qsos = lb.qsos().await.unwrap();
    assert_eq!(rows.len(), 3);
    for (r, q) in rows.iter().zip(&qsos) {
        assert_eq!(r.id, q.id);
        assert_eq!(r.qso_time, q.qso_time);
        assert_eq!(r.call, q.call);
        assert_eq!(r.freq_hz, q.freq_hz);
        assert_eq!(r.band, q.band);
        assert_eq!(r.mode, q.mode);
        assert_eq!(r.rst_sent, q.rst_sent);
        assert_eq!(r.rst_rcvd, q.rst_rcvd);
        assert_eq!(r.grid, q.grid);
        assert_eq!((&r.name, &r.qth), (&q.name, &q.qth));
        assert_eq!(r.operator, q.operator);
        assert_eq!(*r.station, q.station);
        assert_eq!(r.profile_id, q.profile_id);
        for col in ["station_call", "my_grid"] {
            assert_eq!(r.is_overridden(col), q.is_overridden(col), "{} {col}", q.call);
        }
        assert_eq!(lb.qso_row(q.id).await.unwrap(), *r);
    }
    assert_eq!(rows[0].profile_name.as_deref(), Some("Dom"));
    assert_eq!(rows[0].profile_id, Some(home.id));
    assert!(rows[1].is_overridden("my_grid") && !rows[1].is_overridden("station_call"));
    assert!(rows[2].is_overridden("station_call") && !rows[2].is_overridden("my_grid"));
    let _ = (a, b, c);
}

/// Wiersz listy ma te same wartości i nadpisania co pełne QSO. Rozkład bez `..`: nowe pole QSO
/// musi trafić do wiersza albo świadomie zostać pominięte.
fn assert_row_matches(r: &oxilog_core::QsoRow, q: &oxilog_core::Qso) {
    let oxilog_core::Qso {
        id, profile_id, call, qso_time, freq_hz, band, mode, rst_sent, rst_rcvd, stx_string, srx_string, stx, srx, state, cnty,
        grid, name, qth, comment, tx_pwr, solar, prop, refs, dxcc, qsl, upload, operator, station, overridden,
        // Własnej karty nie ma w kolumnach listy (add-qsl-card-sending).
        card_sent: _,
    } = q;
    assert_eq!((&r.id, &r.profile_id, &r.call, &r.qso_time), (id, profile_id, call, qso_time));
    assert_eq!((&r.freq_hz, &r.band, &r.mode, &r.rst_sent, &r.rst_rcvd), (freq_hz, band, mode, rst_sent, rst_rcvd));
    assert_eq!((&r.stx_string, &r.srx_string, &r.stx, &r.srx), (stx_string, srx_string, stx, srx));
    assert_eq!((&r.state, &r.cnty, &r.grid, &r.name, &r.qth, &r.comment), (state, cnty, grid, name, qth, comment));
    assert_eq!((&r.tx_pwr, &r.solar, &r.prop, &r.refs, &r.dxcc), (tx_pwr, solar, prop, refs, dxcc));
    assert_eq!((&r.qsl, &r.upload, &r.operator, &*r.station), (qsl, upload, operator, station));
    for f in oxilog_core::station_fields::STATION_FIELDS {
        assert_eq!(r.is_overridden(f.column), overridden.contains(f.column), "{call} {}", f.column);
    }
}

/// add-qso-table-columns 1.1: wszystkie pola wiersza dla QSO z profilem, z nadpisaniami
/// i bez profilu.
#[tokio::test]
async fn pelny_wiersz_listy() {
    use oxilog_core::model::{Confirmation, Confirmations, ContactedRefs, DxccFields, Propagation, QsoRecord, SentState, SolarIndices, UploadStatus};
    use oxilog_core::station_fields::{FieldType, STATION_FIELDS};

    let full = |suffix: &str, number: i64| {
        let mut v = oxilog_core::StationValues::new();
        for f in STATION_FIELDS {
            match (f.column, f.ty) {
                (_, FieldType::Integer) => v.set(f.column, number).unwrap(),
                ("station_call", _) => v.set(f.column, format!("SP9{suffix}").as_str()).unwrap(),
                ("my_grid", _) => v.set(f.column, format!("KN0{number}AB").as_str()).unwrap(),
                ("my_vucc_grids", _) => v.set(f.column, format!("KN0{number},KN1{number}").as_str()).unwrap(),
                ("my_sota_ref", _) => v.set(f.column, format!("SP/BZ-00{number}").as_str()).unwrap(),
                ("my_pota_ref", _) => v.set(f.column, format!("PL-000{number}").as_str()).unwrap(),
                ("my_wwff_ref", _) => v.set(f.column, format!("SPFF-000{number}").as_str()).unwrap(),
                ("my_iota", _) => v.set(f.column, format!("EU-00{number}").as_str()).unwrap(),
                (column, _) => v.set(column, format!("{column} {suffix}").as_str()).unwrap(),
            }
        }
        v
    };
    let mut lb = logbook().await;
    let home = lb.create_profile("Dom", full("DOM", 1)).await.unwrap();
    lb.set_active_profile(home.id).await.unwrap();
    let text = |s: &str| Some(s.to_owned());
    let confirmed = |d: &str| Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: text(d) };
    let sent = |c, d: &str| SentState { code: Some(c), date: text(d) };
    let record = |n: u8, profile_id, overrides| QsoRecord {
        id: uuid::Uuid::now_v7(),
        profile_id,
        qso_time: format!("2026-05-01T10:0{n}:00Z"),
        operator: text("SP9OP"),
        qso: NewQso {
            call: format!("DL{n}ABC"),
            freq_hz: Some(145_900_000),
            band: text("2M"),
            mode: "CW".into(),
            rst_sent: text("599"),
            rst_rcvd: text("579"),
            stx_string: text("A"),
            srx_string: text("B"),
            stx: Some(7),
            srx: Some(15),
            state: text("CT"),
            cnty: text("CT,HARTFORD"),
            grid: text("JO62QM"),
            name: text("Hans"),
            qth: text("Berlin"),
            comment: text("dzięki"),
            tx_pwr: Some(5.5),
            solar: SolarIndices { sfi: Some(150), k_index: Some(3), a_index: Some(12) },
            prop: Propagation {
                prop_mode: text("SAT"),
                sat_name: text("RS-44"),
                band_rx: text("70CM"),
                freq_rx: Some(435_640_000),
                vucc_grids: text("JO62,JO72"),
            },
            refs: ContactedRefs { sota_ref: text("DM/BW-001"), pota_ref: text("DE-0001"), wwff_ref: text("DLFF-0001"), iota: text("EU-005") },
            dxcc: DxccFields { dxcc: Some(230), cont: text("EU"), cqz: Some(14), ituz: Some(28) },
            overrides,
        },
        qsl: Confirmations { lotw: confirmed("20260503"), eqsl: confirmed("20260504"), card: confirmed("20260505") },
        upload: UploadStatus { lotw: sent('Y', "20260501"), eqsl: sent('Y', "20260502"), clublog: sent('M', "20260506") },
        card_sent: Default::default(),
        adif_extra: None,
    };
    let records = vec![
        record(1, Some(home.id), Default::default()),
        record(2, Some(home.id), Default::default()),
        record(3, Some(home.id), full("INNY", 2)),
        record(4, Some(home.id), station(&[("my_city", "Kraków"), ("my_sig_info", "X")])),
        record(5, None, full("SAM", 3)),
        record(6, None, station(&[("station_call", "SP9NIC")])),
    ];
    lb.import_qsos(records, None).await.unwrap();

    let rows = lb.qso_rows().await.unwrap();
    let qsos = lb.qsos().await.unwrap();
    assert_eq!((rows.len(), qsos.len()), (6, 6));
    for (r, q) in rows.iter().zip(&qsos) {
        assert_row_matches(r, q);
        assert_eq!(lb.qso_row(q.id).await.unwrap(), *r);
    }
    // Nadpisania każdego pola albo tylko wskazanych; reszta z profilu.
    let overridden = |i: usize| STATION_FIELDS.iter().filter(|f| rows[i].is_overridden(f.column)).map(|f| f.column).collect::<Vec<_>>();
    assert_eq!([0, 2, 4].map(|i| overridden(i).len()), [0, STATION_FIELDS.len(), STATION_FIELDS.len()]);
    assert_eq!(overridden(3), ["my_city", "my_sig_info"]);
    assert_eq!((rows[3].station.text("my_city"), rows[3].station.text("my_grid")), (Some("Kraków"), Some("KN01AB")));
    assert_eq!((rows[0].profile_name.as_deref(), rows[4].profile_name.as_deref()), (Some("Dom"), None));
    // Wspólny obiekt pól stacji tylko dla QSO bez nadpisań z tego samego profilu.
    assert!(std::sync::Arc::ptr_eq(&rows[0].station, &rows[1].station));
    assert!(!std::sync::Arc::ptr_eq(&rows[0].station, &rows[3].station));
}

// ---- Referencje korespondenta (add-dx-cluster 1.1) ----

fn refs(sota: &str, pota: &str, wwff: &str, iota: &str) -> ContactedRefs {
    let o = |s: &str| (!s.is_empty()).then(|| s.to_owned());
    ContactedRefs { sota_ref: o(sota), pota_ref: o(pota), wwff_ref: o(wwff), iota: o(iota) }
}

#[tokio::test]
async fn lacznosc_z_aktywatorem_sota() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let q = lb.save_qso(NewQso { refs: refs("ok/kr-001", " sp-0001 , sp-0002 ", "spff-0001", "eu-024"), ..qso("OK1ABC/P") }).await.unwrap();
    assert_eq!(q.refs, refs("OK/KR-001", "SP-0001,SP-0002", "SPFF-0001", "EU-024"));
    // Odczyt z bazy: te same wartości.
    assert_eq!(lb.qso(q.id).await.unwrap().refs, q.refs);
    // Puste pola to brak referencji.
    let q2 = lb.save_qso(NewQso { refs: refs(" ", "", "", ""), ..qso("DL1ABC") }).await.unwrap();
    assert_eq!(q2.refs, ContactedRefs::default());
}

#[tokio::test]
async fn niepoprawna_referencja() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let cases = [
        (refs("OKKR001", "", "", ""), "sota_ref"),
        (refs("", "SP-001", "", ""), "pota_ref"),
        (refs("", "SP-0001;SP-0002", "", ""), "pota_ref"),
        (refs("", "", "SPF-0001", ""), "wwff_ref"),
        (refs("", "", "", "XX-001"), "iota"),
    ];
    for (r, field) in cases {
        let err = lb.save_qso(NewQso { refs: r, ..qso("OK1ABC/P") }).await.unwrap_err();
        assert!(matches!(err, Error::Validation { field: f, kind: Invalid::NotAReference } if f == field), "{field}: {err:?}");
    }
    assert!(lb.qsos().await.unwrap().is_empty(), "odrzucone QSO nie są zapisane");
}

#[tokio::test]
async fn dopisanie_referencji_sota() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let saved = save(&lb, "OK1ABC/P").await;
    assert_eq!(saved.refs, ContactedRefs::default());
    let q = lb.edit_qso(saved.id, QsoEdit { refs: refs("ok/kr-001", "", "", ""), ..saved.to_edit() }).await.unwrap();
    assert_eq!(q.refs.sota_ref.as_deref(), Some("OK/KR-001"));
    assert_eq!(lb.qso(q.id).await.unwrap().refs.sota_ref.as_deref(), Some("OK/KR-001"));
    let err = lb.edit_qso(saved.id, QsoEdit { refs: refs("OKKR001", "", "", ""), ..saved.to_edit() }).await.unwrap_err();
    assert!(matches!(err, Error::Validation { field: "sota_ref", kind: Invalid::NotAReference }));
}

#[tokio::test]
async fn zapis_i_edycja_wymiany() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    let saved = lb.save_qso(NewQso {
        stx_string: Some("KN09".into()),
        srx_string: Some("JO62".into()),
        ..qso("DL1ABC")
    }).await.unwrap();
    assert_eq!(saved.stx_string.as_deref(), Some("KN09"));
    assert_eq!(saved.srx_string.as_deref(), Some("JO62"));
    let edit = QsoEdit { srx_string: Some("JO61".into()), ..saved.to_edit() };
    let edited = lb.edit_qso(saved.id, edit).await.unwrap();
    assert_eq!(edited.stx_string.as_deref(), Some("KN09"));
    assert_eq!(edited.srx_string.as_deref(), Some("JO61"));
}

#[tokio::test]
async fn duplikat_w_aktywnym_profilu() {
    let (mut lb, _) = z_profilem(&[("station_call", "SP9XYZ")]).await;
    lb.save_qso(NewQso { band: Some("20M".into()), mode: "CW".into(), ..qso("DL1ABC") }).await.unwrap();
    assert!(lb.is_duplicate(" dl1abc ", "20m", "CW").await.unwrap());
    assert!(lb.is_duplicate("DL1ABC", "20M", "CWR").await.unwrap());
    assert!(!lb.is_duplicate("DL1ABC", "40M", "CW").await.unwrap());
    assert!(!lb.is_duplicate("DL1ABC", "20M", "SSB").await.unwrap());

    let other = profile(&lb, "Drugi", &[("station_call", "SP9XYZ")]).await;
    lb.set_active_profile(other.id).await.unwrap();
    assert!(!lb.is_duplicate("DL1ABC", "20M", "CW").await.unwrap());
}

#[tokio::test]
async fn zapis_i_edycja_pol_zawodow() {
    let (lb, _) = z_profilem(&[("station_call", "SP9XYZ"), ("contest_id", "SP-DX")]).await;
    let saved = lb.save_qso(NewQso {
        stx: Some(7),
        srx: Some(123),
        stx_string: None,
        srx_string: Some("K".into()),
        state: Some("K".into()),
        ..qso("DL1ABC")
    }).await.unwrap();
    let row = lb.qso_row(saved.id).await.unwrap();
    assert_eq!((row.stx, row.srx), (Some(7), Some(123)));
    assert_eq!(row.srx_string.as_deref(), Some("K"));
    assert_eq!(row.station.text("contest_id"), Some("SP-DX"));
    assert!(!row.is_overridden("contest_id"));

    let edited = lb.edit_qso(saved.id, QsoEdit {
        srx: Some(132),
        srx_string: Some("L".into()),
        ..saved.to_edit()
    }).await.unwrap();
    assert_eq!(edited.srx, Some(132));
    assert_eq!(edited.state.as_deref(), Some("K"));
    let error = lb.edit_qso(saved.id, QsoEdit { srx: Some(-1), ..edited.to_edit() }).await.unwrap_err();
    assert!(matches!(error, Error::Validation { field: oxilog_core::field::SRX, kind: Invalid::Negative }));
    assert_eq!(lb.qso(saved.id).await.unwrap().srx, Some(132));
    let zero = lb.edit_qso(saved.id, QsoEdit { srx: Some(0), ..edited.to_edit() }).await.unwrap();
    assert_eq!(zero.srx, Some(0));
}

#[tokio::test]
async fn identyfikator_zawodow_korzysta_z_regul_profilu() {
    let (mut lb, profile) = z_profilem(&[("station_call", "SP9XYZ"), ("contest_id", "SP-DX")]).await;
    let inherited = save(&lb, "DL1ABC").await;
    let mut entry = qso("DL2ABC");
    entry.overrides.set("contest_id", " arrl-dx-cw ").unwrap();
    let overridden = save_imported(&lb, entry).await;

    let mut station = profile.station.clone();
    station.set("contest_id", "CQ-WW-CW").unwrap();
    lb.edit_profile(profile.id, &profile.name, station, Confirm::Yes { affected: 1 }).await.unwrap();
    let row = lb.qso_row(inherited.id).await.unwrap();
    assert_eq!(row.station.text("contest_id"), Some("CQ-WW-CW"));
    assert!(!row.is_overridden("contest_id"));
    let row = lb.qso_row(overridden.id).await.unwrap();
    assert_eq!(row.station.text("contest_id"), Some("ARRL-DX-CW"));
    assert!(row.is_overridden("contest_id"));

    lb.restore_profile_data(profile.id, Confirm::Yes { affected: 1 }).await.unwrap();
    let restored = lb.qso(overridden.id).await.unwrap();
    assert_eq!(restored.station.text("contest_id"), Some("CQ-WW-CW"));
    assert!(!restored.is_overridden("contest_id"));

    lb.delete_profile(profile.id, oxilog_core::DeleteMode::KeepQsos, Confirm::Yes { affected: 2 }).await.unwrap();
    let detached = lb.qso(overridden.id).await.unwrap();
    assert!(detached.profile_id.is_none());
    assert_eq!(detached.station.text("contest_id"), Some("CQ-WW-CW"));
}

// ---- Zmiana Profilu QSO w edycji (add-qso-edit-profile-picker 1.1) ----

/// Przeniesienie do innego (także zablokowanego) profilu: pola stacji z nowego profilu
/// zamiast wyjątku z importu, moc QSO zostaje.
#[tokio::test]
async fn zmiana_profilu_qso() {
    let mut lb = logbook().await;
    let home = profile(&lb, "Dom", &[("station_call", "SP9ABC"), ("my_grid", "JO90"), ("my_city", "Krakow")]).await;
    let station = station(&[("station_call", "SP9ABC/1"), ("my_grid", "JO82"), ("my_sig", "WCA")]);
    let away = lb.create_profile("Wakacje", station).await.unwrap();
    lb.set_profile_locked(away.id, true).await.unwrap();
    lb.set_active_profile(home.id).await.unwrap();
    let mut new = qso("DL1ABC");
    new.overrides.set("my_grid", "JO91").unwrap();
    new.tx_pwr = Some(5.0);
    let saved = save_imported(&lb, new).await;
    assert!(saved.is_overridden("my_grid"));

    // Błędne pole łączności i nieistniejący profil: QSO bez zmian.
    let edit = QsoEdit { profile_id: Some(away.id), mode: " ".into(), ..saved.to_edit() };
    lb.edit_qso(saved.id, edit).await.unwrap_err();
    let edit = QsoEdit { profile_id: Some(oxilog_core::model::new_id()), call: "DL2ABC".into(), ..saved.to_edit() };
    assert!(matches!(lb.edit_qso(saved.id, edit).await, Err(Error::ProfileNotFound)));
    // Dotychczasowy profil to brak zmiany: wyjątek z importu zostaje.
    let edit = QsoEdit { profile_id: Some(home.id), ..saved.to_edit() };
    assert_eq!(lb.edit_qso(saved.id, edit).await.unwrap(), saved);

    let q = lb.edit_qso(saved.id, QsoEdit { profile_id: Some(away.id), ..saved.to_edit() }).await.unwrap();
    assert_eq!(q.profile_id, Some(away.id));
    assert_eq!((q.station.text("station_call"), q.station.text("my_grid"), q.station.text("my_sig")), (Some("SP9ABC/1"), Some("JO82"), Some("WCA")));
    assert_eq!((q.tx_pwr, q.overridden.is_empty()), (Some(5.0), true));
    assert_eq!((&q.operator, q.to_edit()), (&saved.operator, saved.to_edit()), "operator i pola łączności bez zmian");
}

/// QSO bez profilu dostaje profil i jego dane własnej stacji.
#[tokio::test]
async fn przypisanie_profilu_qso_bez_profilu() {
    let lb = logbook().await;
    let home = profile(&lb, "Dom", &[("station_call", "SP9ABC"), ("my_grid", "JO90")]).await;
    let mut new = qso("DL1ABC");
    new.overrides = station(&[("station_call", "SP9OLD"), ("my_city", "Tarnow"), ("my_sig", "WCA")]);
    let saved = save_imported(&lb, new).await;
    assert_eq!(saved.profile_id, None);
    let q = lb.edit_qso(saved.id, QsoEdit { profile_id: Some(home.id), ..saved.to_edit() }).await.unwrap();
    assert_eq!(q.profile_id, Some(home.id));
    assert_eq!((q.station.text("station_call"), q.station.text("my_grid"), q.station.text("my_city")), (Some("SP9ABC"), Some("JO90"), None));
    assert_eq!((q.station.text("my_sig"), q.overridden.is_empty()), (None, true));
}
