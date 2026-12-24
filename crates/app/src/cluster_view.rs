//! Okno Cluster i karta Cluster w Ustawieniach (zmiana `add-dx-cluster`, design.md D5).
//! Podmoduł `ui`: korzysta z jego pomocniczych widżetów.

use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::canvas::{Path, Stroke};
use iced::widget::{Space, button, canvas, checkbox, column, container, mouse_area, pick_list, radio, row, rule, scrollable, stack, text, text_input};
use iced::{Alignment, Fill, Point, Rectangle, Renderer, Size, Theme, mouse};

use oxilog_core::spot::SpotFormat;

use super::{El, PROFILE_LIST_W, SIZE, btn, error, input, label, labelled, pick, strong, tip, vscroll, weak};
use crate::app::{App, ClusterFilterChoice, Message, ServerField, TableId, unix_now};
use crate::bandmap::{menu_at, menu_catcher, menu_height, menu_item, menu_place, text_width};
use crate::cluster::{BandFilter, ClusterServer, ClusterSettings, ClusterStatus, FILTER_BANDS, FormatChoice};
use crate::column_menu::{RightClick, RightClickArea};
use crate::dxcc_state::{Mark, SpotMarks};
use crate::ellipsis::Ellipsis;
use crate::fields::format_khz;
use crate::style;
use crate::table::{Bars, HEADER_RULE_H, ROW_H, bars, bold, fit_widths, horizontal_bar, vertical_bar};

/// Lista serwerów i pola wybranego serwera na karcie Cluster.
pub(crate) const SERVER_LIST_ID: &str = "server-list";
pub(crate) const SERVER_FIELDS_ID: &str = "server-fields";

/// Pole wyboru serwera i odstęp przed jego nazwą.
const CHECK_SIZE: f32 = 14.0;
const CHECK_GAP: f32 = 8.0;

pub(crate) const WIDTHS: [f32; 8] = [52.0, 110.0, 76.0, 56.0, 96.0, 260.0, 96.0, 110.0];

fn spot_row_style(theme: &Theme, multiplier: bool, selected: bool, odd: bool) -> container::Style {
    let palette = theme.extended_palette();
    let (background, text_color) = if multiplier {
        (Some(palette.success.weak.color), Some(palette.success.weak.text))
    } else if selected {
        (Some(palette.primary.weak.color), Some(palette.primary.weak.text))
    } else if odd {
        (Some(palette.background.weak.color), None)
    } else {
        (None, None)
    };
    let border = if selected && multiplier {
        iced::Border { color: palette.primary.strong.color, width: 2.0, ..Default::default() }
    } else {
        iced::Border::default()
    };
    container::Style { background: background.map(Into::into), text_color, border, ..Default::default() }
}

/// Oznaczenia spotu wspólne dla okna Cluster i Band Mapy (add-contest-dupe-color D2).
/// `multiplier` i `dupe` są ustawiane tylko w trybie Contest.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpotLook {
    pub marks: SpotMarks,
    pub multiplier: bool,
    pub dupe: bool,
}

/// Wiek spotu w pełnych minutach; poniżej minuty, także przy czasie z przyszłości, „Teraz”
/// (show-spot-age D1).
pub(super) fn age(now: i64, time: i64) -> String {
    match (now - time) / 60 {
        ..1 => tr!("cluster-age-now"),
        minutes => tr!("cluster-age-min", count = minutes),
    }
}

/// Kolumna ze znakiem stacji.
const CALL_COLUMN: usize = 1;

/// Kolor tekstu komórki z oznaczeniem `mark`; duplikat ma szary tylko znak
/// (add-contest-dupe-color D4). `None`: zwykły kolor.
fn cell_color(theme: &Theme, look: SpotLook, column: usize, mark: Option<Mark>) -> Option<iced::Color> {
    if look.dupe && column == CALL_COLUMN { Some(style::dupe_text(theme)) } else { mark.map(|m| style::spot_mark_text(theme, m)) }
}

/// Ikonka stanu włączonego serwera (add-cluster-status-icons D1): każdy stan ma inny kształt.
pub(crate) struct StatusIcon(pub ClusterStatus);

impl StatusIcon {
    pub(crate) const SIZE: f32 = 12.0;

    /// Stan słowami, do dymka.
    pub(crate) fn hint(&self) -> String {
        match self.0 {
            ClusterStatus::Connecting => tr!("cluster-status-connecting"),
            ClusterStatus::Connected => tr!("cluster-status-connected"),
            ClusterStatus::Disconnected => tr!("cluster-status-disconnected"),
        }
    }
}

impl canvas::Program<Message> for StatusIcon {
    type State = ();

    fn draw(&self, (): &(), renderer: &Renderer, theme: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let color = style::cluster_status(theme, self.0);
        let center = frame.center();
        match self.0 {
            ClusterStatus::Connected => frame.fill(&Path::circle(center, 4.5), color),
            ClusterStatus::Connecting => frame.stroke(&Path::circle(center, 4.0), Stroke::default().with_color(color).with_width(1.6)),
            ClusterStatus::Disconnected => {
                let triangle = Path::new(|p| {
                    p.move_to(Point::new(6.0, 0.8));
                    p.line_to(Point::new(11.8, 11.2));
                    p.line_to(Point::new(0.2, 11.2));
                    p.close();
                });
                frame.fill(&triangle, color);
                // Wykrzyknik w kolorze tła okna.
                let background = theme.extended_palette().background.weakest.color;
                let bar = Path::line(Point::new(6.0, 4.4), Point::new(6.0, 7.6));
                frame.stroke(&bar, Stroke::default().with_color(background).with_width(1.4));
                frame.fill(&Path::circle(Point::new(6.0, 9.4), 0.8), background);
            }
        }
        vec![frame.into_geometry()]
    }
}

impl App {
    pub(crate) fn spot_look(&self, spot: &oxilog_core::spot::Spot) -> SpotLook {
        match self.contest_spot(spot) {
            Some(status) => SpotLook {
                marks: SpotMarks { row: status.points.then_some(Mark::New), ..Default::default() },
                multiplier: status.multiplier,
                dupe: status.dupe,
            },
            None => SpotLook { marks: self.spot_marks.get(&spot.id).copied().unwrap_or_default(), ..Default::default() },
        }
    }

    /// Pasek serwerów: pole wyboru „połączony” i ikonka stanu (kilka serwerów naraz, D1). Nazwa
    /// serwera do spotów jest pogrubiona, a prawy przycisk na nazwie otwiera menu serwera
    /// (add-cluster-spotting D7).
    pub(crate) fn cluster_servers(&self) -> El<'_> {
        let c = &self.settings.cluster;
        let mut servers = row![].spacing(14).align_y(Alignment::Center);
        let target = self.spot_server().map(|s| s.id);
        for s in &c.servers {
            let conn = self.clusters.get(&s.id);
            let id = s.id;
            // Miejsce na ikonkę jest też przy wyłączonym serwerze, żeby nazwy się nie przesuwały.
            let icon: El<'_> = match conn {
                Some(conn) => tip(canvas(StatusIcon(conn.status)).width(StatusIcon::SIZE).height(StatusIcon::SIZE), StatusIcon(conn.status).hint()),
                None => Space::new().width(StatusIcon::SIZE).height(StatusIcon::SIZE).into(),
            };
            // Szerokość pogrubionej nazwy, także bez pogrubienia: zmiana serwera nie przesuwa paska.
            let width = CHECK_SIZE + CHECK_GAP + text_width(&s.name, SIZE as f32, true).ceil() + 1.0;
            let mut name = checkbox(conn.is_some())
                .label(s.name.clone())
                .on_toggle(move |on| Message::ClusterToggle(id, on))
                .style(style::check)
                .size(CHECK_SIZE)
                .spacing(CHECK_GAP)
                .text_size(SIZE)
                .text_wrapping(text::Wrapping::None)
                .width(width);
            if target == Some(id) {
                name = name.font(bold());
            }
            let name = RightClickArea::new(name, move |click: RightClick| Message::ServerMenu(Some((id, click.in_view))));
            let name: El<'_> = match self.server_hint(id) {
                Some(hint) => tip(name, hint),
                None => name.into(),
            };
            servers = servers.push(row![name, icon].spacing(4).align_y(Alignment::Center));
        }
        if c.servers.is_empty() {
            servers = servers.push(weak(tr!("cluster-no-server")));
        }
        // Widoczność spotów WSJT-X obok serwerów (add-wsjt-x-udp D3).
        if self.settings.wsjtx.enabled {
            servers = servers.push(
                checkbox(c.show_wsjtx).label("WSJT-X").on_toggle(Message::ClusterShowWsjtx).style(style::check).size(14).text_size(SIZE),
            );
        }
        servers.into()
    }

    /// Dymek nad nazwą połączonego serwera: format spotów, a przy serwerze do spotów także
    /// powód pogrubienia (add-cluster-cc11 D5).
    pub(crate) fn server_hint(&self, id: u32) -> Option<String> {
        let conn = self.clusters.get(&id).filter(|c| c.status == ClusterStatus::Connected)?;
        let format = match conn.format {
            Some(SpotFormat::Text) => tr!("cluster-format-text"),
            Some(SpotFormat::Cc11) => tr!("cluster-format-cc11"),
            Some(SpotFormat::Json) => tr!("cluster-format-json"),
            None => tr!("cluster-format-unknown"),
        };
        let target = self.spot_server().is_some_and(|s| s.id == id);
        Some(if target { format!("{format}\n{}", tr!("cluster-spot-target")) } else { format })
    }

    pub(super) fn cluster_window(&self) -> El<'_> {
        let c = &self.settings.cluster;
        let choices = [
            pick(tr!("cluster-filter-all"), ClusterFilterChoice::All),
            pick(tr!("cluster-filter-current"), ClusterFilterChoice::Current),
            pick(tr!("cluster-filter-selected"), ClusterFilterChoice::Selected),
        ];
        let current = match c.band_filter {
            BandFilter::All => ClusterFilterChoice::All,
            BandFilter::Current => ClusterFilterChoice::Current,
            BandFilter::Selected(_) => ClusterFilterChoice::Selected,
        };
        let selected = choices.iter().find(|p| p.value == current).cloned();
        let console = if self.show_console { "▼" } else { "▶" };
        let bar = row![
            scrollable(self.cluster_servers()).direction(Direction::Horizontal(Scrollbar::new().width(4).scroller_width(4))).width(Fill),
            pick_list(choices, selected, |p| Message::ClusterFilter(p.value)).style(style::pick).text_size(SIZE),
            button(text(format!("{console} {}", tr!("cluster-console"))).size(SIZE)).style(button::text).padding([2, 0]).on_press(Message::ClusterConsole),
        ]
        .spacing(10)
        .align_y(Alignment::Center);
        let mut col = column![bar].spacing(6);
        if let BandFilter::Selected(set) = &c.band_filter {
            let chips = FILTER_BANDS.iter().map(|b| {
                let on = set.contains(*b);
                let style = if on { button::primary } else { button::secondary };
                button(text(*b).size(12)).padding([2, 6]).style(style).on_press(Message::ClusterBand(b)).into()
            });
            col = col.push(row(chips).spacing(4));
        }
        if let Some(e) = &self.cluster_error {
            col = col.push(error(e.clone()));
        }
        col = col.push(self.spot_table());
        if self.show_console {
            // Historia serwera wybranego przy polu poleceń (D3).
            let lines: Vec<&str> = self.console.shown().collect();
            let log = scrollable(text(lines.join("\n")).size(12).font(iced::Font::MONOSPACE).width(Fill))
                .anchor_bottom()
                .height(140)
                .width(Fill);
            // Do wyboru serwery połączone i serwery z historią; polecenie tylko do połączonego.
            let connected = |id: u32| self.clusters.get(&id).is_some_and(|c| c.status == ClusterStatus::Connected);
            let targets: Vec<_> = c
                .servers
                .iter()
                .filter(|s| connected(s.id) || self.console.ids().any(|id| id == s.id))
                .map(|s| pick(s.name.clone(), s.id))
                .collect();
            let target = targets.iter().find(|p| Some(p.value) == self.console.target()).cloned();
            let send = target.as_ref().filter(|p| connected(p.value)).map(|_| Message::ClusterSend);
            let mut field = input("sh/dx 30", &self.cluster_input, 260.0, Message::ClusterInput);
            if let Some(m) = send.clone() {
                field = field.on_submit(m);
            }
            let to = pick_list(targets, target, |p| Message::ClusterTarget(p.value)).style(style::pick).text_size(SIZE);
            col = col.push(rule::horizontal(1)).push(log).push(row![to, field, btn(tr!("cluster-send"), send)].spacing(6).align_y(Alignment::Center));
        }
        // Stos jest także przy zamkniętym menu, żeby otwarcie nie kasowało przewinięcia.
        let menu = self.server_menu.and_then(|(id, at)| Some((c.server(id)?, at)));
        let Some((server, at)) = menu else { return stack![col, Space::new()].into() };
        let here = self.takes_spots(server).then_some(Message::ClusterSpotServer(server.id));
        let menu = iced::widget::responsive(move |size| {
            menu_at(menu_place(at, size, menu_height(1)), [menu_item(tr!("cluster-spot-here"), here.clone())])
        });
        stack![col, menu_catcher(Message::ServerMenu(None)), menu].into()
    }

    /// Tabela spotów z menu podręcznym nad nią. Stos jest także przy zamkniętym menu, żeby
    /// otwarcie nie kasowało przewinięcia (add-cluster-clear-menu D3).
    pub(crate) fn spot_table(&self) -> El<'_> {
        // Szerokości kolumn z dostępnej szerokości okna (D1).
        let table = iced::widget::responsive(move |size| self.spot_table_in(size));
        let Some(at) = self.cluster_menu else { return stack![table, Space::new()].into() };
        // Miejsce z bieżącego rozmiaru: tabela może zmaleć przy otwartym menu.
        let menu = iced::widget::responsive(move |size| {
            // Polecenie usuwa też spoty ukryte filtrem, więc decyduje cała lista (D4).
            let clear = (!self.spots.is_empty()).then_some(Message::ClusterClearSpots);
            menu_at(menu_place(at, size, menu_height(1)), [menu_item(tr!("cluster-clear-spots"), clear)])
        });
        stack![table, menu_catcher(Message::ClusterMenu(None)), menu].into()
    }

    /// Spoty w tabeli: w granicach pasma z karty Pasma i emisje, pasujące do filtra pasm i z widocznego źródła.
    pub(crate) fn cluster_spots(&self) -> Vec<&oxilog_core::spot::Spot> {
        let band = self.core.log.as_ref().map(|l| l.entry.band.as_str()).unwrap_or("");
        let cluster = &self.settings.cluster;
        self.spots.spots().iter().filter(|s| !s.outside && cluster.band_filter.shows(s.band, band) && cluster.shows(s)).collect()
    }

    fn spot_table_in(&self, size: Size) -> El<'_> {
        let cluster = &self.settings.cluster;
        let spots = self.cluster_spots();
        let menu = |click: RightClick| Message::ClusterMenu(Some(click.at));
        if spots.is_empty() {
            return RightClickArea::new(container(weak(tr!("cluster-empty"))).padding(6).width(Fill).height(Fill), menu).into();
        }
        let needed: f32 = WIDTHS.iter().sum();
        let Bars { gutter, available, viewport_height } = bars(size, needed, spots.len());
        let widths = fit_widths(&WIDTHS, available);
        let total = needed.max(available);
        let names: [_; WIDTHS.len()] = [
            tr!("cluster-col-age"),
            tr!("cluster-col-dx"),
            tr!("col-khz"),
            crate::i18n::field_label(oxilog_core::field::MODE),
            tr!("cluster-col-spotter"),
            tr!("cluster-col-comment"),
            "SOTA".to_owned(),
            tr!("cluster-col-server"),
        ];
        let cell = |content: El<'static>, w: f32| -> El<'static> { container(content).width(w).height(ROW_H).padding([3, 4]).clip(true).into() };
        let header = row(names.into_iter().zip(widths.iter().copied()).map(|(n, w)| cell(Ellipsis::new(n, 13.0).font(bold()).into(), w)));
        let rows_height = spots.len() as f32 * ROW_H;
        let offset = self.scroll[TableId::Spots as usize].min((rows_height - viewport_height).max(0.0));
        let first = ((offset / ROW_H).floor().max(0.0) as usize).min(spots.len());
        let count = ((viewport_height / ROW_H).ceil() as usize + 2).min(spots.len() - first);
        let mut body = column![Space::new().height(first as f32 * ROW_H)];
        let now = unix_now();
        let me = crate::map::positions(self).0;
        let menu_open = self.cluster_menu.is_some() || self.server_menu.is_some();
        for (n, s) in spots[first..first + count].iter().enumerate() {
            let t13 = |v: String| -> El<'static> { Ellipsis::new(v, 13.0).into() };
            // Oznaczenie kraju trafia na znak DX, a oznaczenie pasma na częstotliwość.
            let look = self.spot_look(s);
            let marks = look.marks;
            let marked_text = |value: String, marked: bool| -> El<'static> {
                let label = Ellipsis::new(value, 13.0);
                if marked { label.font(bold()).into() } else { label.into() }
            };
            // Bieżące nazwy widocznych źródeł; usunięte serwery pomijane (D2).
            let servers = cluster.source_names(s);
            let cells: [El<'static>; WIDTHS.len()] = [
                t13(age(now, s.time)),
                Ellipsis::new(s.dx_call.clone(), 13.0).font(bold()).into(),
                marked_text(format_khz(Some(s.freq_hz)), marks.band.is_some()),
                marked_text(s.mode.unwrap_or_default().to_owned(), marks.mode.is_some()),
                t13(s.spotter.clone()),
                t13(s.comment.clone()),
                marked_text(s.sota_ref.clone().unwrap_or_default(), marks.sota.is_some()),
                t13(servers.join(", ")),
            ];
            let selected = self.spot_selected == Some(s.id);
            let odd = (first + n) % 2 == 1;
            let cell_marks: [_; WIDTHS.len()] = [None, marks.row, marks.band, marks.mode, None, None, marks.sota, None];
            let line_cells = cells.into_iter().zip(widths.iter().copied()).zip(cell_marks).enumerate().map(|(column, ((c, w), m))| {
                container(cell(c, w))
                    .style(move |t: &Theme| container::Style { text_color: cell_color(t, look, column, m), ..Default::default() })
                    .into()
            });
            let line = container(row(line_cells)).style(move |theme| spot_row_style(theme, look.multiplier, selected, odd));
            let line = mouse_area(line).on_press(Message::SpotClick(s.id)).on_double_click(Message::SpotOpen(s.id));
            body = body.push(super::spot_hint::with_hint(line, (!menu_open).then(|| self.spot_hint(s, me, now))));
        }
        body = body.push(Space::new().height((spots.len() - first - count) as f32 * ROW_H));
        let rows = scrollable(body.width(total))
            .direction(vertical_bar())
            .width(total + gutter)
            .height(Fill)
            .on_scroll(|vp| Message::Scrolled(TableId::Spots, vp.absolute_offset().y));
        let table = scrollable(column![header, rule::horizontal(HEADER_RULE_H), rows].width(total + gutter).height(Fill))
            .direction(horizontal_bar())
            .width(Fill)
            .height(Fill);
        // Nagłówek nie ma menu.
        RightClickArea::new(table, menu).below(ROW_H + HEADER_RULE_H).into()
    }

    /// Karta Cluster: lista serwerów po lewej, pola wybranego po prawej, w układzie karty
    /// Profile QSO (improve-cluster-and-radio-settings D1).
    pub(super) fn cluster_tab(&self) -> El<'_> {
        let c: &ClusterSettings = &self.settings.cluster;
        let mut list = column![].spacing(4);
        for s in &c.servers {
            let address = format!("{}:{}", s.host, s.port);
            let item = if s.name.trim().is_empty() {
                column![Ellipsis::new(address, SIZE)]
            } else {
                column![Ellipsis::new(s.name.clone(), SIZE), Ellipsis::new(address, SIZE)]
            };
            let style = if self.cluster_edit == Some(s.id) { style::selected_item } else { button::text };
            list = list.push(button(item).padding([2, 6]).width(Fill).style(style).on_press(Message::ClusterEdit(s.id)));
        }
        let list = column![
            btn(tr!("settings-cluster-add"), Some(Message::ClusterAdd)).width(Fill),
            vscroll(list).id(SERVER_LIST_ID).height(Fill),
        ]
        .spacing(8)
        .width(crate::table::font_width(PROFILE_LIST_W));
        let fields: El<'_> = match self.cluster_edit.and_then(|id| c.server(id)) {
            Some(s) => self.server_fields(s),
            None => label(tr!("settings-cluster-empty")),
        };
        let panes = row![list, rule::vertical(1), container(fields).width(Fill).height(Fill)].spacing(8);
        column![weak(tr!("settings-local-note")), panes].spacing(8).into()
    }

    /// Pola serwera, które działają od razu, i usuwanie pod nimi, widoczne bez przewijania.
    fn server_fields<'a>(&'a self, s: &'a ClusterServer) -> El<'a> {
        const LABEL_W: f32 = 110.0;
        let line = |name: String, field: text_input::TextInput<'a, Message>| {
            row![container(label(name)).width(LABEL_W), field].spacing(6).align_y(Alignment::Center)
        };
        let edit = |field: ServerField| move |v| Message::ClusterField(field, v);
        let mut fields = column![
            line(tr!("settings-cluster-name"), input("", &s.name, 0.0, edit(ServerField::Name)).width(Fill)),
            line(tr!("settings-cluster-host"), input("dxc.example.org", &s.host, 0.0, edit(ServerField::Host)).width(Fill)),
            line(tr!("settings-rig-port"), input("7300", &self.cluster_port_edit, 80.0, edit(ServerField::Port))),
        ]
        .spacing(6);
        if self.cluster_port_edit.trim().parse::<u16>().ok().filter(|p| *p > 0).is_none() {
            fields = fields.push(error(tr!("settings-rig-port-invalid")));
        }
        fields = fields
            .push(line(tr!("settings-cluster-login"), input(&tr!("settings-cluster-login-hint"), &s.login, 120.0, edit(ServerField::Login))))
            .push(weak(tr!("settings-cluster-note")))
            .push(row![container(label(tr!("settings-cluster-format"))).width(LABEL_W)].extend(FormatChoice::ALL.map(|f| {
                radio(f.name(), f, Some(s.spot_format), Message::ClusterFormat).size(14).text_size(SIZE).into()
            })).spacing(12).align_y(Alignment::Center))
            .push(weak(tr!("settings-cluster-format-note")))
            .push(column![label(tr!("settings-cluster-commands")), input("", &s.login_commands, 0.0, edit(ServerField::Commands)).width(Fill)].spacing(2))
            .push(weak(tr!("settings-cluster-commands-note")))
            .push(checkbox(s.connect_on_start).label(tr!("settings-cluster-on-start")).on_toggle(Message::ClusterOnStart).style(style::check).size(14).text_size(SIZE))
            .push(checkbox(s.no_spots).label(tr!("settings-cluster-no-spots")).on_toggle(Message::ClusterNoSpots).style(style::check).size(14).text_size(SIZE))
            .push(weak(tr!("settings-cluster-no-spots-note")));
        column![
            vscroll(fields).id(SERVER_FIELDS_ID).height(Fill),
            rule::horizontal(1),
            btn(tr!("settings-cluster-remove"), Some(Message::ClusterRemove)),
        ]
        .spacing(8)
        .into()
    }

    /// WSJT-X na karcie Ogólne (add-wsjt-x-udp D1): włączenie, port i stan nasłuchu.
    pub(super) fn wsjtx_settings(&self) -> El<'_> {
        let w = &self.settings.wsjtx;
        let mut col = column![
            strong("WSJT-X"),
            weak(tr!("settings-wsjtx-note")),
            checkbox(w.enabled).label(tr!("settings-wsjtx-enabled")).on_toggle(Message::WsjtxEnabled).style(style::check).size(14).text_size(SIZE),
            labelled(tr!("settings-wsjtx-port"), input("2237", &self.wsjtx_port_edit, 80.0, Message::WsjtxPort)),
        ]
        .spacing(6);
        if self.wsjtx_port_edit.trim().parse::<u16>().ok().filter(|p| *p > 0).is_none() {
            col = col.push(error(tr!("settings-rig-port-invalid")));
        }
        if w.enabled {
            col = col.push(match (&self.wsjtx.error, &self.wsjtx.cmd) {
                (Some(e), _) => error(tr!("settings-wsjtx-failed", port = w.port.to_string(), error = e.as_str())),
                (None, Some(_)) => weak(tr!("settings-wsjtx-listening", port = w.port.to_string())),
                (None, None) => weak(tr!("settings-wsjtx-starting")),
            });
        }
        col.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// show-spot-age 1.1.
    #[test]
    fn wiek_spotu() {
        use crate::i18n::{Lang, set_lang};
        for (lang, now) in [(Lang::Pl, "Teraz"), (Lang::En, "Now")] {
            set_lang(lang);
            for (seconds, expected) in [(-120, now), (0, now), (59, now), (60, "1 min"), (330, "5 min"), (3600, "60 min")] {
                assert_eq!(age(1_000_000 + seconds, 1_000_000), expected, "{seconds} s");
            }
        }
    }

    #[test]
    fn mnoznik_i_zaznaczenie_w_obu_motywach() {
        for theme in [Theme::Light, Theme::Dark] {
            let palette = theme.extended_palette();
            let normal = spot_row_style(&theme, false, false, false);
            assert_eq!(normal.background, None);
            let ordinary_selected = spot_row_style(&theme, false, true, true);
            assert_eq!(ordinary_selected.background, Some(palette.primary.weak.color.into()));
            let multiplier = spot_row_style(&theme, true, false, false);
            assert_eq!(multiplier.background, Some(palette.success.weak.color.into()));
            assert_eq!(multiplier.border.width, 0.0);
            let selected_multiplier = spot_row_style(&theme, true, true, true);
            assert_eq!(selected_multiplier.background, multiplier.background);
            assert_eq!(selected_multiplier.border.color, palette.primary.strong.color);
            assert_eq!(selected_multiplier.border.width, 2.0);
        }
    }
}
