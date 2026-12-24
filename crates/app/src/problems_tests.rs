//! Okno „Problematyczne wpisy” w programie (add-import-problems-window): scenariusze na prawdziwym
//! widoku i prawdziwym logu.

use std::path::PathBuf;
use std::sync::Arc;

use iced::advanced::layout::Limits;
use iced::advanced::{Layout, Shell, clipboard, widget::Tree};
use iced::widget::text_editor;
use iced::{Point, Rectangle, mouse};
use oxilog_core::adif::{self, Field, Problem};
use oxilog_core::qsl::QslSource;

use super::column_menu_tests::{SIZE, boot, clicks, send};
use super::integration::{log_count, operator_key, until};
use super::*;
use crate::adif_app::ImportStage;
use crate::applog::Level;
use crate::problems::{Action, Problems, SHOWN, save, text};

fn log(app: &App) -> &crate::state::OpenLog {
    app.core.log.as_ref().unwrap()
}

fn act(app: &mut App, action: Action) {
    send(app, Message::Problems(action));
}

/// Otwarcie okna razem z tekstem, który program wstawia po pierwszym układzie.
fn open(app: &mut App, problems: Problems) {
    act(app, Action::Open(problems));
    act(app, Action::Fill);
}

/// Poprawny rekord `n` (do 10 000) z różnym znakiem i czasem.
fn good(n: usize) -> String {
    let call = format!("DL{}A{:03}", n / 1000, n % 1000);
    format!("<CALL:{}>{call}<QSO_DATE:8>20260501<TIME_ON:6>{:02}{:02}00<BAND:3>20m<MODE:2>CW<EOR>\n", call.len(), n / 60 % 24, n % 60)
}

/// Wybór pliku o podanej treści i rozpoczęcie importu.
fn start_import(app: &mut App, profile: oxilog_core::ImportProfile, text: &str) {
    send(app, Message::AdifImportFile(Some("test.adi".into())));
    send(app, Message::AdifParsed(Ok(Arc::new(adif::parse(text.as_bytes()).unwrap()))));
    send(app, Message::AdifProfile(profile));
    send(app, Message::AdifImportStart);
}

/// Import tekstu do profilu logu; zwraca wiersze i problematyczne wpisy podsumowania.
async fn import(app: &mut App, profile: Uuid, text: &str) -> (Vec<String>, Problems) {
    start_import(app, oxilog_core::ImportProfile::Profile(profile), text);
    until(app, |app| matches!(log(app).adif_import.as_ref().unwrap().stage, ImportStage::Done { .. })).await;
    let ImportStage::Done { lines, problems } = &log(app).adif_import.as_ref().unwrap().stage else { panic!() };
    (lines.clone(), problems.clone())
}

/// Wpisy z przycisku „Pokaż problematyczne” widocznego w oknie głównym.
async fn button(app: &App) -> Option<Problems> {
    let grid = (0..SIZE.height as usize).step_by(8).flat_map(|y| (0..SIZE.width as usize).step_by(20).map(move |x| Point::new(x as f32, y as f32)));
    let found = clicks(app, app.main_id, SIZE, mouse::Button::Left, grid).await;
    found.into_iter().find_map(|(_, m)| if let Message::Problems(Action::Open(p)) = m { Some(p) } else { None })
}

fn escape(app: &mut App, captured: bool) {
    let esc = operator_key(Named::Escape, keyboard::Modifiers::empty());
    send(app, Message::Event(app.main_id, esc, captured));
}

fn shown(app: &App) -> String {
    log(app).problems_view.as_ref().unwrap().content.text()
}

fn records(text: &str) -> Vec<Vec<Field>> {
    adif::parse(text.as_bytes()).unwrap().records
}

fn finish(app: App, path: PathBuf) {
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Otwarcie okna”, „Powrót do podsumowania” i raport, który przychodzi przy otwartym oknie.
#[tokio::test]
async fn okno_z_podsumowania_importu() {
    let (mut app, path, profile) = boot(WindowMode::Single).await;
    let ok: String = (0..48).map(good).collect();
    import(&mut app, profile, &ok).await;
    let bad = "<CALL:6>DL1BAD<BAND:3>20M<QSO_DATE:8>20260501<TIME_ON:4>1200<EOR>\n<CALL:6>DL2BAD<EOR>\n";
    let (lines, problems) = import(&mut app, profile, &format!("{ok}{bad}")).await;
    assert!(lines.contains(&"Rekordy odrzucone: 2".into()) && lines.contains(&"Duplikaty (pominięte): 48".into()), "{lines:?}");
    assert!(!lines.iter().any(|l| l.contains("DL")), "{lines:?}");
    assert_eq!(problems.len(), 50);

    let found = button(&app).await.expect("przycisk w podsumowaniu");
    open(&mut app, found);
    let found = records(&shown(&app));
    assert_eq!(found.len(), 50);
    assert_eq!(adif::get(&found[0], "CALL"), Some("DL1BAD"), "odrzucone przed duplikatami");
    assert!(shown(&app).contains("\nrekord 49: brak emisji\n<CALL:6>DL1BAD <BAND:3>20M "), "{}", shown(&app));

    // Nowe podsumowanie w tle nie zmienia otwartego okna.
    app.core.log.as_mut().unwrap().show_report("Pobranie".into(), vec![], vec![]);
    let _task = app.after_update();
    assert!(Arc::ptr_eq(&log(&app).problems_view.as_ref().unwrap().problems, &problems));

    // Esc, także z fokusem w polu New QSO pod oknem, zamyka tylko to okno.
    app.core.log.as_mut().unwrap().report = None;
    app.entry_active = true;
    for captured in [false, true] {
        app.core.log.as_mut().unwrap().entry.call = "SP9TEST".into();
        open(&mut app, problems.clone());
        escape(&mut app, captured);
        assert!(log(&app).problems_view.is_none() && log(&app).adif_import.is_some(), "{captured}");
        assert_eq!(log(&app).entry.call, "SP9TEST");
    }
    finish(app, path);
}

/// show-records-without-station-call: „Kilka rekordów bez znaku stacji”, „Rekordy bez znaku
/// stacji” i „Powrót do komunikatu”.
#[tokio::test]
async fn odmowa_auto_pokazuje_rekordy_bez_znaku_stacji() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    let before = (log(&app).profiles.len(), log(&app).rows.len());
    let record = |n: usize| {
        let station = match n {
            17 => "",
            40 => "<STATION_CALLSIGN:1> ",
            _ => "<STATION_CALLSIGN:6>SP9NEW",
        };
        let text = good(n).replace("<EOR>", &format!("{station}<NOTES:4>tnx!<EOR>"));
        if n == 50 { text.replace("<MODE:2>CW", "") } else { text }
    };
    let file: String = (1..=100).map(record).collect();
    start_import(&mut app, oxilog_core::ImportProfile::Auto, &file);
    until(&mut app, |app| matches!(log(app).adif_import.as_ref().unwrap().stage, ImportStage::Failed { .. })).await;

    let ImportStage::Failed { error, problems } = &log(&app).adif_import.as_ref().unwrap().stage else { panic!() };
    let message = "Rekordy bez pola STATION_CALLSIGN: 2, pierwszy to rekord 17. Import Auto wymaga znaku stacji w każdym rekordzie; wybierz Profil QSO, aby zaimportować ten plik.";
    assert!(error.ends_with(message), "{error}");
    assert_eq!((problems.len(), log_count(Level::Error, "app", &[message])), (2, 1));
    assert_eq!((log(&app).profiles.len(), log(&app).rows.len()), before);

    let found = button(&app).await.expect("przycisk przy odmowie");
    open(&mut app, found);
    let text = shown(&app);
    for n in [17, 40] {
        assert!(text.contains(&format!("\nrekord {n}: brak znaku stacji (STATION_CALLSIGN)\n<CALL:7>DL0A0{n} ")), "{text}");
    }
    let source = records(&file);
    assert_eq!(records(&text), [source[16].clone(), source[39].clone()], "wszystkie pola z pliku, bez rekordu 50");

    escape(&mut app, false);
    assert!(log(&app).problems_view.is_none());
    assert!(matches!(log(&app).adif_import.as_ref().unwrap().stage, ImportStage::Failed { .. }));
    assert_eq!(button(&app).await.expect("przycisk po powrocie").len(), 2);
    finish(app, path);
}

/// show-records-without-station-call, „Inny błąd importu”: błąd zapisu i plik, który nie jest ADIF.
#[tokio::test]
async fn inny_blad_importu_nie_ma_przycisku() {
    let (mut app, path, profile) = boot(WindowMode::Single).await;
    let write_error = |app: &mut App| {
        start_import(app, oxilog_core::ImportProfile::Profile(profile), &good(1));
        let mut fx = Default::default();
        app.core.on_error(Some(Kind::AdifImport), oxilog_core::Error::Corrupt("dysk".into()), &mut fx);
    };
    let not_adif = |app: &mut App| {
        send(app, Message::AdifImportFile(Some("test.adi".into())));
        send(app, Message::AdifParsed(Err(tr!("adif-not-adif"))));
    };
    for fail in [&write_error as &dyn Fn(&mut App), &not_adif] {
        fail(&mut app);
        let ImportStage::Failed { error, problems } = &log(&app).adif_import.as_ref().unwrap().stage else { panic!() };
        assert!(!error.is_empty() && problems.is_empty(), "{error}");
        assert!(button(&app).await.is_none());
    }
    finish(app, path);
}

/// „Import bez problemów”: pole zachowane jako dodatkowe nie jest problemem.
#[tokio::test]
async fn import_bez_problemow_nie_ma_przycisku() {
    let (mut app, path, profile) = boot(WindowMode::Single).await;
    let (lines, problems) = import(&mut app, profile, &good(1).replace("<EOR>", "<NOTES:4>abcd<EOR>")).await;
    assert!(lines.contains(&"  NOTES: 1".into()) && problems.is_empty(), "{lines:?}");
    assert!(button(&app).await.is_none());
    finish(app, path);
}

/// „Duża liczba duplikatów”, „Odrzucony rekord za duplikatami” i „Kopiowanie”.
#[tokio::test]
async fn pole_pokazuje_500_a_kopiowanie_wszystkie() {
    let (mut app, path, profile) = boot(WindowMode::Single).await;
    let file: String = (0..1200).map(good).collect();
    import(&mut app, profile, &file).await;
    let (lines, problems) = import(&mut app, profile, &file).await;
    assert!(lines.contains(&"Duplikaty (pominięte): 1200".into()), "{lines:?}");
    open(&mut app, problems.clone());
    assert_eq!((records(&shown(&app)).len(), problems.len() - SHOWN), (500, 700));
    drop(app.view(app.main_id));

    let message = "Skopiowano problematyczne wpisy: 1200.";
    let before = log_count(Level::Info, "app", &[message]);
    act(&mut app, Action::Copy);
    assert!(log(&app).problems_view.as_ref().unwrap().busy);
    let all = text(&problems);
    assert_eq!((records(&all).len(), all.matches("duplikat QSO z logu").count()), (1200, 1200));
    act(&mut app, Action::Copied(problems, Ok(all)));
    let view = log(&app).problems_view.as_ref().unwrap();
    assert_eq!((view.busy, &view.error, &app.core.status), (false, &None, &Some((message.into(), false))));
    assert_eq!(log_count(Level::Info, "app", &[message]), before + 1);

    let (_, problems) = import(&mut app, profile, &format!("{}<CALL:6>DL1BAD<BAND:3>20M<QSO_DATE:8>20260501<TIME_ON:4>1200<EOR>", (0..600).map(good).collect::<String>())).await;
    open(&mut app, problems);
    assert!(shown(&app).contains("<EOH>\nrekord 601: brak emisji\n"));
    finish(app, path);
}

fn sample(n: usize) -> Problems {
    let field = |name: &str, value: String| Field { name: name.into(), value };
    let problem = |i| Problem { comment: format!("rekord {i}: brak emisji"), record: vec![field("CALL", format!("DL{i}ABC")), field("NOTES", "ż".repeat(450))] };
    Arc::new((1..=n).map(problem).collect())
}

/// „Zapis do pliku”, „Nieudany zapis” i rezygnacja bez wpisu w Dzienniku.
#[tokio::test]
async fn zapis_do_pliku() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    let problems = sample(50);
    open(&mut app, problems.clone());
    let file = std::env::temp_dir().join(format!("oxilog-problems-{}.adi", Uuid::now_v7()));
    let name = file.display().to_string();
    let run = |app: &mut App, to: &PathBuf| {
        act(app, Action::File(problems.clone(), Some(to.clone())));
        let r = save(&problems, to).map_err(|e| e.to_string());
        act(app, Action::Saved(problems.clone(), to.clone(), r));
        log(app).problems_view.as_ref().expect("okno zostaje otwarte").error.clone()
    };
    assert_eq!(run(&mut app, &file), None, "udany zapis bez komunikatu w oknie");
    let message = format!("Zapisano problematyczne wpisy: 50 do pliku {name}.");
    assert_eq!((log_count(Level::Info, "app", &[&message]), &app.core.status), (1, &Some((message, false))));
    let saved = std::fs::read_to_string(&file).unwrap();
    assert!(records(&saved).iter().eq(problems.iter().map(|p| &p.record)));
    assert_eq!(saved.matches("brak emisji").count(), 50);

    let bad = file.join("x.adi");
    let message = run(&mut app, &bad).expect("błąd w oknie");
    assert!(message.starts_with(&format!("Nie można zapisać problematycznych wpisów do pliku {}: ", bad.display())), "{message}");
    assert_eq!(log_count(Level::Error, "app", &[&message]), 1);
    drop(app.view(app.main_id));

    // Rezygnacja: przyciski znów działają, błąd i Dziennik bez zmian.
    app.core.log.as_mut().unwrap().problems_view.as_mut().unwrap().busy = true;
    let status = app.core.status.clone();
    act(&mut app, Action::File(problems.clone(), None));
    let view = log(&app).problems_view.as_ref().unwrap();
    assert!(!view.busy && view.error == Some(message) && app.core.status == status);
    let _ = std::fs::remove_file(file);
    finish(app, path);
}

/// „Próba zmiany tekstu”: klawisze trafiają do pola z fokusem, a tekst zostaje; zaznaczanie działa.
#[tokio::test]
async fn pole_tylko_do_odczytu() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    open(&mut app, sample(3));
    let before = shown(&app);
    let key = |key: keyboard::Key, text: Option<&str>| {
        let Event::Keyboard(keyboard::Event::KeyPressed { physical_key, location, modifiers, repeat, .. }) = operator_key(Named::Delete, keyboard::Modifiers::empty()) else {
            unreachable!()
        };
        Event::Keyboard(keyboard::Event::KeyPressed { modified_key: key.clone(), key, physical_key, location, modifiers, text: text.map(Into::into), repeat })
    };
    let events = [
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        key(keyboard::Key::Character("a".into()), Some("a")),
        key(keyboard::Key::Named(Named::Delete), None),
        key(keyboard::Key::Named(Named::Backspace), None),
        key(keyboard::Key::Named(Named::Enter), None),
    ];
    let renderer = <iced::Renderer as iced::advanced::renderer::Headless>::new(iced::Font::default(), 13.into(), Some("tiny-skia")).await.unwrap();
    let mut messages = Vec::new();
    {
        let mut view = app.view(app.main_id);
        let mut tree = Tree::new(&view);
        let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, SIZE));
        let cursor = mouse::Cursor::Available(Point::new(SIZE.width / 2.0, SIZE.height / 2.0));
        for event in &events {
            let mut shell = Shell::new(&mut messages);
            view.as_widget_mut().update(&mut tree, event, Layout::new(&node), cursor, &renderer, &mut clipboard::Null, &mut shell, &Rectangle::with_size(SIZE));
        }
    }
    let edits = messages.iter().filter(|m| matches!(m, Message::Problems(Action::Editor(a)) if a.is_edit())).count();
    assert_eq!(edits, 4, "{messages:?}");
    for m in messages {
        send(&mut app, m);
    }
    let paste = text_editor::Action::Edit(text_editor::Edit::Paste(Arc::new("wklejone".into())));
    act(&mut app, Action::Editor(paste));
    assert_eq!(shown(&app), before);
    act(&mut app, Action::Editor(text_editor::Action::SelectAll));
    assert!(log(&app).problems_view.as_ref().unwrap().content.selection().is_some_and(|s| s.contains("DL3ABC")));
    finish(app, path);
}

/// Małe okno główne: długi błąd zapisu nie ściska ani nie wypycha przycisków.
#[tokio::test]
async fn przyciski_mieszcza_sie_w_malym_oknie() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    let size = Size::new(880.0, 228.0);
    app.main_size = size;
    open(&mut app, sample(SHOWN + 1));
    app.core.log.as_mut().unwrap().problems_view.as_mut().unwrap().error = Some("długa ścieżka ".repeat(12));
    let grid = (0..size.height as usize).map(|y| Point::new(90.0, y as f32));
    let found = clicks(&app, app.main_id, size, mouse::Button::Left, grid).await;
    let copy = found.iter().filter(|(_, m)| matches!(m, Message::Problems(Action::Copy))).count();
    assert!(copy >= 20, "wysokość przycisku „Kopiuj”: {copy}");
    finish(app, path);
}

/// „Komentarz i rekord” i „Pobranie z serwisu”, w obu językach.
#[tokio::test]
async fn potwierdzenia_bez_pasujacego_qso() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    let file = b"<CALL:6>OK9XYZ<BAND:3>40M<MODE:3>SSB<QSO_DATE:8>20261201<TIME_ON:4>0815<QSLMSG:3>tnx<EOR>".to_vec();
    let from_file = Request::ImportConfirmations { source: QslSource::Eqsl, data: file.clone(), cty: None };
    let downloaded = Request::ApplyDownload { source: QslSource::Eqsl, key: "eqsl".into(), data: file.clone(), at: "20261221".into(), cty: None };
    for (lang, request, count, comment) in [
        (Lang::Pl, from_file, "Rekordy bez pasującego QSO: 1", "rekord 1: OK9XYZ 40M SSB 2026-12-01 08:15 – brak pasującego QSO w logu"),
        (Lang::En, downloaded, "Records without a matching QSO: 1", "record 1: OK9XYZ 40M SSB 2026-12-01 08:15 – no matching QSO in the log"),
    ] {
        crate::i18n::set_lang(lang);
        app.core.log.as_mut().unwrap().report = None;
        app.core.send(request, Kind::Load);
        until(&mut app, |app| log(app).report.is_some()).await;
        let lines = &log(&app).report.as_ref().unwrap().lines;
        assert!(lines.contains(&count.into()) && !lines.iter().any(|l| l.contains("OK9XYZ")), "{lines:?}");
        let problems = button(&app).await.expect("przycisk w podsumowaniu");
        assert_eq!(*problems, [Problem { comment: comment.into(), record: records(std::str::from_utf8(&file).unwrap()).remove(0) }]);
    }
    crate::i18n::set_lang(Lang::Pl);
    finish(app, path);
}

/// Pomiar z zadań 2.3 i 3.1 (testy wymagają `debug_assertions`):
/// `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test -p oxilog-app --release pomiar_okna_problemow -- --ignored --nocapture`.
#[tokio::test]
#[ignore = "pomiar"]
async fn pomiar_okna_problemow() {
    use std::time::Instant;
    let (mut app, path, _) = boot(WindowMode::Single).await;
    let renderer = <iced::Renderer as iced::advanced::renderer::Headless>::new(iced::Font::default(), 13.into(), Some("tiny-skia")).await.unwrap();
    // Jedno drzewo widżetów przez cały pomiar, jak w programie.
    let mut tree = Tree::empty();
    let mut layout = |app: &App| {
        let mut view = app.view(app.main_id);
        tree.diff(&view);
        view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, SIZE));
    };
    // Czcionki i okno główne, w programie gotowe przed importem.
    layout(&app);
    let warm = Arc::new(sample(1).iter().cloned().collect::<Vec<_>>());
    open(&mut app, warm);
    layout(&app);
    let ascii = "DL1ABC 599 JO90AA tnx QSO ".repeat(36);
    let polish = sample(500);
    let plain = polish.iter().map(|p| {
        let record = p.record.iter().map(|f| Field { value: if f.name == "NOTES" { ascii.clone() } else { f.value.clone() }, ..f.clone() }).collect();
        Problem { record, ..p.clone() }
    });
    let ascii_problems: Problems = Arc::new(plain.collect());
    for (name, problems) in [("ASCII", ascii_problems.clone()), ("polskie znaki", polish.clone())] {
        for _ in 0..3 {
            act(&mut app, Action::Close);
            let t = Instant::now();
            act(&mut app, Action::Open(problems.clone()));
            layout(&app);
            act(&mut app, Action::Fill);
            let opened = t.elapsed();
            layout(&app);
            eprintln!("otwarcie, {name}, {} bajtów: {:?}, w tym treść {opened:?}", text(&problems).len(), t.elapsed());
        }
    }
    act(&mut app, Action::Close);
    act(&mut app, Action::Open(ascii_problems));
    layout(&app);
    act(&mut app, Action::Fill);
    let mut worst = Duration::ZERO;
    for _ in 0..300 {
        let t = Instant::now();
        act(&mut app, Action::Editor(text_editor::Action::Scroll { lines: 12 }));
        layout(&app);
        worst = worst.max(t.elapsed());
    }
    eprintln!("najdłuższa klatka przewijania: {worst:?}");
    let t = Instant::now();
    act(&mut app, Action::Editor(text_editor::Action::Move(text_editor::Motion::DocumentEnd)));
    layout(&app);
    eprintln!("skok na koniec: {:?}", t.elapsed());

    let record = |i: usize| adif::parse(good(i % 10_000).as_bytes()).unwrap().records.remove(0);
    let file = adif::Adif { header: vec![], records: (0..100_000).map(record).collect() };
    let of = |n| adif::DuplicateOf::Record(n);
    let duplicate = |n| adif::Duplicate { record: n, call: "DL1ABC".into(), band: Some("20M".into()), mode: "CW".into(), qso_time: "2026-05-01T12:00:00Z".into(), has_seconds: true, of: of(n) };
    let summary = adif::ImportSummary { records: 100_000, duplicates: (1..=100_000).map(duplicate).collect(), ..Default::default() };
    let t = Instant::now();
    let problems: Problems = crate::adif_app::problems(&summary, &file).into();
    eprintln!("100 000 wpisów podsumowania: {:?}", t.elapsed());
    let t = Instant::now();
    let all = text(&problems);
    eprintln!("tekst 100 000 wpisów: {:?}, {} MB", t.elapsed(), all.len() / 1_000_000);
    finish(app, path);
}
