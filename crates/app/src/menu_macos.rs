//! Natywny pasek menu macOS (muda): przeniesione z `crates/app/src/menu_macos.rs`;
//! zamiast kontekstu egui menu budzi pętlę iced funkcją `wake`.

use std::collections::HashMap;
use std::sync::{Arc, mpsc};

use muda::accelerator::{Accelerator, Code, Modifiers};
use muda::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu};

use crate::services::{MenuCommand, ServiceId};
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
    /// Log nie pracuje offline (add-postgres-sync D8).
    pub online: bool,
    /// Log jest udostępniony w sieci (add-log-sync-network).
    pub sharing: bool,
    pub mode: WindowMode,
    pub open: Vec<bool>,
    /// Okno Dziennik otwarte (add-app-log).
    pub app_log: bool,
    pub theme: ThemePref,
    /// „Łącz się z internetem”: bez niego nie ma sprawdzania aktualizacji (add-self-update).
    pub internet: bool,
    /// Polecenia serwisów w menu QSL i Synchronizacja, zawsze w kolejności `ServiceId::MENU`.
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
    /// Pomoc → Sprawdź aktualizacje… (add-self-update).
    check_updates: MenuItem,
    /// Pozycje podmenu Wygląd (add-theme-switch).
    themes: Vec<(CheckMenuItem, ThemePref)>,
    /// Pozycje serwisów w kolejności `MenuState::services` (move-lotw-eqsl-to-qsl-menu D4).
    services: Vec<MenuItem>,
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
            item.set_enabled(cmd.available(state.has_log, state.online, state.sharing));
        }
        for ((item, kind), open) in self.windows.iter().zip(&state.open) {
            let main = *kind == WindowKind::NewQso && state.mode == WindowMode::Multi;
            item.set_checked(*open || main);
            item.set_enabled(state.has_log && !main);
        }
        self.separate.set_checked(state.mode == WindowMode::Multi);
        self.app_log.set_checked(state.app_log);
        self.awards.set_enabled(state.has_log);
        self.check_updates.set_enabled(state.internet);
        self.share.set_checked(state.sharing);
        self.share.set_enabled(Command::ShareLog.available(state.has_log, state.online, state.sharing));
        for (item, theme) in &self.themes {
            item.set_checked(*theme == state.theme);
        }
        for (item, c) in self.services.iter().zip(&state.services) {
            item.set_text(&c.label);
            item.set_enabled(c.enabled);
        }
        self.last = Some(state);
    }
}

impl NativeMenu {
    /// Stan programu do odzwierciedlenia w menu.
    pub fn update(&mut self, state: MenuState) {
        self.sync(state);
    }
}

/// Kolejność menu systemowego (reorganize-help-contest-menus): klucze tytułów, „OxiLog” to
/// menu aplikacji.
pub const ORDER: [&str; 9] = ["OxiLog", "menu-log", "menu-sync", "menu-operator", "menu-contest", "menu-awards", "menu-qsl", "menu-window", "menu-help"];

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
        Command::LOG_MENU.iter().map(|(cmd, key)| (plain(key, *cmd, if *cmd == Command::SendSpot { accel(Code::KeyP) } else { None }), *cmd)).collect();
    let print_cards = plain(Command::PRINT_CARDS.1, Command::PRINT_CARDS.0, None);
    let card_requests = plain(Command::CARD_REQUESTS.1, Command::CARD_REQUESTS.0, None);
    let imports: Vec<(MenuItem, Command)> = Command::QSL_GROUPS.iter().map(|(_, cmd, key)| (plain(key, *cmd, None), *cmd)).collect();
    let network_logs = plain("menu-network-logs", Command::NetworkLogs, None);
    let entry_layout = plain("menu-entry-layout", Command::ToggleWorkMode, accel(Code::KeyL));
    let new_contest = plain("menu-new-contest", Command::NewContest, None);
    let change_operator = plain("menu-change-operator", Command::ChangeOperator, accel(Code::KeyO));

    let predefined = |item: PredefinedMenuItem, key: &'static str, labels: &mut Vec<(Item, &'static str)>| {
        labels.push((Item::Predefined(item.clone()), key));
        item
    };
    let quit = plain("menu-quit", Command::Quit, accel(Code::KeyQ));
    let about = plain("menu-about", Command::ToggleWindow(WindowKind::About), None);
    let help_document = plain(WindowKind::Help.title_key(), Command::ShowWindow(WindowKind::Help), None);
    let changelog = plain(WindowKind::Changelog.title_key(), Command::ShowWindow(WindowKind::Changelog), None);
    let check_updates = plain("menu-check-updates", Command::CheckUpdates, None);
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
    // Pozycje serwisów są stałe; nazwy i dostępność ustawia `sync`, bo nazwa zawiera serwis.
    let service_items: Vec<(ServiceId, MenuItem)> = ServiceId::MENU
        .iter()
        .flat_map(|id| id.menu_items().iter().map(move |(cmd, key)| (*id, *cmd, *key)))
        .map(|(id, cmd, key)| {
            let item = MenuItem::new(tr!(key, service = id.name()), false, None);
            commands.insert(item.id().clone(), cmd);
            (id, item)
        })
        .collect();
    let items_of = |id: ServiceId| service_items.iter().filter(move |(s, _)| *s == id).map(|(_, i)| i as &dyn muda::IsMenuItem);
    let log_refs: Vec<&dyn muda::IsMenuItem> = log_items.iter().map(|(i, _)| i as &dyn muda::IsMenuItem).collect();
    let log = Submenu::with_items(tr!("menu-log"), true, &log_refs).ok()?;
    // Contest: przełącznik trybu (Cmd+L), nowe zawody i eksport Cabrillo (reorganize-help-contest-menus).
    let contest = Submenu::with_items(tr!("menu-contest"), true, &[&entry_layout, &new_contest, &PredefinedMenuItem::separator(), &cabrillo]).ok()?;
    labels.push((Item::Sub(contest.clone()), "menu-contest"));
    // Pod kreską Club Log (move-lotw-eqsl-to-qsl-menu D5).
    let sync_line = PredefinedMenuItem::separator();
    let mut sync_refs: Vec<&dyn muda::IsMenuItem> = vec![&share, &network_logs, &sync_line];
    sync_refs.extend(items_of(ServiceId::ClubLog));
    let sync = Submenu::with_items(tr!("menu-sync"), true, &sync_refs).ok()?;
    labels.push((Item::Sub(sync.clone()), "menu-sync"));
    let operator = Submenu::with_items(tr!("menu-operator"), true, &[&change_operator]).ok()?;
    let awards_menu = Submenu::with_items(tr!("menu-awards"), true, &[&awards, &sota]).ok()?;
    // Druk kart, potem grupy LoTW i eQSL oddzielone kreskami (move-lotw-eqsl-to-qsl-menu).
    let qsl_lines = Command::QSL_GROUPS.map(|_| PredefinedMenuItem::separator());
    let mut qsl_refs: Vec<&dyn muda::IsMenuItem> = vec![&print_cards, &card_requests];
    for (((id, _, _), (import, _)), line) in Command::QSL_GROUPS.iter().zip(&imports).zip(&qsl_lines) {
        qsl_refs.push(line);
        qsl_refs.extend(items_of(*id));
        qsl_refs.push(import);
    }
    let qsl = Submenu::with_items(tr!("menu-qsl"), true, &qsl_refs).ok()?;
    let mut window_refs: Vec<&dyn muda::IsMenuItem> =
        windows.iter().map(|(i, _)| i as &dyn muda::IsMenuItem).collect();
    let sep = PredefinedMenuItem::separator();
    window_refs.push(&sep);
    window_refs.push(&separate);
    window_refs.push(&appearance);
    let window = Submenu::with_items(tr!("menu-window"), true, &window_refs).ok()?;
    // Pomoc: dokumenty i Dziennik ze znacznikiem, dostępne bez logu; „O programie” zostaje w menu OxiLog.
    let help = Submenu::with_items(tr!("menu-help"), true, &[&help_document, &changelog, &check_updates, &app_log]).ok()?;
    labels.push((Item::Sub(help.clone()), "menu-help"));
    labels.push((Item::Sub(log.clone()), "menu-log"));
    labels.push((Item::Sub(operator.clone()), "menu-operator"));
    labels.push((Item::Sub(awards_menu.clone()), "menu-awards"));
    labels.push((Item::Sub(qsl.clone()), "menu-qsl"));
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
            "menu-qsl" => &qsl,
            "menu-window" => &window,
            "menu-help" => &help,
            _ => unreachable!("menu spoza ORDER"),
        };
        menu.append(sub).ok()?;
    }
    menu.init_for_nsapp();
    window.set_as_windows_menu_for_nsapp();
    help.set_as_help_menu_for_nsapp();

    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        let cmd = if event.id == separate_id {
            Some(Command::ToggleMode)
        } else {
            commands.get(&event.id).copied()
        };
        if let Some(cmd) = cmd
            && tx.send(cmd).is_ok()
        {
            wake();
        }
    })));

    let mut needs_log = log_items;
    needs_log.push((print_cards, Command::PRINT_CARDS.0));
    needs_log.push((card_requests, Command::CARD_REQUESTS.0));
    needs_log.extend(imports);
    needs_log.push((cabrillo, Command::ExportCabrillo));
    needs_log.push((sota, Command::ExportSota));
    needs_log.push((network_logs, Command::NetworkLogs));
    needs_log.push((change_operator, Command::ChangeOperator));
    needs_log.push((entry_layout, Command::ToggleWorkMode));
    needs_log.push((new_contest, Command::NewContest));
    Some(NativeMenu {
        _menu: menu,
        labels,
        needs_log,
        windows,
        separate,
        app_log,
        share,
        awards,
        check_updates,
        themes,
        services: service_items.into_iter().map(|(_, item)| item).collect(),
        last: None,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn kolejnosc_menu_systemowego() {
        assert_eq!(super::ORDER, ["OxiLog", "menu-log", "menu-sync", "menu-operator", "menu-contest", "menu-awards", "menu-qsl", "menu-window", "menu-help"]);
        let pl = crate::i18n::Localizer::new(crate::i18n::Lang::Pl);
        let names: Vec<String> = super::ORDER[1..].iter().map(|k| pl.format(k, None)).collect();
        assert_eq!(names, ["Log", "Synchronizacja", "Operator", "Contest", "Dyplomy", "QSL", "Okno", "Pomoc"]);
    }
}
