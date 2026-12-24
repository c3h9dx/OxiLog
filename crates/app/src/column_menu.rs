//! Wybór kolumn tabeli QSO (add-qso-table-columns D4): prawy przycisk na nagłówku i menu
//! z polami wyboru, rysowane nad zawartością całego okna systemowego.

use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::widget::{Space, button, checkbox, column, container, mouse_area, opaque, pin, responsive, rule, stack, text};
use iced::{Element, Event, Fill, Length, Point, Rectangle, Size, Vector, mouse, window};

use crate::app::{App, Message};
use crate::listview::{Column, ColumnGroup, QsoTable};
use crate::settings::WindowKind;
use crate::style;
use crate::table::{bold, column_label};

/// Otwarte menu: tabela i położenie kursora w oknie systemowym.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColumnMenu {
    pub table: QsoTable,
    pub at: Point,
}

impl QsoTable {
    pub fn window(self) -> WindowKind {
        match self {
            QsoTable::Log => WindowKind::Log,
            QsoTable::Last => WindowKind::LastQso,
            QsoTable::Award => WindowKind::AwardContacts,
        }
    }
}

const MENU_W: f32 = 290.0;
const ROW_H: f32 = 24.0;
const GROUP_H: f32 = 28.0;
const RULE_H: f32 = 9.0;
const PAD: f32 = 4.0;
const GROUPS: usize = 5;
/// Wysokość całego menu bez przewijania: grupy, kolumny, linia i „Przywróć domyślne”.
const MENU_H: f32 = GROUPS as f32 * GROUP_H + (Column::ALL.len() + 1) as f32 * ROW_H + RULE_H + 2.0 * PAD;

/// Menu przy kursorze, przesunięte tak, żeby mieściło się w oknie; w za niskim oknie ma jego
/// wysokość, a pozycje się przewijają.
fn menu_place(at: Point, bounds: Size) -> Rectangle {
    let size = Size::new(MENU_W.min(bounds.width), MENU_H.min(bounds.height));
    let place = Point::new(at.x.min(bounds.width - size.width).max(0.0), at.y.min(bounds.height - size.height).max(0.0));
    Rectangle::new(place, size)
}

fn group_label(group: ColumnGroup) -> String {
    match group {
        ColumnGroup::Qso => tr!("col-group-qso"),
        ColumnGroup::Contact => tr!("col-group-contact"),
        ColumnGroup::Confirmations => tr!("col-group-confirmations"),
        ColumnGroup::Station => tr!("col-group-station"),
        ColumnGroup::Exchange => tr!("col-group-exchange"),
    }
}

impl App {
    /// Okno systemowe z tabelą: własne albo główne z ramkami.
    pub(crate) fn table_window(&self, table: QsoTable) -> window::Id {
        self.os_window(table.window()).unwrap_or(self.main_id)
    }

    /// Zawartość okna `id` z menu kolumn nad nią. Stos jest także przy zamkniętym menu, żeby
    /// otwarcie nie kasowało fokusu i przewinięcia pod spodem.
    pub(crate) fn with_column_menu<'a>(&'a self, id: window::Id, base: Element<'a, Message>) -> Element<'a, Message> {
        let Some(menu) = self.column_menu.filter(|m| self.table_window(m.table) == id) else {
            return stack![base, Space::new()].into();
        };
        let close = Message::ColumnMenu(None);
        let catcher = mouse_area(Space::new().width(Fill).height(Fill)).on_press(close.clone()).on_right_press(close);
        let layer = responsive(move |size| {
            let place = menu_place(menu.at, size);
            let list = container(crate::ui::vscroll(self.column_list(menu.table)).height(Fill))
                .width(place.width)
                .height(place.height)
                .padding(PAD)
                .style(style::menu);
            pin(opaque(list)).x(place.x).y(place.y).into()
        });
        stack![base, opaque(catcher), layer].into()
    }

    fn column_list(&self, table: QsoTable) -> Element<'_, Message> {
        let contest = table != QsoTable::Award && self.core.log.as_ref().is_some_and(|log| log.contest_profile.is_some());
        let mut list = column![];
        let mut group = None;
        for item in Column::ALL {
            if group.replace(item.group()) != Some(item.group()) {
                let name = text(group_label(item.group())).size(12).font(bold());
                list = list.push(container(name).height(GROUP_H).padding([8, 6]));
            }
            // W trybie Contest numery i wymiana są zawsze widoczne.
            let forced = contest && item.group() == ColumnGroup::Exchange;
            let enabled = !forced && !self.settings.is_only_column(table, item);
            let check = checkbox(forced || self.settings.column_selected(table, item))
                .label(column_label(item))
                .on_toggle_maybe(enabled.then_some(move |on| Message::ColumnShow(table, item, on)))
                .style(style::check)
                .size(14)
                .text_size(13)
                .text_wrapping(text::Wrapping::None)
                .width(Fill);
            list = list.push(container(check).height(ROW_H).padding([3, 6]).clip(true));
        }
        let reset = button(text(tr!("col-reset")).size(13))
            .width(Fill)
            .height(ROW_H)
            .padding([3, 6])
            .style(button::text)
            .on_press_maybe((!self.settings.has_default_columns(table)).then_some(Message::ColumnsReset(table)));
        list.push(container(rule::horizontal(1)).height(RULE_H).padding([4, 0])).push(reset).into()
    }

    /// Przywraca domyślne sortowanie, gdy kolumna sortowania jest ukryta: bieżące według kolumn
    /// widocznych, a czekające na wyjście z trybu Contest według zapisanego wyboru (D7).
    pub(crate) fn reset_hidden_sort(&mut self) {
        let Some(log) = &mut self.core.log else { return };
        let visible = self.settings.visible_columns(QsoTable::Log, log.contest_profile.is_some());
        if !visible.contains(&log.sort.column) {
            log.sort = Default::default();
            log.rows_changed();
        }
        if log.previous_sort.is_some_and(|sort| !self.settings.column_selected(QsoTable::Log, sort.column)) {
            log.previous_sort = Some(Default::default());
        }
        if !self.settings.column_selected(QsoTable::Award, log.award.sort.column) {
            log.award.sort = Default::default();
            log.rows_changed();
        }
    }
}

/// Miejsce naciśnięcia prawego przycisku.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RightClick {
    /// Względem widżetu.
    pub at: Point,
    /// W oknie systemowym.
    pub in_window: Point,
    /// Względem widocznej części przewijanego obszaru, w którym jest widżet.
    pub in_view: Point,
}

/// Część treści, w której działa prawy przycisk; wysokość to górny pas z nagłówkiem tabeli.
enum Part {
    All,
    Header(f32),
    Below(f32),
}

/// Treść z menu podręcznym: prawy przycisk nad nią, nad samym nagłówkiem tabeli albo pod nim wysyła komunikat z położeniem kursora, którego nie podaje `mouse_area`.
pub struct RightClickArea<'a, Theme, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    part: Part,
    on_press: Box<dyn Fn(RightClick) -> Message + 'a>,
}

impl<'a, Theme, Renderer> RightClickArea<'a, Theme, Renderer> {
    pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>, on_press: impl Fn(RightClick) -> Message + 'a) -> Self {
        Self { content: content.into(), part: Part::All, on_press: Box::new(on_press) }
    }

    /// Tylko górny pas tej wysokości.
    pub fn header(mut self, height: f32) -> Self {
        self.part = Part::Header(height);
        self
    }

    /// Wszystko oprócz górnego pasa tej wysokości.
    pub fn below(mut self, height: f32) -> Self {
        self.part = Part::Below(height);
        self
    }
}

impl<Theme, Renderer: renderer::Renderer> Widget<Message, Theme, Renderer> for RightClickArea<'_, Theme, Renderer> {
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.content.as_widget_mut().operate(tree, layout, renderer, operation);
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
        let bounds = layout.bounds();
        let area = match self.part {
            Part::All => bounds,
            Part::Header(height) => Rectangle { height, ..bounds },
            Part::Below(height) => Rectangle { y: bounds.y + height, height: (bounds.height - height).max(0.0), ..bounds },
        };
        if matches!(event, Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)))
            && let Some(in_window) = cursor.position().filter(|_| cursor.is_over(area))
        {
            // Przewijany obszar podaje kursor i widoczną część w położeniach swojej treści.
            let in_view = Point::new(in_window.x - viewport.x, in_window.y - viewport.y);
            shell.publish((self.on_press)(RightClick { at: Point::new(in_window.x - bounds.x, in_window.y - bounds.y), in_window, in_view }));
            shell.capture_event();
            return;
        }
        self.content.as_widget_mut().update(tree, event, layout, cursor, renderer, clipboard, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        self.content.as_widget().draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(tree, layout, renderer, viewport, translation)
    }
}

impl<'a, Theme: 'a, Renderer: renderer::Renderer + 'a> From<RightClickArea<'a, Theme, Renderer>> for Element<'a, Message, Theme, Renderer> {
    fn from(area: RightClickArea<'a, Theme, Renderer>) -> Self {
        Element::new(area)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Położenie menu przy krawędziach i w oknie niższym od menu.
    #[test]
    fn polozenie_menu() {
        let tall = Size::new(1000.0, MENU_H + 200.0);
        assert_eq!(menu_place(Point::new(30.0, 40.0), tall), Rectangle::new(Point::new(30.0, 40.0), Size::new(MENU_W, MENU_H)));
        let corner = menu_place(Point::new(990.0, tall.height - 5.0), tall);
        assert_eq!((corner.x + corner.width, corner.y + corner.height), (tall.width, tall.height));
        let low = menu_place(Point::new(100.0, 250.0), Size::new(200.0, 300.0));
        assert_eq!(low, Rectangle::with_size(Size::new(200.0, 300.0)));
    }

    #[test]
    fn liczba_grup() {
        let mut groups: Vec<_> = Column::ALL.iter().map(|c| c.group()).collect();
        groups.dedup();
        assert_eq!(groups.len(), GROUPS);
    }
}
