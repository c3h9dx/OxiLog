//! Pasma, zakresy i stany potwierdzeń ADIF w formularzach i w Dzienniku (constrain-adif-columns).

use oxilog_core::adif;
use oxilog_core::model::{Confirmation, QslRcvd, QsoRecord};

use super::column_menu_tests::{boot, send};
use super::integration::{log_count, open_book, until};
use super::*;
use crate::adif_app::ImportStage;
use crate::applog::Level;
use crate::state::QslKind;

fn log(app: &App) -> &crate::state::OpenLog {
    app.core.log.as_ref().unwrap()
}

fn id_of(app: &App, call: &str) -> Uuid {
    log(app).rows.iter().find(|r| r.call == call).unwrap().id
}

/// Otwiera Edycję QSO z danymi.
async fn open(app: &mut App, id: Uuid) {
    let _task = app.open_edit(id);
    until(app, |app| log(app).edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
}

/// Otwiera Edycję QSO, zmienia pola i zapisuje; zwraca błąd okna albo zapisane QSO.
async fn edit(app: &mut App, id: Uuid, messages: Vec<Message>) -> Result<oxilog_core::Qso, String> {
    open(app, id).await;
    for m in messages {
        send(app, m);
    }
    send(app, Message::EditSave);
    until(app, |app| log(app).edit.as_ref().is_none_or(|e| e.error.is_some())).await;
    let error = log(app).edit.as_ref().and_then(|e| e.error.clone());
    app.core.log.as_mut().unwrap().edit = None;
    open(app, id).await;
    let q = app.core.log.as_mut().unwrap().edit.take().unwrap().qso.unwrap();
    error.map_or(Ok(q), Err)
}

fn field(f: EditField, v: &str) -> Message {
    Message::Edit(f, v.into())
}

/// „Pasmo bez jednostki”, „Małe litery” i „Sama częstotliwość” w New QSO.
#[tokio::test]
async fn pasmo_w_new_qso() {
    let (mut app, path, profile) = boot(WindowMode::Single).await;
    send(&mut app, Message::PickProfile(profile));
    until(&mut app, |app| log(app).session.active_profile() == Some(profile)).await;
    let enter = |app: &mut App, call: &str, freq: &str, band: &str| {
        for (f, v) in [(EntryField::Call, call), (EntryField::Mode, "CW"), (EntryField::Freq, freq), (EntryField::Band, band)] {
            send(app, Message::Entry(f, v.into()));
        }
        send(app, Message::EntrySubmit);
    };
    enter(&mut app, "DL7AAA", "", "20");
    until(&mut app, |app| app.core.status.as_ref().is_some_and(|(_, error)| *error)).await;
    let message = app.core.status.clone().unwrap().0;
    assert!(message.starts_with("Pole „Pasmo”: nieznane pasmo"), "{message}");
    assert_eq!((log(&app).entry.band.as_str(), log(&app).entry.call.as_str(), log(&app).rows.len()), ("20", "DL7AAA", 3));

    for (call, freq, band, expected) in [("DL7AAA", "", "70cm", Some("70CM")), ("DL7BBB", "27205", "", None)] {
        enter(&mut app, call, freq, band);
        until(&mut app, |app| log(app).rows.iter().any(|r| r.call == call)).await;
        assert_eq!(log(&app).rows.iter().find(|r| r.call == call).unwrap().band.as_deref(), expected);
    }
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Nieznane pasmo w Edycji QSO”, „Pasmo niezgodne z częstotliwością”, „Numer zero” i „Numer ujemny”.
#[tokio::test]
async fn pasmo_i_numery_w_edycji_qso() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    let id = id_of(&app, "OK1XYZ");
    let before = edit(&mut app, id, vec![field(EditField::Freq, "14025"), field(EditField::Band, "20M"), field(EditField::Srx, "123")]).await.unwrap();
    for (change, expected) in [
        (field(EditField::Band, "11M"), "Pole „Pasmo”: nieznane pasmo"),
        (field(EditField::Band, "40M"), "Pole „Częstotliwość”: wartość leży w innym paśmie"),
        (field(EditField::Srx, "-1"), "SRX"),
    ] {
        let error = edit(&mut app, id, vec![change]).await.unwrap_err();
        assert!(error.contains(expected), "{error}");
        open(&mut app, id).await;
        assert_eq!(log(&app).edit.as_ref().unwrap().qso.as_ref(), Some(&before));
        app.core.log.as_mut().unwrap().edit = None;
    }
    assert_eq!(edit(&mut app, id, vec![field(EditField::Srx, "0")]).await.unwrap().srx, Some(0));
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Strefa CQ spoza zakresu” i „Puste strefy” w Profilu QSO.
#[tokio::test]
async fn strefa_w_profilu_qso() {
    let (mut app, path, profile) = boot(WindowMode::Single).await;
    let save = |app: &mut App, zone: &str| {
        let saved = log(app).profiles.iter().find(|p| p.id == profile).unwrap().clone();
        app.core.log.as_mut().unwrap().editor = Some(crate::state::ProfileEditor::edit(&saved));
        send(app, Message::EdField("my_cq_zone", zone.into()));
        send(app, Message::EdSave);
    };
    save(&mut app, "99");
    let error = log(&app).editor.as_ref().unwrap().error.clone().unwrap();
    assert!(error.contains("Strefa CQ") && error.contains("zakresu"), "{error}");
    assert!(log(&app).profiles.iter().all(|p| p.station.get("my_cq_zone").is_none()));

    // Nowy profil bez DXCC i stref.
    app.core.log.as_mut().unwrap().editor = Some(crate::state::ProfileEditor::new_profile());
    send(&mut app, Message::EdName("Puste".into()));
    send(&mut app, Message::EdField("station_call", "SP9XYZ".into()));
    send(&mut app, Message::EdSave);
    until(&mut app, |app| log(app).profiles.iter().any(|p| p.name == "Puste")).await;
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Wpisy o pasmach z importu ADIF”: dokładna treść i brak wpisów przy poprawnych pasmach.
#[tokio::test]
async fn wpisy_o_pasmach() {
    let (mut app, path, profile) = boot(WindowMode::Single).await;
    let record = |n: usize, band: &str, freq: &str| {
        format!("<CALL:6>DL1ABC<QSO_DATE:8>20260601<TIME_ON:4>12{n:02}<MODE:2>CW<BAND:{}>{band}<FREQ:{}>{freq}<EOR>", band.len(), freq.len())
    };
    let good = record(0, "20m", "14.074");
    let mixed: String = (1..=12).map(|n| record(n, "20", "14.074")).chain([record(13, "11m", ""), record(14, "20m", "7.074"), record(15, "20", "7.074")]).collect();
    let counts = || (log_count(Level::Info, "adif", &["without unit corrected"]), log_count(Level::Warn, "adif", &["records rejected"]));
    let exact = |level, text: &str| crate::applog::with(|l| l.shown(Level::Debug).filter(|e| e.level == level && e.source == "adif" && e.text == text).count());
    let info = "ADIF import: 12 band value(s) without unit corrected";
    let warn = "ADIF import: records rejected: unknown band=1, band and frequency mismatch=2";
    for (text, added) in [(good, 0), (mixed, 1)] {
        let (before, before_exact) = (counts(), (exact(Level::Info, info), exact(Level::Warn, warn)));
        send(&mut app, Message::AdifImportFile(Some("test.adi".into())));
        send(&mut app, Message::AdifParsed(Ok(std::sync::Arc::new(adif::parse(text.as_bytes()).unwrap()))));
        send(&mut app, Message::AdifProfile(oxilog_core::ImportProfile::Profile(profile)));
        send(&mut app, Message::AdifImportStart);
        until(&mut app, |app| matches!(log(app).adif_import.as_ref().unwrap().stage, ImportStage::Done { .. })).await;
        assert_eq!(counts(), (before.0 + added, before.1 + added));
        assert_eq!((exact(Level::Info, info), exact(Level::Warn, warn)), (before_exact.0 + added, before_exact.1 + added));
    }
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Edycja innego pola”, „Zamówiona karta przyszła”, „Cofnięcie potwierdzenia” i „Karta
/// zamówiona ręcznie”.
#[tokio::test]
async fn stan_potwierdzenia_w_edycji_qso() {
    let (path, _, profile) = super::integration::log_with_profile("Dom").await;
    let book = open_book(&path).await;
    let id = Uuid::now_v7();
    let mut qsl = oxilog_core::model::Confirmations::default();
    (qsl.card.rcvd, qsl.lotw.rcvd) = (QslRcvd::Requested, QslRcvd::Ignored);
    let qso = oxilog_core::NewQso { call: "DL1ABC".into(), band: Some("20M".into()), mode: "CW".into(), ..Default::default() };
    let record = QsoRecord { id, profile_id: Some(profile), qso_time: "2026-12-01T12:34:00Z".into(), operator: None, qso, qsl, upload: Default::default(), card_sent: Default::default(), adif_extra: None };
    book.import_qsos(vec![record], None).await.unwrap();
    book.close().await;
    let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
    until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 1)).await;

    let q = edit(&mut app, id, vec![field(EditField::Name, "Hans")]).await.unwrap();
    assert_eq!((q.name.as_deref(), q.qsl.card.rcvd, q.qsl.lotw.rcvd), (Some("Hans"), QslRcvd::Requested, QslRcvd::Ignored));
    assert_eq!(adif::get(&adif::from_qso(&q), "QSL_RCVD"), Some("R"));

    let shown = |app: &App| {
        let e = log(app).edit.as_ref().unwrap();
        (crate::ui::card_rcvd_label(e.qsl[QslKind::Card as usize].rcvd), e.not_received(QslKind::Lotw))
    };
    open(&mut app, id).await;
    assert_eq!(shown(&app), ("zamówiona".into(), QslRcvd::Ignored), "odznaczenie LoTW zachowuje stan");

    let today = Confirmation { rcvd: QslRcvd::Yes, date: Some(oxilog_core::time::today_adif()) };
    let q = edit(&mut app, id, vec![Message::EditQsl(QslKind::Card, QslRcvd::Yes)]).await.unwrap();
    assert_eq!(q.qsl.card, today);
    let q = edit(&mut app, id, vec![Message::EditQsl(QslKind::Card, QslRcvd::No)]).await.unwrap();
    assert_eq!((q.qsl.card, q.qsl.lotw.rcvd), (Confirmation::default(), QslRcvd::Ignored));

    // Zamówiona ręcznie: bez daty, nawet wpisanej wcześniej; pomijana pokazuje się w oknie.
    let date = field(EditField::QslDate(QslKind::Card), "2026-12-05");
    let q = edit(&mut app, id, vec![Message::EditQsl(QslKind::Card, QslRcvd::Yes), date, Message::EditQsl(QslKind::Card, QslRcvd::Requested)]).await.unwrap();
    let record = adif::from_qso(&q);
    assert_eq!((adif::get(&record, "QSL_RCVD"), adif::get(&record, "QSLRDATE")), (Some("R"), None));
    let q = edit(&mut app, id, vec![Message::EditQsl(QslKind::Card, QslRcvd::Ignored)]).await.unwrap();
    assert_eq!(q.qsl.card, Confirmation { rcvd: QslRcvd::Ignored, date: None });
    open(&mut app, id).await;
    assert_eq!(shown(&app).0, "pomijana");
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// Rekord dla Club Log ma stan potwierdzenia tylko dla otrzymanego.
#[test]
fn club_log_bez_zamowionych_i_pomijanych() {
    let mut q = crate::clublog::tests::qso("DL1ABC");
    let plain = crate::clublog::record(&q);
    for state in [QslRcvd::Requested, QslRcvd::Ignored] {
        (q.qsl.card.rcvd, q.qsl.lotw.rcvd) = (state, state);
        assert_eq!(crate::clublog::record(&q), plain, "{state:?}");
    }
    q.qsl.card.rcvd = QslRcvd::Yes;
    assert!(crate::clublog::record(&q).contains("<QSL_RCVD:1>Y"));
}
