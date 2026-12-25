use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use oxilog_core::{QsoProfile, Request};
use oxilog_core::contest::{Catalog, ContestQso, ContestState, Definition, Field, SpotMark, StationSide, Summary};
use uuid::Uuid;

use super::App;
use crate::hamlib::{OS, Os};
use crate::settings::{ContestSession, WorkMode};
use crate::state::{ContestField, Effects, Kind};
use crate::ui::contest_field_label;

#[derive(Default)]
pub(crate) struct ContestPicker {
    pub selected: Option<String>,
    pub profile: Option<Uuid>,
    pub new_name: String,
    pub station_call: String,
    pub busy: bool,
    /// Okno „Nowe zawody”: zawsze nowy profil, bez listy istniejących (add-new-contest-command D1).
    pub new_only: bool,
}

pub(crate) struct ActiveContest {
    pub name: String,
    pub definition: Definition,
    pub profile: Uuid,
    pub state: Option<ContestState>,
    /// Ostatnie podsumowanie wyniku; zostaje na czas ponownego odczytu QSO.
    pub summary: Option<Summary>,
    rows: Vec<ContestQso>,
}

impl ActiveContest {
    fn rebuild(&mut self, country: Option<u16>, cty: Option<&oxilog_core::dxcc::CtyList>) {
        let state = ContestState::from_qsos(&self.definition, country, cty, &self.rows);
        self.summary = Some(state.summary.clone());
        self.state = Some(state);
    }
}

/// Profil pasuje do zawodów, gdy jego niepusty `CONTEST_ID` jest identyfikatorem definicji
/// (bez rozróżniania wielkości liter).
pub(crate) fn profile_fits(profile: &QsoProfile, definition: &Definition) -> bool {
    profile
        .station
        .text("contest_id")
        .map(str::trim)
        .is_some_and(|id| !id.is_empty() && id.eq_ignore_ascii_case(definition.contest_id.trim()))
}

/// Profile pasujące do zawodów, uporządkowane według nazwy.
pub(crate) fn fitting_profiles<'a>(profiles: &'a [QsoProfile], definition: &Definition) -> Vec<&'a QsoProfile> {
    let mut fitting: Vec<_> = profiles.iter().filter(|p| profile_fits(p, definition)).collect();
    fitting.sort_by(|a, b| a.name.cmp(&b.name));
    fitting
}

/// `base` albo, gdy taki profil już jest, `base` z pierwszym wolnym numerem od 2
/// (add-new-contest-command D4).
fn free_profile_name(profiles: &[QsoProfile], base: String) -> String {
    let free = |name: &str| !profiles.iter().any(|p| p.name == name);
    if free(&base) {
        return base;
    }
    (2..).map(|n| format!("{base} {n}")).find(|name| free(name)).expect("wolna nazwa")
}

/// Klucz jedynej definicji pasującej do profilu; brak profilu, pusty lub nieznany
/// identyfikator albo kilka pasujących definicji dają `None`.
pub(crate) fn auto_contest(catalog: &Catalog, profile: Option<&QsoProfile>) -> Option<String> {
    let profile = profile?;
    let mut keys = catalog
        .definitions
        .iter()
        .filter(|(_, definition)| profile_fits(profile, definition))
        .map(|(key, _)| key);
    match (keys.next(), keys.next()) {
        (Some(key), None) => Some(key.clone()),
        _ => None,
    }
}

/// Katalogi definicji zawodów (add-bundled-contests D1, D2): najpierw z paczki programu,
/// potem katalog użytkownika.
pub(crate) struct ContestDirs {
    /// `None`: położenie pliku programu jest nieznane.
    pub package: Option<PathBuf>,
    pub user: PathBuf,
}

impl ContestDirs {
    pub fn find() -> Self {
        let exe = std::env::current_exe().ok();
        Self {
            package: exe.as_deref().and_then(|exe| package_dir_for(OS, exe)),
            user: user_dir(),
        }
    }
}

/// Katalog użytkownika: `<katalog danych>/oxilog/contests`, poza kopiami z internetu w `cache`.
fn user_dir() -> PathBuf {
    crate::store::dir().unwrap_or_default().join("contests")
}

/// Definicje dołączone do paczki, względem pliku programu. Miejsca wynikają z konfiguracji
/// pakowania: `Contents/Resources` w `.app`, `usr/share/oxilog` w AppImage, a na Windows
/// katalog programu.
fn package_dir_for(os: Os, exe: &Path) -> Option<PathBuf> {
    let relative = match os {
        Os::Mac => "../Resources/contests",
        Os::Linux => "../share/oxilog/contests",
        Os::Windows => "contests",
    };
    exe.parent().map(|dir| dir.join(relative))
}

/// Wczytuje definicje z paczki i nakłada na nie definicje użytkownika (D3, D4). Wpis INFO
/// podaje obie ścieżki także przy braku definicji: widać wtedy, gdzie program szukał.
pub(crate) fn load_catalog(dirs: &ContestDirs) -> Catalog {
    let mut catalog = dirs.package.as_deref().map(Catalog::read).unwrap_or_default();
    let user = Catalog::read(&dirs.user);
    let (packaged, own) = (catalog.definitions.len(), user.definitions.len());
    let replaced = catalog.overlay(user);
    let package = dirs.package.as_ref().map_or_else(|| "unknown".to_owned(), |p| p.display().to_string());
    let mut text = format!(
        "Contest definitions: {packaged} from the package ({package}), {own} from the user directory ({})",
        dirs.user.display()
    );
    if !replaced.is_empty() {
        text.push_str(&format!("; replaced: {}", replaced.join(", ")));
    }
    crate::applog::info("contest", text);
    for error in &catalog.errors {
        crate::applog::warn("contest", error.clone());
    }
    catalog
}

impl App {
    pub(crate) fn toggle_contest(&mut self) {
        if self.contest_picker.is_some() {
            // Wybór już otwarty, także w trybie Contest: wraca na wierzch z zaznaczonymi zawodami.
            self.raise_dialog = true;
        } else if self.settings.work_mode == WorkMode::Contest {
            self.leave_contest();
        } else if self.core.log.is_some() && self.contest_pending.is_none() {
            self.contest_catalog = load_catalog(&self.contest_dirs);
            self.select_contest();
        }
    }

    /// Contest → Nowe zawody…: okno wyboru, które zawsze tworzy nowy profil, w obu trybach pracy
    /// (add-new-contest-command D2).
    pub(crate) fn new_contest(&mut self) {
        if let Some(picker) = &mut self.contest_picker {
            if !picker.busy {
                picker.new_only = true;
                picker.profile = None;
            }
            self.raise_dialog = true;
        } else if self.core.log.is_some() && self.contest_pending.is_none() {
            self.contest_catalog = load_catalog(&self.contest_dirs);
            self.contest_picker = Some(ContestPicker { new_only: true, ..ContestPicker::default() });
            self.entry_active = false;
        }
    }

    /// Profil, do którego wróci tryb Standard: przy przejściu między zawodami ten sprzed
    /// pierwszych z nich (add-new-contest-command D3).
    fn profile_before_contest(&self) -> Option<Uuid> {
        let log = self.core.log.as_ref()?;
        if self.active_contest.is_some() {
            self.settings.contest_sessions.get(&log.info.log_id)?.previous_profile
        } else {
            log.session.active_profile()
        }
    }

    /// Wejście w zawody z aktywnego profilu, gdy jego `CONTEST_ID` wskazuje jedną definicję
    /// z wczytanego katalogu; w pozostałych przypadkach okno „Zawody”.
    pub(crate) fn select_contest(&mut self) {
        let Some(log) = &self.core.log else { return };
        let active = log.active_profile();
        if let (Some(contest), Some(profile)) = (auto_contest(&self.contest_catalog, active), active) {
            let session = ContestSession {
                contest,
                profile: profile.id,
                previous_profile: Some(profile.id),
            };
            self.contest_pending = Some((log.info.log_id, session));
            self.core.send(
                Request::SetActiveProfile { id: profile.id },
                Kind::ContestProfileSelected,
            );
            return;
        }
        self.contest_picker = Some(ContestPicker::default());
        self.entry_active = false;
    }

    pub(crate) fn choose_contest(&mut self, id: String) {
        let (Some(picker), Some(definition)) = (
            self.contest_picker.as_mut(),
            self.contest_catalog.definitions.get(&id),
        ) else {
            return;
        };
        if picker.busy {
            return;
        }
        let previous = self
            .core
            .log
            .as_ref()
            .and_then(|log| self.settings.contest_sessions.get(&log.info.log_id));
        // Zapamiętany profil tylko wtedy, gdy nadal istnieje i pasuje do wybranych zawodów.
        picker.profile = previous
            .filter(|session| !picker.new_only && session.contest == id)
            .map(|session| session.profile)
            .filter(|profile| {
                self.core.log.as_ref().is_some_and(|log| {
                    log.profiles
                        .iter()
                        .any(|p| p.id == *profile && profile_fits(p, definition))
                })
            });
        let name = format!("{} {}", definition.name, &oxilog_core::time::now_utc()[..4]);
        let profiles = self.core.log.as_ref().map_or(&[][..], |log| &log.profiles);
        picker.new_name = free_profile_name(profiles, name);
        picker.selected = Some(id);
    }

    pub(crate) fn accept_contest(&mut self) {
        let previous = self.profile_before_contest();
        let (Some(picker), Some(log)) = (&mut self.contest_picker, &self.core.log) else {
            return;
        };
        let Some(id) = picker.selected.as_ref() else {
            return;
        };
        let Some(definition) = self.contest_catalog.definitions.get(id) else {
            return;
        };
        if picker.busy {
            return;
        }
        if let Some(profile) = picker.profile
            && !log.profiles.iter().any(|p| p.id == profile && profile_fits(p, definition))
        {
            // Nieaktualne zaznaczenie: profil zniknął albo zmienił identyfikator zawodów.
            picker.profile = None;
            return;
        }
        if let Some(profile) = picker.profile {
            self.contest_pending = Some((
                log.info.log_id,
                ContestSession {
                    contest: id.clone(),
                    profile,
                    previous_profile: previous,
                },
            ));
            self.core.send(
                Request::SetActiveProfile { id: profile },
                Kind::ContestProfileSelected,
            );
        } else {
            let name = picker.new_name.trim().to_owned();
            let mut station = log
                .active_profile()
                .map(|profile| profile.station.clone())
                .unwrap_or_default();
            if let Err(error) = station.set("contest_id", definition.contest_id.as_str()) {
                self.core.error(crate::i18n::core_error(&error));
                return;
            }
            if !picker.station_call.trim().is_empty()
                && let Err(error) = station.set("station_call", picker.station_call.trim())
            {
                self.core.error(crate::i18n::core_error(&error));
                return;
            }
            if name.is_empty() {
                return;
            }
            self.core.send(
                Request::CreateProfile { name, station },
                Kind::ContestProfileCreated,
            );
        }
        picker.busy = true;
    }

    pub(crate) fn cancel_contest(&mut self) {
        if self
            .contest_picker
            .as_ref()
            .is_some_and(|picker| !picker.busy)
        {
            self.contest_picker = None;
            self.entry_active = true;
        }
    }

    fn leave_contest(&mut self) {
        crate::applog::info("mode", "Standard mode");
        self.settings.work_mode = WorkMode::Standard;
        self.active_contest = None;
        self.clear_contest_marks();
        self.run_place = None;
        self.marks_stale = true;
        if let Some(log) = self.core.log.as_mut() {
            let previous = self
                .settings
                .contest_sessions
                .get(&log.info.log_id)
                .and_then(|session| session.previous_profile);
            log.contest_profile = None;
            log.contest_sent.clear();
            log.contest_sent_text = None;
            log.contest_rcvd = None;
            if let Some(filter) = log.previous_filter.take() {
                log.filter = filter;
            }
            if let Some(sort) = log.previous_sort.take() {
                log.sort = sort;
            }
            log.views_dirty = true;
            log.entry.focus_call = true;
            let request = match previous {
                Some(id) if log.profiles.iter().any(|p| p.id == id) => {
                    Request::SetActiveProfile { id }
                }
                _ => Request::ClearActiveProfile,
            };
            self.core.send(request, Kind::Session);
        }
    }

    pub(crate) fn update_contest(&mut self, fx: &mut Effects) {
        if std::mem::take(&mut fx.contest_saved) && self.active_contest.is_some() {
            self.carry_sent_group();
        }
        if fx.profile_deleted
            && let Some(log) = &self.core.log
            && let Some(session) = self.settings.contest_sessions.get_mut(&log.info.log_id)
        {
            // Wyjście z zawodów nie może po cichu włączyć innego profilu niż usunięty.
            session.previous_profile = None;
        }
        if fx.opened || self.core.log.is_none() {
            self.active_contest = None;
            self.run_place = None;
            self.contest_pending = None;
            self.contest_picker = None;
        }
        if fx.opened && self.settings.work_mode == WorkMode::Contest {
            if let Some(log) = &self.core.log
                && let Some(session) = self
                    .settings
                    .contest_sessions
                    .get(&log.info.log_id)
                    .cloned()
                && self
                    .contest_catalog
                    .definitions
                    .contains_key(&session.contest)
            {
                let id = log.info.log_id;
                self.core.send(
                    Request::SetActiveProfile {
                        id: session.profile,
                    },
                    Kind::ContestProfileSelected,
                );
                self.contest_pending = Some((id, session));
            } else {
                crate::applog::warn("mode", "Could not restore the contest session; Standard mode");
                self.settings.work_mode = WorkMode::Standard;
            }
        }
        if fx.contest_error {
            self.contest_pending = None;
            if let Some(picker) = &mut self.contest_picker {
                picker.busy = false;
            }
            if self.active_contest.is_none() {
                if self.settings.work_mode == WorkMode::Contest {
                    crate::applog::warn("mode", "Could not restore the contest session; Standard mode");
                }
                self.settings.work_mode = WorkMode::Standard;
            }
        }
        if let Some(profile) = fx.contest_profile_created
            && let (Some(picker), Some(log)) = (&self.contest_picker, &self.core.log)
            && let Some(contest) = &picker.selected
        {
            let session = ContestSession {
                contest: contest.clone(),
                profile,
                previous_profile: self.profile_before_contest(),
            };
            self.contest_pending = Some((log.info.log_id, session));
            self.core.send(
                Request::SetActiveProfile { id: profile },
                Kind::ContestProfileSelected,
            );
        }
        if fx.contest_profile_selected
            && let Some((id, session)) = self.contest_pending.take()
            && let Some(log) = self.core.log.as_mut().filter(|log| log.info.log_id == id)
            && let Some(definition) = self
                .contest_catalog
                .definitions
                .get(&session.contest)
                .cloned()
        {
            // Zapisane wcześniej zostają: to stan sprzed pierwszych zawodów, a nie sprzed zmiany
            // zawodów (add-new-contest-command D3).
            log.previous_filter.get_or_insert_with(|| log.filter.clone());
            log.previous_sort.get_or_insert(log.sort);
            log.filter.profile = Some(Some(session.profile));
            log.contest_profile = Some(session.profile);
            log.views_dirty = true;
            log.entry.focus_call = true;
            if !definition.allows_mode(&log.entry.mode)
                && let Some(mode) = definition.modes.first()
            {
                log.entry.mode = mode.clone();
                log.entry.rst_sent.clear();
                log.entry.rst_rcvd.clear();
            }
            log.contest_sent.clear();
            log.contest_sent_text = None;
            log.contest_rcvd = None;
            let definition_name = definition.name.clone();
            self.run_place = None;
            self.active_contest = Some(ActiveContest {
                name: definition.name.clone(),
                definition,
                profile: session.profile,
                state: None,
                summary: None,
                rows: Vec::new(),
            });
            let profile = session.profile;
            let profile_name = log.profiles.iter().find(|p| p.id == profile).map_or_else(String::new, |p| p.name.clone());
            crate::applog::info("mode", format!("Contest mode: {definition_name}, profile \"{profile_name}\""));
            self.settings.contest_sessions.insert(id, session);
            self.settings.work_mode = WorkMode::Contest;
            self.clear_contest_marks();
            self.contest_picker = None;
            self.entry_active = true;
            self.set_cw_speed();
            self.marks_stale = true;
            self.core.send(Request::ContestQsos { profile }, Kind::Load);
        }
        if let Some(active) = &self.active_contest
            && self
                .core
                .log
                .as_ref()
                .is_some_and(|log| log.session.active_profile() != Some(active.profile))
        {
            self.leave_contest();
        }
        let country = self.contest_station_country();
        if let Some(active) = &mut self.active_contest {
            if let Some((profile, rows)) = fx
                .contest_rows
                .take()
                .filter(|(profile, _)| *profile == active.profile)
            {
                debug_assert_eq!(profile, active.profile);
                active.rows = rows;
                if let Some(log) = self.core.log.as_mut() {
                    log.contest_sent.remove("serial");
                }
                active.rebuild(country, self.cty.as_deref());
                self.marks_stale = true;
            } else if self.marks_stale && active.state.is_some() {
                active.rebuild(country, self.cty.as_deref());
            }
            if fx.dxcc_changed {
                active.state = None;
                self.core.send(
                    Request::ContestQsos {
                        profile: active.profile,
                    },
                    Kind::Load,
                );
            }
        }
        self.update_exchange_fields();
    }

    pub(crate) fn contest_station_country(&self) -> Option<u16> {
        let station = &self.core.log.as_ref()?.active_profile()?.station;
        station
            .text("my_dxcc")
            .and_then(|value| value.parse().ok())
            .or_else(|| match station.get("my_dxcc") {
                Some(oxilog_core::Value::Integer(value)) => u16::try_from(*value).ok(),
                _ => self
                    .cty
                    .as_deref()?
                    .lookup(station.text("station_call")?)
                    .map(|info| info.dxcc),
            })
    }

    /// Dane własnej stacji z aktywnego profilu do oceny punktów spotu (add-band-segments D8).
    fn contest_station_side(&self) -> StationSide {
        let Some(profile) = self.core.log.as_ref().and_then(|log| log.active_profile()) else { return StationSide::default() };
        let zone = |column| match profile.station.get(column) {
            Some(oxilog_core::Value::Integer(value)) => u8::try_from(*value).ok(),
            _ => profile.station.text(column).and_then(|value| value.parse().ok()),
        };
        StationSide {
            call: profile.station.text("station_call").map(str::to_owned),
            dxcc: self.contest_station_country(),
            cqz: zone("my_cq_zone"),
            ituz: zone("my_itu_zone"),
        }
    }

    fn candidate(&self) -> Option<ContestQso> {
        let entry = &self.core.log.as_ref()?.entry;
        let info = self.cty.as_deref().and_then(|cty| cty.lookup(&entry.call));
        Some(ContestQso {
            call: entry.call.clone(),
            band: (!entry.band.trim().is_empty()).then(|| entry.band.clone()),
            mode: entry.mode.clone(),
            dxcc: info.as_ref().map(|info| info.dxcc),
            cont: info.as_ref().map(|info| info.cont.clone()),
            cqz: info.as_ref().map(|info| info.cqz),
            ituz: info.as_ref().map(|info| info.ituz),
            ..ContestQso::default()
        })
    }

    pub(crate) fn contest_fields(&self, sent: bool) -> &[Field] {
        let Some(active) = &self.active_contest else {
            return &[];
        };
        let country = if sent {
            self.contest_station_country()
        } else {
            self.candidate().and_then(|qso| qso.dxcc)
        };
        active.definition.fields(country, sent)
    }

    /// Lista emisji w New QSO w układzie Contest: emisje z definicji zawodów, każda z emisjami,
    /// które się do niej zaliczają (expand-contest-mode-list D1), a bez nich z karty Emisje
    /// (improve-contest-entry-mode D1).
    pub(crate) fn contest_modes(&self) -> Vec<String> {
        let mut modes: Vec<String> = Vec::new();
        for allowed in self.active_contest.iter().flat_map(|active| &active.definition.modes) {
            let allowed = allowed.trim().to_ascii_uppercase();
            let matching: Vec<String> = oxilog_core::band::modes_matching(&allowed).map(str::to_owned).collect();
            for mode in std::iter::once(allowed).chain(matching) {
                if !modes.contains(&mode) {
                    modes.push(mode);
                }
            }
        }
        if modes.is_empty() { self.settings.mode_list().map(str::to_owned).collect() } else { modes }
    }

    /// Wybór emisji z listy w New QSO: formularz, grupa w filtrze Band Mapy i połączone radio
    /// (improve-contest-entry-mode D7, simplify-bandmap-mode-filter D4).
    pub(crate) fn choose_contest_mode(&mut self, mode: String) {
        let Some(log) = self.core.log.as_mut().filter(|_| self.active_contest.is_some()) else { return };
        self.entry_active = true;
        self.spot_armed = false;
        log.entry.mode = mode.clone();
        self.leave_contest_field();
        if let Some(log) = self.core.log.as_mut() {
            log.entry.checked.remove(&ContestField::Mode);
        }
        let cmd = crate::rig::mode_command(self.settings.rig.enabled, self.rig_state.as_ref(), &mode);
        if let (Some(cmd), Some(tx)) = (cmd, &self.rig_cmd) {
            let _ = tx.send(cmd);
        }
        self.settings.band_map.mode_filter = crate::bandmap::filter_for(&mode).to_owned();
    }

    /// Czy pole ma teraz błąd, według tych samych reguł co zapis QSO
    /// (highlight-contest-entry-errors D2).
    pub(crate) fn contest_field_error(&self, field: ContestField) -> bool {
        let (Some(active), Some(log)) = (&self.active_contest, &self.core.log) else { return false };
        let (def, entry) = (&active.definition, &log.entry);
        let rst_error = |sent: bool, value: &str| {
            let rst = self.contest_fields(sent).iter().filter(|f| matches!(f, Field::Rst)).cloned().collect::<Vec<_>>();
            oxilog_core::contest::to_record(&rst, &BTreeMap::from([("rst".to_owned(), value.to_owned())])).is_err()
        };
        let group_error = |sent: bool| crate::contest_entry::split(self.contest_fields(sent), &self.contest_group_text(sent)).is_err();
        match field {
            ContestField::Call => {
                let other = self.dxcc_list().and_then(|list| list.lookup(&entry.call)).map(|info| info.dxcc);
                entry.call.trim().is_empty() || !def.allows_opponent(self.contest_station_country(), other)
            }
            ContestField::RstSent => rst_error(true, &entry.rst_sent),
            ContestField::GroupSent => group_error(true),
            ContestField::RstRcvd => rst_error(false, &entry.rst_rcvd),
            // Bez znaku nie wiadomo, której wymiany się spodziewać, gdy zależy ona od kraju:
            // wypełniona grupa czeka na znak, a brak znaku i tak zatrzymuje zapis.
            ContestField::GroupRcvd if entry.call.trim().is_empty() && def.needs_country() => self.contest_group_text(false).trim().is_empty(),
            ContestField::GroupRcvd => group_error(false),
            ContestField::Freq => match crate::fields::parse_khz(&entry.freq_khz) {
                Ok(Some(hz)) => !def.allows_band(oxilog_core::band::band_for_freq(hz)),
                _ => true,
            },
            ContestField::Mode => entry.mode.trim().is_empty() || !def.allows_mode(&entry.mode),
        }
    }

    /// Czy pole ma czerwoną ramkę: zostało sprawdzone i ma teraz błąd.
    pub(crate) fn contest_field_marked(&self, field: ContestField) -> bool {
        self.core.log.as_ref().is_some_and(|log| log.entry.checked.contains(&field)) && self.contest_field_error(field)
    }

    /// Operator zmienił treść pola: poprzednie pole jest opuszczone, a ramka tego znika.
    pub(crate) fn contest_field_edited(&mut self, field: ContestField) {
        if self.active_contest.is_none() {
            return;
        }
        if self.core.log.as_ref().is_some_and(|log| log.entry.editing != Some(field)) {
            self.leave_contest_field();
        }
        if let Some(log) = self.core.log.as_mut() {
            log.entry.checked.remove(&field);
            log.entry.editing = Some(field);
        }
    }

    /// Wyjście ze zmienionego pola: wypełnione pole jest odtąd sprawdzane, puste czeka do
    /// próby zapisu (D3).
    pub(crate) fn leave_contest_field(&mut self) {
        let Some(field) = self.core.log.as_mut().and_then(|log| log.entry.editing.take()) else { return };
        let Some(entry) = self.core.log.as_ref().map(|log| &log.entry) else { return };
        let filled = match field {
            ContestField::Call => !entry.call.trim().is_empty(),
            ContestField::RstSent => !entry.rst_sent.trim().is_empty(),
            ContestField::RstRcvd => !entry.rst_rcvd.trim().is_empty(),
            ContestField::GroupSent => !self.contest_group_text(true).trim().is_empty(),
            ContestField::GroupRcvd => !self.contest_group_text(false).trim().is_empty(),
            ContestField::Freq => !entry.freq_khz.trim().is_empty(),
            ContestField::Mode => false,
        };
        if filled && let Some(log) = self.core.log.as_mut() {
            log.entry.checked.insert(field);
        }
    }

    /// Fokus jest teraz w polu `focused` (`None`: poza polami formularza).
    pub(crate) fn contest_focus(&mut self, focused: Option<&iced::widget::Id>) {
        let Some(editing) = self.core.log.as_ref().and_then(|log| log.entry.editing) else { return };
        let id = match editing {
            ContestField::Call => crate::app::CALL_ID,
            ContestField::RstSent => crate::app::SENT_RST_ID,
            ContestField::GroupSent => crate::app::SENT_GROUP_ID,
            ContestField::RstRcvd => crate::app::RECEIVED_RST_ID,
            ContestField::GroupRcvd => crate::app::RECEIVED_GROUP_ID,
            ContestField::Freq => crate::app::FREQ_ID,
            ContestField::Mode => return,
        };
        if focused != Some(&iced::widget::Id::new(id)) {
            self.leave_contest_field();
        }
    }

    /// Enter przeniósł kursor do odebranej wymiany, bo jest niepełna: gdy operator zaczął
    /// grupę, brakujące miejsce dostaje ramkę (D4).
    pub(crate) fn check_started_exchange(&mut self) {
        self.contest_focus(Some(&iced::widget::Id::new(self.received_focus())));
        if !self.contest_group_text(false).trim().is_empty() && let Some(log) = self.core.log.as_mut() {
            log.entry.checked.extend([ContestField::RstRcvd, ContestField::GroupRcvd]);
        }
    }

    /// Zmiana albo koniec zawodów: formularz zostaje, ramki znikają.
    fn clear_contest_marks(&mut self) {
        if let Some(log) = self.core.log.as_mut() {
            log.entry.checked.clear();
            log.entry.editing = None;
        }
    }

    /// Aktywne zawody zapisują grupę kontrolną łącznie.
    pub(crate) fn contest_joined(&self) -> bool {
        self.active_contest.as_ref().is_some_and(|active| active.definition.joined)
    }

    fn update_exchange_fields(&mut self) {
        if self.active_contest.is_some() && let Some(log) = self.core.log.as_mut() {
            log.entry.band_from_freq();
            log.entry.follow_mode_report();
        }
        let (Some(active), Some(candidate)) = (&self.active_contest, self.candidate()) else {
            return;
        };
        let country = self.contest_station_country();
        let log = self.core.log.as_mut().unwrap();
        if log.contest_call != candidate.call {
            let old = std::mem::replace(&mut log.contest_call, candidate.call.clone());
            if old.trim().is_empty() || candidate.call.trim().is_empty() {
                log.contest_rcvd = None;
            }
        }
        log.entry.duplicate = active.state.as_ref().is_some_and(|state| {
            state.is_dupe(
                &active.definition,
                &candidate.call,
                candidate.band.as_deref(),
                &candidate.mode,
            )
        });
        let station = log
            .active_profile()
            .map(|profile| profile.station.clone())
            .unwrap_or_default();
        for field in active.definition.fields(country, true) {
            let value = match field {
                Field::Serial => active
                    .state
                    .as_ref()
                    .and_then(ContestState::next_serial)
                    .map(|number| number.to_string()),
                _ => field
                    .from_profile()
                    .and_then(|name| station.get(name))
                    .map(|value| crate::fields::format_value(Some(value))),
            };
            if let Some(value) = value {
                log.contest_sent
                    .entry(field.name().to_owned())
                    .or_insert(value);
            }
        }
    }

    /// Podpowiedź grupy odebranej ze znaku (strefa CQ albo ITU), gdy każdy składnik ją ma.
    fn received_hint(&self) -> String {
        use oxilog_core::contest::Adif;
        let Some(candidate) = self.candidate().filter(|c| !c.call.trim().is_empty()) else {
            return String::new();
        };
        let mut values = BTreeMap::new();
        for field in crate::contest_entry::components(self.contest_fields(false)) {
            let hint = match field {
                Field::Text { adif: Some(Adif::Cqz), .. } => candidate.cqz,
                Field::Text { adif: Some(Adif::Ituz), .. } => candidate.ituz,
                Field::Choice { alternatives, .. } if alternatives.iter().any(|a| a.adif == Some(Adif::Ituz)) => candidate.ituz,
                _ => None,
            };
            match hint {
                Some(hint) => values.insert(field.name().to_owned(), hint.to_string()),
                None => return String::new(),
            };
        }
        crate::contest_entry::join(self.contest_fields(false), &values, self.contest_joined())
    }

    /// Tekst grupy w polu formularza: wpis operatora albo propozycja (własna grupa z profilu
    /// i licznika, odebrana z podpowiedzi ze znaku).
    pub(crate) fn contest_group_text(&self, sent: bool) -> String {
        let Some(log) = &self.core.log else { return String::new() };
        match (sent, if sent { &log.contest_sent_text } else { &log.contest_rcvd }) {
            (_, Some(text)) => text.clone(),
            (true, None) => crate::contest_entry::join(self.contest_fields(true), &log.contest_sent, self.contest_joined()),
            (false, None) => self.received_hint(),
        }
    }

    /// Wartości składników kierunku z tekstu grupy i RST, dla mnożnika, ESM i makr.
    pub(crate) fn exchange_values(&self, sent: bool) -> BTreeMap<String, String> {
        let Some(log) = &self.core.log else {
            return BTreeMap::new();
        };
        let mut values = crate::contest_entry::best_effort(self.contest_fields(sent), &self.contest_group_text(sent));
        let rst = if sent { &log.entry.rst_sent } else { &log.entry.rst_rcvd };
        values.insert("rst".into(), rst.clone());
        values
    }

    /// Napis trasy w nagłówku formularza Contest: „SP 300°  LP 120°  471 km”, z „≈” przy
    /// pozycji przybliżonej i bez kierunków, gdy są nieokreślone. Pozycje jak na Mapie.
    pub(crate) fn contest_route(&self) -> Option<String> {
        let (me, dx) = crate::map::positions(self);
        crate::contest_entry::route(me, dx).map(|r| {
            let mut parts = Vec::new();
            if let (Some(sp), Some(lp)) = (r.sp, r.lp) {
                parts.push(format!("SP {sp}°"));
                parts.push(format!("LP {lp}°"));
            }
            parts.push(format!("{} km", r.km));
            crate::map::approx_label(dx, parts.join("  "))
        })
    }

    /// Wymiana kierunku nie ma jeszcze wszystkich składników (albo RST).
    pub(crate) fn exchange_missing(&self, sent: bool) -> bool {
        let Some(log) = &self.core.log else { return true };
        let rst = if sent { &log.entry.rst_sent } else { &log.entry.rst_rcvd };
        matches!(
            crate::contest_entry::record(self.contest_fields(sent), &self.contest_group_text(sent), rst),
            Err(crate::contest_entry::GroupError::Missing(_))
        )
    }

    /// Rekord kierunku do zapisu albo komunikat wskazujący grupę i składnik.
    pub(crate) fn exchange_record(&self, sent: bool) -> Result<oxilog_core::contest::ExchangeRecord, String> {
        use crate::contest_entry::GroupError;
        let Some(log) = &self.core.log else { return Err(tr!("error-no-log-open")) };
        let rst = if sent { &log.entry.rst_sent } else { &log.entry.rst_rcvd };
        crate::contest_entry::record(self.contest_fields(sent), &self.contest_group_text(sent), rst).map_err(|error| {
            let group = if sent { tr!("contest-group-sent") } else { tr!("contest-group-rcvd") };
            match error {
                GroupError::Missing(name) if name == "rst" => tr!("contest-invalid-field", field = tr!(if sent { "entry-rst-sent" } else { "entry-rst-rcvd" })),
                GroupError::Invalid(name) if name == "rst" => tr!("contest-invalid-field", field = tr!(if sent { "entry-rst-sent" } else { "entry-rst-rcvd" })),
                GroupError::Missing(name) => tr!("contest-group-missing", group = group, field = contest_field_label(&name)),
                GroupError::Invalid(name) => tr!("contest-group-invalid", group = group, field = contest_field_label(&name)),
                GroupError::Extra => tr!("contest-group-extra", group = group),
                GroupError::Ambiguous => tr!("contest-group-ambiguous", group = group),
            }
        })
    }

    /// Po zapisie QSO poprawki własnej grupy (poza numerem) przechodzą na następne QSO, a
    /// numer pochodzi znów z licznika.
    fn carry_sent_group(&mut self) {
        let fields = self.contest_fields(true).to_vec();
        let Some(log) = self.core.log.as_mut() else { return };
        if let Some(text) = log.contest_sent_text.take() {
            match crate::contest_entry::split(&fields, &text) {
                Ok(values) => log.contest_sent.extend(values.into_iter().filter(|(name, _)| name != "serial")),
                Err(_) => log.contest_sent_text = Some(text),
            }
        }
        log.contest_sent.remove("serial");
    }

    pub(crate) fn contest_multiplier(&self) -> Vec<String> {
        let Some(active) = &self.active_contest else {
            return Vec::new();
        };
        let (Some(state), Some(mut candidate)) = (&active.state, self.candidate()) else {
            return Vec::new();
        };
        if candidate.call.trim().is_empty() {
            return Vec::new();
        }
        let values = self.exchange_values(false);
        if let Ok(exchange) = oxilog_core::contest::to_record(self.contest_fields(false), &values) {
            candidate.cqz = exchange.cqz.or(candidate.cqz);
        }
        state.new_multipliers(
            &active.definition,
            self.contest_station_country(),
            self.cty.as_deref(),
            &candidate,
            &values,
        )
    }

    pub(crate) fn contest_spot(&self, spot: &oxilog_core::spot::Spot) -> Option<SpotMark> {
        let active = self.active_contest.as_ref()?;
        Some(
            active
                .state
                .as_ref()
                .map_or_else(SpotMark::default, |state| {
                    state.spot_mark(
                        &active.definition,
                        &self.contest_station_side(),
                        self.contest_station_country(),
                        self.cty.as_deref(),
                        spot,
                    )
                }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxilog_core::StationValues;

    fn catalog() -> Catalog {
        Catalog::read(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests"))
    }

    fn profile(name: &str, contest_id: Option<&str>) -> QsoProfile {
        let mut station = StationValues::new().with("station_call", "SP9ABC").unwrap();
        if let Some(id) = contest_id {
            station = station.with("contest_id", id).unwrap();
        }
        QsoProfile { id: Uuid::now_v7(), name: name.into(), locked: false, station }
    }

    #[test]
    fn katalogi_definicji() {
        let dir = |os, exe: &str| package_dir_for(os, Path::new(exe)).unwrap();
        assert_eq!(
            dir(Os::Mac, "/Applications/OxiLog.app/Contents/MacOS/oxilog"),
            Path::new("/Applications/OxiLog.app/Contents/MacOS/../Resources/contests")
        );
        assert_eq!(dir(Os::Linux, "/tmp/.mount_x/usr/bin/oxilog"), Path::new("/tmp/.mount_x/usr/bin/../share/oxilog/contests"));
        assert_eq!(dir(Os::Windows, "/OxiLog/oxilog.exe"), Path::new("/OxiLog/contests"));
        if let (Some(data), Some(cache)) = (crate::store::dir(), crate::online::cache_dir()) {
            assert_eq!(user_dir(), data.join("contests"));
            assert!(!user_dir().starts_with(cache));
        }
    }

    /// Wpisy Dziennika ze źródła `contest`, których treść zawiera `text`.
    fn logged(text: &str) -> Vec<(crate::applog::Level, String)> {
        crate::applog::with(|l| {
            l.shown(crate::applog::Level::Debug)
                .filter(|e| e.source == "contest" && e.text.contains(text))
                .map(|e| (e.level, e.text.clone()))
                .collect()
        })
    }

    #[test]
    fn wczytanie_definicji_w_dzienniku() {
        use crate::applog::Level;
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests");
        let count = catalog().definitions.len();
        let user = std::env::temp_dir().join(format!("oxilog-user-contests-{}", Uuid::now_v7()));
        let shown = user.display().to_string();
        let dirs = ContestDirs { package: Some(repo.clone()), user: user.clone() };

        // Brak katalogu użytkownika: INFO z zerem, bez WARN i bez tworzenia katalogu.
        let loaded = load_catalog(&dirs);
        assert_eq!((loaded.definitions.len(), loaded.errors.len()), (count, 0));
        let info = |own: usize, end: &str| {
            let package = repo.display();
            (Level::Info, format!("Contest definitions: {count} from the package ({package}), {own} from the user directory ({shown}){end}"))
        };
        assert_eq!(logged(&shown), [info(0, "")]);
        assert!(!user.exists());

        std::fs::create_dir(&user).unwrap();
        for name in ["spdxcontest.ron", "sp9-sprint.ron"] {
            std::fs::copy(repo.join("spdxcontest.ron"), user.join(name)).unwrap();
        }
        let bad = format!("bad-{}.ron", Uuid::now_v7());
        std::fs::write(user.join(&bad), "???").unwrap();
        let loaded = load_catalog(&dirs);
        assert_eq!(loaded.definitions.len(), count + 1);
        assert_eq!(logged(&shown).last(), Some(&info(2, "; replaced: spdxcontest")));
        // WARN o tej samej treści co w oknie „Zawody”.
        assert_eq!(logged(&bad), [(Level::Warn, loaded.errors[0].clone())]);
        // Literówka w mnożniku też pomija plik (add-uba-ref-contests 1.1).
        let typo = format!("typo-{}.ron", Uuid::now_v7());
        let uba = std::fs::read_to_string(repo.join("uba-dx-cw.ron")).unwrap();
        std::fs::write(user.join(&typo), uba.replace("other: Dxcc([209])", "othr: Dxcc([209])")).unwrap();
        let loaded = load_catalog(&dirs);
        let error = loaded.errors.iter().find(|e| e.starts_with(&typo)).unwrap();
        assert!(error.contains("othr"), "{error}");
        assert_eq!(logged(&typo), [(Level::Warn, error.clone())]);
        std::fs::remove_dir_all(&user).unwrap();

        // Program bez paczki i bez katalogu użytkownika: pusta lista bez błędów.
        let none = load_catalog(&ContestDirs { package: None, user });
        assert!(none.definitions.is_empty() && none.errors.is_empty());
        assert!(logged(&shown).last().unwrap().1.starts_with("Contest definitions: 0 from the package (unknown), 0 from"));
    }

    #[test]
    fn automatyczny_wybor_z_profilu() {
        let mut catalog = catalog();
        assert_eq!(auto_contest(&catalog, Some(&profile("CQ", Some("cq-ww-cw")))).as_deref(), Some("cq-ww-cw"));
        assert_eq!(auto_contest(&catalog, Some(&profile("SP", Some("SPDXContest")))).as_deref(), Some("spdxcontest"));
        assert_eq!(auto_contest(&catalog, None), None);
        assert_eq!(auto_contest(&catalog, Some(&profile("Dom", None))), None);
        assert_eq!(auto_contest(&catalog, Some(&profile("Inne", Some("CQ-WPX-CW")))), None);
        // Dwa pliki z tym samym identyfikatorem ADIF: wybór ręczny.
        let copy = catalog.definitions["cq-ww-cw"].clone();
        catalog.definitions.insert("cq-ww-cw-moj".into(), copy);
        assert_eq!(auto_contest(&catalog, Some(&profile("CQ", Some("CQ-WW-CW")))), None);
    }

    #[test]
    fn profile_pasujace_do_zawodow() {
        let catalog = catalog();
        let profiles = [
            profile("Zeta CW", Some("CQ-WW-CW")),
            profile("SSB", Some("CQ-WW-SSB")),
            profile("Dom", None),
            profile("Alfa CW", Some("cq-ww-cw")),
        ];
        let names = |key: &str| -> Vec<String> {
            fitting_profiles(&profiles, &catalog.definitions[key]).iter().map(|p| p.name.clone()).collect()
        };
        assert_eq!(names("cq-ww-cw"), ["Alfa CW", "Zeta CW"]);
        assert_eq!(names("cq-ww-ssb"), ["SSB"]);
        assert!(names("spdxcontest").is_empty());
    }
}
