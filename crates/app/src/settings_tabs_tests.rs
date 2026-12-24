//! Karty Ustawień i karta Profile QSO (reorganize-settings-tabs), na prawdziwym widoku okna.

use std::path::PathBuf;

use iced::advanced::layout::Limits;
use iced::advanced::renderer::Headless;
use iced::advanced::widget::operation::{Operation, Scrollable};
use iced::advanced::{Layout, Shell, clipboard, widget::Tree};
use iced::{Point, Rectangle, Vector, mouse, widget};

use super::column_menu_tests::{boot, send};
use super::integration::{log_with_profile, open_book, until};
use super::*;
use crate::i18n::set_lang;
use crate::ui::{PROFILE_FIELDS_ID, PROFILE_LIST_ID, SETTINGS_TABS_ID};

const TABS: [SettingsTab; 7] = [
    SettingsTab::General,
    SettingsTab::Profiles,
    SettingsTab::Radio,
    SettingsTab::Cluster,
    SettingsTab::Bands,
    SettingsTab::Messages,
    SettingsTab::Services,
];

fn tab_names() -> [String; 7] {
    [
        tr!("settings-tab-general"),
        tr!("settings-tab-profiles"),
        tr!("settings-tab-radio"),
        tr!("settings-tab-cluster"),
        tr!("settings-tab-bands"),
        tr!("settings-tab-messages"),
        tr!("settings-tab-services"),
    ]
}

/// Teksty i przewijane obszary okna, z położeniem na ekranie. `scroll_by` przewija wskazany obszar.
#[derive(Default)]
pub(super) struct Found {
    pub(super) texts: Vec<(Rectangle, String)>,
    scrolls: Vec<(Option<widget::Id>, Rectangle, Rectangle)>,
    scroll_by: Option<(&'static str, Vector)>,
}

impl Operation for Found {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(&mut self, id: Option<&widget::Id>, bounds: Rectangle, content: Rectangle, _: Vector, state: &mut dyn Scrollable) {
        if let Some((area, by)) = self.scroll_by
            && id == Some(&widget::Id::new(area))
        {
            state.scroll_by(operation::AbsoluteOffset { x: by.x, y: by.y }, bounds, content);
        }
        self.scrolls.push((id.cloned(), bounds, content));
    }

    fn text(&mut self, _: Option<&widget::Id>, bounds: Rectangle, text: &str) {
        self.texts.push((bounds, text.to_owned()));
    }
}

impl Found {
    pub(super) fn text(&self, wanted: &str) -> Rectangle {
        self.texts.iter().find(|(_, t)| t == wanted).unwrap_or_else(|| panic!("brak tekstu {wanted}: {:?}", self.texts)).0
    }

    pub(super) fn scroll(&self, id: &'static str) -> (Rectangle, Rectangle) {
        let found = self.scrolls.iter().find(|(i, ..)| i.as_ref() == Some(&widget::Id::new(id))).unwrap();
        (found.1, found.2)
    }

    fn tabs(&self) -> Vec<Rectangle> {
        self.texts[..7].iter().map(|(b, _)| *b).collect()
    }

    /// Bez tekstów okna głównego, które w trybie jednookienkowym jest pod Ustawieniami.
    fn only_settings(&mut self) {
        let names = tab_names();
        let start = self.texts.windows(7).position(|w| w.iter().zip(&names).all(|((_, t), n)| t == n)).expect("rząd zakładek");
        self.texts.drain(..start);
    }
}

/// Okno z Ustawieniami i jego domyślny rozmiar.
pub(super) fn settings_window(app: &App) -> (window::Id, Size) {
    if app.ws.mode() == WindowMode::Multi {
        let size = WindowKind::Settings.default_size();
        (app.os_windows[&WindowKind::Settings], Size::new(size.x, size.y))
    } else {
        let size = WindowMode::Single.default_main_size();
        (app.main_id, Size::new(size.x, size.y))
    }
}

/// Zawartość okna Ustawień po przewinięciu `scroll_by` i wiadomości z kliknięcia tekstu `click`.
pub(super) async fn look(app: &App, size: Size, scroll_by: Option<(&'static str, Vector)>, click: Option<&str>) -> (Found, Vec<Message>) {
    let renderer = <iced::Renderer as Headless>::new(crate::table::UI_FONT, 13.into(), Some("tiny-skia")).await.unwrap();
    let mut view = app.view(settings_window(app).0);
    let mut tree = Tree::new(&view);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, size));
    let mut scroll = Found { scroll_by, ..Found::default() };
    view.as_widget_mut().operate(&mut tree, Layout::new(&node), &renderer, &mut scroll);
    let mut found = Found::default();
    view.as_widget_mut().operate(&mut tree, Layout::new(&node), &renderer, &mut found);
    found.only_settings();
    let mut messages = Vec::new();
    if let Some(click) = click {
        // Położenie tekstu bez przesunięcia; na ekranie jest przesunięty o przewinięcie.
        let by = scroll_by.map_or(Vector::ZERO, |(_, by)| by);
        let at = found.text(click).center() - by;
        assert!(at.x < size.width && at.y < size.height, "{click} poza oknem: {at:?}");
        for event in [mouse::Event::ButtonPressed(mouse::Button::Left), mouse::Event::ButtonReleased(mouse::Button::Left)] {
            let mut shell = Shell::new(&mut messages);
            let cursor = mouse::Cursor::Available(Point::new(at.x, at.y));
            let area = Rectangle::with_size(size);
            view.as_widget_mut().update(&mut tree, &Event::Mouse(event), Layout::new(&node), cursor, &renderer, &mut clipboard::Null, &mut shell, &area);
        }
    }
    (found, messages)
}

/// Wiadomości z kliknięcia punktu okna Ustawień (widżety `radio` nie zgłaszają swojego tekstu).
pub(super) async fn click_at(app: &App, size: Size, at: Point) -> Vec<Message> {
    let renderer = <iced::Renderer as Headless>::new(crate::table::UI_FONT, 13.into(), Some("tiny-skia")).await.unwrap();
    let mut view = app.view(settings_window(app).0);
    let mut tree = Tree::new(&view);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, size));
    let mut messages = Vec::new();
    for event in [mouse::Event::ButtonPressed(mouse::Button::Left), mouse::Event::ButtonReleased(mouse::Button::Left)] {
        let mut shell = Shell::new(&mut messages);
        let area = Rectangle::with_size(size);
        view.as_widget_mut().update(&mut tree, &Event::Mouse(event), Layout::new(&node), mouse::Cursor::Available(at), &renderer, &mut clipboard::Null, &mut shell, &area);
    }
    messages
}

/// Kliknięcie tekstu w oknie Ustawień w domyślnym rozmiarze.
pub(super) async fn click(app: &mut App, text: &str) {
    let (_, messages) = look(app, settings_window(app).1, None, Some(text)).await;
    assert!(!messages.is_empty(), "{text}: bez reakcji");
    for message in messages {
        send(app, message);
    }
}

/// Czy przycisk z tekstem reaguje na kliknięcie.
async fn enabled(app: &App, text: &str) -> bool {
    !look(app, settings_window(app).1, None, Some(text)).await.1.is_empty()
}

pub(super) fn open_settings(app: &mut App, tab: SettingsTab) {
    let _task = app.run(Command::Settings);
    let _task = app.after_update();
    send(app, Message::SettingsTab(tab));
}

/// Log z profilami „Dom” (aktywny) i `others`, z otwartą kartą Profile QSO.
async fn app_with_profiles(mode: WindowMode, others: &[&str]) -> (App, PathBuf) {
    let (path, _, home) = log_with_profile("Dom").await;
    let book = open_book(&path).await;
    for name in others {
        let station = oxilog_core::StationValues::new().with("station_call", "SP9XYZ").unwrap();
        book.create_profile(name, station).await.unwrap();
    }
    book.close().await;
    let settings = Settings { window_mode: mode, internet: false, ..Settings::default().upgraded(Lang::Pl) };
    let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
    until(&mut app, |app| app.core.log.as_ref().is_some_and(|l| l.profiles.len() == others.len() + 1)).await;
    send(&mut app, Message::Activate(home));
    until(&mut app, |app| active(app) == Some("Dom".to_owned())).await;
    open_settings(&mut app, SettingsTab::Profiles);
    (app, path)
}

fn active(app: &App) -> Option<String> {
    let log = app.core.log.as_ref()?;
    log.session.active_profile().map(|id| log.profile_name(id))
}

fn editor(app: &App) -> &ProfileEditor {
    app.core.log.as_ref().unwrap().editor.as_ref().expect("pokazany profil")
}

fn shown(app: &App) -> &str {
    &editor(app).name
}

fn discard(app: &App) -> Option<Discard> {
    app.core.log.as_ref().unwrap().discard
}

fn profile_id(app: &App, name: &str) -> Uuid {
    app.core.log.as_ref().unwrap().profiles.iter().find(|p| p.name == name).unwrap().id
}

fn grid(app: &mut App, value: &str) {
    send(app, Message::EdField("my_grid", value.into()));
}

fn esc(app: &mut App, id: window::Id) {
    send(app, Message::Event(id, super::integration::operator_key(Named::Escape, keyboard::Modifiers::empty()), false));
}

pub(super) fn done(app: App, path: PathBuf) {
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Pierwsze otwarcie Ustawień”, wszystkie zakładki widoczne w domyślnym rozmiarze i „Zwężone okno”.
#[tokio::test]
async fn zakladki_w_jednym_rzedzie() {
    for mode in [WindowMode::Single, WindowMode::Multi] {
        let (mut app, path, _) = boot(mode).await;
        let _task = app.run(Command::Settings);
        let _task = app.after_update();
        assert_eq!(app.settings_tab, SettingsTab::General);
        let (_, size) = settings_window(&app);
        for lang in [Lang::En, Lang::Pl] {
            set_lang(lang);
            let (found, _) = look(&app, size, None, None).await;
            let tabs = found.tabs();
            let (area, content) = found.scroll(SETTINGS_TABS_ID);
            assert!(content.width <= area.width, "{mode:?} {lang:?}: {} > {}", content.width, area.width);
            assert!(tabs.iter().all(|t| t.y == tabs[0].y && t.height == tabs[0].height), "{tabs:?}");
            assert!(tabs.windows(2).all(|w| w[0].x + w[0].width < w[1].x), "{tabs:?}");
        }
        // Każda karta rysuje się i jest wybierana kliknięciem.
        for (tab, name) in TABS.into_iter().zip(tab_names()) {
            click(&mut app, &name).await;
            assert_eq!(app.settings_tab, tab, "{name}");
        }
        done(app, path);
    }

    let (mut app, path, _) = boot(WindowMode::Multi).await;
    open_settings(&mut app, SettingsTab::General);
    let narrow = Size::new(300.0, 560.0);
    let last = tab_names()[6].clone();
    let (found, _) = look(&app, narrow, None, None).await;
    let tabs = found.tabs();
    assert!(tabs.iter().all(|t| t.y == tabs[0].y) && tabs[6].x > narrow.width, "{tabs:?}");
    let (area, content) = found.scroll(SETTINGS_TABS_ID);
    // Pasek przewijania leży pod zakładkami.
    assert!(tabs[0].y + tabs[0].height < area.y + area.height - 4.0);
    let by = Vector::new(content.width - area.width, 0.0);
    let (_, messages) = look(&app, narrow, Some((SETTINGS_TABS_ID, by)), Some(&last)).await;
    assert!(matches!(messages[..], [Message::SettingsTab(SettingsTab::Services)]), "{messages:?}");
    done(app, path);
}

/// „Ustawienie nazwy stanowiska” i „Zbyt długa nazwa” na karcie Ogólne.
#[tokio::test]
async fn nazwa_stanowiska_na_karcie_ogolne() {
    let (mut app, path, _) = boot(WindowMode::Multi).await;
    open_settings(&mut app, SettingsTab::General);
    send(&mut app, Message::StationName("RUN1".into()));
    let (_, size) = settings_window(&app);
    let (found, _) = look(&app, size, None, None).await;
    assert!(found.text(&tr!("settings-station")).y < found.text(&tr!("settings-multi-op")).y);
    assert_eq!(app.settings.station_name, "RUN1");
    send(&mut app, Message::StationName("A".repeat(33)));
    let (found, _) = look(&app, size, None, None).await;
    found.text(&app.station_name_error().expect("limit długości"));
    assert_eq!(app.settings.station_name, "RUN1");
    done(app, path);
}

/// Emisje i granice na jednej karcie: zaznaczenie emisji nie porzuca wpisu, a inna karta tak
/// („Opuszczenie karty z błędem”). „Wpis po zmianie” sprawdza `karta_qrg_bez_logu`.
#[tokio::test]
async fn pasma_i_emisje_na_jednej_karcie() {
    let (mut app, path, _) = boot(WindowMode::Multi).await;
    open_settings(&mut app, SettingsTab::Bands);
    let (found, _) = look(&app, settings_window(&app).1, None, None).await;
    assert!(found.text(&tr!("dxcc-group-digital")).y < found.text(&tr!("qrg-band")).y);
    assert_eq!(found.texts.iter().filter(|(_, t)| *t == tr!("settings-local-note")).count(), 1);
    send(&mut app, Message::QrgField("40M", 3, "7350".into()));
    send(&mut app, Message::ShowMode("JT9", true));
    assert!(app.qrg_error("40M").is_some());
    send(&mut app, Message::SettingsTab(SettingsTab::General));
    send(&mut app, Message::SettingsTab(SettingsTab::Bands));
    assert_eq!((app.qrg_error("40M"), app.qrg_texts("40M")[3].as_str()), (None, "7200"));
    done(app, path);
}

/// „Wejście na kartę”, „Wybór profilu do edycji”, „Zmiana aktywnego profilu”, „Usunięcie
/// pokazanego profilu” i „Utworzenie profilu”.
#[tokio::test]
async fn profil_pokazany_na_karcie() {
    for mode in [WindowMode::Single, WindowMode::Multi] {
        let (mut app, path) = app_with_profiles(mode, &["Aktywacja", "SOTA"]).await;
        assert_eq!(shown(&app), "Dom", "aktywny, a nie pierwszy z listy");

        click(&mut app, "SOTA").await;
        assert_eq!((shown(&app), active(&app).as_deref()), ("SOTA", Some("Dom")));
        let (found, _) = look(&app, settings_window(&app).1, None, None).await;
        found.text("Dom");

        let other = profile_id(&app, "Aktywacja");
        send(&mut app, Message::Activate(other));
        until(&mut app, |app| active(app).as_deref() == Some("Aktywacja")).await;
        assert_eq!(shown(&app), "SOTA");

        // Bez zmian następne wejście pokazuje aktywny.
        send(&mut app, Message::SettingsTab(SettingsTab::Radio));
        send(&mut app, Message::SettingsTab(SettingsTab::Profiles));
        assert_eq!(shown(&app), "Aktywacja");

        let sota = profile_id(&app, "SOTA");
        send(&mut app, Message::ShowProfile(sota));
        click(&mut app, &tr!("profile-delete")).await;
        send(&mut app, Message::DelKeep);
        until(&mut app, |app| app.core.log.as_ref().unwrap().profiles.len() == 2).await;
        assert_eq!(shown(&app), "Aktywacja");

        click(&mut app, &tr!("profiles-new")).await;
        assert!(editor(&app).id.is_none() && shown(&app).is_empty());
        send(&mut app, Message::EdName("SOTA".into()));
        send(&mut app, Message::EdField("station_call", "SP9XYZ/P".into()));
        click(&mut app, &tr!("button-save")).await;
        until(&mut app, |app| app.core.log.as_ref().unwrap().profiles.len() == 3).await;
        assert_eq!(editor(&app).id, Some(profile_id(&app, "SOTA")));
        assert_eq!(editor(&app).fields["station_call"], "SP9XYZ/P");
        assert!(!editor(&app).changed());
        done(app, path);
    }
}

/// „Pusty log” i log bez aktywnego profilu.
#[tokio::test]
async fn karta_bez_aktywnego_profilu() {
    let path = std::env::temp_dir().join(format!("oxilog-settings-{}.oxilog", Uuid::now_v7()));
    oxilog_core::Logbook::new(oxilog_core::Log::create_sqlite(&path).await.unwrap(), false).close().await;
    let settings = Settings { window_mode: WindowMode::Multi, internet: false, ..Settings::default().upgraded(Lang::Pl) };
    let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
    until(&mut app, |app| app.core.log.as_ref().is_some_and(|l| l.profiles_loaded)).await;
    open_settings(&mut app, SettingsTab::Profiles);
    assert!(editor(&app).id.is_none() && !editor(&app).changed());
    done(app, path);

    let (mut app, path, _) = boot(WindowMode::Multi).await;
    assert_eq!(active(&app), None);
    open_settings(&mut app, SettingsTab::Profiles);
    assert_eq!(shown(&app), "Dom", "pierwszy z listy");
    done(app, path);
}

/// Odświeżenie listy profili: bez zmian użytkownika nowe dane, ze zmianami zostaje wpis.
#[tokio::test]
async fn odswiezenie_listy_profili() {
    let (mut app, path) = app_with_profiles(WindowMode::Multi, &[]).await;
    let id = profile_id(&app, "Dom");
    let edit = |name: &str| Request::EditProfile {
        id,
        name: name.into(),
        station: oxilog_core::StationValues::new().with("station_call", "SP9ABC").unwrap(),
        confirm: Confirm::No,
    };
    let listed = |name: &'static str| move |app: &App| app.core.log.as_ref().unwrap().profiles[0].name == name;
    app.core.send(edit("Domek"), Kind::Load);
    app.core.send(Request::ListProfiles, Kind::LoadProfiles);
    until(&mut app, listed("Domek")).await;
    assert_eq!(shown(&app), "Domek");

    grid(&mut app, "JO90");
    app.core.send(edit("Dom 3"), Kind::Load);
    app.core.send(Request::ListProfiles, Kind::LoadProfiles);
    until(&mut app, listed("Dom 3")).await;
    assert_eq!((shown(&app), editor(&app).fields["my_grid"].as_str()), ("Domek", "JO90"));
    done(app, path);
}

/// „Wiele profili”, pasek listy pól przy prawej krawędzi i przyciski widoczne bez przewijania.
#[tokio::test]
async fn lista_i_pola_przewijaja_sie_osobno() {
    let names: Vec<String> = (1..40).map(|n| format!("Profil {n:02}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    for mode in [WindowMode::Single, WindowMode::Multi] {
        let (app, path) = app_with_profiles(mode, &names).await;
        let (_, size) = settings_window(&app);
        for lang in [Lang::En, Lang::Pl] {
            set_lang(lang);
            let (found, _) = look(&app, size, None, None).await;
            let (list, list_content) = found.scroll(PROFILE_LIST_ID);
            let (fields, _) = found.scroll(PROFILE_FIELDS_ID);
            assert!(list_content.height > list.height);
            assert!(list.x + list.width < fields.x);
            let new = found.text(&tr!("profiles-new"));
            assert!(new.y + new.height <= list.y, "nowy profil nad listą: {new:?}");
            // Oba okna mają 16 px marginesu, a okno dialogowe 620 px szerokości.
            let right = if mode == WindowMode::Multi { size.width - 16.0 } else { (size.width + 620.0) / 2.0 - 16.0 };
            assert!((fields.x + fields.width - right).abs() < 1.0, "{fields:?} {right}");
            let bottom = if mode == WindowMode::Multi { size.height - 16.0 } else { (size.height + 640.0) / 2.0 + 40.0 };
            for text in [tr!("button-save"), tr!("profile-lock"), tr!("profile-restore"), tr!("profile-delete")] {
                let at = found.text(&text);
                assert!(at.y >= fields.y + fields.height.min(list.height) && at.y + at.height <= bottom, "{text}: {at:?}");
                assert!(at.x + at.width <= right, "{text}: {at:?}");
            }
        }
        // Niskie okno: przewijają się pola, a przyciski zostają widoczne.
        if mode == WindowMode::Multi {
            let low = Size::new(size.width, 320.0);
            let (found, _) = look(&app, low, None, None).await;
            let (fields, content) = found.scroll(PROFILE_FIELDS_ID);
            assert!(content.height > fields.height && fields.height > 0.0, "{fields:?}");
            for text in [tr!("button-save"), tr!("profile-delete")] {
                let at = found.text(&text);
                assert!(at.y >= fields.y + fields.height.min(1.0) && at.y + at.height <= low.height - 16.0, "{text}: {at:?}");
            }
        }
        // Po przewinięciu listy klikalny jest profil z jej końca, a pola i przyciski są na miejscu.
        let (before, _) = look(&app, size, None, None).await;
        let (list, content) = before.scroll(PROFILE_LIST_ID);
        let by = Vector::new(0.0, content.height - list.height);
        let (after, messages) = look(&app, size, Some((PROFILE_LIST_ID, by)), Some("Profil 39")).await;
        assert!(matches!(messages[..], [Message::ShowProfile(id)] if id == profile_id(&app, "Profil 39")), "{messages:?}");
        assert_eq!(before.scroll(PROFILE_FIELDS_ID), after.scroll(PROFILE_FIELDS_ID));
        let save = tr!("button-save");
        let (_, messages) = look(&app, size, Some((PROFILE_LIST_ID, by)), None).await;
        assert!(messages.is_empty());
        assert_eq!(before.text(&save), after.text(&save));
        done(app, path);
    }
}

/// „Odrzucenie zmian”, „Inna karta” i „Cofnięta zmiana”.
#[tokio::test]
async fn pytanie_przed_innym_profilem() {
    for mode in [WindowMode::Single, WindowMode::Multi] {
        let (mut app, path) = app_with_profiles(mode, &["SOTA"]).await;
        let sota = profile_id(&app, "SOTA");
        grid(&mut app, "JO90");
        send(&mut app, Message::SettingsTab(SettingsTab::Radio));
        send(&mut app, Message::SettingsTab(SettingsTab::Profiles));
        assert_eq!((discard(&app), editor(&app).fields["my_grid"].as_str()), (None, "JO90"));

        grid(&mut app, "");
        click(&mut app, "SOTA").await;
        assert_eq!((discard(&app), shown(&app)), (None, "SOTA"));
        let home = profile_id(&app, "Dom");
        send(&mut app, Message::ShowProfile(home));

        grid(&mut app, "JO90");
        click(&mut app, "SOTA").await;
        assert_eq!((discard(&app), shown(&app)), (Some(Discard::Show(sota)), "Dom"));
        let (found, _) = look(&app, settings_window(&app).1, None, None).await;
        found.text(&tr!("profile-discard", name = "Dom"));
        click(&mut app, &tr!("button-yes")).await;
        assert_eq!((discard(&app), shown(&app)), (None, "SOTA"));
        send(&mut app, Message::ShowProfile(home));
        assert_eq!(editor(&app).fields["my_grid"], "");

        // Nowy profil: to samo pytanie, a potem własne dla jego zmian.
        grid(&mut app, "JO90");
        click(&mut app, &tr!("profiles-new")).await;
        assert_eq!(discard(&app), Some(Discard::New));
        click(&mut app, &tr!("button-no")).await;
        assert_eq!((discard(&app), shown(&app)), (None, "Dom"));
        send(&mut app, Message::NewProfile);
        send(&mut app, Message::DiscardYes);
        assert!(editor(&app).id.is_none());
        send(&mut app, Message::EdName("Pole".into()));
        send(&mut app, Message::ShowProfile(sota));
        let (found, _) = look(&app, settings_window(&app).1, None, None).await;
        found.text(&tr!("profile-discard-new"));
        done(app, path);
    }
}

/// „Powrót do edycji”: przycisk zamknięcia, przycisk systemowy i Esc; Esc w pytaniu znaczy „Nie”.
#[tokio::test]
async fn pytanie_przed_zamknieciem_ustawien() {
    for mode in [WindowMode::Single, WindowMode::Multi] {
        let (mut app, path) = app_with_profiles(mode, &[]).await;
        let (id, _) = settings_window(&app);
        let close = |app: &mut App| {
            if mode == WindowMode::Multi {
                send(app, Message::Event(id, Event::Window(window::Event::CloseRequested), false));
            } else {
                esc(app, id);
            }
        };
        grid(&mut app, "JO90");
        for answer in 0..2 {
            close(&mut app);
            assert_eq!(discard(&app), Some(Discard::CloseSettings), "{mode:?}");
            if answer == 0 { esc(&mut app, id) } else { send(&mut app, Message::DiscardNo) }
            assert!(discard(&app).is_none() && app.ws.is_open(WindowKind::Settings), "{mode:?}");
            assert_eq!(editor(&app).fields["my_grid"], "JO90");
        }
        // Pytanie także z innej karty.
        send(&mut app, Message::SettingsTab(SettingsTab::Radio));
        send(&mut app, Message::Close(WindowKind::Settings));
        assert_eq!(discard(&app), Some(Discard::CloseSettings));
        send(&mut app, Message::DiscardYes);
        assert!(!app.ws.is_open(WindowKind::Settings) && app.core.log.as_ref().unwrap().editor.is_none());

        // Bez zmian okno zamyka się od razu, a karta nie jest oknem dialogowym.
        open_settings(&mut app, SettingsTab::Profiles);
        assert_eq!((shown(&app), editor(&app).changed()), ("Dom", false));
        assert_eq!(app.dialog_open(), mode == WindowMode::Single);
        let (id, _) = settings_window(&app);
        if mode == WindowMode::Multi {
            send(&mut app, Message::Event(id, Event::Window(window::Event::CloseRequested), false));
        } else {
            esc(&mut app, id);
        }
        assert!(discard(&app).is_none() && !app.ws.is_open(WindowKind::Settings), "{mode:?}");
        done(app, path);
    }
}

/// „Blokada po zapisie”: polecenia na zapisanym profilu i pola po zablokowaniu.
#[tokio::test]
async fn blokada_i_przywracanie_po_zapisie() {
    let (mut app, path) = app_with_profiles(WindowMode::Multi, &[]).await;
    let (lock, restore) = (tr!("profile-lock"), tr!("profile-restore"));
    assert!(enabled(&app, &lock).await && enabled(&app, &restore).await);
    grid(&mut app, "jo90");
    assert!(!enabled(&app, &lock).await && !enabled(&app, &restore).await);
    click(&mut app, &tr!("button-save")).await;
    until(&mut app, |app| !editor(app).changed()).await;
    assert_eq!(shown(&app), "Dom");
    assert!(!editor(&app).fields["my_grid"].is_empty());
    assert!(enabled(&app, &lock).await && enabled(&app, &restore).await);
    click(&mut app, &lock).await;
    until(&mut app, |app| editor(app).locked).await;
    assert!(!enabled(&app, &tr!("button-save")).await && !enabled(&app, &tr!("profile-delete")).await);
    assert!(enabled(&app, &tr!("profile-unlock")).await);
    done(app, path);
}
