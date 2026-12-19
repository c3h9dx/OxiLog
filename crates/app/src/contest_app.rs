use std::collections::BTreeMap;
use std::path::PathBuf;

use hlog_core::Request;
use hlog_core::contest::{Catalog, ContestQso, ContestState, Definition, Field, SpotMark};
use uuid::Uuid;

use super::App;
use crate::settings::{ContestSession, WorkMode};
use crate::state::{Effects, Kind};

#[derive(Default)]
pub(crate) struct ContestPicker {
    pub selected: Option<String>,
    pub profile: Option<Uuid>,
    pub new_name: String,
    pub station_call: String,
    pub busy: bool,
}

pub(crate) struct ActiveContest {
    pub name: String,
    pub definition: Definition,
    pub profile: Uuid,
    pub state: Option<ContestState>,
    rows: Vec<ContestQso>,
}

pub(crate) fn path() -> PathBuf {
    crate::online::cache_dir()
        .unwrap_or_else(|| PathBuf::from("cache"))
        .join("contests")
}

impl App {
    pub(crate) fn toggle_contest(&mut self) {
        if self.settings.work_mode == WorkMode::Contest {
            self.leave_contest();
        } else if self.core.log.is_some() && self.contest_pending.is_none() {
            self.contest_catalog = Catalog::read(&path());
            self.contest_picker = Some(ContestPicker::default());
            self.entry_active = false;
        }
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
        picker.profile = previous
            .filter(|session| session.contest == id)
            .map(|session| session.profile)
            .filter(|profile| {
                self.core
                    .log
                    .as_ref()
                    .is_some_and(|log| log.profiles.iter().any(|p| p.id == *profile))
            });
        picker.new_name = format!("{} {}", definition.name, &hlog_core::time::now_utc()[..4]);
        picker.selected = Some(id);
    }

    pub(crate) fn accept_contest(&mut self) {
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
        let previous = log.session.active_profile();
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
        self.settings.work_mode = WorkMode::Standard;
        self.active_contest = None;
        self.marks_stale = true;
        if let Some(log) = self.core.log.as_mut() {
            let previous = self
                .settings
                .contest_sessions
                .get(&log.info.log_id)
                .and_then(|session| session.previous_profile);
            log.contest_profile = None;
            log.contest_sent.clear();
            log.contest_rcvd.clear();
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
        if fx.opened || self.core.log.is_none() {
            self.active_contest = None;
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
                self.settings.work_mode = WorkMode::Standard;
            }
        }
        if fx.contest_error {
            self.contest_pending = None;
            if let Some(picker) = &mut self.contest_picker {
                picker.busy = false;
            }
            if self.active_contest.is_none() {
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
                previous_profile: log.session.active_profile(),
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
            log.previous_filter = Some(log.filter.clone());
            log.previous_sort = Some(log.sort);
            log.filter.profile = Some(Some(session.profile));
            log.contest_profile = Some(session.profile);
            log.views_dirty = true;
            log.entry.focus_call = true;
            if !definition
                .modes
                .iter()
                .any(|mode| mode.eq_ignore_ascii_case(&log.entry.mode))
                && let Some(mode) = definition.modes.first()
            {
                log.entry.mode = mode.clone();
                log.entry.rst_sent.clear();
                log.entry.rst_rcvd.clear();
            }
            log.contest_sent.clear();
            log.contest_rcvd.clear();
            self.active_contest = Some(ActiveContest {
                name: definition.name.clone(),
                definition,
                profile: session.profile,
                state: None,
                rows: Vec::new(),
            });
            let profile = session.profile;
            self.settings.contest_sessions.insert(id, session);
            self.settings.work_mode = WorkMode::Contest;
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
                active.state = Some(ContestState::from_qsos(
                    &active.definition,
                    country,
                    self.cty.as_deref(),
                    &active.rows,
                ));
                self.marks_stale = true;
            } else if self.marks_stale && active.state.is_some() {
                active.state = Some(ContestState::from_qsos(
                    &active.definition,
                    country,
                    self.cty.as_deref(),
                    &active.rows,
                ));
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
                Some(hlog_core::Value::Integer(value)) => u16::try_from(*value).ok(),
                _ => self
                    .cty
                    .as_deref()?
                    .lookup(station.text("station_call")?)
                    .map(|info| info.dxcc),
            })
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
            serial: None,
            exchange: None,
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

    fn update_exchange_fields(&mut self) {
        let (Some(active), Some(candidate)) = (&self.active_contest, self.candidate()) else {
            return;
        };
        let country = self.contest_station_country();
        let log = self.core.log.as_mut().unwrap();
        if log.contest_call != candidate.call {
            let old = std::mem::replace(&mut log.contest_call, candidate.call.clone());
            if old.trim().is_empty() || candidate.call.trim().is_empty() {
                log.contest_rcvd.clear();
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

    pub(crate) fn exchange_values(&self, sent: bool) -> BTreeMap<String, String> {
        let Some(log) = &self.core.log else {
            return BTreeMap::new();
        };
        let (mut values, rst) = if sent {
            (log.contest_sent.clone(), &log.entry.rst_sent)
        } else {
            (log.contest_rcvd.clone(), &log.entry.rst_rcvd)
        };
        if !sent && let Some(candidate) = self.candidate() {
            for field in self.contest_fields(false) {
                use hlog_core::contest::Adif;
                let hint = match field {
                    Field::Text {
                        adif: Some(Adif::Cqz),
                        ..
                    } => candidate.cqz,
                    Field::Text {
                        adif: Some(Adif::Ituz),
                        ..
                    } => candidate.ituz,
                    Field::Choice { alternatives, .. }
                        if alternatives.iter().any(|a| a.adif == Some(Adif::Ituz)) =>
                    {
                        candidate.ituz
                    }
                    _ => None,
                };
                if !candidate.call.trim().is_empty()
                    && let Some(hint) = hint
                {
                    values
                        .entry(field.name().to_owned())
                        .or_insert_with(|| hint.to_string());
                }
            }
        }
        values.insert("rst".into(), rst.clone());
        values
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
        if let Ok(exchange) = hlog_core::contest::to_record(self.contest_fields(false), &values) {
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

    pub(crate) fn contest_spot(&self, spot: &hlog_core::spot::Spot) -> Option<SpotMark> {
        let active = self.active_contest.as_ref()?;
        Some(
            active
                .state
                .as_ref()
                .map_or_else(SpotMark::default, |state| {
                    state.spot_mark(
                        &active.definition,
                        self.contest_station_country(),
                        self.cty.as_deref(),
                        spot,
                    )
                }),
        )
    }
}
