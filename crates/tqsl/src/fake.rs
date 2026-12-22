//! Atrapa tqsllib do testów bez zainstalowanego TQSL (tasks 2.1, 3.1, 4.2).
//!
//! Zachowuje się jak konwerter tqsllib: najpierw żąda rozpoczęcia podpisu, potem zwraca rekordy
//! nagłówka i kolejno zdarzenia dla QSO z pliku (najwyżej tyle, ile QSO jest w pliku). Zapisuje wywołania w dzienniku (bez hasła), żeby testy
//! mogły sprawdzić `commit` i `rollback`.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::engine::{Engine, LibError, Step};
use crate::ffi::code;

/// Wynik dla kolejnego QSO.
#[derive(Clone, Debug)]
pub enum FakeEvent {
    Signed,
    Duplicate,
    Error(LibError),
}

#[derive(Clone, Debug, Default)]
pub struct FakeEngine {
    events: Vec<FakeEvent>,
    cursor: usize,
    /// Liczba QSO w pliku ostatniej konwersji.
    records: usize,
    signing: bool,
    header: bool,
    password: Option<String>,
    new_upload_db: u32,
    pending_new_db: bool,
    begin_error: Option<LibError>,
    /// Tekst rekordu, którego atrapa nie podpisuje, i treść błędu.
    refused: Option<(String, String)>,
    adif: Option<String>,
    adif_path: Option<PathBuf>,
    log: Arc<Mutex<Vec<String>>>,
    version: String,
}

impl FakeEngine {
    pub fn new(events: impl IntoIterator<Item = FakeEvent>) -> FakeEngine {
        FakeEngine { events: events.into_iter().collect(), version: "2.8.8".into(), ..Default::default() }
    }

    /// Klucz prywatny chroniony hasłem.
    pub fn with_password(mut self, password: &str) -> FakeEngine {
        self.password = Some(password.to_string());
        self
    }

    /// Ile pierwszych konwersji kończy się `TQSL_NEW_UPLOAD_DB`.
    pub fn with_new_upload_db(mut self, times: u32) -> FakeEngine {
        self.new_upload_db = times;
        self
    }

    pub fn with_begin_error(mut self, error: LibError) -> FakeEngine {
        self.begin_error = Some(error);
        self
    }

    /// Rekord zawierający `text` kończy podpis błędem z numerem wiersza, w każdej konwersji.
    pub fn with_refused(mut self, text: &str, message: &str) -> FakeEngine {
        self.refused = Some((text.into(), message.into()));
        self
    }

    /// Wspólny dziennik wywołań, dostępny także po przeniesieniu atrapy do wątku roboczego.
    pub fn log_handle(&self) -> Arc<Mutex<Vec<String>>> {
        self.log.clone()
    }

    pub fn log(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }

    /// Treść ostatniego pliku ADIF podanego konwerterowi.
    pub fn adif(&self) -> Option<&str> {
        self.adif.as_deref()
    }

    pub fn adif_path(&self) -> Option<&Path> {
        self.adif_path.as_deref()
    }

    fn note(&self, entry: String) {
        self.log.lock().unwrap().push(entry);
    }
}

impl Engine for FakeEngine {
    fn version(&self) -> String {
        self.version.clone()
    }

    fn begin(&mut self, location: &str, adif: &Path) -> Result<(), LibError> {
        self.note(format!("begin {location}"));
        if let Some(e) = self.begin_error.clone() {
            return Err(e);
        }
        self.adif = std::fs::read_to_string(adif).ok();
        self.records = self.adif.as_deref().map_or(0, |a| a.matches("<EOR>").count());
        self.adif_path = Some(adif.to_path_buf());
        self.cursor = 0;
        self.signing = false;
        self.header = false;
        if self.new_upload_db > 0 {
            self.new_upload_db -= 1;
            self.pending_new_db = true;
        }
        Ok(())
    }

    fn next(&mut self) -> Step {
        if !self.signing {
            return Step::NeedSigning;
        }
        if self.pending_new_db {
            self.pending_new_db = false;
            return Step::Error(LibError { code: code::NEW_UPLOAD_DB, message: "New upload database created".into(), line: None });
        }
        if !self.header {
            self.header = true;
            return Step::Record { gabbi: "<Rec_Type:5>tCERT\n<CERT_UID:1>1\n<eor>\n<Rec_Type:8>tSTATION\n<eor>\n".into(), line: Some(2) };
        }
        let line = Some(3 + self.cursor as u32);
        let Some(event) = self.events.get(self.cursor).cloned().filter(|_| self.cursor < self.records) else { return Step::End };
        if let (Some((text, message)), Some(adif)) = (&self.refused, &self.adif)
            && adif.lines().nth(2 + self.cursor).is_some_and(|r| r.contains(text))
        {
            // `TQSL_CUSTOM_ERROR`: przyczyna jest tylko w opisie.
            return Step::Error(LibError { code: 4, message: message.clone(), line });
        }
        self.cursor += 1;
        match event {
            FakeEvent::Signed => Step::Record { gabbi: format!("<Rec_Type:8>tCONTACT\n<QSO:{}>\n<eor>\n", self.cursor), line },
            FakeEvent::Duplicate => Step::Duplicate { line },
            FakeEvent::Error(e) => Step::Error(e),
        }
    }

    fn begin_signing(&mut self, password: Option<&str>) -> Result<(), LibError> {
        self.note(format!("begin_signing {}", if password.is_some() { "***" } else { "none" }));
        match (&self.password, password) {
            (None, _) => {}
            (Some(want), Some(got)) if want == got => {}
            (Some(_), Some(_)) => return Err(LibError { code: code::PASSWORD, message: "Invalid password".into(), line: None }),
            (Some(_), None) => return Err(LibError { code: code::OPERATOR_ABORT, message: "Aborted".into(), line: None }),
        }
        self.signing = true;
        Ok(())
    }

    fn commit(&mut self) -> Result<(), LibError> {
        self.note("commit".into());
        Ok(())
    }

    fn rollback(&mut self) -> Result<(), LibError> {
        self.note("rollback".into());
        Ok(())
    }

    fn end(&mut self) {
        self.note("end".into());
    }
}
