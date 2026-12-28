//! Okno „Aktualizacja” (add-self-update D5, D6): stany, kolejność instalacji i wpisy Dziennika.

use std::sync::Arc;

use iced::futures::{SinkExt, StreamExt, channel::mpsc};
use iced::widget::markdown;

use super::*;
use crate::hamlib::{OS, Os};
use crate::updates::{self, AfterExit, Checked, Copy, SOURCE, Source, UpdateError};

/// Nowsza wersja pokazana w oknie.
#[derive(Debug, Clone)]
pub struct Available {
    pub update: Box<cargo_packager_updater::Update>,
    pub notes: Vec<markdown::Item>,
}

/// Etap, na którym aktualizacja się nie udała.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Check,
    Download,
    Install,
}

#[derive(Debug, Clone, Default)]
pub enum State {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(Available),
    /// Pobrana część w procentach; `None`, gdy serwer nie podał rozmiaru.
    Downloading(Available, Option<f32>),
    Installing(Available),
    Failed(Stage, UpdateError),
}

#[derive(Debug, Clone)]
pub enum Action {
    Check,
    Start,
    Cancel,
    /// Wyniki z numerem próby: wynik starszej próby jest pomijany.
    Checked(u32, Result<Checked, UpdateError>),
    Progress(u32, Option<f32>),
    Downloaded(u32, Result<Arc<Vec<u8>>, UpdateError>),
    Installed(u32, Result<(), UpdateError>),
}

pub struct Updates {
    pub source: Source,
    pub copy: Copy,
    pub os: Os,
    pub state: State,
    attempt: u32,
}

impl Default for Updates {
    fn default() -> Self {
        Self { source: Source::default(), copy: Copy::current(), os: OS, state: State::Idle, attempt: 0 }
    }
}

/// Praca blokująca w osobnym wątku. Nie w puli tokio: na jej koniec czeka zamykanie programu,
/// a pobieranie może trwać długo.
fn in_thread(work: impl FnOnce(mpsc::UnboundedSender<Action>) + Send + 'static) -> Task<Message> {
    Task::run(
        iced::stream::channel(8, async move |mut out: mpsc::Sender<Action>| {
            let (tx, mut rx) = mpsc::unbounded();
            std::thread::spawn(move || work(tx));
            while let Some(action) = rx.next().await {
                if out.send(action).await.is_err() {
                    break;
                }
            }
        }),
        Message::Update,
    )
}

impl App {
    /// Pomoc → Sprawdź aktualizacje…: okno na wierzch i sprawdzenie, chyba że już coś trwa.
    pub(super) fn check_updates(&mut self) -> Task<Message> {
        self.ws.open(WindowKind::Update);
        let raise = self.raise(WindowKind::Update);
        let busy = matches!(self.updates.state, State::Checking | State::Downloading(..) | State::Installing(_));
        if busy { raise } else { Task::batch([raise, self.update_action(Action::Check)]) }
    }

    pub(super) fn update_action(&mut self, action: Action) -> Task<Message> {
        let current = self.updates.attempt;
        match action {
            Action::Check => {
                if !self.settings.internet {
                    self.updates.state = State::Failed(Stage::Check, UpdateError::Offline);
                    return Task::none();
                }
                self.updates.attempt += 1;
                self.updates.state = State::Checking;
                let (attempt, source) = (self.updates.attempt, self.updates.source.clone());
                in_thread(move |tx| {
                    let _ = tx.unbounded_send(Action::Checked(attempt, updates::check(&source)));
                })
            }
            Action::Checked(attempt, result) if attempt == current => {
                let running = &self.updates.source.version;
                self.updates.state = match result {
                    Ok(Checked { latest, update: Some(update) }) => {
                        crate::applog::info(SOURCE, format!("Update check: version {latest} is available, running {running}"));
                        let notes = markdown::parse(update.body.as_deref().unwrap_or_default()).collect();
                        State::Available(Available { update, notes })
                    }
                    Ok(Checked { latest, update: None }) => {
                        crate::applog::info(SOURCE, format!("Update check: up to date, latest version {latest}, running {running}"));
                        State::UpToDate
                    }
                    Err(e) => {
                        crate::applog::error(SOURCE, format!("Update check failed, running {running}: {e}"));
                        State::Failed(Stage::Check, e)
                    }
                };
                Task::none()
            }
            Action::Start => {
                let State::Available(found) = &self.updates.state else { return Task::none() };
                if self.updates.copy != Copy::Updatable {
                    return Task::none();
                }
                if !self.settings.internet {
                    self.updates.state = State::Failed(Stage::Download, UpdateError::Offline);
                    return Task::none();
                }
                let found = found.clone();
                let update = found.update.clone();
                self.updates.attempt += 1;
                let attempt = self.updates.attempt;
                self.updates.state = State::Downloading(found, None);
                in_thread(move |tx| {
                    // Najwyżej jeden komunikat na procent.
                    let shown = std::cell::Cell::new(-1);
                    let result = updates::download(&update, |done, total| {
                        let percent = total.filter(|t| *t > 0).map(|t| (done * 100 / t) as i32);
                        if let Some(p) = percent.filter(|p| *p != shown.get()) {
                            shown.set(p);
                            let _ = tx.unbounded_send(Action::Progress(attempt, Some(p as f32)));
                        }
                    });
                    let _ = tx.unbounded_send(Action::Downloaded(attempt, result.map(Arc::new)));
                })
            }
            Action::Progress(attempt, percent) if attempt == current => {
                if let State::Downloading(_, shown) = &mut self.updates.state {
                    *shown = percent;
                }
                Task::none()
            }
            Action::Cancel => {
                match std::mem::take(&mut self.updates.state) {
                    State::Downloading(found, _) => {
                        crate::applog::info(SOURCE, format!("Update to {} cancelled", found.update.version));
                        self.updates.attempt += 1;
                        self.updates.state = State::Available(found);
                    }
                    other => self.updates.state = other,
                }
                Task::none()
            }
            Action::Downloaded(attempt, result) if attempt == current => {
                let State::Downloading(found, _) = &self.updates.state else { return Task::none() };
                let found = found.clone();
                let version = &found.update.version;
                let bytes = match result {
                    Ok(bytes) => bytes,
                    Err(e) => {
                        let what = if matches!(e, UpdateError::Signature(_) | UpdateError::WrongPackage { .. }) { "rejected" } else { "download failed" };
                        crate::applog::error(SOURCE, format!("Update to {version} {what}: {e}"));
                        self.updates.state = State::Failed(Stage::Download, e);
                        return Task::none();
                    }
                };
                crate::applog::info(SOURCE, format!("Installing update {version}, running {}", self.updates.source.version));
                self.updates.state = State::Installing(found.clone());
                if self.updates.os == Os::Windows {
                    // Instalator kończy proces, więc rusza po zapisaniu ustawień i zamknięciu logu.
                    updates::after_exit(AfterExit::Install(found.update, bytes));
                    return self.quit();
                }
                // W puli tokio: zamykanie programu poczeka na koniec podmiany plików.
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || found.update.install(Arc::unwrap_or_clone(bytes)).map_err(UpdateError::from))
                            .await
                            .unwrap_or_else(|e| Err(UpdateError::Other(e.to_string())))
                    },
                    move |result| Message::Update(Action::Installed(attempt, result)),
                )
            }
            Action::Installed(attempt, result) if attempt == current => {
                let State::Installing(found) = &self.updates.state else { return Task::none() };
                match result {
                    Ok(()) => {
                        updates::after_exit(AfterExit::Restart(found.update.extract_path.clone()));
                        self.quit()
                    }
                    Err(e) => {
                        crate::applog::error(SOURCE, format!("Installing update {} failed: {e}", found.update.version));
                        self.updates.state = State::Failed(Stage::Install, e);
                        Task::none()
                    }
                }
            }
            Action::Checked(..) | Action::Progress(..) | Action::Downloaded(..) | Action::Installed(..) => Task::none(),
        }
    }

    /// Zamknięcie okna anuluje sprawdzanie i pobieranie; rozpoczętej podmiany już nie.
    pub(super) fn sync_update_window(&mut self) {
        if self.ws.is_open(WindowKind::Update) || matches!(self.updates.state, State::Idle | State::Installing(_)) {
            return;
        }
        match &self.updates.state {
            State::Downloading(found, _) => crate::applog::info(SOURCE, format!("Update to {} cancelled", found.update.version)),
            State::Checking => crate::applog::info(SOURCE, "Update check cancelled"),
            _ => {}
        }
        self.updates.attempt += 1;
        self.updates.state = State::Idle;
    }
}
