//! Okno Contest (add-contest-score-window, decyzja 4): podsumowanie wyniku aktywnych
//! zawodów, tabela pasm i rozwijana lista zdobytych mnożników.
//! Podmoduł `ui`: korzysta z jego pomocniczych widżetów.

use oxilog_core::contest::{MultKind, Summary};
use oxilog_core::dxcc::CtyList;
use iced::widget::{Space, button, column, container, row, rule, text};
use iced::{Alignment, Fill};

use super::{El, SIZE, contest_field_label, label, strong, warn, weak};
use crate::app::{App, Message};

/// Mnożniki jednego pasma (albo całych zawodów) pogrupowane według rodzaju.
#[derive(Debug, PartialEq)]
pub struct MultGroup {
    pub band: Option<String>,
    pub kinds: Vec<(String, Vec<String>)>,
}

fn kind_label(kind: &MultKind) -> String {
    match kind {
        MultKind::Dxcc | MultKind::CountrySet(_) => tr!("contest-mult-country"),
        MultKind::Cont => tr!("contest-mult-cont"),
        MultKind::CqZone => tr!("contest-zone"),
        MultKind::ItuZone => tr!("contest-mult-itu"),
        MultKind::Prefix => tr!("contest-mult-prefix"),
        MultKind::Field(name) => contest_field_label(name),
    }
}

/// Wartość mnożnika do wyświetlenia: kraj DXCC jako prefiks, wariant wymiany przed wartością.
fn value_label(kind: &MultKind, value: &str, cty: Option<&CtyList>) -> String {
    match kind {
        MultKind::Dxcc => value
            .parse()
            .ok()
            .and_then(|id| cty?.entity(id))
            .map_or_else(|| value.to_owned(), |info| info.prefix),
        _ => value.replacen(':', " ", 1),
    }
}

/// Lista mnożników: najpierw wspólne dla całych zawodów, potem pasma w kolejności podsumowania.
pub fn mult_groups(summary: &Summary, cty: Option<&CtyList>) -> Vec<MultGroup> {
    let mut bands: Vec<Option<String>> = Vec::new();
    if summary.common_multipliers().next().is_some() {
        bands.push(None);
    }
    bands.extend(summary.bands.iter().map(|b| Some(b.band.clone())));
    bands
        .into_iter()
        .filter_map(|band| {
            let mut kinds: Vec<(String, Vec<String>)> = Vec::new();
            for m in summary.multipliers.iter().filter(|m| m.band == band) {
                let name = kind_label(&m.kind);
                let value = value_label(&m.kind, &m.value, cty);
                match kinds.iter_mut().find(|(k, _)| *k == name) {
                    Some((_, values)) => values.push(value),
                    None => kinds.push((name, vec![value])),
                }
            }
            (!kinds.is_empty()).then_some(MultGroup { band, kinds })
        })
        .collect()
}

fn stat<'a>(name: String, value: String, big: bool) -> El<'a> {
    let value = text(value).size(if big { 20 } else { 16 }).font(crate::table::bold());
    column![weak(name), value].spacing(2).width(Fill).into()
}

fn cells<'a>(items: [El<'a>; 4]) -> El<'a> {
    let mut r = row![].spacing(0).align_y(Alignment::Center);
    for (i, item) in items.into_iter().enumerate() {
        let width = if i == 0 { 90.0 } else { 70.0 };
        r = r.push(container(item).width(width));
    }
    r.into()
}

impl App {
    pub(super) fn contest_window(&self) -> El<'_> {
        let Some(active) = &self.active_contest else {
            return container(weak(tr!("contest-window-inactive"))).padding(8).into();
        };
        let profile = self
            .core
            .log
            .as_ref()
            .and_then(|log| log.profiles.iter().find(|p| p.id == active.profile))
            .map_or_else(|| tr!("value-none"), |p| p.name.clone());
        let mut col = column![
            text(active.name.clone()).size(17).font(crate::table::bold()),
            label(tr!("contest-window-profile", profile = profile)),
        ]
        .spacing(6)
        .padding(8);
        let Some(s) = &active.summary else {
            return col.push(weak(tr!("contest-loading"))).into();
        };
        let na = || tr!("contest-score-na");
        col = col.push(
            row![
                stat(tr!("contest-stat-qsos"), s.qsos.to_string(), false),
                stat(tr!("contest-stat-dupes"), s.dupes.to_string(), false),
                stat(tr!("contest-stat-points"), s.points.map_or_else(na, |p| p.to_string()), false),
                stat(tr!("contest-stat-mults"), s.multiplier_count().to_string(), false),
                stat(tr!("contest-stat-score"), s.score().map_or_else(na, |p| p.to_string()), true),
            ]
            .spacing(8),
        );
        if s.points.is_none() {
            col = col.push(warn(tr!("contest-score-unavailable")));
        } else if s.incomplete() {
            col = col.push(warn(tr!("contest-score-incomplete", count = s.unscored)));
        }
        if s.rejected > 0 {
            col = col.push(weak(tr!("contest-rejected", count = s.rejected)));
        }
        col = col.push(weak(tr!("contest-score-estimate")));

        let mut table = column![
            cells([
                strong(tr!("contest-band")),
                strong(tr!("contest-stat-qsos")),
                strong(tr!("contest-stat-points")),
                strong(tr!("contest-stat-mults")),
            ]),
            rule::horizontal(1),
        ]
        .spacing(2);
        for b in &s.bands {
            let points = if s.points.is_some() { b.points.to_string() } else { "—".into() };
            table = table.push(cells([
                label(b.band.clone()),
                label(b.qsos.to_string()),
                label(points),
                label(b.multipliers.to_string()),
            ]));
        }
        let common = s.common_multipliers().count();
        if common > 0 {
            table = table.push(cells([
                label(tr!("contest-whole")),
                Space::new().into(),
                Space::new().into(),
                label(common.to_string()),
            ]));
        }
        col = col.push(table);

        let open = self.contest_mults_open;
        let toggle = button(text(format!("{} {}", if open { "▾" } else { "▸" }, tr!("contest-mult-list", count = s.multiplier_count()))).size(SIZE))
            .on_press(Message::ContestMultsToggle)
            .padding([2, 4])
            .style(iced::widget::button::text);
        col = col.push(toggle);
        if open {
            for group in mult_groups(s, self.cty.as_deref()) {
                let band = group.band.unwrap_or_else(|| tr!("contest-whole"));
                let mut lines = column![strong(band)].spacing(2);
                for (kind, values) in group.kinds {
                    lines = lines.push(label(format!("{kind}: {}", values.join(", "))));
                }
                col = col.push(lines);
            }
        }
        super::vscroll(col).height(Fill).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxilog_core::contest::MultEntry;

    #[test]
    fn lista_mnoznikow_wspolne_i_pasma() {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let cty = CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap();
        let entry = |kind, band: Option<&str>, value: &str| MultEntry { kind, band: band.map(str::to_owned), value: value.into() };
        let summary = Summary {
            bands: vec![
                oxilog_core::contest::BandSummary { band: "40M".into(), ..Default::default() },
                oxilog_core::contest::BandSummary { band: "20M".into(), ..Default::default() },
            ],
            multipliers: vec![
                entry(MultKind::Dxcc, Some("20M"), "339"),
                entry(MultKind::Dxcc, Some("20M"), "230"),
                entry(MultKind::CqZone, Some("20M"), "25"),
                entry(MultKind::Field("itu_or_hq".into()), Some("40M"), "HQ:DARC"),
                entry(MultKind::Cont, None, "AS"),
            ],
            ..Summary::default()
        };
        let groups = mult_groups(&summary, Some(&cty));
        assert_eq!(groups.iter().map(|g| g.band.as_deref()).collect::<Vec<_>>(), [None, Some("40M"), Some("20M")]);
        assert_eq!(groups[0].kinds, [(tr!("contest-mult-cont"), vec!["AS".to_owned()])]);
        assert_eq!(groups[1].kinds, [(tr!("contest-itu-hq"), vec!["HQ DARC".to_owned()])]);
        assert_eq!(
            groups[2].kinds,
            [(tr!("contest-mult-country"), vec!["JA".to_owned(), "DL".to_owned()]), (tr!("contest-zone"), vec!["25".to_owned()])]
        );
        assert!(mult_groups(&Summary::default(), None).is_empty());
    }
}
