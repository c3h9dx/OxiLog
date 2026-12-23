//! Natywny pasek menu macOS (muda): przeniesione z `crates/app/src/menu_macos.rs`;
//! zamiast kontekstu egui menu budzi pętlę iced funkcją `wake`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, mpsc};

use muda::accelerator::{Accelerator, Code, Modifiers};
use muda::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu};

use crate::services::MenuCommand;
use crate::state::Command;
use crate::settings::{ThemePref, WindowKind, WindowMode};

/// Pozycja menu z tekstem z tłumaczeń.
enum Item {
    Plain(MenuItem),
    Check(CheckMenuItem),
    Predefined(PredefinedMenuItem),
    Sub(Submenu),
}

impl Item {
    fn set_text(&self, text: &str) {
        match self {
            Item::Plain(i) => i.set_text(text),
            Item::Check(i) => i.set_text(text),
            Item::Predefined(i) => i.set_text(text),
            Item::Sub(i) => i.set_text(text),
        }
    }
}

/// Stan menu odzwierciedlany w zaznaczeniach i dostępności pozycji.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuState {
    pub has_log: bool,
    /// Log jest udostępniony w sieci (add-log-sync-network).
    pub sharing: bool,
    pub mode: WindowMode,
    pub open: Vec<bool>,
    /// Okno Dziennik otwarte (add-app-log).
    pub app_log: bool,
    pub theme: ThemePref,
    /// Polecenia podmenu Log → Serwisy (add-online-services D8).
    pub services: Vec<MenuCommand>,
}

/// Menu programu. Musi żyć tak długo jak aplikacja.
pub struct NativeMenu {
    _menu: Menu,
    /// Pozycje z kluczem tłumaczenia (teksty zmieniane po zmianie języka, D5).
    labels: Vec<(Item, &'static str)>,
    /// Pozycje zależne od otwartego logu.
    needs_log: Vec<(MenuItem, Command)>,
    windows: Vec<(CheckMenuItem, WindowKind)>,
    separate: CheckMenuItem,
    /// Okno Dziennik, dostępne także bez logu (add-app-log).
    app_log: CheckMenuItem,
    /// Synchronizacja → Udostępnij log, dostępne przy otwartym logu (add-log-sync-network).
    share: CheckMenuItem,
    /// Okno Dyplomy w menu Dyplomy, dostępne przy otwartym logu (add-awards).
    awards: MenuItem,
    /// Pozycje podmenu Wygląd (add-theme-switch).
    themes: Vec<(CheckMenuItem, ThemePref)>,
    /// Podmenu Log → Serwisy, przebudowywane, gdy zmieni się lista poleceń.
    services: Submenu,
    service_items: Vec<MenuItem>,
    service_commands: Arc<Mutex<HashMap<MenuId, Command>>>,
    last: Option<MenuState>,
}

impl NativeMenu {
    /// Wymusza ponowne ustawienie zaznaczeń: muda przełącza je sam po kliknięciu.
    pub fn invalidate(&mut self) {
        self.last = None;
    }

    pub fn relabel(&self) {
        for (item, key) in &self.labels {
            item.set_text(&tr!(key));
        }
    }

    /// Ustawia zaznaczenia i dostępność pozycji według stanu programu.
    fn sync(&mut self, state: MenuState) {
        if self.last.as_ref() == Some(&state) {
            return;
        }
        for (item, cmd) in &self.needs_log {
            item.set_enabled(state.has_log || !cmd.needs_log());
        }
        for ((item, kind), open) in self.windows.iter().zip(&state.open) {
            let main = *kind == WindowKind::NewQso && state.mode == WindowMode::Multi;
            item.set_checked(*open || main);
            item.set_enabled(state.has_log && !main);
        }
        self.separate.set_checked(state.mode == WindowMode::Multi);
        self.app_log.set_checked(state.app_log);
        self.awards.set_enabled(state.has_log);
        self.share.set_checked(state.sharing);
        self.share.set_enabled(state.has_log);
        for (item, theme) in &self.themes {
            item.set_checked(*theme == state.theme);
        }
        if self.last.as_ref().is_none_or(|last| last.services != state.services) {
            self.rebuild_services(&state.services);
        }
        self.last = Some(state);
    }
}

impl NativeMenu {
    /// Stan programu do odzwierciedlenia w menu.
    pub fn update(&mut self, state: MenuState) {
        self.sync(state);
    }

    /// Pozycje podmenu Serwisy od nowa; bez włączonych serwisów jedna niedostępna pozycja.
    fn rebuild_services(&mut self, commands: &[MenuCommand]) {
        for item in self.service_items.drain(..) {
            let _ = self.services.remove(&item);
        }
        let mut map = self.service_commands.lock().unwrap_or_else(|e| e.into_inner());
        map.clear();
        if commands.is_empty() {
            let item = MenuItem::new(tr!("menu-services-none"), false, None);
            let _ = self.services.append(&item);
            self.service_items.push(item);
        }
        for c in commands {
            let item = MenuItem::new(&c.label, c.enabled, None);
            map.insert(item.id().clone(), c.command);
            let _ = self.services.append(&item);
            self.service_items.push(item);
        }
    }
}

/// Kolejność menu systemowego (reorganize-help-contest-menus): klucze tytułów, „OxiLog” to
/// menu aplikacji.
pub const ORDER: [&str; 8] = ["OxiLog", "menu-log", "menu-sync", "menu-operator", "menu-contest", "menu-awards", "menu-window", "menu-help"];

fn accel(code: Code) -> Option<Accelerator> {
    Some(Accelerator::new(Modifiers::META, code))
}

/// Instaluje menu aplikacji. Polecenia trafiają kanałem do UI, które jest wybudzane.
pub fn install(tx: mpsc::Sender<Command>, wake: impl Fn() + Send + Sync + 'static) -> Option<NativeMenu> {
    let mut labels: Vec<(Item, &'static str)> = Vec::new();
    let mut commands: HashMap<MenuId, Command> = HashMap::new();
    let mut plain = |key: &'static str, cmd: Command, accel: Option<Accelerator>| {
        let item = MenuItem::new(tr!(key), true, accel);
        commands.insert(item.id().clone(), cmd);
        labels.push((Item::Plain(item.clone()), key));
        item
    };

    let cabrillo = plain("cab-export", Command::ExportCabrillo, None);
    let settings = plain("menu-settings-mac", Command::Settings, accel(Code::Comma));
    let log_items: Vec<(MenuItem, Command)> =
        Command::LOG_MENU.iter().map(|(cmd, key)| (plain(key, *cmd, None), *cmd)).collect();
    let network_logs = plain("menu-network-logs", Command::NetworkLogs, None);
    let entry_layout = plain("menu-entry-layout", Command::ToggleWorkMode, accel(Code::KeyL));
    let change_operator = plain("menu-change-operator", Command::ChangeOperator, accel(Code::KeyO));

    let predefined = |item: PredefinedMenuItem, key: &'static str, labels: &mut Vec<(Item, &'static str)>| {
        labels.push((Item::Predefined(item.clone()), key));
        item
    };
    let quit = plain("menu-quit", Command::Quit, accel(Code::KeyQ));
    let about = plain("menu-about", Command::ToggleWindow(WindowKind::About), None);
    let help_document = plain(WindowKind::Help.title_key(), Command::ShowWindow(WindowKind::Help), None);
    let changelog = plain(WindowKind::Changelog.title_key(), Command::ShowWindow(WindowKind::Changelog), None);
    let hide = predefined(PredefinedMenuItem::hide(Some(tr!("menu-hide").as_str())), "menu-hide", &mut labels);
    let hide_others = predefined(
        PredefinedMenuItem::hide_others(Some(tr!("menu-hide-others").as_str())),
        "menu-hide-others",
        &mut labels,
    );
    let show_all =
        predefined(PredefinedMenuItem::show_all(Some(tr!("menu-show-all").as_str())), "menu-show-all", &mut labels);

    let mut windows = Vec::new();
    for kind in WindowKind::MENU {
        let item = CheckMenuItem::new(tr!(kind.title_key()), true, false, None);
        commands.insert(item.id().clone(), Command::ToggleWindow(kind));
        labels.push((Item::Check(item.clone()), kind.title_key()));
        windows.push((item, kind));
    }
    let app_log = CheckMenuItem::new(tr!(WindowKind::AppLog.title_key()), true, false, None);
    commands.insert(app_log.id().clone(), Command::ToggleWindow(WindowKind::AppLog));
    labels.push((Item::Check(app_log.clone()), WindowKind::AppLog.title_key()));
    let share = CheckMenuItem::new(tr!("menu-share-log"), false, false, None);
    commands.insert(share.id().clone(), Command::ShareLog);
    labels.push((Item::Check(share.clone()), "menu-share-log"));
    let awards = MenuItem::new(tr!(WindowKind::Awards.title_key()), false, None);
    commands.insert(awards.id().clone(), Command::ShowWindow(WindowKind::Awards));
    labels.push((Item::Plain(awards.clone()), WindowKind::Awards.title_key()));
    let sota = MenuItem::new(tr!("menu-export-sota"), false, None);
    commands.insert(sota.id().clone(), Command::ExportSota);
    labels.push((Item::Plain(sota.clone()), "menu-export-sota"));
    let separate = CheckMenuItem::new(tr!("menu-separate-windows"), true, false, None);
    labels.push((Item::Check(separate.clone()), "menu-separate-windows"));
    let separate_id = separate.id().clone();
    let mut themes = Vec::new();
    for theme in ThemePref::ALL {
        let item = CheckMenuItem::new(tr!(theme.menu_key()), true, false, None);
        commands.insert(item.id().clone(), Command::SetTheme(theme));
        labels.push((Item::Check(item.clone()), theme.menu_key()));
        themes.push((item, theme));
    }
    let theme_refs: Vec<&dyn muda::IsMenuItem> = themes.iter().map(|(i, _)| i as &dyn muda::IsMenuItem).collect();
    let appearance = Submenu::with_items(tr!("menu-theme"), true, &theme_refs).ok()?;
    labels.push((Item::Sub(appearance.clone()), "menu-theme"));

    let app = Submenu::with_items(
        "OxiLog",
        true,
        &[
            &about,
            &PredefinedMenuItem::separator(),
            &settings,
            &PredefinedMenuItem::separator(),
            &hide,
            &hide_others,
            &show_all,
            &PredefinedMenuItem::separator(),
            &quit,
        ],
    )
    .ok()?;
    let services = Submenu::new(tr!("menu-services"), true);
    labels.push((Item::Sub(services.clone()), "menu-services"));
    let mut log_refs: Vec<&dyn muda::IsMenuItem> = log_items.iter().map(|(i, _)| i as &dyn muda::IsMenuItem).collect();
    // Log → Serwisy przed „Zamknij log” (add-online-services D8).
    let close = log_refs.len() - 1;
    log_refs.insert(close, &services);
    let log = Submenu::with_items(tr!("menu-log"), true, &log_refs).ok()?;
    // Contest: przełącznik trybu (Cmd+L) i eksport Cabrillo (reorganize-help-contest-menus).
    let contest = Submenu::with_items(tr!("menu-contest"), true, &[&entry_layout, &PredefinedMenuItem::separator(), &cabrillo]).ok()?;
    labels.push((Item::Sub(contest.clone()), "menu-contest"));
    let sync = Submenu::with_items(tr!("menu-sync"), true, &[&share, &network_logs]).ok()?;
    labels.push((Item::Sub(sync.clone()), "menu-sync"));
    let operator = Submenu::with_items(tr!("menu-operator"), true, &[&change_operator]).ok()?;
    let awards_menu = Submenu::with_items(tr!("menu-awards"), true, &[&awards, &sota]).ok()?;
    let mut window_refs: Vec<&dyn muda::IsMenuItem> =
        windows.iter().map(|(i, _)| i as &dyn muda::IsMenuItem).collect();
    let sep = PredefinedMenuItem::separator();
    window_refs.push(&sep);
    window_refs.push(&separate);
    window_refs.push(&appearance);
    let window = Submenu::with_items(tr!("menu-window"), true, &window_refs).ok()?;
    // Pomoc: dokumenty i Dziennik ze znacznikiem, dostępne bez logu; „O programie” zostaje w menu OxiLog.
    let help = Submenu::with_items(tr!("menu-help"), true, &[&help_document, &changelog, &app_log]).ok()?;
    labels.push((Item::Sub(help.clone()), "menu-help"));
    labels.push((Item::Sub(log.clone()), "menu-log"));
    labels.push((Item::Sub(operator.clone()), "menu-operator"));
    labels.push((Item::Sub(awards_menu.clone()), "menu-awards"));
    labels.push((Item::Sub(window.clone()), "menu-window"));

    let menu = Menu::new();
    for key in ORDER {
        let sub = match key {
            "OxiLog" => &app,
            "menu-log" => &log,
            "menu-sync" => &sync,
            "menu-operator" => &operator,
            "menu-contest" => &contest,
            "menu-awards" => &awards_menu,
            "menu-window" => &window,
            "menu-help" => &help,
            _ => unreachable!("menu spoza ORDER"),
        };
        menu.append(sub).ok()?;
    }
    menu.init_for_nsapp();
    window.set_as_windows_menu_for_nsapp();
    help.set_as_help_menu_for_nsapp();

    let service_commands: Arc<Mutex<HashMap<MenuId, Command>>> = Arc::default();
    let shared = service_commands.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        let cmd = if event.id == separate_id {
            Some(Command::ToggleMode)
        } else {
            commands.get(&event.id).copied().or_else(|| shared.lock().ok().and_then(|m| m.get(&event.id).copied()))
        };
        if let Some(cmd) = cmd
            && tx.send(cmd).is_ok()
        {
            wake();
        }
    })));

    let mut needs_log = log_items;
    needs_log.push((cabrillo, Command::ExportCabrillo));
    needs_log.push((sota, Command::ExportSota));
    needs_log.push((network_logs, Command::NetworkLogs));
    needs_log.push((change_operator, Command::ChangeOperator));
    needs_log.push((entry_layout, Command::ToggleWorkMode));
    Some(NativeMenu {
        _menu: menu,
        labels,
        needs_log,
        windows,
        separate,
        app_log,
        share,
        awards,
        themes,
        services,
        service_items: Vec::new(),
        service_commands,
        last: None,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn kolejnosc_menu_systemowego() {
        assert_eq!(super::ORDER, ["OxiLog", "menu-log", "menu-sync", "menu-operator", "menu-contest", "menu-awards", "menu-window", "menu-help"]);
        let pl = crate::i18n::Localizer::new(crate::i18n::Lang::Pl);
        let names: Vec<String> = super::ORDER[1..].iter().map(|k| pl.format(k, None)).collect();
        assert_eq!(names, ["Log", "Synchronizacja", "Operator", "Contest", "Dyplomy", "Okno", "Pomoc"]);
    }
}
