use crate::{
    app::contest_app::auto_contest,
    app::{App, Message},
    state::Kind,
};
use iced::Task;
use oxilog_core::{
    Qso, QsoProfile, Request,
    cabrillo::{Entry, Format},
};
use uuid::Uuid;

pub(crate) struct Dialog {
    pub token: Uuid,
    pub profile: Option<Uuid>,
    pub definition: Option<String>,
    pub rows: Option<Vec<Qso>>,
    pub entry: Entry,
    pub error: Option<String>,
    pub busy: bool,
}

impl Dialog {
    fn new(profile: Option<&QsoProfile>, definition: Option<String>) -> Self {
        let mut entry = Entry::default();
        if let Some(p) = profile {
            if let Some(value) = p.station.text("my_city") {
                entry.values.insert("ADDRESS-CITY".into(), value.into());
            }
            // Sekcja ARRL/RAC bywa inna niż stan lub prowincja.
            if let Some(oxilog_core::Value::Integer(country)) = p.station.get("my_dxcc")
                && !matches!(country, 0 | 1 | 6 | 110 | 291)
            {
                entry.values.insert("LOCATION".into(), "DX".into());
            }
        }
        Self {
            token: Uuid::now_v7(),
            profile: profile.map(|p| p.id),
            definition,
            rows: None,
            entry,
            error: None,
            busy: false,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Action {
    Profile(Uuid),
    Category(String),
    Band(usize, String),
    Value(String, String),
    Transmitter(Uuid, String),
    Save,
    Close,
    Finished(Uuid, Option<Result<(), String>>, String, usize),
}

impl App {
    pub(crate) fn open_cabrillo(&mut self) -> Task<Message> {
        let Some(log) = &self.core.log else {
            return Task::none();
        };
        if log.cabrillo.is_some() {
            return Task::none();
        }
        let profile = log
            .active_profile()
            .filter(|p| p.station.text("contest_id").is_some())
            .or_else(|| {
                log.profiles
                    .iter()
                    .find(|p| p.station.text("contest_id").is_some())
            });
        self.select_cabrillo_profile(profile.map(|p| p.id));
        Task::none()
    }
    fn select_cabrillo_profile(&mut self, id: Option<Uuid>) {
        let Some(log) = &mut self.core.log else {
            return;
        };
        let profile = log.profiles.iter().find(|p| Some(p.id) == id);
        let definition = auto_contest(&self.contest_catalog, profile);
        let dialog = Dialog::new(profile, definition);
        let token = dialog.token;
        log.cabrillo = Some(dialog);
        if let Some(id) = id {
            self.core
                .send(Request::ProfileQsos(id), Kind::CabrilloRows(token));
        }
    }
    pub(crate) fn cabrillo_action(&mut self, action: Action) -> Task<Message> {
        let Some(log) = &mut self.core.log else {
            return Task::none();
        };
        let Some(d) = &mut log.cabrillo else {
            return Task::none();
        };
        if let Action::Finished(token, result, contest, count) = action {
            if d.token != token {
                return Task::none();
            }
            d.busy = false;
            match result {
                None => {}
                Some(Ok(())) => {
                    log.cabrillo = None;
                    self.core.info(tr!(
                        "cab-success",
                        contest = contest.as_str(),
                        count = count
                    ));
                }
                Some(Err(error)) => {
                    let msg = tr!("cab-io", error = error.as_str());
                    crate::applog::error("cabrillo", msg.clone());
                    d.error = Some(msg);
                }
            }
            return Task::none();
        }
        if d.busy {
            return Task::none();
        }
        d.error = None;
        let def = d
            .definition
            .as_ref()
            .and_then(|k| self.contest_catalog.definitions.get(k));
        let format = def.and_then(|v| v.cabrillo.as_ref());
        match action {
            Action::Close => log.cabrillo = None,
            Action::Profile(id) => self.select_cabrillo_profile(Some(id)),
            Action::Category(name) => {
                if let Some(c) =
                    format.and_then(|f: &Format| f.categories.iter().find(|c| c.name == name))
                {
                    d.entry.select(c);
                }
            }
            Action::Band(index, band) => {
                if def.is_some_and(|contest| contest.bands.contains(&band))
                    && !d.entry.bands.iter().flatten().any(|b| b == &band)
                    && let Some(slot) = d.entry.bands.get_mut(index)
                {
                    *slot = Some(band);
                }
            }
            Action::Value(key, value) => {
                d.entry.values.insert(key, value);
            }
            Action::Transmitter(id, value) => {
                d.entry.transmitters.insert(id, value);
            }
            Action::Save => {
                let Some((def, fmt)) = def.zip(format) else {
                    return Task::none();
                };
                let Some(profile) = log.profiles.iter().find(|p| Some(p.id) == d.profile) else {
                    return Task::none();
                };
                let Some(rows) = &d.rows else {
                    return Task::none();
                };
                let content = match oxilog_core::cabrillo::render(
                    def,
                    profile,
                    &d.entry,
                    rows,
                    self.cty.as_deref(),
                ) {
                    Ok(content) => content,
                    Err(field) => {
                        let msg = tr!("cab-invalid", field = field.as_str());
                        crate::applog::warn("cabrillo", msg.clone());
                        d.error = Some(msg);
                        return Task::none();
                    }
                };
                let contest = fmt.contest.clone();
                let count = rows.len();
                let token = d.token;
                let call = profile
                    .station
                    .text("station_call")
                    .unwrap_or("OxiLog")
                    .replace('/', "-");
                let name = format!("{call}-{contest}.log");
                d.busy = true;
                let dialog = rfd::AsyncFileDialog::new().add_filter("Cabrillo", &["log"]).set_file_name(name);
                return crate::app::main_dialogs::file_over(self.dialog_host(), dialog, true).then(move |path| {
                    let (content, contest) = (content.clone(), contest.clone());
                    Task::perform(
                        async move {
                            let path = path?;
                            Some(
                                tokio::task::spawn_blocking(move || {
                                    oxilog_core::cabrillo::save(&path, &content)
                                })
                                .await
                                .map_err(|e| e.to_string())
                                .and_then(|r| r.map_err(|e| e.to_string())),
                            )
                        },
                        move |r| Message::Cabrillo(Action::Finished(token, r, contest.clone(), count)),
                    )
                });
            }
            Action::Finished(..) => unreachable!(),
        }
        Task::none()
    }
}
