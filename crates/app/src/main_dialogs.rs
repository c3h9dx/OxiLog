//! Okna dialogowe okna głównego (add-dialog-window). W trybie jednookienkowym są warstwami nad
//! ramkami, a w wielookienkowym pokazuje je jedno wspólne okno systemowe.

use super::*;

/// Okna dialogowe w kolejności od spodu; Operator jest przed wszystkimi (D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MainDialog {
    Spot,
    LogInfo,
    Report,
    AdifImport,
    AdifExport,
    SotaExport,
    Cabrillo,
    Problems,
    SyncLogs,
    SyncShare,
    Postgres,
    ContestPicker,
    Operator,
}

/// Treść osobnego okna dialogowego: zakres dla przechodzenia klawiszem Tab.
pub const DIALOG_ID: &str = "main-dialog";
/// Miejsce na pasek tytułu okna.
const TITLE_BAR: f32 = 32.0;
/// Miejsce na ekranie poza treścią okna: pasek tytułu, pasek menu systemu i margines.
const SCREEN_MARGIN: f32 = 100.0;
/// Wysokość ekranu, gdy system jej nie podał.
const SCREEN_HEIGHT: f32 = 800.0;
const PROBLEMS_MIN: Size = Size::new(420.0, 200.0);

impl MainDialog {
    pub const ALL: [Self; 13] = [
        Self::Spot,
        Self::LogInfo,
        Self::Report,
        Self::AdifImport,
        Self::AdifExport,
        Self::SotaExport,
        Self::Cabrillo,
        Self::Problems,
        Self::SyncLogs,
        Self::SyncShare,
        Self::Postgres,
        Self::ContestPicker,
        Self::Operator,
    ];

    pub fn width(self) -> f32 {
        match self {
            Self::Spot | Self::LogInfo | Self::Report | Self::SyncShare => 460.0,
            Self::AdifExport | Self::SotaExport => 420.0,
            Self::AdifImport | Self::Postgres => 480.0,
            Self::Cabrillo => 610.0,
            Self::Problems => 760.0,
            Self::SyncLogs | Self::ContestPicker => 560.0,
            Self::Operator => 340.0,
        }
    }

    /// Wysokość przed pierwszym pomiarem; dobra ogranicza widoczny skok przy otwarciu (D3).
    fn first_height(self) -> f32 {
        match self {
            Self::Spot => 210.0,
            Self::LogInfo => 150.0,
            Self::Report | Self::Operator => 180.0,
            Self::AdifImport => 90.0,
            Self::AdifExport => 120.0,
            Self::SotaExport | Self::SyncLogs => 160.0,
            Self::Cabrillo => 524.0,
            Self::Problems => 560.0,
            Self::SyncShare => 280.0,
            Self::Postgres => 380.0,
            Self::ContestPicker => 300.0,
        }
    }
}

/// Osobne okno systemowe z najwyższym oknem dialogowym (D1). Poza układami okien i ustawieniami.
pub(crate) struct DialogWindow {
    pub id: window::Id,
    /// Co okno pokazuje; po zmianie dostaje nowy rozmiar.
    pub shown: MainDialog,
    /// System zgłosił otwarcie okna, więc można ustawić w nim kursor.
    pub opened: bool,
    pub pos: Option<Point>,
    pub size: Size,
}

/// Wybór pliku nad oknem `parent`. Bez podanego okna `rfd` przyczepia na macOS arkusz do okna
/// głównego w systemie. Aktywne okno nie może zniknąć przed wyborem pliku, bo `rfd` pokazuje je
/// potem ponownie (D8).
pub(crate) fn file_over(parent: window::Id, dialog: rfd::AsyncFileDialog, save: bool) -> Task<Option<PathBuf>> {
    use std::{future::Future, pin::Pin};
    type Picked = Pin<Box<dyn Future<Output = Option<rfd::FileHandle>> + Send>>;
    window::run(parent, move |w| -> Picked {
        let dialog = dialog.set_parent(&w);
        if save { Box::pin(dialog.save_file()) } else { Box::pin(dialog.pick_file()) }
    })
    .then(|picked| Task::perform(async move { picked.await.map(|h| h.path().to_owned()) }, |path| path))
}

impl App {
    pub(crate) fn main_dialog_open(&self, kind: MainDialog) -> bool {
        let log = self.core.log.as_ref();
        let open = |f: fn(&crate::state::OpenLog) -> bool| log.is_some_and(f);
        match kind {
            MainDialog::Spot => open(|l| l.spot.is_some()),
            MainDialog::LogInfo => open(|l| l.show_info),
            MainDialog::Report => open(|l| l.report.is_some()),
            MainDialog::AdifImport => open(|l| l.adif_import.is_some()),
            MainDialog::AdifExport => open(|l| l.adif_export.is_some()),
            MainDialog::SotaExport => open(|l| l.sota_export.is_some()),
            MainDialog::Cabrillo => open(|l| l.cabrillo.is_some()),
            MainDialog::Problems => open(|l| l.problems_view.is_some()),
            MainDialog::SyncLogs => self.sync.logs.is_some(),
            MainDialog::SyncShare => self.sync.share_window && self.sync.share.is_some(),
            MainDialog::Postgres => self.pg_window.is_some(),
            MainDialog::ContestPicker => self.contest_picker.is_some(),
            MainDialog::Operator => self.operator_dialog_open(),
        }
    }

    pub(crate) fn top_main_dialog(&self) -> Option<MainDialog> {
        MainDialog::ALL.into_iter().rev().find(|kind| self.main_dialog_open(*kind))
    }

    /// Czy okno dialogowe jest teraz w osobnym oknie, a New QSO jest zablokowane (D5).
    pub(crate) fn main_blocked(&self) -> bool {
        self.ws.mode() == WindowMode::Multi && self.top_main_dialog().is_some()
    }

    /// Okno systemowe, w którym są rysowane okna dialogowe.
    pub(crate) fn dialog_host(&self) -> window::Id {
        self.dialog_window.as_ref().map_or(self.main_id, |w| w.id)
    }

    /// Wysokość, w której okno dialogowe ma się zmieścić.
    pub(crate) fn dialog_room(&self) -> f32 {
        match self.ws.mode() {
            WindowMode::Single => self.main_size.height,
            WindowMode::Multi => self.monitor.map_or(SCREEN_HEIGHT, |m| m.height - SCREEN_MARGIN),
        }
    }

    /// Komunikat zamykający okno dialogowe; `None`, gdy nie da się go teraz zamknąć.
    pub(crate) fn dialog_close(&self, kind: MainDialog) -> Option<Message> {
        let log = self.core.log.as_ref();
        let (busy, close) = match kind {
            MainDialog::Spot => (false, Message::SpotClose),
            MainDialog::LogInfo => (false, Message::LogInfoClose),
            MainDialog::Report => (false, Message::ReportClose),
            MainDialog::AdifImport => (log.and_then(|l| l.adif_import.as_ref()).is_some_and(|i| i.busy()), Message::AdifImportClose),
            MainDialog::AdifExport => (log.and_then(|l| l.adif_export.as_ref()).is_some_and(|e| e.running.is_some()), Message::AdifExportClose),
            MainDialog::SotaExport => (log.and_then(|l| l.sota_export.as_ref()).is_some_and(|d| d.running), Message::SotaExportClose),
            MainDialog::Cabrillo => (log.and_then(|l| l.cabrillo.as_ref()).is_some_and(|d| d.busy), Message::Cabrillo(crate::cabrillo_app::Action::Close)),
            MainDialog::Problems => (false, Message::Problems(crate::problems::Action::Close)),
            MainDialog::SyncLogs => (self.sync.logs.as_ref().is_some_and(|w| w.locked()), Message::Sync(sync_app::Action::Back)),
            MainDialog::SyncShare => (false, Message::Sync(sync_app::Action::ShareWindow(false))),
            MainDialog::Postgres => (self.pg_window.as_ref().is_some_and(|w| w.busy), Message::Postgres(pg_app::Action::Close)),
            MainDialog::ContestPicker => (self.contest_picker.as_ref().is_some_and(|p| p.busy), Message::ContestCancel),
            MainDialog::Operator => return None,
        };
        (!busy).then_some(close)
    }

    pub(super) fn close_main_dialog(&mut self, kind: MainDialog) -> Task<Message> {
        match self.dialog_close(kind) {
            Some(close) => self.handle(close),
            None => Task::none(),
        }
    }

    /// Fokus po otwarciu okna dialogowego (raise-main-dialogs D1–D3): w trybie wielookienkowym
    /// jego okno na wierzch, a przy oknie Operator kursor w polu.
    pub(super) fn main_dialog_focus(&mut self) -> Task<Message> {
        let open = MainDialog::ALL.map(|kind| self.main_dialog_open(kind));
        let seen = std::mem::replace(&mut self.dialogs_seen, open);
        // Raport jest osobno w `report_shown`, bo nowy może zastąpić poprzedni.
        let opened = MainDialog::ALL.iter().enumerate().any(|(i, kind)| *kind != MainDialog::Report && open[i] && !seen[i]);
        let mut raise = std::mem::take(&mut self.raise_dialog) || opened;
        let multi = self.ws.mode() == WindowMode::Multi;
        // Pole istnieje dopiero w otwartym oknie.
        let window = self.dialog_window.as_ref();
        let field = |kind| !multi || window.is_some_and(|w| w.opened && w.shown == kind);
        let mut focus = Task::none();
        if let Some(log) = &mut self.core.log {
            // Raport przychodzi po czasie i nie odbiera klawiatury innemu programowi.
            self.raise_on_return |= std::mem::take(&mut log.report_shown);
            if log.session.operator_pending() {
                if field(MainDialog::Operator) && std::mem::take(&mut log.focus_operator) {
                    focus = operation::focus(OPERATOR_ID);
                }
            } else if let Some(d) = &mut log.spot
                && field(MainDialog::Spot)
                && std::mem::take(&mut d.focus)
            {
                focus = operation::focus(spot_app::SPOT_COMMENT_ID);
            }
        }
        if self.focused.is_some() {
            raise |= std::mem::take(&mut self.raise_on_return);
        }
        if !open.contains(&true) || !multi {
            self.raise_on_return = false;
            return focus;
        }
        if !raise {
            return focus;
        }
        self.raise_on_return = false;
        // Nowe okno samo wychodzi na wierzch.
        match &self.dialog_window {
            Some(w) => window::gain_focus(w.id).chain(focus),
            None => focus,
        }
    }

    /// Otwiera, zamyka i dopasowuje osobne okno do najwyższego okna dialogowego (D1).
    pub(super) fn sync_dialog_window(&mut self) -> Task<Message> {
        let top = self.top_main_dialog().filter(|_| self.ws.mode() == WindowMode::Multi);
        let Some(kind) = top else {
            let Some(w) = self.dialog_window.take() else { return Task::none() };
            let close = window::close(w.id);
            if self.focused != Some(w.id) {
                return close;
            }
            // Dalej do New QSO, bo tam użytkownik pracował przed oknem dialogowym (D6).
            self.focused = None;
            let call = if w.shown == MainDialog::Operator { operation::focus(CALL_ID) } else { Task::none() };
            let main = window::minimize(self.main_id, false).chain(window::gain_focus(self.main_id));
            return Task::batch([close, main.chain(call)]);
        };
        let size = self.dialog_size(kind);
        if let Some(w) = &mut self.dialog_window {
            if w.shown == kind {
                return Task::none();
            }
            w.shown = kind;
            let resizable = window::set_resizable(w.id, kind == MainDialog::Problems);
            let min = window::set_min_size(w.id, (kind == MainDialog::Problems).then_some(PROBLEMS_MIN));
            return Task::batch([min, resizable, self.resize_dialog(size)]);
        }
        // Raport czeka na powrót do programu, bo nowe okno odebrałoby klawiaturę (D6), a w czasie
        // zmiany trybu okno główne nie jest jeszcze na swoim miejscu.
        if self.raise_on_return || self.settling {
            return Task::none();
        }
        let pos = self.dialog_position(size);
        let (id, open) = window::open(window::Settings {
            size,
            position: pos.map_or(window::Position::Default, window::Position::Specific),
            min_size: (kind == MainDialog::Problems).then_some(PROBLEMS_MIN),
            resizable: kind == MainDialog::Problems,
            minimizable: false,
            exit_on_close_request: false,
            icon: crate::icon::window_icon(),
            ..window::Settings::default()
        });
        self.dialog_window = Some(DialogWindow { id, shown: kind, opened: false, pos, size });
        open.discard()
    }

    /// Rozmiar okna: ostatnio zmierzona wysokość treści, nie więcej niż mieści ekran (D3).
    pub(super) fn dialog_size(&self, kind: MainDialog) -> Size {
        let height = self.dialog_heights.get(&kind).copied().unwrap_or_else(|| kind.first_height());
        // Lista rozwijana mieści się tylko wewnątrz okna, więc okno z listą zawodów nie może być
        // tak niskie, jak sam przycisk listy.
        let choice = kind == MainDialog::ContestPicker && !self.contest_catalog.definitions.is_empty();
        let list = if choice { 300.0 } else { 0.0 };
        Size::new(kind.width(), height.max(list).min(self.dialog_room()).max(1.0).ceil())
    }

    /// Nad New QSO, przy jego górnej krawędzi (D4).
    pub(super) fn dialog_position(&self, size: Size) -> Option<Point> {
        let main = self.main_pos?;
        let at = Point::new(main.x + (self.main_size.width - size.width) / 2.0, main.y);
        Some(self.keep_on_screen(at, size, main))
    }

    /// Dosuwa okno do znanego ekranu, o ile leży na nim `reference`: położenia innych ekranów
    /// program nie zna i przeniósłby okno z drugiego monitora na pierwszy.
    fn keep_on_screen(&self, at: Point, size: Size, reference: Point) -> Point {
        let known = self.monitor.is_some_and(|m| (0.0..m.width).contains(&reference.x) && (0.0..m.height).contains(&reference.y));
        if !known {
            return at;
        }
        let r = self.clamp_to_monitor(Rect::from_min_size(pos2(at.x, at.y), vec2(size.width, size.height + TITLE_BAR)));
        Point::new(r.min.x, r.min.y)
    }

    pub(super) fn resize_dialog(&mut self, size: Size) -> Task<Message> {
        let Some((id, pos)) = self.dialog_window.as_ref().map(|w| (w.id, w.pos)) else { return Task::none() };
        let resize = window::resize(id, size);
        match pos.map(|p| (p, self.keep_on_screen(p, size, p))) {
            Some((old, new)) if old != new => Task::batch([resize, window::move_to(id, new)]),
            _ => resize,
        }
    }

    /// Zmierzona treść okna dialogowego. Pomiar przy innej szerokości, np. tuż po zmianie okna
    /// dialogowego, jest pomijany, bo tekst łamie się wtedy inaczej.
    pub(super) fn dialog_measured(&mut self, kind: MainDialog, size: Size) -> Task<Message> {
        if (size.width - kind.width()).abs() > 1.0 || self.dialog_heights.insert(kind, size.height) == Some(size.height) && self.dialog_fits(kind) {
            return Task::none();
        }
        if self.dialog_window.as_ref().is_none_or(|w| w.shown != kind) {
            return Task::none();
        }
        let size = self.dialog_size(kind);
        self.resize_dialog(size)
    }

    fn dialog_fits(&self, kind: MainDialog) -> bool {
        self.dialog_window.as_ref().is_some_and(|w| w.size == self.dialog_size(kind))
    }

    /// Zdarzenia okna dialogowego poza klawiszami.
    pub(super) fn dialog_window_event(&mut self, e: &window::Event) -> Task<Message> {
        let Some(w) = &mut self.dialog_window else { return Task::none() };
        match e {
            window::Event::Opened { position, size } => {
                w.opened = true;
                w.pos = position.or(w.pos);
                w.size = *size;
            }
            window::Event::Moved(p) => w.pos = Some(*p),
            window::Event::Resized(s) => w.size = *s,
            // Jak „×” w treści (D7).
            window::Event::CloseRequested => {
                if let Some(kind) = self.top_main_dialog() {
                    return self.close_main_dialog(kind);
                }
            }
            _ => {}
        }
        Task::none()
    }

    /// Klawisze w osobnym oknie dialogowym (D6).
    pub(super) fn dialog_key(&mut self, key: &keyboard::Key, modifiers: keyboard::Modifiers, captured: bool) -> Task<Message> {
        if let Some(cmd) = menu_shortcut(key, modifiers) {
            return self.run(cmd);
        }
        let Some(kind) = self.top_main_dialog() else { return Task::none() };
        if kind == MainDialog::Operator
            && let Some(task) = self.operator_key(key, modifiers, captured)
        {
            return task;
        }
        match key.as_ref() {
            // Pole tekstowe tych okien przechwytuje Esc, ale nic z nim nie robi poza utratą fokusu.
            keyboard::Key::Named(Named::Escape) if !captured || matches!(kind, MainDialog::Problems | MainDialog::Cabrillo | MainDialog::Spot) => self.close_main_dialog(kind),
            // Enter bez kursora w polu; z pola wysyła samo pole.
            keyboard::Key::Named(Named::Enter) if !captured && kind == MainDialog::Spot => self.handle(Message::SpotSend),
            // Zwykłe przejście obejmuje pola wszystkich okien, także zablokowanego New QSO.
            keyboard::Key::Named(Named::Tab) if !captured => {
                use iced::advanced::widget::{operate, operation::{focusable, scope}};
                if modifiers.shift() {
                    operate(scope(DIALOG_ID.into(), focusable::focus_previous()))
                } else {
                    operate(scope(DIALOG_ID.into(), focusable::focus_next()))
                }
            }
            _ => Task::none(),
        }
    }

    /// Klawisze okna Operator; `None`, gdy klawisz do nich nie należy.
    pub(super) fn operator_key(&mut self, key: &keyboard::Key, modifiers: keyboard::Modifiers, captured: bool) -> Option<Task<Message>> {
        match key.as_ref() {
            keyboard::Key::Named(named @ (Named::ArrowUp | Named::ArrowDown)) if modifiers.command() => {
                let index = self.core.log.as_mut().and_then(|log| log.move_operator_highlight(named == Named::ArrowDown));
                Some(index.map_or_else(Task::none, crate::ui::reveal_operator))
            }
            keyboard::Key::Named(Named::Enter) => Some(if captured { Task::none() } else { self.handle(Message::OpConfirm) }),
            // Esc, także z fokusem w polu nowego znaku: bez multi-op jawny wybór „brak operatora”,
            // przy multi-op okno zostaje otwarte. Nie dociera do obsługi Esc pod dialogiem
            // (czyszczenie New QSO, CW, inne dialogi).
            keyboard::Key::Named(Named::Escape) => {
                let allows = self.core.log.as_ref().is_some_and(|log| log.session.allows_no_operator());
                Some(if allows { self.handle(Message::OpChoose(None)) } else { Task::none() })
            }
            _ => None,
        }
    }
}

/// Skróty z menu na Windows i Linuksie; na macOS obsługuje je menu systemowe (D8).
pub(super) fn menu_shortcut(key: &keyboard::Key, modifiers: keyboard::Modifiers) -> Option<Command> {
    if cfg!(target_os = "macos") || !modifiers.command() {
        return None;
    }
    match key.as_ref() {
        keyboard::Key::Character("l") => Some(Command::ToggleWorkMode),
        keyboard::Key::Character("o") => Some(Command::ChangeOperator),
        keyboard::Key::Character("p") => Some(Command::SendSpot),
        keyboard::Key::Character(",") => Some(Command::Settings),
        _ => None,
    }
}
