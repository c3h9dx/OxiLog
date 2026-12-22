//! Grupy wymiany w formularzu Contest (redesign-contest-qso-entry): jedno pole tekstowe na
//! kierunek, składniki poza RST w kolejności z definicji zawodów, oraz trasa do korespondenta
//! w nagłówku.

use std::collections::BTreeMap;

use oxilog_core::contest::{ExchangeRecord, Field, to_record};
use oxilog_core::geo::{self, LatLon};

pub use oxilog_core::contest::group::{components, split, GroupError};
use oxilog_core::contest::group::{tokens, write};

/// Wartości do podglądu mnożnika, ESM i makr: poprawny podział albo kolejne słowa
/// przypisane po kolei do składników (jeden składnik dostaje cały tekst).
pub fn best_effort(fields: &[Field], text: &str) -> BTreeMap<String, String> {
    if let Ok(values) = split(fields, text) {
        return values;
    }
    let comps = components(fields);
    let trimmed = tokens(&comps, text);
    if comps.len() == 1 && !trimmed.is_empty() {
        return BTreeMap::from([(comps[0].name().to_owned(), trimmed.join(" "))]);
    }
    comps.iter().zip(trimmed).map(|(field, value)| (field.name().to_owned(), value.to_owned())).collect()
}

/// Numer łączności w grupie: co najmniej trzy cyfry, np. `004`.
pub fn serial(value: &str) -> Option<String> {
    value.trim().parse::<i64>().ok().map(|number| format!("{number:03}"))
}

/// Tekst grupy z wartości składników w zapisie zawodów, wspólny dla pola i dla `{EXCH}`:
/// kolejne składniki od początku, do pierwszego bez wartości, który operator uzupełnia sam.
pub fn join(fields: &[Field], values: &BTreeMap<String, String>, joined: bool) -> String {
    let parts: Vec<String> = components(fields)
        .iter()
        .map_while(|field| {
            let value = values.get(field.name()).map(|v| v.trim()).filter(|v| !v.is_empty())?;
            Some(match field {
                Field::Serial => serial(value).unwrap_or_else(|| value.to_owned()),
                _ => value.to_owned(),
            })
        })
        .collect();
    write(&parts, joined)
}

/// Rekord kierunku do zapisu: składniki grupy i RST (pole `rst`, gdy definicja go wymaga).
pub fn record(fields: &[Field], text: &str, rst: &str) -> Result<ExchangeRecord, GroupError> {
    let mut values = split(fields, text)?;
    values.insert("rst".into(), rst.to_owned());
    to_record(fields, &values).map_err(|name| match values.get(&name).map(|v| v.trim().is_empty()) {
        Some(false) => GroupError::Invalid(name),
        _ => GroupError::Missing(name),
    })
}

/// Identyfikator pola z fokusem (albo `None`, gdy żadne pole z identyfikatorem go nie ma).
pub fn focused_id() -> iced::Task<Option<iced::widget::Id>> {
    use iced::advanced::widget::operation::{Focusable, Operation, Outcome};
    use iced::widget::Id;
    struct Focused(Option<Id>);
    impl Operation<Option<Id>> for Focused {
        fn focusable(&mut self, id: Option<&Id>, _bounds: iced::Rectangle, state: &mut dyn Focusable) {
            if state.is_focused() && id.is_some() {
                self.0 = id.cloned();
            }
        }
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Option<Id>>)) {
            operate(self);
        }
        fn finish(&self) -> Outcome<Option<Id>> {
            Outcome::Some(self.0.clone())
        }
    }
    iced::advanced::widget::operate(Focused(None))
}

/// Następne pole w cyklu `ids` po polu `current` (wstecz przy `back`); `None`, gdy fokus
/// jest poza cyklem.
pub fn cycle<'a>(ids: &[&'a str], current: &str, back: bool) -> Option<&'a str> {
    let at = ids.iter().position(|id| *id == current)?;
    let next = if back { (at + ids.len() - 1) % ids.len() } else { (at + 1) % ids.len() };
    Some(ids[next])
}

/// Trasa do korespondenta w nagłówku: azymuty krótkiej i długiej drogi (bez nich, gdy
/// kierunek jest nieokreślony) i odległość krótką drogą w pełnych kilometrach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    pub sp: Option<u16>,
    pub lp: Option<u16>,
    pub km: u32,
    pub approx: bool,
}

pub fn route(me: Option<LatLon>, dx: Option<crate::map::DxPos>) -> Option<Route> {
    let dx = dx?;
    let (az, km) = geo::bearing_distance(me?, dx.pos);
    // Punkty zbieżne i antypodalne: kierunek nieokreślony.
    let half = std::f64::consts::PI * geo::EARTH_RADIUS_KM;
    let defined = km >= 1.0 && km <= half - 1.0;
    let sp = defined.then(|| (az.round() as u16) % 360);
    Some(Route { sp, lp: sp.map(|sp| (sp + 180) % 360), km: km.round() as u32, approx: dx.approx })
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxilog_core::contest::{Adif, Check};

    fn region() -> Field {
        Field::Text { name: "region".into(), adif: None, from_profile: Some("my_state".into()), check: Some(Check::OneOf(vec!["MA".into(), "CA".into()])) }
    }

    fn zone() -> Field {
        Field::Text { name: "zone".into(), adif: Some(Adif::Cqz), from_profile: None, check: Some(Check::Range(1, 40)) }
    }

    fn text(name: &str) -> Field {
        Field::Text { name: name.into(), adif: None, from_profile: None, check: None }
    }

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
    }

    #[test]
    fn wymiana_jednoskladnikowa() {
        let fields = [Field::Rst, zone()];
        assert_eq!(split(&fields, " 25 "), Ok(map(&[("zone", "25")])));
        assert_eq!(split(&fields, ""), Err(GroupError::Missing("zone".into())));
        assert_eq!(split(&fields, "41"), Err(GroupError::Invalid("zone".into())));
        assert_eq!(split(&fields, "25 14"), Err(GroupError::Invalid("zone".into())));
        // Jeden składnik tekstowy dostaje cały tekst, także ze spacjami.
        assert_eq!(split(&[Field::Rst, text("name")], "JAN  KOWALSKI"), Ok(map(&[("name", "JAN KOWALSKI")])));
    }

    #[test]
    fn region_z_numerem() {
        let fields = [Field::Rst, region(), Field::Serial];
        assert_eq!(split(&fields, "MA 015"), Ok(map(&[("region", "MA"), ("serial", "015")])));
        assert_eq!(split(&fields, "MA"), Err(GroupError::Missing("serial".into())));
        assert_eq!(split(&fields, "MA XYZ"), Err(GroupError::Invalid("serial".into())));
        assert_eq!(split(&fields, "XX 15"), Err(GroupError::Invalid("region".into())));
        assert_eq!(join(&fields, &map(&[("region", "MA"), ("serial", "15")]), false), "MA 015");
        assert_eq!(join(&fields, &map(&[("region", "MA"), ("serial", "15")]), true), "MA015");
        assert_eq!(join(&fields, &map(&[("region", "MA"), ("serial", "1234")]), false), "MA 1234");
        assert_eq!(join(&fields, &map(&[("serial", "15")]), false), "", "brak regionu: operator uzupełnia grupę");
        let rec = record(&fields, "MA 015", "599").unwrap();
        assert_eq!((rec.rst.as_deref(), rec.serial, rec.text_value().as_deref()), (Some("599"), Some(15), Some("MA")));
        assert_eq!(record(&fields, "MA 015", ""), Err(GroupError::Missing("rst".into())));
    }

    #[test]
    fn nadmiarowy_skladnik() {
        let fields = [Field::Rst, region(), Field::Serial];
        assert_eq!(split(&fields, "MA 15 7"), Err(GroupError::Extra));
        assert_eq!(split(&[Field::Rst], "15"), Err(GroupError::Extra));
        assert_eq!(split(&[Field::Rst], " "), Ok(BTreeMap::new()));
    }

    #[test]
    fn tekst_ze_spacjami() {
        // Jedyny poprawny podział: nazwa ze spacją i numer.
        let fields = [text("name"), Field::Serial];
        assert_eq!(split(&fields, "JAN KOWALSKI 7"), Ok(map(&[("name", "JAN KOWALSKI"), ("serial", "7")])));
        // Dwa składniki bez reguł: kilka możliwych podziałów.
        assert_eq!(split(&[text("a"), text("b")], "X Y Z"), Err(GroupError::Ambiguous));
        assert_eq!(best_effort(&fields, "JAN"), map(&[("name", "JAN")]));
        // Niepełny kod przy numerze: do podglądu trafia już sam numer.
        let fields = [Field::Serial, region()];
        assert_eq!(best_effort(&fields, "004M"), map(&[("serial", "004"), ("region", "M")]));
    }

    #[test]
    fn cykl_tab() {
        let ids = ["call", "rst-s", "sent", "rst-r", "rcvd"];
        assert_eq!(cycle(&ids, "rcvd", false), Some("call"), "z ostatniego pola do znaku");
        assert_eq!(cycle(&ids, "call", false), Some("rst-s"));
        assert_eq!(cycle(&ids, "call", true), Some("rcvd"), "Shift+Tab wstecz");
        assert_eq!(cycle(&ids, "freq", false), None);
    }

    #[test]
    fn trasa_jo90_jo62() {
        let me = geo::grid_center("JO90");
        let dx = geo::grid_center("JO62").map(|pos| crate::map::DxPos { pos, approx: false });
        let r = route(me, dx).unwrap();
        assert!((295..=305).contains(&r.sp.unwrap()), "{r:?}");
        assert_eq!(r.lp, r.sp.map(|sp| (sp + 180) % 360));
        assert!((460..=480).contains(&r.km), "{r:?}");
        assert!(!r.approx);
        // Punkt zbieżny: bez kierunków, z odległością 0 km.
        let same = route(me, me.map(|pos| crate::map::DxPos { pos, approx: true })).unwrap();
        assert_eq!((same.sp, same.lp, same.km, same.approx), (None, None, 0, true));
        assert_eq!(route(me, None), None);
        assert_eq!(route(None, dx), None);
    }
}
