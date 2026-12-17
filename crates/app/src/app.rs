//! Stan aplikacji i obsługa wyników z rdzenia.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::mpsc;

use hlog_core::station_fields::STATION_FIELDS;
use hlog_core::{
    Backend, Confirm, DeleteMode, Error, LogInfo, Qso, QsoProfile, QsoRow, Reply, Request, RequestId, Service, Session,
};
use crate::fields::format_value;
use crate::listview::{Filter, Sort};
use crate::i18n::Lang;
use crate::settings::{SETTINGS_KEY, Settings, WindowKind, WindowMode};
use crate::windows::Workspace;
use uuid::Uuid;

/// Karta okna Ustawień (app-settings).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SettingsTab {
    Profiles,
    Station,
    #[default]
    General,
}

/// Polecenia programu, wspólne dla menu systemowego macOS, menu w oknie i skrótów (D8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    NewLog,
    OpenLog,
    LogInfo,
    CloseLog,
    ChangeOperator,
    Settings,
    ToggleWindow(WindowKind),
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
    /// Lekki wiersz QSO do podmiany albo dopisania na liście.
    Row,
    /// Pełny rekord QSO do okna Edycja QSO.
    EditLoaded,
    /// Zapis pól łączności w oknie Edycja QSO.
    EditSaved,
    /// Zmiana nadpisania pola stacji z okna Edycja QSO.
    EditOverride,
}

/// Okno Edycja QSO (log-view).
pub struct EditQso {
    pub id: Uuid,
    /// Rekord QSO; `None` do czasu odpowiedzi rdzenia.
    pub qso: Option<Qso>,
    pub call: String,
    pub qso_time: String,
    pub freq_khz: String,
    pub band: String,
    pub mode: String,
    pub rst_sent: String,
    pub rst_rcvd: String,
    pub grid: String,
    /// Nadpisania pól stacji (kolumna → tekst); pusty tekst = dziedziczenie z profilu.
    pub overrides: BTreeMap<&'static str, String>,
    /// Zmiany nadpisań do wysłania po udanym zapisie pól łączności.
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

    /// Tekst nadpisania pola zapisany w QSO (pusty, gdy pole dziedziczy).
    pub fn saved_override(&self, column: &str) -> String {
        self.qso
            .as_ref()
            .filter(|q| q.is_overridden(column))
            .map(|q| format_value(q.station.get(column)))
            .unwrap_or_default()
    }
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
    /// Lokator korespondenta.
    pub grid: String,
    /// Nadpisania pól stacji (kolumna → tekst); pusty tekst = dziedziczenie z profilu.
    pub overrides: BTreeMap<&'static str, String>,
    pub show_station: bool,
    pub focus_call: bool,
}

impl Entry {
    /// Czyści pola łączności tak jak po zapisie QSO: częstotliwość, pasmo i emisja zostają,
    /// a kursor wraca do pola znaku (qso-entry).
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
    /// Wspólna lista wierszy QSO (okna Log i Last QSO), od najstarszego.
    pub rows: Vec<QsoRow>,
    pub filter: Filter,
    pub sort: Sort,
    /// Indeksy wierszy okna Log po filtrze i sortowaniu; `None` = do przeliczenia.
    pub view: Option<Vec<usize>>,
    /// Wiersze Last QSO dla znaku; `None` = do przeliczenia.
    pub last: Option<(String, Vec<usize>)>,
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
    fn new(info: LogInfo, session: Session) -> Self {
        Self {
            info,
            session,
            profiles: Vec::new(),
            rows: Vec::new(),
            filter: Filter::default(),
            sort: Sort::default(),
            view: None,
            last: None,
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

    /// Lista wierszy się zmieniła: widoki do przeliczenia.
    pub fn rows_changed(&mut self) {
        self.view = None;
        self.last = None;
    }

    /// Podmienia wiersz o tym samym identyfikatorze albo dopisuje nowy.
    pub fn upsert_row(&mut self, row: QsoRow) {
        match self.rows.iter_mut().find(|r| r.id == row.id) {
            Some(slot) => *slot = row,
            None => self.rows.push(row),
        }
        self.rows_changed();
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
    /// Dlaczego program pokazuje ekran wyboru logu zamiast otworzyć ostatni (log-storage).
    pub reason: Option<String>,
}

pub struct App {
    pub svc: Service,
    /// Siatka mapy przeliczona dla bieżącego rozmiaru okna Mapa.
    pub map: crate::mapview::MapCache,
    pending: HashMap<RequestId, Kind>,
    pub settings: Settings,
    pub log: Option<OpenLog>,
    pub start: Start,
    pub status: Option<(String, bool)>,
    /// Okna programu i ich układ.
    pub ws: Workspace,
    /// Ostatnio ustawiony tytuł okna głównego.
    pub main_title: String,
    /// Oczekiwany rozmiar okna głównego po przełączeniu trybu i numer klatki, do której czekamy.
    pub main_settling: Option<(eframe::egui::Vec2, u64)>,
    pub settings_tab: SettingsTab,
    /// Tekst pola nazwy stanowiska; zapisywany do ustawień tylko, gdy jest poprawny.
    pub station_name_edit: String,
    pub menu_rx: mpsc::Receiver<Command>,
    #[cfg(target_os = "macos")]
    pub(crate) menu: Option<crate::menu_macos::NativeMenu>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = cc.egui_ctx.clone();
        let svc = Service::start(move || ctx.request_repaint()).expect("nie udało się uruchomić rdzenia");
        let settings = cc
            .storage
            .and_then(|s| eframe::get_value::<Settings>(s, SETTINGS_KEY))
            .unwrap_or_default()
            .upgraded(Lang::system());
        crate::i18n::set_lang(settings.lang());
        let (menu_tx, menu_rx) = mpsc::channel();
        #[cfg(target_os = "macos")]
        let menu = crate::menu_macos::install(menu_tx, cc.egui_ctx.clone());
        #[cfg(not(target_os = "macos"))]
        drop(menu_tx);
        let station_name_edit = settings.station_name.clone();
        let ws = Workspace::from_settings(&settings);
        let mut app = Self {
            svc,
            pending: HashMap::new(),
            settings,
            log: None,
            start: Start::default(),
            map: Default::default(),
            status: None,
            ws,
            main_title: "HLog".to_owned(),
            main_settling: None,
            settings_tab: SettingsTab::default(),
            station_name_edit,
            menu_rx,
            #[cfg(target_os = "macos")]
            menu,
        };
        app.open_at_start(std::env::args_os().nth(1).map(PathBuf::from));
        app
    }

    /// Start programu (log-storage): log z argumentu ma pierwszeństwo przed ostatnio używanym;
    /// gdy żadnego nie da się otworzyć, ekran wyboru logu podaje przyczynę.
    fn open_at_start(&mut self, arg: Option<PathBuf>) {
        let path = match (arg, self.settings.last_log.clone()) {
            (Some(path), _) => path,
            (None, Some(last)) if last.is_file() => last,
            (None, Some(last)) => {
                self.start.reason = Some(tr!("start-last-missing", path = last.display().to_string()));
                return;
            }
            (None, None) => {
                self.start.reason = Some(tr!("start-no-log-yet"));
                return;
            }
        };
        self.open_log(path);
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

    /// Wykonuje polecenie z menu albo skrótu.
    pub fn run(&mut self, cmd: Command) {
        if cmd.needs_log() && self.log.is_none() {
            return;
        }
        match cmd {
            Command::NewLog => {
                if self.log.is_some() {
                    self.send(Request::CloseLog, Kind::Close);
                }
                self.start.backend = None;
            }
            Command::OpenLog => {
                if let Some(path) = crate::views::file_filter(rfd::FileDialog::new()).pick_file() {
                    self.open_log(path);
                }
            }
            Command::LogInfo => {
                if let Some(log) = &mut self.log {
                    log.show_info = true;
                }
            }
            Command::CloseLog => self.send(Request::CloseLog, Kind::Close),
            Command::ChangeOperator => self.request_operator_change(),
            Command::Settings => self.ws.open(WindowKind::Settings),
            Command::ToggleWindow(kind) => self.ws.toggle(kind),
            Command::SetMode(mode) => self.set_mode(mode),
            Command::ToggleMode => self.set_mode(match self.ws.mode() {
                WindowMode::Single => WindowMode::Multi,
                WindowMode::Multi => WindowMode::Single,
            }),
        }
    }

    /// Przełącza tryb okien od razu (workspace-windows, app-settings).
    pub fn set_mode(&mut self, mode: WindowMode) {
        self.settings.window_mode = mode;
        self.ws.switch(mode);
    }

    /// Zmienia język interfejsu od razu, także w menu natywnym (ui-localization).
    pub fn set_language(&mut self, lang: Lang) {
        self.settings.lang = Some(lang);
        crate::i18n::set_lang(lang);
        #[cfg(target_os = "macos")]
        if let Some(menu) = &self.menu {
            menu.relabel();
        }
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
        self.send(Request::ListQsoRows, Kind::Load);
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
            #[cfg(target_os = "macos")]
            if let Some(menu) = &mut self.menu {
                menu.invalidate();
            }
            self.run(cmd);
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
                self.start.reason = None;
                let path = info.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
                self.info(tr!("msg-log-opened", path = path));
                self.log = Some(OpenLog::new(info, session));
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
            // Okna listy używają lekkich wierszy (D6); pełnej listy rekordów nie pobieramy.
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
                    && matches!(kind, Some(Kind::ProfileCreated)) {
                        log.editor = None;
                        if log.session.active_profile().is_none() {
                            let id = p.id;
                            self.send(Request::SetActiveProfile { id }, Kind::Session);
                        }
                    }
                self.send(Request::ListProfiles, Kind::Load);
            }
            Reply::Qso(q) => self.on_qso(kind, q),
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

    fn on_qso(&mut self, kind: Option<Kind>, q: Qso) {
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
                self.ws.close(WindowKind::EditQso);
                for req in pending.unwrap_or_default() {
                    self.send(req, Kind::EditOverride);
                }
                // Rdzeń wykonuje polecenia po kolei: wiersz odczytamy po wszystkich zmianach.
                self.send(Request::QsoRow { id }, Kind::Row);
                self.info(tr!("msg-qso-edited", call = q.call.as_str()));
            }
            _ => self.send(Request::QsoRow { id }, Kind::Row),
        }
    }

    /// Otwiera okno Edycja QSO dla zapisanego QSO (log-view).
    pub fn open_edit(&mut self, id: Uuid) {
        let Some(log) = &mut self.log else { return };
        log.edit = Some(EditQso::new(id));
        self.send(Request::GetQso { id }, Kind::EditLoaded);
        self.ws.open(WindowKind::EditQso);
    }

    /// Otwiera Ustawienia na karcie Profile QSO.
    pub fn show_profiles_tab(&mut self) {
        self.settings_tab = SettingsTab::Profiles;
        self.ws.open(WindowKind::Settings);
    }

    fn on_error(&mut self, kind: Option<Kind>, err: Error) {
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
            // Wskazujemy miejsce wyboru profilu (qso-entry: „Próba zapisu bez profilu”).
            self.show_profiles_tab();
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
            && matches!(kind, Some(Kind::ProfileCreated) | Some(Kind::Confirmable(Request::EditProfile { .. }))) {
                editor.error = Some(msg.clone());
            }
        self.error(msg);
    }
}
