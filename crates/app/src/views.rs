//! Widoki aplikacji.

use eframe::egui;
use egui::{Color32, Id, Key, KeyboardShortcut, Modifiers, RichText};
use egui_extras::{Column, TableBuilder};
use hlog_core::station_fields::{STATION_FIELDS, StationField};
use hlog_core::{Backend, Confirm, DeleteMode, NewQso, QsoEdit, Request};

use crate::app::{App, Command, DeleteDialog, Kind, ProfileEditor, SettingsTab};
use crate::listview::{self, SortColumn};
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
                ui.label(tr!("status-qso-count", count = log.rows.len()));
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
        if let Some(reason) = &self.start.reason {
            ui.add_space(6.0);
            ui.label(RichText::new(reason).color(ui.visuals().warn_fg_color));
        }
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
            // Przycisk tylko dla istniejącego pliku: brak pliku opisuje komunikat nad ekranem.
            if let Some(last) = self.settings.last_log.clone().filter(|p| p.is_file())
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

    /// Tabela QSO okna Log (`last == false`) albo Last QSO (`last == true`).
    pub fn qso_table(&mut self, ui: &mut egui::Ui, last: bool) {
        let Some(log) = &mut self.log else { return };
        let idx = if last {
            let call = log.entry.call.trim().to_uppercase();
            match log.last.take() {
                Some((c, v)) if c == call => (c, v),
                _ => {
                    let v = listview::last_qso(&log.rows, &call);
                    (call, v)
                }
            }
            .1
        } else {
            log.view.take().unwrap_or_else(|| listview::view(&log.rows, &log.filter, log.sort))
        };
        let mut clicked = None;
        let mut double = None;
        let mut sort_by = None;
        let cols: [(String, SortColumn); 12] = [
            (tr!("col-time-utc"), SortColumn::Time),
            (field_label(hlog_core::field::CALL), SortColumn::Call),
            (tr!("col-khz"), SortColumn::Freq),
            (field_label("band"), SortColumn::Band),
            (field_label(hlog_core::field::MODE), SortColumn::Mode),
            (tr!("col-rst-sent"), SortColumn::RstSent),
            (tr!("col-rst-rcvd"), SortColumn::RstRcvd),
            (tr!("col-grid"), SortColumn::Grid),
            (tr!("col-operator"), SortColumn::Operator),
            (field_label("station_call"), SortColumn::StationCall),
            (tr!("col-my-grid"), SortColumn::MyGrid),
            (tr!("col-profile"), SortColumn::Profile),
        ];
        let mut table = TableBuilder::new(ui)
            .id_salt(if last { "last_qso_table" } else { "log_table" })
            .striped(true)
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
        let sort = log.sort;
        let none = tr!("value-none");
        table
            .header(20.0, |mut header| {
                for (name, col) in &cols {
                    header.col(|ui| {
                        if last {
                            ui.add(egui::Label::new(RichText::new(name).strong()).selectable(false));
                            return;
                        }
                        let text = if sort.column == *col {
                            format!("{name} {}", if sort.ascending { "▲" } else { "▼" })
                        } else {
                            name.clone()
                        };
                        let r = ui
                            .add(egui::Button::new(RichText::new(text).strong()).frame(false))
                            .on_hover_text(tr!("col-sort-hint"));
                        if r.clicked() {
                            sort_by = Some(*col);
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(18.0, idx.len(), |mut row| {
                    let q = &log.rows[idx[row.index()]];
                    row.set_selected(log.selected == Some(q.id));
                    let opt = |v: &Option<String>| RichText::new(v.as_deref().unwrap_or_default());
                    let station = |v: &Option<String>, column: &str| {
                        let t = opt(v);
                        if q.is_overridden(column) { t.color(OVERRIDDEN) } else { t }
                    };
                    let cells = [
                        RichText::new(&q.qso_time),
                        RichText::new(&q.call).strong(),
                        RichText::new(format_khz(q.freq_hz)),
                        opt(&q.band),
                        RichText::new(&q.mode),
                        opt(&q.rst_sent),
                        opt(&q.rst_rcvd),
                        opt(&q.grid),
                        opt(&q.operator),
                        station(&q.station_call, "station_call"),
                        station(&q.my_grid, "my_grid"),
                        RichText::new(q.profile_name.as_deref().unwrap_or(&none)),
                    ];
                    for c in cells {
                        row.col(|ui| {
                            // Bez zaznaczania tekstu: kliknięcie i najechanie trafiają do całego wiersza.
                            ui.add(egui::Label::new(c).selectable(false).truncate());
                        });
                    }
                    let r = row.response();
                    if r.clicked() {
                        clicked = Some(q.id);
                    }
                    if r.double_clicked() {
                        double = Some(q.id);
                    }
                });
            });
        if last {
            log.last = Some((log.entry.call.trim().to_uppercase(), idx));
        } else if let Some(col) = sort_by {
            log.sort.click(col);
        } else {
            log.view = Some(idx);
        }
        if let Some(id) = clicked {
            log.selected = Some(id);
        }
        if let Some(id) = double {
            self.open_edit(id);
        }
    }

    /// Wyszukiwanie, filtry i liczba QSO okna Log (log-view).
    pub fn log_filters(&mut self, ui: &mut egui::Ui) {
        let Some(log) = &mut self.log else { return };
        let before = log.filter.clone();
        let all = tr!("filter-all");
        ui.horizontal_wrapped(|ui| {
            let lbl = ui.label(tr!("filter-search"));
            ui.add(egui::TextEdit::singleline(&mut log.filter.search).desired_width(100.0).hint_text(tr!("filter-search-hint")))
                .labelled_by(lbl.id);
            let combo = |ui: &mut egui::Ui, id: &str, label: String, value: &mut Option<String>, options: Vec<String>| {
                ui.horizontal(|ui| {
                    let lbl = ui.label(label);
                    egui::ComboBox::from_id_salt(id)
                        .selected_text(value.clone().unwrap_or_else(|| all.clone()))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(value, None, &all);
                            for o in options {
                                ui.selectable_value(value, Some(o.clone()), o);
                            }
                        })
                        .response
                        .labelled_by(lbl.id);
                });
            };
            combo(ui, "filter_band", field_label("band"), &mut log.filter.band, listview::distinct(&log.rows, |r| r.band.as_deref()));
            combo(ui, "filter_mode", field_label(hlog_core::field::MODE), &mut log.filter.mode, listview::distinct(&log.rows, |r| Some(r.mode.as_str())));
            ui.horizontal(|ui| {
                let lbl = ui.label(tr!("col-profile"));
                let current = match log.filter.profile {
                    None => all.clone(),
                    Some(None) => tr!("filter-no-profile"),
                    Some(Some(id)) => log.profile_name(id),
                };
                egui::ComboBox::from_id_salt("filter_profile")
                    .selected_text(current)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut log.filter.profile, None, &all);
                        for p in &log.profiles {
                            ui.selectable_value(&mut log.filter.profile, Some(Some(p.id)), &p.name);
                        }
                        ui.selectable_value(&mut log.filter.profile, Some(None), tr!("filter-no-profile"));
                    })
                    .response
                    .labelled_by(lbl.id);
            });
            ui.horizontal(|ui| {
                let lbl = ui.label(tr!("col-operator"));
                let current = match &log.filter.operator {
                    None => all.clone(),
                    Some(None) => tr!("value-none"),
                    Some(Some(op)) => op.clone(),
                };
                let ops = listview::distinct(&log.rows, |r| r.operator.as_deref());
                egui::ComboBox::from_id_salt("filter_operator")
                    .selected_text(current)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut log.filter.operator, None, &all);
                        for op in ops {
                            ui.selectable_value(&mut log.filter.operator, Some(Some(op.clone())), op);
                        }
                        ui.selectable_value(&mut log.filter.operator, Some(None), tr!("value-none"));
                    })
                    .response
                    .labelled_by(lbl.id);
            });
            ui.horizontal(|ui| {
                let lbl = ui.label(tr!("filter-date-from"));
                ui.add(egui::TextEdit::singleline(&mut log.filter.date_from).desired_width(82.0).hint_text(tr!("filter-date-hint")))
                    .labelled_by(lbl.id);
                let lbl = ui.label(tr!("filter-date-to"));
                ui.add(egui::TextEdit::singleline(&mut log.filter.date_to).desired_width(82.0).hint_text(tr!("filter-date-hint")))
                    .labelled_by(lbl.id);
            });
            if ui.add_enabled(!log.filter.is_empty(), egui::Button::new(tr!("filter-clear"))).clicked() {
                log.filter.clear();
            }
        });
        if log.filter != before {
            log.view = None;
        }
        let shown = log.view.as_ref().map(Vec::len);
        let shown = shown.unwrap_or_else(|| {
            let v = listview::view(&log.rows, &log.filter, log.sort);
            let n = v.len();
            log.view = Some(v);
            n
        });
        let mut count = tr!("qso-count", count = shown);
        if !log.filter.is_empty() {
            count = format!("{count} {}", tr!("filter-of-total", total = log.rows.len()));
        }
        ui.label(RichText::new(count).strong());
    }

    // ---- Okno Edycja QSO (log-view) ----------------------------------------------------

    pub fn edit_qso_window(&mut self, ui: &mut egui::Ui) {
        let Some(log) = &mut self.log else { return };
        let Some(edit) = &mut log.edit else {
            self.ws.close(WindowKind::EditQso);
            return;
        };
        let Some(qso) = edit.qso.clone() else {
            match &edit.error {
                Some(err) => ui.colored_label(ui.visuals().error_fg_color, err),
                None => ui.label(tr!("edit-loading")),
            };
            return;
        };
        let mut save = false;
        let mut cancel = false;
        egui::Panel::bottom("edit_buttons").show(ui, |ui| {
            if let Some(err) = &edit.error {
                ui.colored_label(ui.visuals().error_fg_color, err);
            }
            ui.horizontal(|ui| {
                save = ui.button(tr!("edit-save")).clicked();
                cancel = ui.button(tr!("edit-cancel")).clicked();
            });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("edit_contact").num_columns(2).show(ui, |ui| {
                    for (label, text) in [
                        (field_label(hlog_core::field::CALL), &mut edit.call),
                        (field_label(hlog_core::field::QSO_TIME), &mut edit.qso_time),
                        (tr!("entry-freq"), &mut edit.freq_khz),
                        (field_label("band"), &mut edit.band),
                        (field_label(hlog_core::field::MODE), &mut edit.mode),
                        (tr!("entry-rst-sent"), &mut edit.rst_sent),
                        (tr!("entry-rst-rcvd"), &mut edit.rst_rcvd),
                        (field_label(hlog_core::field::GRID), &mut edit.grid),
                    ] {
                        let lbl = ui.label(label);
                        ui.add(egui::TextEdit::singleline(text).desired_width(200.0)).labelled_by(lbl.id);
                        ui.end_row();
                    }
                    let lbl = ui.label(tr!("col-operator"));
                    ui.label(qso.operator.clone().unwrap_or_else(|| tr!("value-none"))).labelled_by(lbl.id);
                    ui.end_row();
                });
                ui.separator();
                ui.label(RichText::new(tr!("edit-station-hint")).small());
                for f in STATION_FIELDS {
                    let text = edit.overrides.get_mut(f.column).expect("pole z listy");
                    let overridden = !text.trim().is_empty();
                    // Pole bez nadpisania pokazuje wartość dziedziczoną z profilu jako podpowiedź.
                    let hint = if qso.is_overridden(f.column) { String::new() } else { format_value(qso.station.get(f.column)) };
                    station_field_line(ui, f, text, overridden, &hint);
                }
            });
        });
        if cancel {
            log.edit = None;
            self.ws.close(WindowKind::EditQso);
            return;
        }
        if !save {
            return;
        }
        let result = (|| {
            let mut ops = Vec::new();
            for f in STATION_FIELDS {
                let text = &edit.overrides[f.column];
                if text.trim() == edit.saved_override(f.column).trim() {
                    continue;
                }
                let column = f.column.to_owned();
                ops.push(match parse_value(f, text)? {
                    Some(value) => Request::SetQsoOverride { id: edit.id, column, value },
                    None => Request::ClearQsoOverride { id: edit.id, column },
                });
            }
            let changes = QsoEdit {
                call: edit.call.clone(),
                qso_time: edit.qso_time.clone(),
                freq_hz: parse_khz(&edit.freq_khz)?,
                band: Some(edit.band.clone()),
                mode: edit.mode.clone(),
                rst_sent: Some(edit.rst_sent.clone()),
                rst_rcvd: Some(edit.rst_rcvd.clone()),
                grid: Some(edit.grid.clone()),
            };
            Ok::<_, String>((changes, ops))
        })();
        match result {
            Ok((changes, ops)) => {
                edit.error = None;
                edit.pending = ops;
                let id = edit.id;
                self.send(Request::EditQso { id, edit: changes }, Kind::EditSaved);
            }
            Err(msg) => edit.error = Some(msg),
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

/// Szerokość kolumny nazw pól danych stacji w oknie New QSO.
const STATION_LABEL_WIDTH: f32 = 190.0;
/// Miejsce na przycisk cofnięcia nadpisania na końcu wiersza.
const UNDO_WIDTH: f32 = 28.0;

/// Wiersz pola danych stacji (New QSO, Edycja QSO): nazwa (kolor = nadpisane), pole na resztę
/// szerokości z podpowiedzią wartości dziedziczonej i przycisk cofnięcia nadpisania.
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

