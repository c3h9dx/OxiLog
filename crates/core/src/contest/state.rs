use std::collections::{BTreeMap, HashMap, HashSet};

use super::{Definition, Dupe, Field, MultKind, Scope};
use crate::band::{ModeGroup, mode_group};
use crate::dxcc::CtyList;

#[derive(Debug, Clone)]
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
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpotMark {
    pub call_new: bool,
    pub multiplier: bool,
}

type DupeKey = (String, Option<String>, Option<ModeGroup>);
type MultKey = (MultKind, Option<String>, String);

#[derive(Debug, Default)]
pub struct ContestState {
    worked: HashSet<DupeKey>,
    multipliers: HashSet<MultKey>,
    known: HashMap<String, BTreeMap<String, String>>,
    pub max_serial: i64,
}

impl ContestState {
    pub fn from_qsos(
        def: &Definition,
        station_country: Option<u16>,
        cty: Option<&CtyList>,
        qsos: &[ContestQso],
    ) -> Self {
        let mut state = Self::default();
        for qso in qsos {
            state.max_serial = state.max_serial.max(qso.serial.unwrap_or(0));
            if !def.allows(station_country, qso.dxcc, qso.band.as_deref(), &qso.mode) {
                continue;
            }
            let call = normalize(&qso.call);
            state
                .worked
                .insert(dupe_key(def.dupe, &call, qso.band.as_deref(), &qso.mode));
            let fields = def.fields(qso.dxcc, false);
            let mut values = BTreeMap::new();
            if let Some(exchange) = &qso.exchange {
                let fields: Vec<_> = fields
                    .iter()
                    .filter(|field| !matches!(field, Field::Rst | Field::Serial))
                    .collect();
                match fields.as_slice() {
                    [field] => {
                        values.insert(field.name().to_owned(), exchange.clone());
                    }
                    _ => values.extend(
                        fields
                            .iter()
                            .zip(exchange.split_whitespace())
                            .map(|(f, v)| (f.name().to_owned(), v.to_owned())),
                    ),
                }
                if !values.is_empty() {
                    state.known.insert(call, values.clone());
                }
            }
            state
                .multipliers
                .extend(mult_keys(def, station_country, cty, qso, &values));
        }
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

    pub fn spot_mark(
        &self,
        def: &Definition,
        station_country: Option<u16>,
        cty: Option<&CtyList>,
        spot: &crate::spot::Spot,
    ) -> SpotMark {
        let mode = spot.mode.unwrap_or_default();
        if (mode.is_empty() && def.dupe == Dupe::PerBandMode)
            || (spot.band.is_none() && def.dupe != Dupe::Once)
            || self.is_dupe(def, &spot.dx_call, spot.band, mode)
        {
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
            serial: None,
            exchange: None,
        };
        let empty = BTreeMap::new();
        let known = self.known.get(&normalize(&spot.dx_call)).unwrap_or(&empty);
        SpotMark {
            call_new: true,
            multiplier: !self
                .new_multipliers(def, station_country, cty, &qso, known)
                .is_empty(),
        }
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
        if !rule.when.matches(station_country) {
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
            MultKind::Field(name) => {
                let field = def
                    .fields(qso.dxcc, false)
                    .iter()
                    .find(|field| field.name() == name)?;
                let (value, _, variant) = field.parse(values.get(name)?)?;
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
    use crate::contest::tests::{repo, values};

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
        }
    }

    #[test]
    fn numer_i_reguly_duplikatu() {
        let mut def = Catalog::read(&repo()).definitions.remove("sp-dx").unwrap();
        let rows = [qso("DL1ABC", 230, 14, "14"), qso("DL2ABC", 230, 15, "14")];
        let state = ContestState::from_qsos(&def, Some(269), None, &rows);
        assert_eq!(state.next_serial(), Some(16));
        assert!(state.is_dupe(&def, "dl1abc", Some("20m"), "CW"));
        assert!(!state.is_dupe(&def, "DL1ABC", Some("20M"), "SSB"));
        assert_eq!(
            ContestState::from_qsos(&def, Some(269), None, &rows[..1]).next_serial(),
            Some(15)
        );
        def.dupe = Dupe::PerBand;
        let state = ContestState::from_qsos(&def, Some(269), None, &rows);
        assert!(state.is_dupe(&def, "DL1ABC", Some("20M"), "SSB"));
        assert!(!state.is_dupe(&def, "DL1ABC", Some("40M"), "CW"));
        def.dupe = Dupe::Once;
        let state = ContestState::from_qsos(&def, Some(269), None, &rows);
        assert!(state.is_dupe(&def, "DL1ABC", Some("40M"), "SSB"));
    }

    #[test]
    fn mnozniki_iaru_i_cq_ww() {
        let catalog = Catalog::read(&repo());
        let iaru = &catalog.definitions["iaru-hf"];
        let worked = qso("DL1ABC", 230, 1, "28");
        let state = ContestState::from_qsos(iaru, Some(269), None, &[worked]);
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
            ContestState::from_qsos(cq, Some(269), Some(&cty), &[qso("I1ABC", 248, 1, "15")]);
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
    use crate::contest::tests::{repo, values};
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
        }
    }

    fn spot(call: &str) -> crate::spot::Spot {
        crate::spot::Spot {
            id: 1,
            time: 0,
            dx_call: call.into(),
            band: Some("20M"),
            mode: Some("CW"),
            freq_hz: 14_025_000,
            spotter: String::new(),
            comment: String::new(),
            sota_ref: None,
            sources: Vec::new(),
        }
    }

    #[test]
    fn spoty_i_znana_wymiana() {
        let cty = CtyList::parse(include_str!("../../testdata/cty.csv")).unwrap();
        let catalog = Catalog::read(&repo());
        let cq = &catalog.definitions["cq-ww-cw"];
        let worked = station("DL1ABC", 230, "20M", "CW", 14, "14");
        let state = ContestState::from_qsos(cq, Some(269), Some(&cty), &[worked]);
        assert_eq!(
            state.spot_mark(cq, Some(269), Some(&cty), &spot("DL2XYZ")),
            SpotMark {
                call_new: true,
                multiplier: false
            }
        );
        assert_eq!(
            state.spot_mark(cq, Some(269), Some(&cty), &spot("DL1ABC")),
            SpotMark::default()
        );
        assert_eq!(
            state.spot_mark(cq, Some(269), Some(&cty), &spot("JA1ABC")),
            SpotMark {
                call_new: true,
                multiplier: true
            }
        );

        let arrl = &catalog.definitions["arrl-dx-cw"];
        let worked = station("W1AW", 291, "40M", "CW", 5, "CT");
        let state = ContestState::from_qsos(arrl, Some(269), Some(&cty), &[worked]);
        assert!(
            state
                .spot_mark(arrl, Some(269), Some(&cty), &spot("W1AW"))
                .multiplier
        );
        assert!(
            !state
                .spot_mark(arrl, Some(269), Some(&cty), &spot("K1XYZ"))
                .multiplier
        );
    }

    #[test]
    fn mnoznik_strefy_per_pasmo_i_raz_w_zawodach() {
        let catalog = Catalog::read(&repo());
        let mut cq = catalog.definitions["cq-ww-cw"].clone();
        cq.multipliers
            .retain(|rule| matches!(rule.kind, MultKind::CqZone));
        let worked = station("DL1ABC", 230, "40M", "CW", 14, "14");
        let target = station("DL2XYZ", 230, "20M", "CW", 14, "14");
        let state = ContestState::from_qsos(&cq, Some(269), None, std::slice::from_ref(&worked));
        assert_eq!(
            state.new_multipliers(&cq, Some(269), None, &target, &values(&[])),
            ["14"]
        );
        cq.multipliers[0].per = Scope::Once;
        let state = ContestState::from_qsos(&cq, Some(269), None, &[worked]);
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
    use crate::contest::tests::repo;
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
        })
        .collect();
    let started = std::time::Instant::now();
    let state = ContestState::from_qsos(&definition, Some(269), Some(&cty), &rows);
    println!(
        "Stan 10 000 QSO: {:.2} ms",
        started.elapsed().as_secs_f64() * 1000.0
    );
    assert_eq!(state.next_serial(), Some(10_001));
    assert_eq!(state.worked.len(), rows.len());
}
