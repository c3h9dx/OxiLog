//! Okno Cluster i karta Cluster w Ustawieniach (zmiana `add-dx-cluster`, design.md D5).
//! Podmoduł `ui`: korzysta z jego pomocniczych widżetów.

use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{Space, button, checkbox, column, container, mouse_area, pick_list, radio, row, rule, scrollable, text};
use iced::{Alignment, Fill, Length, Theme};

use super::{El, SIZE, btn, error, input, labelled, pick, weak};
use crate::app::{App, ClusterFilterChoice, Message, ServerField, TableId};
use crate::cluster::{BandFilter, ClusterSettings, ClusterStatus, FILTER_BANDS};
use crate::fields::format_khz;
use crate::style;
use crate::table::{ROW_H, bold};

const WIDTHS: [f32; 8] = [52.0, 110.0, 76.0, 56.0, 96.0, 260.0, 96.0, 110.0];

impl App {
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

    fn spot_table_in(&self, available: f32) -> El<'_> {
        let band = self.core.log.as_ref().map(|l| l.entry.band.as_str()).unwrap_or("");
        let filter = &self.settings.cluster.band_filter;
        let spots: Vec<_> = self.spots.spots().iter().filter(|s| filter.shows(s.band, band)).collect();
        if spots.is_empty() {
            return container(weak(tr!("cluster-empty"))).padding(6).height(Fill).into();
        }
        let widths = crate::table::fit_widths(&WIDTHS, available - crate::table::SCROLLBAR_W);
        let total: f32 = widths.iter().sum();
        let names: [_; WIDTHS.len()] = [
            tr!("cluster-col-time"),
            tr!("cluster-col-dx"),
            tr!("col-khz"),
            crate::i18n::field_label(hlog_core::field::MODE),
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
        for (n, s) in spots[first..first + count].iter().enumerate() {
            let t = s.time.rem_euclid(86_400);
            let t13 = |v: String| -> El<'static> { text(v).size(13).into() };
            // Oznaczenie kraju trafia na znak DX, a oznaczenie pasma na częstotliwość.
            let contest = self.contest_spot(s);
            let marks = match contest {
                Some(status) => crate::dxcc_state::SpotMarks {
                    row: status.call_new.then_some(crate::dxcc_state::Mark::New),
                    ..Default::default()
                },
                None => self.spot_marks.get(&s.id).copied().unwrap_or_default(),
            };
            let multiplier = contest.is_some_and(|status| status.multiplier);
            let marked_text = |value: String, marked: bool| -> El<'static> {
                let label = text(value).size(13);
                if marked { label.font(bold()).into() } else { label.into() }
            };
            // Bieżące nazwy serwerów źródłowych; usunięte serwery pomijane (D2).
            let servers: Vec<&str> = s.sources.iter().filter_map(|id| self.settings.cluster.server(*id)).map(|sv| sv.name.as_str()).collect();
            let cells: [El<'static>; WIDTHS.len()] = [
                t13(format!("{:02}:{:02}", t / 3600, t % 3600 / 60)),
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
            let line_cells = cells.into_iter().zip(widths.iter().copied()).zip(cell_marks).map(|((c, w), m)| match m {
                None => cell(c, w),
                Some(m) => container(cell(c, w))
                    .style(move |t: &Theme| container::Style {
                        text_color: Some(style::spot_mark_text(t, m)),
                        ..Default::default()
                    })
                    .into(),
            });
            let line = container(row(line_cells)).style(move |t: &Theme| {
                let p = t.extended_palette();
                let (bg, fg) = if multiplier {
                    (Some(p.success.weak.color), Some(p.success.weak.text))
                } else if selected {
                    (Some(p.primary.weak.color), Some(p.primary.weak.text))
                } else if odd {
                    (Some(p.background.weak.color), None)
                } else {
                    (None, None)
                };
                let border = if selected && multiplier {
                    iced::Border { color: p.primary.strong.color, width: 2.0, ..Default::default() }
                } else {
                    iced::Border::default()
                };
                container::Style { background: bg.map(Into::into), text_color: fg, border, ..Default::default() }
            });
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
        col.into()
    }
}
