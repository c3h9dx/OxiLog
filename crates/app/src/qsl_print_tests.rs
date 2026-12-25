//! Okno „Drukuj karty QSL” i menu QSL (add-qsl-label-printing), na prawdziwym widoku okna
//! i z atrapą programu do PDF.

use std::path::Path;

use iced::advanced::renderer::{Headless, Style};
use iced::advanced::{Layout, Renderer as _, layout::Limits, widget::Tree};
use iced::{Rectangle, Theme, mouse};
use oxilog_core::qsl::QslSource;
use oxilog_core::model::{CardEdit, CardSent, CardState, CardVia, QsoRecord};

use super::cluster_radio_tabs_tests::Ui;
use super::column_menu_tests::{clicks, send};
use super::integration::{log_count, log_with_profile, open_book, until};
use super::settings_tabs_tests::Found;
use super::*;
use crate::applog::Level;
use crate::qsl_labels::{LabelFormat, Qr};
use crate::qsl_print::{Action, Field, Opener, Printer, SOURCE, ViaFilter};

const KIND: WindowKind = WindowKind::QslPrint;
const BUREAU: Option<CardVia> = Some(CardVia::Bureau);

fn record(profile: Uuid, call: &str, minute: usize, state: CardState, via: Option<CardVia>) -> QsoRecord {
    QsoRecord {
        id: Uuid::now_v7(),
        profile_id: Some(profile),
        qso_time: format!("2026-12-01T{:02}:{:02}:00Z", minute / 60, minute % 60),
        operator: None,
        qso: NewQso { call: call.into(), band: Some("20M".into()), mode: "CW".into(), rst_sent: Some("599".into()), ..Default::default() },
        qsl: Default::default(),
        upload: Default::default(),
        card_sent: CardSent { state, via, ..Default::default() },
        adif_extra: None,
    }
}

/// Program z logiem `cards` i otwartym oknem; PDF otwiera atrapa z wynikiem `opened`.
async fn boot(mode: WindowMode, cards: &[(&str, CardState, Option<CardVia>)], opened: Result<(), String>) -> (App, PathBuf, Vec<Uuid>) {
    let (path, _, profile) = log_with_profile("Dom").await;
    let records: Vec<_> = cards.iter().enumerate().map(|(n, (call, state, via))| record(profile, call, n, *state, *via)).collect();
    let ids = records.iter().map(|r| r.id).collect();
    let book = open_book(&path).await;
    book.import_qsos(records, None).await.unwrap();
    book.close().await;
    let settings = Settings { window_mode: mode, internet: false, ..Settings::default().upgraded(Lang::Pl) };
    let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
    app.qsl.printer = Printer::Viewer(Arc::new(move |path: &Path| {
        assert!(std::fs::read(path).unwrap().starts_with(b"%PDF"));
        opened.clone()
    }));
    until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == cards.len() && log.profiles.len() == 1)).await;
    send(&mut app, Message::Cmd(Command::ShowWindow(KIND)));
    loaded(&mut app).await;
    (app, path, ids)
}

async fn loaded(app: &mut App) {
    until(app, |app| app.core.pending_count() == 0 && app.core.log.as_ref().is_some_and(|l| l.cards.is_some() && !l.cards_stale)).await;
}

fn done(app: App, path: PathBuf) {
    drop(app);
    let _ = std::fs::remove_file(path);
}

fn act(app: &mut App, action: Action) {
    send(app, Message::QslPrint(action));
}

/// Atrapa podglądu z `boot`. Poza macOS `Printer` ma tylko ten wariant.
#[allow(irrefutable_let_patterns)]
fn viewer(app: &App) -> Opener {
    let Printer::Viewer(opener) = app.qsl.printer.clone() else { panic!("bez atrapy") };
    opener
}

/// Wydruk: polecenie i wynik z atrapy, tak jak zrobiłaby to pętla iced.
async fn print(app: &mut App, action: Action) {
    act(app, action);
    let message = app.qsl.opening(viewer(app)).await;
    send(app, message);
}

fn window_size() -> Size {
    let size = KIND.default_size();
    Size::new(size.x, size.y)
}

async fn found(app: &App) -> Found {
    let mut found = Found::default();
    Ui::new(window_size()).await.operate(app.view(app.os_windows[&KIND]), &mut found);
    found
}

async fn has(app: &App, text: &str) -> bool {
    found(app).await.texts.iter().any(|(_, t)| t == text)
}

/// Komunikaty z kliknięcia tekstu.
async fn click(app: &App, text: &str) -> Vec<Action> {
    let at = found(app).await.text(text).center();
    let messages = clicks(app, app.os_windows[&KIND], window_size(), mouse::Button::Left, [at]).await;
    messages.into_iter().filter_map(|(_, m)| if let Message::QslPrint(a) = m { Some(a) } else { None }).collect()
}

async fn enabled(app: &App, key: &str) -> bool {
    !click(app, &crate::i18n::tr(key)).await.is_empty()
}

fn calls(app: &App) -> Vec<&str> {
    app.chosen_cards().iter().map(|g| g.key.call.as_str()).collect()
}

async fn states(app: App, path: &Path, ids: &[Uuid]) -> Vec<(CardState, Option<String>)> {
    drop(app);
    let book = open_book(path).await;
    let mut out = Vec::new();
    for id in ids {
        let card = book.qso(*id).await.unwrap().card_sent;
        out.push((card.state, card.date));
    }
    book.close().await;
    out
}

// ---- Menu (2.1) -----------------------------------------------------------------------------

/// „Układ menu QSL”, „Menu QSL bez logu”, „Import przy wyłączonym serwisie” i „Menu Log bez
/// importu potwierdzeń”.
#[tokio::test]
async fn menu_qsl() {
    let (app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
    let entries = crate::menubar::entries(&app, "menu-qsl");
    let labels: Vec<_> = entries.iter().map(|e| (e.separated, e.label.as_str())).collect();
    assert_eq!(
        labels,
        [
            (false, "Drukuj karty…"),
            (false, "Importuj prośby o karty z Club Log…"),
            (true, "Wyślij oczekujące do LoTW"),
            (false, "Pobierz potwierdzenia z LoTW"),
            (false, "Importuj potwierdzenia LoTW z ADIF…"),
            (true, "Wyślij oczekujące do eQSL"),
            (false, "Pobierz potwierdzenia z eQSL"),
            (false, "Importuj potwierdzenia eQSL z ADIF…"),
        ]
    );
    assert!(entries.iter().all(|e| !e.enabled), "bez logu");
    drop(app);

    // Serwisy są wyłączone: działa druk i wszystkie importy.
    let (app, path, _) = boot(WindowMode::Multi, &[], Ok(())).await;
    let enabled: Vec<_> = crate::menubar::entries(&app, "menu-qsl").into_iter().filter(|e| e.enabled).map(|e| e.command).collect();
    let imports = [QslSource::Lotw, QslSource::Eqsl].map(Command::ImportConfirmations);
    assert_eq!(enabled, [Command::ShowWindow(KIND), Command::ImportCardRequests, imports[0], imports[1]]);
    let log_menu: Vec<_> = crate::menubar::entries(&app, "menu-log").into_iter().map(|e| e.command).collect();
    assert!(log_menu.contains(&Command::ImportAdif) && log_menu.contains(&Command::ExportAdif));
    assert!(!log_menu.iter().any(|c| matches!(c, Command::ImportConfirmations(_))));
    assert!(!crate::menubar::entries(&app, "menu-window").iter().any(|e| e.command == Command::ToggleWindow(KIND)));
    done(app, path);
}

/// „Import potwierdzeń w menu QSL” i „Rezygnacja z wyboru pliku”: bez pytania o rodzaj, wpis
/// w Dzienniku przy imporcie.
#[tokio::test]
async fn import_potwierdzen_z_menu() {
    let (mut app, path, ids) = boot(WindowMode::Multi, &[("DL1ABC", CardState::Queued, None)], Ok(())).await;
    send(&mut app, Message::Cmd(Command::ImportConfirmations(QslSource::Eqsl)));
    assert_eq!(app.top_main_dialog(), None, "bez okna z pytaniem");
    send(&mut app, Message::QslFile(QslSource::Eqsl, None));
    assert_eq!(app.top_main_dialog(), None);

    let entries = || crate::applog::with(|l| l.shown(crate::applog::Level::Info).filter(|e| e.line().contains(&tr!("msg-qsl-import-running"))).count());
    let before = entries();
    let file = path.with_extension("adi");
    std::fs::write(&file, "<EOH><CALL:6>DL1ABC<BAND:3>20M<MODE:2>CW<QSO_DATE:8>20261201<TIME_ON:6>000000<QSL_RCVD:1>Y<EOR>").unwrap();
    send(&mut app, Message::QslFile(QslSource::Eqsl, Some(file.clone())));
    until(&mut app, |app| app.core.log.as_ref().unwrap().report.is_some()).await;
    assert!(entries() > before, "wpis w Dzienniku");
    assert_eq!(app.core.log.as_ref().unwrap().report.as_ref().unwrap().title, tr!("report-qsl-title"));
    drop(app);
    let book = open_book(&path).await;
    let qsl = book.qso(ids[0]).await.unwrap().qsl;
    assert!(qsl.eqsl.received() && !qsl.lotw.received(), "potwierdzenie rodzaju z polecenia");
    book.close().await;
    let _ = std::fs::remove_file(file);
    let _ = std::fs::remove_file(path);
}

// ---- Okno i lista kart (4.1) ----------------------------------------------------------------

/// „Logowanie przy otwartym oknie”, ponowne polecenie i zamknięcie razem z logiem.
#[tokio::test]
async fn okno_osobne_i_z_logiem() {
    for mode in [WindowMode::Single, WindowMode::Multi] {
        let (mut app, path, _) = boot(mode, &[("DL1ABC", CardState::Queued, None)], Ok(())).await;
        let id = app.os_windows[&KIND];
        assert!(!app.ws.dock().panes().contains(&KIND) && !app.main_blocked());
        assert_eq!(app.title(id), "Drukuj karty QSL – OxiLog");

        let profile = app.core.log.as_ref().unwrap().profiles[0].id;
        app.core.send(Request::SetActiveProfile { id: profile }, Kind::Session);
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile().is_some()).await;
        for (field, text) in [(EntryField::Call, "SP1ABC"), (EntryField::Freq, "14025")] {
            send(&mut app, Message::Entry(field, text.into()));
        }
        send(&mut app, Message::EntrySubmit);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 2).await;
        assert_eq!(app.os_windows.get(&KIND), Some(&id), "{mode:?}");

        send(&mut app, Message::Cmd(Command::ShowWindow(KIND)));
        assert_eq!(app.os_windows.get(&KIND), Some(&id), "ponowne polecenie");

        app.core.send(Request::CloseLog, Kind::Close);
        until(&mut app, |app| app.core.log.is_none()).await;
        assert!(!app.os_windows.contains_key(&KIND));
        done(app, path);
    }
}

/// „Tylko karty z kolejki”, „Ograniczenie do biura” i wyłączenie grupy.
#[tokio::test]
async fn lista_kart_z_kolejki() {
    let cards = [
        ("DL1ABC", CardState::Queued, BUREAU),
        ("DL1ABC", CardState::Queued, BUREAU),
        ("OK1XYZ", CardState::Sent, BUREAU),
        ("G4ABC", CardState::Requested, None),
        ("5X7W", CardState::Queued, Some(CardVia::Direct)),
    ];
    let (mut app, path, _) = boot(WindowMode::Multi, &cards, Ok(())).await;
    assert_eq!(calls(&app), ["DL1ABC", "5X7W"], "wszystkie wybrane");
    let texts = found(&app).await;
    texts.text("DL1ABC");
    texts.text("5X7W");
    texts.text("Wybrane QSO: 3, naklejki: 2, strony: 1");
    assert!(!texts.texts.iter().any(|(_, t)| t == "OK1XYZ" || t == "G4ABC"));

    act(&mut app, Action::Via(ViaFilter::Only(BUREAU)));
    assert_eq!(calls(&app), ["DL1ABC"]);
    assert!(has(&app, "Wybrane QSO: 2, naklejki: 1, strony: 1").await && !has(&app, "5X7W").await);
    print(&mut app, Action::Print).await;
    assert_eq!(app.qsl.ask.as_ref().unwrap().ids.len(), 2, "wydruk tylko z biura");
    act(&mut app, Action::Via(ViaFilter::Only(None)));
    assert!(has(&app, &tr!("qsl-print-none")).await && !enabled(&app, "qsl-print-print").await);

    act(&mut app, Action::Via(ViaFilter::All));
    let key = app.chosen_cards()[0].key.clone();
    act(&mut app, Action::Group(key.clone(), false));
    assert_eq!(calls(&app), ["5X7W"]);
    assert!(has(&app, "DL1ABC").await, "wyłączona zostaje na liście");
    act(&mut app, Action::Group(key.clone(), true));
    act(&mut app, Action::Group(key, false));

    // Ponownie otwarte okno: wszystko wybrane, pierwsza naklejka i bez pytania.
    act(&mut app, Action::Start(4));
    let id = app.os_windows[&KIND];
    send(&mut app, Message::Event(id, Event::Window(window::Event::CloseRequested), false));
    let _task = app.after_update();
    assert!(!app.os_windows.contains_key(&KIND) && app.qsl.ask.is_none());
    send(&mut app, Message::Cmd(Command::ShowWindow(KIND)));
    assert_eq!((calls(&app), app.qsl.start(&app.settings.labels)), (vec!["DL1ABC", "5X7W"], 0));
    done(app, path);
}

/// „Pusta kolejka” i „Karta dodana przy otwartym oknie”.
#[tokio::test]
async fn pusta_kolejka_i_dodana_karta() {
    let (mut app, path, ids) = boot(WindowMode::Single, &[("F5ABC", CardState::No, None)], Ok(())).await;
    assert!(has(&app, &tr!("qsl-print-empty")).await);
    assert!(!enabled(&app, "qsl-print-print").await);
    assert!(enabled(&app, "qsl-print-test").await, "strona próbna bez kart");

    let _task = app.open_edit(ids[0]);
    until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
    send(&mut app, Message::EditCardState(CardState::Queued));
    send(&mut app, Message::EditSave);
    until(&mut app, |app| !app.chosen_cards().is_empty()).await;
    assert_eq!(calls(&app), ["F5ABC"]);
    assert!(enabled(&app, "qsl-print-print").await);
    done(app, path);
}

// ---- Arkusz (3.3, 4.1) ----------------------------------------------------------------------

/// Kliknięcie naklejki na rysunku wybiera pierwszą wolną.
#[tokio::test]
async fn klikniecie_piatej_naklejki() {
    let calls: Vec<String> = (0..20).map(|n| format!("DL{n}ABC")).collect();
    let cards: Vec<_> = calls.iter().map(|c| (c.as_str(), CardState::Queued, None)).collect();
    let (mut app, path, _) = boot(WindowMode::Multi, &cards, Ok(())).await;
    assert!(has(&app, "Wybrane QSO: 20, naklejki: 20, strony: 1").await);
    let size = window_size();
    // Siatka punktów prawej kolumny, gęstsza niż naklejki na rysunku.
    let from = found(&app).await.text(&tr!("qsl-print-start"));
    let to = found(&app).await.text("Wybrane QSO: 20, naklejki: 20, strony: 1");
    let xs = (0..).map(|n| from.x + 12.0 * n as f32).take_while(|x| *x < size.width);
    let points: Vec<Point> = xs.flat_map(|x| (0..).map(|n| from.y + from.height + 12.0 * n as f32).take_while(|y| *y < to.y).map(move |y| Point::new(x, y))).collect();
    let messages = clicks(&app, app.os_windows[&KIND], size, mouse::Button::Left, points).await;
    let hit: std::collections::BTreeSet<usize> =
        messages.iter().filter_map(|(_, m)| if let Message::QslPrint(Action::Start(n)) = m { Some(*n) } else { None }).collect();
    assert_eq!(hit, (0..21).collect(), "każda naklejka reaguje");
    let fifth = messages.into_iter().map(|(_, m)| m).find(|m| matches!(m, Message::QslPrint(Action::Start(4)))).unwrap();
    send(&mut app, fifth);
    assert!(has(&app, "Wybrane QSO: 20, naklejki: 20, strony: 2").await);
    done(app, path);
}

/// „Własny format” po ponownym uruchomieniu, „Naklejki poza stroną” i niepoprawne wpisy.
#[tokio::test]
async fn wlasny_format_i_bledy() {
    let (mut app, path, _) = boot(WindowMode::Multi, &[("DL1ABC", CardState::Queued, None)], Ok(())).await;
    act(&mut app, Action::Start(20));
    act(&mut app, Action::Format(LabelFormat::Custom));
    let field = |app: &mut App, f: Field, text: &str| act(app, Action::Field(f, text.into()));
    let values = ["99,1", "33.9", "2", "8", "4,65", "12,9", "101,6", "33,9"];
    for (f, text) in Field::SHEET.into_iter().zip(values) {
        field(&mut app, f, text);
        assert_eq!(app.qsl.text(f, &app.settings.labels), text, "pole nie zmienia wpisu");
    }
    assert_eq!(app.qsl.start(&app.settings.labels), 0, "miejsca 21 nie ma na tym arkuszu");
    field(&mut app, Field::OffsetX, "1,0");
    field(&mut app, Field::OffsetY, "-0,5");
    assert!(app.qsl.problem(&app.settings.labels).is_none() && enabled(&app, "qsl-print-print").await);
    let back: Settings = ron::from_str(&ron::to_string(&app.settings).unwrap()).unwrap();
    assert_eq!((back.labels.sheet().count(), back.labels.sheet().at(1)), (16, (106.25, 12.9)));
    assert_eq!((back.labels.offset_x, back.labels.offset_y), (1.0, -0.5));

    for (f, text, good, key) in [
        (Field::Cols, "4", "2", "qsl-print-too-wide"),
        (Field::Rows, "9", "8", "qsl-print-too-high"),
        (Field::Height, "10", "33,9", "qsl-print-too-small"),
        (Field::StepY, "30", "33,9", "qsl-print-overlap"),
        (Field::OffsetX, "20,5", "1", "qsl-print-bad-offset"),
    ] {
        field(&mut app, f, text);
        assert!(has(&app, &crate::i18n::tr(key)).await, "{key}");
        for button in ["qsl-print-print", "qsl-print-test"] {
            assert!(!enabled(&app, button).await, "{key} {button}");
        }
        field(&mut app, f, good);
    }
    field(&mut app, Field::Width, "abc");
    assert!(has(&app, &tr!("qsl-print-bad-number", field = Field::Width.label())).await);
    assert_eq!((app.qsl.text(Field::Width, &app.settings.labels).as_str(), app.settings.labels.custom.width), ("abc", 99.1));
    act(&mut app, Action::Format(LabelFormat::AveryL7160));
    assert!(app.qsl.problem(&app.settings.labels).is_none(), "pola własnego formatu nie dotyczą Avery");
    done(app, path);
}

/// Plik ustawień sprzed zmiany.
#[test]
fn ustawienia_bez_pol_arkusza() {
    let s: Settings = ron::from_str("(version: 3)").unwrap();
    assert_eq!(s.labels, crate::qsl_labels::LabelSettings::default());
    assert_eq!((s.labels.format, s.labels.sheet().count()), (LabelFormat::AveryL7160, 21));
}

// ---- Druk i oznaczanie (4.3, 4.4) -----------------------------------------------------------

/// 24 QSO na 18 naklejkach jednej strony.
fn eighteen_labels() -> Vec<String> {
    (0..24).map(|n| format!("DL{}ABC", n % 18)).collect()
}

/// „Otwarcie PDF”, „Wydruk udany” i usunięcie pliku przy zamknięciu programu.
#[tokio::test]
async fn wydruk_i_oznaczenie() {
    let calls = eighteen_labels();
    let cards: Vec<_> = calls.iter().map(|c| (c.as_str(), CardState::Queued, BUREAU)).collect();
    let (mut app, path, ids) = boot(WindowMode::Multi, &cards, Ok(())).await;
    assert!(has(&app, &tr!("qsl-print-reminder")).await);
    let opened = log_count(Level::Info, SOURCE, &["QSL labels: PDF opened: labels=18, qsos=24, pages=1"]);
    let marked = log_count(Level::Info, SOURCE, &["QSL labels: marked as sent: qsos=24"]);
    act(&mut app, Action::Print);
    assert!(app.qsl.ask.is_none() && !enabled(&app, "qsl-print-print").await, "drugi druk dopiero po wyniku");
    let message = app.qsl.opening(viewer(&app)).await;
    send(&mut app, message);
    assert_eq!(log_count(Level::Info, SOURCE, &["QSL labels: PDF opened: labels=18, qsos=24, pages=1"]), opened + 1);
    assert!(has(&app, "Czy oznaczyć wydrukowane karty jako wysłane? QSO: 24").await);
    let file = app.qsl.file.path().unwrap().to_owned();
    assert!(file.is_file());

    for action in click(&app, &tr!("qsl-print-mark")).await {
        act(&mut app, action);
    }
    until(&mut app, |app| app.qsl.ask.is_none()).await;
    loaded(&mut app).await;
    assert_eq!(log_count(Level::Info, SOURCE, &["QSL labels: marked as sent: qsos=24"]), marked + 1);
    assert!(app.chosen_cards().is_empty() && has(&app, &tr!("qsl-print-empty")).await);

    // Następny druk nadpisuje ten sam plik.
    print(&mut app, Action::TestPage).await;
    assert_eq!(app.qsl.file.path(), Some(file.as_path()));
    let _task = app.quit();
    assert!(!file.exists());
    let today = oxilog_core::time::today_adif();
    assert!(states(app, &path, &ids).await.iter().all(|s| *s == (CardState::Sent, Some(today.clone()))));
    let _ = std::fs::remove_file(path);
}

/// „Zacięty papier” i strona próbna bez pytania.
#[tokio::test]
async fn odmowa_i_strona_probna() {
    let (mut app, path, ids) = boot(WindowMode::Multi, &[("DL1ABC", CardState::Queued, None), ("DL2ABC", CardState::Queued, None)], Ok(())).await;
    print(&mut app, Action::Print).await;
    for action in click(&app, &tr!("qsl-print-keep")).await {
        act(&mut app, action);
    }
    assert!(app.qsl.ask.is_none());
    assert_eq!(calls(&app), ["DL1ABC", "DL2ABC"]);

    // Pytanie znika przy następnym druku, a strona próbna nie zadaje nowego.
    print(&mut app, Action::Print).await;
    assert!(app.qsl.ask.is_some());
    print(&mut app, Action::TestPage).await;
    assert!(app.qsl.ask.is_none() && app.qsl.error.is_none() && !app.qsl.busy());
    app.qsl.file.remove();
    assert_eq!(states(app, &path, &ids).await, vec![(CardState::Queued, None); 2]);
    let _ = std::fs::remove_file(path);
}

/// Rezygnacja w oknie drukowania i spóźniony wynik wcześniejszego druku.
#[tokio::test]
async fn rezygnacja_bez_pytania() {
    let (mut app, path, _) = boot(WindowMode::Multi, &[("DL1ABC", CardState::Queued, None)], Ok(())).await;
    act(&mut app, Action::Print);
    act(&mut app, Action::Done(1, Ok(false)));
    assert!(app.qsl.ask.is_none() && app.qsl.error.is_none() && !app.qsl.busy());
    act(&mut app, Action::Print);
    act(&mut app, Action::Done(1, Ok(true)));
    assert!(app.qsl.ask.is_none() && app.qsl.busy(), "wynik poprzedniego druku");
    act(&mut app, Action::Done(2, Ok(true)));
    assert!(app.qsl.ask.is_some());
    app.qsl.file.remove();
    done(app, path);
}

/// „Karta zmieniona w międzyczasie”.
#[tokio::test]
async fn karta_zmieniona_przed_oznaczeniem() {
    let (mut app, path, ids) = boot(WindowMode::Multi, &[("DL1ABC", CardState::Queued, None), ("DL2ABC", CardState::Queued, None)], Ok(())).await;
    print(&mut app, Action::Print).await;
    let book = open_book(&path).await;
    let q = book.qso(ids[0]).await.unwrap();
    let card_sent = CardEdit { state: Some((CardState::Ignored, None)), ..Default::default() };
    app.core.send(Request::EditQso { id: ids[0], edit: Box::new(QsoEdit { card_sent, ..q.to_edit() }) }, Kind::EditSaved);
    book.close().await;
    until(&mut app, |app| calls(app) == ["DL2ABC"]).await;
    act(&mut app, Action::Mark);
    until(&mut app, |app| app.qsl.ask.is_none()).await;
    app.qsl.file.remove();
    let states = states(app, &path, &ids).await;
    assert_eq!([states[0].0, states[1].0], [CardState::Ignored, CardState::Sent]);
    let _ = std::fs::remove_file(path);
}

/// „Brak programu do PDF” i „Wpis o błędzie”; błąd oznaczania zostawia pytanie.
#[tokio::test]
async fn bledy_druku_i_oznaczania() {
    let reason = format!("no application {}", Uuid::now_v7());
    let (mut app, path, ids) = boot(WindowMode::Multi, &[("DL1ABC", CardState::Queued, None)], Err(reason.clone())).await;
    print(&mut app, Action::Print).await;
    assert!(app.qsl.ask.is_none());
    assert!(has(&app, &tr!("qsl-print-failed", error = reason.as_str())).await);
    let text = format!("QSL labels: printing failed: {reason}");
    assert_eq!(log_count(Level::Error, SOURCE, &[&text]), 1);
    assert_eq!(calls(&app), ["DL1ABC"]);

    act(&mut app, Action::Print);
    assert!(app.qsl.error.is_none(), "nowy druk usuwa błąd");
    act(&mut app, Action::Done(2, Ok(true)));
    app.cards_marked(Err(("disk full".into(), "pełny dysk".into())));
    assert!(app.qsl.ask.is_some() && !app.qsl.busy());
    assert!(has(&app, &tr!("qsl-print-mark-failed", error = "pełny dysk")).await);
    app.qsl.file.remove();
    assert_eq!(states(app, &path, &ids).await, [(CardState::Queued, None)]);
    let _ = std::fs::remove_file(path);
}

// ---- Kod QR i podgląd naklejki (add-qsl-label-qr-code) --------------------------------------

const PIXELS: f32 = 4.0;

/// Obraz okna z czcionkami naklejki.
async fn picture(app: &App, size: Size, theme: &Theme) -> image::RgbaImage {
    {
        let mut fonts = iced::advanced::graphics::text::font_system().write().unwrap();
        for font in [crate::qsl_pdf::BOLD, crate::qsl_pdf::SANS, crate::qsl_pdf::MONO] {
            fonts.load_font(font.into());
        }
    }
    let mut renderer = <iced::Renderer as Headless>::new(crate::table::UI_FONT, 13.into(), Some("tiny-skia")).await.unwrap();
    let mut view = app.view(app.os_windows[&KIND]);
    let mut tree = Tree::new(&view);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, size));
    let area = Rectangle::with_size(size);
    renderer.reset(area);
    view.as_widget().draw(&tree, &mut renderer, theme, &Style { text_color: theme.palette().text }, Layout::new(&node), mouse::Cursor::Unavailable, &area);
    let pixels = Size::new((size.width * PIXELS) as u32, (size.height * PIXELS) as u32);
    let data = renderer.screenshot(pixels, PIXELS, theme.extended_palette().background.base.color);
    image::RgbaImage::from_raw(pixels.width, pixels.height, data).unwrap()
}

/// Kody QR z prawego górnego rogu okna, czyli z podglądu.
async fn seen_codes(app: &App, size: Size, theme: &Theme) -> Vec<String> {
    let image = picture(app, size, theme).await;
    let (w, h) = ((440.0 * PIXELS) as usize, (170.0 * PIXELS) as usize);
    let left = image.width() as usize - w;
    let mut image = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| image.get_pixel((left + x) as u32, y as u32).0[0]);
    image.detect_grids().iter().map(|g| g.decode().unwrap().1).collect()
}

fn shown(app: &App) -> (&str, Vec<&str>, usize, usize) {
    let (label, at, count) = app.preview().expect("podgląd");
    (label.key.call.as_str(), label.contacts.iter().map(|c| c.utc.as_str()).collect(), at, count)
}

async fn click_all(app: &mut App, text: &str) {
    let actions = click(app, text).await;
    assert!(!actions.is_empty(), "{text}");
    for action in actions {
        act(app, action);
    }
}

/// Kliknięcie przełącznika „Kod QR”, który jest na prawo od pola „Droga”.
async fn click_code(app: &mut App) {
    let at = found(app).await.text("Droga");
    let points = (0..40).map(|n| Point::new(at.x + 10.0 * n as f32, at.center_y()));
    let messages = clicks(app, app.os_windows[&KIND], window_size(), mouse::Button::Left, points).await;
    let action = messages.into_iter().find_map(|(_, m)| if let Message::QslPrint(a @ Action::Code(_)) = m { Some(a) } else { None });
    act(app, action.expect("przełącznik obok drogi"));
}

/// „Pierwsze otwarcie okna”, „Włączenie kodu QR”, „Wybór po ponownym uruchomieniu” i „Podgląd
/// z kodem QR”.
#[tokio::test]
async fn przelacznik_kodu_qr() {
    let (mut app, path, _) = boot(WindowMode::Multi, &[("OK1XYZ", CardState::Queued, None); 5], Ok(())).await;
    assert!(!app.settings.labels.qr);
    assert!(has(&app, "Wybrane QSO: 5, naklejki: 1, strony: 1").await);
    assert_eq!(app.preview().unwrap().0.qr, Qr::Off);
    assert!(seen_codes(&app, window_size(), &Theme::Light).await.is_empty());

    click_code(&mut app).await;
    assert!(app.settings.labels.qr && has(&app, "Wybrane QSO: 5, naklejki: 2, strony: 1").await);
    let labels = crate::qsl_labels::labels(app.chosen_cards(), &app.settings.labels);
    assert!(labels.iter().all(|l| matches!(l.qr, Qr::Code(_))));
    let Qr::Code(code) = &labels[0].qr else { unreachable!() };
    assert!(code.text.starts_with("From: "), "{}", code.text);
    // Kod w oknie ma te same dane co na wydruku, także w ciemnym motywie.
    for theme in [Theme::Light, Theme::Dark] {
        assert_eq!(seen_codes(&app, window_size(), &theme).await, [code.text.as_str()]);
    }
    let back: Settings = ron::from_str(&ron::to_string(&app.settings).unwrap()).unwrap();
    assert!(back.labels.qr);
    done(app, path);
}

/// „Zaznaczenie pozycji” i „Zaznaczona pozycja poza filtrem”; pole wyboru zmienia tylko druk.
#[tokio::test]
async fn zaznaczenie_pozycji() {
    let cards = [("DL1ABC", CardState::Queued, BUREAU), ("5X7W", CardState::Queued, Some(CardVia::Direct))];
    let (mut app, path, _) = boot(WindowMode::Multi, &cards, Ok(())).await;
    assert_eq!(shown(&app).0, "DL1ABC", "po otwarciu pierwsza");
    click_all(&mut app, "5X7W").await;
    assert_eq!((shown(&app).0, calls(&app)), ("5X7W", vec!["DL1ABC", "5X7W"]));

    let call = found(&app).await.text("DL1ABC");
    let messages = clicks(&app, app.os_windows[&KIND], window_size(), mouse::Button::Left, [Point::new(call.x - 23.0, call.center_y())]).await;
    assert!(matches!(&messages[..], [(_, Message::QslPrint(Action::Group(_, false)))]), "{messages:?}");
    for (_, m) in messages {
        send(&mut app, m);
    }
    assert_eq!((shown(&app).0, calls(&app)), ("5X7W", vec!["5X7W"]));

    act(&mut app, Action::Via(ViaFilter::Only(BUREAU)));
    assert_eq!(shown(&app).0, "DL1ABC");
    done(app, path);
}

/// „Pozycja na kilku naklejkach”; inna pozycja zaczyna od pierwszej naklejki.
#[tokio::test]
async fn kolejne_naklejki_pozycji() {
    let mut cards = vec![("OK1XYZ", CardState::Queued, None); 7];
    cards.push(("SP1ABC", CardState::Queued, None));
    let (mut app, path, _) = boot(WindowMode::Multi, &cards, Ok(())).await;
    assert!(has(&app, "Naklejka 1 z 2").await && !enabled(&app, "qsl-print-previous").await);
    click_all(&mut app, "Następna").await;
    assert_eq!(shown(&app), ("OK1XYZ", vec!["00:05", "00:06"], 1, 2));
    assert!(has(&app, "Naklejka 2 z 2").await && !enabled(&app, "qsl-print-next").await);
    click_all(&mut app, "SP1ABC").await;
    assert!(!has(&app, "Następna").await, "jedna naklejka");
    click_all(&mut app, "OK1XYZ").await;
    assert_eq!(shown(&app).2, 0);
    done(app, path);
}

/// „Brak podglądu”: pola pod nim zostają na miejscu.
#[tokio::test]
async fn brak_podgladu() {
    let (mut app, path, _) = boot(WindowMode::Multi, &[("DL1ABC", CardState::Queued, BUREAU)], Ok(())).await;
    act(&mut app, Action::Format(LabelFormat::Custom));
    let place = found(&app).await.text("Arkusz");
    act(&mut app, Action::Field(Field::OffsetX, "50".into()));
    assert!(app.preview().is_some(), "przesunięcie nie zmienia naklejki");
    act(&mut app, Action::Field(Field::Width, "abc".into()));
    assert!(app.preview().is_none());
    assert_eq!(found(&app).await.text("Arkusz"), place);
    act(&mut app, Action::Field(Field::Width, "10".into()));
    assert!(app.preview().is_none());
    act(&mut app, Action::Format(LabelFormat::AveryL7160));
    assert!(app.preview().is_some());
    act(&mut app, Action::Via(ViaFilter::Only(None)));
    assert!(app.preview().is_none());
    assert_eq!(found(&app).await.text("Arkusz"), place);
    done(app, path);
}

/// Okno z własnym formatem 2 × 8, przypomnieniem o skali i pytaniem o oznaczenie.
async fn crowded() -> (App, PathBuf) {
    let calls: Vec<String> = (0..12).map(|n| format!("DL{n}ABC")).collect();
    let mut cards = vec![("DL0ABC", CardState::Queued, BUREAU); 5];
    cards.extend(calls.iter().map(|c| (c.as_str(), CardState::Queued, BUREAU)));
    let (mut app, path, _) = boot(WindowMode::Multi, &cards, Ok(())).await;
    act(&mut app, Action::Format(LabelFormat::Custom));
    for (f, text) in Field::SHEET.into_iter().zip(["99,1", "33.9", "2", "8", "4,65", "12,9", "101,6", "33,9"]) {
        act(&mut app, Action::Field(f, text.into()));
    }
    act(&mut app, Action::Code(true));
    print(&mut app, Action::Print).await;
    assert!(app.qsl.ask.is_some());
    (app, path)
}

/// „Miejsce podglądu” w najmniejszym oknie: podgląd na górze, a cały rysunek arkusza klikalny.
#[tokio::test]
async fn miejsce_podgladu() {
    let (mut app, path) = crowded().await;
    let size = os_window_min(KIND);
    assert_eq!(seen_codes(&app, size, &Theme::Light).await.len(), 1);
    let mut texts = Found::default();
    Ui::new(size).await.operate(app.view(app.os_windows[&KIND]), &mut texts);
    let (sheet, via) = (texts.text("Arkusz"), texts.text("Droga"));
    assert!(sheet.y > via.y + 140.0, "podgląd nad wyborem arkusza, obok góry listy");
    let ask = texts.texts.iter().find(|(_, t)| t.starts_with("Czy oznaczyć")).unwrap().0;
    let print = texts.text("Drukuj…");
    assert!(print.y + print.height < ask.y && ask.y + ask.height < size.height);

    let from = texts.text(&tr!("qsl-print-start"));
    let points: Vec<Point> = (0..75).flat_map(|x| (0..100).map(move |y| Point::new(from.x + 6.0 * x as f32, from.y + from.height + 4.0 * y as f32))).filter(|p| p.y < print.y).collect();
    let messages = clicks(&app, app.os_windows[&KIND], size, mouse::Button::Left, points).await;
    let hit: std::collections::BTreeSet<usize> = messages.iter().filter_map(|(_, m)| if let Message::QslPrint(Action::Start(n)) = m { Some(*n) } else { None }).collect();
    assert_eq!(hit, (0..16).collect());
    app.qsl.file.remove();
    done(app, path);
}

/// „Bardzo długi manager”: informacja w oknie i wpis WARN tylko po wydruku z taką naklejką.
#[tokio::test]
async fn naklejka_bez_miejsca_na_kod() {
    let warned = || log_count(Level::Warn, SOURCE, &["QSL labels: QR code does not fit: labels=1"]);
    let (mut app, path, ids) = boot(WindowMode::Multi, &[("DL1ABC", CardState::Queued, None), ("DL2ABC", CardState::Queued, None)], Ok(())).await;
    act(&mut app, Action::Format(LabelFormat::Custom));
    act(&mut app, Action::Field(Field::Width, "40".into()));
    act(&mut app, Action::Field(Field::Height, "20".into()));
    act(&mut app, Action::Code(true));
    let before = warned();
    print(&mut app, Action::Print).await;
    assert_eq!(warned(), before, "same naklejki z kodem");

    let book = open_book(&path).await;
    let q = book.qso(ids[1]).await.unwrap();
    book.close().await;
    let mut edit = q.to_edit();
    edit.card_sent.manager = Some(Some("X".repeat(200)));
    app.core.send(Request::EditQso { id: ids[1], edit: Box::new(edit) }, Kind::EditSaved);
    until(&mut app, |app| app.chosen_cards().iter().any(|g| !g.key.manager.is_empty())).await;
    let info = "Naklejki bez kodu QR, bo się nie mieści: 1";
    assert!(has(&app, info).await);
    print(&mut app, Action::TestPage).await;
    assert_eq!(warned(), before, "strona próbna");
    print(&mut app, Action::Print).await;
    assert_eq!(warned(), before + 1);
    act(&mut app, Action::Code(false));
    assert!(!has(&app, info).await);
    app.qsl.file.remove();
    done(app, path);
}

/// Obrazy okna do obejrzenia: `OXILOG_PDF_DIR=… cargo test -p oxilog-app obrazy_okna -- --ignored`.
#[tokio::test]
#[ignore = "zapisuje pliki do obejrzenia"]
async fn obrazy_okna_druku() {
    let dir = PathBuf::from(std::env::var_os("OXILOG_PDF_DIR").expect("OXILOG_PDF_DIR"));
    let (mut app, path) = crowded().await;
    for (name, size) in [("min", os_window_min(KIND)), ("domyslne", window_size())] {
        for (theme, dark) in [(Theme::Light, "jasny"), (Theme::Dark, "ciemny")] {
            picture(&app, size, &theme).await.save(dir.join(format!("okno-{name}-{dark}.png"))).unwrap();
        }
    }
    act(&mut app, Action::Keep);
    act(&mut app, Action::Format(LabelFormat::AveryL7160));
    picture(&app, window_size(), &Theme::Light).await.save(dir.join("okno-avery.png")).unwrap();
    act(&mut app, Action::Code(false));
    picture(&app, window_size(), &Theme::Light).await.save(dir.join("okno-avery-bez-kodu.png")).unwrap();
    app.qsl.file.remove();
    done(app, path);
}

// ---- Prośby o karty z Club Log (add-clublog-oqrs-bureau) ------------------------------------

/// Próbka z rdzenia ze znakiem stacji `station` i innym znakiem w miejscu DL1ABC.
fn requests(path: &Path, station: &str, call: &str) -> PathBuf {
    let text = include_str!("../../core/tests/fixtures/clublog-requests.adi")
        .replace("Log export of JW/SP9ABC", &format!("Log export of {station}"))
        .replace("<CALL:6>DL1ABC", &format!("<CALL:{}>{call}", call.len()))
        .replace("133700", "000000")
        .replace("<MODE:3>SSB", "<MODE:2>CW");
    let file = path.with_extension("adi");
    std::fs::write(&file, text).unwrap();
    file
}

/// „Prośba trafia do druku”, „Prośba bez QSO”, „Wyłączony Club Log” i „Udany import”: karta
/// pojawia się w oknie druku otwartym przed importem.
#[tokio::test]
async fn prosby_o_karty_trafiaja_do_druku() {
    let station = format!("SP{}", &Uuid::now_v7().simple().to_string()[26..]).to_uppercase();
    let (mut app, path, _) = boot(WindowMode::Multi, &[("DL1ABC", CardState::No, None)], Ok(())).await;
    assert!(!app.settings.services.clublog.enabled && calls(&app).is_empty());
    send(&mut app, Message::CardRequestFile(None));
    assert!(app.core.log.as_ref().unwrap().report.is_none(), "rezygnacja z wyboru pliku");

    // Znak stacji profilu taki jak w pliku; niepowtarzalny, bo Dziennik jest wspólny.
    let mut profile = app.core.log.as_ref().unwrap().profiles[0].clone();
    profile.station.set("station_call", station.as_str()).unwrap();
    let confirm = oxilog_core::Confirm::Yes { affected: 1 };
    app.core.send(Request::EditProfile { id: profile.id, name: profile.name, station: profile.station, confirm }, Kind::Load);
    until(&mut app, |app| app.core.pending_count() == 0).await;

    crate::applog::set_debug(true);
    let file = requests(&path, &station, "DL1ABC");
    send(&mut app, Message::CardRequestFile(Some(file.clone())));
    until(&mut app, |app| app.core.log.as_ref().unwrap().report.is_some()).await;
    loaded(&mut app).await;
    crate::applog::set_debug(false);

    assert_eq!(calls(&app), ["DL1ABC"]);
    let log = app.core.log.as_ref().unwrap();
    assert_eq!(log.cards.as_ref().unwrap()[0].key.via(), BUREAU);
    let report = log.report.as_ref().unwrap();
    assert_eq!(report.title, "Import próśb o karty");
    assert_eq!(
        report.lines,
        [
            format!("Znak stacji z pliku: {station}").as_str(),
            "Rekordy w pliku: 3",
            "Karty dodane do kolejki: 1",
            "Karty z uzupełnioną drogą: 0",
            "Prośby bez zmian: 0",
            "Rekordy inne niż prośba przez biuro (pominięte): 1",
            "Prośby bez pasującego QSO: 1",
        ]
    );
    assert_eq!(report.problems.len(), 1);
    assert!(report.problems[0].comment.contains("OK1XYZ"));

    let done_text = tr!("msg-requests-done", count = 1);
    assert_eq!(app.core.status, Some((done_text.clone(), false)));
    crate::applog::with(|l| {
        let has = |level, text: &str| l.shown(Level::Debug).any(|e| e.level == level && e.text == text);
        assert!(has(Level::Info, &done_text));
        assert!(has(Level::Debug, &format!("Club Log OQRS file: station {station}, 3 record(s), 1 queued, 0 route filled, 0 unchanged, 1 skipped, 1 unmatched")));
        assert!(!l.shown(Level::Debug).any(|e| e.text.contains("@example.com")), "bez adresów e-mail");
    });
    let _ = std::fs::remove_file(file);
    done(app, path);
}

/// „Odrzucony plik” i nieudany odczyt: przyczyna na pasku stanu i w Dzienniku jako ERROR.
#[tokio::test]
async fn odrzucony_plik_prosb() {
    let (mut app, path, ids) = boot(WindowMode::Multi, &[("DL1ABC", CardState::No, None)], Ok(())).await;
    let file = path.with_extension("adi");
    std::fs::write(&file, include_bytes!("../../core/tests/fixtures/clublog-log.adi")).unwrap();
    let missing = path.with_extension("brak");
    let rejected = tr!("error-not-card-requests");
    for (chosen, part) in [(&file, rejected.as_str()), (&missing, missing.to_str().unwrap())] {
        app.core.status = None;
        send(&mut app, Message::CardRequestFile(Some(chosen.clone())));
        until(&mut app, |app| app.core.status.is_some()).await;
        let (text, error) = app.core.status.clone().unwrap();
        assert!(error && text.contains(part), "{text}");
        assert!(crate::applog::with(|l| l.shown(Level::Error).any(|e| e.text == text)));
    }
    assert!(app.core.log.as_ref().unwrap().report.is_none());
    let _ = std::fs::remove_file(file);
    assert_eq!(states(app, &path, &ids).await, [(CardState::No, None)]);
    let _ = std::fs::remove_file(path);
}
