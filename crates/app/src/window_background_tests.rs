//! Jednakowe tło okien w obu trybach (unify-window-background): kolory z obrazu prawdziwego widoku.

use iced::advanced::layout::Limits;
use iced::advanced::renderer::{Headless, Style};
use iced::advanced::widget::Tree;
use iced::advanced::{Layout, Renderer as _};
use iced::{Rectangle, Theme, mouse};

use super::column_menu_tests::{boot, send};
use super::*;
use crate::settings::ThemePref;

const SIZE: Size = Size::new(900.0, 600.0);

/// Obraz okna `id` w wyglądzie wybranym w programie.
async fn image(app: &App, id: window::Id) -> image::RgbaImage {
    let mut renderer = <iced::Renderer as Headless>::new(iced::Font::default(), 13.into(), Some("tiny-skia")).await.unwrap();
    let theme = app.theme(id).unwrap();
    let mut view = app.view(id);
    let mut tree = Tree::new(&view);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, SIZE));
    let viewport = Rectangle::with_size(SIZE);
    renderer.reset(viewport);
    let text = Style { text_color: theme.palette().text };
    view.as_widget().draw(&tree, &mut renderer, &theme, &text, Layout::new(&node), mouse::Cursor::Unavailable, &viewport);
    let (w, h) = (SIZE.width as u32, SIZE.height as u32);
    let pixels = renderer.screenshot(Size::new(w, h), 1.0, theme.palette().background);
    image::RgbaImage::from_raw(w, h, pixels).unwrap()
}

/// Tło ramek danego wyglądu, takie jak w bibliotece przed zmianą.
fn expected(theme: &Theme) -> [u8; 4] {
    let color = theme.extended_palette().background.weakest.color;
    assert_ne!(color, theme.palette().background, "tło ramki różni się od tła aplikacji");
    color.into_rgba8()
}

fn check(image: &image::RgbaImage, points: &[(u32, u32)], color: [u8; 4], what: &str) {
    for &(x, y) in points {
        let found = image.get_pixel(x, y).0;
        assert!((0..4).all(|c| found[c].abs_diff(color[c]) <= 1), "{what} w ({x}, {y}): {found:?} zamiast {color:?}");
    }
}

/// Rogi okna; `bottom` to wysokość bez paska stanu.
fn corners(bottom: f32) -> [(u32, u32); 4] {
    let (right, bottom) = (SIZE.width as u32 - 1, bottom as u32 - 1);
    [(0, 0), (right, 0), (0, bottom), (right, bottom)]
}

/// Wnętrze lewej górnej ramki, w jej marginesie pod paskiem tytułu.
fn in_frame(app: &App) -> [(u32, u32); 1] {
    let menu = if app.menu_bar { 30 } else { 0 };
    [(FRAMES_PAD as u32 + 3, menu + 60)]
}

async fn check_all_windows(app: &App, theme: &Theme) {
    let color = expected(theme);
    let main = image(app, app.main_id).await;
    if app.ws.mode() == WindowMode::Multi {
        let bottom = corners(SIZE.height - STATUS_H);
        // Nad New QSO może być pasek menu.
        check(&main, if app.menu_bar { &bottom[2..] } else { &bottom }, color, "New QSO");
    } else {
        check(&main, &in_frame(app), color, "ramka");
    }
    for (kind, id) in &app.os_windows {
        check(&image(app, *id).await, &corners(SIZE.height), color, &format!("{kind:?}"));
    }
}

/// „New QSO w obu trybach” i „Zmiana wyglądu”.
#[tokio::test]
async fn tlo_w_obu_trybach_i_wygladach() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    for (pref, theme) in [(ThemePref::Light, Theme::Light), (ThemePref::Dark, Theme::Dark)] {
        send(&mut app, Message::Cmd(Command::SetTheme(pref)));
        check_all_windows(&app, &theme).await;
    }
    send(&mut app, Message::Cmd(Command::ToggleMode));
    send(&mut app, Message::Settled);
    assert!(app.os_windows.contains_key(&WindowKind::Log));
    for (pref, theme) in [(ThemePref::Dark, Theme::Dark), (ThemePref::Light, Theme::Light)] {
        send(&mut app, Message::Cmd(Command::SetTheme(pref)));
        check_all_windows(&app, &theme).await;
    }
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Okno zawsze osobne”: Dziennik w trybie jednookienkowym ma tło ramki Log.
#[tokio::test]
async fn dziennik_jak_ramka() {
    let (mut app, path, _) = boot(WindowMode::Single).await;
    send(&mut app, Message::Cmd(Command::SetTheme(ThemePref::Light)));
    send(&mut app, Message::Cmd(Command::ToggleWindow(WindowKind::AppLog)));
    assert!(app.os_windows.contains_key(&WindowKind::AppLog));
    check_all_windows(&app, &Theme::Light).await;
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// „Okno dialogowe”: to samo tło w karcie nad ramkami i w osobnym oknie.
#[tokio::test]
async fn okno_dialogowe_w_obu_trybach() {
    let (mut app, path, _) = boot(WindowMode::Multi).await;
    send(&mut app, Message::Cmd(Command::SetTheme(ThemePref::Light)));
    send(&mut app, Message::AdifImportFile(Some("test.adi".into())));
    let color = expected(&Theme::Light);
    let id = app.dialog_window.as_ref().unwrap().id;
    check(&image(&app, id).await, &corners(SIZE.height), color, "osobne okno dialogowe");
    send(&mut app, Message::Cmd(Command::ToggleMode));
    assert!(app.dialog_window.is_none());
    // Karta jest na środku okna: punkt w jej lewym marginesie.
    let left = (SIZE.width - MainDialog::AdifImport.width()) / 2.0;
    check(&image(&app, app.main_id).await, &[(left as u32 + 5, SIZE.height as u32 / 2)], color, "karta okna dialogowego");
    drop(app);
    let _ = std::fs::remove_file(path);
}

/// Ekran startowy zostaje na tle aplikacji.
#[tokio::test]
async fn ekran_startowy_bez_zmian() {
    for mode in [WindowMode::Single, WindowMode::Multi] {
        let settings = Settings { window_mode: mode, internet: false, theme: ThemePref::Light, ..Settings::default().upgraded(Lang::Pl) };
        let (app, _task) = App::boot_with(settings, None);
        assert!(app.core.log.is_none());
        let bottom = corners(SIZE.height - STATUS_H);
        check(&image(&app, app.main_id).await, &bottom[2..], [255; 4], "ekran startowy");
    }
}
