//! Okno Łączności dyplomu (add-award-contacts-window): scenariusze specyfikacji na prawdziwym
//! widoku i prawdziwym logu.

use std::path::PathBuf;

use iced::{Point, mouse};
use oxilog_core::model::{ContactedRefs, DxccFields, QsoRecord};

use super::column_menu_tests::{clicks, send, sort};
use super::integration::{app_in_test_contest_with, finish, log_with_profile, open_book, until};
use super::*;
use crate::awards::{Award, ClosedAward, Group, Key, RefAward};
use crate::column_menu::ColumnMenu;
use crate::listview::{Filter, Sort, Subject};
use crate::ui::awards_view::AwardsMsg;

pub(super) const SIZE: Size = Size::new(1400.0, 800.0);
const LEFT: mouse::Button = mouse::Button::Left;
const ORDER: u16 = 246;
const MONACO: u16 = 260;

pub(super) fn record(call: &str, band: &str, mode: &str, dxcc: u16, profile: Uuid) -> QsoRecord {
    QsoRecord {
        id: Uuid::now_v7(),
        profile_id: Some(profile),
        qso_time: "2026-12-01T12:00:00Z".into(),
        operator: None,
        qso: oxilog_core::NewQso {
            call: call.into(),
            band: Some(band.into()),
            mode: mode.into(),
            dxcc: DxccFields { dxcc: Some(dxcc), ..Default::default() },
            ..Default::default()
        },
        qsl: Default::default(),
        upload: Default::default(),
        card_sent: Default::default(),
        adif_extra: None,
    }
}

/// Program z otwartym oknem Dyplomy: trzy QSO z 1A, jedno z 3A (tylko FT8, ze szczytem SOTA)
/// i dwa z lokatorem JO90.
async fn boot(mode: WindowMode) -> (App, PathBuf) {
    let (path, _, profile) = log_with_profile("Dom").await;
    let mut rows = vec![
        record("1A0C", "20M", "CW", ORDER, profile),
        record("1A0D", "20M", "FT8", ORDER, profile),
        record("1A0P", "40M", "SSB", ORDER, profile),
        record("3A2D", "40M", "FT8", MONACO, profile),
        record("SP9VHF", "2M", "SSB", 269, profile),
        record("SP9UHF", "70CM", "SSB", 269, profile),
    ];
    rows[2].qso.refs = ContactedRefs { sota_ref: Some("SP/BZ-001".into()), ..Default::default() };
    rows[3].qso.refs = ContactedRefs { sota_ref: Some("SP/BZ-001".into()), ..Default::default() };
    rows[0].qso.refs = ContactedRefs { sota_ref: Some("SP/BZ-001".into()), ..Default::default() };
    for r in &mut rows[4..] {
        r.qso.grid = Some("JO90".into());
    }
    let book = open_book(&path).await;
    book.import_qsos(rows, None).await.unwrap();
    book.close().await;
    let settings = Settings { window_mode: mode, internet: false, ..Settings::default().upgraded(Lang::Pl) };
    (start(settings, &path).await, path)
}

async fn start(settings: Settings, path: &std::path::Path) -> App {
    let (mut app, _task) = App::boot_with(settings, Some(path.to_owned()));
    until(&mut app, |app| {
        app.core.log.as_ref().is_some_and(|log| {
            log.rows.len() == 6 && log.awards.closed(ClosedAward::Dxcc).worked(Key::Num(ORDER)) && log.vucc.as_ref().is_ok_and(|v| v.worked(1) == 1)
        })
    })
    .await;
    app.cty = Some(std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()));
    app.big_cty = app.cty.clone();
    send(&mut app, Message::Cmd(Command::ShowWindow(WindowKind::Awards)));
    app
}

/// Znaki na liście okna, alfabetycznie.
pub(super) fn listed(app: &App) -> Vec<String> {
    let log = app.core.log.as_ref().unwrap();
    let mut calls: Vec<_> = log.award.view.iter().map(|&i| log.rows[i].call.clone()).collect();
    calls.sort();
    calls
}

pub(super) fn filter(app: &App) -> &Filter {
    &app.core.log.as_ref().unwrap().award.filter
}

pub(super) fn country(dxcc: u16) -> Subject {
    Subject::Closed(ClosedAward::Dxcc, Key::Num(dxcc))
}

pub(super) fn open(app: &mut App, subject: Subject, band: Option<&str>) {
    send(app, Message::AwardContacts(subject, band.map(str::to_owned)));
}

/// Wybory podmiotu po naciśnięciach w siatce punktów okna Dyplomy, na prawo od listy dyplomów;
/// `times` naciśnięć w każdym punkcie.
pub(super) async fn picks(app: &App, times: usize) -> Vec<(Point, Subject, Option<String>)> {
    let grid = (50..760).step_by(10).flat_map(|y| (210..1390).step_by(10).map(move |x| Point::new(x as f32, y as f32)));
    let points = grid.flat_map(|p| std::iter::repeat_n(p, times));
    let found = clicks(app, app.os_windows[&WindowKind::Awards], SIZE, LEFT, points).await;
    found.into_iter().filter_map(|(at, m)| if let Message::AwardContacts(s, b) = m { Some((at, s, b)) } else { None }).collect()
}

pub(super) fn select(app: &mut App, award: Award, search: &str) {
    send(app, Message::Awards(AwardsMsg::Select(award)));
    send(app, Message::Awards(AwardsMsg::Search(search.into())));
}

/// „Kliknięcie kraju”, „Dwuklik na literach pasma”, „Referencja SOTA”, „Podmiot bez łączności”
/// i „Podmiot niewidoczny w wybranej grupie emisji”.
#[tokio::test]
async fn klikniecia_w_tabelach() {
    let (mut app, path) = boot(WindowMode::Single).await;
    let dxcc = Award::Closed(ClosedAward::Dxcc);
    select(&mut app, dxcc, "malta");
    // Malta (9H) nie ma łączności, a zakon maltański (1A) ma.
    let single = picks(&app, 1).await;
    assert!(!single.is_empty() && single.iter().all(|(_, s, b)| (s, b) == (&country(ORDER), &None)), "sam opis: {single:?}");
    let columns = |found: &[(Point, Subject, Option<String>)]| found.iter().map(|(at, ..)| at.x).fold((f32::MAX, 0.0_f32), |(a, b), x| (a.min(x), b.max(x)));
    let (from, to) = columns(&single);
    assert!(from <= 215.0 && to > 500.0 && to < 556.0, "prefiks, kraj i kontynent: {from}–{to}");
    let double = picks(&app, 2).await;
    let mut bands: Vec<_> = double.iter().filter(|(at, ..)| at.x > to).filter_map(|(_, s, b)| Some((s.clone(), b.clone()?))).collect();
    bands.dedup();
    bands.sort_by(|a, b| a.1.cmp(&b.1));
    bands.dedup();
    assert_eq!(bands, [(country(ORDER), "20M".to_owned()), (country(ORDER), "40M".to_owned())], "tylko komórki z literami");

    select(&mut app, dxcc, "bouvet");
    assert!(picks(&app, 2).await.is_empty(), "podmiot bez łączności");
    send(&mut app, Message::Awards(AwardsMsg::Group(Group::Cw)));
    select(&mut app, dxcc, "monaco");
    let found = picks(&app, 2).await;
    assert!(!found.is_empty() && found.iter().all(|(_, s, b)| (s, b) == (&country(MONACO), &None)), "przy CW same „.”: {found:?}");
    for (_, s, b) in found.into_iter().take(1) {
        send(&mut app, Message::AwardContacts(s, b));
    }
    assert_eq!(listed(&app), ["3A2D"], "FT8 przy grupie CW");

    select(&mut app, Award::Ref(RefAward::Sota), "");
    let summit = Subject::Ref(RefAward::Sota, "SP/BZ-001".into());
    let single = picks(&app, 1).await;
    assert!(!single.is_empty() && single.iter().all(|(_, s, b)| (s, b) == (&summit, &None)), "{single:?}");
    let on_40 = picks(&app, 2).await.into_iter().find(|(_, _, b)| b.as_deref() == Some("40M")).unwrap();
    send(&mut app, Message::AwardContacts(on_40.1, on_40.2));
    assert_eq!(listed(&app), ["1A0P", "3A2D"]);
    drop(app);
    let _ = std::fs::remove_file(&path);
}

/// „Lokator na liście” i „Lokator na mapie” (`gridmap` sprawdza samą mapę).
#[tokio::test]
async fn lokatory_vucc() {
    let (mut app, path) = boot(WindowMode::Multi).await;
    send(&mut app, Message::Awards(AwardsMsg::Select(Award::Vucc)));
    for (category, band, call) in [(1, "2M", "SP9VHF"), (3, "70CM", "SP9UHF")] {
        send(&mut app, Message::Awards(AwardsMsg::VuccCategory(category)));
        assert!(picks(&app, 1).await.is_empty(), "pojedyncze kliknięcie");
        let found = picks(&app, 2).await;
        let subject = Subject::Vucc { square: "JO90".into(), satellite: false };
        assert!(found.iter().all(|(_, s, b)| s == &subject && b.as_deref() == Some(band)), "{found:?}");
        // Mapa zajmuje górne trzy czwarte, lista resztę.
        let (top, bottom) = found.iter().fold((f32::MAX, 0.0_f32), |(a, b), (at, ..)| (a.min(at.y), b.max(at.y)));
        assert!(top < 450.0 && bottom > 550.0, "mapa i lista: {top}–{bottom}");
        send(&mut app, Message::AwardContacts(found[0].1.clone(), found[0].2.clone()));
        assert_eq!(listed(&app), [call]);
    }
    drop(app);
    let _ = std::fs::remove_file(&path);
}

/// „Okno w trybie jednookienkowym”, „Kolejny podmiot”, „Nowy wybór czyści filtry”, „Łączności
/// dyplomu poza menu”, „Ponowne uruchomienie” i „Inny log”, w obu trybach okien.
#[tokio::test]
async fn okno_lacznosci_dyplomu() {
    use crate::geom::{pos2, vec2};
    for mode in [WindowMode::Single, WindowMode::Multi] {
        let (mut app, path) = boot(mode).await;
        let panes = app.ws.dock().panes();
        assert!(!app.ws.is_open(WindowKind::AwardContacts));
        open(&mut app, country(ORDER), None);
        let id = app.os_windows[&WindowKind::AwardContacts];
        assert_eq!((app.ws.dock().panes(), app.title(id).as_str()), (panes, "Łączności dyplomu – OxiLog"), "{mode:?}");
        assert_eq!(listed(&app), ["1A0C", "1A0D", "1A0P"]);
        assert_eq!(app.subject_text(&country(ORDER)), "DXCC: 1A Sov Mil Order of Malta");
        for menu in crate::menubar::MENUS {
            let entries = crate::menubar::entries(&app, menu.title);
            assert!(!entries.iter().any(|e| e.label.contains(&tr!("window-award-contacts"))), "{}", menu.title);
        }

        send(&mut app, Message::FilterMode(QsoTable::Award, Some("CW".into())));
        send(&mut app, Message::SortBy(QsoTable::Award, Column::Call));
        app.scroll[TableId::Award as usize] = 50.0;
        // Otwarte okno dostaje fokus.
        assert_eq!(app.handle(Message::AwardContacts(country(MONACO), None)).units(), 1);
        let _task = app.after_update();
        assert_eq!(app.os_windows[&WindowKind::AwardContacts], id, "to samo okno");
        assert_eq!(filter(&app), &Filter { subject: Some(country(MONACO)), ..Default::default() });
        assert_eq!((listed(&app), app.scroll[TableId::Award as usize]), (vec!["3A2D".to_owned()], 0.0));
        assert_eq!(app.core.log.as_ref().unwrap().award.sort.column, Column::Call, "sortowanie zostaje");
        for lang in [Lang::En, Lang::Pl] {
            crate::i18n::set_lang(lang);
            drop(app.view(id));
        }

        // Zamknięcie Dyplomów nie zamyka okna.
        send(&mut app, Message::Close(WindowKind::Awards));
        assert!(app.os_windows.contains_key(&WindowKind::AwardContacts) && !app.os_windows.contains_key(&WindowKind::Awards));

        let place = Rect::from_min_size(pos2(120.0, 90.0), vec2(800.0, 400.0));
        app.ws.set_rect(WindowKind::AwardContacts, place);
        let saved = app.snapshot();
        assert!(app.ws.is_open(WindowKind::AwardContacts) && !saved.layout(mode).open.contains(&WindowKind::AwardContacts));
        // Ten sam plik otwarty jeszcze raz działa jak inny log.
        app.open_log(path.clone());
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.award.filter.is_empty() && log.rows.len() == 6)).await;
        assert!(!app.ws.is_open(WindowKind::AwardContacts) && !app.os_windows.contains_key(&WindowKind::AwardContacts), "inny log");
        open(&mut app, country(ORDER), None);
        app.core.send(Request::CloseLog, Kind::Close);
        until(&mut app, |app| app.core.log.is_none()).await;
        assert!(!app.ws.is_open(WindowKind::AwardContacts), "log zamknięty");
        drop(app);

        let saved: Settings = ron::from_str(&ron::to_string(&saved).unwrap()).unwrap();
        let mut app = start(saved.upgraded(Lang::Pl), &path).await;
        assert!(!app.ws.is_open(WindowKind::AwardContacts), "{mode:?}: po starcie zamknięte");
        open(&mut app, country(ORDER), None);
        assert_eq!(app.ws.restore_rect(WindowKind::AwardContacts), Some(place));
        drop(app);
        let _ = std::fs::remove_file(&path);
    }
}

/// „Zawężenie listy”, „Zmiana pasma”, „Czyszczenie filtrów”, usunięcie podmiotu i sortowanie
/// niezależne od okna Log.
#[tokio::test]
async fn filtry_niezalezne_od_logu() {
    let (mut app, path) = boot(WindowMode::Single).await;
    open(&mut app, country(ORDER), Some("20M"));
    assert_eq!(listed(&app), ["1A0C", "1A0D"]);
    send(&mut app, Message::FilterMode(QsoTable::Award, Some("CW".into())));
    assert_eq!(listed(&app), ["1A0C"]);
    send(&mut app, Message::SortBy(QsoTable::Award, Column::Call));
    let log = app.core.log.as_ref().unwrap();
    assert!(log.filter.is_empty() && log.view.len() == 6 && sort(&app) == Sort::default(), "okno Log bez zmian");
    send(&mut app, Message::FilterBand(QsoTable::Log, Some("70CM".into())));
    assert_eq!((listed(&app).len(), app.core.log.as_ref().unwrap().view.len()), (1, 1));

    send(&mut app, Message::FilterMode(QsoTable::Award, None));
    send(&mut app, Message::FilterBand(QsoTable::Award, None));
    assert_eq!(listed(&app), ["1A0C", "1A0D", "1A0P"]);
    send(&mut app, Message::FilterBand(QsoTable::Award, Some("40M".into())));
    send(&mut app, Message::ClearSubject);
    assert_eq!(listed(&app), ["1A0P", "3A2D"], "pasmo zostaje");
    open(&mut app, country(ORDER), Some("20M"));
    send(&mut app, Message::ClearFilters(QsoTable::Award));
    assert!(filter(&app).is_empty() && listed(&app).len() == 6);
    assert_eq!(app.core.log.as_ref().unwrap().filter.band.as_deref(), Some("70CM"));

    // Ukryta kolumna sortowania przywraca domyślne tylko w swoim oknie.
    send(&mut app, Message::SortBy(QsoTable::Log, Column::Name));
    send(&mut app, Message::ColumnShow(QsoTable::Award, Column::Call, false));
    assert_eq!((app.core.log.as_ref().unwrap().award.sort, sort(&app).column), (Sort::default(), Column::Name));
    drop(app);
    let _ = std::fs::remove_file(&path);
}

/// Filtry, menu kolumn i szerokości na widoku okna w obu trybach.
#[tokio::test]
async fn widok_okna() {
    for mode in [WindowMode::Single, WindowMode::Multi] {
        let (mut app, path) = boot(mode).await;
        open(&mut app, country(ORDER), Some("20M"));
        let id = app.table_window(QsoTable::Award);
        assert_eq!(id, app.os_windows[&WindowKind::AwardContacts]);
        let line = || (0..800).step_by(4).map(|y| Point::new(40.0, y as f32));
        let right = clicks(&app, id, SIZE, mouse::Button::Right, line()).await;
        let (header, _) = right.iter().find(|(_, m)| matches!(m, Message::ColumnMenu(Some(ColumnMenu { table: QsoTable::Award, .. })))).unwrap();
        let left = clicks(&app, id, SIZE, LEFT, line()).await;
        assert!(left.iter().any(|(_, m)| matches!(m, Message::SortBy(QsoTable::Award, Column::Time))));
        let rows: std::collections::BTreeSet<_> = left.iter().filter_map(|(_, m)| if let Message::RowClick(id) = m { Some(*id) } else { None }).collect();
        assert_eq!(rows.len(), 2);
        // Nad tabelą: usunięcie podmiotu i czyszczenie filtrów.
        let above = (0..header.y as i32).step_by(6).flat_map(|y| (0..1400).step_by(8).map(move |x| Point::new(x as f32, y as f32)));
        let above = clicks(&app, id, SIZE, LEFT, above).await;
        assert!(above.iter().any(|(_, m)| matches!(m, Message::ClearSubject)));
        assert!(above.iter().any(|(_, m)| matches!(m, Message::ClearFilters(QsoTable::Award))));

        send(&mut app, Message::ColumnMenu(Some(ColumnMenu { table: QsoTable::Award, at: Point::ORIGIN })));
        let menu = clicks(&app, id, Size::new(1400.0, 1800.0), LEFT, (0..1800).step_by(4).map(|y| Point::new(20.0, y as f32))).await;
        assert!(menu.iter().any(|(_, m)| matches!(m, Message::ColumnShow(QsoTable::Award, Column::Qth, false))));
        send(&mut app, Message::Close(WindowKind::AwardContacts));
        assert!(app.column_menu.is_none(), "zamknięcie okna zamyka menu");
        drop(app);
        let _ = std::fs::remove_file(&path);
    }
}

/// „Edycja QSO z okna Łączności dyplomu”, „Zmiana kraju w Edycji QSO” oraz zapis i usunięcie QSO.
#[tokio::test]
async fn edycja_i_odswiezanie() {
    for mode in [WindowMode::Single, WindowMode::Multi] {
        let (mut app, path) = boot(mode).await;
        open(&mut app, country(ORDER), Some("20M"));
        let id = app.os_windows[&WindowKind::AwardContacts];
        let points = (0..800).step_by(8).flat_map(|y| std::iter::repeat_n(Point::new(40.0, y as f32), 2));
        let qso = clicks(&app, id, SIZE, LEFT, points).await.into_iter().find_map(|(_, m)| if let Message::RowOpen(id) = m { Some(id) } else { None }).unwrap();
        // W trybie jednookienkowym na wierzch wraca okno główne, w którym jest Edycja QSO.
        let raise = app.handle(Message::RowOpen(qso));
        assert_eq!(raise.units(), if mode == WindowMode::Single { 2 } else { 0 }, "{mode:?}");
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
        assert!(app.ws.is_open(WindowKind::EditQso));
        assert_eq!(app.os_windows.contains_key(&WindowKind::EditQso), mode == WindowMode::Multi);
        send(&mut app, Message::Edit(EditField::Dxcc, MONACO.to_string()));
        send(&mut app, Message::EditSave);
        until(&mut app, |app| listed(app).len() == 1).await;
        let kept = filter(&app).clone();
        assert_eq!((kept.subject, kept.band.as_deref()), (Some(country(ORDER)), Some("20M")));

        let profile = app.core.log.as_ref().unwrap().profiles[0].id;
        let left = app.core.log.as_ref().unwrap().award.view[0];
        let left = app.core.log.as_ref().unwrap().rows[left].id;
        app.core.send(Request::DeleteQso { id: left }, Kind::QsoDeleted(left));
        until(&mut app, |app| listed(app).is_empty()).await;
        send(&mut app, Message::PickProfile(profile));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
        for (field, value) in [(EntryField::Call, "1A0NEW"), (EntryField::Freq, "14025")] {
            send(&mut app, Message::Entry(field, value.into()));
        }
        send(&mut app, Message::EntrySubmit);
        until(&mut app, |app| listed(app) == ["1A0NEW"]).await;

        // Zamknięte okno nie ma listy.
        send(&mut app, Message::Close(WindowKind::AwardContacts));
        send(&mut app, Message::SortBy(QsoTable::Log, Column::Call));
        assert!(app.core.log.as_ref().unwrap().award.view.is_empty());
        drop(app);
        let _ = std::fs::remove_file(&path);
    }
}

/// „Wybór podmiotu w zawodach” i „Łączności dyplomu niezależne od trybu pracy”.
#[tokio::test]
async fn okno_w_trybie_contest() {
    let (mut app, path, catalog) = app_in_test_contest_with("test-serial-zone", &[]).await;
    let contest = app.active_contest.as_ref().unwrap().profile;
    let home = app.core.log.as_ref().unwrap().profiles.iter().find(|p| p.id != contest).map(|p| p.id);
    let mut row = record("1A0HOME", "20M", "CW", ORDER, contest);
    row.profile_id = home;
    let book = open_book(&path).await;
    book.import_qsos(vec![row], None).await.unwrap();
    book.close().await;
    app.core.send(Request::ListQsoRows, Kind::Load);
    until(&mut app, |app| app.core.log.as_ref().unwrap().rows.iter().any(|r| r.call == "1A0HOME")).await;
    let before = app.core.log.as_ref().unwrap().filter.clone();
    assert_eq!(before.profile, Some(Some(contest)));

    open(&mut app, country(ORDER), None);
    assert_eq!(listed(&app), ["1A0HOME"]);
    assert_eq!(app.core.log.as_ref().unwrap().filter, before);
    assert_eq!(app.settings.visible_columns(QsoTable::Award, true).len(), 14, "bez kolumn wymiany");
    drop(app.view(app.os_windows[&WindowKind::AwardContacts]));
    send(&mut app, Message::FilterProfile(QsoTable::Award, Some(Some(contest))));
    assert!(listed(&app).is_empty(), "filtr profilu odblokowany");
    send(&mut app, Message::ClearFilters(QsoTable::Award));
    assert!(filter(&app).is_empty());

    open(&mut app, country(ORDER), Some("20M"));
    let kept = filter(&app).clone();
    app.toggle_contest();
    let _task = app.after_update();
    assert_eq!((app.settings.work_mode, app.ws.work_mode()), (WorkMode::Standard, WorkMode::Standard));
    assert!(app.os_windows.contains_key(&WindowKind::AwardContacts));
    assert_eq!((filter(&app), listed(&app)), (&kept, vec!["1A0HOME".to_owned()]));
    finish(app, path, catalog);
}
