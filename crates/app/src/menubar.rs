//! Polecenia paska menu w oknie głównym (Windows, Linux; design.md D8). Na macOS te same
//! polecenia są w menu systemowym (`menu_macos`).

use crate::app::App;
use crate::settings::{ThemePref, WindowKind, WindowMode};
use crate::state::Command;

pub struct Menu {
    pub title: &'static str,
}

/// Menu paska, w kolejności.
pub const MENUS: [Menu; 6] = [
    Menu { title: "menu-log" },
    Menu { title: "menu-operator" },
    Menu { title: "menu-awards" },
    Menu { title: "menu-window" },
    Menu { title: "menu-settings" },
    Menu { title: "menu-help" },
];

/// Pozycja rozwiniętego menu.
pub struct Entry {
    pub label: String,
    pub shortcut: Option<String>,
    pub enabled: bool,
    pub command: Command,
}

fn entry(label: String, command: Command, enabled: bool) -> Entry {
    Entry { label, shortcut: None, enabled, command }
}

/// Pozycje menu o indeksie `i` dla bieżącego stanu programu.
pub fn entries(app: &App, i: usize) -> Vec<Entry> {
    let has_log = app.core.log.is_some();
    match i {
        0 => {
            let mut out: Vec<Entry> =
                Command::LOG_MENU.iter().map(|(cmd, key)| entry(tr!(key), *cmd, has_log || !cmd.needs_log())).collect();
            // Log → Serwisy (add-online-services D8): pasek nie ma podmenu, więc pozycje mają
            // nazwę grupy; przed „Zamknij log”.
            let group = tr!("menu-services");
            let mut services: Vec<Entry> =
                app.service_menu().into_iter().map(|c| entry(format!("{group}: {}", c.label), c.command, c.enabled)).collect();
            if services.is_empty() {
                services.push(entry(format!("{group}: {}", tr!("menu-services-none")), Command::Settings, false));
            }
            let close = out.len() - 1;
            out.splice(close..close, services);
            out
        }
        1 => vec![Entry { shortcut: Some("Ctrl+O".into()), ..entry(tr!("menu-change-operator"), Command::ChangeOperator, has_log) }],
        // Dyplomy (add-awards): otwarcie okna, bez znacznika; aktywne przy otwartym logu.
        2 => vec![entry(tr!(WindowKind::Awards.title_key()), Command::ShowWindow(WindowKind::Awards), has_log)],
        3 => {
            let mode = app.ws.mode();
            let mut out: Vec<Entry> = WindowKind::MENU
                .iter()
                .map(|k| {
                    // W trybie wielookienkowym New QSO jest oknem głównym i nie da się go zamknąć.
                    let main = *k == WindowKind::NewQso && mode == WindowMode::Multi;
                    let mark = if app.ws.is_open(*k) || main { "✓" } else { "\u{2003}" };
                    entry(format!("{mark} {}", tr!(k.title_key())), Command::ToggleWindow(*k), has_log && !main)
                })
                .collect();
            // Dziennik: zawsze osobne okno, dostępne także bez logu (add-app-log).
            let log_mark = if app.ws.is_open(WindowKind::AppLog) { "✓" } else { "\u{2003}" };
            out.push(entry(
                format!("{log_mark} {}", tr!(WindowKind::AppLog.title_key())),
                Command::ToggleWindow(WindowKind::AppLog),
                true,
            ));
            let mark = if mode == WindowMode::Multi { "✓" } else { "\u{2003}" };
            out.push(entry(format!("{mark} {}", tr!("menu-separate-windows")), Command::ToggleMode, true));
            out.push(Entry { shortcut: Some("Ctrl+L".into()), ..entry(tr!("menu-entry-layout"), Command::ToggleWorkMode, has_log) });
            // Wygląd (add-theme-switch): pasek nie ma podmenu, więc pozycje mają nazwę grupy.
            for theme in ThemePref::ALL {
                let mark = if app.settings.theme == theme { "✓" } else { "\u{2003}" };
                out.push(entry(format!("{mark} {}: {}", tr!("menu-theme"), tr!(theme.menu_key())), Command::SetTheme(theme), true));
            }
            out
        }
        5 => vec![entry(tr!("menu-about"), Command::ToggleWindow(WindowKind::About), true)],
        _ => vec![Entry { shortcut: Some("Ctrl+,".into()), ..entry(tr!("menu-settings"), Command::Settings, true) }],
    }
}

/// Przybliżone położenie lewej krawędzi przycisku menu `i` (rozwinięta lista pod nim).
pub fn offset(i: usize) -> f32 {
    MENUS[..i].iter().map(|m| tr!(m.title).chars().count() as f32 * 7.5 + 22.0).sum::<f32>() + 6.0
}

