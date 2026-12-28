//! Polecenia paska menu w oknie głównym (Windows, Linux; design.md D8). Na macOS te same
//! polecenia są w menu systemowym (`menu_macos`).

use crate::app::App;
use crate::services::ServiceId;
use crate::settings::{ThemePref, WindowKind, WindowMode};
use crate::state::Command;

pub struct Menu {
    pub title: &'static str,
}

/// Menu paska, w kolejności (reorganize-help-contest-menus).
pub const MENUS: [Menu; 9] = [
    Menu { title: "menu-log" },
    Menu { title: "menu-sync" },
    Menu { title: "menu-operator" },
    Menu { title: "menu-contest" },
    Menu { title: "menu-awards" },
    Menu { title: "menu-qsl" },
    Menu { title: "menu-window" },
    Menu { title: "menu-settings" },
    Menu { title: "menu-help" },
];

/// Pozycja rozwiniętego menu.
pub struct Entry {
    pub label: String,
    pub shortcut: Option<String>,
    pub enabled: bool,
    /// Kreska przed pozycją (move-lotw-eqsl-to-qsl-menu D3).
    pub separated: bool,
    pub command: Command,
}

fn entry(label: String, command: Command, enabled: bool) -> Entry {
    Entry { label, shortcut: None, enabled, separated: false, command }
}

/// Pozycje menu o kluczu tytułu `menu` (z [`MENUS`]) dla bieżącego stanu programu. Menu
/// wybiera się po kluczu, nie po indeksie, bo nowe menu przesuwa indeksy (design.md).
pub fn entries(app: &App, menu: &str) -> Vec<Entry> {
    let has_log = app.core.log.is_some();
    match menu {
        "menu-log" => {
            let shortcut = |cmd: Command| (cmd == Command::SendSpot).then(|| "Ctrl+P".to_owned());
            let item = |cmd: Command, key: &str| Entry { shortcut: shortcut(cmd), ..entry(tr!(key), cmd, app.available(cmd)) };
            Command::LOG_MENU.iter().map(|(cmd, key)| item(*cmd, key)).collect()
        }
        // Synchronizacja logów w sieci lokalnej (add-log-sync-network), a pod kreską Club Log.
        "menu-sync" => {
            let mark = if app.sync.share.is_some() { "✓" } else { "\u{2003}" };
            let mut out = vec![
                entry(format!("{mark} {}", tr!("menu-share-log")), Command::ShareLog, app.available(Command::ShareLog)),
                entry(format!("\u{2003} {}", tr!("menu-network-logs")), Command::NetworkLogs, app.available(Command::NetworkLogs)),
            ];
            let club_log = app.service_menu().into_iter().filter(|c| c.service == ServiceId::ClubLog);
            out.extend(club_log.map(|c| entry(format!("\u{2003} {}", c.label), c.command, c.enabled)));
            out[2].separated = true;
            out
        }
        "menu-operator" => vec![Entry { shortcut: Some("Ctrl+O".into()), ..entry(tr!("menu-change-operator"), Command::ChangeOperator, has_log) }],
        // Contest: przełącznik trybu (Ctrl+L), nowe zawody i eksport Cabrillo, przy otwartym logu.
        "menu-contest" => vec![
            Entry { shortcut: Some("Ctrl+L".into()), ..entry(tr!("menu-entry-layout"), Command::ToggleWorkMode, has_log) },
            entry(tr!("menu-new-contest"), Command::NewContest, app.available(Command::NewContest)),
            entry(tr!("cab-export"), Command::ExportCabrillo, has_log),
        ],
        // Dyplomy (add-awards): otwarcie okna, bez znacznika, i eksport SOTA CSV; aktywne przy
        // otwartym logu.
        "menu-awards" => vec![
            entry(tr!(WindowKind::Awards.title_key()), Command::ShowWindow(WindowKind::Awards), has_log),
            entry(tr!("menu-export-sota"), Command::ExportSota, has_log),
        ],
        // Druk kart, potem grupy LoTW i eQSL oddzielone kreskami (move-lotw-eqsl-to-qsl-menu).
        "menu-qsl" => {
            let (print, key) = Command::PRINT_CARDS;
            let (requests, requests_key) = Command::CARD_REQUESTS;
            let mut out = vec![entry(tr!(key), print, has_log), entry(tr!(requests_key), requests, app.available(requests))];
            let services = app.service_menu();
            for (service, import, key) in Command::QSL_GROUPS {
                let first = out.len();
                out.extend(services.iter().filter(|c| c.service == service).map(|c| entry(c.label.clone(), c.command, c.enabled)));
                out.push(entry(tr!(key), import, app.available(import)));
                out[first].separated = true;
            }
            out
        }
        "menu-window" => {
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
            let mark = if mode == WindowMode::Multi { "✓" } else { "\u{2003}" };
            out.push(entry(format!("{mark} {}", tr!("menu-separate-windows")), Command::ToggleMode, true));
            // Wygląd (add-theme-switch): pasek nie ma podmenu, więc pozycje mają nazwę grupy.
            for theme in ThemePref::ALL {
                let mark = if app.settings.theme == theme { "✓" } else { "\u{2003}" };
                out.push(entry(format!("{mark} {}: {}", tr!("menu-theme"), tr!(theme.menu_key())), Command::SetTheme(theme), true));
            }
            out
        }
        "menu-help" => {
            // Dziennik: zawsze osobne okno, dostępne także bez logu (add-app-log).
            let log_mark = if app.ws.is_open(WindowKind::AppLog) { "✓" } else { "\u{2003}" };
            // Dokumenty (add-help-documents): otwarcie okna, bez znacznika.
            let document = |k: WindowKind| entry(tr!(k.title_key()), Command::ShowWindow(k), true);
            vec![
                document(WindowKind::Help),
                document(WindowKind::Changelog),
                entry(tr!("menu-check-updates"), Command::CheckUpdates, app.settings.internet),
                entry(tr!("menu-about"), Command::ToggleWindow(WindowKind::About), true),
                entry(format!("{log_mark} {}", tr!(WindowKind::AppLog.title_key())), Command::ToggleWindow(WindowKind::AppLog), true),
            ]
        }
        "menu-settings" => vec![Entry { shortcut: Some("Ctrl+,".into()), ..entry(tr!("menu-settings"), Command::Settings, true) }],
        _ => Vec::new(),
    }
}

/// Przybliżone położenie lewej krawędzi przycisku menu `i` (rozwinięta lista pod nim).
pub fn offset(i: usize) -> f32 {
    MENUS[..i].iter().map(|m| tr!(m.title).chars().count() as f32 * 7.5 + 22.0).sum::<f32>() + 6.0
}

