//! Okno DXCC (add-dxcc, design.md D6): kraj stacji z New QSO, tabela pasm × grup emisji
//! ze stanem „brak / zrobione / potwierdzone”, wyróżnienie nowości i referencji.
//! Podmoduł `ui`: korzysta z jego pomocniczych widżetów.

use oxilog_core::band::{ModeGroup, mode_group};
use iced::widget::{Space, checkbox, column, container, row, rule, scrollable, text};
use iced::{Alignment, Fill, Theme};

use super::{El, SIZE, label, strong, weak};
use crate::app::{App, Message};
use crate::dxcc_state::{DxccState, Mark, Status, mark};
use crate::state::RefKind;
use crate::style;

/// Pasma tabeli: zawsze od 160M do 6M, plus pasma z QSO kraju spoza tej listy.
const BANDS: [&str; 11] = ["160M", "80M", "60M", "40M", "30M", "20M", "17M", "15M", "12M", "10M", "6M"];

/// Reguła Country Files, która dała pokazany wynik (explain-dxcc-callsign-matches D2).
pub(crate) fn match_line(m: &oxilog_core::dxcc::CallMatch) -> String {
    use oxilog_core::dxcc::MatchKind;
    let key = m.key.as_str();
    let mut line = match (m.kind, m.part.as_deref()) {
        (MatchKind::Exact, None) => tr!("dxcc-match-exact", key = key),
        (MatchKind::Exact, Some(_)) => tr!("dxcc-match-exact-part", key = key),
        (MatchKind::Prefix, None) => tr!("dxcc-match-prefix", key = key),
        (MatchKind::Prefix, Some(part)) if part == key => tr!("dxcc-match-prefix-part-same", key = key),
        (MatchKind::Prefix, Some(part)) => tr!("dxcc-match-prefix-part", key = key, part = part),
    };
    if let Some((prefix, info)) = &m.by_prefix {
        line.push_str(&tr!("dxcc-match-by-prefix", prefix = prefix.as_str(), name = info.name.as_str()));
    }
    line
}

fn group_key(g: ModeGroup) -> &'static str {
    match g {
        ModeGroup::Cw => "dxcc-group-cw",
        ModeGroup::Phone => "dxcc-group-phone",
        ModeGroup::Digital => "dxcc-group-digital",
    }
}

/// Napis z tłem w kolorze oznaczenia.
fn badge(s: String, m: Mark) -> El<'static> {
    container(text(s).size(SIZE))
        .padding([2, 8])
        .style(move |t: &Theme| {
            let (bg, fg) = style::mark_colors(t, m);
            container::Style { background: Some(bg.into()), text_color: Some(fg), border: iced::Border { radius: 4.0.into(), ..Default::default() }, ..Default::default() }
        })
        .into()
}

/// Komórka tabeli: symbol stanu; komórka pasma i grupy z New QSO jest podświetlona.
fn cell(s: Option<Status>, current: bool) -> El<'static> {
    let sym = match s {
        None => "·",
        Some(Status::Worked) => "○",
        Some(Status::Confirmed) => "◉",
    };
    container(text(sym).size(SIZE))
        .width(80)
        .center_x(80)
        .style(move |t: &Theme| container::Style {
            background: current.then(|| t.extended_palette().primary.weak.color.into()),
            text_color: current.then(|| t.extended_palette().primary.weak.text),
            ..Default::default()
        })
        .into()
}

/// Nowości dla kraju i pasma/emisji z New QSO (D4): nowy kraj, kraj na paśmie, kraj
/// w grupie emisji (na dowolnym paśmie), strefa CQ.
pub fn novelties(s: &DxccState, dxcc: u16, cqz: u8, band: &str, mode: &str) -> Vec<&'static str> {
    let mut out = Vec::new();
    if s.entity(dxcc).is_none() {
        out.push("dxcc-new-entity");
    } else {
        if !band.is_empty() && s.entity_band(dxcc, band).is_none() {
            out.push("dxcc-new-band");
        }
        if let Some(g) = mode_group(mode)
            && s.entity_group(dxcc, g).is_none()
        {
            out.push("dxcc-new-mode");
        }
    }
    if s.zone(cqz).is_none() {
        out.push("dxcc-new-zone");
    }
    out
}

impl App {
    pub(super) fn dxcc_window(&self) -> El<'_> {
        let Some(log) = &self.core.log else { return Space::new().into() };
        let eqsl = checkbox(self.settings.dxcc.count_eqsl)
            .label(tr!("dxcc-count-eqsl"))
            .on_toggle(Message::DxccCountEqsl)
            .style(style::check)
            .size(14)
            .text_size(SIZE);
        // Etykieta listy i wynik z jednego odczytu: lista bieżącego trybu.
        let active = self.dxcc_list();
        let source_line = match self.dxcc_source_text() {
            (t, true) => weak(t),
            (t, false) => label(t),
        };
        let body: El<'_> = (|| {
            let Some(list) = active else { return weak(tr!("dxcc-unavailable")) };
            let call = log.entry.call.trim();
            if call.is_empty() {
                return weak(tr!("dxcc-enter-call"));
            }
            // Podgląd z tej samej reguły co zapis QSO (`lookup` daje `explain(..).info`).
            let Some(found) = list.explain(call) else { return label(tr!("dxcc-no-entity", call = call.to_uppercase())) };
            let info = &found.info;
            let st = &log.dxcc;
            let mut col = column![
                text(format!("{} ({})", info.name, info.dxcc)).size(17).font(crate::table::bold()),
                label(tr!("dxcc-details", prefix = info.prefix.as_str(), cont = info.cont.as_str(), cqz = info.cqz, ituz = info.ituz)),
                weak(match_line(&found)),
            ]
            .spacing(6);
            if !st.is_loaded() {
                return col.push(weak(tr!("dxcc-loading"))).into();
            }
            let band = log.entry.band.trim().to_uppercase();
            let news = novelties(st, info.dxcc, info.cqz, &band, &log.entry.mode);
            if !news.is_empty() {
                let mut r = row![].spacing(6);
                for k in news {
                    r = r.push(badge(tr!(k), Mark::New));
                }
                col = col.push(r);
            }
            // Tabela pasm × grup emisji.
            let cur_group = mode_group(&log.entry.mode);
            let mut header = row![container(Space::new()).width(70)].spacing(0);
            for g in ModeGroup::ALL {
                header = header.push(container(strong(tr!(group_key(g)))).width(80).center_x(80));
            }
            let mut table = column![header, rule::horizontal(1)].spacing(2);
            let mut bands: Vec<String> = BANDS.iter().map(|b| (*b).to_owned()).collect();
            for b in st.entity_bands(info.dxcc) {
                if !bands.contains(&b) {
                    bands.push(b);
                }
            }
            for b in &bands {
                let mut r = row![container(label(b.clone())).width(70)].spacing(0).align_y(Alignment::Center);
                for g in ModeGroup::ALL {
                    r = r.push(cell(st.entity_band_group(info.dxcc, b, g), *b == band && cur_group == Some(g)));
                }
                table = table.push(r);
            }
            col = col.push(table).push(weak(tr!("dxcc-legend")));
            // Referencje wpisane w New QSO.
            let mut refs = column![].spacing(4);
            for k in RefKind::ALL {
                for one in log.entry.refs.get(k).split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    let name = format!("{} {}", crate::i18n::field_label(k.column()), one.to_uppercase());
                    refs = refs.push(match mark(st.reference(k, one)) {
                        Some(Mark::New) => badge(tr!("dxcc-ref-new", reference = name), Mark::New),
                        Some(Mark::Unconfirmed) => label(tr!("dxcc-ref-worked", reference = name)),
                        None => label(tr!("dxcc-ref-confirmed", reference = name)),
                    });
                }
            }
            col.push(refs).into()
        })();
        column![source_line, scrollable(body).height(Fill), rule::horizontal(1), eqsl].spacing(6).padding(4).width(Fill).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxilog_core::model::WorkedRow;

    #[test]
    fn regula_dopasowania() {
        let l = oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap();
        let line = |c: &str| match_line(&l.explain(c).unwrap());
        assert_eq!(line("KL7"), tr!("dxcc-match-prefix", key = "KL"));
        let alaska = l.entity(6).unwrap().name;
        let by_kl = tr!("dxcc-match-by-prefix", prefix = "KL", name = alaska.as_str());
        assert_eq!(line("KL7S"), format!("{}{by_kl}", tr!("dxcc-match-exact", key = "KL7S")));
        assert_eq!(line("KL7AR"), format!("{}{by_kl}", tr!("dxcc-match-exact", key = "KL7AR")));
        assert_eq!(line("DL/SP9ABC/P"), tr!("dxcc-match-prefix-part-same", key = "DL"));
        assert_eq!(line("SP9ABC/P"), tr!("dxcc-match-prefix-part", key = "SP", part = "SP9ABC"));
        assert!(line("KL7AR").contains("KL7AR") && line("KL7AR").contains(&alaska));
    }

    #[test]
    fn nowosci_okna() {
        let w = |band: &str, mode: &str| WorkedRow { dxcc: Some(339), band: Some(band.into()), mode: mode.into(), cqz: Some(25), ..Default::default() };
        let s = DxccState::from_rows(vec![w("20M", "CW")], false);
        assert_eq!(novelties(&s, 339, 25, "40M", "CW"), vec!["dxcc-new-band"], "Nowe pasmo");
        assert_eq!(novelties(&s, 339, 25, "20M", "FT8"), vec!["dxcc-new-mode"]);
        assert!(novelties(&s, 339, 25, "20M", "CW").is_empty());
        assert_eq!(novelties(&s, 230, 14, "20M", "CW"), vec!["dxcc-new-entity", "dxcc-new-zone"]);
    }
}
