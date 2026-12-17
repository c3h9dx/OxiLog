//! Widoki aplikacji.

use eframe::egui;
use egui::{Color32, Id, Key, KeyboardShortcut, Modifiers, RichText};
use egui_extras::{Column, TableBuilder};
use hlog_core::station_fields::{STATION_FIELDS, StationField};
use hlog_core::{Backend, Confirm, DeleteMode, NewQso, Request};

use crate::app::{App, DeleteDialog, Kind, ProfileEditor};
use crate::fields::{format_khz, format_value, parse_khz, parse_station, parse_value};

/// Kolor oznaczający pole nadpisane w QSO.
const OVERRIDDEN: Color32 = Color32::from_rgb(230, 140, 20);

pub const CHANGE_OPERATOR: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);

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

fn file_filter(d: rfd::FileDialog) -> rfd::FileDialog {
    d.add_filter("Log HLog (SQLite)", &["hlog", "sqlite"])
}

impl App {
    // ---- Menu w oknie i pasek stanu ---------------------------------------------

    pub fn menu_bar(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("Log", |ui| {
                if ui.button("Nowy log…").clicked() {
                    ui.close();
                    self.send(Request::CloseLog, Kind::Close);
                    self.start.backend = None;
                }
                if ui.button("Otwórz log…").clicked() {
                    ui.close();
                    if let Some(path) = file_filter(rfd::FileDialog::new()).pick_file() {
                        self.open_log(path);
                    }
                }
                let open = self.log.is_some();
                if ui.add_enabled(open, egui::Button::new("Informacje o logu")).clicked() {
                    ui.close();
                    if let Some(log) = &mut self.log {
                        log.show_info = true;
                    }
                }
                if ui.add_enabled(open, egui::Button::new("Zamknij log")).clicked() {
                    ui.close();
                    self.send(Request::CloseLog, Kind::Close);
                }
            });
            ui.menu_button("Operator", |ui| {
                let shortcut = ui.ctx().format_shortcut(&CHANGE_OPERATOR);
                if ui
                    .add_enabled(self.log.is_some(), egui::Button::new("Zmień operatora…").shortcut_text(shortcut))
                    .clicked()
                {
                    ui.close();
                    self.request_operator_change();
                }
            });
            if ui.button("Ustawienia").clicked() {
                self.show_settings = true;
            }
        });
    }

    pub fn status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if let Some(log) = &self.log {
                ui.label(format!("Backend: {}", log.info.backend.label()));
                ui.separator();
                let profile = log.active_profile().map_or("— brak —".to_owned(), |p| p.name.clone());
                ui.label(format!("Profil QSO: {profile}"));
                ui.separator();
                ui.label(format!("Operator: {}", log.session.operator().unwrap_or("— brak —")));
                if log.session.multi_op() {
                    ui.label(RichText::new("multi-op").strong());
                }
                ui.separator();
                ui.label(format!("QSO: {}", log.qsos.len()));
                ui.separator();
            }
            if let Some((msg, err)) = &self.status {
                let color = if *err { ui.visuals().error_fg_color } else { ui.visuals().text_color() };
                ui.label(RichText::new(msg).color(color));
            }
        });
    }

    pub fn settings_window(&mut self, ctx: &egui::Context) {
        let mut open = self.show_settings;
        egui::Window::new("Ustawienia").open(&mut open).pivot(egui::Align2::CENTER_CENTER).default_pos(ctx.content_rect().center()).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label("Ustawienia tej kopii programu (nie są zapisywane w logu).");
            if ui.checkbox(&mut self.settings.multi_op, "Multi-op: wymagaj wyboru operatora").changed() {
                let on = self.settings.multi_op;
                if self.log.is_some() {
                    self.send(Request::SetMultiOp(on), Kind::Session);
                }
            }
        });
        self.show_settings = open;
    }

    // ---- Ekran startowy (log-storage) ---------------------------------------------

    pub fn start_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading("HLog");
        ui.add_space(12.0);
        ui.group(|ui| {
            ui.strong("Nowy log");
            ui.label("Wybierz backend logu. Backendu nie można później zmienić.");
            ui.radio_value(&mut self.start.backend, Some(Backend::Sqlite), Backend::Sqlite.label());
            ui.add_enabled(false, egui::RadioButton::new(false, Backend::Postgres.label()))
                .on_disabled_hover_text("Dostępny w kolejnej wersji programu.");
            let chosen = self.start.backend;
            if ui.add_enabled(chosen.is_some(), egui::Button::new("Utwórz log…")).clicked()
                && let Some(path) = file_filter(rfd::FileDialog::new()).set_file_name("log.hlog").save_file() {
                    // Okno zapisu pyta o nadpisanie, ale rdzeń i tak nie nadpisze istniejącego pliku.
                    self.create_log(path);
                }
        });
        ui.add_space(12.0);
        ui.group(|ui| {
            ui.strong("Istniejący log");
            if ui.button("Otwórz log…").clicked()
                && let Some(path) = file_filter(rfd::FileDialog::new()).pick_file() {
                    self.open_log(path);
                }
            if let Some(last) = self.settings.last_log.clone()
                && ui.button(format!("Otwórz ostatni: {}", last.display())).clicked() {
                    self.open_log(last);
                }
        });
    }

    pub fn log_info_window(&mut self, ctx: &egui::Context) {
        let Some(log) = &mut self.log else { return };
        let mut open = log.show_info;
        egui::Window::new("Informacje o logu").open(&mut open).pivot(egui::Align2::CENTER_CENTER).default_pos(ctx.content_rect().center()).collapsible(false).show(ctx, |ui| {
            egui::Grid::new("log_info").num_columns(2).show(ui, |ui| {
                ui.label("Backend:");
                // Tylko informacja: backendu logu nie można zmienić (log-storage).
                ui.label(log.info.backend.label());
                ui.end_row();
                ui.label("Plik:");
                ui.label(log.info.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default());
                ui.end_row();
                ui.label("Utworzony:");
                ui.label(&log.info.created_at);
                ui.end_row();
                ui.label("Identyfikator:");
                ui.label(log.info.log_id.to_string());
                ui.end_row();
            });
        });
        log.show_info = open;
    }

    // ---- Profile QSO (qso-profiles) -------------------------------------------------

    pub fn profiles_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Profile QSO");
        if ui.button("Nowy Profil QSO…").clicked()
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
                    let name = format!("Aktywny Profil QSO: {}", p.name);
                    ui.ctx().accesskit_node_builder(radio.id, |node| node.set_label(name.as_str()));
                    if radio.on_hover_text("Aktywny Profil QSO").clicked() {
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
                        ui.label("🔒").on_hover_text("Profil zablokowany");
                    }
                });
                ui.label(RichText::new(p.station.text("station_call").unwrap_or_default()).small().weak());
            }
        });
        if log.profiles.is_empty() {
            ui.label("Utwórz pierwszy Profil QSO, żeby zapisywać QSO.");
        } else if active.is_none() {
            ui.colored_label(ui.visuals().warn_fg_color, "Wybierz aktywny Profil QSO.");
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
        let title = if ed.id.is_some() { "Profil QSO" } else { "Nowy Profil QSO" };
        let mut open = true;
        let mut send: Option<(Request, Kind)> = None;
        let mut delete: Option<DeleteDialog> = None;
        egui::Window::new(title).id(Id::unique("profile_editor")).open(&mut open).pivot(egui::Align2::CENTER_CENTER).default_pos(ctx.content_rect().center()).default_width(420.0).show(ctx, |ui| {
            if ed.locked {
                ui.colored_label(ui.visuals().warn_fg_color, "🔒 Profil zablokowany: pola są tylko do odczytu.");
            }
            ui.add_enabled_ui(!ed.locked, |ui| {
                egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                    egui::Grid::new("profile_fields").num_columns(2).striped(true).show(ui, |ui| {
                        labelled_edit(ui, "Nazwa *", &mut ed.name, 240.0);
                        ui.end_row();
                        for f in STATION_FIELDS {
                            let label = if f.column == "station_call" { format!("{} *", f.label) } else { f.label.to_owned() };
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
                if ui.add_enabled(!ed.locked, egui::Button::new("Zapisz")).clicked() {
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
                    let lock_text = if ed.locked { "Zdejmij blokadę" } else { "Zablokuj" };
                    if ui.button(lock_text).clicked() {
                        ed.locked = !ed.locked;
                        send = Some((Request::SetProfileLocked { id, locked: ed.locked }, Kind::Load));
                    }
                    if ui.add_enabled(!ed.locked, egui::Button::new("Przywróć dane z profilu w QSO…")).clicked() {
                        let req = Request::RestoreProfileData { id, confirm: Confirm::No };
                        send = Some((req.clone(), Kind::Confirmable(req)));
                    }
                    if ui.add_enabled(!ed.locked, egui::Button::new("Usuń profil…")).clicked() {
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
            ui.heading(format!("Usuń Profil QSO „{}”", d.name));
            match d.qso_count {
                None => ui.spinner(),
                Some(n) => ui.label(format!("Z profilem jest powiązanych {n} QSO.")),
            };
            ui.add_space(8.0);
            if ui.button("Usuń profil razem z jego QSO…").clicked() {
                let req = Request::DeleteProfile { id: d.id, mode: DeleteMode::WithQsos, confirm: Confirm::No };
                send = Some(req);
            }
            if ui.button("Usuń profil, zachowaj QSO z jego danymi stacji").clicked() {
                let req = Request::DeleteProfile { id: d.id, mode: DeleteMode::KeepQsos, confirm: Confirm::No };
                send = Some(req);
            }
            if ui.button("Anuluj").clicked() {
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
            ui.heading("Potwierdź zmianę");
            ui.label(&c.message);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Potwierdź").clicked() {
                    answer = Some(true);
                }
                if ui.button("Anuluj").clicked() {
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
        let Some(log) = &mut self.log else { return };
        let profile_station = log.active_profile().map(|p| p.station.clone()).unwrap_or_default();
        let e = &mut log.entry;
        let mut submit = false;
        ui.horizontal(|ui| {
            let lbl = ui.label("Znak");
            let call = ui
                .add(egui::TextEdit::singleline(&mut e.call).desired_width(110.0).char_limit(15))
                .labelled_by(lbl.id);
            if e.focus_call {
                call.request_focus();
                e.focus_call = false;
            }
            for (label, text, width) in [
                ("Częst. [kHz]", &mut e.freq_khz, 80.0),
                ("Pasmo", &mut e.band, 50.0),
                ("Emisja", &mut e.mode, 50.0),
                ("RST nad.", &mut e.rst_sent, 40.0),
                ("RST odb.", &mut e.rst_rcvd, 40.0),
            ] {
                labelled_edit(ui, label, text, width);
            }
            if ui.button("Zapisz (Enter)").clicked() {
                submit = true;
            }
        });
        if ui.input(|i| i.key_pressed(Key::Enter)) && ui.memory(|m| m.focused().is_some()) {
            submit = true;
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            e.call.clear();
            e.rst_sent.clear();
            e.rst_rcvd.clear();
            e.focus_call = true;
        }
        ui.collapsing("Dane stacji w tym QSO", |ui| {
            ui.label(
                RichText::new("Puste pole dziedziczy wartość z aktywnego Profilu QSO (szary tekst). Wpisana wartość nadpisuje ją tylko w tym QSO.")
                    .small(),
            );
            egui::Grid::new("entry_station").num_columns(3).show(ui, |ui| {
                for f in STATION_FIELDS {
                    let text = e.overrides.get_mut(f.column).expect("pole z listy");
                    let overridden = !text.trim().is_empty();
                    station_field_row(ui, f, text, overridden, &format_value(profile_station.get(f.column)), |t| t.clear());
                    ui.end_row();
                }
            });
        });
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
                overrides,
            })
        })();
        match result {
            Ok(q) => self.send(Request::SaveQso(q), Kind::QsoSaved),
            Err(msg) => self.error(msg),
        }
    }

    // ---- Tabela QSO -------------------------------------------------------------------

    pub fn qso_table(&mut self, ui: &mut egui::Ui) {
        let Some(log) = &mut self.log else { return };
        let mut clicked = None;
        let cols = ["Czas UTC", "Znak", "kHz", "Pasmo", "Emisja", "RST n.", "RST o.", "Operator", "Znak stacji", "Lokator", "SOTA", "POTA"];
        let mut table = TableBuilder::new(ui)
            .striped(true)
            .stick_to_bottom(true)
            .sense(egui::Sense::click())
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center));
        for (i, _) in cols.iter().enumerate() {
            table = table.column(if i == 0 { Column::initial(150.0) } else { Column::initial(80.0).resizable(true) });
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
                body.rows(18.0, log.qsos.len(), |mut row| {
                    let q = &log.qsos[row.index()];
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
        ui.heading("Podgląd QSO");
        let Some(q) = log.selected.and_then(|id| log.qsos.iter().find(|q| q.id == id)).cloned() else {
            ui.label("Wybierz QSO w tabeli.");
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
                ("Znak", q.call.clone()),
                ("Czas UTC", q.qso_time.clone()),
                ("Częstotliwość [kHz]", format_khz(q.freq_hz)),
                ("Pasmo", q.band.clone().unwrap_or_default()),
                ("Emisja", q.mode.clone()),
                ("RST", format!("{} / {}", q.rst_sent.as_deref().unwrap_or("—"), q.rst_rcvd.as_deref().unwrap_or("—"))),
                ("Operator", q.operator.clone().unwrap_or_else(|| "— brak —".into())),
                ("Profil QSO", q.profile_id.map_or("— brak (profil usunięty) —".into(), |id| log.profile_name(id))),
            ] {
                ui.label(k);
                ui.label(v);
                ui.end_row();
            }
        });
        ui.separator();
        ui.label(RichText::new("Dane stacji: ").small().weak());
        ui.horizontal(|ui| {
            ui.label(RichText::new("● nadpisane w tym QSO").small().color(OVERRIDDEN));
            ui.label(RichText::new("dziedziczone z profilu").small());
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
            ui.heading("Wybierz operatora");
            ui.label(format!("Obecnie: {}", log.session.operator().unwrap_or("— brak —")));
            ui.add_space(6.0);
            for op in &log.operators {
                if ui.button(op).clicked() {
                    choice = Some(Some(op.clone()));
                }
            }
            if log.session.allows_no_operator() && ui.button("Brak operatora").clicked() {
                choice = Some(None);
            }
            ui.separator();
            ui.horizontal(|ui| {
                let lbl = ui.label("Nowy znak:");
                let r = ui
                    .add(egui::TextEdit::singleline(&mut log.new_operator).desired_width(110.0).hint_text("np. SP9XYZ"))
                    .labelled_by(lbl.id);
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                let ok = !log.new_operator.trim().is_empty();
                if (ui.add_enabled(ok, egui::Button::new("Wybierz")).clicked() || enter) && ok {
                    choice = Some(Some(std::mem::take(&mut log.new_operator)));
                }
                if log.operators.is_empty() && !r.has_focus() {
                    r.request_focus();
                }
            });
            if log.session.multi_op() {
                ui.label(RichText::new("Multi-op: operator jest wymagany.").small().weak());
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
fn station_field_row(
    ui: &mut egui::Ui,
    f: &StationField,
    text: &mut String,
    overridden: bool,
    inherited_hint: &str,
    on_undo: impl FnOnce(&mut String),
) -> egui::Response {
    let label = if overridden {
        ui.label(RichText::new(format!("● {}", f.label)).color(OVERRIDDEN))
            .on_hover_text("Wartość nadpisana w tym QSO")
    } else {
        ui.label(f.label).on_hover_text("Wartość dziedziczona z Profilu QSO")
    };
    // W `Grid` komórka startuje z minimalną szerokością kolumny, a `desired_width`
    // jej nie poszerza: rozmiar pola trzeba wymusić.
    let height = ui.spacing().interact_size.y;
    let resp = ui
        .add_sized([150.0, height], egui::TextEdit::singleline(text).hint_text(inherited_hint))
        .labelled_by(label.id);
    if overridden {
        if ui.small_button("↺").on_hover_text("Cofnij nadpisanie (dziedzicz z profilu)").clicked() {
            on_undo(text);
        }
    } else {
        ui.label("");
    }
    resp
}
