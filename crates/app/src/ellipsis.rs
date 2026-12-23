//! Tekst w jednej linii, skrócony znakiem „…” do szerokości, którą dostaje od rodzica
//! (truncate-cluster-columns D1, D2). iced 0.14 nie ma wielokropka w tekście.

use std::borrow::Cow;

use iced::advanced::text::{self, Paragraph as _, Wrapping};
use iced::advanced::widget::{self, Operation, Tree, tree};
use iced::advanced::{Layout, Widget, layout, mouse, renderer};
use iced::{Element, Font, Length, Pixels, Rectangle, Size, alignment};

const ELLIPSIS: char = '…';

/// `text`, gdy mieści się w `width`, a w przeciwnym razie jego najdłuższy początek, który mieści
/// się razem z „…”. Gdy nie mieści się nic więcej, samo „…”.
pub fn shorten(text: &str, width: f32, measure: impl Fn(&str) -> f32) -> Cow<'_, str> {
    if text.is_empty() || measure(text) <= width {
        return Cow::Borrowed(text);
    }
    let cut = |end: usize| format!("{}{ELLIPSIS}", text[..end].trim_end());
    // Możliwe końce początku, bez pustego i bez całego tekstu.
    let ends: Vec<usize> = text.char_indices().map(|(i, _)| i).skip(1).collect();
    let fitting = ends.partition_point(|&end| measure(&cut(end)) <= width);
    Cow::Owned(cut(if fitting == 0 { 0 } else { ends[fitting - 1] }))
}

/// Widżet tekstu; kolor bierze ze stylu rodzica, jak `text`.
pub struct Ellipsis {
    text: String,
    size: Pixels,
    font: Option<Font>,
}

impl Ellipsis {
    pub fn new(text: impl Into<String>, size: impl Into<Pixels>) -> Self {
        Self { text: text.into(), size: size.into(), font: None }
    }

    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }
}

/// Akapit i dane, dla których powstał: bez ich zmiany `layout` niczego nie mierzy.
struct State<P> {
    paragraph: P,
    shown: String,
    made_for: Option<(String, Font, Pixels, f32)>,
    #[cfg(test)]
    made: usize,
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for Ellipsis
where
    Renderer: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Renderer::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            paragraph: Renderer::Paragraph::default(),
            shown: String::new(),
            made_for: None,
            #[cfg(test)]
            made: 0,
        })
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();
        let font = self.font.unwrap_or_else(|| renderer.default_font());
        let bounds = limits.max();
        let width = bounds.width;
        let current = state.made_for.as_ref().is_some_and(|(t, f, s, w)| *t == self.text && *f == font && *s == self.size && *w == width);
        if !current {
            let paragraph = |content: &str| {
                Renderer::Paragraph::with_text(text::Text {
                    content,
                    bounds,
                    size: self.size,
                    line_height: text::LineHeight::default(),
                    font,
                    align_x: text::Alignment::Default,
                    align_y: alignment::Vertical::Top,
                    shaping: text::Shaping::default(),
                    wrapping: Wrapping::None,
                })
            };
            state.shown = shorten(&self.text, width, |t| paragraph(t).min_width()).into_owned();
            state.paragraph = paragraph(&state.shown);
            state.made_for = Some((self.text.clone(), font, self.size, width));
            #[cfg(test)]
            {
                state.made += 1;
            }
        }
        layout::Node::new(limits.resolve(Length::Shrink, Length::Shrink, state.paragraph.min_bounds()))
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State<Renderer::Paragraph>>();
        widget::text::draw(renderer, style, layout.bounds(), &state.paragraph, widget::text::Style::default(), viewport);
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, _renderer: &Renderer, operation: &mut dyn Operation) {
        operation.text(None, layout.bounds(), &tree.state.downcast_ref::<State<Renderer::Paragraph>>().shown);
    }
}

impl<'a, Message: 'a, Theme: 'a, Renderer: text::Renderer<Font = Font> + 'a> From<Ellipsis> for Element<'a, Message, Theme, Renderer> {
    fn from(widget: Ellipsis) -> Self {
        Element::new(widget)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::renderer::Headless;

    /// Każdy znak ma szerokość 1.
    fn cut(text: &str, width: f32) -> String {
        shorten(text, width, |t| t.chars().count() as f32).into_owned()
    }

    #[test]
    fn skracanie() {
        assert_eq!(cut("", 0.0), "");
        assert_eq!(cut("abc", 5.0), "abc");
        assert_eq!(cut("abcde", 5.0), "abcde", "równy szerokości");
        assert_eq!(cut("abcdef", 5.0), "abcd…");
        assert_eq!(cut("zażółć gęślą", 5.0), "zażó…");
        assert_eq!(cut("abc def", 5.0), "abc…", "bez spacji przed wielokropkiem");
        assert_eq!(cut("abcdef", 1.0), "…");
        assert_eq!(cut("abcdef", 0.5), "…", "szerokość mniejsza niż wielokropek");
        assert_eq!(cut("ż", 0.5), "…");
    }

    type P = <iced::Renderer as text::Renderer>::Paragraph;

    fn lay(tree: &mut Tree, renderer: &iced::Renderer, text: &str, width: f32) -> (String, Size, usize) {
        let mut view: Element<'_, (), iced::Theme, iced::Renderer> = Ellipsis::new(text, 13.0).font(crate::table::bold()).into();
        tree.diff(&view);
        let node = view.as_widget_mut().layout(tree, renderer, &layout::Limits::new(Size::ZERO, Size::new(width, 100.0)));
        let state = tree.state.downcast_ref::<State<P>>();
        (state.shown.clone(), node.size(), state.made)
    }

    #[tokio::test]
    async fn uklad_i_pamiec_pomiaru() {
        let renderer = <iced::Renderer as Headless>::new(Font::default(), 13.into(), Some("tiny-skia")).await.unwrap();
        let mut tree = Tree::empty();
        let long = "GB7DJK, SOTA, WSJT-X";
        let (full, wide, made) = lay(&mut tree, &renderer, long, 1000.0);
        assert_eq!((full.as_str(), made), (long, 1));

        let (short, size, made) = lay(&mut tree, &renderer, long, 70.0);
        assert!(short.ends_with('…') && short.len() > '…'.len_utf8(), "{short}");
        assert!(size.width <= 70.0, "{size:?}");
        assert_eq!(size.height, wide.height, "jedna linia");
        assert_eq!(made, 2);
        assert_eq!(lay(&mut tree, &renderer, long, 70.0), (short, size, 2), "bez ponownego pomiaru");

        let (other, _, made) = lay(&mut tree, &renderer, "SOTA", 70.0);
        assert_eq!((other.as_str(), made), ("SOTA", 3), "nowa treść przy tej samej szerokości");

        assert_eq!(lay(&mut tree, &renderer, long, wide.width).0, long, "tekst o szerokości równej kolumnie");
        assert_eq!(lay(&mut tree, &renderer, long, 1000.0).0, long, "po poszerzeniu");
    }
}
