//! Aplikacja iced (design.md D1): wiadomości, aktualizacja stanu, okna (ramki albo okna systemowe).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, mpsc};
use std::time::Duration;

use iced::futures::channel::mpsc as fmpsc;
use iced::futures::{Stream, StreamExt};
use iced::keyboard::{self, key::Named};
use iced::widget::{operation, pane_grid};
use iced::{Event, Point, Size, Subscription, Task, event, window};

use hlog_core::station_fields::STATION_FIELDS;
use hlog_core::{Backend, Confirm, DeleteMode, NewQso, QsoEdit, Request, Service};
use uuid::Uuid;

use crate::fields::{parse_khz, parse_station, parse_value};
use crate::geom::{Rect, Vec2, pos2, vec2};
use crate::i18n::Lang;
use crate::listview::SortColumn;
use crate::settings::{STATION_NAME_MAX, Settings, WindowKind, WindowMode, validate_station_name};
use crate::state::{Command, Core, DeleteDialog, EditQso, Effects, Kind, ProfileEditor, SettingsTab};
use crate::windows::{Workspace, clamp_rect};

/// Wysokość paska stanu na dole okna głównego.
pub const STATUS_H: f32 = 30.0;
/// Identyfikator pola znaku w New QSO (fokus po zapisie).
pub const CALL_ID: &str = "entry-call";
pub const OPERATOR_ID: &str = "operator-new";
/// Opóźnienie zapisu ustawień po zmianie (D5): przeciąganie granic nie zapisuje przy każdym ruchu.
const SAVE_DELAY: Duration = Duration::from_millis(500);
/// Czas na ustalenie rozmiaru okna głównego po przełączeniu trybu (D4).
const SETTLE: Duration = Duration::from_millis(700);
/// Minimalny rozmiar ramki (D2).
pub const FRAME_MIN: f32 = 120.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryField {
    Call,
    Freq,
    Band,
    Mode,
    RstSent,
    RstRcvd,
    Grid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditField {
    Call,
    Time,
    Freq,
    Band,
    Mode,
    RstSent,
    RstRcvd,
    Grid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableId {
    Log,
    Last,
}

#[derive(Debug, Clone)]
pub enum Message {
    Wake,
    /// Odświeżenie terminatora co minutę przy otwartej Mapie (D6).
    MapTick,
    /// Zapis ustawień po opóźnieniu (D5).
    SaveNow,
    /// Koniec ustalania rozmiaru okna głównego po przełączeniu trybu (D4).
    Settled,
    /// Rzeczywiste położenie i rozmiar okna głównego po ustaleniu.
    MainGeometry(Option<Point>, Size),
    Event(window::Id, Event, bool),
    Monitor(Option<Size>),
    /// Polecenie z paska menu w oknie (Windows, Linux).
    Cmd(Command),
    /// Rozwinięte menu paska w oknie (indeks) albo zamknięte.
    MenuBar(Option<usize>),
    // Ekran startowy
    StartBackend(Backend),
    StartCreate,
    StartOpen,
    StartOpenLast,
    // New QSO
    Entry(EntryField, String),
    EntryOverride(&'static str, String),
    EntrySubmit,
    PickProfile(Uuid),
    ShowProfiles,
    ToggleStation,
    // Log
    Search(String),
    FilterBand(Option<String>),
    FilterMode(Option<String>),
    FilterProfile(Option<Option<Uuid>>),
    FilterOperator(Option<Option<String>>),
    DateFrom(String),
    DateTo(String),
    ClearFilters,
    SortBy(SortColumn),
    RowClick(Uuid),
    RowOpen(Uuid),
    Scrolled(TableId, f32, f32),
    // Ustawienia
    SettingsTab(SettingsTab),
    Lang(Lang),
    Mode(WindowMode),
    MultiOp(bool),
    StationName(String),
    // Profile QSO
    NewProfile,
    EditProfile(Uuid),
    Activate(Uuid),
    EdName(String),
    EdField(&'static str, String),
    EdSave,
    EdLock,
    EdRestore,
    EdDelete,
    EdClose,
    DelWith,
    DelKeep,
    DelCancel,
    ConfirmYes,
    ConfirmNo,
    // Edycja QSO
    Edit(EditField, String),
    EditOverride(&'static str, String),
    EditSave,
    EditCancel,
    // Operator
    OpChoose(Option<String>),
    OpNew(String),
    OpSubmit,
    LogInfoClose,
    // Ramki i okna
    Close(WindowKind),
    PaneClick(pane_grid::Pane),
    PaneDrag(pane_grid::DragEvent),
    PaneResize(pane_grid::ResizeEvent),
}

/// Przewinięcie tabeli (do rysowania tylko widocznych wierszy).
#[derive(Clone, Copy)]
pub struct Scroll {
    pub offset: f32,
    pub height: f32,
}

impl Default for Scroll {
    fn default() -> Self {
        Self { offset: 0.0, height: 1200.0 }
    }
}

pub struct App {
    pub core: Core,
    pub settings: Settings,
    saved: Option<Settings>,
    save_pending: bool,
    pub ws: Workspace,
    pub settings_tab: SettingsTab,
    pub station_name_edit: String,
    menu_rx: mpsc::Receiver<Command>,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    menu_tx: Option<mpsc::Sender<Command>>,
    #[cfg(target_os = "macos")]
    menu: Option<crate::menu_macos::NativeMenu>,
    /// Pasek menu w oknie: na Windows i Linuksie, na macOS tylko z `HLOG_MENU_BAR=1` (test).
    pub menu_bar: bool,
    pub menu_bar_open: Option<usize>,
    pub main_id: window::Id,
    os_windows: BTreeMap<WindowKind, window::Id>,
    os_geom: BTreeMap<WindowKind, (Option<Point>, Size)>,
    main_pos: Option<Point>,
    pub main_size: Size,
    settling: bool,
    monitor: Option<Size>,
    /// Ramki trybu jednookienkowego (D2); `None` poza tym trybem albo bez ramek.
    pub panes: Option<pane_grid::State<WindowKind>>,
    pub scroll: [Scroll; 2],
    /// Fokus w New QSO według D9: Esc czyści wtedy łączność.
    entry_active: bool,
    pub map_cache: iced::widget::canvas::Cache,
}

static WAKE_TX: OnceLock<fmpsc::UnboundedSender<()>> = OnceLock::new();
static WAKE_RX: Mutex<Option<fmpsc::UnboundedReceiver<()>>> = Mutex::new(None);

fn wake() {
    if let Some(tx) = WAKE_TX.get() {
        let _ = tx.unbounded_send(());
    }
}

fn wake_stream() -> impl Stream<Item = Message> {
    let rx = WAKE_RX.lock().unwrap().take().expect("strumień wybudzeń uruchamiany raz");
    rx.map(|()| Message::Wake)
}

pub fn file_filter(d: rfd::FileDialog) -> rfd::FileDialog {
    d.add_filter(tr!("file-filter"), &["hlog", "sqlite"])
}

fn to_size(v: Vec2) -> Size {
    Size::new(v.x, v.y)
}

/// Wiadomość po upływie czasu, bez stałego taktu (D6).
fn after(d: Duration, msg: Message) -> Task<Message> {
    Task::perform(tokio::time::sleep(d), move |()| msg.clone())
}

impl App {
    pub fn boot() -> (Self, Task<Message>) {
        let (tx, rx) = fmpsc::unbounded();
        let _ = WAKE_TX.set(tx);
        *WAKE_RX.lock().unwrap() = Some(rx);
        let svc = Service::start(wake).expect("nie udało się uruchomić rdzenia");
        let settings = crate::store::load().upgraded(Lang::system());
        crate::i18n::set_lang(settings.lang());
        let (menu_tx, menu_rx) = mpsc::channel();
        let mut ws = Workspace::from_settings(&settings);
        let main_rect = ws.take_main_restore().flatten();
        let size = main_rect.map_or_else(|| ws.mode().default_main_size(), |r| r.size());
        let (main_id, open) = window::open(window::Settings {
            size: to_size(size),
            position: main_rect.map_or(window::Position::Default, |r| window::Position::Specific(Point::new(r.min.x, r.min.y))),
            min_size: Some(Size::new(520.0, 180.0)),
            exit_on_close_request: false,
            ..window::Settings::default()
        });
        let mut core = Core::new(svc);
        core.last_log = settings.last_log.clone();
        let station_name_edit = settings.station_name.clone();
        let menu_bar = cfg!(not(target_os = "macos")) || std::env::var_os("HLOG_MENU_BAR").is_some_and(|v| v == "1");
        let mut app = Self {
            core,
            saved: crate::store::exists().then(|| settings.clone()),
            save_pending: false,
            settings,
            ws,
            settings_tab: SettingsTab::default(),
            station_name_edit,
            menu_rx,
            menu_tx: Some(menu_tx),
            #[cfg(target_os = "macos")]
            menu: None,
            menu_bar,
            menu_bar_open: None,
            main_id,
            os_windows: BTreeMap::new(),
            os_geom: BTreeMap::new(),
            main_pos: main_rect.map(|r| Point::new(r.min.x, r.min.y)),
            main_size: to_size(size),
            settling: false,
            monitor: None,
            panes: None,
            scroll: [Scroll::default(); 2],
            entry_active: true,
            map_cache: Default::default(),
        };
        app.open_at_start(std::env::args_os().nth(1).map(PathBuf::from));
        let monitor = window::monitor_size(main_id).map(Message::Monitor);
        (app, open.discard().chain(monitor))
    }

    fn open_at_start(&mut self, arg: Option<PathBuf>) {
        let path = match (arg, self.settings.last_log.clone()) {
            (Some(path), _) => path,
            (None, Some(last)) if last.is_file() => last,
            (None, Some(last)) => {
                self.core.start.reason = Some(tr!("start-last-missing", path = last.display().to_string()));
                return;
            }
            (None, None) => {
                self.core.start.reason = Some(tr!("start-no-log-yet"));
                return;
            }
        };
        self.open_log(path);
    }

    pub fn create_log(&mut self, path: PathBuf) {
        let multi_op = self.settings.multi_op;
        self.core.send(Request::CreateLog { path, multi_op }, Kind::Open);
    }

    pub fn open_log(&mut self, path: PathBuf) {
        let multi_op = self.settings.multi_op;
        self.core.send(Request::OpenLog { path, multi_op }, Kind::Open);
    }

    pub fn title(&self, id: window::Id) -> String {
        if id == self.main_id {
            return match self.ws.mode() {
                WindowMode::Multi if self.core.log.is_some() => format!("{} – HLog", tr!("window-new-qso")),
                _ => "HLog".to_owned(),
            };
        }
        match self.os_kind(id) {
            Some(k) => format!("{} – HLog", tr!(k.title_key())),
            None => "HLog".to_owned(),
        }
    }

    /// Rodzaj okna systemowego o danym identyfikatorze (tryb wielookienkowy).
    pub fn os_kind(&self, id: window::Id) -> Option<WindowKind> {
        self.os_windows.iter().find(|(_, w)| **w == id).map(|(k, _)| *k)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            Subscription::run(wake_stream),
            event::listen_raw(|e, status, id| {
                let keep = matches!(
                    e,
                    Event::Keyboard(keyboard::Event::KeyPressed { .. })
                        | Event::Window(
                            window::Event::Moved(_)
                                | window::Event::Resized(_)
                                | window::Event::CloseRequested
                                | window::Event::Opened { .. }
                        )
                );
                keep.then(|| Message::Event(id, e, status == event::Status::Captured))
            }),
        ];
        if self.core.log.is_some() && self.ws.is_open(WindowKind::Map) {
            // Terminator przesuwa się z czasem: przerysowanie co minutę, tylko przy otwartej Mapie (D6).
            subs.push(iced::time::every(Duration::from_secs(60)).map(|_| Message::MapTick));
        }
        Subscription::batch(subs)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let mut tasks = vec![self.handle(message)];
        tasks.push(self.after_update());
        Task::batch(tasks)
    }

    fn handle(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Wake => {
                // Jedno polecenie naraz; następne po kolejnym wybudzeniu.
                if let Ok(cmd) = self.menu_rx.try_recv() {
                    #[cfg(target_os = "macos")]
                    if let Some(menu) = &mut self.menu {
                        menu.invalidate();
                    }
                    let t = self.run(cmd);
                    return t.chain(Task::done(Message::Wake));
                }
            }
            Message::MapTick => {}
            Message::SaveNow => {
                self.save_pending = false;
                self.save_if_changed();
            }
            Message::Settled => {
                self.settling = false;
                // Ruchy okna w czasie ustalania nie były zapisywane: odczyt tego, gdzie okno jest naprawdę.
                let id = self.main_id;
                return window::position(id).then(move |p| window::size(id).map(move |s| Message::MainGeometry(p, s)));
            }
            Message::MainGeometry(p, s) => {
                self.main_pos = p.or(self.main_pos);
                self.main_size = s;
                self.track_main();
            }
            Message::Event(id, e, captured) => return self.on_event(id, e, captured),
            Message::Monitor(m) => self.monitor = m,
            Message::Cmd(cmd) => {
                self.menu_bar_open = None;
                return self.run(cmd);
            }
            Message::MenuBar(i) => self.menu_bar_open = i,
            Message::StartBackend(b) => self.core.start.backend = Some(b),
            Message::StartCreate => {
                if self.core.start.backend.is_some()
                    && let Some(path) = file_filter(rfd::FileDialog::new()).set_file_name("log.hlog").save_file()
                {
                    self.create_log(path);
                }
            }
            Message::StartOpen => {
                if let Some(path) = file_filter(rfd::FileDialog::new()).pick_file() {
                    self.open_log(path);
                }
            }
            Message::StartOpenLast => {
                if let Some(last) = self.settings.last_log.clone() {
                    self.open_log(last);
                }
            }
            Message::Entry(f, v) => {
                self.entry_active = true;
                if let Some(log) = &mut self.core.log {
                    let e = &mut log.entry;
                    let slot = match f {
                        EntryField::Call => &mut e.call,
                        EntryField::Freq => &mut e.freq_khz,
                        EntryField::Band => &mut e.band,
                        EntryField::Mode => &mut e.mode,
                        EntryField::RstSent => &mut e.rst_sent,
                        EntryField::RstRcvd => &mut e.rst_rcvd,
                        EntryField::Grid => &mut e.grid,
                    };
                    // Znak: najwyżej 15 znaków.
                    *slot = if f == EntryField::Call { v.chars().take(15).collect() } else { v };
                }
            }
            Message::EntryOverride(col, v) => {
                self.entry_active = true;
                if let Some(log) = &mut self.core.log {
                    log.entry.overrides.insert(col, v);
                }
            }
            Message::EntrySubmit => self.submit_qso(),
            Message::PickProfile(id) => {
                if self.core.log.as_ref().is_some_and(|l| l.session.active_profile() != Some(id)) {
                    self.core.send(Request::SetActiveProfile { id }, Kind::Session);
                }
            }
            Message::ShowProfiles => return self.show_profiles_tab(),
            Message::ToggleStation => {
                if let Some(log) = &mut self.core.log {
                    log.entry.show_station = !log.entry.show_station;
                }
            }
            Message::Search(s) => self.filter(|f| f.search = s),
            Message::FilterBand(v) => self.filter(|f| f.band = v),
            Message::FilterMode(v) => self.filter(|f| f.mode = v),
            Message::FilterProfile(v) => self.filter(|f| f.profile = v),
            Message::FilterOperator(v) => self.filter(|f| f.operator = v),
            Message::DateFrom(s) => self.filter(|f| f.date_from = s),
            Message::DateTo(s) => self.filter(|f| f.date_to = s),
            Message::ClearFilters => self.filter(|f| f.clear()),
            Message::SortBy(col) => {
                if let Some(log) = &mut self.core.log {
                    log.sort.click(col);
                    log.rows_changed();
                }
            }
            Message::RowClick(id) => {
                if let Some(log) = &mut self.core.log {
                    log.selected = Some(id);
                }
            }
            Message::RowOpen(id) => return self.open_edit(id),
            Message::Scrolled(t, offset, height) => {
                self.scroll[t as usize] = Scroll { offset, height };
            }
            Message::SettingsTab(t) => self.settings_tab = t,
            Message::Lang(l) => self.set_language(l),
            Message::Mode(m) => self.set_mode(m),
            Message::MultiOp(on) => {
                self.settings.multi_op = on;
                if self.core.log.is_some() {
                    self.core.send(Request::SetMultiOp(on), Kind::Session);
                }
            }
            Message::StationName(s) => {
                self.entry_active = false;
                if let Ok(name) = validate_station_name(&s) {
                    self.settings.station_name = name;
                }
                self.station_name_edit = s;
            }
            Message::NewProfile => {
                if let Some(log) = &mut self.core.log {
                    log.editor = Some(ProfileEditor::new_profile());
                }
            }
            Message::EditProfile(id) => {
                if let Some(log) = &mut self.core.log
                    && let Some(p) = log.profiles.iter().find(|p| p.id == id)
                {
                    log.editor = Some(ProfileEditor::edit(p));
                }
            }
            Message::Activate(id) => self.core.send(Request::SetActiveProfile { id }, Kind::Session),
            Message::EdName(s) => self.editor(|e| e.name = s),
            Message::EdField(col, s) => self.editor(|e| {
                e.fields.insert(col, s);
            }),
            Message::EdSave => self.editor_save(),
            Message::EdLock => {
                let mut send = None;
                self.editor(|ed| {
                    if let Some(id) = ed.id {
                        ed.locked = !ed.locked;
                        send = Some(Request::SetProfileLocked { id, locked: ed.locked });
                    }
                });
                if let Some(req) = send {
                    self.core.send(req, Kind::Load);
                }
            }
            Message::EdRestore => {
                let id = self.core.log.as_ref().and_then(|l| l.editor.as_ref()).and_then(|e| e.id);
                if let Some(id) = id {
                    let req = Request::RestoreProfileData { id, confirm: Confirm::No };
                    self.core.send(req.clone(), Kind::Confirmable(req));
                }
            }
            Message::EdDelete => {
                let d = self
                    .core
                    .log
                    .as_ref()
                    .and_then(|l| l.editor.as_ref())
                    .and_then(|e| e.id.map(|id| DeleteDialog { id, name: e.name.clone(), qso_count: None }));
                if let Some(d) = d {
                    let id = d.id;
                    if let Some(log) = &mut self.core.log {
                        log.delete = Some(d);
                    }
                    self.core.send(Request::ProfileQsoCount { id }, Kind::DeleteCount(id));
                }
            }
            Message::EdClose => {
                if let Some(log) = &mut self.core.log {
                    log.editor = None;
                }
            }
            Message::DelWith | Message::DelKeep => {
                let mode = if matches!(message, Message::DelWith) { DeleteMode::WithQsos } else { DeleteMode::KeepQsos };
                if let Some(id) = self.core.log.as_ref().and_then(|l| l.delete.as_ref()).map(|d| d.id) {
                    let req = Request::DeleteProfile { id, mode, confirm: Confirm::No };
                    self.core.send(req.clone(), Kind::Confirmable(req));
                }
            }
            Message::DelCancel => {
                if let Some(log) = &mut self.core.log {
                    log.delete = None;
                }
            }
            Message::ConfirmYes => {
                if let Some(c) = self.core.log.as_mut().and_then(|l| l.confirm.take()) {
                    let req = c.request;
                    self.core.send(req.clone(), Kind::Confirmable(req));
                }
            }
            Message::ConfirmNo => {
                // Rezygnacja: profil i QSO pozostają bez zmian.
                if let Some(log) = &mut self.core.log {
                    log.confirm = None;
                }
            }
            Message::Edit(f, v) => {
                self.entry_active = false;
                if let Some(e) = self.core.log.as_mut().and_then(|l| l.edit.as_mut()) {
                    let slot = match f {
                        EditField::Call => &mut e.call,
                        EditField::Time => &mut e.qso_time,
                        EditField::Freq => &mut e.freq_khz,
                        EditField::Band => &mut e.band,
                        EditField::Mode => &mut e.mode,
                        EditField::RstSent => &mut e.rst_sent,
                        EditField::RstRcvd => &mut e.rst_rcvd,
                        EditField::Grid => &mut e.grid,
                    };
                    *slot = v;
                }
            }
            Message::EditOverride(col, v) => {
                self.entry_active = false;
                if let Some(e) = self.core.log.as_mut().and_then(|l| l.edit.as_mut()) {
                    e.overrides.insert(col, v);
                }
            }
            Message::EditSave => self.edit_save(),
            Message::EditCancel => return self.handle(Message::Close(WindowKind::EditQso)),
            Message::OpChoose(call) => {
                self.core.send(Request::ChooseOperator(call), Kind::Session);
                self.core.send(Request::KnownOperators, Kind::Load);
            }
            Message::OpNew(s) => {
                self.entry_active = false;
                if let Some(log) = &mut self.core.log {
                    log.new_operator = s;
                }
            }
            Message::OpSubmit => {
                let call = self
                    .core
                    .log
                    .as_mut()
                    .filter(|l| !l.new_operator.trim().is_empty())
                    .map(|l| std::mem::take(&mut l.new_operator));
                if let Some(call) = call {
                    return self.handle(Message::OpChoose(Some(call)));
                }
            }
            Message::LogInfoClose => {
                if let Some(log) = &mut self.core.log {
                    log.show_info = false;
                }
            }
            Message::Close(k) => {
                self.ws.close(k);
                if k == WindowKind::EditQso
                    && let Some(log) = &mut self.core.log
                {
                    log.edit = None;
                }
            }
            Message::PaneClick(p) => {
                // Kliknięcie w innej ramce niż New QSO zdejmuje „fokus w New QSO” (D9).
                let kind = self.panes.as_ref().and_then(|s| s.get(p)).copied();
                self.entry_active = kind == Some(WindowKind::NewQso);
            }
            Message::PaneDrag(pane_grid::DragEvent::Dropped { pane, target }) => {
                if let Some(state) = &mut self.panes {
                    state.drop(pane, target);
                    self.ws.dock_mut().set_from_grid(state);
                }
            }
            Message::PaneDrag(_) => {}
            Message::PaneResize(pane_grid::ResizeEvent { split, ratio }) => {
                if let Some(state) = &mut self.panes {
                    state.resize(split, ratio);
                    self.ws.dock_mut().set_from_grid(state);
                }
            }
        }
        Task::none()
    }

    fn filter(&mut self, f: impl FnOnce(&mut crate::listview::Filter)) {
        self.entry_active = false;
        if let Some(log) = &mut self.core.log {
            f(&mut log.filter);
            log.rows_changed();
            self.scroll[TableId::Log as usize].offset = 0.0;
        }
    }

    fn editor(&mut self, f: impl FnOnce(&mut ProfileEditor)) {
        self.entry_active = false;
        if let Some(ed) = self.core.log.as_mut().and_then(|l| l.editor.as_mut()) {
            f(ed);
        }
    }

    /// Wykonuje polecenie z menu.
    pub fn run(&mut self, cmd: Command) -> Task<Message> {
        if cmd.needs_log() && self.core.log.is_none() {
            return Task::none();
        }
        match cmd {
            Command::NewLog => {
                if self.core.log.is_some() {
                    self.core.send(Request::CloseLog, Kind::Close);
                }
                self.core.start.backend = None;
            }
            Command::OpenLog => {
                if let Some(path) = file_filter(rfd::FileDialog::new()).pick_file() {
                    self.open_log(path);
                }
            }
            Command::LogInfo => {
                if let Some(log) = &mut self.core.log {
                    log.show_info = true;
                }
            }
            Command::CloseLog => self.core.send(Request::CloseLog, Kind::Close),
            Command::ChangeOperator => {
                if self.core.log.is_some() {
                    self.core.send(Request::RequestOperatorChange, Kind::Session);
                }
            }
            Command::Settings => {
                self.ws.open(WindowKind::Settings);
                return self.raise(WindowKind::Settings);
            }
            Command::ToggleWindow(kind) => {
                self.ws.toggle(kind);
                if self.ws.is_open(kind) {
                    return self.raise(kind);
                }
            }
            Command::SetMode(mode) => self.set_mode(mode),
            Command::ToggleMode => self.set_mode(match self.ws.mode() {
                WindowMode::Single => WindowMode::Multi,
                WindowMode::Multi => WindowMode::Single,
            }),
        }
        Task::none()
    }

    /// Okno otwarte z menu w trybie wielookienkowym dostaje fokus.
    fn raise(&mut self, kind: WindowKind) -> Task<Message> {
        match (self.ws.mode(), self.os_windows.get(&kind)) {
            (WindowMode::Multi, Some(id)) => window::gain_focus(*id),
            _ => Task::none(),
        }
    }

    pub fn set_mode(&mut self, mode: WindowMode) {
        if mode == self.ws.mode() {
            return;
        }
        self.settings.window_mode = mode;
        self.ws.switch(mode);
        self.panes = None;
    }

    pub fn set_language(&mut self, lang: Lang) {
        self.settings.lang = Some(lang);
        crate::i18n::set_lang(lang);
        #[cfg(target_os = "macos")]
        if let Some(menu) = &self.menu {
            menu.relabel();
        }
    }

    pub fn show_profiles_tab(&mut self) -> Task<Message> {
        self.settings_tab = SettingsTab::Profiles;
        self.ws.open(WindowKind::Settings);
        self.raise(WindowKind::Settings)
    }

    pub fn open_edit(&mut self, id: Uuid) -> Task<Message> {
        let Some(log) = &mut self.core.log else { return Task::none() };
        log.edit = Some(EditQso::new(id));
        self.core.send(Request::GetQso { id }, Kind::EditLoaded);
        self.ws.open(WindowKind::EditQso);
        self.entry_active = false;
        self.raise(WindowKind::EditQso)
    }

    fn submit_qso(&mut self) {
        let Some(log) = &mut self.core.log else { return };
        let e = &log.entry;
        let result = (|| {
            let overrides = parse_station(STATION_FIELDS.iter().map(|f| (f, &e.overrides[f.column])))?;
            Ok::<_, String>(NewQso {
                call: e.call.clone(),
                freq_hz: parse_khz(&e.freq_khz)?,
                band: Some(e.band.clone()),
                mode: e.mode.clone(),
                rst_sent: Some(e.rst_sent.clone()),
                rst_rcvd: Some(e.rst_rcvd.clone()),
                grid: Some(e.grid.clone()),
                overrides,
            })
        })();
        match result {
            Ok(q) => self.core.send(Request::SaveQso(q), Kind::QsoSaved),
            Err(msg) => self.core.error(msg),
        }
    }

    fn editor_save(&mut self) {
        let Some(ed) = self.core.log.as_mut().and_then(|l| l.editor.as_mut()) else { return };
        if ed.locked {
            return;
        }
        match parse_station(STATION_FIELDS.iter().map(|f| (f, &ed.fields[f.column]))) {
            Err(e) => ed.error = Some(e),
            Ok(station) => {
                ed.error = None;
                let name = ed.name.clone();
                let (req, kind) = match ed.id {
                    None => (Request::CreateProfile { name, station }, Kind::ProfileCreated),
                    Some(id) => {
                        let req = Request::EditProfile { id, name, station, confirm: Confirm::No };
                        (req.clone(), Kind::Confirmable(req))
                    }
                };
                self.core.send(req, kind);
            }
        }
    }

    fn edit_save(&mut self) {
        let Some(edit) = self.core.log.as_mut().and_then(|l| l.edit.as_mut()) else { return };
        let result = (|| {
            let mut ops = Vec::new();
            for f in STATION_FIELDS {
                let text = &edit.overrides[f.column];
                if text.trim() == edit.saved_override(f.column).trim() {
                    continue;
                }
                let column = f.column.to_owned();
                ops.push(match parse_value(f, text)? {
                    Some(value) => Request::SetQsoOverride { id: edit.id, column, value },
                    None => Request::ClearQsoOverride { id: edit.id, column },
                });
            }
            let changes = QsoEdit {
                call: edit.call.clone(),
                qso_time: edit.qso_time.clone(),
                freq_hz: parse_khz(&edit.freq_khz)?,
                band: Some(edit.band.clone()),
                mode: edit.mode.clone(),
                rst_sent: Some(edit.rst_sent.clone()),
                rst_rcvd: Some(edit.rst_rcvd.clone()),
                grid: Some(edit.grid.clone()),
            };
            Ok::<_, String>((changes, ops))
        })();
        match result {
            Ok((changes, ops)) => {
                edit.error = None;
                edit.pending = ops;
                let id = edit.id;
                self.core.send(Request::EditQso { id, edit: changes }, Kind::EditSaved);
            }
            Err(msg) => edit.error = Some(msg),
        }
    }

    /// Esc poza polem tekstowym zamyka najwyższe okno dialogowe (D3). Okna operatora nie da się
    /// zamknąć bez wyboru (operator-session).
    fn close_top_dialog(&mut self) -> Task<Message> {
        if self.menu_bar_open.take().is_some() {
            return Task::none();
        }
        let Some(log) = &self.core.log else {
            if self.ws.mode() == WindowMode::Single && self.ws.is_open(WindowKind::Settings) {
                return self.handle(Message::Close(WindowKind::Settings));
            }
            return Task::none();
        };
        let single = self.ws.mode() == WindowMode::Single;
        let msg = if log.session.operator_pending() {
            return Task::none();
        } else if log.confirm.is_some() {
            Message::ConfirmNo
        } else if log.delete.is_some() {
            Message::DelCancel
        } else if log.editor.is_some() {
            Message::EdClose
        } else if log.show_info {
            Message::LogInfoClose
        } else if single && self.ws.is_open(WindowKind::EditQso) {
            Message::Close(WindowKind::EditQso)
        } else if single && self.ws.is_open(WindowKind::Settings) {
            Message::Close(WindowKind::Settings)
        } else {
            return Task::none();
        };
        self.handle(msg)
    }

    fn on_event(&mut self, id: window::Id, e: Event, captured: bool) -> Task<Message> {
        match e {
            Event::Window(window::Event::Opened { position, size }) => {
                if id == self.main_id {
                    self.main_pos = position.or(self.main_pos);
                    self.main_size = size;
                    #[cfg(target_os = "macos")]
                    if self.menu.is_none()
                        && let Some(tx) = self.menu_tx.take()
                    {
                        // Menu instalujemy, gdy NSApp już działa (po otwarciu pierwszego okna).
                        self.menu = crate::menu_macos::install(tx, wake);
                    }
                } else if let Some(k) = self.os_kind(id) {
                    self.os_geom.insert(k, (position, size));
                }
            }
            Event::Window(window::Event::Moved(p)) => {
                if id == self.main_id {
                    self.main_pos = Some(p);
                    self.track_main();
                } else if let Some(k) = self.os_kind(id) {
                    let g = self.os_geom.entry(k).or_insert((None, Size::ZERO));
                    g.0 = Some(p);
                    self.track_os(k);
                }
            }
            Event::Window(window::Event::Resized(s)) => {
                if id == self.main_id {
                    self.main_size = s;
                    self.track_main();
                } else if let Some(k) = self.os_kind(id) {
                    let g = self.os_geom.entry(k).or_insert((None, Size::ZERO));
                    g.1 = s;
                    self.track_os(k);
                }
            }
            Event::Window(window::Event::CloseRequested) => {
                if id == self.main_id {
                    self.save_if_changed();
                    return iced::exit();
                }
                // Zamknięcie okna innego niż główne tylko je ukrywa.
                if let Some(k) = self.os_kind(id) {
                    return self.handle(Message::Close(k));
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => match key.as_ref() {
                keyboard::Key::Named(Named::Tab) if !captured => {
                    return if modifiers.shift() { operation::focus_previous() } else { operation::focus_next() };
                }
                keyboard::Key::Named(Named::Escape) if captured && self.entry_active => {
                    // Esc w polu New QSO czyści łączność (qso-entry, D9).
                    if let Some(log) = &mut self.core.log {
                        log.entry.clear_contact();
                    }
                }
                keyboard::Key::Named(Named::Escape) if !captured => return self.close_top_dialog(),
                // Skróty z menu na Windows i Linuksie; na macOS obsługuje je menu systemowe (D8).
                keyboard::Key::Character("o") if cfg!(not(target_os = "macos")) && modifiers.command() => {
                    return self.run(Command::ChangeOperator);
                }
                keyboard::Key::Character(",") if cfg!(not(target_os = "macos")) && modifiers.command() => {
                    return self.run(Command::Settings);
                }
                _ => {}
            },
            _ => {}
        }
        Task::none()
    }

    fn track_main(&mut self) {
        if self.settling {
            return;
        }
        if let Some(p) = self.main_pos {
            self.ws.set_main_rect(Rect::from_min_size(pos2(p.x, p.y), vec2(self.main_size.width, self.main_size.height)));
        }
    }

    fn track_os(&mut self, k: WindowKind) {
        if let Some((Some(p), s)) = self.os_geom.get(&k).copied()
            && s.width > 0.0
        {
            self.ws.set_rect(k, Rect::from_min_size(pos2(p.x, p.y), vec2(s.width, s.height)));
        }
    }

    fn clamp_to_monitor(&self, r: Rect) -> Rect {
        match self.monitor {
            Some(m) => clamp_rect(r, Rect::from_min_size(pos2(0.0, 0.0), vec2(m.width, m.height))),
            None => r,
        }
    }

    /// Okna do pokazania: otwarte i, jeśli potrzebują logu, przy otwartym logu.
    fn visible_windows(&self) -> Vec<WindowKind> {
        self.ws.open_windows().filter(|k| !(k.needs_log() && self.core.log.is_none())).collect()
    }

    /// Ramki do pokazania: z drzewa, o ile log jest otwarty.
    fn sync_panes(&mut self) {
        let want = if self.core.log.is_some() { self.ws.dock().panes() } else { Vec::new() };
        let mut have: Vec<WindowKind> = self.panes.iter().flat_map(|s| s.iter().map(|(_, k)| *k)).collect();
        let mut sorted = want.clone();
        sorted.sort();
        have.sort();
        if sorted == have && (self.panes.is_some() || want.is_empty()) {
            return;
        }
        // Lista ramek się zmieniła (otwarcie, zamknięcie, log, tryb): stan budowany od nowa z drzewa.
        self.panes = match (want.is_empty(), self.ws.dock().configuration()) {
            (false, Some(cfg)) => Some(pane_grid::State::with_configuration(cfg)),
            _ => None,
        };
    }

    /// Po każdej wiadomości: odpowiedzi rdzenia, widoki listy, okna, menu, fokus, zapis.
    fn after_update(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        let mut fx = Effects::default();
        self.core.poll(&mut fx);
        if fx.opened {
            self.settings.last_log = self.core.last_log.clone();
            self.scroll = [Scroll::default(); 2];
        }
        if fx.close_edit {
            self.ws.close(WindowKind::EditQso);
        }
        if fx.show_profiles_tab {
            tasks.push(self.show_profiles_tab());
        }
        if let Some(log) = &mut self.core.log {
            log.refresh_views();
            if log.edit.is_none() {
                self.ws.close(WindowKind::EditQso);
            }
            if std::mem::take(&mut log.entry.focus_call) {
                tasks.push(operation::focus(CALL_ID));
            }
            if log.session.operator_pending() && log.operators.is_empty() {
                tasks.push(operation::focus(OPERATOR_ID));
            }
        }

        // Okno główne po przełączeniu trybu: rozmiar i położenie zapisane dla nowego trybu (D4).
        if let Some(saved) = self.ws.take_main_restore() {
            let size = saved.map_or_else(|| self.ws.mode().default_main_size(), |r| r.size());
            self.settling = true;
            tasks.push(after(SETTLE, Message::Settled));
            if let Some(r) = saved {
                let r = self.clamp_to_monitor(r);
                tasks.push(window::move_to(self.main_id, Point::new(r.min.x, r.min.y)));
            }
            tasks.push(window::resize(self.main_id, to_size(size)));
        }

        match self.ws.mode() {
            WindowMode::Single => {
                for id in std::mem::take(&mut self.os_windows).into_values() {
                    tasks.push(window::close(id));
                }
                self.os_geom.clear();
                self.sync_panes();
            }
            WindowMode::Multi => {
                let want: Vec<WindowKind> = self.visible_windows().into_iter().filter(|k| *k != WindowKind::NewQso).collect();
                let gone: Vec<WindowKind> = self.os_windows.keys().filter(|k| !want.contains(k)).copied().collect();
                for k in gone {
                    if let Some(id) = self.os_windows.remove(&k) {
                        tasks.push(window::close(id));
                    }
                    self.os_geom.remove(&k);
                }
                for k in want {
                    if self.os_windows.contains_key(&k) {
                        continue;
                    }
                    let saved = self.ws.restore_rect(k).map(|r| self.clamp_to_monitor(r));
                    let size = saved.map_or_else(|| k.default_size(), |r| r.size());
                    let (id, open) = window::open(window::Settings {
                        size: to_size(size),
                        position: saved
                            .map_or(window::Position::Default, |r| window::Position::Specific(Point::new(r.min.x, r.min.y))),
                        min_size: Some(Size::new(320.0, 120.0)),
                        exit_on_close_request: false,
                        ..window::Settings::default()
                    });
                    self.os_windows.insert(k, id);
                    tasks.push(open.discard());
                }
            }
        }

        #[cfg(target_os = "macos")]
        if let Some(menu) = &mut self.menu {
            let open = WindowKind::MENU.iter().map(|k| self.ws.is_open(*k)).collect();
            menu.update(self.core.log.is_some(), self.ws.mode(), open);
        }

        // Zapis ustawień z opóźnieniem (D5).
        if !self.save_pending && self.saved.as_ref() != Some(&self.snapshot()) {
            self.save_pending = true;
            tasks.push(after(SAVE_DELAY, Message::SaveNow));
        }
        Task::batch(tasks)
    }

    /// Ustawienia razem z bieżącym układem okien.
    fn snapshot(&self) -> Settings {
        let mut s = self.settings.clone();
        self.ws.save_into(&mut s);
        s
    }

    fn save_if_changed(&mut self) {
        let s = self.snapshot();
        if self.saved.as_ref() != Some(&s) {
            if let Err(e) = crate::store::save(&s) {
                self.core.error(tr!("settings-save-failed", error = e.to_string()));
            }
            self.saved = Some(s);
        }
    }

    pub fn station_name_error(&self) -> Option<String> {
        validate_station_name(&self.station_name_edit)
            .is_err()
            .then(|| tr!("settings-station-name-too-long", max = STATION_NAME_MAX))
    }
}

pub fn unix_now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}
