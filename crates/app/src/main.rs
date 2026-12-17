//! Aplikacja desktopowa logu krótkofalarskiego.

use eframe::egui;
#[macro_use]
mod i18n;
mod app;
mod fields;
mod host;
mod listview;
mod mapview;
mod worldmap;
#[cfg(target_os = "macos")]
mod menu_macos;
mod settings;
mod views;
mod windows;

use app::App;
use settings::SETTINGS_KEY;

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.ws.save_into(&mut self.settings);
        eframe::set_value(storage, SETTINGS_KEY, &self.settings);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("HLog")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([520.0, 180.0]),
        // Położenie i rozmiar okna głównego zapisujemy sami, osobno dla każdego trybu (D3).
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native("hlog", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
