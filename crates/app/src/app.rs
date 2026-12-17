//! Stan aplikacji i obsługa wyników z rdzenia.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::mpsc;

use hamlog_core::station_fields::STATION_FIELDS;
use hamlog_core::{
    Backend, Confirm, DeleteMode, Error, LogInfo, Qso, QsoProfile, Reply, Request, RequestId, Service, Session,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Ustawienia tej kopii programu, w lokalnym magazynie eframe (nie w logu).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Opcja multi-op (operator-session).
    pub multi_op: bool,
    /// Ostatnio otwarty log.
    pub last_log: Option<PathBuf>,
}

pub const SETTINGS_KEY: &str = "hamlog.settings";

/// Polecenia z natywnego menu i skrótów.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuCommand {
    ChangeOperator,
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
    QsoUpdated,
}

/// Okno potwierdzenia operacji zmieniającej QSO.
pub struct ConfirmDialog {
    pub message: String,
    pub request: Request,
}

/// Okno usuwania profilu z wyborem ścieżki.
pub struct DeleteDialog {
    pub id: Uuid,
    pub name: String,
    pub qso_count: Option<u64>,
}

/// Edytor Profilu QSO; `id == None` dla nowego profilu.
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
        let fields = STATION_FIELDS
            .iter()
            .map(|f| (f.column, crate::fields::format_value(p.station.get(f.column))))
            .collect();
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
    /// Nadpisania pól stacji (kolumna → tekst); pusty tekst = dziedziczenie z profilu.
    pub overrides: BTreeMap<&'static str, String>,
    pub show_station: bool,
    pub focus_call: bool,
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
    pub qsos: Vec<Qso>,
    pub operators: Vec<String>,
    pub selected: Option<Uuid>,
    /// Bufory edycji pól stacji w podglądzie wybranego QSO.
    pub preview: BTreeMap<&'static str, String>,
    pub preview_for: Option<Uuid>,
    pub entry: Entry,
    pub editor: Option<ProfileEditor>,
    pub confirm: Option<ConfirmDialog>,
    pub delete: Option<DeleteDialog>,
    pub new_operator: String,
    pub show_info: bool,
}

impl OpenLog {
    fn new(info: LogInfo, session: Session) -> Self {
        Self {
            info,
            session,
            profiles: Vec::new(),
            qsos: Vec::new(),
            operators: Vec::new(),
            selected: None,
            preview: empty_fields(),
            preview_for: None,
            entry: Entry::default(),
            editor: None,
            confirm: None,
            delete: None,
            new_operator: String::new(),
            show_info: false,
        }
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
    /// Backend wybrany przez użytkownika; brak wyboru domyślnego (log-storage).
    pub backend: Option<Backend>,
}

pub struct App {
    pub svc: Service,
    pending: HashMap<RequestId, Kind>,
    pub settings: Settings,
    pub log: Option<OpenLog>,
    pub start: Start,
    pub status: Option<(String, bool)>,
    pub show_settings: bool,
    pub menu_rx: mpsc::Receiver<MenuCommand>,
    #[cfg(target_os = "macos")]
    _menu: Option<muda::Menu>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = cc.egui_ctx.clone();
        let svc = Service::start(move || ctx.request_repaint()).expect("nie udało się uruchomić rdzenia");
        let settings: Settings =
            cc.storage.and_then(|s| eframe::get_value(s, SETTINGS_KEY)).unwrap_or_default();
        let (menu_tx, menu_rx) = mpsc::channel();
        #[cfg(target_os = "macos")]
        let menu = crate::menu_macos::install(menu_tx, cc.egui_ctx.clone());
        #[cfg(not(target_os = "macos"))]
        drop(menu_tx);
        let mut app = Self {
            svc,
            pending: HashMap::new(),
            settings,
            log: None,
            start: Start::default(),
            status: None,
            show_settings: false,
            menu_rx,
            #[cfg(target_os = "macos")]
            _menu: menu,
        };
        // `hamlog <plik logu>` otwiera log od razu.
        if let Some(path) = std::env::args_os().nth(1) {
            app.open_log(PathBuf::from(path));
        }
        app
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

    pub fn create_log(&mut self, path: PathBuf) {
        let multi_op = self.settings.multi_op;
        self.send(Request::CreateLog { path, multi_op }, Kind::Open);
    }

    pub fn open_log(&mut self, path: PathBuf) {
        let multi_op = self.settings.multi_op;
        self.send(Request::OpenLog { path, multi_op }, Kind::Open);
    }

    pub fn reload(&mut self) {
        self.send(Request::ListProfiles, Kind::Load);
        self.send(Request::ListQsos, Kind::Load);
        self.send(Request::KnownOperators, Kind::Load);
        self.send(Request::GetSession, Kind::Session);
    }

    pub fn request_operator_change(&mut self) {
        if self.log.is_some() {
            self.send(Request::RequestOperatorChange, Kind::Session);
        }
    }

    /// Odbiera wszystkie gotowe wyniki z rdzenia (wywoływane w każdej klatce).
    pub fn poll(&mut self) {
        while let Ok(cmd) = self.menu_rx.try_recv() {
            match cmd {
                MenuCommand::ChangeOperator => self.request_operator_change(),
            }
        }
        while let Some((id, result)) = self.svc.try_recv() {
            let kind = self.pending.remove(&id);
            match result {
                Ok(reply) => self.on_reply(kind, reply),
                Err(err) => self.on_error(kind, err),
            }
        }
    }

    fn on_reply(&mut self, kind: Option<Kind>, reply: Reply) {
        match reply {
            Reply::Opened { info, session } => {
                self.settings.last_log = info.path.clone();
                self.info(format!("Otwarto log {}", info.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default()));
                self.log = Some(OpenLog::new(info, session));
                self.reload();
            }
            Reply::Closed => {
                self.log = None;
                self.info("Zamknięto log.");
            }
            Reply::Profiles(p) => {
                if let Some(log) = &mut self.log {
                    log.profiles = p;
                }
            }
            Reply::Qsos(q) => {
                if let Some(log) = &mut self.log {
                    log.qsos = q;
                    log.preview_for = None;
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
                    && matches!(kind, Some(Kind::ProfileCreated)) {
                        log.editor = None;
                        if log.session.active_profile().is_none() {
                            let id = p.id;
                            self.send(Request::SetActiveProfile { id }, Kind::Session);
                        }
                    }
                self.send(Request::ListProfiles, Kind::Load);
            }
            Reply::Qso(q) => {
                let Some(log) = &mut self.log else { return };
                match kind {
                    Some(Kind::QsoSaved) => {
                        let mode = std::mem::take(&mut log.entry.mode);
                        let (freq, band, show) =
                            (log.entry.freq_khz.clone(), log.entry.band.clone(), log.entry.show_station);
                        log.entry = Entry { mode, freq_khz: freq, band, show_station: show, ..Entry::default() };
                        log.selected = Some(q.id);
                        log.qsos.push(q);
                    }
                    _ => {
                        if let Some(slot) = log.qsos.iter_mut().find(|x| x.id == q.id) {
                            *slot = q;
                        }
                        log.preview_for = None;
                    }
                }
            }
            Reply::Count(n) => match kind {
                Some(Kind::DeleteCount(id)) => {
                    if let Some(d) = self.log.as_mut().and_then(|l| l.delete.as_mut()).filter(|d| d.id == id) {
                        d.qso_count = Some(n);
                    }
                }
                Some(Kind::Confirmable(req)) => {
                    let msg = match req {
                        Request::EditProfile { .. } => format!("Zapisano Profil QSO (zmienione QSO: {n})."),
                        Request::RestoreProfileData { .. } => format!("Przywrócono dane z profilu w {n} QSO."),
                        Request::DeleteProfile { mode: DeleteMode::WithQsos, .. } => {
                            format!("Usunięto profil i {n} QSO.")
                        }
                        Request::DeleteProfile { .. } => format!("Usunięto profil; zachowano {n} QSO."),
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

    fn on_error(&mut self, kind: Option<Kind>, err: Error) {
        if let (Error::NeedsConfirmation { affected }, Some(Kind::Confirmable(req))) = (&err, &kind) {
            let affected = *affected;
            let Some(log) = &mut self.log else { return };
            let mut request = req.clone();
            let message = match &mut request {
                Request::EditProfile { id, confirm, .. } => {
                    *confirm = Confirm::Yes { affected };
                    format!(
                        "Zmiana Profilu QSO „{}” zmieni dane stacji w {affected} powiązanych QSO, \
                         które dziedziczą zmieniane pola. QSO z nadpisanymi wartościami pozostaną bez zmian.",
                        log.profile_name(*id)
                    )
                }
                Request::RestoreProfileData { id, confirm } => {
                    *confirm = Confirm::Yes { affected };
                    format!(
                        "Nadpisania pól stacji zostaną usunięte w {affected} QSO profilu „{}”. \
                         Te QSO znów przejmą dane z profilu.",
                        log.profile_name(*id)
                    )
                }
                Request::DeleteProfile { id, confirm, .. } => {
                    *confirm = Confirm::Yes { affected };
                    format!(
                        "Profil QSO „{}” zostanie usunięty razem z {affected} QSO. Tej operacji nie można cofnąć.",
                        log.profile_name(*id)
                    )
                }
                _ => return,
            };
            log.confirm = Some(ConfirmDialog { message, request });
            return;
        }
        let msg = err.to_string();
        if let Some(editor) = self.log.as_mut().and_then(|l| l.editor.as_mut())
            && matches!(kind, Some(Kind::ProfileCreated) | Some(Kind::Confirmable(Request::EditProfile { .. }))) {
                editor.error = Some(msg.clone());
            }
        self.error(msg);
    }
}
