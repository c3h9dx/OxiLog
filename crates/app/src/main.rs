//! Aplikacja desktopowa logu krótkofalarskiego (iced; design.md D1 zmiany `switch-to-iced`).

#[macro_use]
mod i18n;
mod app;
mod dock;
mod fields;
mod geom;
mod listview;
mod map;
#[cfg(target_os = "macos")]
mod menu_macos;
mod menubar;
mod settings;
mod state;
mod store;
mod style;
mod table;
mod ui;
mod windows;
mod worldmap;

fn main() -> iced::Result {
    iced::daemon(app::App::boot, app::App::update, app::App::view)
        .title(app::App::title)
        .subscription(app::App::subscription)
        .default_font(table::UI_FONT)
        .run()
}
