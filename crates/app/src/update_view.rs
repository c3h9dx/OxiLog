//! Widok okna „Aktualizacja” (add-self-update D5).

use iced::widget::{Space, column, container, progress_bar, row};
use iced::{Element, Fill};

use super::{El, Message, btn, document_view, error, label, strong, vscroll, warn, weak};
use crate::app::App;
use crate::app::update_app::{Action, Available, Stage, State};
use crate::hamlib::Os;
use crate::updates::{Copy, RELEASE_PAGE, UpdateError};

fn page_button() -> El<'static> {
    btn(tr!("update-open-page"), Some(Message::OpenUrl(RELEASE_PAGE.into()))).into()
}

fn failure(stage: Stage, e: &UpdateError) -> String {
    let reason = match e {
        UpdateError::Offline => tr!("service-offline"),
        UpdateError::NoRelease => tr!("update-no-release"),
        UpdateError::NoPackage => tr!("update-no-package"),
        UpdateError::Signature(_) => tr!("update-bad-signature"),
        UpdateError::WrongPackage { .. } => tr!("update-wrong-package"),
        UpdateError::Other(text) => text.clone(),
    };
    match stage {
        Stage::Check => tr!("update-check-failed", error = reason),
        Stage::Download => tr!("update-download-failed", error = reason),
        Stage::Install => tr!("update-install-failed", error = reason),
    }
}

impl App {
    pub(super) fn update_window(&self) -> El<'_> {
        let running = || label(tr!("update-running", version = self.updates.source.version.as_str()));
        let act = |key: &'static str, action: Action| btn(tr!(key), Some(Message::Update(action)));
        let (body, buttons): (El<'_>, _) = match &self.updates.state {
            State::Idle => (running(), row![act("update-check", Action::Check)]),
            State::Checking => (column![strong(tr!("update-checking")), running()].spacing(8).into(), row![]),
            State::UpToDate => (column![strong(tr!("update-current")), running()].spacing(8).into(), row![act("update-check", Action::Check)]),
            State::Available(found) => self.available_update(found),
            State::Downloading(found, percent) => {
                let text = match percent {
                    Some(p) => tr!("update-downloading-percent", version = found.update.version.as_str(), percent = p.round() as i64),
                    None => tr!("update-downloading", version = found.update.version.as_str()),
                };
                let bar = progress_bar(0.0..=100.0, percent.unwrap_or_default()).girth(8);
                (column![strong(text), bar].spacing(8).into(), row![act("edit-cancel", Action::Cancel)])
            }
            State::Installing(found) => (strong(tr!("update-installing", version = found.update.version.as_str())), row![]),
            State::Failed(stage, e) => {
                let mut buttons = row![act("update-retry", Action::Check)];
                if *stage != Stage::Check {
                    buttons = buttons.push(page_button());
                }
                (vscroll(column![error(failure(*stage, e)), running()].spacing(8).width(Fill)).into(), buttons)
            }
        };
        let buttons = row![Space::new().width(Fill), buttons.spacing(8)];
        column![container(body).width(Fill).height(Fill), buttons].spacing(10).padding(12).into()
    }

    fn available_update<'a>(&'a self, found: &'a Available) -> (El<'a>, iced::widget::Row<'a, Message>) {
        let version = found.update.version.as_str();
        let mut body = column![strong(tr!("update-available", version = version)), label(tr!("update-running", version = self.updates.source.version.as_str()))].spacing(8);
        body = body.push(if found.notes.is_empty() { Element::from(Space::new().height(Fill)) } else { document_view::document(&found.notes) });
        let button = match self.updates.copy {
            Copy::Updatable => {
                body = body.push(warn(tr!("update-will-close")));
                if self.updates.os == Os::Windows {
                    body = body.push(warn(tr!("update-other-copies")));
                }
                btn(tr!("update-start"), Some(Message::Update(Action::Start))).into()
            }
            Copy::Translocated => {
                body = body.push(label(tr!("update-translocated")));
                page_button()
            }
            Copy::Unpackaged => {
                body = body.push(label(tr!("update-unpackaged")));
                page_button()
            }
        };
        if self.updates.copy != Copy::Updatable {
            body = body.push(weak(RELEASE_PAGE));
        }
        (body.into(), row![button])
    }
}
