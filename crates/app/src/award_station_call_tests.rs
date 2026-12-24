//! Własny znak w oknie Dyplomy (add-awards-station-call-filter): scenariusze specyfikacji na
//! prawdziwym widoku i prawdziwym logu.

use std::path::PathBuf;

use iced::{Point, mouse};
use oxilog_core::StationValues;
use oxilog_core::model::{Confirmation, ContactedRefs, DxccFields, QsoRecord};

use super::award_contacts_tests::{SIZE, country, filter, listed, open, picks, record, select};
use super::column_menu_tests::{clicks, send};
use super::integration::until;
use super::*;
use crate::awards::{Award, CONTINENTS, ClosedAward, Key, RefAward, STATES};
use crate::listview::Subject;
use crate::ui::awards_view::AwardsMsg;

const HOME: &str = "SP8ABC";
const PORTABLE: &str = "SP8ABC/P";
const OTHER: &str = "SP8XYZ";
const MONACO: u16 = 260;
const JAPAN: u16 = 339;
const USA: u16 = 291;

fn station(call: &str) -> StationValues {
    StationValues::new().with("station_call", call).unwrap()
}

/// QSO z krajem, kontynentem i strefą oraz numerem referencji i lokatorem na 2M.
fn qso(call: &str, band: &str, (dxcc, cont, cqz): (u16, &str, u8), refs: u8, profile: Uuid) -> QsoRecord {
    let mut r = record(call, band, "CW", dxcc, profile);
    r.qso.dxcc = DxccFields { dxcc: Some(dxcc), cont: Some(cont.into()), cqz: Some(cqz), ituz: None };
    if refs > 0 {
        r.qso.refs = ContactedRefs {
            sota_ref: Some(format!("SP/BZ-00{refs}")),
            pota_ref: Some(format!("SP-000{refs}")),
            wwff_ref: Some(format!("SPFF-000{refs}")),
            iota: Some(format!("EU-00{refs}")),
        };
    }
    r
}

/// Log z profilami „Dom” (SP8ABC), „Drugi” (SP8XYZ) i „Pusty” (SP8QQQ, bez QSO): plik i dwa
/// pierwsze profile.
async fn log() -> (PathBuf, Uuid, Uuid) {
    let path = std::env::temp_dir().join(format!("oxilog-my-call-{}.oxilog", Uuid::now_v7()));
    let book = oxilog_core::Logbook::new(oxilog_core::Log::create_sqlite(&path).await.unwrap(), false);
    let home = book.create_profile("Dom", station(HOME)).await.unwrap().id;
    let other = book.create_profile("Drugi", station(OTHER)).await.unwrap().id;
    book.create_profile("Pusty", station("SP8QQQ")).await.unwrap();
    let mut rows = vec![
        qso("3A2HOME", "20M", (MONACO, "EU", 14), 1, home),
        qso("W2HOME", "2M", (USA, "NA", 5), 0, home),
        qso("3A2OTHER", "20M", (MONACO, "EU", 14), 2, other),
        qso("W6OTHER", "2M", (USA, "NA", 3), 0, other),
        qso("JA1OTHER", "20M", (JAPAN, "AS", 25), 0, other),
        // Nadpisany znak w profilu „Dom”.
        qso("9A1OVER", "20M", (497, "EU", 15), 0, home),
        // Bez profilu: ze znakiem, z innym wariantem znaku i bez znaku.
        qso("SV1LOOSE", "20M", (236, "EU", 20), 0, home),
        qso("ZS1PORT", "20M", (462, "AF", 38), 0, home),
        qso("VK1NONE", "20M", (150, "OC", 30), 0, home),
    ];
    (rows[1].qso.state, rows[1].qso.grid) = (Some("NY".into()), Some("FN20".into()));
    (rows[3].qso.state, rows[3].qso.grid) = (Some("CA".into()), Some("CM87".into()));
    rows[2].qsl.lotw = Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: Some("20261220".into()) };
    rows[5].qso.overrides = station(OTHER);
    for (r, call) in rows[6..].iter_mut().zip([Some(HOME), Some(PORTABLE), None]) {
        r.profile_id = None;
        r.qso.overrides = call.map(station).unwrap_or_default();
    }
    book.import_qsos(rows, None).await.unwrap();
    book.close().await;
    (path, home, other)
}

async fn loaded(app: &mut App) {
    until(app, |app| {
        app.core.log.as_ref().is_some_and(|log| {
            log.rows.len() == 9 && log.profiles.len() == 3 && log.my_calls().count() == 3 && log.vucc.as_ref().is_ok_and(|v| v.worked(1) == 2)
        })
    })
    .await;
}

async fn boot(path: &std::path::Path) -> App {
    let settings = Settings { internet: false, ..Settings::default().upgraded(Lang::Pl) };
    let (mut app, _task) = App::boot_with(settings, Some(path.to_owned()));
    loaded(&mut app).await;
    app.cty = Some(std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()));
    app.big_cty = app.cty.clone();
    send(&mut app, Message::Cmd(Command::ShowWindow(WindowKind::Awards)));
    app
}

fn book(app: &App) -> &crate::state::OpenLog {
    app.core.log.as_ref().unwrap()
}

fn my_calls(app: &App) -> Vec<&str> {
    book(app).my_calls().map(String::as_str).collect()
}

fn choose(app: &mut App, call: Option<&str>) {
    send(app, Message::AwardsMyCall(call.map(str::to_owned)));
}

/// Podmioty zrobione w każdym z dziewięciu dyplomów przy wybranym znaku.
fn worked(app: &App) -> [String; 9] {
    let (state, vucc) = (book(app).shown_awards(), book(app).shown_vucc().unwrap());
    let closed = |a: ClosedAward, keys: Vec<Key>| -> String {
        let found = keys.into_iter().filter(|k| state.closed(a).worked(*k));
        found.map(|k| match k { Key::Num(n) => n.to_string(), Key::Code(c) => c.to_owned() }).collect::<Vec<_>>().join(" ")
    };
    let refs = |a: RefAward| state.refs(a).entries().keys().cloned().collect::<Vec<_>>().join(" ");
    [
        closed(ClosedAward::Dxcc, (1..600).map(Key::Num).collect()),
        closed(ClosedAward::Waz, (1..=40).map(Key::Num).collect()),
        closed(ClosedAward::Wac, CONTINENTS.iter().map(|(c, _)| Key::Code(c)).collect()),
        closed(ClosedAward::Was, STATES.iter().map(|(c, _)| Key::Code(c)).collect()),
        vucc.squares(1).keys().cloned().collect::<Vec<_>>().join(" "),
        refs(RefAward::Sota),
        refs(RefAward::Pota),
        refs(RefAward::Wwff),
        refs(RefAward::Iota),
    ]
}

/// „Znaki z logu”, „Wybór znaku”, „Zmiana dyplomu”, „Potwierdzenie pod innym znakiem”,
/// „QSO z profilem”, „QSO bez profilu”, „Nadpisany znak” i „Pozostałe okna”.
#[tokio::test]
async fn dyplomy_wedlug_znaku() {
    let (path, ..) = log().await;
    let mut app = boot(&path).await;
    assert_eq!((my_calls(&app), book(&app).my_call()), (vec![HOME, PORTABLE, OTHER], None));
    let all = worked(&app);
    assert_eq!(all[0], "150 236 260 291 339 462 497", "także QSO bez znaku");
    let (dxcc, view) = (book(&app).dxcc.clone(), book(&app).view.clone());

    choose(&mut app, Some(HOME));
    assert_eq!(worked(&app), ["236 260 291", "5 14 20", "EU NA", "NY", "FN20", "SP/BZ-001", "SP-0001", "SPFF-0001", "EU-001"]);
    let confirmed = |app: &App| book(app).shown_awards().closed(ClosedAward::Dxcc).count(None, crate::awards::Group::Mix, true, &[Key::Num(MONACO)].into());
    assert_eq!(confirmed(&app), 0, "potwierdzone tylko pod SP8XYZ");
    // Widok korzysta z tego samego stanu: Japonia i lokator CM87 nie mają łączności.
    select(&mut app, Award::Closed(ClosedAward::Dxcc), "japan");
    assert!(picks(&app, 2).await.is_empty());
    select(&mut app, Award::Ref(RefAward::Sota), "");
    assert!(picks(&app, 1).await.iter().all(|(_, s, _)| *s == Subject::Ref(RefAward::Sota, "SP/BZ-001".into())));
    send(&mut app, Message::Awards(AwardsMsg::Select(Award::Vucc)));
    send(&mut app, Message::Awards(AwardsMsg::VuccCategory(1)));
    let squares = picks(&app, 2).await;
    assert!(!squares.is_empty() && squares.iter().all(|(_, s, _)| *s == Subject::Vucc { square: "FN20".into(), satellite: false }), "{squares:?}");
    assert_eq!(book(&app).my_call().map(String::as_str), Some(HOME), "zmiana dyplomu nie zmienia znaku");
    assert_eq!((&book(&app).dxcc, &book(&app).view), (&dxcc, &view), "okna DXCC i Log oraz spoty bez zmian");

    choose(&mut app, Some(OTHER));
    assert_eq!(worked(&app), ["260 291 339 497", "3 14 15 25", "AS EU NA", "CA", "CM87", "SP/BZ-002", "SP-0002", "SPFF-0002", "EU-002"]);
    assert_eq!(confirmed(&app), 1);
    select(&mut app, Award::Closed(ClosedAward::Dxcc), "japan");
    assert!(!picks(&app, 1).await.is_empty());
    choose(&mut app, Some(PORTABLE));
    assert_eq!(worked(&app)[..5], ["462", "38", "AF", "", ""]);

    // Wybór zostaje po zamknięciu okna; oba języki.
    send(&mut app, Message::Close(WindowKind::Awards));
    send(&mut app, Message::Cmd(Command::ShowWindow(WindowKind::Awards)));
    assert_eq!(book(&app).my_call().map(String::as_str), Some(PORTABLE));
    for lang in [Lang::En, Lang::Pl] {
        crate::i18n::set_lang(lang);
        drop(app.view(app.os_windows[&WindowKind::Awards]));
    }
    choose(&mut app, None);
    assert_eq!(worked(&app), all);
    drop(app);
    let _ = std::fs::remove_file(&path);
}

/// „Nowe QSO” ze stanem równym ponownemu odczytowi, „Zmiana znaku w profilu” i „Inny log”.
#[tokio::test]
async fn aktualnosc_wyboru_znaku() {
    let (path, home, other) = log().await;
    let mut app = boot(&path).await;
    // Nowe QSO pod znakiem, którego w logu jeszcze nie ma.
    let empty = book(&app).profiles.iter().find(|p| p.name == "Pusty").unwrap().id;
    choose(&mut app, Some(HOME));
    let before = worked(&app);
    for (profile, call, freq) in [(other, "DL1NEW", "14025"), (empty, "DL2NEW", "144050")] {
        send(&mut app, Message::PickProfile(profile));
        until(&mut app, |app| book(app).session.active_profile() == Some(profile)).await;
        for (field, value) in [(EntryField::Call, call), (EntryField::Freq, freq), (EntryField::Grid, "JO62")] {
            send(&mut app, Message::Entry(field, value.into()));
        }
        send(&mut app, Message::EntrySubmit);
        until(&mut app, |app| book(app).rows.iter().any(|r| r.call == call)).await;
    }
    assert_eq!((worked(&app), my_calls(&app)), (before, vec![HOME, PORTABLE, "SP8QQQ", OTHER]));
    let states = |app: &mut App| {
        let calls: Vec<Option<String>> = std::iter::once(None).chain(book(app).my_calls().cloned().map(Some)).collect();
        calls
            .into_iter()
            .map(|call| {
                send(app, Message::AwardsMyCall(call.clone()));
                (call, book(app).shown_awards().clone(), book(app).shown_vucc().unwrap().clone())
            })
            .collect::<Vec<_>>()
    };
    let added = states(&mut app);
    assert!(added.iter().any(|(call, _, vucc)| call.as_deref() == Some("SP8QQQ") && vucc.squares(1).contains_key("JO62")));
    // Ponowne otwarcie czyta log od nowa i kasuje wybór znaku.
    choose(&mut app, Some(HOME));
    app.open_log(path.clone());
    until(&mut app, |app| {
        app.core.log.as_ref().is_some_and(|log| {
            log.my_call().is_none() && log.rows.len() == 11 && log.my_calls().count() == 4 && log.vucc.as_ref().is_ok_and(|v| v.worked(1) == 3)
        })
    })
    .await;
    assert_eq!(states(&mut app), added, "ponowny odczyt daje to samo co dopisanie");

    // SP8ABC ma profil „Dom” i jedno QSO bez profilu; po usunięciu go zostaje tylko profil.
    choose(&mut app, Some(HOME));
    let loose = book(&app).rows.iter().find(|r| r.call == "SV1LOOSE").unwrap().id;
    app.core.send(Request::DeleteQso { id: loose }, Kind::QsoDeleted(loose));
    until(&mut app, |app| worked(app)[0] == "260 291").await;
    assert_eq!(book(&app).my_call().map(String::as_str), Some(HOME));
    let request = Request::EditProfile { id: home, name: "Dom".into(), station: station("SP8NEW"), confirm: oxilog_core::Confirm::Yes { affected: 2 } };
    app.core.send(request.clone(), Kind::Confirmable(Box::new(request)));
    until(&mut app, |app| my_calls(app) == [PORTABLE, "SP8NEW", "SP8QQQ", OTHER]).await;
    assert_eq!(book(&app).my_call(), None, "znaku już nie ma w logu");

    let (second, ..) = log().await;
    choose(&mut app, Some(OTHER));
    app.open_log(second.clone());
    until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.my_calls().any(|c| c == HOME))).await;
    assert_eq!((my_calls(&app), book(&app).my_call()), (vec![HOME, PORTABLE, OTHER], None));
    drop(app);
    for p in [path, second] {
        let _ = std::fs::remove_file(&p);
    }
}

/// „Wybrany własny znak”, „Zmiana własnego znaku w filtrze”, „Czyszczenie filtrów” i lista
/// niezależna od późniejszej zmiany znaku w Dyplomach.
#[tokio::test]
async fn filtr_znaku_w_lacznosciach() {
    let (path, ..) = log().await;
    let mut app = boot(&path).await;
    open(&mut app, country(MONACO), None);
    assert_eq!((listed(&app).len(), &filter(&app).station_call), (2, &None));
    choose(&mut app, Some(HOME));
    assert_eq!(listed(&app).len(), 2, "pokazana lista się nie zmienia");
    open(&mut app, country(MONACO), Some("20M"));
    assert_eq!(listed(&app), ["3A2HOME"]);
    choose(&mut app, Some(OTHER));
    assert_eq!(listed(&app), ["3A2HOME"]);
    // QSO z nadpisanym znakiem należy do SP8XYZ.
    open(&mut app, country(497), None);
    assert_eq!(listed(&app), ["9A1OVER"]);

    open(&mut app, country(MONACO), None);
    assert_eq!(listed(&app), ["3A2OTHER"]);
    send(&mut app, Message::FilterStationCall(None));
    assert_eq!(listed(&app), ["3A2HOME", "3A2OTHER"]);
    assert_eq!(book(&app).my_call().map(String::as_str), Some(OTHER));
    send(&mut app, Message::FilterStationCall(Some(HOME.into())));
    assert_eq!(listed(&app), ["3A2HOME"]);
    let window = app.os_windows[&WindowKind::AwardContacts];
    let above = (0..160).step_by(6).flat_map(|y| (0..1400).step_by(8).map(move |x| Point::new(x as f32, y as f32)));
    let found = clicks(&app, window, SIZE, mouse::Button::Left, above).await;
    assert!(found.iter().any(|(_, m)| matches!(m, Message::ClearFilters(QsoTable::Award))));
    send(&mut app, Message::ClearFilters(QsoTable::Award));
    assert!(filter(&app).is_empty() && listed(&app).len() == 9);
    assert!(book(&app).filter.is_empty() && book(&app).view.len() == 9, "okno Log bez filtra znaku");
    drop(app);
    let _ = std::fs::remove_file(&path);
}
