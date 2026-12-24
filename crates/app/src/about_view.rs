use std::sync::LazyLock;

use iced::widget::{canvas, column, image::Handle, rich_text, span, text};
use iced::{Alignment, ContentFit, Fill, Rectangle, Renderer, Size, Theme, mouse};

use super::{El, Message};

/// Adres projektu z metadanych Cargo (`repository` w manifeście workspace).
pub(crate) const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
/// Właściciel praw, taki sam w README (add-gpl-license D2).
const COPYRIGHT: &str = "© 2026 Kamil Palkowski (SQ8KFH)";
/// Tekst licencji programu; plik LICENSE w prywatnym repozytorium dałby błąd 404.
const LICENSE_URL: &str = "https://www.gnu.org/licenses/gpl-3.0.html";

/// Czy adres można otworzyć w przeglądarce: tylko `http` i `https`, żeby polecenie systemu nie
/// dostało ścieżki ani innego schematu (add-help-documents D5).
pub(crate) fn is_web_url(url: &str) -> bool {
    let starts = |prefix: &str| url.get(..prefix.len()).is_some_and(|s| s.eq_ignore_ascii_case(prefix));
    starts("http://") || starts("https://")
}

/// Polecenie systemu otwierające adres w domyślnej przeglądarce albo plik w domyślnym programie.
pub(crate) fn browser_command(target: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
    let (program, args): (&str, &[&str]) = if cfg!(target_os = "macos") {
        ("open", &[])
    } else if cfg!(windows) {
        ("rundll32", &["url.dll,FileProtocolHandler"])
    } else {
        ("xdg-open", &[])
    };
    let mut cmd = std::process::Command::new(program);
    cmd.args(args).arg(target);
    cmd
}

static LIGHT: LazyLock<Handle> =
    LazyLock::new(|| feathered_artwork(include_bytes!("../../../assets/jasny.png")));
static DARK: LazyLock<Handle> =
    LazyLock::new(|| feathered_artwork(include_bytes!("../../../assets/ciemny.png")));

// Maska alfa łączy brzegi z rzeczywistym tłem okna w każdym motywie.
fn feathered_artwork(bytes: &[u8]) -> Handle {
    let mut image = image::load_from_memory(bytes)
        .expect("wbudowana grafika OxiLog")
        .into_rgba8();
    let (width, height) = image.dimensions();
    let fade = height.min(width) as f32 * 0.075;
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        let edge = x.min(width - 1 - x).min(y).min(height - 1 - y);
        if (edge as f32) < fade {
            let t = edge as f32 / fade;
            pixel[3] = (f32::from(pixel[3]) * t * t * (3.0 - 2.0 * t)).round() as u8;
        }
    }
    Handle::from_rgba(width, height, image.into_raw())
}

pub(super) fn view() -> El<'static> {
    column![
        canvas(Artwork).width(Fill).height(Fill),
        text("OxiLog").size(24),
        text(tr!("about-version", version = env!("CARGO_PKG_VERSION"))),
        link(REPOSITORY, REPOSITORY, 13),
        text(COPYRIGHT).size(12),
        link(tr!("about-license"), LICENSE_URL, 12),
    ]
    .align_x(Alignment::Center)
    .spacing(6)
    .padding(16)
    .width(Fill)
    .height(Fill)
    .into()
}

/// Wiersz otwierający adres w przeglądarce.
fn link(label: impl Into<String>, url: &'static str, size: u32) -> El<'static> {
    rich_text![span(label.into()).link(url).underline(true)]
        .size(size)
        .style(|t: &Theme| iced::widget::text::Style { color: Some(t.extended_palette().primary.base.color) })
        .on_link_click(|url: &'static str| Message::OpenUrl(url.into()))
        .into()
}

struct Artwork;

impl canvas::Program<Message> for Artwork {
    type State = ();

    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let handle = if theme.extended_palette().is_dark {
            &*DARK
        } else {
            &*LIGHT
        };
        let size = ContentFit::Contain.fit(Size::new(1536.0, 1024.0), bounds.size());
        let target = Rectangle {
            x: (bounds.width - size.width) / 2.0,
            y: (bounds.height - size.height) / 2.0,
            ..Rectangle::with_size(size)
        };
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        frame.draw_image(target, handle);
        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::{
        Layout, Renderer as _, layout, renderer, renderer::Headless, widget::Tree,
    };
    use iced::{Font, Pixels};

    #[test]
    fn adres_projektu() {
        assert_eq!(REPOSITORY, "https://github.com/c3h9dx/OxiLog");
    }

    #[test]
    fn przegladarka_dostaje_adres() {
        let cmd = browser_command(REPOSITORY);
        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(args.last().unwrap().to_str(), Some(REPOSITORY));
        let program = cmd.get_program().to_str().unwrap().to_owned();
        if cfg!(target_os = "macos") {
            assert_eq!(program, "open");
        } else if cfg!(windows) {
            assert_eq!(program, "rundll32");
        } else {
            assert_eq!(program, "xdg-open");
        }
    }

    #[test]
    fn tylko_adresy_internetowe() {
        for url in [REPOSITORY, LICENSE_URL, "http://example.com", "HTTP://EXAMPLE.COM", "HttpS://example.com"] {
            assert!(is_web_url(url), "{url}");
        }
        for url in ["", "shortcuts.md", "file:///etc/hosts", "#sekcja", "mailto:a@example.com", "https:", "żółć.md"] {
            assert!(!is_web_url(url), "{url}");
        }
    }

    #[test]
    fn prawa_i_licencja_w_obu_jezykach() {
        use crate::i18n::{Lang, set_lang};
        assert_eq!(COPYRIGHT, "© 2026 Kamil Palkowski (SQ8KFH)");
        for (lang, license) in [
            (Lang::Pl, "Licencja GNU GPL w wersji 3, bez żadnej gwarancji"),
            (Lang::En, "GNU GPL version 3, with absolutely no warranty"),
        ] {
            set_lang(lang);
            assert_eq!(tr!("about-license"), license);
        }
    }

    /// Kliknięcie w środek wiersza adresu i licencji otwiera właściwy adres.
    #[tokio::test]
    async fn klikniecie_otwiera_adres() {
        use iced::advanced::{Shell, clipboard};
        use iced::{Event, Point};
        let renderer = Renderer::new(Font::DEFAULT, Pixels(16.0), Some("tiny-skia")).await.unwrap();
        let size = Size::new(500.0, 400.0);
        let viewport = Rectangle::with_size(size);
        let mut content = view();
        let mut tree = Tree::new(content.as_widget());
        let node = content.as_widget_mut().layout(&mut tree, &renderer, &layout::Limits::new(Size::ZERO, size));
        let layout = Layout::new(&node);
        let mut click = |at: Point| {
            let mut messages = Vec::new();
            let cursor = mouse::Cursor::Available(at);
            for event in [
                mouse::Event::CursorMoved { position: at },
                mouse::Event::ButtonPressed(mouse::Button::Left),
                mouse::Event::ButtonReleased(mouse::Button::Left),
            ] {
                let mut shell = Shell::new(&mut messages);
                content.as_widget_mut().update(
                    &mut tree, &Event::Mouse(event), layout, cursor, &renderer, &mut clipboard::Null, &mut shell, &viewport,
                );
            }
            messages.into_iter().map(|m| match m {
                Message::OpenUrl(url) => url,
                _ => panic!("nieoczekiwana wiadomość"),
            }).collect::<Vec<_>>()
        };
        let centers: Vec<_> = layout.children().skip(1).map(|l| l.bounds().center()).collect();
        let opened: Vec<_> = centers.into_iter().map(&mut click).collect();
        let license = "https://www.gnu.org/licenses/gpl-3.0.html";
        assert_eq!(opened, [vec![], vec![], vec![REPOSITORY], vec![], vec![license]]);
    }

    #[tokio::test]
    async fn artwork_follows_the_rendered_theme() {
        for lang in crate::i18n::Lang::ALL {
            crate::i18n::set_lang(lang);
            check_window(lang).await;
        }
    }

    async fn check_window(lang: crate::i18n::Lang) {
        let mut renderer = Renderer::new(Font::DEFAULT, Pixels(16.0), Some("tiny-skia"))
            .await
            .unwrap();
        let size = Size::new(500.0, 400.0);
        let viewport = Rectangle::with_size(size);
        let mut content = view();
        let mut tree = Tree::new(content.as_widget());
        let node = content.as_widget_mut().layout(
            &mut tree,
            &renderer,
            &layout::Limits::new(Size::ZERO, size),
        );
        let layout = Layout::new(&node);
        let canvas = layout.children().next().unwrap().bounds();
        let fit = ContentFit::Contain.fit(Size::new(1536.0, 1024.0), canvas.size());
        let x = canvas.x + (canvas.width - fit.width) / 2.0;
        let y = canvas.y + (canvas.height - fit.height) / 2.0;
        // Wzór zmniejszony do rozmiaru w oknie: pojedyncze piksele oryginału różnią się od
        // uśrednionego obrazu tym bardziej, im mniejsza grafika.
        let scaled = |bytes: &[u8]| {
            let original = image::load_from_memory(bytes).unwrap().to_luma8();
            image::imageops::resize(&original, fit.width as u32, fit.height as u32, image::imageops::FilterType::Triangle)
        };
        let light = scaled(include_bytes!("../../../assets/jasny.png"));
        let dark = scaled(include_bytes!("../../../assets/ciemny.png"));

        use crate::settings::ThemePref;
        use iced::theme::{Base, Mode};
        for (preference, system) in [
            (ThemePref::Light, Mode::Dark),
            (ThemePref::Dark, Mode::Light),
            (ThemePref::Light, Mode::Light),
            (ThemePref::System, Mode::Dark),
            (ThemePref::System, Mode::Light),
        ] {
            let theme = preference
                .theme()
                .unwrap_or_else(|| <Theme as Base>::default(system));
            let palette = theme.palette();
            renderer.reset(viewport);
            content.as_widget().draw(
                &tree,
                &mut renderer,
                &theme,
                &renderer::Style {
                    text_color: palette.text,
                },
                layout,
                mouse::Cursor::Unavailable,
                &viewport,
            );
            let pixels = renderer.screenshot(Size::new(500, 400), 1.0, palette.background);
            let actual = image::RgbaImage::from_raw(500, 400, pixels).unwrap();
            let original = if theme == Theme::Dark { &dark } else { &light };
            let top = actual.get_pixel((x + fit.width / 2.0) as u32, y.ceil() as u32);
            let background = actual.get_pixel(0, 0);
            assert!(
                (0..3).all(|c| top[c].abs_diff(background[c]) < 4),
                "{theme:?}"
            );
            let mut error = 0u32;
            let mut samples = 0u32;
            for dy in (2..fit.height as u32 - 2).step_by(5) {
                for dx in (2..fit.width as u32 - 2).step_by(5) {
                    let source = original.get_pixel(dx, dy)[0];
                    let screen = actual.get_pixel(x.round() as u32 + dx, y.round() as u32 + dy)[0];
                    error += u32::from(source.abs_diff(screen));
                    samples += 1;
                }
            }
            assert!(
                error / samples < 15,
                "{theme:?}: średni błąd {}",
                error / samples
            );
            let labels: Vec<_> = layout.children().skip(1).collect();
            assert_eq!(labels.len(), 5, "nazwa, wersja, adres, prawa autorskie i licencja");
            for label in &labels {
                let b = label.bounds();
                assert!(b.x >= 0.0 && b.x + b.width <= 500.0 && b.y + b.height <= 400.0, "{theme:?}: tekst poza oknem {b:?}");
                // Najwyższy jest wiersz nazwy (24 px); dwa wiersze najmniejszego tekstu są wyższe niż 24.
                let limit = if label.bounds() == labels[0].bounds() { 24.0 * 1.4 } else { 24.0 };
                assert!(b.height < limit, "{lang:?}, {theme:?}: tekst zawinięty {b:?}");
                assert!((b.y as u32..(b.y + b.height) as u32).any(|py| {
                    (b.x as u32..(b.x + b.width) as u32).any(|px| {
                        let (p, bg) = (actual.get_pixel(px, py), actual.get_pixel(0, 0));
                        (0..3).map(|c| p[c].abs_diff(bg[c])).max().unwrap() > 80
                    })
                }), "{theme:?}: nieczytelny tekst {b:?}");
            }
        }
    }
}
