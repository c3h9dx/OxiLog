//! Format JSON GoClustera (`SET JSON ON`, zmiana `add-cluster-json`, design.md D2, D3 i D6):
//! rekord serwera jako spot i tekst konsoli. Bez sieci i interfejsu.

use serde_json::Value;

use crate::segments::DIGI;
use crate::spot::{ClubRank, Grid, ModeSource, PathClass, Spot, SpotExtra, SpotInfo, StationInfo, build, without_ssid};
use crate::time::format_utc;

/// Układ wersji 2, używany, dopóki serwer nie przyśle własnego (`schema`).
const SPOT: [&str; 25] = [
    "type", "id", "time", "freq", "obsFreq", "band", "mode", "modeProv", "report", "comment", "cwSpeeds", "events", "source", "node", "human",
    "beacon", "conf", "confPct", "dx", "de", "toxic", "path", "glyph", "clubRank", "clubScope",
];
const STATION: [&str; 11] = ["call", "adif", "country", "cont", "cq", "itu", "state", "grid", "gridDerived", "grid2", "iaru"];

/// Czytnik jednego połączenia: pamięta układ pól podany przez serwer.
#[derive(Debug)]
pub struct JsonReader {
    spot: Vec<String>,
    station: Vec<String>,
}

impl Default for JsonReader {
    fn default() -> Self {
        Self { spot: SPOT.map(str::to_owned).into(), station: STATION.map(str::to_owned).into() }
    }
}

/// Odczytany rekord.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub spot: Option<Spot>,
    /// Linie do konsoli; rekordy techniczne nie mają żadnej.
    pub lines: Vec<String>,
}

/// Pola tablicy po nazwach z układu; `null` jest jak brak pola.
#[derive(Clone, Copy)]
struct Fields<'a> {
    names: &'a [String],
    values: &'a [Value],
}

impl<'a> Fields<'a> {
    fn get(self, name: &str) -> Option<&'a Value> {
        let at = self.names.iter().position(|n| n == name)?;
        self.values.get(at).filter(|v| !v.is_null())
    }

    /// Niepusty tekst w jednej linii.
    fn text(self, name: &str) -> Option<String> {
        self.get(name)?.as_str().map(one_line).filter(|s| !s.is_empty())
    }

    fn int(self, name: &str) -> Option<i64> {
        self.get(name)?.as_i64()
    }

    fn flag(self, name: &str) -> Option<bool> {
        self.get(name)?.as_bool()
    }

    fn list(self, name: &str) -> Vec<String> {
        let items = self.get(name).and_then(Value::as_array).into_iter().flatten();
        items.filter_map(Value::as_str).map(one_line).filter(|s| !s.is_empty()).collect()
    }

    fn hz(self, name: &str) -> Option<i64> {
        self.get(name)?.as_f64().filter(|khz| *khz > 0.0 && *khz < 1e9).map(|khz| (khz * 1000.0).round() as i64)
    }
}

impl JsonReader {
    /// Linia serwera; `None`, gdy to nie jest rekord JSON. Rekord, którego nie da się odczytać,
    /// zostaje w konsoli w całości.
    pub fn read(&mut self, line: &str) -> Option<Record> {
        let line = line.trim();
        if !line.starts_with("[\"") {
            return None;
        }
        Some(self.record(line).unwrap_or_else(|| Record { spot: None, lines: vec![line.to_owned()] }))
    }

    fn record(&mut self, line: &str) -> Option<Record> {
        let values: Vec<Value> = serde_json::from_str(line).ok()?;
        let text = |n: usize| values.get(n).and_then(Value::as_str);
        let lines = |s: &str| Record { spot: None, lines: s.lines().map(printable).collect() };
        Some(match text(0)? {
            "s" | "h" => {
                let (spot, line) = self.spot(&values)?;
                Record { spot: Some(spot), lines: vec![line] }
            }
            "schema" => {
                let names: Option<Vec<String>> = values.get(3)?.as_array()?.iter().map(|v| v.as_str().map(str::to_owned)).collect();
                match text(1)? {
                    "s" => self.spot = names?,
                    "station" => self.station = names?,
                    _ => {}
                }
                Record::default()
            }
            "hello" | "keepalive" | "hb" => Record::default(),
            "he" if matches!(text(1)?, "exhausted" | "count" | "budget") => Record::default(),
            // Pusta odpowiedź to pusta linia, a powiadomienie bez treści pomijamy.
            "text" => Record { spot: None, lines: vec![printable(text(1)?)] },
            "notice" => lines(text(2)?),
            "bulletin" => lines(text(4)?),
            "yaml" => lines(text(1)?),
            _ => return None,
        })
    }

    /// Spot i jego linia w konsoli.
    fn spot(&self, values: &[Value]) -> Option<(Spot, String)> {
        let f = Fields { names: &self.spot, values };
        let station = |name: &str| Some(Fields { names: &self.station, values: f.get(name)?.as_array()? });
        let (dx, de) = (station("dx")?, station("de")?);
        // Nanosekundy w tekście; powtórzenia są porównywane po minucie.
        let nanos: i64 = f.get("time")?.as_str()?.parse().ok()?;
        let time = nanos.div_euclid(60_000_000_000) * 60;
        let khz = f.get("freq")?.as_f64()?;
        let comment = f.text("comment").unwrap_or_default();
        let mut spot = build(time, &khz.to_string(), &dx.text("call")?, &comment, without_ssid(&de.text("call")?))?;

        let (server_mode, human) = (f.text("mode"), f.flag("human"));
        if spot.mode.is_none()
            && let Some((mode, source)) = accepted_mode(server_mode.as_deref(), f.text("modeProv").as_deref(), human)
        {
            (spot.mode, spot.mode_source) = (Some(mode), source);
        }
        let extra = SpotExtra {
            human,
            source: f.text("source"),
            beacon: f.flag("beacon").unwrap_or(false),
            report: f.int("report"),
            cw_speeds: f.list("cwSpeeds"),
            confidence: f.text("conf").and_then(|c| c.chars().next()).filter(|c| "?SPVCB".contains(*c)),
            confidence_pct: f.int("confPct").and_then(|p| u8::try_from(p).ok()).filter(|p| *p <= 100),
            path: f.text("path").and_then(|p| path_class(&p)),
            events: f.list("events"),
            observed_hz: f.hz("obsFreq").filter(|hz| *hz != spot.freq_hz),
            club_rank: f.int("clubRank").and_then(|r| u32::try_from(r).ok()).filter(|r| *r > 0).and_then(|rank| {
                let world = match f.text("clubScope")?.as_str() {
                    "world" => true,
                    "band_mode" => false,
                    _ => return None,
                };
                Some(ClubRank { rank, world })
            }),
        };

        let mut words: Vec<String> = server_mode.into_iter().chain(extra.report_text()).collect();
        words.extend(extra.cw_speeds.iter().cloned());
        words.push(comment);
        words.retain(|w| !w.is_empty());
        let hour = format_utc(time);
        let line = format!("DX de {}:  {khz:.1}  {}  {}  {}{}Z", spot.spotter, spot.dx_call, words.join(" "), &hour[11..13], &hour[14..16]);
        spot.info = SpotInfo { dx: station_info(dx), de: station_info(de), node: f.text("node"), extra };
        Some((spot, line))
    }
}

/// Dane stacji: numer kraju, pole i region IARU pomijamy (D5).
fn station_info(f: Fields) -> StationInfo {
    let zone = |name: &str, max: u8| f.int(name).and_then(|z| u8::try_from(z).ok()).filter(|z| (1..=max).contains(z));
    StationInfo {
        grid: f.text("grid").and_then(|g| Grid::parse(&g)).map(|g| Grid { approx: f.flag("gridDerived").unwrap_or(false), ..g }),
        state: f.text("state"),
        country: f.text("country"),
        cont: f.text("cont"),
        cqz: zone("cq", 40),
        ituz: zone("itu", 90),
    }
}

/// Emisja serwera, której program ufa (D3). Zgadniętą z częstotliwości program ustala sam,
/// według granic pasm operatora.
fn accepted_mode(mode: Option<&str>, provenance: Option<&str>, human: Option<bool>) -> Option<(&'static str, ModeSource)> {
    let mode = match mode?.to_ascii_uppercase().as_str() {
        "UNKNOWN" => return None,
        "SSB" | "USB" | "LSB" => "SSB",
        name => ["CW", "AM", "FM", "RTTY", "FT8", "FT4", "JS8", "MSK144", "SSTV", "PSK31", "JT65"].into_iter().find(|m| *m == name).unwrap_or(DIGI),
    };
    let source = match provenance {
        Some("comment_explicit") => ModeSource::Stated,
        Some("source_explicit") => ModeSource::Reported,
        Some("recent_evidence") => ModeSource::Recent,
        Some(_) => return None,
        // Bez pochodzenia: z podziału pasma serwer zgaduje tylko CW i fonię, a automat zna emisję.
        None if human == Some(false) || !matches!(mode, "CW" | "SSB" | "AM" | "FM") => ModeSource::Unknown,
        None => return None,
    };
    Some((mode, source))
}

/// `INSUFFICIENT` (za mało danych) jest jak brak oceny.
fn path_class(name: &str) -> Option<PathClass> {
    Some(match name {
        "HIGH" => PathClass::High,
        "MEDIUM" => PathClass::Medium,
        "LOW" => PathClass::Low,
        "UNLIKELY" => PathClass::Unlikely,
        "CLOSED" => PathClass::Closed,
        _ => return None,
    })
}

/// Tekst bez znaków sterujących, które JSON może przenieść.
fn printable(s: &str) -> String {
    s.chars().filter(|c| *c == '\t' || !c.is_control()).collect()
}

fn one_line(s: &str) -> String {
    s.split_whitespace().map(printable).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
#[path = "cluster_json_tests.rs"]
mod tests;
