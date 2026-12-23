//! Okno Cluster i karta Cluster w Ustawieniach (zmiana `add-dx-cluster`, design.md D5).
//! Podmoduł `ui`: korzysta z jego pomocniczych widżetów.

use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{Space, button, checkbox, column, container, mouse_area, pick_list, radio, row, rule, scrollable, text};
use iced::{Alignment, Fill, Length, Theme};

use super::{El, SIZE, btn, error, input, labelled, pick, weak};
use crate::app::{App, ClusterFilterChoice, Message, ServerField, TableId, unix_now};
use crate::cluster::{BandFilter, ClusterSettings, ClusterStatus, FILTER_BANDS};
use crate::dxcc_state::{Mark, SpotMarks};
use crate::fields::format_khz;
use crate::style;
use crate::table::{ROW_H, bold};

const WIDTHS: [f32; 8] = [52.0, 110.0, 76.0, 56.0, 96.0, 260.0, 96.0, 110.0];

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
fn age(now: i64, time: i64) -> String {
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

    pub(super) fn cluster_window(&self) -> El<'_> {
        let c = &self.settings.cluster;
        // Każdy serwer: pole wyboru „połączony” i stan połączenia (kilka serwerów naraz, D1).
        let mut servers = row![].spacing(14).align_y(Alignment::Center);
        for s in &c.servers {
            let conn = self.clusters.get(&s.id);
            let status = match conn.map(|c| c.status) {
                None => tr!("cluster-status-off"),
                Some(ClusterStatus::Connecting) => tr!("cluster-status-connecting"),
                Some(ClusterStatus::Connected) => tr!("cluster-status-connected"),
                Some(ClusterStatus::Disconnected) => tr!("cluster-status-disconnected"),
            };
            let id = s.id;
            servers = servers.push(
                row![
                    checkbox(conn.is_some()).label(s.name.clone()).on_toggle(move |on| Message::ClusterToggle(id, on)).style(style::check).size(14).text_size(SIZE),
                    weak(status),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            );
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
            scrollable(servers).direction(Direction::Horizontal(Scrollbar::new().width(4).scroller_width(4))).width(Fill),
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
        col.into()
    }

    fn spot_table(&self) -> El<'_> {
        // Szerokości kolumn z dostępnej szerokości okna (D1).
        iced::widget::responsive(move |size| self.spot_table_in(size.width)).into()
    }

    /// Spoty w tabeli: w granicach pasma z karty QRG, pasujące do filtra pasm i z widocznego źródła.
    pub(crate) fn cluster_spots(&self) -> Vec<&oxilog_core::spot::Spot> {
        let band = self.core.log.as_ref().map(|l| l.entry.band.as_str()).unwrap_or("");
        let cluster = &self.settings.cluster;
        self.spots.spots().iter().filter(|s| !s.outside && cluster.band_filter.shows(s.band, band) && cluster.shows(s)).collect()
    }

    fn spot_table_in(&self, available: f32) -> El<'_> {
        let cluster = &self.settings.cluster;
        let spots = self.cluster_spots();
        if spots.is_empty() {
            return container(weak(tr!("cluster-empty"))).padding(6).height(Fill).into();
        }
        let widths = crate::table::fit_widths(&WIDTHS, available - crate::table::SCROLLBAR_W);
        let total: f32 = widths.iter().sum();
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
        let header = row(names.into_iter().zip(widths.iter().copied()).map(|(n, w)| cell(text(n).font(bold()).size(13).into(), w)));
        let scroll = self.scroll[TableId::Spots as usize];
        let first = ((scroll.offset / ROW_H).floor().max(0.0) as usize).min(spots.len());
        let count = ((scroll.height / ROW_H).ceil() as usize + 2).min(spots.len() - first);
        let mut body = column![Space::new().height(first as f32 * ROW_H)];
        let now = unix_now();
        for (n, s) in spots[first..first + count].iter().enumerate() {
            let t13 = |v: String| -> El<'static> { text(v).size(13).into() };
            // Oznaczenie kraju trafia na znak DX, a oznaczenie pasma na częstotliwość.
            let look = self.spot_look(s);
            let marks = look.marks;
            let marked_text = |value: String, marked: bool| -> El<'static> {
                let label = text(value).size(13);
                if marked { label.font(bold()).into() } else { label.into() }
            };
            // Bieżące nazwy widocznych źródeł; usunięte serwery pomijane (D2).
            let servers = cluster.source_names(s);
            let cells: [El<'static>; WIDTHS.len()] = [
                t13(age(now, s.time)),
                text(s.dx_call.clone()).size(13).font(bold()).into(),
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
            body = body.push(mouse_area(line).on_press(Message::SpotClick(s.id)).on_double_click(Message::SpotOpen(s.id)));
        }
        body = body.push(Space::new().height((spots.len() - first - count) as f32 * ROW_H));
        let rows = scrollable(body.width(total))
            .width(total)
            .height(Fill)
            .on_scroll(|vp| Message::Scrolled(TableId::Spots, vp.absolute_offset().y, vp.bounds().height));
        scrollable(column![header, rule::horizontal(1), rows].width(Length::Fixed(total)).height(Fill))
            .direction(Direction::Horizontal(Scrollbar::default()))
            .width(Fill)
            .height(Fill)
            .into()
    }

    pub(super) fn cluster_tab(&self) -> El<'_> {
        let c: &ClusterSettings = &self.settings.cluster;
        let mut col = column![weak(tr!("settings-local-note")), weak(tr!("settings-cluster-note")), rule::horizontal(1)].spacing(6);
        for s in &c.servers {
            let name = if s.name.trim().is_empty() { format!("{}:{}", s.host, s.port) } else { s.name.clone() };
            col = col.push(
                row![radio(name, s.id, self.cluster_edit, Message::ClusterEdit).size(14).text_size(SIZE), weak(format!("{}:{}", s.host, s.port))]
                    .spacing(10)
                    .align_y(Alignment::Center),
            );
        }
        let edited = self.cluster_edit.and_then(|id| c.server(id));
        col = col.push(
            row![btn(tr!("settings-cluster-add"), Some(Message::ClusterAdd)), btn(tr!("settings-cluster-remove"), edited.map(|_| Message::ClusterRemove))]
                .spacing(8),
        );
        if let Some(s) = edited {
            col = col.push(rule::horizontal(1));
            col = col.push(labelled(tr!("settings-cluster-name"), input("", &s.name, 220.0, |v| Message::ClusterField(ServerField::Name, v))));
            col = col.push(labelled(tr!("settings-cluster-host"), input("dxc.example.org", &s.host, 220.0, |v| Message::ClusterField(ServerField::Host, v))));
            col = col.push(labelled(tr!("settings-rig-port"), input("7300", &self.cluster_port_edit, 80.0, |v| Message::ClusterField(ServerField::Port, v))));
            if self.cluster_port_edit.trim().parse::<u16>().ok().filter(|p| *p > 0).is_none() {
                col = col.push(error(tr!("settings-rig-port-invalid")));
            }
            col = col.push(labelled(
                tr!("settings-cluster-login"),
                input(&tr!("settings-cluster-login-hint"), &s.login, 120.0, |v| Message::ClusterField(ServerField::Login, v)),
            ));
            col = col.push(
                checkbox(s.connect_on_start).label(tr!("settings-cluster-on-start")).on_toggle(Message::ClusterOnStart).style(style::check).size(14).text_size(SIZE),
            );
        }
        col.push(rule::horizontal(1)).push(self.wsjtx_settings()).into()
    }

    /// WSJT-X (add-wsjt-x-udp D1): włączenie, port i stan nasłuchu.
    fn wsjtx_settings(&self) -> El<'_> {
        let w = &self.settings.wsjtx;
        let mut col = column![
            text("WSJT-X").font(bold()).size(SIZE),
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
