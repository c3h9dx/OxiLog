//! Warstwa okien: rysuje okna programu jako podokna MDI albo okna systemowe
//! (design.md D1–D3 zmiany `add-workspace`).

use eframe::egui;
use egui::{Rect, ViewportBuilder, ViewportCommand, ViewportId};

use crate::app::{App, Command};
use crate::settings::{WindowKind, WindowMode};
use crate::views;
use crate::windows::clamp_rect;

/// Najwięcej klatek czekania na zmianę rozmiaru okna głównego po przełączeniu trybu.
const MAIN_SETTLE_FRAMES: u64 = 30;

impl App {
    /// Rysuje całe okno główne i okna programu dla bieżącego trybu.
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        self.poll();
        let ctx = ui.ctx().clone();
        if ctx.input_mut(|i| i.consume_shortcut(&views::CHANGE_OPERATOR)) {
            self.run(Command::ChangeOperator);
        }
        if ctx.input_mut(|i| i.consume_shortcut(&views::OPEN_SETTINGS)) {
            self.run(Command::Settings);
        }
        self.restore_main_window(&ctx);

        // Menu programu w oknie głównym poza macOS; na macOS jest menu systemowe (D8).
        #[cfg(not(target_os = "macos"))]
        egui::Panel::top("menu").show(ui, |ui| {
            views::name_panel(ui, &tr!("panel-menu"));
            self.menu_bar(ui);
        });
        egui::Panel::bottom("status").show(ui, |ui| {
            views::name_panel(ui, &tr!("panel-status"));
            self.status_bar(ui);
        });

        let mode = self.ws.mode();
        egui::CentralPanel::default().show(ui, |ui| {
            if self.log.is_none() {
                views::name_panel(ui, &tr!("panel-start"));
                // W trybie wielookienkowym okno główne jest małe: ekran startowy przewijamy.
                egui::ScrollArea::vertical().show(ui, |ui| self.start_screen(ui));
            } else if mode == WindowMode::Multi {
                // W trybie wielookienkowym oknem głównym jest New QSO (D3).
                views::name_panel(ui, &tr!("window-new-qso"));
                self.window_contents(WindowKind::NewQso, ui);
            } else {
                views::name_panel(ui, &tr!("panel-workspace"));
            }
        });

        let windows: Vec<WindowKind> = self.ws.open_windows().collect();
        for kind in windows {
            if kind.needs_log() && self.log.is_none() {
                continue;
            }
            match mode {
                WindowMode::Single => self.show_subwindow(&ctx, kind),
                WindowMode::Multi if kind != WindowKind::NewQso => self.show_system_window(&ctx, kind),
                WindowMode::Multi => {}
            }
        }

        // Okna dialogowe z Ustawień rysujemy w oknie, w którym są Ustawienia (w trybie
        // wielookienkowym robi to `show_system_window`).
        if mode == WindowMode::Single {
            self.settings_dialogs(&ctx);
        }
        self.log_info_window(&ctx);
        self.operator_modal(&ctx);

        self.update_main_title(&ctx);
        self.track_main_window(&ctx);
        #[cfg(target_os = "macos")]
        self.sync_native_menu();
    }

    /// Podokno MDI wewnątrz okna głównego.
    fn show_subwindow(&mut self, ctx: &egui::Context, kind: WindowKind) {
        let mut open = true;
        let id = egui::Id::unique(("subwindow", kind));
        let mut window = egui::Window::new(tr!(kind.title_key()))
            .id(id)
            .open(&mut open)
            .collapsible(false)
            .default_size(kind.default_size())
            .constrain(true);
        if let Some(rect) = self.ws.restore_rect(kind) {
            let area = ctx.content_rect();
            window = window.default_rect(clamp_rect(rect, area));
        }
        let response = window.show(ctx, |ui| {
            self.window_contents(kind, ui);
        });
        if let Some(r) = response {
            self.ws.set_rect(kind, r.response.rect);
            // Obszar przeciągania paska tytułu nie ma roli i VoiceOver czyta go jako „unknown”;
            // nazwę okna niesie już grupa okna, więc ukrywamy go przed czytnikiem (D9).
            ctx.accesskit_node_builder(id.with("__title_click"), |node| node.set_hidden());
        }
        if !open {
            self.ws.close(kind);
        }
    }

    /// Osobne okno systemowe (viewport natychmiastowy, D2).
    fn show_system_window(&mut self, ctx: &egui::Context, kind: WindowKind) {
        let mut builder = ViewportBuilder::default()
            .with_title(format!("{} – HLog", tr!(kind.title_key())))
            .with_min_inner_size([320.0, 120.0]);
        match self.ws.restore_rect(kind) {
            Some(rect) => {
                let rect = self.clamp_to_monitor(ctx, rect);
                builder = builder.with_position(rect.min).with_inner_size(rect.size());
            }
            None => builder = builder.with_inner_size(kind.default_size()),
        }
        let id = ViewportId::from_hash_of(("hlog-window", kind));
        ctx.show_viewport_immediate(id, builder, |ui, _class| {
            let vctx = ui.ctx().clone();
            if matches!(kind, WindowKind::Log | WindowKind::EditQso) {
                // Log składa się z własnych paneli; zagnieżdżony panel centralny psuje nagłówek tabeli.
                self.window_contents(kind, ui);
            } else {
                egui::CentralPanel::default().show(ui, |ui| {
                    views::name_panel(ui, &tr!(kind.title_key()));
                    self.window_contents(kind, ui);
                });
            }
            if kind == WindowKind::Settings {
                self.settings_dialogs(&vctx);
            }
            if let Some(rect) = viewport_rect(&vctx) {
                self.ws.set_rect(kind, rect);
            }
            if vctx.input(|i| i.viewport().close_requested()) {
                // Zamknięcie okna innego niż główne tylko je ukrywa (D3).
                self.ws.close(kind);
            }
        });
    }

    /// Zawartość okna, wspólna dla obu opakowań (D1).
    fn window_contents(&mut self, kind: WindowKind, ui: &mut egui::Ui) {
        match kind {
            WindowKind::NewQso => self.entry_panel(ui),
            WindowKind::Log => {
                egui::Panel::top("log_filters").show(ui, |ui| {
                    views::name_panel(ui, &tr!("panel-filters"));
                    self.log_filters(ui);
                });
                egui::CentralPanel::default().show(ui, |ui| {
                    views::name_panel(ui, &tr!("panel-qso-list"));
                    self.qso_table(ui, false);
                });
            }
            WindowKind::LastQso => {
                let call = self.log.as_ref().map(|l| l.entry.call.trim().to_uppercase()).unwrap_or_default();
                if call.is_empty() {
                    ui.label(tr!("last-qso-empty"));
                } else {
                    self.qso_table(ui, true);
                }
            }
            WindowKind::Map => self.map_window(ui),
            WindowKind::Settings => self.settings_contents(ui),
            WindowKind::EditQso => self.edit_qso_window(ui),
        }
    }

    /// Ustawia położenie i rozmiar okna głównego zapisane dla bieżącego trybu.
    fn restore_main_window(&mut self, ctx: &egui::Context) {
        // Rozmiar monitora znamy dopiero po pierwszej klatce.
        if ctx.input(|i| i.viewport().monitor_size).is_none() {
            return;
        }
        let Some(saved) = self.ws.take_main_restore() else { return };
        let size = saved.map_or_else(|| self.ws.mode().default_main_size(), |r| r.size());
        // Do czasu zmiany rozmiaru przez system nie zapisujemy prostokąta okna głównego,
        // bo nadpisalibyśmy układ nowego trybu rozmiarem starego.
        self.main_settling = Some((size, ctx.cumulative_frame_nr() + MAIN_SETTLE_FRAMES));
        if let Some(rect) = saved {
            let rect = self.clamp_to_monitor(ctx, rect);
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::OuterPosition(rect.min));
        }
        ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::InnerSize(size));
    }

    /// Tytuł okna głównego: w trybie wielookienkowym jest nim okno New QSO.
    fn update_main_title(&mut self, ctx: &egui::Context) {
        let title = match self.ws.mode() {
            WindowMode::Multi if self.log.is_some() => format!("{} – HLog", tr!("window-new-qso")),
            _ => "HLog".to_owned(),
        };
        if self.main_title != title {
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Title(title.clone()));
            self.main_title = title;
        }
    }

    fn track_main_window(&mut self, ctx: &egui::Context) {
        if self.ws.main_pending() {
            return;
        }
        if let Some((size, until)) = self.main_settling {
            let current = ctx.input(|i| i.viewport().inner_rect.map(|r| r.size()));
            let done = current.is_some_and(|c| (c - size).length() < 2.0);
            if !done && ctx.cumulative_frame_nr() < until {
                return;
            }
            self.main_settling = None;
        }
        if let Some(rect) = viewport_rect(ctx) {
            self.ws.set_main_rect(rect);
        }
    }

    fn clamp_to_monitor(&self, ctx: &egui::Context, rect: Rect) -> Rect {
        match ctx.input(|i| i.viewport().monitor_size) {
            Some(size) => clamp_rect(rect, Rect::from_min_size(egui::Pos2::ZERO, size)),
            None => rect,
        }
    }
}

/// Prostokąt bieżącego okna systemowego: położenie zewnętrzne i rozmiar wnętrza,
/// tak jak przyjmuje je `ViewportBuilder`.
fn viewport_rect(ctx: &egui::Context) -> Option<Rect> {
    ctx.input(|i| {
        let v = i.viewport();
        Some(Rect::from_min_size(v.outer_rect?.min, v.inner_rect?.size()))
    })
}
