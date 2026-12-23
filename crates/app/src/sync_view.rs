//! Okna synchronizacji logów (add-log-sync-network, grupa 4): udostępniony log i „Logi w sieci”.

use iced::widget::column;
use oxilog_core::sync::{ProfileQuestion, QuestionKind};

use super::*;
use crate::app::sync_app::{Action, Busy, LogsWindow, Share, Stage, difference};
use crate::sync_client::FoundLog;

fn act(a: Action) -> Message {
    Message::Sync(a)
}

/// Wysokość listy: tyle, ile trzeba, najwyżej 260 px.
fn list_height(rows: usize) -> Length {
    Length::Fixed((rows as f32 * 24.0 + 8.0).min(260.0))
}

/// Adresy do wpisania na drugim komputerze.
pub(crate) fn share_addresses(share: &Share) -> Vec<String> {
    share.running.iter().flat_map(|(port, addrs)| addrs.iter().map(move |a| format!("{a}:{port}"))).collect()
}

/// Opis logu na liście.
pub(crate) fn log_title(l: &FoundLog) -> String {
    match &l.incompatible {
        None => format!("{} · {} · {}", l.station, l.log, l.address),
        Some(v) => {
            let theirs = if v.is_empty() { tr!("sync-version-unknown") } else { v.clone() };
            format!("{} · {} · {}", l.station, l.address, tr!("sync-list-version", ours = crate::sync_api::VERSION, theirs = theirs))
        }
    }
}

/// Wiersze pytania o kopię albo duplikat profilu.
pub(crate) fn question_lines(q: &ProfileQuestion) -> Vec<String> {
    match q.kind {
        QuestionKind::Copy => {
            let differences = q.differences();
            std::iter::once(tr!("sync-question-copy", name = q.slave.name.as_str())).chain(differences.iter().map(|d| format!("  {}", difference(d)))).collect()
        }
        QuestionKind::Duplicate => vec![tr!("sync-question-duplicate", name = q.master.name.as_str())],
    }
}

fn title_row(title: String, close: Option<Message>) -> El<'static> {
    row![strong(title), Space::new().width(Fill), button(text("×")).style(button::text).on_press_maybe(close)].into()
}

fn lines_view(lines: Vec<String>) -> El<'static> {
    let mut list = column![].spacing(4);
    for l in lines {
        list = list.push(label(l));
    }
    container(vscroll(list).height(Length::Shrink)).max_height(300.0).into()
}

impl App {
    /// Okno z adresem udostępnionego logu.
    pub(super) fn sync_share_dialog<'a>(&'a self, share: &'a Share) -> El<'a> {
        let close = act(Action::ShareWindow(false));
        let mut body = column![title_row(tr!("sync-share-title"), Some(close.clone())), label(tr!("sync-share-log", log = share.target.log.as_str()))].spacing(10);
        if share.running.is_none() {
            body = body.push(label(tr!("sync-share-starting")));
        } else {
            let addresses = share_addresses(share);
            if addresses.is_empty() {
                body = body.push(warn(tr!("sync-share-no-address")));
            } else {
                body = body.push(label(tr!("sync-share-address")));
                for a in addresses {
                    body = body.push(text(a).size(18).font(bold()));
                }
            }
        }
        if share.discovery_error.is_some() {
            body = body.push(warn(tr!("sync-share-no-discovery")));
        }
        body.push(warn(tr!("sync-share-warning")))
            .push(row![
                Space::new().width(Fill),
                btn(tr!("sync-share-stop"), Some(Message::Cmd(crate::state::Command::ShareLog))),
                btn(tr!("report-close"), Some(close)),
            ]
            .spacing(8))
            .into()
    }

    /// Okno „Logi w sieci”.
    pub(super) fn sync_logs_dialog<'a>(&'a self, w: &'a LogsWindow) -> El<'a> {
        let back = (!w.locked()).then(|| act(Action::Back));
        let body = column![title_row(tr!("sync-logs-title"), back.clone())].spacing(10);
        let buttons = row![Space::new().width(Fill)].spacing(8);
        match &w.stage {
            Stage::List => self.sync_list(w, body, buttons),
            Stage::Busy(busy) => {
                let what = match busy {
                    Busy::Connecting => tr!("sync-connecting"),
                    Busy::Downloading => tr!("sync-downloading"),
                    Busy::Importing => tr!("sync-importing"),
                    Busy::Sending => tr!("sync-sending"),
                };
                body.push(label(what)).push(buttons.push(btn(tr!("edit-cancel"), back))).into()
            }
            Stage::Profiles(picked) => {
                let profiles = self.core.log.as_ref().map(|l| l.profiles.as_slice()).unwrap_or_default();
                let mut list = column![].spacing(6);
                for p in profiles {
                    let id = p.id;
                    list = list.push(checkbox(picked.contains(&id)).label(p.name.clone()).style(style::check).size(14).text_size(SIZE).on_toggle(move |on| act(Action::PickProfile(id, on))));
                }
                body.push(label(tr!("sync-send-choose")))
                    .push(vscroll(list).height(list_height(profiles.len())))
                    .push(weak(tr!("sync-send-hint")))
                    .push(buttons.push(btn(tr!("edit-cancel"), back)).push(btn(tr!("sync-send"), (!picked.is_empty()).then(|| act(Action::SendProfiles)))))
                    .into()
            }
            Stage::Approval(questions) => {
                let intro = if w.sending() { tr!("sync-approval-send") } else { tr!("sync-approval-import") };
                body.push(label(intro))
                    .push(lines_view(questions.iter().flat_map(question_lines).collect()))
                    .push(buttons.push(btn(tr!("edit-cancel"), back)).push(btn(tr!("sync-approve"), Some(act(Action::Approve)))))
                    .into()
            }
            Stage::Result(lines, failed) => {
                let content = if *failed && lines.len() == 1 { error(lines[0].clone()) } else { lines_view(lines.clone()) };
                body.push(content).push(buttons.push(btn(tr!("sync-back"), back))).into()
            }
        }
    }

    fn sync_list<'a>(&'a self, w: &'a LogsWindow, body: iced::widget::Column<'a, Message>, buttons: iced::widget::Row<'a, Message>) -> El<'a> {
        let logs = w.logs();
        let mut body = body;
        if logs.is_empty() {
            body = body.push(label(tr!("sync-list-searching"))).push(weak(tr!("sync-list-empty")));
        } else {
            let selected = w.selected().map(|s| s.address.as_str());
            let index = logs.iter().position(|l| Some(l.address.as_str()) == selected);
            let mut list = column![].spacing(6);
            for (i, l) in logs.iter().enumerate() {
                list = list.push(if l.incompatible.is_some() {
                    warn(log_title(l))
                } else {
                    let address = l.address.clone();
                    radio(log_title(l), i, index, move |_| act(Action::Select(address.clone()))).size(14).text_size(SIZE).into()
                });
            }
            body = body.push(vscroll(list).height(list_height(logs.len())));
        }
        if w.discovery_error.is_some() {
            body = body.push(warn(tr!("sync-list-no-discovery")));
        }
        let mut address = input("192.168.1.20:51234", &w.address, 220.0, |v| act(Action::Address(v))).on_submit(act(Action::Connect));
        if w.address_error.is_some() {
            address = address.style(style::field_error);
        }
        body = body.push(row![labelled(tr!("sync-address"), address), btn(tr!("sync-connect"), Some(act(Action::Connect)))].spacing(8).align_y(Alignment::Center));
        if let Some(e) = &w.address_error {
            body = body.push(error(e.clone()));
        }
        let ready = w.selected().is_some();
        let send: El<'a> = btn(tr!("sync-send-profiles"), ready.then(|| act(Action::ChooseProfiles))).into();
        let download: El<'a> = btn(tr!("sync-download"), ready.then(|| act(Action::Download))).into();
        body.push(buttons.push(send).push(download)).into()
    }
}
