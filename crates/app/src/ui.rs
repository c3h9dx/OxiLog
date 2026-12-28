//! Widoki iced: okno główne z ramkami (D2), okna dialogowe (D3), okna systemowe i zawartość okien.

use std::fmt;

use iced::widget::{
    Space, button, center, checkbox, column, combo_box, container, keyed_column, mouse_area, opaque, pane_grid, pick_list, pin, progress_bar, radio,
    row, rule, scrollable, sensor, stack, text, text_editor, text_input, tooltip,
};
use iced::{Alignment, Color, Element, Fill, Length, Theme, window};

use oxilog_core::{Backend, QsoProfile};
use oxilog_core::spot::SpotError;
use oxilog_core::station_fields::{STATION_FIELDS, StationField};
use uuid::Uuid;

use crate::app::main_dialogs::{DIALOG_ID, MainDialog};
use crate::app::spot_app::{SPOT_COMMENT_ID, SpotDialog, SpotField};
use crate::app::{App, CALL_ID, EditField, EntryField, FRAME_MIN, FRAME_SPACING, FRAMES_PAD, Message, OPERATOR_ID, RECEIVED_RST_ID};
use crate::ellipsis::Ellipsis;
use crate::fields::format_value;
use crate::i18n::{Lang, backend_label, field_label};
use crate::settings::{WindowKind, WindowMode};
use crate::state::{ContestField, RefKind, SettingsTab};
use crate::listview::QsoTable;
use crate::table::{OVERRIDDEN, bold, table};
use crate::style::{self, WINDOW_RADIUS, rounded};

type El<'a> = Element<'a, Message>;

/// Margines treści okna dialogowego.
pub(crate) const DIALOG_PAD: f32 = 16.0;

/// Szerokość rozwiniętego menu: najdłuższa nazwa polecenia mieści się w jednym wierszu.
const MENU_WIDTH: f32 = 290.0;

/// Odstęp zawartości od prawej krawędzi przewijanego obszaru: miejsce na pływający pasek.
const SCROLLBAR_GAP: f32 = 12.0;

/// Pionowo przewijany obszar okna albo listy: pełna szerokość, więc pasek jest przy prawej
/// krawędzi okna, a kółko przewija w każdym miejscu (fix-scrollbar-at-window-edge D1, D2).
/// Wysokość i identyfikator ustawia wywołujący.
pub(crate) fn vscroll<'a, M: 'a, R: iced::advanced::text::Renderer + 'a>(
    content: impl Into<Element<'a, M, Theme, R>>,
) -> scrollable::Scrollable<'a, M, Theme, R> {
    scrollable(container(content).padding(iced::Padding::ZERO.right(SCROLLBAR_GAP))).width(Fill)
}

#[path = "about_view.rs"]
mod about_view;
pub(crate) use about_view::{browser_command, is_web_url};
#[path = "document_view.rs"]
mod document_view;
#[path = "update_view.rs"]
mod update_view;
#[path = "spot_hint.rs"]
pub(crate) mod spot_hint;
#[path = "cluster_view.rs"]
pub(crate) mod cluster_view;
pub use cluster_view::SpotLook;
#[path = "dxcc_view.rs"]
mod dxcc_view;
#[path = "dxpedition_view.rs"]
mod dxpedition_view;
#[path = "contest_view.rs"]
mod contest_view;
#[path = "cabrillo_view.rs"]
mod cabrillo_view;
#[path = "pg_view.rs"]
mod pg_view;
#[path = "sync_view.rs"]
pub(crate) mod sync_view;
#[path = "qsl_print_view.rs"]
mod qsl_print_view;
#[path = "awards_view.rs"]
pub(crate) mod awards_view;

const SIZE: u32 = 13;
const STATION_LABEL_WIDTH: f32 = 190.0;
const OPERATOR_LIST_ID: &str = "operator-list";
const OPERATOR_ROW_HEIGHT: f32 = 28.0;
/// Odstęp między wierszami listy operatorów, jak na liście Dyplomów.
const OPERATOR_ROW_SPACING: f32 = 4.0;

/// Wysokość treści listy `count` wierszy: wiersze i odstępy tylko między nimi.
fn operator_list_height(count: usize) -> f32 {
    count as f32 * OPERATOR_ROW_HEIGHT + count.saturating_sub(1) as f32 * OPERATOR_ROW_SPACING
}

fn operator_scroll_target(index: usize, offset: f32, viewport_height: f32) -> Option<f32> {
    scroll_target(index as f32 * (OPERATOR_ROW_HEIGHT + OPERATOR_ROW_SPACING), OPERATOR_ROW_HEIGHT, offset, viewport_height)
}

/// Przesunięcie, przy którym element na wysokości `top` jest widoczny; `None`, gdy już jest.
fn scroll_target(top: f32, height: f32, offset: f32, viewport_height: f32) -> Option<f32> {
    let bottom = top + height;
    if top < offset {
        Some(top)
    } else if bottom > offset + viewport_height {
        Some(bottom - viewport_height)
    } else {
        None
    }
}

pub(crate) fn reveal_operator(index: usize) -> iced::Task<Message> {
    use iced::advanced::widget::{Id, Operation, operate, operation::Scrollable};

    struct RevealOperator(usize);

    impl Operation<Message> for RevealOperator {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Message>)) {
            operate(self);
        }

        fn scrollable(
            &mut self,
            id: Option<&Id>,
            bounds: iced::Rectangle,
            _content_bounds: iced::Rectangle,
            translation: iced::Vector,
            state: &mut dyn Scrollable,
        ) {
            if id == Some(&Id::new(OPERATOR_LIST_ID))
                && let Some(y) = operator_scroll_target(self.0, translation.y, bounds.height)
            {
                state.scroll_to(iced::widget::operation::AbsoluteOffset { x: None, y: Some(y) });
            }
        }
    }

    operate(RevealOperator(index))
}

/// Przewijana część Ustawień.
const SETTINGS_SCROLL_ID: &str = "settings-scroll";
/// Rząd zakładek.
pub(crate) const SETTINGS_TABS_ID: &str = "settings-tabs";
/// Lista Profili QSO i pola pokazanego profilu na karcie Profile QSO.
pub(crate) const PROFILE_LIST_ID: &str = "profile-list";
pub(crate) const PROFILE_FIELDS_ID: &str = "profile-fields";
/// Szerokość listy na kartach Profile QSO i Cluster.
const PROFILE_LIST_W: f32 = 170.0;
pub(crate) const RIG_MODEL_W: f32 = 340.0;
/// Kreska pod wybraną zakładką Ustawień.
const TAB_LINE_H: f32 = 2.0;

/// Wspólne przewijanie kart Ustawień.
fn settings_scroll(body: El<'_>) -> El<'_> {
    vscroll(body).id(SETTINGS_SCROLL_ID).height(Fill).into()
}

/// Pole treści komunikatu na karcie Komunikaty (disable-idle-cw-buttons D3).
fn macro_text_id(mode: oxilog_core::entry_messages::OperatingMode, index: usize) -> iced::widget::Id {
    format!("cw-message-{mode:?}-{index}").into()
}

/// Kursor w polu treści komunikatu i przewinięcie do niego karty Komunikaty.
pub(crate) fn focus_macro_text(mode: oxilog_core::entry_messages::OperatingMode, index: usize) -> iced::Task<Message> {
    let id = macro_text_id(mode, index);
    iced::widget::operation::focus(id.clone()).chain(iced::advanced::widget::operate(FindSettingsField { id, bounds: None }))
}

/// Szuka pola w Ustawieniach, a potem przewija do niego według jego położenia.
struct FindSettingsField {
    id: iced::widget::Id,
    bounds: Option<iced::Rectangle>,
}

impl<T> iced::advanced::widget::Operation<T> for FindSettingsField {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation<T>)) {
        operate(self);
    }

    fn focusable(
        &mut self,
        id: Option<&iced::widget::Id>,
        bounds: iced::Rectangle,
        _state: &mut dyn iced::advanced::widget::operation::Focusable,
    ) {
        if id == Some(&self.id) {
            self.bounds = Some(bounds);
        }
    }

    fn finish(&self) -> iced::advanced::widget::operation::Outcome<T> {
        use iced::advanced::widget::operation::Outcome;
        self.bounds.map_or(Outcome::None, |field| Outcome::Chain(Box::new(RevealSettingsField(field))))
    }
}

struct RevealSettingsField(iced::Rectangle);

impl<T> iced::advanced::widget::Operation<T> for RevealSettingsField {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation<T>)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        id: Option<&iced::widget::Id>,
        bounds: iced::Rectangle,
        _content_bounds: iced::Rectangle,
        translation: iced::Vector,
        state: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        if id == Some(&iced::widget::Id::new(SETTINGS_SCROLL_ID))
            && let Some(y) = scroll_target(self.0.y - bounds.y, self.0.height, translation.y, bounds.height)
        {
            state.scroll_to(iced::widget::operation::AbsoluteOffset { x: None, y: Some(y) });
        }
    }
}

/// Pozycja listy rozwijanej: tekst i wartość.
#[derive(Debug, Clone, PartialEq)]
pub struct Pick<T> {
    label: String,
    pub(crate) value: T,
}

impl<T> fmt::Display for Pick<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.label)
    }
}

pub(crate) fn pick<T>(label: impl Into<String>, value: T) -> Pick<T> {
    Pick { label: label.into(), value }
}

/// Kody propagacji ADIF z kluczami opisu, w kolejności [`oxilog_core::band::PROP_MODES`].
pub const PROP_KEYS: [(&str, &str); 20] = [
    ("AS", "prop-AS"),
    ("AUE", "prop-AUE"),
    ("AUR", "prop-AUR"),
    ("BS", "prop-BS"),
    ("ECH", "prop-ECH"),
    ("EME", "prop-EME"),
    ("ES", "prop-ES"),
    ("F2", "prop-F2"),
    ("FAI", "prop-FAI"),
    ("GWAVE", "prop-GWAVE"),
    ("INTERNET", "prop-INTERNET"),
    ("ION", "prop-ION"),
    ("IRL", "prop-IRL"),
    ("LOS", "prop-LOS"),
    ("MS", "prop-MS"),
    ("RPT", "prop-RPT"),
    ("RS", "prop-RS"),
    ("SAT", "prop-SAT"),
    ("TEP", "prop-TEP"),
    ("TR", "prop-TR"),
];

/// Lista propagacji (puste i kody ADIF z opisem) i pozycja wybranego kodu.
fn prop_options(code: &str) -> (Vec<Pick<String>>, Option<Pick<String>>) {
    let mut modes = vec![pick(tr!("value-none"), String::new())];
    modes.extend(PROP_KEYS.iter().map(|(code, key)| pick(format!("{code}: {}", tr!(key)), (*code).to_owned())));
    let selected = modes.iter().find(|p| p.value.eq_ignore_ascii_case(code.trim())).cloned();
    (modes, selected)
}

/// Nazwa stanu wysłania do serwisu.
pub fn sent_label(v: oxilog_core::model::SentView) -> String {
    use oxilog_core::model::SentView;
    tr!(match v {
        SentView::Pending => "sent-pending",
        SentView::Sent => "sent-sent",
        SentView::Excluded => "sent-excluded",
        SentView::Modified => "sent-modified",
    })
}

/// Stan karty QSL od korespondenta (add-clublog-oqrs D5).
pub fn card_rcvd_label(s: oxilog_core::model::QslRcvd) -> String {
    use oxilog_core::model::QslRcvd;
    tr!(match s {
        QslRcvd::No => "card-rcvd-no",
        QslRcvd::Requested => "card-rcvd-requested",
        QslRcvd::Yes => "card-rcvd-yes",
        QslRcvd::Ignored => "card-rcvd-ignored",
    })
}

pub fn card_state_label(s: oxilog_core::model::CardState) -> String {
    use oxilog_core::model::CardState;
    tr!(match s {
        CardState::No => "card-not-sent",
        CardState::Requested => "card-requested",
        CardState::Queued => "card-queued",
        CardState::Sent => "card-sent",
        CardState::Ignored => "card-ignored",
    })
}

pub fn card_via_label(v: Option<oxilog_core::model::CardVia>) -> String {
    use oxilog_core::model::CardVia;
    tr!(match v {
        None => "value-none",
        Some(CardVia::Bureau) => "card-via-bureau",
        Some(CardVia::Direct) => "card-via-direct",
        Some(CardVia::Electronic) => "card-via-electronic",
    })
}

fn label(s: impl Into<String>) -> El<'static> {
    text(s.into()).size(SIZE).into()
}

fn strong(s: impl Into<String>) -> El<'static> {
    text(s.into()).size(SIZE).font(bold()).into()
}

/// Pole tekstowe, które przy `locked` tylko pokazuje wartość.
fn input_unless<'a>(locked: bool, placeholder: &str, value: &str, width: f32, on_input: impl Fn(String) -> Message + 'a) -> text_input::TextInput<'a, Message> {
    text_input(placeholder, value).on_input_maybe((!locked).then_some(on_input)).width(width).size(SIZE).padding(4).style(style::field)
}

fn weak(s: impl Into<String>) -> El<'static> {
    text(s.into())
        .size(11)
        .style(|t: &Theme| text::Style { color: Some(Color { a: 0.6, ..t.palette().text }) })
        .into()
}

fn warn(s: impl Into<String>) -> El<'static> {
    text(s.into()).size(SIZE).color(Color::from_rgb8(205, 120, 0)).into()
}

fn error(s: impl Into<String>) -> El<'static> {
    text(s.into()).size(SIZE).style(|t: &Theme| text::Style { color: Some(t.palette().danger) }).into()
}

fn input<'a>(placeholder: &str, value: &str, width: f32, on_input: impl Fn(String) -> Message + 'a) -> text_input::TextInput<'a, Message> {
    text_input(placeholder, value).on_input(on_input).width(width).size(SIZE).padding(4).style(style::field)
}

/// Teksty pola hasła albo klucza API: wartość dla zamaskowanego pola i prośba o ponowne wpisanie,
/// gdy zapisanej wartości nie da się odszyfrować (add-online-services 5.4). Nigdy jej nie zawiera.
pub(crate) struct SecretFieldText {
    pub value: String,
    pub reenter: Option<String>,
}

pub(crate) fn secret_field_text(secret: &crate::secret::Secret) -> SecretFieldText {
    let reenter = secret.is_unavailable().then(|| tr!("secret-reenter"));
    SecretFieldText { value: secret.expose().unwrap_or_default().to_owned(), reenter }
}

/// Pole hasła albo klucza API w sekcji serwisu: zamaskowane, ze wskazaniem, gdy
/// zapisanej wartości nie da się odszyfrować. Używają go sekcje serwisów.
pub(crate) fn secret_field<'a>(name: String, secret: &crate::secret::Secret, on_input: impl Fn(String) -> Message + 'a) -> El<'a> {
    let t = secret_field_text(secret);
    column![labelled(name, input("", &t.value, 200.0, on_input).secure(true))].push(t.reenter.map(error)).spacing(2).into()
}

/// Lokalizacje stacji TQSL w sekcji LoTW, tylko do odczytu (simplify-cat-and-services-settings D5).
/// Stan i powiat mają kolumnę tylko wtedy, gdy ma je któraś lokalizacja.
fn locations_table(locations: &[crate::lotw::LotwLocation]) -> El<'static> {
    const WIDTHS: [f32; 6] = [80.0, 66.0, 42.0, 26.0, 28.0, 54.0];
    const STATE_W: f32 = 90.0;
    const CERTIFICATE_W: f32 = 68.0;
    let rows: Vec<_> = locations.iter().map(|x| (x, crate::lotw::StationData::of_location(&x.location))).collect();
    let with_state = rows.iter().any(|(_, d)| !d.state.is_empty() || !d.county.is_empty());
    let line = |name: String, cells: [String; 6], state: String, certificate: El<'static>, font: iced::Font| {
        let cell = move |t: String, w: Length| container(Ellipsis::new(t, SIZE).font(font)).width(w);
        let mut line = row![cell(name, Fill)].spacing(6);
        for (text, w) in cells.into_iter().zip(WIDTHS) {
            line = line.push(cell(text, w.into()));
        }
        line.push(with_state.then(|| cell(state, crate::table::font_width(STATE_W).into()))).push(container(certificate).width(CERTIFICATE_W))
    };
    let header = [tr!("field-call"), tr!("col-grid"), tr!("col-dxcc"), tr!("col-cq-zone"), tr!("col-itu-zone"), tr!("col-iota")];
    let header = line(tr!("settings-lotw-col-name"), header, tr!("settings-lotw-col-state"), strong(tr!("settings-lotw-col-certificate")), bold());
    let mut table = column![container(header).padding([2, 4])];
    let or_dash = |t: String| if t.is_empty() { "—".to_owned() } else { t };
    let number = |n: Option<u32>| n.map_or_else(|| "—".to_owned(), |n| n.to_string());
    for (n, (x, d)) in rows.into_iter().enumerate() {
        let certificate = match x.has_certificate() {
            true => label(tr!("settings-lotw-certificate-valid")),
            false => tip(warn(tr!("settings-lotw-certificate-none")), tr!("settings-lotw-certificate-none-hint")),
        };
        let state = [d.state, d.county].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", ");
        let cells = [or_dash(d.call), or_dash(d.grid), number(d.dxcc), number(d.cqz), number(d.ituz), or_dash(d.iota)];
        let line = line(x.location.name.clone(), cells, or_dash(state), certificate, crate::table::UI_FONT);
        table = table.push(container(line).padding([2, 4]).style(move |t: &Theme| container::Style {
            background: (n % 2 == 1).then(|| t.extended_palette().background.weak.color.into()),
            ..Default::default()
        }));
    }
    table.into()
}

fn labelled<'a>(name: String, field: impl Into<El<'a>>) -> El<'a> {
    row![label(name), field.into()].spacing(4).align_y(Alignment::Center).into()
}

/// Pole z podpisem nad nim (formularz Contest).
fn stacked<'a>(name: String, field: impl Into<El<'a>>) -> El<'a> {
    column![label(name), field.into()].spacing(2).into()
}

/// Gdzie jest log: wiersze Informacji o logu, bez hasła do bazy.
pub(crate) fn log_place(location: &oxilog_core::LogLocation) -> Vec<(&'static str, String)> {
    match location {
        oxilog_core::LogLocation::Postgres { host, port, database, user } => {
            vec![("log-info-server", format!("{host}:{port}")), ("log-info-database", database.clone()), ("log-info-user", user.clone())]
        }
        other => vec![("log-info-file", other.to_string())],
    }
}

fn btn(s: impl Into<String>, msg: Option<Message>) -> button::Button<'static, Message> {
    button(text(s.into()).size(SIZE)).padding([4, 10]).on_press_maybe(msg).style(rounded(button::primary))
}

/// Przycisk „Pokaż problematyczne (N)” podsumowania importu; bez takich wpisów go nie ma.
fn problems_button(problems: &crate::problems::Problems) -> Option<button::Button<'static, Message>> {
    let open = || Message::Problems(crate::problems::Action::Open(problems.clone()));
    (!problems.is_empty()).then(|| btn(tr!("problems-show", count = problems.len()), Some(open())))
}

fn tip<'a>(content: impl Into<El<'a>>, hint: String) -> El<'a> {
    tooltip(content, container(text(hint).size(12)).padding(4).style(container::rounded_box), tooltip::Position::Bottom).into()
}

/// Warstwa okna dialogowego nad zawartością okna (tło przyciemnione, kliknięcie obok nic nie robi).
/// Warstwa jest zawsze, najwyżej pusta: inaczej pojawienie się dialogu zmieniałoby budowę drzewa
/// widżetów i kasowało stan okna pod spodem (fokus, przewinięcie).
pub(crate) fn contest_field_label(name: &str) -> String {
    match name {
        "serial" => tr!("contest-serial"),
        "zone" => tr!("contest-zone"),
        "province" | "region" => tr!("contest-region"),
        "power" => tr!("contest-power"),
        "itu_or_hq" => tr!("contest-itu-hq"),
        "commune" => tr!("contest-commune"),
        "department" => tr!("contest-department"),
        "uba_section" => tr!("contest-uba-section"),
        _ => name.to_owned(),
    }
}

fn modal<'a>(base: El<'a>, dialog: Option<El<'a>>, width: f32) -> El<'a> {
    modal_card(base, dialog.map(|dialog| container(dialog).padding(DIALOG_PAD).into()), width)
}

/// `modal`, w którym karta wyższa niż okno przewija się w całości (add-dialog-window D9). Dla okien
/// bez własnego przewijania, które dopasowuje się do niskiego okna.
fn scroll_modal<'a>(base: El<'a>, dialog: Option<El<'a>>, width: f32) -> El<'a> {
    modal_card(base, dialog.map(|dialog| scrollable(container(dialog).padding(DIALOG_PAD).width(Fill)).into()), width)
}

fn modal_card<'a>(base: El<'a>, card: Option<El<'a>>, width: f32) -> El<'a> {
    let Some(card) = card else { return stack![base, Space::new()].into() };
    let card = container(card).width(width).style(|t: &Theme| container::Style {
        shadow: iced::Shadow { color: Color::from_rgba(0.0, 0.0, 0.0, 0.3), offset: iced::Vector::new(0.0, 4.0), blur_radius: 16.0 },
        ..style::frame(t, WINDOW_RADIUS + 2.0)
    });
    stack![base, opaque(backdrop(center(card)))].into()
}

/// Przyciemnienie okna pod oknem dialogowym.
fn backdrop<'a>(content: impl Into<El<'a>>) -> container::Container<'a, Message> {
    container(content)
        .width(Fill)
        .height(Fill)
        .style(|_| container::Style { background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.25).into()), ..Default::default() })
}

/// Pole własnej stacji tylko do odczytu: wartość efektywna, z oznaczeniem wyjątku z importu.
fn station_field_readonly<'a>(f: &'static StationField, value: String, overridden: bool) -> El<'a> {
    let name: El<'a> = if overridden {
        tip(text(format!("● {}", field_label(f.column))).size(SIZE).color(OVERRIDDEN), tr!("field-overridden-hint"))
    } else {
        tip(label(field_label(f.column)), tr!("field-protected-hint"))
    };
    let shown = if value.is_empty() { weak(tr!("value-none")) } else { label(value) };
    row![container(name).width(STATION_LABEL_WIDTH), container(shown).width(Fill).padding(4)].spacing(4).align_y(Alignment::Center).into()
}

/// Edytowalny wiersz sekcji danych stacji (New QSO, Edycja QSO): pole stacji w QSO bez profilu
/// albo moc.
fn station_field_line<'a>(column: &'static str, value: &str, on_input: impl Fn(String) -> Message + 'a, submit: Option<Message>) -> El<'a> {
    let mut field = text_input("", value).on_input(on_input).width(Fill).size(SIZE).padding(4).style(style::field);
    if let Some(m) = submit {
        field = field.on_submit(m);
    }
    row![container(label(field_label(column))).width(STATION_LABEL_WIDTH), field].spacing(4).align_y(Alignment::Center).into()
}

/// Tryb offline i QSO, których nie ma na serwerze, na pasku stanu (add-postgres-sync D8).
pub(crate) fn buffer_status(log: &crate::state::OpenLog) -> Vec<String> {
    let (waiting, rejected) = log.buffer_counts();
    let mut out = Vec::new();
    if log.offline {
        out.push(if log.reconnecting { tr!("status-connecting") } else { tr!("status-offline") });
    }
    if waiting > 0 {
        out.push(tr!("status-waiting", count = waiting));
    }
    if rejected > 0 {
        out.push(tr!("status-rejected", count = rejected));
    }
    out
}

impl App {
    pub fn view(&self, id: window::Id) -> El<'_> {
        let view = self.window_view(id);
        // Alt+Q i Alt+U przed polami tekstowymi; na macOS robi to monitor zdarzeń.
        #[cfg(not(target_os = "macos"))]
        let view = crate::run_keys::RunKeys::new(view, crate::run_keys::Take::Shortcuts.when(self.contest_keys(id))).into();
        view
    }

    fn window_view(&self, id: window::Id) -> El<'_> {
        if id == self.main_id {
            return self.main_view();
        }
        if self.dialog_window.as_ref().is_some_and(|w| w.id == id) {
            let body = self.top_main_dialog().map_or_else(|| Space::new().into(), |kind| self.dialog_window_view(kind));
            return container(body).width(Fill).height(Fill).style(style::window).into();
        }
        match self.os_kind(id) {
            Some(k) => {
                // Ustawienia mają po bokach i na dole margines okna dialogowego.
                let pad = iced::Padding::new(8.0);
                let pad = if k == WindowKind::Settings { pad.horizontal(DIALOG_PAD).bottom(DIALOG_PAD) } else { pad };
                let body = container(self.contents(k)).padding(pad).width(Fill).height(Fill).style(style::window);
                match k {
                    WindowKind::Settings => self.settings_dialogs(body.into()),
                    WindowKind::Log | WindowKind::LastQso | WindowKind::AwardContacts => self.with_column_menu(id, body.into()),
                    _ => body.into(),
                }
            }
            None => Space::new().into(),
        }
    }

    fn main_view(&self) -> El<'_> {
        let mode = self.ws.mode();
        let body: El<'_> = if self.core.log.is_none() {
            scrollable(container(self.start_screen()).padding(16)).width(Fill).height(Fill).into()
        } else if mode == WindowMode::Multi {
            container(self.contents(WindowKind::NewQso)).padding(8).width(Fill).height(Fill).style(style::window).into()
        } else {
            self.frames()
        };
        let mut col = column![];
        if self.menu_bar {
            col = col.push(sensor(self.menu_bar_view()).on_show(Message::MenuBarSize).on_resize(Message::MenuBarSize));
        }
        let status = sensor(self.status_bar()).on_show(Message::StatusBarSize).on_resize(Message::StatusBarSize);
        let mut view: El<'_> = col.push(container(body).width(Fill).height(Fill)).push(status).into();
        if self.menu_bar {
            view = self.menu_dropdown(view);
        }
        view = self.with_column_menu(self.main_id, view);
        // Osobne okno dialogowe: klawisze nie docierają do pól New QSO (add-dialog-window D5).
        let blocked = self.main_blocked();
        view = crate::run_keys::RunKeys::new(view, crate::run_keys::Take::All.when(blocked)).into();
        // Okna dialogowe nad ramkami (D3). Warstwy są zawsze, także w trybie wielookienkowym,
        // żeby przełączenie trybu nie przebudowywało drzewa widżetów okna głównego.
        let single = mode == WindowMode::Single;
        let settings = single && self.ws.is_open(WindowKind::Settings);
        view = modal(view, settings.then(|| self.window_dialog(WindowKind::Settings)), 620.0);
        let edit = single && self.ws.is_open(WindowKind::EditQso) && self.core.log.as_ref().is_some_and(|l| l.edit.is_some());
        view = modal(view, edit.then(|| self.window_dialog(WindowKind::EditQso)), 560.0);
        if single {
            view = self.settings_dialogs(view);
        } else {
            view = modal(modal(modal(view, None, 0.0), None, 0.0), None, 0.0);
        }
        for kind in MainDialog::ALL {
            let card = (single && self.main_dialog_open(kind)).then(|| self.main_dialog_card(kind));
            view = scroll_modal(view, card, kind.width());
        }
        let dim: El<'_> = if blocked {
            opaque(mouse_area(backdrop(Space::new())).on_press(Message::RaiseDialog))
        } else {
            Space::new().into()
        };
        stack![view, dim].into()
    }

    /// Okno dialogowe w trybie jednookienkowym: tytuł z przyciskiem zamknięcia nad treścią.
    fn main_dialog_card(&self, kind: MainDialog) -> El<'_> {
        let title = self.dialog_title(kind);
        let header: El<'_> = match kind {
            MainDialog::Operator => text(title).size(17).font(bold()).into(),
            MainDialog::Cabrillo | MainDialog::ContestPicker => strong(title),
            _ => {
                let close = button(text("×")).style(button::text).on_press_maybe(self.dialog_close(kind));
                row![strong(title), Space::new().width(Fill), close].into()
            }
        };
        let gap = match kind {
            MainDialog::Operator => 6,
            MainDialog::LogInfo | MainDialog::Report | MainDialog::Cabrillo | MainDialog::Problems | MainDialog::ContestPicker => 8,
            _ => 10,
        };
        let card = container(column![header, self.main_dialog_body(kind)].spacing(gap));
        match kind {
            MainDialog::Cabrillo => card.height(self.cabrillo_height()).into(),
            // Stała wysokość całości: pole oddaje miejsce wierszowi błędu, a przyciski mieszczą się
            // też w małym oknie.
            MainDialog::Problems => card.height((self.dialog_room() - 48.0).clamp(120.0, 560.0)).into(),
            _ => card.into(),
        }
    }

    fn cabrillo_height(&self) -> f32 {
        self.dialog_room().min(600.0) * 0.82
    }

    /// Osobne okno dialogowe: sama treść, bo tytuł jest w pasku tytułu (add-dialog-window D7).
    fn dialog_window_view(&self, kind: MainDialog) -> El<'_> {
        let body = self.main_dialog_body(kind);
        if kind == MainDialog::Problems {
            return container(body).id(DIALOG_ID).padding(DIALOG_PAD).width(Fill).height(Fill).into();
        }
        let body = if kind == MainDialog::Cabrillo { container(body).height(self.cabrillo_height()).into() } else { body };
        let measured = sensor(container(body).padding(DIALOG_PAD).width(Fill))
            .key(kind)
            .on_show(move |size| Message::DialogMeasured(kind, size))
            .on_resize(move |size| Message::DialogMeasured(kind, size));
        // Klucz: pola następnego okna dialogowego nie przejmują fokusu po poprzednim.
        let content = keyed_column([(kind, measured.into())]).width(Fill);
        container(scrollable(content).width(Fill).height(Fill)).id(DIALOG_ID).width(Fill).height(Fill).into()
    }

    pub(crate) fn dialog_title(&self, kind: MainDialog) -> String {
        match kind {
            MainDialog::Spot => tr!("spot-title"),
            MainDialog::LogInfo => tr!("log-info-title"),
            MainDialog::Report => self.core.log.as_ref().and_then(|l| l.report.as_ref()).map(|r| r.title.clone()).unwrap_or_default(),
            MainDialog::AdifImport => tr!("adif-import-title"),
            MainDialog::AdifExport => tr!("adif-export-title"),
            MainDialog::SotaExport => tr!("sota-export-title"),
            MainDialog::Cabrillo => tr!("cab-export"),
            MainDialog::Problems => tr!("problems-title"),
            MainDialog::SyncLogs => tr!("sync-logs-title"),
            MainDialog::SyncShare => tr!("sync-share-title"),
            MainDialog::Postgres if self.pg_window.as_ref().is_some_and(|w| w.create) => tr!("pg-create-title"),
            MainDialog::Postgres => tr!("pg-open-title"),
            MainDialog::ContestPicker if self.contest_picker.as_ref().is_some_and(|p| p.new_only) => tr!("contest-new-title"),
            MainDialog::ContestPicker => tr!("contest-select-title"),
            MainDialog::Operator => tr!("operator-title"),
        }
    }

    /// Treść okna dialogowego bez tytułu, wspólna dla obu trybów okien.
    fn main_dialog_body(&self, kind: MainDialog) -> El<'_> {
        let log = self.core.log.as_ref();
        let body = match kind {
            MainDialog::Spot => log.and_then(|l| l.spot.as_ref()).map(|d| self.spot_dialog(d)),
            MainDialog::LogInfo => Some(self.log_info()),
            MainDialog::Report => log.and_then(|l| l.report.as_ref()).map(|r| self.report(r)),
            MainDialog::AdifImport => log.and_then(|l| l.adif_import.as_ref()).map(|i| self.adif_import_dialog(i)),
            MainDialog::AdifExport => log.and_then(|l| l.adif_export.as_ref()).map(|e| self.adif_export_dialog(e)),
            MainDialog::SotaExport => log.and_then(|l| l.sota_export.as_ref()).map(|d| self.sota_export_dialog(d)),
            MainDialog::Cabrillo => log.and_then(|l| l.cabrillo.as_ref()).map(|d| self.cabrillo_view(d)),
            MainDialog::Problems => log.and_then(|l| l.problems_view.as_ref()).map(|p| self.problems_dialog(p)),
            MainDialog::SyncLogs => self.sync.logs.as_ref().map(|w| self.sync_logs_dialog(w)),
            MainDialog::SyncShare => self.sync.share.as_ref().map(|s| self.sync_share_dialog(s)),
            MainDialog::Postgres => self.pg_window.as_ref().map(|w| self.pg_dialog(w)),
            MainDialog::ContestPicker => self.contest_picker.as_ref().map(|picker| self.contest_picker_view(picker)),
            MainDialog::Operator => Some(self.operator_dialog()),
        };
        body.unwrap_or_else(|| Space::new().into())
    }

    fn contest_picker_view(&self, picker: &crate::app::contest_app::ContestPicker) -> El<'_> {
        let options: Vec<_> = self.contest_catalog.definitions.iter().map(|(key, def)| pick(def.name.clone(), key.clone())).collect();
        let selection = options.iter().find(|item| Some(&item.value) == picker.selected.as_ref()).cloned();
        let mut body = column![].spacing(8);
        for diagnostic in &self.contest_catalog.errors {
            body = body.push(warn(diagnostic.clone()));
        }
        if options.is_empty() {
            let path = self.contest_dirs.user.display().to_string();
            body = body.push(label(tr!("contest-no-definitions", path = path)));
        } else {
            body = body.push(pick_list(options, selection, |item| Message::ContestChoose(item.value)).placeholder(tr!("contest-select-title")));
            if let Some(log) = self.core.log.as_ref().filter(|_| picker.selected.is_some()) {
                if !picker.new_only {
                    let definition = picker.selected.as_ref().and_then(|id| self.contest_catalog.definitions.get(id));
                    let profiles = definition.map(|d| crate::app::contest_app::fitting_profiles(&log.profiles, d)).unwrap_or_default();
                    let options: Vec<_> = std::iter::once(pick(tr!("contest-new-profile"), None))
                        .chain(profiles.into_iter().map(|profile| pick(profile.name.clone(), Some(profile.id)))).collect();
                    let selected = options.iter().find(|item| item.value == picker.profile).cloned();
                    body = body.push(pick_list(options, selected, |item| Message::ContestProfile(item.value)));
                }
                if picker.profile.is_none() {
                    body = body.push(input("", &picker.new_name, 360.0, Message::ContestProfileName));
                    if log.active_profile().is_none() {
                        body = body.push(labelled(field_label("station_call"), input("", &picker.station_call, 150.0, Message::ContestStationCall)));
                    }
                }
            }
        }
        let has_station = self.core.log.as_ref().and_then(|log| log.active_profile()).is_some() || !picker.station_call.trim().is_empty();
        let ready = picker.selected.is_some() && (picker.profile.is_some() || (has_station && !picker.new_name.trim().is_empty())) && !picker.busy;
        body.push(row![btn(tr!("contest-start"), ready.then_some(Message::ContestAccept)),
            btn(tr!("contest-cancel"), (!picker.busy).then_some(Message::ContestCancel))].spacing(8)).into()
    }

    /// Okno dialogowe z tytułem i przyciskiem zamknięcia, z zawartością okna (Ustawienia, Edycja QSO).
    fn window_dialog(&self, k: WindowKind) -> El<'_> {
        let height = (self.main_size.height - 120.0).clamp(240.0, 640.0);
        column![
            row![
                text(tr!(k.title_key())).size(17).font(bold()),
                Space::new().width(Fill),
                button(text("×").size(15)).padding([2, 8]).style(button::text).on_press(Message::Close(k)),
            ]
            .align_y(Alignment::Center),
            container(self.contents(k)).height(height),
        ]
        .spacing(8)
        .into()
    }

    /// Ramki trybu jednookienkowego (D2).
    fn frames(&self) -> El<'_> {
        let Some(state) = &self.panes else {
            return center(weak(tr!("frames-empty"))).into();
        };
        let grid = pane_grid(state, |_, kind, _| {
            let k = *kind;
            let close = button(text("×").size(15)).padding([0, 8]).style(button::text).on_press(Message::Close(k));
            let title = pane_grid::TitleBar::new(text(tr!(k.title_key())).size(SIZE).font(bold()))
                .controls(pane_grid::Controls::new(close))
                .always_show_controls()
                .padding([4, 8])
                .style(|t: &Theme| {
                    let p = t.extended_palette();
                    container::Style {
                        background: Some(p.background.weak.color.into()),
                        text_color: Some(p.background.weak.text),
                        border: iced::Border { radius: style::title_radius(), ..Default::default() },
                        ..Default::default()
                    }
                });
            pane_grid::Content::new(container(self.contents(k)).padding(6).width(Fill).height(Fill))
                .title_bar(title)
                .style(|t: &Theme| style::frame(t, WINDOW_RADIUS))
        })
        .spacing(FRAME_SPACING)
        .min_size(FRAME_MIN)
        .on_click(Message::PaneClick)
        .on_drag(Message::PaneDrag)
        .on_resize(8, Message::PaneResize)
        .style(|t: &Theme| {
            let p = t.extended_palette();
            pane_grid::Style {
                // Podgląd miejsca upuszczenia ramki (workspace-windows, „Przestawianie ramek”).
                hovered_region: pane_grid::Highlight {
                    background: Color { a: 0.3, ..p.primary.base.color }.into(),
                    border: iced::Border { width: 2.0, color: p.primary.base.color, radius: WINDOW_RADIUS.into() },
                },
                picked_split: pane_grid::Line { color: p.primary.strong.color, width: 2.0 },
                hovered_split: pane_grid::Line { color: p.primary.base.color, width: 2.0 },
            }
        });
        // Pomiar obszaru ramek do minimum okna głównego (rework-map-window D4).
        let grid = sensor(grid).on_show(Message::GridSize).on_resize(Message::GridSize);
        container(grid).padding(FRAMES_PAD).width(Fill).height(Fill).into()
    }

    /// Pasek menu w oknie głównym (Windows, Linux; D8).
    fn menu_bar_view(&self) -> El<'_> {
        let items = crate::menubar::MENUS.iter().enumerate().map(|(i, m)| {
            let open = self.menu_bar_open == Some(i);
            let msg = Message::MenuBar(if open { None } else { Some(i) });
            button(text(tr!(m.title)).size(SIZE))
                .padding([3, 10])
                .style(move |t: &Theme, s| if open { button::primary(t, s) } else { button::text(t, s) })
                .on_press(msg)
                .into()
        });
        container(row(items).spacing(2))
            .padding([2, 6])
            .width(Fill)
            .style(|t: &Theme| container::Style {
                background: Some(t.extended_palette().background.weak.color.into()),
                ..Default::default()
            })
            .into()
    }

    /// Rozwinięte menu paska w oknie: lista poleceń jako nakładka, kliknięcie obok zamyka.
    fn menu_dropdown<'a>(&'a self, base: El<'a>) -> El<'a> {
        let Some(i) = self.menu_bar_open else { return stack![base, Space::new()].into() };
        let entries = crate::menubar::entries(self, crate::menubar::MENUS[i].title);
        let list = column(entries.into_iter().flat_map(|e| {
            let line = e.separated.then(|| container(rule::horizontal(1)).width(MENU_WIDTH).padding([4, 10]).into());
            let label = row![text(e.label).size(SIZE).width(Fill), weak(e.shortcut.unwrap_or_default())].spacing(16);
            let item = button(label)
                .width(MENU_WIDTH)
                .padding([4, 10])
                .style(button::text)
                .on_press_maybe(e.enabled.then_some(Message::Cmd(e.command)))
                .into();
            line.into_iter().chain([item])
        }));
        let menu = container(list).padding(4).style(style::menu);
        let x = crate::menubar::offset(i);
        let catcher = mouse_area(Space::new().width(Fill).height(Fill)).on_press(Message::MenuBar(None));
        stack![base, catcher, pin(menu).x(x).y(28.0)].into()
    }

    /// Zawartość okna, wspólna dla podokna i okna systemowego (D1).
    fn contents(&self, kind: WindowKind) -> El<'_> {
        match kind {
            WindowKind::NewQso => self.entry_panel(),
            WindowKind::Log => column![self.qso_filters(QsoTable::Log), table(self, QsoTable::Log)].spacing(6).into(),
            WindowKind::AwardContacts => column![self.qso_filters(QsoTable::Award), table(self, QsoTable::Award)].spacing(6).into(),
            WindowKind::LastQso => table(self, QsoTable::Last),
            WindowKind::Map => crate::map::map_window(self),
            WindowKind::Cluster => self.cluster_window(),
            WindowKind::BandMap => crate::bandmap::band_map_window(self),
            WindowKind::Dxcc => self.dxcc_window(),
            WindowKind::Dxpeditions => self.dxpedition_window(),
            WindowKind::Contest => self.contest_window(),
            WindowKind::Settings => self.settings_contents(),
            WindowKind::EditQso => self.edit_qso_window(),
            WindowKind::AppLog => self.app_log_window(),
            WindowKind::Awards => self.awards_window(),
            WindowKind::About => about_view::view(),
            WindowKind::Help => document_view::help(),
            WindowKind::Changelog => document_view::changelog(),
            WindowKind::QslPrint => self.qsl_print_window(),
            WindowKind::Update => self.update_window(),
        }
    }

    fn status_bar(&self) -> El<'_> {
        let mut items: Vec<El<'_>> = Vec::new();
        let sep = || -> El<'_> { rule::vertical(1).into() };
        if let Some(log) = &self.core.log {
            items.push(label(tr!("status-backend", backend = backend_label(log.info.backend))));
            items.push(sep());
            let buffer = buffer_status(log);
            if !buffer.is_empty() {
                let hint = if log.offline { tr!("status-offline-hint") } else { tr!("status-rejected-hint") };
                items.push(tip(mouse_area(warn(buffer.join(" · "))).on_press(Message::Reconnect), hint));
                items.push(sep());
            }
            let profile = log.active_profile().map_or_else(|| tr!("value-none"), |p| p.name.clone());
            items.push(label(tr!("status-profile", profile = profile)));
            items.push(sep());
            let operator = log.session.operator().map_or_else(|| tr!("value-none"), str::to_owned);
            items.push(label(tr!("status-operator", operator = operator)));
            if log.session.multi_op() {
                items.push(strong(tr!("status-multi-op")));
            }
            if !self.settings.station_name.is_empty() {
                items.push(sep());
                items.push(label(tr!("status-station", station = self.settings.station_name.as_str())));
            }
            items.push(sep());
            items.push(label(tr!("status-qso-count", count = log.rows.len())));
            if self.sync.share.as_ref().is_some_and(|s| s.running.is_some()) {
                // Dopóki log jest udostępniony; kliknięcie pokazuje adres (add-log-sync-network).
                items.push(sep());
                let open = Message::Sync(crate::app::sync_app::Action::ShareWindow(true));
                items.push(tip(mouse_area(warn(tr!("status-sharing"))).on_press(open), tr!("status-sharing-hint")));
            }
            if let Some(contest) = &self.active_contest {
                items.push(sep());
                items.push(strong(contest.name.clone()));
            }
            items.push(sep());
        }
        if self.settings.rig.enabled {
            // Stan radia (rig-control, „Stan połączenia w pasku stanu”).
            items.push(match &self.rig_state {
                Some(s) => label(tr!("status-rig", freq = crate::fields::display_khz(s.freq_hz, crate::i18n::lang()))),
                None => warn(tr!("status-rig-none")),
            });
            items.push(sep());
        }
        if let Some((msg, err)) = &self.core.status {
            items.push(if *err { error(msg.clone()) } else { label(msg.clone()) });
        }
        if self.contest_picker.is_none() && !self.contest_catalog.errors.is_empty() {
            items.push(warn(self.contest_catalog.errors.join(" · ")));
        }
        container(row(items).spacing(8).align_y(Alignment::Center).height(Fill))
            .padding([4, 8])
            .width(Fill)
            .height(crate::app::STATUS_H)
            .clip(true)
            .style(|t: &Theme| container::Style {
                background: Some(t.extended_palette().background.weak.color.into()),
                ..Default::default()
            })
            .into()
    }

    // ---- Ekran startowy -----------------------------------------------------------------

    fn start_screen(&self) -> El<'_> {
        let start = &self.core.start;
        let mut col = column![text("OxiLog").size(26).font(bold())].spacing(8);
        if let Some(reason) = &start.reason {
            col = col.push(warn(reason.clone()));
        }
        let new_log = column![
            strong(tr!("start-new-log")),
            label(tr!("start-choose-backend")),
            radio(backend_label(Backend::Sqlite), Backend::Sqlite, start.backend, Message::StartBackend).size(14).text_size(SIZE),
            radio(backend_label(Backend::Postgres), Backend::Postgres, start.backend, Message::StartBackend).size(14).text_size(SIZE),
            btn(tr!("start-create-log"), start.backend.map(|_| Message::StartCreate)),
        ]
        .spacing(6);
        let mut existing = column![strong(tr!("start-existing-log")), btn(tr!("menu-open-log"), Some(Message::StartOpen))]
            .push(btn(tr!("menu-open-postgres"), Some(Message::Cmd(crate::state::Command::OpenPostgres))))
            .spacing(6);
        if let Some(last) = self.settings.last_log.as_ref().filter(|p| p.is_file()) {
            existing = existing.push(btn(tr!("start-open-last", path = last.display().to_string()), Some(Message::StartOpenLast)));
        }
        if let Some(last) = &self.settings.postgres {
            let ready = !self.core.log_change_pending();
            existing = existing.push(btn(tr!("start-open-last", path = last.title()), ready.then_some(Message::StartOpenPostgres)));
        }
        col.push(container(new_log).padding(10).width(Fill).style(container::bordered_box))
            .push(container(existing).padding(10).width(Fill).style(container::bordered_box))
            .max_width(640)
            .into()
    }

    /// Okno „Import ADIF” (add-adif-exchange D5): plik, liczba rekordów, Profil QSO, postęp, raport.
    fn adif_import_dialog<'a>(&'a self, import: &'a crate::adif_app::AdifImport) -> El<'a> {
        use crate::adif_app::ImportStage;
        let busy = import.busy();
        let close = (!busy).then_some(Message::AdifImportClose);
        let mut body = column![
            label(tr!("adif-import-file", file = import.file.as_str())),
        ]
        .spacing(10);
        let mut buttons = row![Space::new().width(Fill)].spacing(8);
        match &import.stage {
            ImportStage::Reading => body = body.push(label(tr!("adif-import-reading"))),
            ImportStage::Ready(adif) => {
                body = body.push(label(tr!("adif-import-records", count = adif.records.len())));
                use oxilog_core::ImportProfile;
                let mut profiles: Vec<Pick<ImportProfile>> = vec![pick(tr!("adif-import-auto"), ImportProfile::Auto)];
                profiles.extend(self.core.log.iter().flat_map(|l| &l.profiles).map(|p| pick(p.name.clone(), ImportProfile::Profile(p.id))));
                let selected = profiles.iter().find(|p| p.value == import.profile).cloned();
                let hint = match import.profile {
                    ImportProfile::Auto => tr!("adif-import-auto-hint"),
                    ImportProfile::Profile(_) => tr!("adif-import-hint"),
                };
                body = body
                    .push(labelled(tr!("adif-import-profile"), pick_list(profiles, selected, |p: Pick<ImportProfile>| Message::AdifProfile(p.value)).text_size(SIZE)))
                    .push(weak(hint));
                let ready = !adif.records.is_empty();
                buttons = buttons
                    .push(btn(tr!("edit-cancel"), close.clone()))
                    .push(btn(tr!("adif-import-start"), ready.then_some(Message::AdifImportStart)));
            }
            ImportStage::Running { adif, progress } => {
                let total = adif.records.len();
                let done = progress.load(std::sync::atomic::Ordering::Relaxed);
                body = body
                    .push(label(tr!("adif-import-running", done = done, total = total)))
                    .push(progress_bar(0.0..=100.0, crate::adif_app::percent(total, progress)).girth(8));
            }
            ImportStage::Done { lines, problems } => {
                let mut list = column![].spacing(4);
                for l in lines {
                    list = list.push(label(l.clone()));
                }
                body = body.push(container(vscroll(list).height(Length::Shrink)).max_height(320.0));
                buttons = buttons.push(problems_button(problems)).push(btn(tr!("report-close"), close.clone()));
            }
            ImportStage::Failed { error: e, problems } => {
                body = body.push(error(e.clone()));
                buttons = buttons.push(problems_button(problems)).push(btn(tr!("report-close"), close.clone()));
            }
        }
        body.push(buttons).into()
    }

    /// Okno „Eksport ADIF”: zakres, potem wybór pliku; postęp zapisu w tle.
    fn adif_export_dialog<'a>(&'a self, export: &'a crate::adif_app::AdifExport) -> El<'a> {
        use crate::adif_app::ExportScope;
        let Some(log) = &self.core.log else { return Space::new().into() };
        let running = export.running.as_ref();
        let close = running.is_none().then_some(Message::AdifExportClose);
        let mut body = column![].spacing(10);
        match running {
            None => {
                let choice = Some(export.scope);
                let visible = log.view.len();
                body = body
                    .push(radio(tr!("adif-export-all", count = log.rows.len()), ExportScope::All, choice, Message::AdifExportScope).size(14).text_size(SIZE))
                    .push(radio(tr!("adif-export-visible", count = visible), ExportScope::Visible, choice, Message::AdifExportScope).size(14).text_size(SIZE));
                let count = if export.scope == ExportScope::All { log.rows.len() } else { visible };
                body = body.push(
                    row![Space::new().width(Fill), btn(tr!("edit-cancel"), close), btn(tr!("adif-export-start"), (count > 0).then_some(Message::AdifExportChoose))]
                        .spacing(8),
                );
            }
            Some((total, progress)) => {
                let done = progress.load(std::sync::atomic::Ordering::Relaxed);
                body = body
                    .push(label(tr!("adif-export-running", done = done, total = *total)))
                    .push(progress_bar(0.0..=100.0, crate::adif_app::percent(*total, progress)).girth(8));
            }
        }
        body.into()
    }

    /// Okno „Eksport SOTA CSV”: zakres, potem wybór pliku (add-sota-csv-export).
    fn sota_export_dialog<'a>(&'a self, d: &'a crate::sota_app::SotaDialog) -> El<'a> {
        use crate::adif_app::ExportScope;
        let Some(log) = &self.core.log else { return Space::new().into() };
        let close = (!d.running).then_some(Message::SotaExportClose);
        let choice = Some(d.scope);
        let visible = log.view.len();
        let count = if d.scope == ExportScope::All { log.rows.len() } else { visible };
        column![
            radio(tr!("adif-export-all", count = log.rows.len()), ExportScope::All, choice, Message::SotaExportScope).size(14).text_size(SIZE),
            radio(tr!("adif-export-visible", count = visible), ExportScope::Visible, choice, Message::SotaExportScope).size(14).text_size(SIZE),
            weak(tr!("sota-export-note")),
            row![
                Space::new().width(Fill),
                btn(tr!("edit-cancel"), close),
                btn(tr!("sota-export-save"), (count > 0 && !d.running).then_some(Message::SotaExportChoose))
            ]
            .spacing(8),
        ]
        .spacing(10)
        .into()
    }

    /// Okno Spot (add-cluster-spotting D5): dane spotu, bieżący serwer i zgłaszający.
    fn spot_dialog<'a>(&'a self, d: &'a SpotDialog) -> El<'a> {
        let wrong = d.line().err();
        let field = |field: SpotField, error: SpotError, value: &'a str, width: f32| {
            let input = input("", value, width, move |v| Message::SpotEdit(field, v)).on_submit(Message::SpotSend);
            if wrong == Some(error) { input.style(style::field_error) } else { input }
        };
        let mut col = column![
            row![
                stacked(field_label(oxilog_core::field::CALL), field(SpotField::Call, SpotError::Call, &d.call, 150.0)),
                stacked(tr!("entry-freq"), field(SpotField::Freq, SpotError::Freq, &d.freq, 100.0)),
            ]
            .spacing(10),
            stacked(tr!("cluster-col-comment"), field(SpotField::Comment, SpotError::Comment, &d.comment, 0.0).id(SPOT_COMMENT_ID).width(Fill)),
        ]
        .spacing(10);
        col = col.push(match self.spot_server() {
            Some(s) => {
                let spotter = self.clusters.get(&s.id).map(|c| c.target.login.as_str()).unwrap_or_default();
                label(tr!("spot-target", server = s.label(), spotter = spotter))
            }
            None => warn(tr!("spot-no-server")),
        });
        if let Some(e) = &d.error {
            col = col.push(error(e.clone()));
        }
        if let Some(wrong) = wrong {
            col = col.push(warn(match wrong {
                SpotError::Call => tr!("spot-wrong-call"),
                SpotError::Freq => tr!("spot-wrong-freq"),
                SpotError::Comment => tr!("spot-wrong-comment"),
            }));
        }
        col.push(
            row![
                Space::new().width(Fill),
                btn(tr!("edit-cancel"), Some(Message::SpotClose)),
                btn(tr!("spot-send"), self.spot_ready().then_some(Message::SpotSend)),
            ]
            .spacing(8),
        )
        .into()
    }

    /// Przycisk Spot w New QSO; bez serwera nieaktywny, z przyczyną w dymku.
    fn spot_button(&self) -> El<'_> {
        if self.spot_server().is_some() {
            btn(tr!("entry-spot"), Some(Message::Cmd(crate::state::Command::SendSpot))).into()
        } else {
            tip(btn(tr!("entry-spot"), None), tr!("spot-no-server"))
        }
    }

    /// Raport z polecenia: tytuł, wiersze i zamknięcie (Esc też zamyka).
    fn report<'a>(&self, report: &'a crate::problems::Report) -> El<'a> {
        let crate::problems::Report { lines, problems, .. } = report;
        let mut body = column![].spacing(4);
        for l in lines {
            body = body.push(label(l.clone()));
        }
        column![
            // Długi raport przewija się sam, a przyciski pod nim zostają widoczne.
            container(vscroll(body).height(iced::Length::Shrink)).max_height((self.dialog_room() - 120.0).max(60.0)),
            row![problems_button(problems), btn(tr!("report-close"), Some(Message::ReportClose))].spacing(8),
        ]
        .spacing(8)
        .into()
    }

    /// Okno „Problematyczne wpisy”: tekst ADIF tylko do odczytu, kopiowanie i zapis.
    fn problems_dialog<'a>(&self, view: &'a crate::problems::ProblemsView) -> El<'a> {
        use crate::problems::{Action, EDITOR_ID, SHOWN};
        let field = text_editor(&view.content)
            .id(EDITOR_ID)
            .font(iced::Font::MONOSPACE)
            .size(12)
            .height(Fill)
            .on_action(|a| Message::Problems(Action::Editor(a)));
        let mut body = column![field].spacing(8);
        if view.problems.len() > SHOWN {
            body = body.push(weak(tr!("report-qsl-more", count = view.problems.len() - SHOWN)));
        }
        if let Some(message) = &view.error {
            body = body.push(error(message.clone()));
        }
        let ready = |a| (!view.busy).then_some(Message::Problems(a));
        body = body.push(
            row![
                btn(tr!("problems-copy"), ready(Action::Copy)),
                btn(tr!("problems-save"), ready(Action::Save)),
                Space::new().width(Fill),
                btn(tr!("report-close"), Some(Message::Problems(Action::Close))),
            ]
            .spacing(8),
        );
        body.into()
    }

    fn log_info(&self) -> El<'_> {
        let Some(log) = &self.core.log else { return Space::new().into() };
        let line = |k: &str, v: String| row![container(label(tr!(k))).width(140), label(v)].spacing(8);
        let mut body = column![line("log-info-backend", backend_label(log.info.backend))];
        for (key, value) in log_place(&log.info.location) {
            body = body.push(line(key, value));
        }
        body.push(line("log-info-created", log.info.created_at.clone()))
            .push(line("log-info-id", log.info.log_id.to_string()))
            .spacing(8)
            .into()
    }

    // ---- Ustawienia -------------------------------------------------------------------------

    fn settings_contents(&self) -> El<'_> {
        let tabs = row([
            (SettingsTab::General, "settings-tab-general"),
            (SettingsTab::Profiles, "settings-tab-profiles"),
            (SettingsTab::Radio, "settings-tab-radio"),
            (SettingsTab::Cluster, "settings-tab-cluster"),
            (SettingsTab::Bands, "settings-tab-bands"),
            (SettingsTab::Messages, "settings-tab-messages"),
            (SettingsTab::Services, "settings-tab-services"),
        ]
        .into_iter()
        .map(|(tab, key)| {
            let selected = self.settings_tab == tab;
            let name = text(tr!(key)).size(SIZE).wrapping(text::Wrapping::None).style(if selected { text::primary } else { text::default });
            let line = container(Space::new().width(Fill).height(TAB_LINE_H)).style(move |t: &Theme| match selected {
                true => container::background(t.palette().primary),
                false => container::Style::default(),
            });
            // Szerokość kreski wyznacza nazwa, a nie dostępne miejsce.
            column![button(name).padding([4, 10]).style(button::text).on_press(Message::SettingsTab(tab)), line].width(Length::Shrink).into()
        }));
        // Rząd się nie zawija; pasek przewijania ma własne miejsce pod zakładkami (D1).
        let bar = scrollable::Scrollbar::new().width(4).scroller_width(4).spacing(0);
        let tabs = scrollable(tabs).id(SETTINGS_TABS_ID).direction(scrollable::Direction::Horizontal(bar)).width(Fill);
        let body: El<'_> = match self.settings_tab {
            // Lista i pola przewijają się osobno, a przyciski są zawsze widoczne (D4).
            SettingsTab::Profiles => container(self.profiles_tab()).height(Fill).into(),
            SettingsTab::Cluster => container(self.cluster_tab()).height(Fill).into(),
            SettingsTab::General => settings_scroll(self.general_tab()),
            SettingsTab::Radio => settings_scroll(self.radio_tab()),
            SettingsTab::Bands => settings_scroll(self.bands_tab()),
            SettingsTab::Messages => settings_scroll(self.messages_tab()),
            SettingsTab::Services => settings_scroll(self.services_tab()),
        };
        column![column![tabs, rule::horizontal(1)], body].spacing(8).into()
    }

    /// Karta Pasma i emisje: niskie emisje nad tabelą granic (reorganize-settings-tabs D2).
    fn bands_tab(&self) -> El<'_> {
        column![weak(tr!("settings-local-note")), self.modes_section(), rule::horizontal(1), self.limits_section()].spacing(8).into()
    }

    /// Emisje (add-bandmap-mode-filter D5): te na liście New QSO w zawodach bez podanych emisji, w grupach.
    fn modes_section(&self) -> El<'_> {
        use oxilog_core::band::{MODES, ModeGroup, mode_group};
        let mut col = column![weak(tr!("settings-modes-note"))].spacing(6);
        for (group, title) in [
            (ModeGroup::Cw, tr!("dxcc-group-cw")),
            (ModeGroup::Phone, tr!("dxcc-group-phone")),
            (ModeGroup::Digital, tr!("dxcc-group-digital")),
        ] {
            let boxes = MODES.into_iter().filter(|m| mode_group(m) == Some(group)).map(|mode| {
                checkbox(self.settings.modes.contains(mode))
                    .label(mode)
                    .on_toggle(move |on| Message::ShowMode(mode, on))
                    .style(style::check)
                    .size(14)
                    .text_size(SIZE)
                    .width(90)
                    .into()
            });
            col = col.push(strong(title)).push(row(boxes).spacing(6).wrap());
        }
        col.into()
    }

    /// Tabela (add-band-segments D10): granice pasm i segmentów w kHz.
    fn limits_section(&self) -> El<'_> {
        const BAND_W: f32 = 55.0;
        const FIELD_W: f32 = 95.0;
        let titles = [tr!("qrg-start"), tr!("qrg-cw-end"), tr!("qrg-digital-end"), tr!("qrg-end")];
        let header = titles.into_iter().map(|t| container(strong(t)).width(FIELD_W).into());
        let mut col = column![
            weak(tr!("qrg-note")),
            row![container(strong(tr!("qrg-band"))).width(BAND_W)].extend(header).spacing(6).align_y(Alignment::End),
        ]
        .spacing(6);
        for (band, _) in oxilog_core::segments::DEFAULTS {
            let error = self.qrg_error(band);
            let bad = error.as_ref().map(|(i, _)| *i);
            let fields = self.qrg_texts(band).into_iter().enumerate().map(|(i, value)| {
                let field = input("", &value, FIELD_W, move |v| Message::QrgField(band, i, v));
                if bad == Some(i) { field.style(style::field_error).into() } else { field.into() }
            });
            col = col.push(row![container(label(band)).width(BAND_W)].extend(fields).spacing(6).align_y(Alignment::Center));
            if let Some((_, text)) = error {
                col = col.push(self::error(text));
            }
        }
        col.push(btn(tr!("qrg-reset"), self.qrg_changed().then_some(Message::QrgReset))).into()
    }

    fn messages_tab(&self) -> El<'_> {
        use oxilog_core::entry_messages::OperatingMode;
        let mut body = column![].spacing(6);
        for (mode, title) in [(OperatingMode::Run, "Run"), (OperatingMode::SearchAndPounce, "S&P")] {
            body = body.push(strong(title));
            for (index, message) in self.settings.messages.bank(mode).iter().enumerate() {
                body = body.push(row![
                    text(format!("F{}", index + 1)).width(30),
                    input(&tr!("cw-message-label"), &message.label, 95.0, move |v| Message::EditCwTemplate(mode, index, true, v)),
                    input(&tr!("cw-message-text"), &message.text, 310.0, move |v| Message::EditCwTemplate(mode, index, false, v)).id(macro_text_id(mode, index)),
                ].spacing(6).align_y(Alignment::Center));
            }
        }
        body.into()
    }

    fn general_tab(&self) -> El<'_> {
        let lang = Some(self.settings.lang());
        let mode = Some(self.ws.mode());
        let mut col = column![weak(tr!("settings-local-note")), strong(tr!("settings-language"))].spacing(6);
        for l in Lang::ALL {
            col = col.push(radio(l.native_name(), l, lang, Message::Lang).size(14).text_size(SIZE));
        }
        col = col.push(strong(tr!("settings-window-mode")))
            .push(radio(tr!("settings-mode-single"), WindowMode::Single, mode, Message::Mode).size(14).text_size(SIZE))
            .push(radio(tr!("settings-mode-multi"), WindowMode::Multi, mode, Message::Mode).size(14).text_size(SIZE))
            .push(strong(tr!("settings-station")))
            .push(labelled(
                tr!("settings-station-name"),
                input(&tr!("settings-station-name-hint"), &self.station_name_edit, 200.0, Message::StationName),
            ));
        if let Some(e) = self.station_name_error() {
            col = col.push(error(e));
        }
        col.push(weak(tr!("settings-station-name-note")))
            .push(checkbox(self.settings.multi_op).label(tr!("settings-multi-op")).on_toggle(Message::MultiOp).style(style::check).size(14).text_size(SIZE))
            .push(strong(tr!("settings-internet")))
            .push(checkbox(self.settings.internet).label(tr!("settings-internet-connect")).on_toggle(Message::Internet).style(style::check).size(14).text_size(SIZE))
            .push(weak(tr!("settings-internet-note")))
            .push(self.wsjtx_settings())
            .into()
    }

    /// Karta Serwisy (add-callbook-lookup D5): sekcja z przełącznikiem, loginem i hasłem dla
    /// każdego serwisu z danymi logowania. Działa bez otwartego logu, zmiany działają od razu.
    fn services_tab(&self) -> El<'_> {
        use crate::services::ServiceId;
        use crate::state::LoginEdit;
        let mut col = column![weak(tr!("settings-local-note"))].spacing(6);
        if !self.settings.internet {
            col = col.push(error(tr!("service-offline")));
        }
        for &id in ServiceId::ALL {
            let Some(login) = id.login(&self.settings) else { continue };
            col = col.push(rule::horizontal(1)).push(strong(id.name().to_owned())).push(
                checkbox(login.enabled)
                    .label(tr!("settings-service-enabled"))
                    .on_toggle(move |on| Message::ServiceLogin(id, LoginEdit::Enabled(on)))
                    .style(style::check)
                    .size(14)
                    .text_size(SIZE),
            );
            col = col.push(labelled(
                tr!("settings-service-login"),
                input("", &login.login, 200.0, move |v| Message::ServiceLogin(id, LoginEdit::Login(v))),
            ));
            col = col.push(secret_field(tr!("settings-service-password"), &login.password, move |v| {
                Message::ServiceLogin(id, LoginEdit::Password(crate::secret::Secret::new(v)))
            }));
            if id == ServiceId::Qrz {
                col = col.push(weak(tr!("settings-qrz-subscription")));
            }
            if id == ServiceId::Eqsl {
                col = col
                    .push(labelled(
                        tr!("settings-eqsl-nickname"),
                        input("", &self.settings.services.eqsl.qth_nickname, 200.0, Message::EqslNickname),
                    ))
                    .push(weak(tr!("settings-eqsl-note")));
            }
            if id == ServiceId::Lotw {
                col = col.push(self.lotw_section());
            }
        }
        col.push(rule::horizontal(1)).push(self.clublog_section()).into()
    }

    /// Dalsza część sekcji LoTW (add-lotw-sync 3.1): katalog TQSL, stan TQSL, lokalizacja
    /// stacji z TQSL i hasło klucza prywatnego.
    fn lotw_section(&self) -> El<'_> {
        use crate::state::LotwEdit;
        let l = &self.settings.services.lotw;
        let dir = l.tqsl_dir.as_ref().map_or_else(|| tr!("settings-lotw-tqsl-dir-auto"), |d| d.display().to_string());
        let mut dir_row = row![label(tr!("settings-lotw-tqsl-dir")), text(dir).size(SIZE), btn(tr!("settings-lotw-tqsl-dir-pick"), Some(Message::LotwEdit(LotwEdit::PickTqslDir)))]
            .spacing(6)
            .align_y(Alignment::Center);
        if l.tqsl_dir.is_some() {
            dir_row = dir_row.push(btn(tr!("settings-lotw-tqsl-dir-clear"), Some(Message::LotwEdit(LotwEdit::TqslDir(None)))));
        }
        let mut col = column![weak(tr!("settings-lotw-login-note")), dir_row].spacing(6);
        let Some(probe) = &self.tqsl else {
            return col.push(weak(tr!("settings-lotw-checking"))).into();
        };
        if let Ok(t) = &probe.tqsl {
            col = col.push(weak(tr!("settings-lotw-tqsl-found", version = t.version().to_owned(), path = t.path().display().to_string())));
        }
        // Lista tylko do odczytu: lokalizację do QSO program dobiera sam (add-lotw-sync D8).
        if !probe.locations.is_empty() && probe.tqsl.is_ok() {
            col = col.push(strong(tr!("settings-lotw-locations")));
            col = col.push(locations_table(&probe.locations));
            col = col.push(weak(tr!("settings-lotw-locations-note")));
        }
        if let Some(why) = probe.status().describe() {
            col = col.push(error(why));
        }
        if let Some(e) = &probe.data_error {
            col = col.push(error(tr!("settings-lotw-data-error", error = e.clone())));
        }
        col.push(secret_field(tr!("settings-lotw-key-password"), &l.key_password, |v| Message::LotwEdit(LotwEdit::KeyPassword(crate::secret::Secret::new(v)))))
            .push(weak(tr!("settings-lotw-key-password-note")))
            .into()
    }

    /// Sekcja Club Log (add-clublog-upload 1.1): przełącznik i token API, ze wskazaniem braku
    /// tokenu. Znak logu Club Log to znak stacji każdego QSO (design D8).
    fn clublog_section(&self) -> El<'_> {
        use crate::secret::Secret;
        use crate::state::ClubLogEdit;
        let c = &self.settings.services.clublog;
        let mut col = column![
            strong("Club Log".to_owned()),
            checkbox(c.enabled)
                .label(tr!("settings-service-enabled"))
                .on_toggle(|on| Message::ClubLogEdit(ClubLogEdit::Enabled(on)))
                .style(style::check)
                .size(14)
                .text_size(SIZE),
            secret_field(tr!("settings-clublog-token"), &c.token, |v| Message::ClubLogEdit(ClubLogEdit::Token(Secret::new(v)))),
            weak(tr!("settings-clublog-token-note")),
            weak(tr!("settings-clublog-calls-note")),
        ]
        .spacing(6);
        if c.enabled && !c.has_token() {
            col = col.push(error(tr!("settings-clublog-no-token")));
        }
        col.push(weak(tr!("settings-clublog-changes-note"))).into()
    }

    /// Karta CAT (simplify-cat-and-services-settings D1): sposób sterowania i jego parametry.
    /// Zmiany działają od razu.
    fn radio_tab(&self) -> El<'_> {
        use crate::rig::{RigConnection, RigSettings};
        let rig = &self.settings.rig;
        let control = rig.enabled.then_some(rig.connection);
        let choice = |name: String, value| radio(name, value, Some(control), Message::RigControl).size(14).text_size(SIZE);
        let mut col = column![
            weak(tr!("settings-local-note")),
            strong(tr!("settings-rig-connection")),
            choice(tr!("settings-rig-off"), None),
            choice(tr!("settings-rig-via-rigctld"), Some(RigConnection::Rigctld)),
        ]
        .spacing(6);
        // Bez biblioteki połączenia bezpośredniego nie da się wybrać; zostaje zaznaczone, gdy było
        // włączone wcześniej.
        let direct = Some(RigConnection::Direct);
        match crate::hamlib::library() {
            Ok(lib) => {
                col = col.push(choice(tr!("settings-rig-direct"), direct));
                col = col.push(weak(tr!("settings-rig-direct-note", version = lib.version.clone())));
            }
            Err(why) => {
                col = if control == direct { col.push(choice(tr!("settings-rig-direct"), direct)) } else { col.push(weak(tr!("settings-rig-direct"))) };
                col = col.push(error(why.describe()));
            }
        }
        let Some(connection) = control else { return col.into() };
        col = col.push(rule::horizontal(1));
        match connection {
            RigConnection::Rigctld => {
                col = col.push(weak(tr!("settings-rig-note")));
                col = col.push(labelled(tr!("settings-rig-host"), input("localhost", &rig.host, 200.0, Message::RigHost)));
                col = col.push(labelled(tr!("settings-rig-port"), input("4532", &self.rig_port_edit, 80.0, Message::RigPort)));
                if self.rig_port_edit.trim().parse::<u16>().ok().filter(|p| *p > 0).is_none() {
                    col = col.push(error(tr!("settings-rig-port-invalid")));
                }
                col = col.push(checkbox(rig.rigctld_no_cache).label(tr!("settings-rig-no-cache")).on_toggle(Message::RigNoCache).style(style::check).size(14).text_size(SIZE));
                col = col.push(weak(tr!("settings-rig-no-cache-note")));
            }
            RigConnection::Direct => col = col.push(self.rig_direct_fields()),
        }
        col = col.push(labelled(tr!("settings-rig-poll"), input("500", &self.rig_poll_edit, 80.0, Message::RigPoll).on_submit(Message::RigPollCommit)));
        let range = RigSettings::POLL_MIN..=RigSettings::POLL_MAX;
        match self.rig_poll_edit.trim().parse::<u64>() {
            Ok(ms) if range.contains(&ms) => {}
            Ok(ms) => col = col.push(warn(tr!("settings-rig-poll-clamped", value = ms.clamp(*range.start(), *range.end()), min = *range.start(), max = *range.end()))),
            Err(_) => col = col.push(error(tr!("settings-rig-poll-invalid", min = *range.start(), max = *range.end()))),
        }
        col.into()
    }

    /// Pola połączenia bezpośredniego: model z wyszukiwaniem, urządzenie, prędkość (D5).
    fn rig_direct_fields(&self) -> El<'_> {
        use crate::rig::RigSettings;
        let rig = &self.settings.rig;
        let mut col = column![weak(tr!("settings-rig-direct-busy-note")), labelled(tr!("settings-rig-model"), self.rig_model_field())].spacing(6);
        if self.rig_models.as_ref().is_some_and(|m| crate::hamlib::filter_models(m.list, &self.rig_model_query).is_empty()) {
            col = col.push(weak(tr!("settings-rig-model-nothing")));
        } else if rig.waits_for_model() {
            col = col.push(warn(tr!("settings-rig-model-choose")));
        }
        col = col.push(labelled(tr!("settings-rig-device"), input(crate::hamlib::port_example(), &rig.device, 260.0, Message::RigDevice)));
        col = col.push(weak(tr!("settings-rig-device-note")));
        let mut ports = row![].spacing(4).align_y(Alignment::Center);
        for p in &self.rig_ports {
            ports = ports.push(btn(p.clone(), Some(Message::RigDevice(p.clone()))).style(rounded(button::secondary)));
        }
        ports = ports.push(btn(tr!("settings-rig-ports-refresh"), Some(Message::RigPorts)).style(rounded(button::secondary)));
        col = col.push(ports.wrap());
        let mut speeds = vec![pick(tr!("settings-rig-speed-default"), None)];
        speeds.extend(RigSettings::SPEEDS.iter().map(|s| pick(s.to_string(), Some(*s))));
        let selected = speeds.iter().find(|p| p.value == rig.speed).cloned();
        col = col.push(labelled(tr!("settings-rig-speed"), pick_list(speeds, selected, |p: Pick<Option<u32>>| Message::RigSpeed(p.value)).style(style::pick).text_size(SIZE)));
        col.into()
    }

    /// Wybrany model radia; numer, którego biblioteka nie zna, zostaje numerem.
    pub(crate) fn rig_model_shown(&self) -> Option<Pick<u32>> {
        let number = self.settings.rig.model?;
        let known = self.rig_models.as_ref().and_then(|m| m.list.iter().find(|m| m.number == number));
        Some(pick(known.map_or_else(|| number.to_string(), crate::hamlib::Model::label), number))
    }

    /// Pole modelu radia: lista wszystkich modeli Hamlib, którą zawęża wpisywany tekst
    /// (improve-cluster-and-radio-settings D3). Bez biblioteki tylko do odczytu.
    fn rig_model_field(&self) -> El<'_> {
        use iced::advanced::text::Renderer;
        /// Najwięcej pozycji widocznych bez przewijania.
        const ROWS: usize = 10;
        const PAD: f32 = 4.0;
        let shown = self.rig_model_shown();
        let Some(models) = &self.rig_models else {
            let value = shown.map(|p| p.to_string()).unwrap_or_default();
            return text_input("", &value).width(RIG_MODEL_W).size(SIZE).padding(PAD).style(style::field).into();
        };
        let found = crate::hamlib::filter_models(models.list, &self.rig_model_query).len();
        let line = f32::from(text::LineHeight::default().to_absolute(SIZE.into())) + 2.0 * PAD;
        let icon = text_input::Icon {
            font: iced::Renderer::ICON_FONT,
            code_point: iced::Renderer::ARROW_DOWN_ICON,
            size: None,
            spacing: 6.0,
            side: text_input::Side::Right,
        };
        combo_box(&models.state, &tr!("settings-rig-model-search-hint"), shown.as_ref(), |p: Pick<u32>| Message::RigModel(p.value))
            .on_open(Message::RigModelOpen)
            .on_input(Message::RigModelQuery)
            .on_close(Message::RigModelClose)
            .icon(icon)
            .width(RIG_MODEL_W)
            .size(SIZE)
            .padding(PAD)
            .menu_height(line * found.min(ROWS) as f32)
            .input_style(style::field)
            .into()
    }

    /// Karta Profile QSO: lista po lewej, pola pokazanego profilu po prawej (reorganize-settings-tabs D4).
    fn profiles_tab(&self) -> El<'_> {
        let Some(log) = &self.core.log else { return label(tr!("settings-profiles-need-log")) };
        let active = log.session.active_profile();
        let shown = log.editor.as_ref().and_then(|ed| ed.id);
        let mut list = column![].spacing(4);
        if log.profiles_loaded && log.profiles.is_empty() {
            list = list.push(label(tr!("profiles-create-first")));
        } else if log.profiles_loaded && active.is_none() {
            list = list.push(warn(tr!("profiles-choose-active")));
        }
        for p in &log.profiles {
            let mut name = row![container(Ellipsis::new(p.name.clone(), SIZE)).width(Fill)].spacing(4);
            if p.locked {
                name = name.push(tip(label("🔒"), tr!("profiles-locked")));
            }
            let call = Ellipsis::new(p.station.text("station_call").unwrap_or_default(), SIZE);
            let style = if shown == Some(p.id) { style::selected_item } else { button::text };
            let open = button(column![name, call]).padding([2, 6]).width(Fill).style(style).on_press(Message::ShowProfile(p.id));
            let choose = tip(radio("", p.id, active, Message::Activate).size(14).spacing(0), tr!("profiles-active-hint"));
            list = list.push(row![choose, open].spacing(4).align_y(Alignment::Center));
        }
        let list = column![
            btn(tr!("profiles-new"), (!self.offline()).then_some(Message::NewProfile)).width(Fill),
            vscroll(list).id(PROFILE_LIST_ID).height(Fill),
        ]
        .spacing(8)
        .width(crate::table::font_width(PROFILE_LIST_W));
        let fields = log.editor.as_ref().map_or_else(|| Space::new().into(), |ed| self.profile_fields(ed));
        row![list, rule::vertical(1), container(fields).width(Fill).height(Fill)].spacing(8).into()
    }

    /// Okna dialogowe otwierane z karty Profile QSO, nad oknem z Ustawieniami.
    fn settings_dialogs<'a>(&'a self, base: El<'a>) -> El<'a> {
        let log = self.core.log.as_ref();
        let delete = log.and_then(|l| l.delete.as_ref()).map(|d| {
            let count: El<'_> = match d.qso_count {
                None => label("…"),
                Some(n) => label(tr!("delete-linked", count = n)),
            };
            column![
                text(tr!("delete-title", name = d.name.as_str())).size(17).font(bold()),
                count,
                btn(tr!("delete-with-qsos"), Some(Message::DelWith)),
                btn(tr!("delete-keep-qsos"), Some(Message::DelKeep)),
                btn(tr!("button-cancel"), Some(Message::DelCancel)),
            ]
            .spacing(8)
            .into()
        });
        let mut view = modal(base, delete, 380.0);
        let confirm = log.and_then(|l| l.confirm.as_ref()).map(|c| {
            column![
                text(tr!("confirm-title")).size(17).font(bold()),
                label(c.message.clone()),
                row![btn(tr!("button-confirm"), Some(Message::ConfirmYes)), btn(tr!("button-cancel"), Some(Message::ConfirmNo))]
                    .spacing(8),
            ]
            .spacing(8)
            .into()
        });
        view = modal(view, confirm, 420.0);
        let discard = log.filter(|l| l.discard.is_some()).and_then(|l| l.editor.as_ref()).map(|ed| {
            let title = match ed.id {
                Some(_) => tr!("profile-discard", name = ed.saved_name()),
                None => tr!("profile-discard-new"),
            };
            column![
                text(title).size(17).font(bold()),
                row![btn(tr!("button-yes"), Some(Message::DiscardYes)), btn(tr!("button-no"), Some(Message::DiscardNo))].spacing(8),
            ]
            .spacing(8)
            .into()
        });
        modal(view, discard, 420.0)
    }

    /// Pola pokazanego profilu i przyciski pod nimi, widoczne bez przewijania.
    fn profile_fields<'a>(&'a self, ed: &'a crate::state::ProfileEditor) -> El<'a> {
        let offline = self.offline();
        let line = |name: String, value: &str, on_input: Box<dyn Fn(String) -> Message>| {
            let mut field = text_input("", value).width(Fill).size(SIZE).padding(4).style(style::field);
            if !ed.locked && !offline {
                field = field.on_input(on_input);
            }
            row![container(label(name)).width(STATION_LABEL_WIDTH), field].spacing(6).align_y(Alignment::Center)
        };
        let name = format!("{} *", field_label(oxilog_core::field::PROFILE_NAME));
        let mut fields = column![line(name, &ed.name, Box::new(Message::EdName))].spacing(4);
        for f in STATION_FIELDS {
            let col = f.column;
            let name = if col == "station_call" { format!("{} *", field_label(col)) } else { field_label(col) };
            fields = fields.push(line(name, &ed.fields[col], Box::new(move |s| Message::EdField(col, s))));
        }
        let mut col = column![].spacing(8);
        if ed.id.is_none() {
            col = col.push(strong(tr!("profiles-new")));
        }
        if ed.locked {
            col = col.push(warn(tr!("profile-editor-locked")));
        }
        if offline {
            col = col.push(warn(tr!("profile-editor-offline")));
        }
        col = col.push(vscroll(fields).id(PROFILE_FIELDS_ID).height(Fill));
        if let Some(err) = &ed.error {
            col = col.push(error(err.clone()));
        }
        let mut buttons = row![btn(tr!("button-save"), (!ed.locked && !offline).then_some(Message::EdSave))].spacing(6);
        if ed.id.is_some() {
            // Blokada i przywracanie działają na zapisanym profilu (D6).
            let saved = !ed.changed() && !offline;
            let lock_text = if ed.locked { tr!("profile-unlock") } else { tr!("profile-lock") };
            buttons = buttons
                .push(btn(lock_text, saved.then_some(Message::EdLock)))
                .push(btn(tr!("profile-restore"), (saved && !ed.locked).then_some(Message::EdRestore)))
                .push(btn(tr!("profile-delete"), (!ed.locked && !offline).then_some(Message::EdDelete)));
        }
        col.push(rule::horizontal(1)).push(buttons.wrap()).into()
    }

    // ---- Wpis QSO -----------------------------------------------------------------------------

    /// Wybór czasu QSO w układzie Standard (add-manual-qso-time D5).
    fn entry_time_row<'a>(&self, e: &'a crate::state::Entry) -> El<'a> {
        use crate::state::TimeField;
        let now = checkbox(e.manual_time.is_none()).label(tr!("entry-time-now")).on_toggle(Message::EntryTimeNow).style(style::check).size(14).text_size(SIZE);
        let mut line = row![now].spacing(10).align_y(Alignment::Center);
        match &e.manual_time {
            None => {
                let now = oxilog_core::time::now_utc();
                line = line.push(label(format!("{} {} UTC", &now[..10], &now[11..19])));
            }
            Some(manual) => {
                for (field, value, width) in [(TimeField::Date, &manual.date, 90.0), (TimeField::Time, &manual.time, 70.0)] {
                    let input = input("", value, width, move |s| Message::Entry(EntryField::QsoTime(field), s)).on_submit(Message::EntrySubmit);
                    line = line.push(if manual.bad == Some(field) { input.style(style::field_error) } else { input });
                }
                line = line.push(label("UTC".to_owned())).push(warn(tr!("entry-manual-time")));
            }
        }
        line.wrap().into()
    }

    fn entry_panel(&self) -> El<'_> {
        let Some(log) = &self.core.log else { return Space::new().into() };
        let e = &log.entry;
        let active = log.session.active_profile();
        let options: Vec<Pick<Uuid>> = log.profiles.iter().map(|p| pick(p.name.clone(), p.id)).collect();
        let selected = options.iter().find(|p| Some(p.value) == active).cloned();
        let mut profile_row = row![
            label(tr!("entry-profile")),
            pick_list(options, selected, |p: Pick<Uuid>| Message::PickProfile(p.value))
                .placeholder(tr!("entry-no-profile"))
                .style(style::pick)
                .width(220)
                .text_size(SIZE),
        ]
        .spacing(6)
        .align_y(Alignment::Center);
        if active.is_none() {
            profile_row = profile_row.push(warn(tr!("entry-no-profile-hint"))).push(btn(tr!("entry-choose-profile"), Some(Message::ShowProfiles)));
        }
        let submit = if self.active_contest.is_some() { Message::ContestEnter } else { Message::EntrySubmit };
        let field = |name: String, value: &str, width: f32, f: EntryField| {
            labelled(name, input("", value, width, move |s| Message::Entry(f, s)).on_submit(submit.clone()))
        };
        let call = input("", &e.call, 110.0, |s| Message::Entry(EntryField::Call, s)).id(CALL_ID).on_submit(submit.clone());
        let mut call_field = row![labelled(field_label(oxilog_core::field::CALL), call)].spacing(4);
        if e.duplicate {
            call_field = call_field.push(warn(tr!("entry-duplicate")));
        }
        if self.active_contest.is_some() {
            use oxilog_core::entry_messages::OperatingMode;
            // Nagłówek: Profil QSO po lewej, trasa do korespondenta po prawej (SP, LP, km).
            let route = self.contest_route();
            let profile_row = row![
                label(tr!("status-profile", profile = active.map(|id| log.profile_name(id)).unwrap_or_default())),
                Space::new().width(Fill),
                label(route.unwrap_or_default()),
            ]
            .align_y(Alignment::Center);
            // Czerwona ramka błędnego pola (highlight-contest-entry-errors D5).
            let framed = |field: ContestField, input: text_input::TextInput<'static, Message>| {
                if self.contest_field_marked(field) { input.style(style::field_error) } else { input }
            };
            // Drugi wiersz: znak, RST nadany, grupa nadawana, RST odebrany, grupa odebrana.
            let has_rst = |sent| self.contest_fields(sent).iter().any(|f| matches!(f, oxilog_core::contest::Field::Rst));
            let group_hint = |sent| {
                crate::contest_entry::components(self.contest_fields(sent)).iter().map(|f| contest_field_label(f.name())).collect::<Vec<_>>().join(" ")
            };
            // Podpisy nad polami; ostrzeżenie o duplikacie obok pola znaku.
            let call = input("", &e.call, 110.0, |s| Message::Entry(EntryField::Call, s)).id(CALL_ID).on_submit(Message::ContestEnter);
            let call = framed(ContestField::Call, call);
            let mut call_input = row![call].spacing(4).align_y(Alignment::Center);
            if e.duplicate {
                call_input = call_input.push(warn(tr!("entry-duplicate")));
            }
            let mut line = row![stacked(field_label(oxilog_core::field::CALL), call_input)].spacing(10);
            if has_rst(true) {
                line = line.push(stacked(tr!("entry-rst-sent"), framed(ContestField::RstSent, input("", &e.rst_sent, 40.0, |s| Message::Entry(EntryField::RstSent, s))
                    .id(crate::app::SENT_RST_ID).on_submit(Message::ContestEnter))));
            }
            let sent_hint = group_hint(true);
            if !sent_hint.is_empty() {
                let text = self.contest_group_text(true);
                line = line.push(stacked(tr!("contest-group-sent"), framed(ContestField::GroupSent, input(&sent_hint, &text, 140.0, |value| Message::ContestGroup { sent: true, value })
                    .id(crate::app::SENT_GROUP_ID).on_submit(Message::ContestEnter))));
            }
            if has_rst(false) {
                line = line.push(stacked(tr!("entry-rst-rcvd"), framed(ContestField::RstRcvd, input("", &e.rst_rcvd, 40.0, |s| Message::Entry(EntryField::RstRcvd, s))
                    .id(RECEIVED_RST_ID).on_submit(Message::ContestEnter))));
            }
            let rcvd_hint = group_hint(false);
            if !rcvd_hint.is_empty() {
                let text = self.contest_group_text(false);
                line = line.push(stacked(tr!("contest-group-rcvd"), framed(ContestField::GroupRcvd, input(&rcvd_hint, &text, 140.0, |value| Message::ContestGroup { sent: false, value })
                    .id(crate::app::RECEIVED_GROUP_ID).on_submit(Message::ContestEnter))));
            }
            // Trzeci wiersz: częstotliwość, emisja i szybkość CW; czwarty: Run/S&P i Zapisz.
            let mode = Some(self.contest_mode);
            let freq = input("", &e.freq_khz, 80.0, |s| Message::Entry(EntryField::Freq, s)).id(crate::app::FREQ_ID).on_submit(submit);
            let freq = framed(ContestField::Freq, freq);
            // Pole pokazuje też emisję spoza listy, np. wstęgę z radia.
            let current = Some(e.mode.clone()).filter(|m| !m.trim().is_empty());
            let modes = pick_list(self.contest_modes(), current, Message::ContestMode)
                .style(if self.contest_field_marked(ContestField::Mode) { style::pick_error } else { style::pick })
                .text_size(SIZE)
                .padding([4, 8])
                .width(90);
            let signal = row![
                stacked(tr!("entry-freq"), freq),
                stacked(field_label(oxilog_core::field::MODE), modes),
                label(format!("{} WPM", self.settings.cw_wpm)),
            ]
            .spacing(10)
            .align_y(Alignment::End);
            let operating = row![
                radio(tr!("contest-run"), OperatingMode::Run, mode, Message::SetRunMode).size(14).text_size(SIZE),
                radio(tr!("contest-sp"), OperatingMode::SearchAndPounce, mode, Message::SetRunMode).size(14).text_size(SIZE),
                btn(tr!("entry-save"), Some(Message::EntrySubmit)),
                self.spot_button(),
            ]
            .spacing(10)
            .align_y(Alignment::Center);
            let mut messages = row![].spacing(6);
            for (index, message) in self.settings.messages.bank(self.contest_mode).iter().enumerate() {
                let key = (index + 1) as u8;
                let label = message.label.trim();
                let caption = if label.is_empty() { format!("F{key}") } else { format!("F{key} {label}") };
                let button = btn(caption, self.cw_macro_ready(key).then_some(Message::SendCwMacro(key)));
                messages = messages.push(mouse_area(button).on_right_press(Message::OpenCwMacro(self.contest_mode, index)));
            }
            let mut body = column![profile_row, line, signal, operating, messages.wrap()].spacing(8);
            if self.active_contest.as_ref().is_some_and(|active| active.definition.needs_country()) && self.cty.is_none() {
                body = body.push(warn(tr!("contest-missing-cty")));
            }
            let multipliers = self.contest_multiplier();
            if !multipliers.is_empty() {
                let value = multipliers.join(", ");
                body = body.push(strong(tr!("contest-multiplier", value = value)));
            }
            if let Some(error) = &self.cw_error {
                body = body.push(warn(error.clone()));
            }
            return vscroll(body).height(Fill).into();
        }
        let line1 = row![
            call_field,
            field(tr!("entry-freq"), &e.freq_khz, 80.0, EntryField::Freq),
            field(field_label("band"), &e.band, 50.0, EntryField::Band),
            field(field_label(oxilog_core::field::MODE), &e.mode, 50.0, EntryField::Mode),
        ]
        .spacing(10);
        let (me, dx) = crate::map::positions(self);
        let azimuth = crate::map::azimuth(me, dx.map(|d| d.pos))
            .map(|az| crate::map::approx_label(dx, tr!("entry-azimuth", azimuth = az)))
            .unwrap_or_default();
        let line2 = row![
            field(tr!("entry-rst-sent"), &e.rst_sent, 40.0, EntryField::RstSent),
            field(tr!("entry-rst-rcvd"), &e.rst_rcvd, 40.0, EntryField::RstRcvd),
            row![
                field(field_label(oxilog_core::field::GRID), &e.grid, 80.0, EntryField::Grid),
                // Stała szerokość: przycisk Zapisz nie skacze, gdy azymut się pojawia (D3).
                container(label(azimuth)).width(80),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            btn(tr!("entry-save"), Some(Message::EntrySubmit)),
            self.spot_button(),
        ]
        .spacing(10)
        .align_y(Alignment::Center);
        // Imię i QTH po lokatorze, w kolejności Tab (add-callbook-lookup, qso-entry).
        let line_name = row![
            field(field_label(oxilog_core::field::NAME), &e.name, 140.0, EntryField::Name),
            field(field_label(oxilog_core::field::QTH), &e.qth, 140.0, EntryField::Qth),
            // Komentarz po QTH, w kolejności Tab (add-sota-csv-export).
            field(field_label(oxilog_core::field::COMMENT), &e.comment, 220.0, EntryField::Comment),
        ]
        .spacing(10);
        // Referencje korespondenta: nazwy programów są takie same w każdym języku.
        let mut line3 = row![].spacing(10);
        for k in RefKind::ALL {
            let name = k.programme().to_owned();
            let input = input(k.example(), e.refs.get(k), 90.0, move |s| Message::Entry(EntryField::Ref(k), s)).on_submit(Message::EntrySubmit);
            line3 = line3.push(labelled(name, input));
        }
        // Propagacja i odbiór (add-qso-propagation-entry D4). Lista wyboru nie przyjmuje fokusu,
        // więc kod da się też wpisać z klawiatury. Zwinięty nagłówek pokazuje ustawione wartości.
        let summary = if e.show_propagation { String::new() } else { e.propagation_summary() };
        let mut prop_title = tr!("entry-propagation");
        if !summary.is_empty() {
            prop_title = format!("{prop_title}: {summary}");
        }
        let prop_arrow = if e.show_propagation { "▼" } else { "▶" };
        let mut prop = column![
            button(text(format!("{prop_arrow} {prop_title}")).size(SIZE)).style(button::text).padding([2, 0]).on_press(Message::TogglePropagation)
        ]
        .spacing(8);
        if e.show_propagation {
            let hinted = |name: String, hint: &str, value: &str, width: f32, f: EntryField| {
                labelled(name, input(hint, value, width, move |s| Message::Entry(f, s)).on_submit(Message::EntrySubmit))
            };
            let (modes, mode) = prop_options(&e.prop_mode);
            prop = prop
                .push(
                    row![
                        hinted(field_label(oxilog_core::field::PROP_MODE), "SAT", &e.prop_mode, 70.0, EntryField::PropMode),
                        pick_list(modes, mode, |p: Pick<String>| Message::Entry(EntryField::PropMode, p.value)).style(style::pick).text_size(SIZE).width(200),
                        hinted(field_label(oxilog_core::field::SAT_NAME), "RS-44", &e.sat_name, 90.0, EntryField::SatName),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .push(
                    row![
                        hinted(tr!("entry-freq-rx"), "435640", &e.freq_rx_khz, 80.0, EntryField::FreqRx),
                        hinted(field_label(oxilog_core::field::BAND_RX), "70CM", &e.band_rx, 50.0, EntryField::BandRx),
                        hinted(tr!("entry-vucc-grids"), "JO90,JO91", &e.vucc_grids, 160.0, EntryField::VuccGrids),
                    ]
                    .spacing(10),
                );
        }
        let arrow = if e.show_station { "▼" } else { "▶" };
        let mut col = column![
            profile_row,
            self.entry_time_row(e),
            line1,
            line2,
            line_name,
            line3,
            prop,
            button(text(format!("{arrow} {}", tr!("entry-station"))).size(SIZE)).style(button::text).padding([2, 0]).on_press(Message::ToggleStation),
        ]
        .spacing(8);
        if e.show_station {
            col = col.push(weak(tr!("entry-station-hint")));
            let profile = log.active_profile();
            let station = profile.map(|p| p.station.clone()).unwrap_or_default();
            for f in STATION_FIELDS {
                let column = f.column;
                col = col.push(if profile.is_some() {
                    station_field_readonly(f, format_value(station.get(column)), false)
                } else {
                    station_field_line(column, &e.overrides[column], move |s| Message::EntryOverride(column, s), Some(Message::EntrySubmit))
                });
            }
            // Moc należy do QSO, więc jest edytowalna także przy profilu (trim-station-fields D3).
            let power = |s| Message::Entry(EntryField::TxPwr, s);
            col = col.push(station_field_line(oxilog_core::field::TX_PWR, &e.tx_pwr, power, Some(Message::EntrySubmit)));
        }
        vscroll(col).height(Fill).into()
    }

    // ---- Log -------------------------------------------------------------------------------------

    /// Filtry i liczba QSO okna Log albo Łączności dyplomu.
    fn qso_filters<'a>(&'a self, table: QsoTable) -> El<'a> {
        let Some(log) = &self.core.log else { return Space::new().into() };
        // Profil zawodów blokuje tylko okno Log.
        let (f, view, locked) = match table {
            QsoTable::Award => (&log.award.filter, &log.award.view, None),
            _ => (&log.filter, &log.view, log.contest_profile),
        };
        let all = tr!("filter-all");
        let strings = |values: Vec<String>, current: &Option<String>| {
            let mut opts = vec![pick(all.clone(), None)];
            opts.extend(values.into_iter().map(|v| pick(v.clone(), Some(v))));
            let sel = opts.iter().find(|p| &p.value == current).cloned();
            (opts, sel)
        };
        let (bands, band) = strings(crate::listview::bands(&log.rows), &f.band);
        let (modes, mode) = strings(crate::listview::distinct(&log.rows, |r| Some(r.mode.as_str())), &f.mode);
        let mut profiles = vec![pick(all.clone(), None)];
        profiles.extend(log.profiles.iter().map(|p| pick(p.name.clone(), Some(Some(p.id)))));
        profiles.push(pick(tr!("filter-no-profile"), Some(None)));
        let profile = profiles.iter().find(|p| p.value == f.profile).cloned();
        let mut ops = vec![pick(all.clone(), None)];
        ops.extend(crate::listview::distinct(&log.rows, |r| r.operator.as_deref()).into_iter().map(|o| pick(o.clone(), Some(Some(o)))));
        ops.push(pick(tr!("value-none"), Some(None)));
        let op = ops.iter().find(|p| p.value == f.operator).cloned();

        let combo = |name: String, list: El<'a>| labelled(name, list);
        let station = (table == QsoTable::Award).then(|| {
            let (calls, call) = strings(crate::listview::distinct(&log.rows, crate::listview::station_call), &f.station_call);
            let list = pick_list(calls, call, |p: Pick<Option<String>>| Message::FilterStationCall(p.value)).style(style::pick).text_size(SIZE);
            combo(tr!("awards-my-call"), list.into())
        });
        let subject = f.subject.as_ref().map(|s| {
            let remove = tip(btn("×", Some(Message::ClearSubject)), tr!("filter-subject-remove"));
            row![strong(self.subject_text(s)), remove].spacing(4).align_y(Alignment::Center)
        });
        let filters = row![
            labelled(tr!("filter-search"), input(&tr!("filter-search-hint"), &f.search, 100.0, move |s| Message::Search(table, s))),
            combo(field_label("band"), pick_list(bands, band, move |p: Pick<Option<String>>| Message::FilterBand(table, p.value)).style(style::pick).text_size(SIZE).into()),
            combo(
                field_label(oxilog_core::field::MODE),
                pick_list(modes, mode, move |p: Pick<Option<String>>| Message::FilterMode(table, p.value)).style(style::pick).text_size(SIZE).into()
            ),
            combo(tr!("col-profile"), match locked {
                // W trybie Contest filtr profilu jest zablokowany na profilu zawodów.
                Some(id) => text_input("", &log.profile_name(id)).width(140).size(SIZE).padding(4).style(style::field).into(),
                None => pick_list(profiles, profile, move |p: Pick<Option<Option<Uuid>>>| Message::FilterProfile(table, p.value)).style(style::pick).text_size(SIZE).into(),
            }),
        ]
        .extend(station)
        .extend([
            combo(
                tr!("col-operator"),
                pick_list(ops, op, move |p: Pick<Option<Option<String>>>| Message::FilterOperator(table, p.value)).style(style::pick).text_size(SIZE).into()
            ),
            labelled(tr!("filter-date-from"), input(&tr!("filter-date-hint"), &f.date_from, 92.0, move |s| Message::DateFrom(table, s))),
            labelled(tr!("filter-date-to"), input(&tr!("filter-date-hint"), &f.date_to, 92.0, move |s| Message::DateTo(table, s))),
            btn(tr!("filter-clear"), (*f != crate::listview::Filter { profile: locked.map(Some), ..Default::default() }).then_some(Message::ClearFilters(table))).into(),
        ])
        .spacing(10)
        .align_y(Alignment::Center)
        .wrap();
        let mut count = tr!("qso-count", count = view.len());
        if !f.is_empty() {
            count = format!("{count} {}", tr!("filter-of-total", total = log.rows.len()));
        }
        // Bez podmiotu nie ma też odstępu po nim.
        column(subject.map(El::from)).push(filters).push(strong(count)).spacing(6).into()
    }

    // ---- Edycja QSO -----------------------------------------------------------------------------

    fn edit_qso_window(&self) -> El<'_> {
        let Some(edit) = self.core.log.as_ref().and_then(|l| l.edit.as_ref()) else { return Space::new().into() };
        let Some(qso) = &edit.qso else {
            return match &edit.error {
                Some(err) => error(err.clone()),
                None => label(tr!("edit-loading")),
            };
        };
        let block = self.core.log.as_ref().and_then(|l| l.edit_block(edit.id));
        let locked = block.is_some();
        let mut form = column![].spacing(4);
        for (name, value, f) in [
            (field_label(oxilog_core::field::CALL), &edit.call, EditField::Call),
            (field_label(oxilog_core::field::QSO_TIME), &edit.qso_time, EditField::Time),
            (tr!("entry-freq"), &edit.freq_khz, EditField::Freq),
            (field_label("band"), &edit.band, EditField::Band),
            (field_label(oxilog_core::field::MODE), &edit.mode, EditField::Mode),
            (tr!("entry-rst-sent"), &edit.rst_sent, EditField::RstSent),
            (tr!("entry-rst-rcvd"), &edit.rst_rcvd, EditField::RstRcvd),
            (tr!("contest-stx"), &edit.stx, EditField::Stx),
            (tr!("contest-srx"), &edit.srx, EditField::Srx),
            (tr!("entry-exchange-sent"), &edit.stx_string, EditField::SentText),
            (tr!("entry-exchange-received"), &edit.srx_string, EditField::ReceivedText),
            (tr!("contest-region"), &edit.state, EditField::State),
            (field_label("cnty"), &edit.cnty, EditField::Cnty),
            (field_label(oxilog_core::field::GRID), &edit.grid, EditField::Grid),
            (field_label(oxilog_core::field::NAME), &edit.name, EditField::Name),
            (field_label(oxilog_core::field::QTH), &edit.qth, EditField::Qth),
            (field_label(oxilog_core::field::COMMENT), &edit.comment, EditField::Comment),
        ] {
            form = form.push(
                row![container(label(name)).width(150), input_unless(locked, "", value, 200.0, move |s| Message::Edit(f, s))]
                    .spacing(6)
                    .align_y(Alignment::Center),
            );
        }
        // Propagacja i satelita są niezależne; żadne nie blokuje zapisu (add-vucc-award D9).
        let (modes, mode) = prop_options(&edit.prop_mode);
        form = form.push(
            row![
                container(label(field_label(oxilog_core::field::PROP_MODE))).width(150),
                pick_list(modes, mode, |p: Pick<String>| Message::Edit(EditField::PropMode, p.value)).style(style::pick).text_size(SIZE).width(200),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
        form = form.push(
            row![
                container(label(field_label(oxilog_core::field::SAT_NAME))).width(150),
                input_unless(locked, "RS-44", &edit.sat_name, 200.0, |s| Message::Edit(EditField::SatName, s)),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
        // Odbiór i lokatory graniczne korespondenta (add-qso-propagation-entry D3).
        for (name, hint, value, f) in [
            (tr!("entry-freq-rx"), "435640", &edit.freq_rx_khz, EditField::FreqRx),
            (field_label(oxilog_core::field::BAND_RX), "70CM", &edit.band_rx, EditField::BandRx),
            (field_label(oxilog_core::field::VUCC_GRIDS), "JO90,JO91", &edit.vucc_grids, EditField::VuccGrids),
        ] {
            form = form.push(
                row![container(label(name)).width(150), input_unless(locked, hint, value, 200.0, move |s| Message::Edit(f, s))]
                    .spacing(6)
                    .align_y(Alignment::Center),
            );
        }
        for k in RefKind::ALL {
            form = form.push(
                row![
                    container(label(field_label(k.column()))).width(150),
                    input_unless(locked, k.example(), edit.refs.get(k), 200.0, move |s| Message::Edit(EditField::Ref(k), s))
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            );
        }
        // Kraj DXCC i strefy: wartości z chwili zapisu, do ręcznej poprawki (add-dxcc 2.3).
        form = form.push(rule::horizontal(1)).push(weak(tr!("edit-dxcc-hint")));
        for (column, value, f, hint) in [
            (oxilog_core::field::DXCC, &edit.dxcc.dxcc, EditField::Dxcc, "230"),
            (oxilog_core::field::CONT, &edit.dxcc.cont, EditField::Cont, "EU"),
            (oxilog_core::field::CQZ, &edit.dxcc.cqz, EditField::Cqz, "14"),
            (oxilog_core::field::ITUZ, &edit.dxcc.ituz, EditField::Ituz, "28"),
        ] {
            let mut line = row![container(label(field_label(column))).width(150), input_unless(locked, hint, value, 200.0, move |s| Message::Edit(f, s))]
                .spacing(6)
                .align_y(Alignment::Center);
            // Nazwa kraju wynika z numeru i listy krajów, QSO jej nie przechowuje (remove-qso-country).
            if f == EditField::Dxcc
                && let Some(entity) = edit.dxcc.entity(self.dxcc_list().map(|l| &**l))
            {
                line = line.push(weak(match entity {
                    crate::state::DxccEntity::Name(name) => name.to_owned(),
                    crate::state::DxccEntity::NotOnList => tr!("edit-dxcc-not-on-list"),
                    crate::state::DxccEntity::Outside => tr!("edit-dxcc-outside"),
                }));
            }
            form = form.push(line);
        }
        // Potwierdzenia: stan i data; pusta data = dzisiejsza przy zapisie. Stan LoTW i eQSL
        // ustawia serwis, więc mają tylko „otrzymane”, a karta ma listę (add-clublog-oqrs D5).
        form = form.push(rule::horizontal(1)).push(weak(tr!("edit-qsl-hint")));
        for k in crate::state::QslKind::ALL {
            use oxilog_core::model::QslRcvd;
            let q = &edit.qsl[k as usize];
            let received = q.rcvd == QslRcvd::Yes;
            let state: El<'_> = if k == crate::state::QslKind::Card {
                let states = [QslRcvd::No, QslRcvd::Requested, QslRcvd::Yes, QslRcvd::Ignored].map(|s| pick(card_rcvd_label(s), s));
                let selected = states.iter().find(|p| p.value == q.rcvd).cloned();
                pick_list(states, selected, move |p: Pick<QslRcvd>| Message::EditQsl(k, p.value)).style(style::pick).text_size(SIZE).width(200).into()
            } else {
                let off = edit.not_received(k);
                let toggle = move |on| Message::EditQsl(k, if on { QslRcvd::Yes } else { off });
                checkbox(received).label(tr!("edit-qsl-rcvd")).on_toggle_maybe((!locked).then_some(toggle)).style(style::check).size(14).text_size(SIZE).into()
            };
            let date = if received { q.date.as_str() } else { "" };
            form = form.push(
                row![
                    container(label(field_label(k.date_field()))).width(150),
                    state,
                    input_unless(locked || !received, &tr!("edit-qsl-date-hint"), date, 110.0, move |s| Message::Edit(EditField::QslDate(k), s)),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            );
        }
        // Własna karta QSL (add-qsl-card-sending 4.1).
        {
            use oxilog_core::model::{CardState, CardVia};
            let states = CardState::ALL.map(|s| pick(card_state_label(s), s));
            let state = states.iter().find(|p| p.value == edit.card.state).cloned();
            let vias: Vec<_> = std::iter::once(None).chain(CardVia::ALL.map(Some)).map(|v| pick(card_via_label(v), v)).collect();
            let via = vias.iter().find(|p| p.value == edit.card.via).cloned();
            let line = |name: &str| row![container(label(field_label(name))).width(150)].spacing(6).align_y(Alignment::Center);
            form = form
                .push(rule::horizontal(1))
                .push(weak(tr!("edit-card-hint")))
                .push(
                    line(oxilog_core::field::QSLSDATE)
                        .push(pick_list(states, state, |p: Pick<CardState>| Message::EditCardState(p.value)).style(style::pick).text_size(SIZE).width(200))
                        .push(input_unless(locked, &tr!("edit-qsl-date-hint"), &edit.card.date, 110.0, |s| Message::Edit(EditField::CardDate, s))),
                )
                .push(
                    line("qsl_sent_via")
                        .push(pick_list(vias, via, |p: Pick<Option<CardVia>>| Message::EditCardVia(p.value)).style(style::pick).text_size(SIZE).width(200)),
                )
                .push(line("qsl_via").push(input_unless(locked, "SP9ZZ", &edit.card.manager, 200.0, |s| Message::Edit(EditField::CardManager, s))));
        }
        // Stany wysłania do serwisów (add-online-services 3.1): „zmienione po wysłaniu” tylko w Club Log.
        form = form.push(rule::horizontal(1)).push(weak(tr!("edit-upload-hint")));
        for service in oxilog_core::model::UploadService::ALL {
            use oxilog_core::model::{SentView, UploadService};
            let field = &edit.upload[service as usize];
            let mut views = vec![SentView::Pending, SentView::Sent, SentView::Excluded];
            if service == UploadService::ClubLog {
                views.push(SentView::Modified);
            }
            let options: Vec<Pick<SentView>> = views.into_iter().map(|v| pick(sent_label(v), v)).collect();
            let selected = options.iter().find(|p| p.value == field.view).cloned();
            form = form.push(
                row![
                    container(label(field_label(service.columns().1))).width(150),
                    pick_list(options, selected, move |p: Pick<SentView>| Message::EditSent(service, p.value)).style(style::pick).text_size(SIZE).width(200),
                    input_unless(locked, &tr!("edit-qsl-date-hint"), &field.date, 110.0, move |s| Message::Edit(EditField::SentDate(service), s)),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            );
        }
        form = form.push(
            row![container(label(tr!("col-operator"))).width(150), label(qso.operator.clone().unwrap_or_else(|| tr!("value-none")))]
                .spacing(6),
        );
        form = form.push(rule::horizontal(1)).push(weak(tr!("edit-station-hint")));
        // Lista nad danymi stacji: pola poniżej od razu pokazują wybrany profil
        // (add-qso-edit-profile-picker D3).
        let profiles: &[QsoProfile] = self.core.log.as_ref().map_or(&[], |l| &l.profiles);
        let options: Vec<Pick<Uuid>> = profiles.iter().map(|p| pick(p.name.clone(), p.id)).collect();
        let selected = options.iter().find(|p| Some(p.value) == edit.profile).cloned();
        form = form.push(
            row![
                container(label(tr!("entry-profile"))).width(STATION_LABEL_WIDTH),
                pick_list(options, selected, |p: Pick<Uuid>| Message::EditQsoProfile(p.value))
                    .placeholder(tr!("value-none"))
                    .style(style::pick)
                    .text_size(SIZE)
                    .width(Fill),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        );
        for f in STATION_FIELDS {
            let column = f.column;
            form = form.push(if edit.has_profile() || locked {
                let (value, overridden) = edit.station_value(profiles, column);
                station_field_readonly(f, value, overridden)
            } else {
                station_field_line(column, &edit.overrides[column], move |s| Message::EditOverride(column, s), None)
            });
        }
        form = form.push(
            row![
                container(label(field_label(oxilog_core::field::TX_PWR))).width(STATION_LABEL_WIDTH),
                input_unless(locked, "", &edit.tx_pwr, 200.0, |s| Message::Edit(EditField::TxPwr, s)).width(Fill),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        );
        let mut bottom = column![].spacing(6);
        if let Some(block) = block {
            bottom = bottom.push(warn(block.text()));
        }
        // Odrzucone przez serwer przy wysyłce bufora (add-postgres-sync D7).
        if let Some(reason) = self.core.log.as_ref().and_then(|l| l.buffer.get(&edit.id)).and_then(|p| p.reason.as_deref()) {
            bottom = bottom.push(warn(tr!("edit-rejected", reason = reason)));
        }
        if let Some(err) = &edit.error {
            bottom = bottom.push(error(err.clone()));
        }
        if edit.confirming_delete {
            bottom = bottom.push(warn(tr!("edit-delete-confirm", call = qso.call.as_str())));
            bottom = bottom.push(row![
                btn(tr!("edit-delete"), (!locked).then_some(Message::EditDeleteConfirm(true))),
                btn(tr!("button-cancel"), Some(Message::EditDeleteConfirm(false))),
            ].spacing(8));
        } else {
            bottom = bottom.push(row![
                btn(tr!("edit-save"), (!edit.deleting && !locked).then_some(Message::EditSave)),
                btn(tr!("edit-cancel"), Some(Message::EditCancel)),
                btn(tr!("edit-delete"), (!edit.deleting && !locked).then_some(Message::EditDelete)),
            ].spacing(8));
        }
        column![vscroll(form).height(Fill), rule::horizontal(1), bottom]
            .spacing(6)
            .into()
    }

    // ---- Operator ---------------------------------------------------------------------------------

    fn operator_dialog(&self) -> El<'_> {
        let Some(log) = &self.core.log else { return Space::new().into() };
        let current = log.session.operator().map_or_else(|| tr!("value-none"), str::to_owned);
        let mut col = column![label(tr!("operator-current", operator = current))].spacing(6);
        let count = log.operator_options().count();
        if count > 0 {
            let mut list = column![].spacing(OPERATOR_ROW_SPACING);
            for option in log.operator_options() {
                let label = option.map_or_else(|| tr!("operator-none"), str::to_owned);
                let highlighted = log.highlighted_operator.as_ref().is_some_and(|selected| selected.as_deref() == option);
                // Bez wyróżnienia: styl niewybranej pozycji listy Dyplomów.
                let style = if highlighted { button::success } else { button::secondary };
                list = list.push(
                    btn(label, Some(Message::OpChoose(option.map(str::to_owned))))
                        .height(OPERATOR_ROW_HEIGHT)
                        .width(Fill)
                        .style(rounded(style)),
                );
            }
            let height = (self.dialog_room() - 132.0).clamp(OPERATOR_ROW_HEIGHT, 196.0);
            col = col.push(vscroll(list).id(OPERATOR_LIST_ID).height(height.min(operator_list_height(count))));
        }
        let ok = !log.new_operator.trim().is_empty();
        col = col.push(rule::horizontal(1)).push(
            row![
                label(tr!("operator-new-call")),
                input(&tr!("operator-hint"), &log.new_operator, 110.0, Message::OpNew).id(OPERATOR_ID).on_submit(Message::OpConfirm),
                btn(tr!("operator-choose"), ok.then_some(Message::OpSubmit)),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
        if log.session.multi_op() {
            col = col.push(weak(tr!("operator-multi-op-required")));
        }
        col.into()
    }
}

impl App {
    /// Okno Dziennik (add-app-log D6): próg poziomu i wpisy sesji od najstarszego,
    /// przewijane do najnowszego.
    fn app_log_window(&self) -> El<'_> {
        use crate::applog::Level;
        let level = row![
            text(tr!("app-log-level")).size(SIZE),
            pick_list(Level::thresholds(crate::applog::debug_enabled()), Some(self.app_log_level), Message::AppLogLevel).style(style::pick).text_size(SIZE),
        ]
        .spacing(8)
        .align_y(Alignment::Center);
        let lines: Vec<El<'_>> = crate::applog::with(|log| {
            log.shown(self.app_log_level)
                .map(|e| {
                    let style = match e.level {
                        Level::Error => iced::widget::text::danger,
                        Level::Warn => iced::widget::text::warning,
                        Level::Info | Level::Debug => iced::widget::text::default,
                    };
                    text(e.line()).size(12).font(iced::Font::MONOSPACE).style(style).into()
                })
                .collect()
        });
        let body: El<'_> = if lines.is_empty() {
            container(text(tr!("app-log-empty"))).padding(8).into()
        } else {
            scrollable(column(lines).spacing(2).width(Fill).padding(iced::Padding::ZERO.right(12)))
                .anchor_bottom()
                .width(Fill)
                .height(Fill)
                .into()
        };
        column![level, body].spacing(8).into()
    }
}

#[cfg(test)]
#[test]
fn operator_list_scrolls_only_to_reveal_highlight() {
    let step = OPERATOR_ROW_HEIGHT + OPERATOR_ROW_SPACING;
    // Krótka lista: wysokość bez odstępu po ostatnim wierszu.
    assert_eq!(operator_list_height(0), 0.0);
    assert_eq!(operator_list_height(1), OPERATOR_ROW_HEIGHT);
    assert_eq!(operator_list_height(3), 3.0 * OPERATOR_ROW_HEIGHT + 2.0 * OPERATOR_ROW_SPACING);
    // Widok na 5 wierszy z odstępami: ostatni widoczny to indeks 4.
    let height = operator_list_height(5);
    assert_eq!(operator_scroll_target(0, 0.0, height), None);
    assert_eq!(operator_scroll_target(4, 0.0, height), None);
    // Ostatni z 20: dolna krawędź wiersza przy dolnej krawędzi widoku.
    let offset = operator_scroll_target(19, 0.0, height).unwrap();
    assert_eq!(offset, 19.0 * step + OPERATOR_ROW_HEIGHT - height);
    assert_eq!(offset + height, operator_list_height(20), "koniec treści");
    assert_eq!(operator_scroll_target(19, offset, height), None);
    assert_eq!(operator_scroll_target(15, offset, height), None);
    // Powrót w górę i do pierwszego: górna krawędź wiersza.
    assert_eq!(operator_scroll_target(14, offset, height), Some(14.0 * step));
    assert_eq!(operator_scroll_target(0, offset, height), Some(0.0));
    // Zawijanie: z ostatniego (przewinięta na koniec) na pierwszy i z powrotem.
    let first = operator_scroll_target(0, offset, height).unwrap();
    assert_eq!(first, 0.0);
    assert_eq!(operator_scroll_target(19, first, height), Some(offset));
}

/// add-online-services 5.4: samo hasło nie ma opisu (simplify-cat-and-services-settings D4);
/// nieodszyfrowane daje wskazanie „wpisz hasło ponownie” i puste pole.
#[cfg(test)]
#[test]
fn pole_sekretu_bez_jawnej_wartosci() {
    use crate::secret::Secret;
    let t = secret_field_text(&Secret::new("tajne123"));
    assert_eq!(t.value, "tajne123", "wartość tylko w zamaskowanym polu");
    assert_eq!(t.reenter, None, "bez opisu pod polem");
    let t = secret_field_text(&Secret::Unavailable { stored: "enc:v1:AAAA".into() });
    assert!(t.value.is_empty());
    assert_eq!(t.reenter, Some(tr!("secret-reenter")), "wpisz hasło ponownie");
    let _ = secret_field(String::from("Hasło"), &Secret::new("tajne123"), |_| Message::Wake);
}

/// fix-scrollbar-at-window-edge D3: przewijany obszar zajmuje szerokość okna, nie zawartości.
#[cfg(test)]
#[test]
fn przewijany_obszar_na_szerokosc_okna() {
    use iced::advanced::layout::{Limits, Node};
    use iced::advanced::widget::Tree;
    use iced::{Size, widget::Space};

    fn width(mut element: Element<'_, (), Theme, ()>) -> f32 {
        let mut tree = Tree::new(&element);
        let limits = Limits::new(Size::ZERO, Size::new(800.0, 400.0));
        let node: Node = element.as_widget_mut().layout(&mut tree, &(), &limits);
        node.size().width
    }
    let content = || Space::new().width(300).height(1000);
    assert_eq!(width(vscroll(content()).height(Fill).into()), 800.0);
    assert_eq!(width(scrollable(content()).height(Fill).into()), 300.0, "goły scrollable: szerokość zawartości");
}

/// Stan karty Komunikaty po przejściu do treści komunikatu, na prawdziwym widoku `view`:
/// przesunięcie, widoczność całego pola i czy ma kursor (disable-idle-cw-buttons 2.2).
#[cfg(test)]
pub(crate) async fn macro_text_shown(
    mut view: El<'_>,
    size: iced::Size,
    mode: oxilog_core::entry_messages::OperatingMode,
    index: usize,
) -> (f32, bool, bool) {
    use iced::advanced::layout::{Layout, Limits};
    use iced::advanced::widget::operation::{Focusable, Operation, Outcome, Scrollable, focusable};
    use iced::advanced::widget::{Id, Tree};
    use iced::{Rectangle, Vector};

    #[derive(Default)]
    struct Probe {
        id: Option<Id>,
        scroll: Option<(Rectangle, f32)>,
        field: Option<(Rectangle, bool)>,
    }
    impl Operation for Probe {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn scrollable(&mut self, id: Option<&Id>, bounds: Rectangle, _: Rectangle, translation: Vector, _: &mut dyn Scrollable) {
            if id == Some(&Id::new(SETTINGS_SCROLL_ID)) {
                self.scroll = Some((bounds, translation.y));
            }
        }
        fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
            if id.is_some() && id == self.id.as_ref() {
                self.field = Some((bounds, state.is_focused()));
            }
        }
    }

    let renderer = <iced::Renderer as iced::advanced::renderer::Headless>::new(iced::Font::default(), 13.into(), Some("tiny-skia")).await.unwrap();
    let mut tree = Tree::new(&view);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(iced::Size::ZERO, size));
    let id = macro_text_id(mode, index);
    let operations: [Box<dyn Operation>; 2] =
        [Box::new(focusable::focus(id.clone())), Box::new(FindSettingsField { id: id.clone(), bounds: None })];
    for operation in operations {
        let mut next = Some(operation);
        while let Some(mut operation) = next.take() {
            view.as_widget_mut().operate(&mut tree, Layout::new(&node), &renderer, operation.as_mut());
            if let Outcome::Chain(chained) = operation.finish() {
                next = Some(chained);
            }
        }
    }
    let mut probe = Probe { id: Some(id), ..Probe::default() };
    view.as_widget_mut().operate(&mut tree, Layout::new(&node), &renderer, &mut probe);
    let ((area, offset), (field, focused)) = (probe.scroll.unwrap(), probe.field.unwrap());
    let top = field.y - offset;
    (offset, top >= area.y - 0.5 && top + field.height <= area.y + area.height + 0.5, focused)
}

/// Komunikaty z kliknięć `button` w całym panelu New QSO, punkt po punkcie, bez powtórzeń
/// (disable-idle-cw-buttons 1.2).
#[cfg(test)]
pub(crate) async fn entry_panel_clicks(app: &App, button: iced::mouse::Button) -> Vec<Message> {
    use iced::advanced::layout::{Layout, Limits};
    use iced::advanced::{Shell, clipboard, mouse, widget::Tree};
    use iced::{Event, Point, Rectangle};

    let renderer = <iced::Renderer as iced::advanced::renderer::Headless>::new(iced::Font::default(), 13.into(), Some("tiny-skia")).await.unwrap();
    let mut view = app.entry_panel();
    let mut tree = Tree::new(&view);
    let size = iced::Size::new(900.0, 260.0);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(iced::Size::ZERO, size));
    let mut messages: Vec<Message> = Vec::new();
    for y in (0..size.height as usize).step_by(8) {
        for x in (0..size.width as usize).step_by(8) {
            let cursor = mouse::Cursor::Available(Point::new(x as f32, y as f32));
            for event in [mouse::Event::ButtonPressed(button), mouse::Event::ButtonReleased(button)] {
                let mut new = Vec::new();
                let mut shell = Shell::new(&mut new);
                let area = Rectangle::with_size(size);
                view.as_widget_mut().update(&mut tree, &Event::Mouse(event), Layout::new(&node), cursor, &renderer, &mut clipboard::Null, &mut shell, &area);
                for message in new {
                    if !messages.iter().any(|m| format!("{m:?}") == format!("{message:?}")) {
                        messages.push(message);
                    }
                }
            }
        }
    }
    messages
}
