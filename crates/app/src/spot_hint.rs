//! Dymek spotu w oknie Cluster (add-cluster-cc11 D8): co program wie o spocie, bez komentarza.
//! Podmoduł `ui`.

use std::time::Duration;

use iced::widget::{Space, column, container, text, tooltip};
use oxilog_core::geo::{LatLon, grid_center};
use oxilog_core::spot::{ModeSource, PathClass, Spot, SpotExtra, StationInfo};

use super::El;
use super::cluster_view::age;
use crate::app::App;
use crate::dxcc_state::Mark;
use crate::map::DxPos;
use crate::table::bold;

/// Cisza przed pokazaniem dymka: przeglądanie listy go nie wywołuje.
pub(crate) const DELAY: Duration = Duration::from_millis(500);
/// Dłuższe wiersze się zawijają.
const MAX_W: f32 = 460.0;
const TEXT: f32 = 12.0;

/// Wiersz tabeli z dymkiem. Bez `lines` (otwarte menu) dymek jest pusty, ale drzewo widżetów
/// zostaje to samo, więc tabela nie traci przewinięcia.
pub(crate) fn with_hint<'a>(row: impl Into<El<'a>>, lines: Option<Vec<String>>) -> El<'a> {
    let hint: El<'a> = match lines {
        Some(lines) => {
            let texts = lines.into_iter().enumerate().map(|(n, line)| {
                let line = text(line).size(TEXT);
                if n == 0 { line.font(bold()).into() } else { line.into() }
            });
            container(column(texts).spacing(2)).max_width(MAX_W).padding(6).style(container::rounded_box).into()
        }
        None => Space::new().into(),
    };
    tooltip(row, hint, tooltip::Position::FollowCursor).delay(DELAY).into()
}

impl App {
    /// Wiersze dymka; nieznane dane są pominięte razem z podpisem. `me`: własna pozycja.
    pub(crate) fn spot_hint(&self, spot: &Spot, me: Option<LatLon>, now: i64) -> Vec<String> {
        let mut head = vec![spot.dx_call.clone(), format!("{} kHz", crate::fields::spot_khz(spot.freq_hz))];
        head.extend(spot.band.map(str::to_owned));
        head.extend(spot.mode.map(|mode| match spot.mode_source {
            ModeSource::Freq => tr!("spot-hint-mode-from-freq", mode = mode),
            ModeSource::Recent => tr!("spot-hint-mode-recent", mode = mode),
            ModeSource::Reported => tr!("spot-hint-mode-reported", mode = mode),
            ModeSource::Stated | ModeSource::Unknown => mode.to_owned(),
        }));
        let time = oxilog_core::time::format_utc(spot.time);
        let mut lines = vec![head.join("   "), format!("{} {} UTC ({})", &time[..10], &time[11..16], age(now, spot.time))];
        lines.extend(spot.sota_ref.as_ref().map(|r| format!("SOTA: {r}")));
        lines.extend(extra_lines(&spot.info.extra));

        let (dx, center) = self.station_facts(&spot.dx_call, &spot.info.dx);
        if !dx.is_empty() {
            lines.push(format!("{}: {}", tr!("cluster-col-dx"), dx.join(", ")));
        }
        let grid = spot.info.dx.grid.as_ref().and_then(|g| Some(DxPos { pos: grid_center(&g.text)?, approx: g.approx }));
        let position = grid.or(center.map(|pos| DxPos { pos, approx: true }));
        if let Some(route) = crate::contest_entry::route(me, position) {
            let azimuth = route.sp.map(|sp| format!("{sp}°  ")).unwrap_or_default();
            lines.push(crate::map::approx_label(position, format!("{azimuth}{} km", route.km)));
        }
        let mut spotter = vec![spot.spotter.clone()];
        spotter.extend(self.station_facts(&spot.spotter, &spot.info.de).0);
        spotter.retain(|s| !s.is_empty());
        if !spotter.is_empty() {
            lines.push(format!("{}: {}", tr!("cluster-col-spotter"), spotter.join(", ")));
        }

        let servers = self.settings.cluster.source_names(spot);
        if !servers.is_empty() {
            lines.push(format!("{}: {}", tr!("cluster-col-server"), servers.join(", ")));
        }
        lines.extend(spot.info.node.as_ref().map(|node| tr!("spot-hint-node", node = node.as_str())));
        lines.extend(self.mark_names(spot));
        lines
    }

    /// Kraj, kontynent, strefy, stan i lokator stacji oraz środek jej kraju. Kraj i strefy są
    /// z listy krajów programu, a bez niej od serwera.
    fn station_facts(&self, call: &str, info: &StationInfo) -> (Vec<String>, Option<LatLon>) {
        let list = self.dxcc_list();
        // Zgłaszającym bywa usługa (np. SOTAWATCH), której początek przypomina prefiks kraju.
        let is_call = call.bytes().any(|b| b.is_ascii_digit());
        let known = list.filter(|_| is_call).and_then(|l| l.lookup(call));
        let (country, cont, cqz, ituz) = match (&known, list) {
            (Some(i), _) => (Some(i.name.clone()), Some(i.cont.clone()), Some(i.cqz), Some(i.ituz)),
            (None, Some(_)) => (None, None, None, None),
            (None, None) => (info.country.clone(), info.cont.clone(), info.cqz, info.ituz),
        };
        let mut facts: Vec<String> = country.into_iter().chain(cont).collect();
        facts.extend(cqz.map(|z| format!("CQ {z}")));
        facts.extend(ituz.map(|z| format!("ITU {z}")));
        facts.extend(info.state.clone());
        facts.extend(info.grid.as_ref().map(|g| if g.approx { format!("≈ {}", g.text) } else { g.text.clone() }));
        (facts, known.map(|i| i.pos))
    }

    /// Oznaczenia wiersza słowami, z tych samych danych co kolory tabeli.
    fn mark_names(&self, spot: &Spot) -> Vec<String> {
        let look = self.spot_look(spot);
        let marks = look.marks;
        if self.active_contest.is_some() {
            let names = [(marks.row.is_some(), tr!("spot-hint-points")), (look.multiplier, tr!("spot-hint-multiplier")), (look.dupe, tr!("spot-hint-dupe"))];
            return names.into_iter().filter(|(on, _)| *on).map(|(_, name)| name).collect();
        }
        let name = |mark: Option<Mark>, new: String, unconfirmed: String| mark.map(|m| if m == Mark::New { new } else { unconfirmed });
        [
            name(marks.row, tr!("spot-hint-country-new"), tr!("spot-hint-country-unconfirmed")),
            name(marks.band, tr!("spot-hint-band-new"), tr!("spot-hint-band-unconfirmed")),
            name(marks.mode, tr!("spot-hint-mode-new"), tr!("spot-hint-mode-unconfirmed")),
            name(marks.sota, tr!("spot-hint-sota-new"), tr!("spot-hint-sota-unconfirmed")),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

/// Dane dostępne tylko w formacie JSON (add-cluster-json D5).
fn extra_lines(e: &SpotExtra) -> Vec<String> {
    let by = e.human.map(|human| if human { tr!("spot-hint-human") } else { tr!("spot-hint-skimmer") });
    let by = match (by, &e.source) {
        (Some(by), Some(source)) => Some(format!("{by} ({source})")),
        (by, source) => by.or(source.clone()),
    };
    let origin: Vec<String> = by.into_iter().chain(e.beacon.then(|| tr!("spot-hint-beacon"))).collect();
    let signal: Vec<String> = e.report_text().into_iter().chain(e.cw_speeds.iter().cloned()).collect();
    let confidence = e.confidence.and_then(|c| {
        Some(match c {
            '?' => tr!("spot-hint-conf-weak"),
            'S' => tr!("spot-hint-conf-some"),
            'P' => tr!("spot-hint-conf-good"),
            'V' => tr!("spot-hint-conf-strong"),
            'C' => tr!("spot-hint-conf-corrected"),
            'B' => tr!("spot-hint-conf-rejected"),
            _ => return None,
        })
    });
    let confidence = match (confidence, e.confidence_pct) {
        (Some(text), Some(pct)) => Some(format!("{text} ({pct}%)")),
        (text, pct) => text.or(pct.map(|p| format!("{p}%"))),
    };
    let path = e.path.map(|p| match p {
        PathClass::High => tr!("spot-hint-path-high"),
        PathClass::Medium => tr!("spot-hint-path-medium"),
        PathClass::Low => tr!("spot-hint-path-low"),
        PathClass::Unlikely => tr!("spot-hint-path-unlikely"),
        PathClass::Closed => tr!("spot-hint-path-closed"),
    });
    let listed = |items: Vec<String>| (!items.is_empty()).then(|| items.join(", "));
    [
        listed(origin).map(|v| tr!("spot-hint-origin", value = v)),
        listed(signal).map(|v| tr!("spot-hint-report", value = v)),
        confidence.map(|v| tr!("spot-hint-confidence", value = v)),
        path.map(|v| tr!("spot-hint-path", value = v)),
        listed(e.events.clone()).map(|v| tr!("spot-hint-events", value = v)),
        e.observed_hz.map(|hz| tr!("spot-hint-observed", freq = crate::fields::exact_khz(hz))),
        e.club_rank.map(|r| if r.world { tr!("spot-hint-club-world", rank = r.rank.to_string()) } else { tr!("spot-hint-club-band", rank = r.rank.to_string()) }),
    ]
    .into_iter()
    .flatten()
    .collect()
}
