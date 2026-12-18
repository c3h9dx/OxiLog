//! Stan aplikacji i obsługa wyników z rdzenia: przeniesione z `crates/app/src/app.rs`
//! bez części zależnych od egui.

use std::collections::{BTreeMap, HashMap};

use hlog_core::station_fields::STATION_FIELDS;
use hlog_core::{
    Backend, Confirm, DeleteMode, Error, LogInfo, Qso, QsoProfile, QsoRow, Reply, Request, RequestId, Session,
};
use uuid::Uuid;

use crate::fields::format_value;
use crate::listview::{Filter, Sort};
use crate::settings::{WindowKind, WindowMode};

/// Karta okna Ustawień (app-settings).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SettingsTab {
    Profiles,
    Station,
    #[default]
    General,
}

/// Polecenia programu, wspólne dla menu systemowego macOS i skrótów (D8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    NewLog,
    OpenLog,
    LogInfo,
    CloseLog,
    ChangeOperator,
    Settings,
    ToggleWindow(WindowKind),
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    SetMode(WindowMode),
    ToggleMode,
}

impl Command {
    /// Pozycje menu Log, w kolejności.
    pub const LOG_MENU: [(Command, &'static str); 4] = [
        (Command::NewLog, "menu-new-log"),
        (Command::OpenLog, "menu-open-log"),
        (Command::LogInfo, "menu-log-info"),
        (Command::CloseLog, "menu-close-log"),
    ];

    /// Polecenie wymaga otwartego logu.
    pub fn needs_log(self) -> bool {
        match self {
            Command::LogInfo | Command::CloseLog | Command::ChangeOperator => true,
            Command::ToggleWindow(k) => k.needs_log(),
            _ => false,
        }
    }
}

/// Co zrobić z wynikiem danego polecenia.
#[derive(Debug, Clone)]
pub enum Kind {
    Open,
    Close,
    Load,
    ProfileCreated,
    /// Polecenie, które może wymagać potwierdzenia; przechowujemy je, żeby ponowić.
    Confirmable(Request),
    DeleteCount(Uuid),
    Session,
    QsoSaved,
    Row,
    EditLoaded,
    EditSaved,
    EditOverride,
}

/// Okno Edycja QSO (log-view).
pub struct EditQso {
    pub id: Uuid,
    pub qso: Option<Qso>,
    pub call: String,
    pub qso_time: String,
    pub freq_khz: String,
    pub band: String,
    pub mode: String,
    pub rst_sent: String,
    pub rst_rcvd: String,
    pub grid: String,
    pub overrides: BTreeMap<&'static str, String>,
    pub pending: Vec<Request>,
    pub error: Option<String>,
}

impl EditQso {
    pub fn new(id: Uuid) -> Self {
        Self {
            id,
            qso: None,
            call: String::new(),
            qso_time: String::new(),
            freq_khz: String::new(),
            band: String::new(),
            mode: String::new(),
            rst_sent: String::new(),
            rst_rcvd: String::new(),
            grid: String::new(),
            overrides: empty_fields(),
            pending: Vec::new(),
            error: None,
        }
    }

    pub fn load(&mut self, q: Qso) {
        self.call = q.call.clone();
        self.qso_time = q.qso_time.clone();
        self.freq_khz = crate::fields::format_khz(q.freq_hz);
        self.band = q.band.clone().unwrap_or_default();
        self.mode = q.mode.clone();
        self.rst_sent = q.rst_sent.clone().unwrap_or_default();
        self.rst_rcvd = q.rst_rcvd.clone().unwrap_or_default();
        self.grid = q.grid.clone().unwrap_or_default();
        for f in STATION_FIELDS {
            let text = if q.is_overridden(f.column) { format_value(q.station.get(f.column)) } else { String::new() };
            self.overrides.insert(f.column, text);
        }
        self.qso = Some(q);
    }

    pub fn saved_override(&self, column: &str) -> String {
        self.qso
            .as_ref()
            .filter(|q| q.is_overridden(column))
            .map(|q| format_value(q.station.get(column)))
            .unwrap_or_default()
    }
}

pub struct ConfirmDialog {
    pub message: String,
    pub request: Request,
}

pub struct DeleteDialog {
    pub id: Uuid,
    pub name: String,
    pub qso_count: Option<u64>,
}

pub struct ProfileEditor {
    pub id: Option<Uuid>,
    pub name: String,
    pub locked: bool,
    pub fields: BTreeMap<&'static str, String>,
    pub error: Option<String>,
}

impl ProfileEditor {
    pub fn new_profile() -> Self {
        Self { id: None, name: String::new(), locked: false, fields: empty_fields(), error: None }
    }

    pub fn edit(p: &QsoProfile) -> Self {
        let fields = STATION_FIELDS.iter().map(|f| (f.column, format_value(p.station.get(f.column)))).collect();
        Self { id: Some(p.id), name: p.name.clone(), locked: p.locked, fields, error: None }
    }
}

pub fn empty_fields() -> BTreeMap<&'static str, String> {
    STATION_FIELDS.iter().map(|f| (f.column, String::new())).collect()
}

/// Panel wpisu nowego QSO.
pub struct Entry {
    pub call: String,
    pub freq_khz: String,
    pub band: String,
    pub mode: String,
    pub rst_sent: String,
    pub rst_rcvd: String,
    pub grid: String,
    pub overrides: BTreeMap<&'static str, String>,
    pub show_station: bool,
    pub focus_call: bool,
}

impl Entry {
    /// Czyści pola łączności tak jak po zapisie QSO: częstotliwość, pasmo i emisja zostają.
    pub fn clear_contact(&mut self) {
        *self = Entry {
            freq_khz: std::mem::take(&mut self.freq_khz),
            band: std::mem::take(&mut self.band),
            mode: std::mem::take(&mut self.mode),
            show_station: self.show_station,
            ..Entry::default()
        };
    }
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            call: String::new(),
            freq_khz: String::new(),
            band: String::new(),
            mode: "CW".into(),
            rst_sent: String::new(),
            rst_rcvd: String::new(),
            grid: String::new(),
            overrides: empty_fields(),
            show_station: false,
            focus_call: true,
        }
    }
}

/// Otwarty log w UI.
pub struct OpenLog {
    pub info: LogInfo,
    pub session: Session,
    pub profiles: Vec<QsoProfile>,
    pub rows: Vec<QsoRow>,
    pub filter: Filter,
    pub sort: Sort,
    /// Indeksy wierszy okna Log po filtrze i sortowaniu (przeliczane po każdej zmianie).
    pub view: Vec<usize>,
    /// Wiersze Last QSO dla znaku.
    pub last: (String, Vec<usize>),
    pub views_dirty: bool,
    pub operators: Vec<String>,
    pub selected: Option<Uuid>,
    pub edit: Option<EditQso>,
    pub entry: Entry,
    pub editor: Option<ProfileEditor>,
    pub confirm: Option<ConfirmDialog>,
    pub delete: Option<DeleteDialog>,
    pub new_operator: String,
    pub show_info: bool,
}

impl OpenLog {
    pub fn new(info: LogInfo, session: Session) -> Self {
        Self {
            info,
            session,
            profiles: Vec::new(),
            rows: Vec::new(),
            filter: Filter::default(),
            sort: Sort::default(),
            view: Vec::new(),
            last: (String::new(), Vec::new()),
            views_dirty: true,
            operators: Vec::new(),
            selected: None,
            edit: None,
            entry: Entry::default(),
            editor: None,
            confirm: None,
            delete: None,
            new_operator: String::new(),
            show_info: false,
        }
    }

    pub fn rows_changed(&mut self) {
        self.views_dirty = true;
    }

    pub fn upsert_row(&mut self, row: QsoRow) {
        match self.rows.iter_mut().find(|r| r.id == row.id) {
            Some(slot) => *slot = row,
            None => self.rows.push(row),
        }
        self.rows_changed();
    }

    /// Przelicza widoki listy, gdy zmieniły się wiersze, filtr, sortowanie albo znak w New QSO.
    pub fn refresh_views(&mut self) {
        let call = self.entry.call.trim().to_uppercase();
        if self.views_dirty {
            self.view = crate::listview::view(&self.rows, &self.filter, self.sort);
        }
        if self.views_dirty || self.last.0 != call {
            let v = crate::listview::last_qso(&self.rows, &call);
            self.last = (call, v);
        }
        self.views_dirty = false;
    }

    pub fn active_profile(&self) -> Option<&QsoProfile> {
        let id = self.session.active_profile()?;
        self.profiles.iter().find(|p| p.id == id)
    }

    pub fn profile_name(&self, id: Uuid) -> String {
        self.profiles.iter().find(|p| p.id == id).map(|p| p.name.clone()).unwrap_or_default()
    }
}

/// Ekran startowy (bez otwartego logu).
#[derive(Default)]
pub struct Start {
    pub backend: Option<Backend>,
    pub reason: Option<String>,
}

/// Wynik obsługi odpowiedzi rdzenia, który dotyczy okien (obsługiwany w `App`).
#[derive(Default)]
pub struct Effects {
    pub show_profiles_tab: bool,
    pub close_edit: bool,
    pub opened: bool,
}

/// Dane logu i komunikacja z rdzeniem.
pub struct Core {
    pub svc: hlog_core::Service,
    pending: HashMap<RequestId, Kind>,
    pub log: Option<OpenLog>,
    pub start: Start,
    pub status: Option<(String, bool)>,
    pub last_log: Option<std::path::PathBuf>,
}

impl Core {
    pub fn new(svc: hlog_core::Service) -> Self {
        Self { svc, pending: HashMap::new(), log: None, start: Start::default(), status: None, last_log: None }
    }

    pub fn send(&mut self, req: Request, kind: Kind) {
        let id = self.svc.send(req);
        self.pending.insert(id, kind);
    }

    pub fn info(&mut self, msg: impl Into<String>) {
        self.status = Some((msg.into(), false));
    }

    pub fn error(&mut self, msg: impl Into<String>) {
        self.status = Some((msg.into(), true));
    }

    pub fn reload(&mut self) {
        self.send(Request::ListProfiles, Kind::Load);
        self.send(Request::ListQsoRows, Kind::Load);
        self.send(Request::KnownOperators, Kind::Load);
        self.send(Request::GetSession, Kind::Session);
    }

    /// Odbiera wszystkie gotowe wyniki z rdzenia.
    pub fn poll(&mut self, fx: &mut Effects) {
        while let Some((id, result)) = self.svc.try_recv() {
            let kind = self.pending.remove(&id);
            match result {
                Ok(reply) => self.on_reply(kind, reply, fx),
                Err(err) => self.on_error(kind, err, fx),
            }
        }
    }

    fn on_reply(&mut self, kind: Option<Kind>, reply: Reply, fx: &mut Effects) {
        match reply {
            Reply::Opened { info, session } => {
                self.last_log = info.path.clone();
                self.start.reason = None;
                let path = info.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
                self.info(tr!("msg-log-opened", path = path));
                self.log = Some(OpenLog::new(info, session));
                fx.opened = true;
                self.reload();
            }
            Reply::Closed => {
                self.log = None;
                self.info(tr!("msg-log-closed"));
            }
            Reply::Profiles(p) => {
                if let Some(log) = &mut self.log {
                    log.profiles = p;
                }
            }
            Reply::Qsos(_) => {}
            Reply::Rows(rows) => {
                if let Some(log) = &mut self.log {
                    log.rows = rows;
                    log.rows_changed();
                }
            }
            Reply::Row(row) => {
                if let Some(log) = &mut self.log {
                    log.upsert_row(row);
                }
            }
            Reply::Operators(o) => {
                if let Some(log) = &mut self.log {
                    log.operators = o;
                }
            }
            Reply::Session(s) => {
                if let Some(log) = &mut self.log {
                    log.session = s;
                }
            }
            Reply::Profile(p) => {
                if let Some(log) = &mut self.log
                    && matches!(kind, Some(Kind::ProfileCreated))
                {
                    log.editor = None;
                    if log.session.active_profile().is_none() {
                        let id = p.id;
                        self.send(Request::SetActiveProfile { id }, Kind::Session);
                    }
                }
                self.send(Request::ListProfiles, Kind::Load);
            }
            Reply::Qso(q) => self.on_qso(kind, q, fx),
            Reply::Count(n) => match kind {
                Some(Kind::DeleteCount(id)) => {
                    if let Some(d) = self.log.as_mut().and_then(|l| l.delete.as_mut()).filter(|d| d.id == id) {
                        d.qso_count = Some(n);
                    }
                }
                Some(Kind::Confirmable(req)) => {
                    let msg = match req {
                        Request::EditProfile { .. } => tr!("msg-profile-saved", count = n),
                        Request::RestoreProfileData { .. } => tr!("msg-profile-restored", count = n),
                        Request::DeleteProfile { mode: DeleteMode::WithQsos, .. } => {
                            tr!("msg-profile-deleted-with-qsos", count = n)
                        }
                        Request::DeleteProfile { .. } => tr!("msg-profile-deleted-keep-qsos", count = n),
                        _ => String::new(),
                    };
                    if let Some(log) = &mut self.log {
                        log.editor = None;
                        log.delete = None;
                    }
                    self.info(msg);
                    self.reload();
                }
                _ => {}
            },
        }
    }

    fn on_qso(&mut self, kind: Option<Kind>, q: Qso, fx: &mut Effects) {
        let Some(log) = &mut self.log else { return };
        let id = q.id;
        match kind {
            Some(Kind::QsoSaved) => {
                log.entry.clear_contact();
                log.selected = Some(id);
                self.send(Request::QsoRow { id }, Kind::Row);
            }
            Some(Kind::EditLoaded) => {
                if let Some(edit) = log.edit.as_mut().filter(|e| e.id == id) {
                    edit.load(q);
                }
            }
            Some(Kind::EditSaved) => {
                let pending = log.edit.as_mut().filter(|e| e.id == id).map(|e| std::mem::take(&mut e.pending));
                log.edit = None;
                fx.close_edit = true;
                for req in pending.unwrap_or_default() {
                    self.send(req, Kind::EditOverride);
                }
                self.send(Request::QsoRow { id }, Kind::Row);
                self.info(tr!("msg-qso-edited", call = q.call.as_str()));
            }
            _ => self.send(Request::QsoRow { id }, Kind::Row),
        }
    }

    fn on_error(&mut self, kind: Option<Kind>, err: Error, fx: &mut Effects) {
        if let (Error::NeedsConfirmation { affected }, Some(Kind::Confirmable(req))) = (&err, &kind) {
            let affected = *affected;
            let Some(log) = &mut self.log else { return };
            let mut request = req.clone();
            let message = match &mut request {
                Request::EditProfile { id, confirm, .. } => {
                    *confirm = Confirm::Yes { affected };
                    tr!("confirm-edit-profile", name = log.profile_name(*id), count = affected)
                }
                Request::RestoreProfileData { id, confirm } => {
                    *confirm = Confirm::Yes { affected };
                    tr!("confirm-restore", name = log.profile_name(*id), count = affected)
                }
                Request::DeleteProfile { id, confirm, .. } => {
                    *confirm = Confirm::Yes { affected };
                    tr!("confirm-delete-with-qsos", name = log.profile_name(*id), count = affected)
                }
                _ => return,
            };
            log.confirm = Some(ConfirmDialog { message, request });
            return;
        }
        if matches!(err, Error::NoActiveProfile) {
            fx.show_profiles_tab = true;
        }
        if let Some(log) = &mut self.log
            && matches!(kind, Some(Kind::QsoSaved))
        {
            log.entry.focus_call = true;
        }
        let msg = crate::i18n::core_error(&err);
        if matches!(kind, Some(Kind::Open)) && self.log.is_none() {
            self.start.reason = Some(tr!("start-open-failed", error = msg.as_str()));
        }
        if matches!(kind, Some(Kind::EditSaved) | Some(Kind::EditOverride) | Some(Kind::EditLoaded))
            && let Some(edit) = self.log.as_mut().and_then(|l| l.edit.as_mut())
        {
            edit.error = Some(msg.clone());
        }
        if let Some(editor) = self.log.as_mut().and_then(|l| l.editor.as_mut())
            && matches!(kind, Some(Kind::ProfileCreated) | Some(Kind::Confirmable(Request::EditProfile { .. })))
        {
            editor.error = Some(msg.clone());
        }
        self.error(msg);
    }
}
