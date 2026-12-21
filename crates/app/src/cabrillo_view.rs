use super::*;
use crate::cabrillo_app::{Action, Dialog};
use iced::widget::column;
use oxilog_core::cabrillo::CONTACT_FIELDS;

impl App {
    pub(super) fn cabrillo_view<'a>(&'a self, d: &'a Dialog) -> El<'a> {
        let log = self.core.log.as_ref().unwrap();
        let profiles: Vec<_> = log
            .profiles
            .iter()
            .filter(|p| p.station.text("contest_id").is_some())
            .map(|p| pick(p.name.clone(), p.id))
            .collect();
        let selected = profiles
            .iter()
            .find(|p| Some(p.value) == d.profile)
            .cloned();
        let mut fields = column![labelled(
            tr!("cab-profile"),
            pick_list(profiles, selected, |p: Pick<Uuid>| Message::Cabrillo(
                Action::Profile(p.value)
            ))
        )]
        .spacing(6);
        let definition = d
            .definition
            .as_ref()
            .and_then(|k| self.contest_catalog.definitions.get(k));
        let format = definition.and_then(|def| def.cabrillo.as_ref());
        if let Some((def, fmt)) = definition.zip(format) {
            fields = fields.push(label(fmt.contest.clone()));
            let names = fmt
                .categories
                .iter()
                .map(|c| c.name.clone())
                .collect::<Vec<_>>();
            fields = fields.push(labelled(
                tr!("cab-category"),
                pick_list(
                    names,
                    Some(d.entry.category.clone()).filter(|v| !v.is_empty()),
                    |c| Message::Cabrillo(Action::Category(c)),
                ),
            ));
            if let Some(cat) = fmt.categories.iter().find(|c| c.name == d.entry.category) {
                for (key, options) in &cat.headers {
                    if options.len() == 1 {
                        continue;
                    }
                    let k = key.clone();
                    fields = fields.push(labelled(
                        key.clone(),
                        pick_list(
                            options.clone(),
                            d.entry.values.get(key).cloned(),
                            move |v| Message::Cabrillo(Action::Value(k.clone(), v)),
                        ),
                    ));
                }
                if cat.bands > 0 {
                    let mut selectors = row![].spacing(6);
                    for (index, selected) in d.entry.bands.iter().enumerate() {
                        let choices: Vec<_> = def.bands.iter()
                            .filter(|band| Some(*band) == selected.as_ref() || !d.entry.bands.iter().flatten().any(|b| b == *band))
                            .cloned().collect();
                        selectors = selectors.push(pick_list(choices, selected.clone(), move |band| {
                            Message::Cabrillo(Action::Band(index, band))
                        }).placeholder(tr!("cab-choose-band")).width(Fill));
                    }
                    fields = fields.push(labelled(tr!("cab-bands", count = cat.bands), selectors));
                }
                for &key in CONTACT_FIELDS {
                    let required = fmt.requires(key, &d.entry);
                    if key == "SOAPBOX" && required {
                        fields = fields.push(label(tr!("cab-overlay-note")));
                    }
                    let title = if required {
                        format!("{key} *")
                    } else {
                        key.to_string()
                    };
                    fields = fields.push(labelled(
                        title,
                        text_input("", d.entry.values.get(key).map_or("", String::as_str))
                            .on_input(move |v| Message::Cabrillo(Action::Value(key.into(), v))),
                    ));
                }
                if cat.tx_id {
                    for q in d.rows.iter().flatten() {
                        let id = q.id;
                        fields = fields.push(labelled(
                            format!("TX {} {}", q.call, q.qso_time),
                            pick_list(
                                ["0", "1"],
                                d.entry.transmitters.get(&id).map(String::as_str),
                                move |v| Message::Cabrillo(Action::Transmitter(id, v.into())),
                            ),
                        ));
                    }
                }
            }
        } else {
            fields = fields.push(warn(tr!("cab-unsupported")));
        }
        let mut feedback = column![].spacing(3);
        if let Some(rows) = &d.rows {
            feedback = feedback.push(label(tr!("cab-count", count = rows.len())));
            if rows.is_empty() {
                feedback = feedback.push(warn(tr!("cab-empty")));
            }
        }
        if let Some(msg) = &d.error {
            feedback = feedback.push(warn(msg.clone()));
        }
        let ready = format.is_some() && d.rows.as_ref().is_some_and(|r| !r.is_empty()) && !d.busy;
        column![
            strong(tr!("cab-export")),
            vscroll(fields).height(Length::FillPortion(1)),
            feedback,
            row![
                btn(
                    tr!("edit-cancel"),
                    (!d.busy).then_some(Message::Cabrillo(Action::Close))
                ),
                btn(
                    tr!("cab-save"),
                    ready.then_some(Message::Cabrillo(Action::Save))
                )
            ]
            .spacing(8)
        ]
        .spacing(8)
        .height(self.main_size.height.min(600.0) * 0.82)
        .into()
    }
}
