//! Zmiana szerokości kolumn tabeli QSO (resize-qso-table-columns D3, D4): przeciąganie prawej
//! krawędzi kolumny w nagłówku.

use iced::advanced::mouse::{Click, click};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse};

use crate::app::Message;
use crate::listview::{Column, QsoTable};
use crate::settings::{COLUMN_MAX, COLUMN_MIN};

/// Strefa chwytu po każdej stronie krawędzi; tekst nagłówka zaczyna się za nią.
const GRAB: f32 = 4.0;
/// Ruch, od którego naciśnięcie krawędzi staje się przeciąganiem.
const THRESHOLD: f32 = 3.0;

/// Trwające przeciąganie krawędzi, niezapisywane w ustawieniach.
#[derive(Debug, Clone, PartialEq)]
pub struct ColumnDrag {
    pub table: QsoTable,
    pub column: Column,
    pub width: f32,
    /// Szerokości kolumn na lewo z chwili chwycenia.
    left: Vec<(Column, f32)>,
    /// Najmniejsza szerokość tabeli w trakcie przeciągania. Bez niej zwężanie kolumny
    /// w tabeli przewiniętej do końca przesuwałoby ją pod kursorem.
    pub content: f32,
    pub contest: bool,
}

impl ColumnDrag {
    /// Szerokość kolumny ustalona na czas przeciągania.
    pub fn fixed(&self, column: Column) -> Option<f32> {
        if column == self.column {
            return Some(self.width);
        }
        self.left.iter().find(|(c, _)| *c == column).map(|(_, w)| *w)
    }
}

/// Wiersz nagłówka z uchwytami na prawych krawędziach kolumn.
pub struct ResizeHandles<'a, Theme, Renderer> {
    pub header: Element<'a, Message, Theme, Renderer>,
    pub table: QsoTable,
    /// Widoczne kolumny z narysowanymi szerokościami.
    pub columns: Vec<(Column, f32)>,
    /// Szerokość całej tabeli, gdy przewija się w poziomie; inaczej zero.
    pub content: f32,
    pub contest: bool,
    /// Czy program ma stan przeciągania tej tabeli.
    pub dragging: bool,
}

#[derive(Default)]
struct State {
    grab: Option<Grab>,
    /// Ostatnie kliknięcie krawędzi, do rozpoznania dwukliku.
    click: Option<(Column, Click)>,
}

struct Grab {
    drag: ColumnDrag,
    /// Położenie kursora w oknie (x) i szerokość kolumny z chwili chwycenia.
    from: f32,
    width: f32,
    moved: bool,
}

impl<Theme, Renderer> ResizeHandles<'_, Theme, Renderer> {
    /// Numer kolumny, której krawędź jest pod kursorem.
    fn edge(&self, bounds: Rectangle, cursor: mouse::Cursor) -> Option<usize> {
        let at = cursor.position().filter(|p| p.y >= bounds.y && p.y < bounds.y + bounds.height)?;
        let mut edge = bounds.x;
        self.columns.iter().position(|(_, width)| {
            edge += width;
            (at.x - edge).abs() <= GRAB
        })
    }
}

impl<Theme, Renderer: renderer::Renderer> Widget<Message, Theme, Renderer> for ResizeHandles<'_, Theme, Renderer> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.header)]
    }

    fn diff(&self, tree: &mut Tree) {
        // Program przerwał przeciąganie (D5): dalszy ruch nie może go wznowić.
        let state = tree.state.downcast_mut::<State>();
        if !self.dragging && state.grab.as_ref().is_some_and(|g| g.moved) {
            state.grab = None;
        }
        tree.diff_children(std::slice::from_ref(&self.header));
    }

    fn size(&self) -> Size<Length> {
        self.header.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let node = self.header.as_widget_mut().layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(node.size(), vec![node])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.header.as_widget_mut().operate(&mut tree.children[0], layout.children().next().unwrap(), renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                state.grab = None;
                if let (Some(i), Some(at)) = (self.edge(layout.bounds(), cursor), cursor.position()) {
                    let (column, width) = self.columns[i];
                    let previous = state.click.take().filter(|(c, _)| *c == column).map(|(_, click)| click);
                    let click = Click::new(at, mouse::Button::Left, previous);
                    if click.kind() == click::Kind::Double {
                        shell.publish(Message::ColumnAutoWidth(self.table, column));
                    } else {
                        // `cursor` jest przesunięty o przewinięcie tabeli, a zdarzenia ruchu
                        // mają położenie w oknie.
                        let scrolled = viewport.x - layout.bounds().x;
                        let drag = ColumnDrag {
                            table: self.table,
                            column,
                            width,
                            left: self.columns[..i].to_vec(),
                            content: self.content,
                            contest: self.contest,
                        };
                        state.grab = Some(Grab { drag, from: at.x - scrolled, width, moved: false });
                    }
                    state.click = Some((column, click));
                    shell.capture_event();
                    return;
                }
                state.click = None;
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if let Some(grab) = &mut state.grab {
                    let by = position.x - grab.from;
                    if grab.moved || by.abs() >= THRESHOLD {
                        grab.moved = true;
                        state.click = None;
                        let mut drag = grab.drag.clone();
                        drag.width = (grab.width + by).round().clamp(COLUMN_MIN, COLUMN_MAX);
                        shell.publish(Message::ColumnDrag(drag));
                    }
                    shell.capture_event();
                    return;
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if let Some(grab) = state.grab.take() {
                    if grab.moved {
                        shell.publish(Message::ColumnDragEnd);
                    }
                    shell.capture_event();
                    return;
                }
            }
            _ => {}
        }
        let child = layout.children().next().unwrap();
        self.header.as_widget_mut().update(&mut tree.children[0], event, child, cursor, renderer, clipboard, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if tree.state.downcast_ref::<State>().grab.is_some() || self.edge(layout.bounds(), cursor).is_some() {
            return mouse::Interaction::ResizingColumn;
        }
        self.header.as_widget().mouse_interaction(&tree.children[0], layout.children().next().unwrap(), cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.header.as_widget().draw(&tree.children[0], renderer, theme, style, layout.children().next().unwrap(), cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.header.as_widget_mut().overlay(&mut tree.children[0], layout.children().next().unwrap(), renderer, viewport, translation)
    }
}

impl<'a, Theme: 'a, Renderer: renderer::Renderer + 'a> From<ResizeHandles<'a, Theme, Renderer>> for Element<'a, Message, Theme, Renderer> {
    fn from(handles: ResizeHandles<'a, Theme, Renderer>) -> Self {
        Element::new(handles)
    }
}
