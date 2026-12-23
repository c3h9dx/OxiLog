//! Okno „Problematyczne wpisy” (add-import-problems-window): rekordy ADIF, których dane nie
//! trafiły do logu, z komentarzami; kopiowanie i zapis do pliku.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use iced::Task;
use iced::widget::{operation, text_editor};
use oxilog_core::adif::{Problem, header_fields, write_problems};

use crate::app::{App, Message};

/// Najwięcej wpisów w polu tekstowym; „Kopiuj” i „Zapisz .adi…” obejmują wszystkie.
pub const SHOWN: usize = 500;
/// Pole tekstowe okna.
pub const EDITOR_ID: &str = "problems-text";

/// Wpisy jednego importu, wspólne dla podsumowania i okna.
pub type Problems = Arc<Vec<Problem>>;

/// Podsumowanie polecenia pokazywane w oknie głównym.
#[derive(Debug, Clone)]
pub struct Report {
    pub title: String,
    pub lines: Vec<String>,
    /// Puste: podsumowanie bez przycisku „Pokaż problematyczne”.
    pub problems: Problems,
}

/// Otwarte okno. Ma własne wpisy, więc nowe podsumowanie w tle go nie zmienia (D5).
pub struct ProblemsView {
    pub problems: Problems,
    pub content: text_editor::Content,
    /// Trwa kopiowanie, wybór pliku albo zapis.
    pub busy: bool,
    /// Błąd ostatniego kopiowania albo zapisu.
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Action {
    Open(Problems),
    /// Wstawienie tekstu do pola, które ma już rozmiar na ekranie.
    Fill,
    Close,
    /// Działanie w polu tekstowym; zmiany tekstu są pomijane.
    Editor(text_editor::Action),
    Copy,
    /// Gotowy tekst do schowka.
    Copied(Problems, Result<String, String>),
    Save,
    /// Plik wybrany do zapisu (`None`: rezygnacja).
    File(Problems, Option<PathBuf>),
    Saved(Problems, PathBuf, Result<(), String>),
}

pub(crate) fn text(problems: &[Problem]) -> String {
    write_problems(&header_fields(&oxilog_core::time::now_utc()), problems)
}

/// Zapis wszystkich wpisów; plik przerwanego zapisu jest usuwany.
pub(crate) fn save(problems: &[Problem], path: &Path) -> std::io::Result<()> {
    let mut file = std::fs::File::create(path)?;
    let r = file.write_all(text(problems).as_bytes());
    drop(file);
    if r.is_err() {
        let _ = std::fs::remove_file(path);
    }
    r
}

impl ProblemsView {
    fn new(problems: Problems) -> Self {
        Self { problems, content: text_editor::Content::new(), busy: false, error: None }
    }

    /// Pole bez rozmiaru układa cały tekst (sekundy przy 500 dużych wpisach), a z rozmiarem tylko
    /// widoczny fragment. Dlatego tekst trafia do pola dopiero po pierwszym układzie okna.
    fn fill(&mut self) {
        if self.content.is_empty() {
            let shown = text(&self.problems[..self.problems.len().min(SHOWN)]);
            self.content.perform(text_editor::Action::Edit(text_editor::Edit::Paste(Arc::new(shown))));
            self.content.perform(text_editor::Action::Move(text_editor::Motion::DocumentStart));
        }
    }
}

impl App {
    pub(crate) fn problems_action(&mut self, action: Action) -> Task<Message> {
        let Some(log) = &mut self.core.log else {
            // Log zamknięty w czasie zapisu: wynik i tak trafia do Dziennika.
            if let Action::Saved(problems, path, r) = action {
                self.problems_saved(&problems, &path, r);
            }
            return Task::none();
        };
        match action {
            Action::Open(problems) => {
                log.problems_view = Some(ProblemsView::new(problems));
                return operation::focus(EDITOR_ID).chain(Task::done(Message::Problems(Action::Fill)));
            }
            Action::Fill => {
                if let Some(view) = &mut log.problems_view {
                    view.fill();
                }
            }
            Action::Close => log.problems_view = None,
            Action::Editor(action) => {
                if let Some(view) = &mut log.problems_view
                    && !action.is_edit()
                {
                    view.content.perform(action);
                }
            }
            Action::Copy => {
                let Some(view) = log.problems_view.as_mut().filter(|v| !v.busy) else { return Task::none() };
                view.busy = true;
                let problems = view.problems.clone();
                return Task::perform(
                    async move {
                        let all = problems.clone();
                        let r = tokio::task::spawn_blocking(move || text(&all)).await.map_err(|e| e.to_string());
                        (problems, r)
                    },
                    |(problems, r)| Message::Problems(Action::Copied(problems, r)),
                );
            }
            Action::Copied(problems, r) => {
                let (message, task) = match r {
                    Ok(text) => (Ok(tr!("msg-problems-copied", count = problems.len())), iced::clipboard::write(text)),
                    Err(e) => (Err(tr!("problems-copy-failed", detail = e)), Task::none()),
                };
                self.problems_result(&problems, message);
                return task;
            }
            Action::Save => {
                let name = crate::adif_app::default_file_name(log.info.path.as_deref(), &oxilog_core::time::now_utc(), "-problems", "adi");
                let Some(view) = log.problems_view.as_mut().filter(|v| !v.busy) else { return Task::none() };
                view.busy = true;
                let problems = view.problems.clone();
                let dialog = rfd::AsyncFileDialog::new().add_filter("ADIF", &["adi"]).set_file_name(name);
                return crate::app::main_dialogs::file_over(self.dialog_host(), dialog, true)
                    .map(move |path| Message::Problems(Action::File(problems.clone(), path)));
            }
            Action::File(problems, None) => {
                if let Some(view) = log.problems_view.as_mut().filter(|v| Arc::ptr_eq(&v.problems, &problems)) {
                    view.busy = false;
                }
            }
            Action::File(problems, Some(path)) => {
                return Task::perform(
                    async move {
                        let (all, to) = (problems.clone(), path.clone());
                        let r = tokio::task::spawn_blocking(move || save(&all, &to).map_err(|e| e.to_string())).await;
                        (problems, path, r.unwrap_or_else(|e| Err(e.to_string())))
                    },
                    |(problems, path, r)| Message::Problems(Action::Saved(problems, path, r)),
                );
            }
            Action::Saved(problems, path, r) => self.problems_saved(&problems, &path, r),
        }
        Task::none()
    }

    fn problems_saved(&mut self, problems: &Problems, path: &Path, r: Result<(), String>) {
        let path = path.display().to_string();
        let message = match r {
            Ok(()) => Ok(tr!("msg-problems-saved", count = problems.len(), path = path)),
            Err(e) => Err(tr!("problems-save-failed", path = path, detail = e)),
        };
        self.problems_result(problems, message);
    }

    /// Wynik na pasku stanu i w Dzienniku, a błąd także w oknie (D7).
    fn problems_result(&mut self, problems: &Problems, r: Result<String, String>) {
        let error = r.as_ref().err().cloned();
        match r {
            Ok(text) => self.core.info(text),
            Err(text) => self.core.error(text),
        }
        if let Some(view) = self.core.log.as_mut().and_then(|l| l.problems_view.as_mut()).filter(|v| Arc::ptr_eq(&v.problems, problems)) {
            view.busy = false;
            view.error = error;
        }
    }
}
