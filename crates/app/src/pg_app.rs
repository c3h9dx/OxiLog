//! Log PostgreSQL w programie: okno połączenia, zapamiętane połączenie i wpisy Dziennika
//! (add-postgres-backend D9, D10).

use oxilog_core::store::{ConnectionEvent, OfflineReason, StoreEvent};
use oxilog_core::{Backend, LogLocation, PgConfig, PgState, PgTls};
use serde::{Deserialize, Serialize};

use super::*;
use crate::applog;
use crate::secret::Secret;

/// Źródło wpisów w Dzienniku.
pub const SOURCE: &str = "PostgreSQL";

/// Dane połączenia w ustawieniach; hasło jest w pliku zaszyfrowane.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PgConnection {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub password: Secret,
    pub tls: PgTls,
    /// Log ostatnio otwarty w tej bazie: bez sieci otwiera się jego lokalna kopia
    /// (add-postgres-sync D9).
    pub log_id: Option<Uuid>,
    /// Schemat testu na wspólnym serwerze; w programie zawsze pusty.
    #[serde(skip)]
    pub schema: Option<String>,
}

impl Default for PgConnection {
    fn default() -> Self {
        PgConnection {
            host: String::new(),
            port: oxilog_core::pg::DEFAULT_PORT,
            database: String::new(),
            user: String::new(),
            password: Secret::Empty,
            tls: PgTls::default(),
            log_id: None,
            schema: None,
        }
    }
}

impl PgConnection {
    pub fn config(&self) -> PgConfig {
        let mut c = PgConfig::new(&self.host, self.port, &self.database, &self.user, self.password.expose().unwrap_or_default(), self.tls);
        if let Some(schema) = &self.schema {
            c.schema = schema.clone();
        }
        c
    }

    /// Czy to ta sama baza; hasło i szyfrowanie nie mają znaczenia.
    fn same_database(&self, other: &PgConnection) -> bool {
        let key = |c: &PgConnection| (c.host.clone(), c.port, c.database.clone(), c.user.clone(), c.schema.clone());
        key(self) == key(other)
    }

    /// Nazwa bazy z adresem, bez hasła.
    pub fn title(&self) -> String {
        format!("{} ({}:{})", self.database, self.host, self.port)
    }
}

/// Opis połączenia we wpisach Dziennika; `None` dla logu w pliku.
pub fn place(location: &LogLocation) -> Option<String> {
    match location {
        LogLocation::Postgres { host, port, database, .. } => Some(format!("{database} at {host}:{port}")),
        _ => None,
    }
}

pub fn log_opened(location: &LogLocation) {
    if let (Some(place), LogLocation::Postgres { user, .. }) = (place(location), location) {
        applog::info(SOURCE, format!("connected to {place} as {user}"));
    }
}

pub fn log_closed(location: &LogLocation) {
    if let Some(place) = place(location) {
        applog::info(SOURCE, format!("disconnected from {place}"));
    }
}

pub fn log_event(location: &LogLocation, event: &StoreEvent) {
    let (Some(place), LogLocation::Postgres { database, .. }) = (place(location), location) else { return };
    match event {
        StoreEvent::Connection(ConnectionEvent::Lost(reason)) => applog::warn(SOURCE, format!("connection to {place} lost: {reason}")),
        StoreEvent::Connection(ConnectionEvent::Restored) => applog::info(SOURCE, format!("connection to {place} restored")),
        StoreEvent::Offline(OfflineReason::Lost) => applog::warn(SOURCE, format!("working offline with {database}")),
        StoreEvent::Offline(OfflineReason::Opened { updated_at, reason }) => {
            applog::warn(SOURCE, format!("working offline with {database}: opened the local copy last updated {updated_at}: {reason}"));
        }
        StoreEvent::Offline(OfflineReason::Unsent) => {
            applog::warn(SOURCE, format!("working offline with {database} until data buffered in the previous session is sent"));
        }
        StoreEvent::Online => applog::info(SOURCE, format!("back online with {database}")),
        StoreEvent::ReconnectFailed(e) => applog::debug(SOURCE, format!("could not go back online with {database}: {e}")),
        StoreEvent::Buffered { call } => applog::debug(SOURCE, format!("QSO with {call} stored in the local buffer of {database}")),
        StoreEvent::Uploaded { sent, rejected } => applog::info(SOURCE, format!("sent {sent} buffered QSO(s), {rejected} rejected")),
        StoreEvent::Rejected { call, qso_time, reason } => {
            applog::warn(SOURCE, format!("the server rejected the buffered QSO with {call} at {qso_time}: {reason}"));
        }
        StoreEvent::ProfileRestored(name) => {
            applog::warn(SOURCE, format!("QSO Profile \"{name}\" deleted on the server was restored for buffered QSOs"));
        }
        StoreEvent::Changed { rows, deleted, profiles, operators } => {
            let mut parts = Vec::new();
            for (n, what) in [(rows.len(), "QSO(s) saved"), (deleted.len(), "QSO(s) deleted")] {
                if n > 0 {
                    parts.push(format!("{n} {what}"));
                }
            }
            for (changed, what) in [(*profiles, "QSO Profiles changed"), (*operators, "operators changed")] {
                if changed {
                    parts.push(what.to_owned());
                }
            }
            applog::debug(SOURCE, format!("changes from other stations in {database}: {}", parts.join(", ")));
        }
        StoreEvent::Reload(reason) => applog::debug(SOURCE, format!("reloading {database}: {reason}")),
        StoreEvent::CopyFailed(e) => applog::error(SOURCE, format!("local copy of {database}: {e}")),
        // Bez treści dla Dziennika albo z wpisem o sesji.
        StoreEvent::Pending(_) | StoreEvent::ActiveProfileDeleted(_) => {}
    }
}

/// Pole okna, którego brakuje albo jest błędne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Host,
    Port,
    Database,
    User,
}

impl Field {
    pub fn error(self) -> String {
        match self {
            Field::Host => tr!("pg-missing-host"),
            Field::Port => tr!("pg-bad-port"),
            Field::Database => tr!("pg-missing-database"),
            Field::User => tr!("pg-missing-user"),
        }
    }
}

/// Okno połączenia z bazą logu.
#[derive(Debug, Clone, Default)]
pub struct PgWindow {
    /// Tworzenie nowego logu zamiast otwarcia istniejącego.
    pub create: bool,
    pub connection: PgConnection,
    pub port: String,
    pub invalid: Vec<Field>,
    /// Trwa sprawdzanie, tworzenie albo otwieranie.
    pub busy: bool,
    /// Wynik sprawdzenia albo błąd (`true`).
    pub result: Option<(String, bool)>,
}

impl PgWindow {
    fn new(create: bool, saved: Option<&PgConnection>) -> Self {
        let connection = saved.cloned().unwrap_or_default();
        PgWindow { create, port: connection.port.to_string(), connection, ..Default::default() }
    }

    /// Dane do połączenia; bez wymaganych pól wskazuje je i nic nie zwraca.
    fn accept(&mut self) -> Option<PgConnection> {
        let c = &mut self.connection;
        for v in [&mut c.host, &mut c.database, &mut c.user] {
            *v = v.trim().to_owned();
        }
        let port = self.port.trim().parse::<u16>().ok().filter(|p| *p > 0);
        self.invalid = [
            (Field::Host, c.host.is_empty()),
            (Field::Port, port.is_none()),
            (Field::Database, c.database.is_empty()),
            (Field::User, c.user.is_empty()),
        ]
        .into_iter()
        .filter_map(|(f, bad)| bad.then_some(f))
        .collect();
        self.result = None;
        if !self.invalid.is_empty() {
            return None;
        }
        c.port = port?;
        Some(c.clone())
    }
}

/// Działanie w oknie połączenia.
#[derive(Debug, Clone)]
pub enum Action {
    /// Okno do utworzenia (`true`) albo otwarcia logu.
    Open(bool),
    Close,
    Host(String),
    Port(String),
    Database(String),
    User(String),
    Password(Secret),
    Tls(PgTls),
    Check,
    Submit,
}

pub fn state_text(state: PgState) -> (String, bool) {
    match state {
        PgState::Empty => (tr!("pg-state-empty"), false),
        PgState::Log => (tr!("pg-state-log"), false),
        PgState::Foreign => (tr!("error-foreign-database"), true),
        PgState::TooNew { found, known } => (tr!("error-schema-too-new", found = found, known = known), true),
    }
}

/// Wynik polecenia okna połączenia.
pub enum Outcome {
    Checked(Box<PgConnection>, Result<PgState, String>),
    Opened(Box<PgConnection>),
    Failed(String),
}

impl App {
    pub(super) fn pg_action(&mut self, action: Action) -> Task<Message> {
        if let Action::Open(create) = action {
            // Ponowne polecenie nie kasuje wpisanych danych.
            match &mut self.pg_window {
                Some(w) => w.create = create,
                None => self.pg_window = Some(PgWindow::new(create, self.settings.postgres.as_ref())),
            }
            self.raise_dialog = true;
            return Task::none();
        }
        let Some(w) = self.pg_window.as_mut().filter(|w| !w.busy) else { return Task::none() };
        match action {
            Action::Open(_) => {}
            Action::Close => self.pg_window = None,
            Action::Host(v) => w.connection.host = v,
            Action::Port(v) => w.port = v,
            Action::Database(v) => w.connection.database = v,
            Action::User(v) => w.connection.user = v,
            Action::Password(v) => w.connection.password = v,
            Action::Tls(v) => w.connection.tls = v,
            Action::Check => {
                if let Some(c) = w.accept() {
                    w.busy = true;
                    self.core.send(Request::ProbePostgres(Box::new(c.config())), Kind::PgCheck(Box::new(c)));
                }
            }
            Action::Submit => {
                let create = w.create;
                if let Some(c) = w.accept() {
                    w.busy = true;
                    self.send_postgres(c, create);
                }
            }
        }
        Task::none()
    }

    fn send_postgres(&mut self, mut c: PgConnection, create: bool) {
        c.log_id = self.settings.postgres.as_ref().filter(|s| s.same_database(&c)).and_then(|s| s.log_id);
        let Some(copies) = self.copies.clone() else {
            // Bez miejsca na bufor nowe QSO przepadałyby przy utracie sieci.
            return self.pg_outcome(Outcome::Failed(tr!("pg-no-data-dir")));
        };
        let (config, multi_op) = (Box::new(c.config()), self.settings.multi_op);
        let request = if create {
            Request::CreatePostgres { config, copies, multi_op }
        } else {
            Request::OpenPostgres { config, copies, known: c.log_id, multi_op }
        };
        self.core.status = Some((tr!("pg-connecting", log = c.title()), false));
        self.core.send(request, Kind::PgOpen(Box::new(c)));
    }

    /// Otwiera zapamiętany log bez pytania o dane; nieczytelne hasło trzeba wpisać ponownie.
    pub(super) fn open_last_postgres(&mut self, ask: bool) -> Task<Message> {
        let Some(c) = self.settings.postgres.clone() else { return Task::none() };
        if !c.password.is_unavailable() {
            self.send_postgres(c, false);
            return Task::none();
        }
        self.core.start.reason = Some(tr!("pg-password-unreadable", log = c.title()));
        if ask { self.pg_action(Action::Open(false)) } else { Task::none() }
    }

    pub(super) fn pg_outcome(&mut self, outcome: Outcome) {
        match outcome {
            Outcome::Checked(c, result) => {
                let text = match &result {
                    Ok(PgState::Empty) => "empty database".to_owned(),
                    Ok(PgState::Log) => "contains a log".to_owned(),
                    Ok(PgState::Foreign) => "contains tables of another program".to_owned(),
                    Ok(PgState::TooNew { found, .. }) => format!("contains a log with a newer schema ({found})"),
                    Err(e) => e.clone(),
                };
                applog::debug(SOURCE, format!("connection check of {} at {}:{}: {text}", c.database, c.host, c.port));
                if let Some(w) = &mut self.pg_window {
                    w.busy = false;
                    w.result = Some(result.map_or_else(|e| (e, true), state_text));
                }
            }
            Outcome::Opened(mut c) => {
                c.log_id = self.core.log.as_ref().map(|l| l.info.log_id);
                self.settings.postgres = Some(*c);
                self.settings.last_backend = Backend::Postgres;
                self.pg_window = None;
            }
            Outcome::Failed(e) => match &mut self.pg_window {
                Some(w) => {
                    w.busy = false;
                    w.result = Some((e, true));
                }
                None if self.core.log.is_none() => self.core.start.reason = Some(tr!("start-open-failed", error = e)),
                None => {}
            },
        }
    }
}
