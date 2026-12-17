//! Aplikacja desktopowa logu krótkofalarskiego.

use eframe::egui;
mod app;
mod fields;
#[cfg(target_os = "macos")]
mod menu_macos;
mod views;

use app::{App, SETTINGS_KEY};

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll();
        let ctx = ui.ctx().clone();
        // Ctrl/Cmd+O (na macOS skrót obsługuje też natywne menu).
        if ctx.input_mut(|i| i.consume_shortcut(&views::CHANGE_OPERATOR)) {
            self.request_operator_change();
        }
        egui::Panel::top("menu").show(ui, |ui| {
            views::name_panel(ui, "Menu");
            self.menu_bar(ui);
        });
        egui::Panel::bottom("status").show(ui, |ui| {
            views::name_panel(ui, "Pasek stanu");
            self.status_bar(ui);
        });
        if self.log.is_none() {
            egui::CentralPanel::default().show(ui, |ui| {
                views::name_panel(ui, "Otwieranie logu");
                self.start_screen(ui);
            });
        } else {
            // Wpis QSO na całą szerokość okna, nad panelami bocznymi.
            egui::Panel::top("entry").show(ui, |ui| {
                views::name_panel(ui, "Wpis QSO");
                ui.add_space(4.0);
                self.entry_panel(ui);
                ui.add_space(4.0);
            });
            egui::Panel::left("profiles").resizable(true).default_size(220.0).show(ui, |ui| {
                views::name_panel(ui, "Profile QSO");
                self.profiles_panel(ui);
            });
            egui::Panel::right("preview").resizable(true).default_size(400.0).show(ui, |ui| {
                views::name_panel(ui, "Podgląd QSO");
                self.qso_preview(ui);
            });
            egui::CentralPanel::default().show(ui, |ui| {
                views::name_panel(ui, "Lista QSO");
                self.qso_table(ui);
            });
            self.profile_editor(&ctx);
            self.log_info_window(&ctx);
            self.delete_dialog(&ctx);
            self.confirm_dialog(&ctx);
            self.operator_modal(&ctx);
        }
        self.settings_window(&ctx);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, SETTINGS_KEY, &self.settings);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("hamlog")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([900.0, 500.0]),
        // Położenie i rozmiar okna są zapamiętywane między uruchomieniami.
        persist_window: true,
        ..Default::default()
    };
    eframe::run_native("hamlog", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
