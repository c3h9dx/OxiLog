//! Aplikacja desktopowa logu krótkofalarskiego (iced; design.md D1 zmiany `switch-to-iced`).

// Wersja release na Windows nie otwiera okna konsoli; wpisy są w oknie Dziennik (add-platforms D10).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[macro_use]
mod i18n;
mod adif_app;
mod cabrillo_app;
mod sota_app;
mod icon;
mod app;
mod applog;
mod awards;
mod bandmap;
mod cluster;
mod column_menu;
mod column_resize;
mod dock;
mod ellipsis;
mod fields;
mod geom;
mod gridmap;
mod hamlib;
mod listview;
mod map;
#[cfg(target_os = "macos")]
mod menu_macos;
mod menubar;
mod online;
mod problems;
mod qsl_labels;
mod qsl_pdf;
#[cfg(target_os = "macos")]
mod qsl_panel_macos;
mod qsl_print;
#[cfg(all(test, unix))]
mod release_tests;
mod rig;
mod run_keys;
mod secret;
mod services;
mod settings;
mod space_weather;
mod callbook;
mod clublog;
mod eqsl;
mod lotw;
mod contest_entry;
mod cty;
mod dxcc_state;
mod dxpedition;
mod state;
mod store;
mod mdns;
mod sync_api;
mod sync_client;
mod sync_server;
mod style;
mod table;
mod ui;
mod updates;
mod windows;
mod worldmap;
mod wsjtx;

fn main() -> iced::Result {
    applog::install_panic_hook();
    let result = iced::daemon(app::App::boot, app::App::update, app::App::view)
        .title(app::App::title)
        .theme(app::App::theme)
        .subscription(app::App::subscription)
        .default_font(table::UI_FONT)
        // Czcionki naklejki QSL, żeby podgląd był taki jak wydruk (add-qsl-label-qr-code D5).
        .font(qsl_pdf::BOLD)
        .font(qsl_pdf::SANS)
        .font(qsl_pdf::MONO)
        .run();
    // Okna i log są już zamknięte: instalator albo nowa wersja programu (add-self-update D6).
    updates::finish();
    result
}
