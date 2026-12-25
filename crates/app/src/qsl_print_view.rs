//! Widok okna „Drukuj karty QSL” (add-qsl-label-printing D1). Podmoduł `ui`.

use iced::widget::{Space, button, canvas, checkbox, column, container, mouse_area, pick_list, row, rule, scrollable, text, toggler};
use iced::{Alignment, Color, Event, Fill, Point, Rectangle, Renderer, Size, Theme, mouse};

use super::{El, SIZE, btn, card_via_label, error, input, label, pick, strong, warn, weak};
use crate::app::{App, Message};
use crate::ellipsis::Ellipsis;
use crate::qsl_labels::{Group, LabelFormat, PAGE, Sheet, labels, mm};
use crate::qsl_pdf::{Drawing, layout};
use crate::qsl_print::{Action, Field, Printer, ViaFilter, without_code};
use crate::style::{self, rounded};
use oxilog_core::model::CardVia;

const RIGHT_W: f32 = 430.0;
/// Podgląd ma stałą wysokość, więc pola pod nim nie przeskakują.
const PREVIEW_H: f32 = 150.0;
const PREVIEW_NAV_W: f32 = 110.0;
const CHECK_W: f32 = 24.0;
const CALL_W: f32 = 130.0;
const QSOS_W: f32 = 44.0;
const VIA_W: f32 = 110.0;
const MANAGER_W: f32 = 100.0;

fn send(action: Action) -> Message {
    Message::QslPrint(action)
}

fn cell(s: &str, w: f32) -> El<'static> {
    container(Ellipsis::new(s, SIZE)).width(w).into()
}

fn number_field<'a>(app: &App, field: Field) -> El<'a> {
    let value = app.qsl.text(field, &app.settings.labels);
    let field_style = if app.qsl.is_rejected(field) { style::field_error } else { style::field };
    let input = input("", &value, 64.0, move |s| send(Action::Field(field, s))).style(field_style);
    row![container(label(field.label())).width(Fill), input].spacing(4).align_y(Alignment::Center).width(Fill).into()
}

fn number_fields<'a>(app: &App, fields: &[Field]) -> El<'a> {
    column(fields.chunks(2).map(|pair| row(pair.iter().map(|f| number_field(app, *f))).spacing(12).into())).spacing(4).into()
}

impl App {
    pub(super) fn qsl_print_window(&self) -> El<'_> {
        let groups = self.core.log.as_ref().and_then(|l| l.cards.as_deref());
        let body = row![self.cards_list(groups).width(Fill), self.sheet_column().width(RIGHT_W)].spacing(12).height(Fill);
        let mut col = column![body].spacing(8);
        if let Some(e) = &self.qsl.error {
            col = col.push(error(e.clone()));
        }
        if let Some(job) = &self.qsl.ask {
            let on = |a: Action| (!self.qsl.busy()).then(|| send(a));
            let keep = button(text(tr!("qsl-print-keep")).size(SIZE)).padding([4, 10]).on_press_maybe(on(Action::Keep)).style(rounded(button::secondary));
            let question = row![
                container(strong(tr!("qsl-print-ask", count = job.ids.len()))).width(Fill),
                btn(tr!("qsl-print-mark"), on(Action::Mark).filter(|_| !self.offline())),
                keep
            ];
            col = col.push(container(question.spacing(8).align_y(Alignment::Center)).padding(8).style(container::bordered_box));
        }
        col.into()
    }

    fn cards_list<'a>(&'a self, groups: Option<&'a [Group]>) -> iced::widget::Column<'a, Message> {
        let vias = [ViaFilter::All].into_iter().chain(CardVia::ALL.map(Some).into_iter().chain([None]).map(ViaFilter::Only));
        let via_label = |v: ViaFilter| match v {
            ViaFilter::All => tr!("qsl-print-via-all"),
            ViaFilter::Only(via) => card_via_label(via),
        };
        let options: Vec<_> = vias.map(|v| pick(via_label(v), v)).collect();
        let selected = pick(via_label(self.qsl.via), self.qsl.via);
        let filter = pick_list(options, Some(selected), |p| send(Action::Via(p.value))).text_size(SIZE).padding(4).style(style::pick);
        let code = toggler(self.settings.labels.qr).label(tr!("qsl-print-qr")).on_toggle(|on| send(Action::Code(on))).size(16).text_size(SIZE);
        let top = row![label(tr!("qsl-print-via")), filter, Space::new().width(12), code].spacing(4).align_y(Alignment::Center);
        let col = column![top].spacing(6);

        let shown: Vec<&Group> = groups.unwrap_or_default().iter().filter(|g| self.qsl.shows(g)).collect();
        if shown.is_empty() {
            let note = match groups {
                None => String::new(),
                Some([]) => tr!("qsl-print-empty"),
                Some(_) => tr!("qsl-print-none"),
            };
            return col.push(container(text(note).size(SIZE)).width(Fill).height(Fill));
        }
        let head = |s: String, w: f32| container(strong(s)).width(w);
        let header = row![
            Space::new().width(CHECK_W),
            head(tr!("qsl-print-col-call"), CALL_W),
            head(tr!("qsl-print-col-qsos"), QSOS_W),
            head(tr!("qsl-print-via"), VIA_W),
            head(tr!("qsl-print-col-manager"), MANAGER_W),
            strong(tr!("qsl-print-col-station")),
        ]
        .spacing(6);
        let selected = self.selected_card().map(|g| &g.key);
        let rows = shown.into_iter().map(|g| {
            let key = &g.key;
            let marked = selected == Some(key);
            let toggle = checkbox(self.qsl.is_on(g)).on_toggle(|on| send(Action::Group(key.clone(), on))).style(style::check).size(14);
            let line = row![
                container(toggle).width(CHECK_W),
                cell(&key.call, CALL_W),
                cell(&g.contacts.len().to_string(), QSOS_W),
                cell(&card_via_label(key.via()), VIA_W),
                cell(&key.manager, MANAGER_W),
                container(Ellipsis::new(format!("{} {}", key.station, key.grid), SIZE)).width(Fill),
            ]
            .spacing(6)
            .align_y(Alignment::Center);
            let line = container(line).padding([2, 0]).style(move |t: &Theme| {
                let pair = t.extended_palette().primary.weak;
                if marked { container::Style::default().background(pair.color).color(pair.text) } else { container::Style::default() }
            });
            mouse_area(line).on_press(send(Action::Select(key.clone(), 0))).interaction(mouse::Interaction::Pointer).into()
        });
        let list = scrollable(column(rows).padding(iced::Padding::ZERO.right(12))).width(Fill).height(Fill);
        col.push(header).push(rule::horizontal(1)).push(list)
    }

    fn label_preview(&self) -> El<'_> {
        let Some((shown, at, count)) = self.preview() else { return Space::new().height(PREVIEW_H).into() };
        let sheet = self.settings.labels.sheet();
        let size = Size::new(mm(sheet.width), mm(sheet.height));
        let picture = canvas(LabelView { size, drawing: layout(&shown, size.width, size.height) }).width(Fill).height(Fill);
        let mut content = row![picture].spacing(8).align_y(Alignment::Center).height(PREVIEW_H);
        if count > 1 {
            let go = |name: String, to: Option<usize>| {
                let to = to.filter(|n| *n < count).map(|n| send(Action::Select(shown.key.clone(), n)));
                button(text(name).size(SIZE)).padding([4, 10]).on_press_maybe(to).style(rounded(button::secondary))
            };
            let number = label(tr!("qsl-print-label-of", number = at + 1, count = count));
            content = content.push(column![number, go(tr!("qsl-print-previous"), at.checked_sub(1)), go(tr!("qsl-print-next"), Some(at + 1))].spacing(6).width(PREVIEW_NAV_W));
        }
        content.into()
    }

    fn sheet_column(&self) -> iced::widget::Column<'_, Message> {
        let s = &self.settings.labels;
        let name = |f: LabelFormat| match f {
            LabelFormat::AveryL7160 => "Avery L7160".to_owned(),
            LabelFormat::Custom => tr!("qsl-print-format-custom"),
        };
        let formats = [LabelFormat::AveryL7160, LabelFormat::Custom].map(|f| pick(name(f), f));
        let format = pick_list(formats, Some(pick(name(s.format), s.format)), |p| send(Action::Format(p.value))).text_size(SIZE).padding(4).style(style::pick);
        let mut col = column![self.label_preview(), row![label(tr!("qsl-print-format")), format].spacing(4).align_y(Alignment::Center)].spacing(6);
        if s.format == LabelFormat::Custom {
            col = col.push(number_fields(self, &Field::SHEET));
        }
        col = col.push(number_fields(self, &Field::OFFSET));

        let problem = self.qsl.problem(s);
        let ready = problem.is_none() && !self.qsl.busy();
        let mut can_print = false;
        if let Some(problem) = problem {
            col = col.push(container(error(problem)).width(Fill).height(Fill));
        } else {
            let (sheet, start) = (s.sheet(), self.qsl.start(s));
            let chosen = self.chosen_cards();
            let labels = labels(chosen.iter().copied(), s);
            can_print = !labels.is_empty();
            let calls = labels.iter().take(sheet.count() - start).map(|l| l.key.call.clone()).collect();
            let counts = tr!(
                "qsl-print-counts",
                qsos = chosen.iter().map(|g| g.contacts.len()).sum::<usize>(),
                labels = labels.len(),
                pages = sheet.pages(start, labels.len())
            );
            col = col
                .push(weak(tr!("qsl-print-start")))
                .push(canvas(SheetView { sheet, start, calls }).width(Fill).height(Fill))
                .push(label(counts));
            let missing = without_code(&labels);
            if missing > 0 {
                col = col.push(warn(tr!("qsl-print-no-code", labels = missing)));
            }
        }
        if matches!(self.qsl.printer, Printer::Viewer(_)) {
            col = col.push(label(tr!("qsl-print-reminder")));
        }
        let test = button(text(tr!("qsl-print-test")).size(SIZE)).padding([4, 10]).style(rounded(button::secondary));
        col.push(
            row![
                btn(tr!("qsl-print-print"), (ready && can_print).then(|| send(Action::Print))),
                test.on_press_maybe(ready.then(|| send(Action::TestPage)))
            ]
            .spacing(8),
        )
    }
}

/// Podgląd naklejki: ten sam układ co w PDF, na białym tle także w ciemnym motywie.
struct LabelView {
    /// Wymiary naklejki w punktach.
    size: Size,
    drawing: Drawing,
}

impl<M> canvas::Program<M> for LabelView {
    type State = ();

    fn draw(&self, (): &(), renderer: &Renderer, theme: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        // Po 1 punkcie z każdej strony na krawędź.
        let scale = ((bounds.width - 2.0) / self.size.width).min((bounds.height - 2.0) / self.size.height).max(0.0);
        let origin = Point::new((bounds.width - self.size.width * scale) / 2.0, (bounds.height - self.size.height * scale) / 2.0);
        let at = |x: f32, y: f32| Point::new(origin.x + x * scale, origin.y + y * scale);
        let paper = canvas::Path::rectangle(origin, Size::new(self.size.width * scale, self.size.height * scale));
        frame.fill(&paper, Color::WHITE);
        frame.stroke(&paper, canvas::Stroke::default().with_color(theme.extended_palette().background.strong.color).with_width(1.0));
        let code = canvas::Path::new(|p| {
            for [x, y, w, h] in &self.drawing.code {
                p.rectangle(at(*x, *y), Size::new(w * scale, h * scale));
            }
        });
        frame.fill(&code, Color::BLACK);
        for i in self.drawing.texts.iter().filter(|i| !i.text.is_empty()) {
            // Wysokość linii taka jak w czcionce, więc linia bazowa jest dokładnie tam, gdzie w PDF.
            let (up, line) = i.face.line();
            frame.fill_text(canvas::Text {
                content: i.text.clone(),
                position: at(i.x, i.baseline - up * i.size),
                color: Color::BLACK,
                size: (i.size * scale).into(),
                line_height: text::LineHeight::Relative(line),
                font: i.face.ui,
                ..Default::default()
            });
        }
        vec![frame.into_geometry()]
    }
}

/// Rysunek pierwszego arkusza: zajęte miejsca, naklejki ze znakami i wolne miejsca.
struct SheetView {
    sheet: Sheet,
    start: usize,
    /// Znaki na naklejkach pierwszego arkusza.
    calls: Vec<String>,
}

impl SheetView {
    /// Położenie strony i punkty na milimetr.
    fn page(&self, size: Size) -> (Point, f32) {
        // Po 1 punkcie z każdej strony na krawędź kartki.
        let scale = ((size.width - 2.0) / PAGE.0).min((size.height - 2.0) / PAGE.1).max(0.0);
        (Point::new((size.width - PAGE.0 * scale) / 2.0, 1.0), scale)
    }

    fn cell(&self, n: usize, size: Size) -> Rectangle {
        let (origin, scale) = self.page(size);
        let (x, y) = self.sheet.at(n);
        Rectangle::new(
            Point::new(origin.x + x * scale, origin.y + y * scale),
            Size::new(self.sheet.width * scale, self.sheet.height * scale),
        )
    }
}

impl canvas::Program<Message> for SheetView {
    type State = ();

    fn update(&self, (): &mut (), event: &Event, bounds: Rectangle, cursor: mouse::Cursor) -> Option<canvas::Action<Message>> {
        let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event else { return None };
        let at = cursor.position_in(bounds)?;
        let n = (0..self.sheet.count()).find(|n| self.cell(*n, bounds.size()).contains(at))?;
        Some(canvas::Action::publish(send(Action::Start(n))).and_capture())
    }

    fn draw(&self, (): &(), renderer: &Renderer, theme: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<canvas::Geometry> {
        let palette = theme.extended_palette();
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let (origin, scale) = self.page(bounds.size());
        // Papier jest biały także w ciemnym motywie.
        let paper = canvas::Path::rectangle(origin, Size::new(PAGE.0 * scale, PAGE.1 * scale));
        frame.fill(&paper, Color::WHITE);
        frame.stroke(&paper, canvas::Stroke::default().with_color(palette.background.strong.color).with_width(1.0));
        for n in 0..self.sheet.count() {
            let cell = self.cell(n, bounds.size());
            let path = canvas::Path::rectangle(cell.position(), cell.size());
            let call = n.checked_sub(self.start).and_then(|i| self.calls.get(i));
            if n < self.start {
                frame.fill(&path, Color::from_rgb8(205, 205, 205));
            } else if call.is_some() {
                frame.fill(&path, Color::from_rgb8(214, 230, 250));
            }
            frame.stroke(&path, canvas::Stroke::default().with_color(Color::from_rgb8(130, 130, 130)).with_width(0.5));
            if let Some(call) = call {
                let size = (cell.width / (call.chars().count().max(6) as f32 * 0.68)).min(cell.height * 0.6).min(12.0);
                frame.fill_text(canvas::Text {
                    content: call.clone(),
                    position: cell.center(),
                    color: Color::BLACK,
                    size: size.into(),
                    align_x: iced::advanced::text::Alignment::Center,
                    align_y: iced::alignment::Vertical::Center,
                    ..Default::default()
                });
            }
        }
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(&self, (): &(), bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Interaction {
        let over = cursor.position_in(bounds).is_some_and(|at| (0..self.sheet.count()).any(|n| self.cell(n, bounds.size()).contains(at)));
        if over { mouse::Interaction::Pointer } else { mouse::Interaction::default() }
    }
}
