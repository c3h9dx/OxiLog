//! Okna Pomoc i Lista zmian: dokumenty Markdown wbudowane w program (add-help-documents).

use iced::widget::{container, markdown, text};
use iced::{Fill, Theme};

use super::{El, Message, vscroll};
use crate::table::UI_FONT;

/// Rozmiar zwykłego tekstu dokumentu (D4).
const TEXT_SIZE: f32 = 14.0;
/// Rozmiar tekstu w blokach kodu; domyślny byłby za drobny.
const CODE_SIZE: f32 = 12.0;

// Rozebrane dokumenty żyją do końca programu, bo widok pożycza ich elementy (D3). Osobno
// w każdym wątku, bo elementy Markdown nie są `Sync`; okna rysuje jeden wątek.
thread_local! {
    static HELP: &'static [markdown::Item] = parse(include_str!("../../../docs/README.md"));
    static CHANGELOG: &'static [markdown::Item] = parse(include_str!("../../../CHANGELOG.md"));
}

fn parse(source: &str) -> &'static [markdown::Item] {
    Vec::leak(markdown::parse(source).collect())
}

pub(super) fn help() -> El<'static> {
    document(HELP.with(|d| *d))
}

pub(super) fn changelog() -> El<'static> {
    document(CHANGELOG.with(|d| *d))
}

struct Viewer;

impl<'a> markdown::Viewer<'a, Message> for Viewer {
    fn on_link_click(url: markdown::Uri) -> Message {
        Message::OpenUrl(url.into())
    }

    // Widżet daje wierszom kodu czcionkę zwykłego tekstu, a nie `code_block_font`.
    fn code_block(&self, settings: markdown::Settings, _: Option<&'a str>, _: &'a str, lines: &'a [markdown::Text]) -> El<'a> {
        let style = markdown::Style { font: settings.style.code_block_font, ..settings.style };
        markdown::code_block(markdown::Settings { style, ..settings }, lines, Self::on_link_click)
    }
}

pub(super) fn document(items: &[markdown::Item]) -> El<'_> {
    if items.is_empty() {
        return container(text(tr!("document-empty")).size(TEXT_SIZE)).padding(16).into();
    }
    // Kolor odnośnika i kodu jest wspólny dla obu wyglądów, a zwykły tekst bierze kolor
    // z motywu okna (D4).
    let style = markdown::Style { font: UI_FONT, ..markdown::Style::from(&Theme::Light) };
    let settings = markdown::Settings { code_size: CODE_SIZE.into(), ..markdown::Settings::with_text_size(TEXT_SIZE, style) };
    vscroll(container(markdown::view_with(items, settings, &Viewer)).padding(16).width(Fill)).height(Fill).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::{Layout, Renderer as _, Shell, clipboard, layout, renderer, renderer::Headless, widget::Tree};
    use iced::{Event, Pixels, Point, Rectangle, Renderer, Size, mouse};

    const SIZE: Size = Size::new(400.0, 640.0);
    const URL: &str = "https://lotw.arrl.org/";
    /// Odnośnik jest pierwszy, więc jego położenie nie zależy od łamania dalszego tekstu.
    const SAMPLE: &str = "[LoTW](https://lotw.arrl.org/)\n\n# Nagłówek\n\n- pierwszy\n- **żółć** i `kod`\n\n\
        | Klawisz | Działanie |\n|---|---|\n| F1 | makro |\n\n\
        Długi akapit, który nie mieści się w jednym wierszu wąskiego okna, więc musi się zawinąć do jego szerokości.\n";

    async fn renderer() -> Renderer {
        Renderer::new(UI_FONT, Pixels(16.0), Some("tiny-skia")).await.unwrap()
    }

    /// Dokument z nagłówkiem, listą, tabelą i pogrubieniem: rozebrany, a nie surowy tekst.
    #[test]
    fn dokument_jest_sformatowany() {
        use markdown::Item;
        let items = parse(SAMPLE);
        assert!(matches!(
            items,
            [Item::Paragraph(_), Item::Heading(..), Item::List { .. }, Item::Table { .. }, Item::Paragraph(_)]
        ));
        let Item::List { bullets, .. } = &items[2] else { unreachable!() };
        let markdown::Bullet::Point { items } = &bullets[1] else { panic!("zwykły punkt listy") };
        let Item::Paragraph(text) = &items[0] else { panic!("tekst punktu") };
        let style = markdown::Style { font: UI_FONT, ..markdown::Style::from(&Theme::Light) };
        let spans = text.spans(style);
        assert_eq!(spans[0].text, "żółć");
        assert_eq!(spans[0].font, Some(crate::table::bold()), "pogrubienie krojem interfejsu");
    }

    #[tokio::test]
    async fn uklad_odnosnik_i_oba_motywy() {
        let mut renderer = renderer().await;
        let viewport = Rectangle::with_size(SIZE);
        let mut content = document(parse(SAMPLE));
        let mut tree = Tree::new(content.as_widget());
        let node = content.as_widget_mut().layout(&mut tree, &renderer, &layout::Limits::new(Size::ZERO, SIZE));
        let layout = Layout::new(&node);

        // Bloki dokumentu: kontener z marginesem w obszarze przewijania.
        let mut blocks = layout;
        while blocks.children().count() == 1 {
            blocks = blocks.children().next().unwrap();
        }
        let bounds: Vec<Rectangle> = blocks.children().map(|b| b.bounds()).collect();
        assert_eq!(bounds.len(), 5);
        assert!(bounds.iter().all(|b| b.x >= 0.0 && b.x + b.width <= SIZE.width), "{bounds:?}");
        assert!(bounds[4].height > 2.0 * TEXT_SIZE, "długi akapit jest zawinięty: {bounds:?}");

        // Kliknięcie odnośnika.
        let at = Point::new(bounds[0].x + 8.0, bounds[0].center_y());
        let mut messages = Vec::new();
        for event in [
            mouse::Event::CursorMoved { position: at },
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
        ] {
            let mut shell = Shell::new(&mut messages);
            content.as_widget_mut().update(
                &mut tree, &Event::Mouse(event), layout, mouse::Cursor::Available(at), &renderer, &mut clipboard::Null, &mut shell, &viewport,
            );
        }
        assert!(matches!(messages.as_slice(), [Message::OpenUrl(url)] if url == URL));

        // Ten sam widok w obu motywach: tekst akapitu odcina się od tła.
        for theme in [Theme::Light, Theme::Dark] {
            let palette = theme.palette();
            renderer.reset(viewport);
            content.as_widget().draw(
                &tree, &mut renderer, &theme, &renderer::Style { text_color: palette.text }, layout, mouse::Cursor::Unavailable, &viewport,
            );
            let (w, h) = (SIZE.width as u32, SIZE.height as u32);
            let pixels = renderer.screenshot(Size::new(w, h), 1.0, palette.background);
            let screen = image::RgbaImage::from_raw(w, h, pixels).unwrap();
            let background = screen.get_pixel(0, 0);
            for b in [bounds[1], bounds[4]] {
                let contrast = (b.y as u32..(b.y + b.height) as u32)
                    .flat_map(|y| (b.x as u32..(b.x + b.width) as u32).map(move |x| (x, y)))
                    .map(|(x, y)| screen.get_pixel(x, y)[0].abs_diff(background[0]))
                    .max();
                assert!(contrast > Some(120), "{theme:?}: {contrast:?}");
            }
        }
    }

    /// Okno Pomoc ma rozdział o aktualizacji (add-self-update 3.5).
    #[test]
    fn pomoc_opisuje_aktualizacje() {
        let style = markdown::Style { font: UI_FONT, ..markdown::Style::from(&Theme::Light) };
        let titles: Vec<String> = HELP.with(|d| {
            let headings = d.iter().filter_map(|i| if let markdown::Item::Heading(_, text) = i { Some(text.spans(style)) } else { None });
            headings.map(|spans| spans.iter().map(|s| s.text.as_ref()).collect()).collect()
        });
        assert!(titles.iter().any(|t| t == "Aktualizacja programu"), "{titles:?}");
    }

    /// Pusty dokument pokazuje informację w języku programu.
    #[tokio::test]
    async fn pusty_dokument() {
        use crate::i18n::{Lang, set_lang};
        let renderer = renderer().await;
        for (lang, label) in [(Lang::En, "This document has no content yet."), (Lang::Pl, "Ten dokument nie ma jeszcze treści.")] {
            set_lang(lang);
            assert_eq!(tr!("document-empty"), label);
            let mut content = document(parse("\n"));
            let mut tree = Tree::new(content.as_widget());
            let node = content.as_widget_mut().layout(&mut tree, &renderer, &layout::Limits::new(Size::ZERO, SIZE));
            let text = node.children()[0].bounds();
            assert!(text.width > 100.0 && text.height > 0.0, "widoczny tekst: {text:?}");
        }
    }
}
