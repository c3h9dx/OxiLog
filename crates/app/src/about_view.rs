use std::sync::LazyLock;

use iced::widget::{canvas, column, image::Handle, rich_text, span, text};
use iced::{Alignment, ContentFit, Fill, Rectangle, Renderer, Size, Theme, mouse};

use super::{El, Message};

/// Adres projektu z metadanych Cargo (`repository` w manifeście workspace).
pub(crate) const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// Polecenie systemu otwierające adres w domyślnej przeglądarce.
pub(crate) fn browser_command(url: &str) -> std::process::Command {
    let (program, args): (&str, &[&str]) = if cfg!(target_os = "macos") {
        ("open", &[])
    } else if cfg!(windows) {
        ("rundll32", &["url.dll,FileProtocolHandler"])
    } else {
        ("xdg-open", &[])
    };
    let mut cmd = std::process::Command::new(program);
    cmd.args(args).arg(url);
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
        rich_text![span(REPOSITORY).link(REPOSITORY).underline(true)]
            .size(13)
            .style(|t: &Theme| iced::widget::text::Style { color: Some(t.extended_palette().primary.base.color) })
            .on_link_click(Message::OpenUrl),
    ]
    .align_x(Alignment::Center)
    .spacing(6)
    .padding(16)
    .width(Fill)
    .height(Fill)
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

    #[tokio::test]
    async fn artwork_follows_the_rendered_theme() {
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
            let original: &[u8] = match theme {
                Theme::Dark => include_bytes!("../../../assets/ciemny.png"),
                _ => include_bytes!("../../../assets/jasny.png"),
            };
            let original = image::load_from_memory(original).unwrap().to_luma8();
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
                    let source = original.get_pixel(
                        ((dx as f32 + 0.5) * original.width() as f32 / fit.width) as u32,
                        ((dy as f32 + 0.5) * original.height() as f32 / fit.height) as u32,
                    )[0];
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
            assert_eq!(labels.len(), 3, "nazwa, wersja i adres");
            for label in &labels {
                let b = label.bounds();
                assert!(b.x >= 0.0 && b.x + b.width <= 500.0 && b.y + b.height <= 400.0, "{theme:?}: tekst poza oknem {b:?}");
                assert!(b.height < 2.0 * 24.0 * 1.3, "{theme:?}: tekst zawinięty {b:?}");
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
