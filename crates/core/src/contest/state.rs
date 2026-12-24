use std::collections::{BTreeMap, HashMap, HashSet};

use super::prefix::prefix;
use super::score::{self, Context, Points, Side};
use super::{Definition, Dupe, Field, MultKind, Scope};
use crate::band::{ModeGroup, mode_group};
use crate::dxcc::CtyList;
use crate::segments::DIGI;

#[derive(Debug, Clone, Default)]
pub struct ContestQso {
    pub call: String,
    pub band: Option<String>,
    pub mode: String,
    pub dxcc: Option<u16>,
    pub cont: Option<String>,
    pub cqz: Option<u8>,
    pub ituz: Option<u8>,
    pub serial: Option<i64>,
    pub exchange: Option<String>,
    /// Efektywny `CONTEST_ID` łączności (z QSO albo z profilu).
    pub contest_id: Option<String>,
    /// Efektywne dane stacji własnej w chwili łączności.
    pub station: StationSide,
}

/// Dane własnej stacji z QSO (nadpisania) albo z profilu.
#[derive(Debug, Clone, Default)]
pub struct StationSide {
    pub call: Option<String>,
    pub dxcc: Option<u16>,
    pub cqz: Option<u8>,
    pub ituz: Option<u8>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpotMark {
    /// Stacja da punkty: nie jest duplikatem, zawody ją dopuszczają, a punktacja nie daje 0.
    /// Bez danych do ustalenia punktów także `true` (add-band-segments D8).
    pub points: bool,
    /// Nowy mnożnik, niezależnie od punktów.
    pub multiplier: bool,
    /// Stacja jest już w logu według reguły zawodów, bez względu na punkty. Duplikat nie ma
    /// innych oznaczeń (add-contest-dupe-color D1).
    pub dupe: bool,
}

type DupeKey = (String, Option<String>, Option<ModeGroup>);
type MultKey = (MultKind, Option<String>, String);
type StationKey = (Option<String>, Option<u16>, Option<u8>, Option<u8>);

/// Zdobyty mnożnik: rodzaj, pasmo (`None` – liczony raz w zawodach) i wartość.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct MultEntry {
    pub kind: MultKind,
    pub band: Option<String>,
    pub value: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BandSummary {
    pub band: String,
    pub qsos: u32,
    pub points: u64,
    pub multipliers: u32,
}

/// Podsumowanie wyniku sesji zawodów z lokalnego logu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Summary {
    /// Zaliczone QSO (bez duplikatów i odrzuconych).
    pub qsos: u32,
    pub dupes: u32,
    /// QSO niedopuszczone przez definicję albo z błędną wymianą.
    pub rejected: u32,
    /// Zaliczone QSO, których punktów nie dało się ustalić z dostępnych danych.
    pub unscored: u32,
    /// Suma punktów; `None`, gdy definicja nie określa punktacji.
    pub points: Option<u64>,
    pub bands: Vec<BandSummary>,
    pub multipliers: Vec<MultEntry>,
    /// Definicja nie ma mnożników, więc wynikiem jest suma punktów.
    pub points_only: bool,
}

impl Summary {
    pub fn multiplier_count(&self) -> u64 {
        self.multipliers.len() as u64
    }

    /// Mnożniki liczone raz w zawodach, bez przypisania do pasma.
    pub fn common_multipliers(&self) -> impl Iterator<Item = &MultEntry> {
        self.multipliers.iter().filter(|m| m.band.is_none())
    }

    /// Wynik: suma punktów QSO razy suma mnożników, a w zawodach bez mnożników suma punktów.
    pub fn score(&self) -> Option<u64> {
        let factor = if self.points_only { 1 } else { self.multiplier_count() };
        self.points.map(|points| points * factor)
    }

    pub fn incomplete(&self) -> bool {
        self.unscored > 0
    }

    fn band(&mut self, def: &Definition, band: &str) -> &mut BandSummary {
        let i = match self.bands.iter().position(|b| b.band == band) {
            Some(i) => i,
            None => {
                let rank = |name: &str| def.bands.iter().position(|b| b.eq_ignore_ascii_case(name)).unwrap_or(usize::MAX);
                let at = self.bands.iter().position(|b| rank(&b.band) > rank(band)).unwrap_or(self.bands.len());
                self.bands.insert(at, BandSummary { band: band.to_owned(), ..BandSummary::default() });
                at
            }
        };
        &mut self.bands[i]
    }
}

/// Dane stacji własnej potrzebne do reguł: kraj, kontynent, strefy i kraj CQ WW.
#[derive(Debug, Clone, Default)]
struct Own {
    dxcc: Option<u16>,
    cont: Option<String>,
    cqz: Option<u8>,
    ituz: Option<u8>,
    cq_ww: Option<String>,
}

fn own(side: &StationSide, fallback: Option<u16>, cty: Option<&CtyList>) -> Own {
    let by_call = cty.zip(side.call.as_deref()).and_then(|(cty, call)| cty.lookup(call));
    let dxcc = side.dxcc.or(by_call.as_ref().map(|info| info.dxcc)).or(fallback);
    let entity = match &by_call {
        Some(info) if Some(info.dxcc) == dxcc => Some(info.clone()),
        _ => cty.zip(dxcc).and_then(|(cty, id)| cty.entity(id)),
    };
    Own {
        dxcc,
        cont: entity.as_ref().map(|info| info.cont.clone()),
        cqz: side.cqz.or(entity.as_ref().map(|info| info.cqz)),
        ituz: side.ituz.or(entity.as_ref().map(|info| info.ituz)),
        // Kraj CQ WW ze znaku stacji, a bez znaku z prefiksu głównego kraju DXCC.
        cq_ww: cty
            .and_then(|cty| {
                side.call
                    .as_deref()
                    .and_then(|call| cty.lookup_cq_ww(call))
                    .filter(|info| Some(info.dxcc) == dxcc)
                    .or_else(|| cty.lookup_cq_ww(&entity.as_ref()?.prefix))
            })
            .map(|info| info.prefix),
    }
}

impl Own {
    fn side(&self) -> Side<'_> {
        Side { dxcc: self.dxcc, cont: self.cont.as_deref(), cqz: self.cqz, ituz: self.ituz, cq_ww: self.cq_ww.as_deref() }
    }
}

#[derive(Debug, Default)]
pub struct ContestState {
    worked: HashSet<DupeKey>,
    multipliers: HashSet<MultKey>,
    known: HashMap<String, BTreeMap<String, String>>,
    pub max_serial: i64,
    pub summary: Summary,
}

impl ContestState {
    /// Stan zawodów z QSO profilu uporządkowanych według czasu i identyfikatora. Numer
    /// nadany liczy się ze wszystkich QSO profilu, a duplikaty, mnożniki i wynik tylko
    /// z łączności, których efektywny `CONTEST_ID` pasuje do definicji.
    pub fn from_qsos(
        def: &Definition,
        station_country: Option<u16>,
        cty: Option<&CtyList>,
        qsos: &[ContestQso],
    ) -> Self {
        let mut state = Self::default();
        let mut points = 0u64;
        let mut stations: HashMap<StationKey, Own> = HashMap::new();
        for qso in qsos {
            state.max_serial = state.max_serial.max(qso.serial.unwrap_or(0));
            if !qso
                .contest_id
                .as_deref()
                .is_some_and(|id| id.trim().eq_ignore_ascii_case(def.contest_id.trim()))
            {
                continue;
            }
            let side = &qso.station;
            let me = stations
                .entry((side.call.clone(), side.dxcc, side.cqz, side.ituz))
                .or_insert_with(|| own(side, station_country, cty))
                .clone();
            let summary = &mut state.summary;
            if !def.allows(me.dxcc, qso.dxcc, qso.band.as_deref(), &qso.mode) {
                summary.rejected += 1;
                continue;
            }
            let Ok(received) = Received::read(def, qso) else {
                summary.rejected += 1;
                continue;
            };
            let call = normalize(&qso.call);
            if !state
                .worked
                .insert(dupe_key(def.dupe, &call, qso.band.as_deref(), &qso.mode))
            {
                summary.dupes += 1;
                continue;
            }
            if !received.values.is_empty() {
                state.known.insert(call, received.values.clone());
            }
            let band = qso.band.as_deref().map(normalize);
            summary.qsos += 1;
            let value = if def.has_scoring() && !received.missing {
                let cq_ww = cty.and_then(|cty| cty.lookup_cq_ww(&qso.call)).map(|info| info.prefix);
                let cx = Context {
                    station: me.side(),
                    other: Side {
                        dxcc: qso.dxcc,
                        cont: qso.cont.as_deref(),
                        cqz: received.cqz.or(qso.cqz),
                        ituz: received.ituz.or(qso.ituz),
                        cq_ww: cq_ww.as_deref(),
                    },
                    exchange: qso.exchange.as_ref().map(|_| received.kind.as_deref()),
                };
                score::evaluate(&def.scoring, &cx)
            } else {
                Points::Missing
            };
            match value {
                Points::Value(value) => points += u64::from(value),
                Points::Missing if def.has_scoring() => summary.unscored += 1,
                Points::Missing => {}
            }
            if let Some(band) = &band {
                let entry = summary.band(def, band);
                entry.qsos += 1;
                if let Points::Value(value) = value {
                    entry.points += u64::from(value);
                }
            }
            let keys: Vec<_> = mult_keys(def, me.dxcc, cty, qso, &received.values).collect();
            for key in keys {
                if state.multipliers.insert(key.clone()) {
                    let summary = &mut state.summary;
                    if let Some(band) = &key.1 {
                        summary.band(def, band).multipliers += 1;
                    }
                    summary.multipliers.push(MultEntry { kind: key.0, band: key.1, value: key.2 });
                }
            }
        }
        let rank = |band: &Option<String>| {
            band.as_deref().map_or(0, |band| {
                1 + def.bands.iter().position(|b| b.eq_ignore_ascii_case(band)).unwrap_or(def.bands.len())
            })
        };
        let value = |value: &str| (value.parse::<u64>().ok(), value.to_owned());
        state.summary.multipliers.sort_by(|a, b| {
            (&a.kind, rank(&a.band), &a.band, value(&a.value)).cmp(&(&b.kind, rank(&b.band), &b.band, value(&b.value)))
        });
        state.summary.points = def.has_scoring().then_some(points);
        state.summary.points_only = def.multipliers.is_empty();
        state
    }

    pub fn next_serial(&self) -> Option<i64> {
        self.max_serial.checked_add(1)
    }

    pub fn is_dupe(&self, def: &Definition, call: &str, band: Option<&str>, mode: &str) -> bool {
        self.worked.contains(&dupe_key(def.dupe, call, band, mode))
    }

    pub fn new_multipliers(
        &self,
        def: &Definition,
        station_country: Option<u16>,
        cty: Option<&CtyList>,
        qso: &ContestQso,
        values: &BTreeMap<String, String>,
    ) -> Vec<String> {
        if !def.allows(station_country, qso.dxcc, qso.band.as_deref(), &qso.mode)
            || self.is_dupe(def, &qso.call, qso.band.as_deref(), &qso.mode)
        {
            return Vec::new();
        }
        mult_keys(def, station_country, cty, qso, values)
            .filter(|key| !self.multipliers.contains(key))
            .map(|(_, _, value)| value)
            .collect()
    }

    /// Oznaczenia spotu. `station` to dane własnej stacji z aktywnego profilu.
    pub fn spot_mark(
        &self,
        def: &Definition,
        station: &StationSide,
        station_country: Option<u16>,
        cty: Option<&CtyList>,
        spot: &crate::spot::Spot,
    ) -> SpotMark {
        let mode = match spot.mode.unwrap_or_default() {
            // Nieznana emisja cyfrowa jest dozwolona, gdy zawody dopuszczają jakąkolwiek
            // cyfrową (add-band-segments D5).
            DIGI => def.modes.iter().find(|m| mode_group(m) == Some(ModeGroup::Digital)).map_or(DIGI, String::as_str),
            mode => mode,
        };
        if self.is_dupe(def, &spot.dx_call, spot.band, mode) {
            return SpotMark { dupe: true, ..SpotMark::default() };
        }
        if (mode.is_empty() && def.dupe == Dupe::PerBandMode) || (spot.band.is_none() && def.dupe != Dupe::Once) {
            return SpotMark::default();
        }
        let info = cty.and_then(|table| table.lookup(&spot.dx_call));
        if !def.allows(
            station_country,
            info.as_ref().map(|country| country.dxcc),
            spot.band,
            mode,
        ) {
            return SpotMark::default();
        }
        let qso = ContestQso {
            call: spot.dx_call.clone(),
            band: spot.band.map(str::to_owned),
            mode: mode.to_owned(),
            dxcc: info.as_ref().map(|country| country.dxcc),
            cont: info.as_ref().map(|country| country.cont.clone()),
            cqz: info.as_ref().map(|country| country.cqz),
            ituz: info.as_ref().map(|country| country.ituz),
            ..ContestQso::default()
        };
        let empty = BTreeMap::new();
        let known = self.known.get(&normalize(&spot.dx_call)).unwrap_or(&empty);
        SpotMark {
            points: !def.has_scoring() || {
                let me = own(station, station_country, cty);
                let cq_ww = cty.and_then(|cty| cty.lookup_cq_ww(&spot.dx_call)).map(|info| info.prefix);
                let other = Side { dxcc: qso.dxcc, cont: qso.cont.as_deref(), cqz: qso.cqz, ituz: qso.ituz, cq_ww: cq_ww.as_deref() };
                score::evaluate(&def.scoring, &Context { station: me.side(), other, exchange: None }) != Points::Value(0)
            },
            multiplier: !self
                .new_multipliers(def, station_country, cty, &qso, known)
                .is_empty(),
            dupe: false,
        }
    }
}

/// Odebrana wymiana zapisana w QSO, rozdzielona na pola definicji.
struct Received {
    values: BTreeMap<String, String>,
    kind: Option<String>,
    cqz: Option<u8>,
    ituz: Option<u8>,
    /// Definicja wymaga pól tekstowych, a QSO nie ma zapisanej wymiany.
    missing: bool,
}

impl Received {
    /// Błąd, gdy zapisana wartość nie przechodzi walidacji pola.
    fn read(def: &Definition, qso: &ContestQso) -> Result<Self, ()> {
        let fields: Vec<_> = def
            .fields(qso.dxcc, false)
            .iter()
            .filter(|field| !matches!(field, Field::Rst | Field::Serial))
            .collect();
        let mut received = Self {
            values: BTreeMap::new(),
            kind: None,
            cqz: None,
            ituz: None,
            missing: false,
        };
        let Some(exchange) = qso.exchange.as_deref().filter(|e| !e.trim().is_empty()) else {
            received.missing = !fields.is_empty();
            return Ok(received);
        };
        match fields.as_slice() {
            [field] => {
                received.values.insert(field.name().to_owned(), exchange.to_owned());
            }
            _ => received.values.extend(
                fields
                    .iter()
                    .zip(exchange.split_whitespace())
                    .map(|(f, v)| (f.name().to_owned(), v.to_owned())),
            ),
        }
        for field in fields {
            let Some(value) = received.values.get(field.name()) else {
                received.missing = true;
                continue;
            };
            let (value, adif, kind) = field.parse(value).ok_or(())?;
            match adif {
                Some(super::Adif::Cqz) => received.cqz = value.parse().ok(),
                Some(super::Adif::Ituz) => received.ituz = value.parse().ok(),
                _ => {}
            }
            if let Some(kind) = kind {
                received.kind = Some(kind.to_owned());
            }
        }
        Ok(received)
    }
}

fn normalize(value: &str) -> String {
    value.trim().to_ascii_uppercase()
}

fn dupe_key(rule: Dupe, call: &str, band: Option<&str>, mode: &str) -> DupeKey {
    (
        normalize(call),
        if rule == Dupe::Once {
            None
        } else {
            band.map(normalize)
        },
        if rule == Dupe::PerBandMode {
            mode_group(mode)
        } else {
            None
        },
    )
}

fn mult_keys<'a>(
    def: &'a Definition,
    station_country: Option<u16>,
    cty: Option<&'a CtyList>,
    qso: &'a ContestQso,
    values: &'a BTreeMap<String, String>,
) -> impl Iterator<Item = MultKey> + 'a {
    def.multipliers.iter().filter_map(move |rule| {
        if !rule.when.matches(station_country) || !rule.other.matches(qso.dxcc) {
            return None;
        }
        let band = match rule.per {
            Scope::Once => None,
            Scope::Band => Some(normalize(qso.band.as_deref()?)),
        };
        let value = match &rule.kind {
            MultKind::Dxcc => qso.dxcc?.to_string(),
            MultKind::CountrySet(_) => cty?.lookup_cq_ww(&qso.call)?.prefix,
            MultKind::Cont => qso.cont.as_deref()?.to_owned(),
            MultKind::CqZone => qso.cqz?.to_string(),
            MultKind::ItuZone => qso.ituz?.to_string(),
            MultKind::Prefix => prefix(&qso.call, cty)?,
            MultKind::Field(name) => {
                let field = def
                    .fields(qso.dxcc, false)
                    .iter()
                    .find(|field| field.name() == name)?;
                let (value, _, variant) = field.parse(values.get(name)?)?;
                if rule.except.iter().any(|skipped| skipped.trim().eq_ignore_ascii_case(&value)) {
                    return None;
                }
                match variant {
                    Some(variant) => format!("{variant}:{value}"),
                    None => value,
                }
            }
        };
        Some((rule.kind.clone(), band, normalize(&value)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contest::Catalog;
    use crate::contest::tests::{build, repo, values};

    fn qso(call: &str, dxcc: u16, serial: i64, exchange: &str) -> ContestQso {
        ContestQso {
            call: call.into(),
            dxcc: Some(dxcc),
            band: Some("20M".into()),
            mode: "CW".into(),
            cont: Some("EU".into()),
            cqz: Some(15),
            ituz: Some(28),
            serial: Some(serial),
            exchange: Some(exchange.into()),
            ..ContestQso::default()
        }
    }

    #[test]
    fn numer_i_reguly_duplikatu() {
        let mut def = Catalog::read(&repo()).definitions.remove("spdxcontest").unwrap();
        let rows = [qso("DL1ABC", 230, 14, "14"), qso("DL2ABC", 230, 15, "14")];
        let state = build(&def, Some(269), None, &rows);
        assert_eq!(state.next_serial(), Some(16));
        assert!(state.is_dupe(&def, "dl1abc", Some("20m"), "CW"));
        assert!(!state.is_dupe(&def, "DL1ABC", Some("20M"), "SSB"));
        assert_eq!(
            build(&def, Some(269), None, &rows[..1]).next_serial(),
            Some(15)
        );
        def.dupe = Dupe::PerBand;
        let state = build(&def, Some(269), None, &rows);
        assert!(state.is_dupe(&def, "DL1ABC", Some("20M"), "SSB"));
        assert!(!state.is_dupe(&def, "DL1ABC", Some("40M"), "CW"));
        def.dupe = Dupe::Once;
        let state = build(&def, Some(269), None, &rows);
        assert!(state.is_dupe(&def, "DL1ABC", Some("40M"), "SSB"));
    }

    #[test]
    fn mnozniki_iaru_i_cq_ww() {
        let catalog = Catalog::read(&repo());
        let iaru = &catalog.definitions["iaru-hf"];
        let worked = qso("DL1ABC", 230, 1, "28");
        let state = build(iaru, Some(269), None, &[worked]);
        let candidate = qso("DL0HQ", 230, 1, "DARC");
        assert_eq!(
            state.new_multipliers(
                iaru,
                Some(269),
                None,
                &candidate,
                &values(&[("itu_or_hq", "DARC")])
            ),
            ["HQ:DARC"]
        );
        assert!(
            state
                .new_multipliers(iaru, Some(269), None, &candidate, &BTreeMap::new())
                .is_empty()
        );

        let cq = &catalog.definitions["cq-ww-cw"];
        let cty = CtyList::parse(include_str!("../../testdata/cty.csv")).unwrap();
        let state =
            build(cq, Some(269), Some(&cty), &[qso("I1ABC", 248, 1, "15")]);
        assert_eq!(cty.lookup("IT9ABC").unwrap().dxcc, 248);
        assert_eq!(
            state.new_multipliers(
                cq,
                Some(269),
                Some(&cty),
                &qso("IT9ABC", 248, 2, "15"),
                &BTreeMap::new()
            ),
            ["IT9"]
        );
        assert_eq!(cty.lookup_cq_ww("IH9ABC").unwrap().prefix, "IG9");
    }
}

#[cfg(test)]
mod spots {
    use super::*;
    use crate::contest::tests::{build, repo, values};
    use crate::contest::{Catalog, Scope};

    fn station(
        call: &str,
        dxcc: u16,
        band: &str,
        mode: &str,
        cqz: u8,
        exchange: &str,
    ) -> ContestQso {
        ContestQso {
            call: call.into(),
            dxcc: Some(dxcc),
            band: Some(band.into()),
            mode: mode.into(),
            cont: None,
            cqz: Some(cqz),
            ituz: None,
            serial: None,
            exchange: Some(exchange.into()),
            ..ContestQso::default()
        }
    }

    fn spot(call: &str) -> crate::spot::Spot {
        crate::spot::Spot {
            id: 1,
            time: 0,
            dx_call: call.into(),
            band: Some("20M"),
            mode: Some("CW"),
            mode_source: Default::default(),
            outside: false,
            freq_hz: 14_025_000,
            spotter: String::new(),
            comment: String::new(),
            sota_ref: None,
            info: Default::default(),
            sources: Vec::new(),
        }
    }

    #[test]
    fn spoty_i_znana_wymiana() {
        let cty = CtyList::parse(include_str!("../../testdata/cty.csv")).unwrap();
        let catalog = Catalog::read(&repo());
        let cq = &catalog.definitions["cq-ww-cw"];
        let worked = station("DL1ABC", 230, "20M", "CW", 14, "14");
        let state = build(cq, Some(269), Some(&cty), &[worked]);
        assert_eq!(
            state.spot_mark(cq, &StationSide::default(), Some(269), Some(&cty), &spot("DL2XYZ")),
            SpotMark {
                points: true,
                ..SpotMark::default()
            }
        );
        assert_eq!(
            state.spot_mark(cq, &StationSide::default(), Some(269), Some(&cty), &spot("DL1ABC")),
            SpotMark { dupe: true, ..SpotMark::default() }
        );
        assert_eq!(
            state.spot_mark(cq, &StationSide::default(), Some(269), Some(&cty), &spot("JA1ABC")),
            SpotMark {
                points: true,
                multiplier: true,
                dupe: false
            }
        );

        let arrl = &catalog.definitions["arrl-dx-cw"];
        let worked = station("W1AW", 291, "40M", "CW", 5, "CT");
        let state = build(arrl, Some(269), Some(&cty), &[worked]);
        assert!(
            state
                .spot_mark(arrl, &StationSide::default(), Some(269), Some(&cty), &spot("W1AW"))
                .multiplier
        );
        assert_eq!(
            state.spot_mark(arrl, &StationSide::default(), Some(269), Some(&cty), &spot("K1XYZ")),
            SpotMark { points: true, ..SpotMark::default() }
        );
    }

    /// add-band-segments 5.1: stacja za 0 punktów, brak punktacji i nieznana wymiana.
    #[test]
    fn punkty_spotu() {
        let cty = CtyList::parse(include_str!("../../testdata/cty.csv")).unwrap();
        let catalog = Catalog::read(&repo());
        let mark = |def: &Definition, worked: &[ContestQso], call: &str| {
            let me = StationSide { call: Some("SP9ABC".into()), ..StationSide::default() };
            let state = build(def, Some(269), Some(&cty), worked);
            let mark = state.spot_mark(def, &me, Some(269), Some(&cty), &spot(call));
            (mark.points, mark.multiplier)
        };
        let cq = &catalog.definitions["cq-ww-cw"];
        assert_eq!(mark(cq, &[], "SP5XYZ"), (false, true), "własny kraj: mnożnik bez punktów");
        assert_eq!(mark(cq, &[station("SP1AAA", 269, "20M", "CW", 15, "15")], "SP5XYZ"), (false, false));
        assert_eq!(mark(cq, &[], "DL1ABC"), (true, true));
        let uba = &catalog.definitions["uba-dx-cw"];
        assert!(!mark(uba, &[], "UA3ABC").0, "reguła 0 punktów");
        assert!(mark(uba, &[], "ON4UN").0);
        let unscored = Definition { scoring: Vec::new(), ..cq.clone() };
        assert!(mark(&unscored, &[], "SP5XYZ").0, "definicja bez punktacji");
        assert!(mark(&catalog.definitions["iaru-hf"], &[], "DL1ABC").0, "punkty zależne od nieznanej wymiany");
    }

    /// add-band-segments 2.2: nieznana emisja cyfrowa w dozwolonych emisjach i duplikatach.
    #[test]
    fn nieznana_emisja_cyfrowa() {
        let catalog = Catalog::read(&repo());
        let mut def = catalog.definitions["cq-ww-cw"].clone();
        def.dupe = Dupe::PerBandMode;
        let digi = |call: &str| crate::spot::Spot { mode: Some(DIGI), ..spot(call) };
        let mark = |def: &Definition, worked: &[ContestQso], call: &str| {
            build(def, Some(269), None, worked).spot_mark(def, &StationSide::default(), Some(269), None, &digi(call)).points
        };
        def.modes = vec!["CW".into(), "SSB".into()];
        assert!(!mark(&def, &[], "DL1ABC"));
        def.modes = vec!["RTTY".into()];
        assert!(mark(&def, &[], "DL1ABC"));
        assert!(!mark(&def, &[station("DL1ABC", 230, "20M", "RTTY", 14, "14")], "DL1ABC"), "duplikat w RTTY");
        assert!(!def.allows_mode(DIGI), "DIGI nie jest emisją QSO");
    }

    /// add-contest-dupe-color 1.1: duplikat według reguły zawodów i pierwszeństwo przed resztą.
    #[test]
    fn duplikat_w_ocenie_spotu() {
        let cty = CtyList::parse(include_str!("../../testdata/cty.csv")).unwrap();
        let mut def = Catalog::read(&repo()).definitions["cq-ww-cw"].clone();
        def.modes = vec!["CW".into(), "SSB".into(), "RTTY".into()];
        let worked = [station("DL1ABC", 230, "20M", "CW", 14, "14")];
        let mark = |def: &Definition, worked: &[ContestQso], call: &str, band: &'static str, mode: &'static str| {
            let spot = crate::spot::Spot { band: Some(band), mode: Some(mode), ..spot(call) };
            build(def, Some(269), Some(&cty), worked).spot_mark(def, &StationSide::default(), Some(269), Some(&cty), &spot)
        };
        // Reguła, ta sama emisja, inna emisja, inne pasmo.
        for (rule, same, other_mode, other_band) in
            [(Dupe::Once, true, true, true), (Dupe::PerBand, true, true, false), (Dupe::PerBandMode, true, false, false)]
        {
            def.dupe = rule;
            assert_eq!(mark(&def, &worked, "DL1ABC", "20M", "CW").dupe, same);
            assert_eq!(mark(&def, &worked, "DL1ABC", "20M", "SSB").dupe, other_mode);
            assert_eq!(mark(&def, &worked, "DL1ABC", "40M", "CW").dupe, other_band);
            assert!(!mark(&def, &worked, "DL2XYZ", "20M", "CW").dupe);
        }
        let duplicate = SpotMark { dupe: true, ..SpotMark::default() };
        let rtty = [station("DL1ABC", 230, "20M", "RTTY", 14, "14")];
        assert_eq!(mark(&def, &rtty, "DL1ABC", "20M", DIGI), duplicate, "nieznana emisja cyfrowa");
        let poland = [station("SP5XYZ", 269, "20M", "CW", 15, "15")];
        assert_eq!(mark(&def, &poland, "SP5XYZ", "20M", "CW"), duplicate, "stacja za 0 punktów w logu");
        assert!(!mark(&def, &[], "SP5XYZ", "20M", "CW").dupe, "stacja za 0 punktów");
        def.modes = vec!["CW".into()];
        assert_eq!(mark(&def, &worked, "DL1ABC", "20M", "SSB"), SpotMark::default(), "niedozwolona emisja");
    }

    #[test]
    fn mnoznik_strefy_per_pasmo_i_raz_w_zawodach() {
        let catalog = Catalog::read(&repo());
        let mut cq = catalog.definitions["cq-ww-cw"].clone();
        cq.multipliers
            .retain(|rule| matches!(rule.kind, MultKind::CqZone));
        let worked = station("DL1ABC", 230, "40M", "CW", 14, "14");
        let target = station("DL2XYZ", 230, "20M", "CW", 14, "14");
        let state = build(&cq, Some(269), None, std::slice::from_ref(&worked));
        assert_eq!(
            state.new_multipliers(&cq, Some(269), None, &target, &values(&[])),
            ["14"]
        );
        cq.multipliers[0].per = Scope::Once;
        let state = build(&cq, Some(269), None, &[worked]);
        assert!(
            state
                .new_multipliers(&cq, Some(269), None, &target, &values(&[]))
                .is_empty()
        );
    }
}

#[cfg(test)]
#[test]
fn czas_budowy_stanu_dla_10000_qso() {
    use crate::contest::tests::{build, repo};
    let definition = super::Catalog::read(&repo())
        .definitions
        .remove("cq-ww-cw")
        .unwrap();
    let cty = CtyList::parse(include_str!("../../testdata/cty.csv")).unwrap();
    let rows: Vec<_> = (1..=10_000)
        .map(|id| ContestQso {
            call: format!("DL{id}ABC"),
            band: Some("20M".into()),
            mode: "CW".into(),
            dxcc: Some(230),
            cont: Some("EU".into()),
            cqz: Some(14),
            ituz: Some(28),
            serial: Some(id),
            exchange: Some("14".into()),
            ..ContestQso::default()
        })
        .collect();
    let started = std::time::Instant::now();
    let state = build(&definition, Some(269), Some(&cty), &rows);
    println!(
        "Stan 10 000 QSO: {:.2} ms",
        started.elapsed().as_secs_f64() * 1000.0
    );
    assert_eq!(state.next_serial(), Some(10_001));
    assert_eq!(state.worked.len(), rows.len());
}
