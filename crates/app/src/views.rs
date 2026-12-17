//! Widoki aplikacji.

use eframe::egui;
use egui::{Color32, Id, Key, KeyboardShortcut, Modifiers, RichText};
use egui_extras::{Column, TableBuilder};
use hlog_core::station_fields::{STATION_FIELDS, StationField};
use hlog_core::{Backend, Confirm, DeleteMode, NewQso, Request};

use crate::app::{App, Command, DeleteDialog, Kind, ProfileEditor, SettingsTab};
use crate::fields::{format_khz, format_value, parse_khz, parse_station, parse_value};
use crate::i18n::{Lang, backend_label, field_label};
use crate::settings::{STATION_NAME_MAX, WindowKind, WindowMode, validate_station_name};

/// Kolor oznaczający pole nadpisane w QSO.
const OVERRIDDEN: Color32 = Color32::from_rgb(230, 140, 20);

pub const CHANGE_OPERATOR: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
pub const OPEN_SETTINGS: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Comma);

/// Pole tekstowe z etykietą powiązaną dla czytników ekranu (design.md, Risks).
/// Nadaje panelowi, w którym jest `ui`, rolę grupy i nazwę dla czytnika ekranu.
///
/// egui oznacza panele rolą `Pane`, którą AccessKit na macOS wystawia jako
/// `AXUnknown`: VoiceOver czyta wtedy każdy panel jako „unknown”.
pub fn name_panel(ui: &egui::Ui, name: &str) {
    let panel = ui.stack().iter().find(|s| s.kind().is_some_and(|k| k.is_panel()));
    if let Some(panel) = panel {
        ui.ctx().accesskit_node_builder(panel.unique_id, |node| {
            node.set_role(egui::accesskit::Role::Group);
            node.set_label(name);
        });
    }
}

fn labelled_edit(ui: &mut egui::Ui, label: &str, text: &mut String, width: f32) -> egui::Response {
    let lbl = ui.label(label);
    ui.add(egui::TextEdit::singleline(text).desired_width(width)).labelled_by(lbl.id)
}

pub fn file_filter(d: rfd::FileDialog) -> rfd::FileDialog {
    d.add_filter(tr!("file-filter"), &["hlog", "sqlite"])
}

impl App {
    // ---- Menu w oknie i pasek stanu ---------------------------------------------

    /// Menu programu w oknie głównym (Windows i Linux, D8).
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    pub fn menu_bar(&mut self, ui: &mut egui::Ui) {
        let mut run = None;
        let has_log = self.log.is_some();
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button(tr!("menu-log"), |ui| {
                for (cmd, key) in Command::LOG_MENU {
                    if ui.add_enabled(has_log || !cmd.needs_log(), egui::Button::new(tr!(key))).clicked() {
                        ui.close();
                        run = Some(cmd);
                    }
                }
            });
            ui.menu_button(tr!("menu-operator"), |ui| {
                let shortcut = ui.ctx().format_shortcut(&CHANGE_OPERATOR);
                if ui
                    .add_enabled(has_log, egui::Button::new(tr!("menu-change-operator")).shortcut_text(shortcut))
                    .clicked()
                {
                    ui.close();
                    run = Some(Command::ChangeOperator);
                }
            });
            ui.menu_button(tr!("menu-window"), |ui| {
                for kind in WindowKind::MENU {
                    let main = kind == WindowKind::NewQso && self.ws.mode() == WindowMode::Multi;
                    let mut on = self.ws.is_open(kind) || main;
                    if ui.add_enabled(has_log && !main, egui::Checkbox::new(&mut on, tr!(kind.title_key()))).clicked() {
                        run = Some(Command::ToggleWindow(kind));
                    }
                }
                ui.separator();
                let mut multi = self.ws.mode() == WindowMode::Multi;
                if ui.checkbox(&mut multi, tr!("menu-separate-windows")).clicked() {
                    run = Some(Command::SetMode(if multi { WindowMode::Multi } else { WindowMode::Single }));
                }
            });
            let shortcut = ui.ctx().format_shortcut(&OPEN_SETTINGS);
            if ui.add(egui::Button::new(tr!("menu-settings")).shortcut_text(shortcut)).clicked() {
                run = Some(Command::Settings);
            }
        });
        if let Some(cmd) = run {
            self.run(cmd);
        }
    }

    pub fn status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if let Some(log) = &self.log {
                ui.label(tr!("status-backend", backend = backend_label(log.info.backend)));
                ui.separator();
                let profile = log.active_profile().map_or_else(|| tr!("value-none"), |p| p.name.clone());
                ui.label(tr!("status-profile", profile = profile));
                ui.separator();
                let operator = log.session.operator().map_or_else(|| tr!("value-none"), str::to_owned);
                ui.label(tr!("status-operator", operator = operator));
                if log.session.multi_op() {
                    ui.label(RichText::new(tr!("status-multi-op")).strong());
                }
                if !self.settings.station_name.is_empty() {
                    ui.separator();
                    ui.label(tr!("status-station", station = self.settings.station_name.as_str()));
                }
                ui.separator();
                ui.label(tr!("status-qso-count", count = log.qsos.len()));
                ui.separator();
            }
            if let Some((msg, err)) = &self.status {
                let color = if *err { ui.visuals().error_fg_color } else { ui.visuals().text_color() };
                ui.label(RichText::new(msg).color(color));
            }
        });
    }

    /// Zawartość okna Ustawień z kartami (app-settings).
    pub fn settings_contents(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (tab, key) in [
                (SettingsTab::Profiles, "settings-tab-profiles"),
                (SettingsTab::Station, "settings-tab-station"),
                (SettingsTab::General, "settings-tab-general"),
            ] {
                ui.selectable_value(&mut self.settings_tab, tab, tr!(key));
            }
        });
        ui.separator();
        egui::ScrollArea::vertical().show(ui, |ui| match self.settings_tab {
            SettingsTab::Profiles => self.profiles_tab(ui),
            SettingsTab::Station => self.station_tab(ui),
            SettingsTab::General => self.general_tab(ui),
        });
    }

    /// Okna dialogowe otwierane z karty Profile QSO.
    pub fn settings_dialogs(&mut self, ctx: &egui::Context) {
        self.profile_editor(ctx);
        self.delete_dialog(ctx);
        self.confirm_dialog(ctx);
    }

    fn station_tab(&mut self, ui: &mut egui::Ui) {
        let resp = ui
            .horizontal(|ui| {
                let lbl = ui.label(tr!("settings-station-name"));
                ui.add(
                    egui::TextEdit::singleline(&mut self.station_name_edit)
                        .desired_width(200.0)
                        .hint_text(tr!("settings-station-name-hint")),
                )
                .labelled_by(lbl.id)
            })
            .inner;
        match validate_station_name(&self.station_name_edit) {
            Ok(name) => {
                if resp.changed() {
                    self.settings.station_name = name;
                }
            }
            Err(_) => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    tr!("settings-station-name-too-long", max = STATION_NAME_MAX),
                );
            }
        }
        ui.label(RichText::new(tr!("settings-station-name-note")).small().weak());
    }

    fn general_tab(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new(tr!("settings-local-note")).small().weak());
        ui.add_space(6.0);
        ui.strong(tr!("settings-language"));
        let mut lang = self.settings.lang();
        for l in Lang::ALL {
            ui.radio_value(&mut lang, l, l.native_name());
        }
        if lang != self.settings.lang() {
            self.set_language(lang);
        }
        ui.add_space(6.0);
        ui.strong(tr!("settings-window-mode"));
        let mut mode = self.ws.mode();
        ui.radio_value(&mut mode, WindowMode::Single, tr!("settings-mode-single"));
        ui.radio_value(&mut mode, WindowMode::Multi, tr!("settings-mode-multi"));
        if mode != self.ws.mode() {
            self.set_mode(mode);
        }
        ui.label(RichText::new(tr!("settings-mode-multi-a11y")).small().weak());
        ui.add_space(6.0);
        if ui.checkbox(&mut self.settings.multi_op, tr!("settings-multi-op")).changed() {
            let on = self.settings.multi_op;
            if self.log.is_some() {
                self.send(Request::SetMultiOp(on), Kind::Session);
            }
        }
    }

    // ---- Ekran startowy (log-storage) ---------------------------------------------

    pub fn start_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading("HLog");
        ui.add_space(12.0);
        ui.group(|ui| {
            ui.strong(tr!("start-new-log"));
            ui.label(tr!("start-choose-backend"));
            ui.radio_value(&mut self.start.backend, Some(Backend::Sqlite), backend_label(Backend::Sqlite));
            ui.add_enabled(false, egui::RadioButton::new(false, backend_label(Backend::Postgres)))
                .on_disabled_hover_text(tr!("start-backend-later"));
            let chosen = self.start.backend;
            if ui.add_enabled(chosen.is_some(), egui::Button::new(tr!("start-create-log"))).clicked()
                && let Some(path) = file_filter(rfd::FileDialog::new()).set_file_name("log.hlog").save_file() {
                    // Okno zapisu pyta o nadpisanie, ale rdzeń i tak nie nadpisze istniejącego pliku.
                    self.create_log(path);
                }
        });
        ui.add_space(12.0);
        ui.group(|ui| {
            ui.strong(tr!("start-existing-log"));
            if ui.button(tr!("menu-open-log")).clicked()
                && let Some(path) = file_filter(rfd::FileDialog::new()).pick_file() {
                    self.open_log(path);
                }
            if let Some(last) = self.settings.last_log.clone()
                && ui.button(tr!("start-open-last", path = last.display().to_string())).clicked() {
                    self.open_log(last);
                }
        });
    }

    pub fn log_info_window(&mut self, ctx: &egui::Context) {
        let Some(log) = &mut self.log else { return };
        let mut open = log.show_info;
        egui::Window::new(tr!("log-info-title")).open(&mut open).pivot(egui::Align2::CENTER_CENTER).default_pos(ctx.content_rect().center()).collapsible(false).show(ctx, |ui| {
            egui::Grid::new("log_info").num_columns(2).show(ui, |ui| {
                ui.label(tr!("log-info-backend"));
                // Tylko informacja: backendu logu nie można zmienić (log-storage).
                ui.label(backend_label(log.info.backend));
                ui.end_row();
                ui.label(tr!("log-info-file"));
                ui.label(log.info.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default());
                ui.end_row();
                ui.label(tr!("log-info-created"));
                ui.label(&log.info.created_at);
                ui.end_row();
                ui.label(tr!("log-info-id"));
                ui.label(log.info.log_id.to_string());
                ui.end_row();
            });
        });
        log.show_info = open;
    }

    // ---- Profile QSO (qso-profiles) -------------------------------------------------

    /// Karta Profile QSO w Ustawieniach (app-settings).
    fn profiles_tab(&mut self, ui: &mut egui::Ui) {
        if self.log.is_none() {
            ui.label(tr!("settings-profiles-need-log"));
            return;
        }
        if ui.button(tr!("profiles-new")).clicked()
            && let Some(log) = &mut self.log {
                log.editor = Some(ProfileEditor::new_profile());
            }
        ui.separator();
        let Some(log) = &self.log else { return };
        let active = log.session.active_profile();
        let mut actions: Vec<(uuid::Uuid, &'static str)> = Vec::new();
        egui::ScrollArea::vertical().show(ui, |ui| {
            for p in &log.profiles {
                ui.horizontal(|ui| {
                    let radio = ui.radio(active == Some(p.id), "");
                    // Nazwa dla czytnika ekranu musi wskazywać profil, a nie tylko rolę przycisku.
                    let name = tr!("profiles-active-radio", name = p.name.as_str());
                    ui.ctx().accesskit_node_builder(radio.id, |node| node.set_label(name.as_str()));
                    if radio.on_hover_text(tr!("profiles-active-hint")).clicked() {
                        actions.push((p.id, "activate"));
                    }
                    let mut text = RichText::new(&p.name);
                    if active == Some(p.id) {
                        text = text.strong();
                    }
                    if ui.selectable_label(false, text).clicked() {
                        actions.push((p.id, "edit"));
                    }
                    if p.locked {
                        ui.label("🔒").on_hover_text(tr!("profiles-locked"));
                    }
                });
                ui.label(RichText::new(p.station.text("station_call").unwrap_or_default()).small().weak());
            }
        });
        if log.profiles.is_empty() {
            ui.label(tr!("profiles-create-first"));
        } else if active.is_none() {
            ui.colored_label(ui.visuals().warn_fg_color, tr!("profiles-choose-active"));
        }
        for (id, action) in actions {
            match action {
                "activate" => self.send(Request::SetActiveProfile { id }, Kind::Session),
                _ => {
                    if let Some(log) = &mut self.log
                        && let Some(p) = log.profiles.iter().find(|p| p.id == id) {
                            log.editor = Some(ProfileEditor::edit(p));
                        }
                }
            }
        }
    }

    pub fn profile_editor(&mut self, ctx: &egui::Context) {
        let Some(log) = &mut self.log else { return };
        let Some(ed) = &mut log.editor else { return };
        let title = if ed.id.is_some() { tr!("profile-editor-title") } else { tr!("profile-editor-new-title") };
        let mut open = true;
        let mut send: Option<(Request, Kind)> = None;
        let mut delete: Option<DeleteDialog> = None;
        // Edytor mieści się w oknie, w którym jest rysowany (w trybie wielookienkowym: w oknie Ustawień).
        let area = ctx.content_rect();
        let fields_height = (area.height() - 160.0).clamp(120.0, 420.0);
        egui::Window::new(title)
            .id(Id::unique("profile_editor"))
            .open(&mut open)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(area.center())
            .default_width(420.0_f32.min(area.width() - 20.0))
            .constrain(true)
            .show(ctx, |ui| {
            if ed.locked {
                ui.colored_label(ui.visuals().warn_fg_color, tr!("profile-editor-locked"));
            }
            ui.add_enabled_ui(!ed.locked, |ui| {
                egui::ScrollArea::vertical().max_height(fields_height).show(ui, |ui| {
                    egui::Grid::new("profile_fields").num_columns(2).striped(true).show(ui, |ui| {
                        labelled_edit(ui, &format!("{} *", field_label(hlog_core::field::PROFILE_NAME)), &mut ed.name, 240.0);
                        ui.end_row();
                        for f in STATION_FIELDS {
                            let label = if f.column == "station_call" { format!("{} *", field_label(f.column)) } else { field_label(f.column) };
                            let text = ed.fields.get_mut(f.column).expect("pole z listy");
                            labelled_edit(ui, &label, text, 240.0);
                            ui.end_row();
                        }
                    });
                });
            });
            if let Some(err) = &ed.error {
                ui.colored_label(ui.visuals().error_fg_color, err);
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui.add_enabled(!ed.locked, egui::Button::new(tr!("button-save"))).clicked() {
                    match parse_station(STATION_FIELDS.iter().map(|f| (f, &ed.fields[f.column]))) {
                        Err(e) => ed.error = Some(e),
                        Ok(station) => {
                            ed.error = None;
                            let name = ed.name.clone();
                            send = Some(match ed.id {
                                None => (Request::CreateProfile { name, station }, Kind::ProfileCreated),
                                Some(id) => {
                                    let req = Request::EditProfile { id, name, station, confirm: Confirm::No };
                                    (req.clone(), Kind::Confirmable(req))
                                }
                            });
                        }
                    }
                }
                if let Some(id) = ed.id {
                    let lock_text = if ed.locked { tr!("profile-unlock") } else { tr!("profile-lock") };
                    if ui.button(lock_text).clicked() {
                        ed.locked = !ed.locked;
                        send = Some((Request::SetProfileLocked { id, locked: ed.locked }, Kind::Load));
                    }
                    if ui.add_enabled(!ed.locked, egui::Button::new(tr!("profile-restore"))).clicked() {
                        let req = Request::RestoreProfileData { id, confirm: Confirm::No };
                        send = Some((req.clone(), Kind::Confirmable(req)));
                    }
                    if ui.add_enabled(!ed.locked, egui::Button::new(tr!("profile-delete"))).clicked() {
                        delete = Some(DeleteDialog { id, name: ed.name.clone(), qso_count: None });
                    }
                }
            });
        });
        if !open {
            log.editor = None;
        }
        if let Some(d) = delete {
            let id = d.id;
            log.delete = Some(d);
            self.send(Request::ProfileQsoCount { id }, Kind::DeleteCount(id));
        }
        if let Some((req, kind)) = send {
            self.send(req, kind);
        }
    }

    pub fn delete_dialog(&mut self, ctx: &egui::Context) {
        let Some(log) = &mut self.log else { return };
        let Some(d) = &log.delete else { return };
        let mut close = false;
        let mut send = None;
        egui::Modal::new(Id::unique("delete_profile")).show(ctx, |ui| {
            ui.heading(tr!("delete-title", name = d.name.as_str()));
            match d.qso_count {
                None => ui.spinner(),
                Some(n) => ui.label(tr!("delete-linked", count = n)),
            };
            ui.add_space(8.0);
            if ui.button(tr!("delete-with-qsos")).clicked() {
                let req = Request::DeleteProfile { id: d.id, mode: DeleteMode::WithQsos, confirm: Confirm::No };
                send = Some(req);
            }
            if ui.button(tr!("delete-keep-qsos")).clicked() {
                let req = Request::DeleteProfile { id: d.id, mode: DeleteMode::KeepQsos, confirm: Confirm::No };
                send = Some(req);
            }
            if ui.button(tr!("button-cancel")).clicked() {
                close = true;
            }
        });
        if close {
            log.delete = None;
        }
        if let Some(req) = send {
            self.send(req.clone(), Kind::Confirmable(req));
        }
    }

    pub fn confirm_dialog(&mut self, ctx: &egui::Context) {
        let Some(log) = &mut self.log else { return };
        let Some(c) = &log.confirm else { return };
        let mut answer = None;
        egui::Modal::new(Id::unique("confirm")).show(ctx, |ui| {
            ui.set_max_width(420.0);
            ui.heading(tr!("confirm-title"));
            ui.label(&c.message);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(tr!("button-confirm")).clicked() {
                    answer = Some(true);
                }
                if ui.button(tr!("button-cancel")).clicked() {
                    answer = Some(false);
                }
            });
        });
        match answer {
            Some(true) => {
                let req = log.confirm.take().expect("otwarte okno").request;
                self.send(req.clone(), Kind::Confirmable(req));
            }
            Some(false) => {
                // Rezygnacja: profil i QSO pozostają bez zmian.
                log.confirm = None;
            }
            None => {}
        }
    }

    // ---- Wpis QSO (qso-logging) -----------------------------------------------------

    pub fn entry_panel(&mut self, ui: &mut egui::Ui) {
        let mut choose_profile = None;
        let mut show_profiles = false;
        let mut submit = false;
        {
            let Some(log) = &mut self.log else { return };
            let active = log.session.active_profile();
            let profile_station = log.active_profile().map(|p| p.station.clone()).unwrap_or_default();

            // Szybki wybór aktywnego Profilu QSO (qso-entry).
            ui.horizontal(|ui| {
                let lbl = ui.label(tr!("entry-profile"));
                let current = log.active_profile().map_or_else(|| tr!("entry-no-profile"), |p| p.name.clone());
                egui::ComboBox::from_id_salt("entry_profile")
                    .selected_text(current)
                    .width(220.0)
                    .show_ui(ui, |ui| {
                        for p in &log.profiles {
                            if ui.selectable_label(active == Some(p.id), &p.name).clicked() && active != Some(p.id) {
                                choose_profile = Some(p.id);
                            }
                        }
                    })
                    .response
                    .labelled_by(lbl.id);
                if active.is_none() {
                    ui.colored_label(ui.visuals().warn_fg_color, tr!("entry-no-profile-hint"));
                    if ui.button(tr!("entry-choose-profile")).clicked() {
                        show_profiles = true;
                    }
                }
            });

            let e = &mut log.entry;
            let mut fields = Vec::new();
            // Dwa stałe wiersze pól łączności; kolejność Tab: od znaku do lokatora.
            ui.horizontal(|ui| {
                let lbl = ui.label(field_label(hlog_core::field::CALL));
                let call = ui
                    .add(egui::TextEdit::singleline(&mut e.call).desired_width(110.0).char_limit(15))
                    .labelled_by(lbl.id);
                if e.focus_call {
                    call.request_focus();
                    e.focus_call = false;
                }
                fields.push(call);
                for (label, text, width) in [
                    (tr!("entry-freq"), &mut e.freq_khz, 80.0),
                    (field_label("band"), &mut e.band, 50.0),
                    (field_label(hlog_core::field::MODE), &mut e.mode, 50.0),
                ] {
                    fields.push(labelled_edit(ui, &label, text, width));
                }
            });
            ui.horizontal(|ui| {
                for (label, text, width) in [
                    (tr!("entry-rst-sent"), &mut e.rst_sent, 40.0),
                    (tr!("entry-rst-rcvd"), &mut e.rst_rcvd, 40.0),
                    (field_label(hlog_core::field::GRID), &mut e.grid, 80.0),
                ] {
                    fields.push(labelled_edit(ui, &label, text, width));
                }
                if ui.button(tr!("entry-save")).clicked() {
                    submit = true;
                }
            });
            ui.collapsing(tr!("entry-station"), |ui| {
                ui.label(RichText::new(tr!("entry-station-hint")).small());
                // Pola danych stacji na całą szerokość okna. Każdy wiersz ma stałą kolumnę nazwy,
                // a pole zajmuje resztę wiersza (bez `Grid`, którego kolumny poszerzałyby okno).
                for f in STATION_FIELDS {
                    let text = e.overrides.get_mut(f.column).expect("pole z listy");
                    let overridden = !text.trim().is_empty();
                    let hint = format_value(profile_station.get(f.column));
                    fields.push(station_field_line(ui, f, text, overridden, &hint));
                }
            });
            // Enter w polu jednowierszowym zdejmuje z niego fokus, więc sprawdzamy utratę fokusu
            // razem z klawiszem, a nie bieżący fokus.
            if ui.input(|i| i.key_pressed(Key::Enter)) && fields.iter().any(|r| r.lost_focus()) {
                submit = true;
            }
            if fields.iter().any(|r| r.has_focus() || r.lost_focus())
                && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
            {
                e.clear_contact();
            }
        }
        if let Some(id) = choose_profile {
            self.send(Request::SetActiveProfile { id }, Kind::Session);
        }
        if show_profiles {
            self.show_profiles_tab();
        }
        if submit {
            self.submit_qso();
        }
    }

    fn submit_qso(&mut self) {
        let Some(log) = &mut self.log else { return };
        let e = &log.entry;
        let result = (|| {
            let overrides = parse_station(STATION_FIELDS.iter().map(|f| (f, &e.overrides[f.column])))?;
            Ok::<_, String>(NewQso {
                call: e.call.clone(),
                freq_hz: parse_khz(&e.freq_khz)?,
                band: Some(e.band.clone()),
                mode: e.mode.clone(),
                rst_sent: Some(e.rst_sent.clone()),
                rst_rcvd: Some(e.rst_rcvd.clone()),
                grid: Some(e.grid.clone()),
                overrides,
            })
        })();
        match result {
            Ok(q) => self.send(Request::SaveQso(q), Kind::QsoSaved),
            Err(msg) => self.error(msg),
        }
    }

    // ---- Tabela QSO -------------------------------------------------------------------

    /// Tabela QSO; `call` ogranicza ją do łączności z tym znakiem (Last QSO).
    pub fn qso_table(&mut self, ui: &mut egui::Ui, call: Option<&str>) {
        let Some(log) = &mut self.log else { return };
        let rows: Vec<usize> = match call {
            None => (0..log.qsos.len()).collect(),
            Some(c) => (0..log.qsos.len()).filter(|&i| log.qsos[i].call == c).rev().collect(),
        };
        let mut clicked = None;
        let cols = [
            tr!("col-time-utc"),
            field_label(hlog_core::field::CALL),
            tr!("col-khz"),
            field_label("band"),
            field_label(hlog_core::field::MODE),
            tr!("col-rst-sent"),
            tr!("col-rst-rcvd"),
            tr!("col-operator"),
            field_label("station_call"),
            field_label("my_grid"),
            tr!("col-sota"),
            tr!("col-pota"),
        ];
        let mut table = TableBuilder::new(ui)
            .id_salt(if call.is_some() { "last_qso_table" } else { "log_table" })
            .striped(true)
            .stick_to_bottom(call.is_none())
            .sense(egui::Sense::click())
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center));
        for (i, _) in cols.iter().enumerate() {
            // Minimalne szerokości: w podoknie egui tabela startuje z najmniejszych możliwych kolumn.
            table = table.column(if i == 0 {
                Column::initial(150.0).at_least(140.0)
            } else {
                Column::initial(80.0).at_least(60.0).resizable(true)
            });
        }
        table
            .header(20.0, |mut header| {
                for c in cols {
                    header.col(|ui| {
                        ui.add(egui::Label::new(RichText::new(c).strong()).selectable(false));
                    });
                }
            })
            .body(|body| {
                body.rows(18.0, rows.len(), |mut row| {
                    let q = &log.qsos[rows[row.index()]];
                    row.set_selected(log.selected == Some(q.id));
                    let station = |c: &str| {
                        let v = format_value(q.station.get(c));
                        if q.is_overridden(c) { RichText::new(v).color(OVERRIDDEN) } else { RichText::new(v) }
                    };
                    let cells = [
                        RichText::new(&q.qso_time),
                        RichText::new(&q.call).strong(),
                        RichText::new(format_khz(q.freq_hz)),
                        RichText::new(q.band.as_deref().unwrap_or_default()),
                        RichText::new(&q.mode),
                        RichText::new(q.rst_sent.as_deref().unwrap_or_default()),
                        RichText::new(q.rst_rcvd.as_deref().unwrap_or_default()),
                        RichText::new(q.operator.as_deref().unwrap_or_default()),
                        station("station_call"),
                        station("my_grid"),
                        station("my_sota_ref"),
                        station("my_pota_ref"),
                    ];
                    for c in cells {
                        row.col(|ui| {
                            // Bez zaznaczania tekstu: kliknięcie i najechanie trafiają do całego wiersza.
                            ui.add(egui::Label::new(c).selectable(false).truncate());
                        });
                    }
                    if row.response().clicked() {
                        clicked = Some(q.id);
                    }
                });
            });
        if let Some(id) = clicked {
            log.selected = Some(id);
        }
    }

    // ---- Podgląd wybranego QSO ----------------------------------------------------

    pub fn qso_preview(&mut self, ui: &mut egui::Ui) {
        let Some(log) = &mut self.log else { return };
        ui.heading(tr!("preview-title"));
        let Some(q) = log.selected.and_then(|id| log.qsos.iter().find(|q| q.id == id)).cloned() else {
            ui.label(tr!("preview-select"));
            return;
        };
        if log.preview_for != Some(q.id) {
            for f in STATION_FIELDS {
                log.preview.insert(f.column, format_value(q.station.get(f.column)));
            }
            log.preview_for = Some(q.id);
        }
        egui::Grid::new("preview_qso").num_columns(2).show(ui, |ui| {
            for (k, v) in [
                (field_label(hlog_core::field::CALL), q.call.clone()),
                (tr!("col-time-utc"), q.qso_time.clone()),
                (tr!("preview-freq"), format_khz(q.freq_hz)),
                (field_label("band"), q.band.clone().unwrap_or_default()),
                (field_label(hlog_core::field::MODE), q.mode.clone()),
                (tr!("preview-rst"), format!("{} / {}", q.rst_sent.as_deref().unwrap_or("—"), q.rst_rcvd.as_deref().unwrap_or("—"))),
                (tr!("col-operator"), q.operator.clone().unwrap_or_else(|| tr!("value-none"))),
                (tr!("preview-profile"), q.profile_id.map_or_else(|| tr!("preview-profile-deleted"), |id| log.profile_name(id))),
            ] {
                ui.label(k);
                ui.label(v);
                ui.end_row();
            }
        });
        ui.separator();
        ui.label(RichText::new(tr!("preview-station")).small().weak());
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr!("preview-overridden")).small().color(OVERRIDDEN));
            ui.label(RichText::new(tr!("preview-inherited")).small());
        });
        let mut send = None;
        let mut parse_error = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("preview_station").num_columns(3).show(ui, |ui| {
                for f in STATION_FIELDS {
                    let overridden = q.is_overridden(f.column);
                    let text = log.preview.get_mut(f.column).expect("pole z listy");
                    let mut undo = false;
                    let resp = station_field_row(ui, f, text, overridden, "", |_| undo = true);
                    ui.end_row();
                    if undo && q.profile_id.is_some() {
                        send = Some(Request::ClearQsoOverride { id: q.id, column: f.column.to_owned() });
                    }
                    let changed = *text != format_value(q.station.get(f.column));
                    if resp.lost_focus() && changed {
                        send = Some(match parse_value(f, text) {
                            Ok(Some(value)) => Request::SetQsoOverride { id: q.id, column: f.column.to_owned(), value },
                            Ok(None) => Request::ClearQsoOverride { id: q.id, column: f.column.to_owned() },
                            Err(msg) => {
                                *text = format_value(q.station.get(f.column));
                                parse_error = Some(msg);
                                continue;
                            }
                        });
                    }
                }
            });
        });
        if let Some(msg) = parse_error {
            self.error(msg);
        }
        if let Some(req) = send {
            self.send(req, Kind::QsoUpdated);
        }
    }

    // ---- Okno operatora (operator-session, design.md D6) ---------------------------------

    pub fn operator_modal(&mut self, ctx: &egui::Context) {
        let Some(log) = &mut self.log else { return };
        if !log.session.operator_pending() {
            return;
        }
        let mut choice: Option<Option<String>> = None;
        // Modal egui zgłasza Esc i kliknięcie obok przez should_close(); ignorujemy to,
        // bo okna nie można zamknąć bez jawnego wyboru.
        let _ = egui::Modal::new(Id::unique("operator")).show(ctx, |ui| {
            ui.set_min_width(280.0);
            ui.heading(tr!("operator-title"));
            let current = log.session.operator().map_or_else(|| tr!("value-none"), str::to_owned);
            ui.label(tr!("operator-current", operator = current));
            ui.add_space(6.0);
            for op in &log.operators {
                if ui.button(op).clicked() {
                    choice = Some(Some(op.clone()));
                }
            }
            if log.session.allows_no_operator() && ui.button(tr!("operator-none")).clicked() {
                choice = Some(None);
            }
            ui.separator();
            ui.horizontal(|ui| {
                let lbl = ui.label(tr!("operator-new-call"));
                let r = ui
                    .add(egui::TextEdit::singleline(&mut log.new_operator).desired_width(110.0).hint_text(tr!("operator-hint")))
                    .labelled_by(lbl.id);
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                let ok = !log.new_operator.trim().is_empty();
                if (ui.add_enabled(ok, egui::Button::new(tr!("operator-choose"))).clicked() || enter) && ok {
                    choice = Some(Some(std::mem::take(&mut log.new_operator)));
                }
                if log.operators.is_empty() && !r.has_focus() {
                    r.request_focus();
                }
            });
            if log.session.multi_op() {
                ui.label(RichText::new(tr!("operator-multi-op-required")).small().weak());
            }
        });
        if let Some(call) = choice {
            self.send(Request::ChooseOperator(call), Kind::Session);
            self.send(Request::KnownOperators, Kind::Load);
        }
    }
}

/// Wiersz pola stacji: etykieta (kolor = nadpisane), pole edycji z podpowiedzią
/// wartości dziedziczonej i przycisk cofnięcia nadpisania.
/// Szerokość kolumny nazw pól danych stacji w oknie New QSO.
const STATION_LABEL_WIDTH: f32 = 190.0;
/// Miejsce na przycisk cofnięcia nadpisania na końcu wiersza.
const UNDO_WIDTH: f32 = 28.0;

/// Wiersz pola danych stacji w oknie New QSO: nazwa, pole na resztę szerokości, cofnięcie.
fn station_field_line(
    ui: &mut egui::Ui,
    f: &StationField,
    text: &mut String,
    overridden: bool,
    inherited_hint: &str,
) -> egui::Response {
    ui.horizontal(|ui| {
        let height = ui.spacing().interact_size.y;
        let label = ui
            .allocate_ui_with_layout(
                egui::vec2(STATION_LABEL_WIDTH, height),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.set_min_width(STATION_LABEL_WIDTH);
                    if overridden {
                        ui.label(RichText::new(format!("● {}", field_label(f.column))).color(OVERRIDDEN))
                            .on_hover_text(tr!("field-overridden-hint"))
                    } else {
                        ui.label(field_label(f.column)).on_hover_text(tr!("field-inherited-hint"))
                    }
                },
            )
            .inner;
        let width = (ui.available_width() - UNDO_WIDTH).max(120.0);
        let resp = ui
            .add_sized([width, height], egui::TextEdit::singleline(text).hint_text(inherited_hint))
            .labelled_by(label.id);
        if overridden && ui.small_button("↺").on_hover_text(tr!("field-undo")).clicked() {
            text.clear();
        }
        resp
    })
    .inner
}

fn station_field_row(
    ui: &mut egui::Ui,
    f: &StationField,
    text: &mut String,
    overridden: bool,
    inherited_hint: &str,
    on_undo: impl FnOnce(&mut String),
) -> egui::Response {
    let label = if overridden {
        ui.label(RichText::new(format!("● {}", field_label(f.column))).color(OVERRIDDEN))
            .on_hover_text(tr!("field-overridden-hint"))
    } else {
        ui.label(field_label(f.column)).on_hover_text(tr!("field-inherited-hint"))
    };
    // W `Grid` komórka startuje z minimalną szerokością kolumny, a `desired_width`
    // jej nie poszerza: rozmiar pola trzeba wymusić.
    let height = ui.spacing().interact_size.y;
    let resp = ui
        .add_sized([150.0, height], egui::TextEdit::singleline(text).hint_text(inherited_hint))
        .labelled_by(label.id);
    if overridden {
        if ui.small_button("↺").on_hover_text(tr!("field-undo")).clicked() {
            on_undo(text);
        }
    } else {
        ui.label("");
    }
    resp
}
