//! Okno „Aktualizacja” (add-self-update): scenariusze specyfikacji `program-updates` na prawdziwym
//! widoku. Zadania sieciowe są pomijane, a ich wyniki podaje test.

use std::sync::Arc;

use iced::advanced::layout::Limits;
use iced::advanced::renderer::{Headless, Style};
use iced::advanced::widget::Tree;
use iced::advanced::{Layout, Renderer as _};
use iced::{Rectangle, mouse};

use super::cluster_menu_tests::Window;
use super::column_menu_tests::send;
use super::update_app::{Action, Stage, State};
use super::*;
use crate::applog::Level;
use crate::hamlib::Os;
use crate::settings::ThemePref;
use crate::updates::{AfterExit, Checked, Copy, RELEASE_PAGE, UpdateError};

const SIZE: Size = Size::new(560.0, 420.0);

fn boot(internet: bool) -> App {
    let settings = Settings { internet, ..Settings::default().upgraded(Lang::Pl) };
    let (mut app, _task) = App::boot_with(settings, None);
    app.updates.copy = Copy::Updatable;
    app.updates.os = Os::Mac;
    app
}

/// Program po sprawdzeniu, które znalazło wersję `version`.
fn found(version: &str) -> App {
    let mut app = boot(true);
    send(&mut app, Message::Cmd(Command::CheckUpdates));
    send(&mut app, Message::Update(Action::Checked(1, Ok(crate::updates::tests::found(version)))));
    assert!(matches!(app.updates.state, State::Available(_)));
    app
}

fn act(app: &mut App, action: Action) {
    send(app, Message::Update(action));
}

fn logged(level: Level, text: &str) -> bool {
    crate::applog::with(|l| l.shown(Level::Debug).any(|e| e.level == level && e.source == "update" && e.text == text))
}

async fn texts(app: &App) -> Vec<String> {
    let id = app.os_windows[&WindowKind::Update];
    Window::sized(SIZE).await.found_in(app, id).texts().map(str::to_owned).collect()
}

/// Komunikat przycisku `text`.
async fn press(app: &App, text: &str) -> Vec<Message> {
    let id = app.os_windows[&WindowKind::Update];
    let mut window = Window::sized(SIZE).await;
    let at = window.found_in(app, id).place(text).unwrap_or_else(|| panic!("brak przycisku {text}")).center();
    window.clicked_in(app, id, mouse::Button::Left, at)
}

/// Polecenie jest po Liście zmian, działa bez logu i wymaga włączonego internetu.
#[tokio::test]
async fn polecenie_w_menu() {
    for internet in [true, false] {
        let app = boot(internet);
        assert!(app.core.log.is_none());
        let entries = crate::menubar::entries(&app, "menu-help");
        assert_eq!(entries[2].command, Command::CheckUpdates);
        assert_eq!(entries[2].label, "Sprawdź aktualizacje…");
        assert_eq!(entries[2].enabled, internet);
    }
}

/// „Start programu”: bez polecenia nie ma sprawdzania, a zapisany układ nie otwiera okna.
#[tokio::test]
async fn nic_nie_dzieje_sie_samo() {
    let mut app = boot(true);
    let _task = app.after_update();
    assert!(matches!(app.updates.state, State::Idle) && !app.ws.is_open(WindowKind::Update));
    send(&mut app, Message::Cmd(Command::CheckUpdates));
    assert!(matches!(app.updates.state, State::Checking) && app.ws.is_open(WindowKind::Update));
    let saved = app.snapshot();
    for layout in [&saved.single_layout, &saved.multi_layout] {
        assert!(!layout.open.contains(&WindowKind::Update));
    }
}

/// Wyłączenie internetu przy otwartym oknie blokuje też ponowienie i pobranie.
#[tokio::test]
async fn bez_internetu() {
    let mut app = found("0.2.0");
    app.settings.internet = false;
    act(&mut app, Action::Start);
    assert!(matches!(app.updates.state, State::Failed(Stage::Download, UpdateError::Offline)));
    act(&mut app, Action::Check);
    assert!(matches!(app.updates.state, State::Failed(Stage::Check, UpdateError::Offline)));
}

#[tokio::test]
async fn wyniki_sprawdzenia() {
    let mut app = found("0.2.0");
    assert_eq!(app.title(app.os_windows[&WindowKind::Update]), "Aktualizacja – OxiLog");
    let shown = texts(&app).await;
    let running = format!("Uruchomiona wersja: {}", env!("CARGO_PKG_VERSION"));
    for text in ["Dostępna jest wersja 0.2.0", &running, "Zaktualizuj i uruchom ponownie"] {
        assert!(shown.iter().any(|t| t == text), "{text}: {shown:?}");
    }
    let State::Available(update) = &app.updates.state else { unreachable!() };
    assert_eq!(update.notes.len(), 2, "nagłówek i lista z opisu zmian");
    assert!(matches!(press(&app, "Zaktualizuj i uruchom ponownie").await.as_slice(), [Message::Update(Action::Start)]));
    let now = env!("CARGO_PKG_VERSION");
    assert!(logged(Level::Info, &format!("Update check: version 0.2.0 is available, running {now}")));

    act(&mut app, Action::Check);
    assert!(texts(&app).await.contains(&"Sprawdzanie aktualizacji…".to_owned()));
    act(&mut app, Action::Checked(2, Ok(Checked { latest: now.into(), update: None })));
    let shown = texts(&app).await;
    assert!(shown.contains(&"Masz najnowszą wersję programu.".to_owned()));
    assert!(!shown.iter().any(|t| t.contains("Zaktualizuj")), "{shown:?}");
    assert!(logged(Level::Info, &format!("Update check: up to date, latest version {now}, running {now}")));

    act(&mut app, Action::Check);
    act(&mut app, Action::Checked(3, Err(UpdateError::Other("connection refused".into()))));
    assert!(texts(&app).await.contains(&"Nie udało się sprawdzić aktualizacji: connection refused".to_owned()));
    assert!(logged(Level::Error, &format!("Update check failed, running {now}: connection refused")));
    assert!(matches!(press(&app, "Spróbuj ponownie").await.as_slice(), [Message::Update(Action::Check)]));
}

/// „Anulowanie pobierania” i zamknięcie okna: spóźniony wynik nie uruchamia instalacji.
#[tokio::test]
async fn anulowanie() {
    let mut app = found("0.2.1");
    act(&mut app, Action::Start);
    act(&mut app, Action::Progress(2, Some(42.0)));
    assert!(texts(&app).await.contains(&"Pobieranie wersji 0.2.1: 42%".to_owned()));
    // Ponowne polecenie w trakcie pobierania tylko pokazuje okno.
    send(&mut app, Message::Cmd(Command::CheckUpdates));
    assert!(matches!(app.updates.state, State::Downloading(_, Some(42.0))));
    assert!(matches!(press(&app, "Anuluj").await.as_slice(), [Message::Update(Action::Cancel)]));
    act(&mut app, Action::Cancel);
    assert!(logged(Level::Info, "Update to 0.2.1 cancelled"));
    act(&mut app, Action::Downloaded(2, Ok(Arc::new(vec![1]))));
    act(&mut app, Action::Progress(2, Some(100.0)));
    assert!(matches!(app.updates.state, State::Available(_)));

    act(&mut app, Action::Start);
    let id = app.os_windows[&WindowKind::Update];
    send(&mut app, Message::Event(id, iced::Event::Window(window::Event::CloseRequested), false));
    assert!(matches!(app.updates.state, State::Idle) && !app.os_windows.contains_key(&WindowKind::Update));
    act(&mut app, Action::Downloaded(4, Ok(Arc::new(vec![1]))));
    assert!(matches!(app.updates.state, State::Idle));
}

/// Odrzucona paczka i nieudana podmiana: program zostaje otwarty, okno podaje powód i stronę.
#[tokio::test]
async fn odrzucona_paczka_i_nieudana_podmiana() {
    let mut app = found("0.2.2");
    act(&mut app, Action::Start);
    act(&mut app, Action::Downloaded(2, Err(UpdateError::Signature("bad key".into()))));
    assert!(texts(&app).await.contains(&"Nie udało się pobrać aktualizacji: paczka ma niepoprawny podpis".to_owned()));
    assert!(logged(Level::Error, "Update to 0.2.2 rejected: invalid package signature: bad key"));

    act(&mut app, Action::Check);
    act(&mut app, Action::Checked(3, Ok(crate::updates::tests::found("0.2.2"))));
    act(&mut app, Action::Start);
    act(&mut app, Action::Downloaded(4, Ok(Arc::new(vec![1]))));
    assert!(matches!(app.updates.state, State::Installing(_)));
    assert!(logged(Level::Info, &format!("Installing update 0.2.2, running {}", env!("CARGO_PKG_VERSION"))));
    act(&mut app, Action::Installed(4, Err(UpdateError::Other("no space left".into()))));
    assert!(texts(&app).await.contains(&"Nie udało się zainstalować aktualizacji: no space left".to_owned()));
    assert!(logged(Level::Error, "Installing update 0.2.2 failed: no space left"));
    assert!(matches!(press(&app, "Otwórz stronę wydania").await.as_slice(), [Message::OpenUrl(url)] if url == RELEASE_PAGE));
}

/// Udana podmiana na macOS i Linuksie oraz instalator na Windows: ustawienia są zapisane, zanim
/// program odda sterowanie nowej wersji. Jeden test, bo zlecenie na koniec programu jest wspólne.
#[tokio::test]
async fn kolejnosc_instalacji() {
    for (os, station) in [(Os::Linux, "Przed AppImage"), (Os::Windows, "Przed instalatorem")] {
        let mut app = found("0.2.3");
        app.updates.os = os;
        act(&mut app, Action::Start);
        app.settings.station_name = station.into();
        let before = crate::updates::take_after_exit();
        assert!(before.is_none(), "nic przed pobraniem: {before:?}");
        act(&mut app, Action::Downloaded(2, Ok(Arc::new(vec![1, 2]))));
        if os == Os::Linux {
            assert!(crate::updates::take_after_exit().is_none(), "uruchomienie dopiero po podmianie");
            act(&mut app, Action::Installed(2, Ok(())));
        }
        assert_eq!(app.saved.as_ref().map(|s| s.station_name.as_str()), Some(station), "ustawienia zapisane");
        match crate::updates::take_after_exit() {
            Some(AfterExit::Restart(_)) if os == Os::Linux => {}
            Some(AfterExit::Install(update, bytes)) if os == Os::Windows => assert_eq!((update.version.as_str(), bytes.as_slice()), ("0.2.3", &[1, 2][..])),
            other => panic!("{os:?}: {other:?}"),
        }
    }
}

#[tokio::test]
async fn ostrzezenia_i_kopie_bez_aktualizacji() {
    let mut app = found("0.2.0");
    let close = "Program zamknie się na czas aktualizacji. QSO wpisane w formularzu, ale niedodane do logu, przepadnie.";
    let copies = "Instalator zamknie też inne uruchomione kopie OxiLog.";
    for os in [Os::Mac, Os::Linux, Os::Windows] {
        app.updates.os = os;
        let shown = texts(&app).await;
        assert!(shown.iter().any(|t| t == close));
        assert_eq!(shown.iter().any(|t| t == copies), os == Os::Windows, "{os:?}");
    }
    for (copy, reason) in [(Copy::Translocated, "Przenieś OxiLog do katalogu Aplikacje"), (Copy::Unpackaged, "Ta kopia programu nie aktualizuje się sama")] {
        app.updates.copy = copy;
        let shown = texts(&app).await;
        assert!(shown.iter().any(|t| t.contains(reason)), "{shown:?}");
        assert!(!shown.iter().any(|t| t.contains("Zaktualizuj") || t == close));
        assert!(matches!(press(&app, "Otwórz stronę wydania").await.as_slice(), [Message::OpenUrl(url)] if url == RELEASE_PAGE));
        act(&mut app, Action::Start);
        assert!(matches!(app.updates.state, State::Available(_)), "bez pobierania");
    }
}

/// Wszystkie teksty mieszczą się w oknie w obu językach, a obraz jest różny w obu wyglądach.
#[tokio::test]
async fn okno_w_obu_jezykach_i_wygladach() {
    let mut app = found("0.2.0");
    app.updates.os = Os::Windows;
    let id = app.os_windows[&WindowKind::Update];
    for lang in Lang::ALL {
        crate::i18n::set_lang(lang);
        let start = if lang == Lang::Pl { "Zaktualizuj i uruchom ponownie" } else { "Update and restart" };
        let found = Window::sized(SIZE).await.found_in(&app, id);
        let place = found.place(start).unwrap();
        assert!(Rectangle::with_size(SIZE).contains(place.center()) && place.y + place.height <= SIZE.height, "{lang:?}: {place:?}");
        for pref in [ThemePref::Light, ThemePref::Dark] {
            app.settings.theme = pref;
            let mut renderer = <iced::Renderer as Headless>::new(crate::table::UI_FONT, 13.into(), Some("tiny-skia")).await.unwrap();
            let theme = app.theme(id).unwrap();
            let mut view = app.view(id);
            let mut tree = Tree::new(&view);
            let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, SIZE));
            let viewport = Rectangle::with_size(SIZE);
            renderer.reset(viewport);
            let style = Style { text_color: theme.palette().text };
            view.as_widget().draw(&tree, &mut renderer, &theme, &style, Layout::new(&node), mouse::Cursor::Unavailable, &viewport);
            let pixels = renderer.screenshot(Size::new(560, 420), 1.0, theme.palette().background);
            let image = image::RgbaImage::from_raw(560, 420, pixels).unwrap();
            let dark = image.get_pixel(0, 0)[0] < 128;
            assert_eq!(dark, pref == ThemePref::Dark);
        }
    }
    crate::i18n::set_lang(Lang::Pl);
}

/// Szczegóły techniczne są tylko na poziomie DEBUG.
#[test]
fn szczegoly_sa_na_poziomie_debug() {
    crate::applog::set_debug(true);
    let checked = crate::updates::tests::found("0.7.7");
    crate::applog::set_debug(false);
    assert!(checked.update.is_some());
    let entries: Vec<_> = crate::applog::with(|l| {
        l.shown(Level::Debug).filter(|e| e.source == "update" && e.text.starts_with("Update manifest: http://127.0.0.1")).map(|e| e.level).collect()
    });
    assert!(!entries.is_empty() && entries.iter().all(|l| *l == Level::Debug), "{entries:?}");
}
