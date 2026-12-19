//! Reguły punktacji QSO w definicji zawodów (add-contest-score-window, decyzja 1).
//!
//! Lista `scoring` w pliku RON jest uporządkowana: pierwsza reguła, której wszystkie
//! warunki są spełnione, przyznaje punkty. Warunek, którego nie da się rozstrzygnąć
//! z dostępnych danych, zatrzymuje ocenę z wynikiem [`Points::Missing`], bo nie wiadomo,
//! czy ta reguła pasuje. Pusta lista oznacza punktację niedostępną.

use serde::Deserialize;

use super::When;

pub const CONTINENTS: [&str; 7] = ["AF", "AN", "AS", "EU", "NA", "OC", "SA"];

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PointRule {
    #[serde(default)]
    pub when: Vec<Cond>,
    pub points: u32,
}

/// Warunek reguły punktacji. „Station” to stacja własna, „Other” korespondent.
#[derive(Debug, Clone, Deserialize)]
pub enum Cond {
    Station(When),
    Other(When),
    StationCont(Vec<String>),
    OtherCont(Vec<String>),
    SameCountry,
    /// Ten sam kraj w zbiorze podmiotów zawodów (np. `cq-ww` z krajami WAE).
    SameCountrySet(String),
    SameCont,
    SameCqZone,
    SameItuZone,
    /// Rodzaj odebranej wymiany wybranej z wariantów pola `Choice` (np. `hq`).
    Exchange(String),
    Not(Box<Cond>),
}

/// Dane jednej łączności potrzebne do oceny warunków.
#[derive(Debug, Clone, Default)]
pub struct Context<'a> {
    pub station: Side<'a>,
    pub other: Side<'a>,
    /// Rodzaj odebranej wymiany: `None` – brak odebranej wymiany, `Some(None)` – wymiana
    /// bez pola z wariantami.
    pub exchange: Option<Option<&'a str>>,
}

#[derive(Debug, Clone, Default)]
pub struct Side<'a> {
    pub dxcc: Option<u16>,
    pub cont: Option<&'a str>,
    pub cqz: Option<u8>,
    pub ituz: Option<u8>,
    /// Prefiks kraju w zbiorze `cq-ww`.
    pub cq_ww: Option<&'a str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Points {
    Value(u32),
    /// Brak danych do rozstrzygnięcia reguły.
    Missing,
}

fn same<T: PartialEq>(a: Option<T>, b: Option<T>) -> Option<bool> {
    Some(a? == b?)
}

impl Cond {
    pub fn eval(&self, cx: &Context<'_>) -> Option<bool> {
        let (st, ot) = (&cx.station, &cx.other);
        let in_list = |list: &[String], cont: Option<&str>| {
            cont.map(|cont| list.iter().any(|c| c.eq_ignore_ascii_case(cont)))
        };
        match self {
            Self::Station(When::Any) | Self::Other(When::Any) => Some(true),
            Self::Station(when) => st.dxcc.map(|id| when.matches(Some(id))),
            Self::Other(when) => ot.dxcc.map(|id| when.matches(Some(id))),
            Self::StationCont(list) => in_list(list, st.cont),
            Self::OtherCont(list) => in_list(list, ot.cont),
            Self::SameCountry => same(st.dxcc, ot.dxcc),
            Self::SameCountrySet(_) => same(st.cq_ww, ot.cq_ww),
            Self::SameCont => same(st.cont, ot.cont),
            Self::SameCqZone => same(st.cqz, ot.cqz),
            Self::SameItuZone => same(st.ituz, ot.ituz),
            Self::Exchange(kind) => cx
                .exchange
                .map(|got| got.is_some_and(|got| got.eq_ignore_ascii_case(kind))),
            Self::Not(cond) => cond.eval(cx).map(|value| !value),
        }
    }

    /// Opis błędu reguły albo `None`, gdy reguła jest poprawna.
    fn check(&self, kinds: &[&str]) -> Option<String> {
        let conts = |list: &[String]| {
            (list.is_empty() || list.iter().any(|c| !CONTINENTS.contains(&c.to_ascii_uppercase().as_str())))
                .then(|| format!("nieznany kontynent w {list:?}"))
        };
        let countries = |when: &When| match when {
            When::Dxcc(ids) | When::NotDxcc(ids) if ids.is_empty() => Some("pusta lista krajów".to_owned()),
            _ => None,
        };
        match self {
            Self::Station(when) | Self::Other(when) => countries(when),
            Self::StationCont(list) | Self::OtherCont(list) => conts(list),
            Self::SameCountrySet(set) if set != "cq-ww" => Some(format!("nieznany zbiór podmiotów {set}")),
            Self::Exchange(kind) if !kinds.iter().any(|k| k.eq_ignore_ascii_case(kind)) => {
                Some(format!("wymiana nie ma wariantu {kind}"))
            }
            Self::Not(cond) => cond.check(kinds),
            _ => None,
        }
    }
}

/// Sprawdza reguły; `kinds` to rodzaje wariantów odbieranej wymiany w definicji.
pub(super) fn check(rules: &[PointRule], kinds: &[&str]) -> Result<(), String> {
    for (i, rule) in rules.iter().enumerate() {
        if let Some(error) = rule.when.iter().find_map(|cond| cond.check(kinds)) {
            return Err(format!("scoring[{i}]: {error}"));
        }
    }
    Ok(())
}

/// Punkty za łączność według pierwszej pasującej reguły; brak pasującej reguły daje 0.
pub fn evaluate(rules: &[PointRule], cx: &Context<'_>) -> Points {
    for rule in rules {
        let mut unknown = false;
        let mut failed = false;
        for cond in &rule.when {
            match cond.eval(cx) {
                Some(true) => {}
                Some(false) => {
                    failed = true;
                    break;
                }
                None => unknown = true,
            }
        }
        if failed {
            continue;
        }
        if unknown {
            return Points::Missing;
        }
        return Points::Value(rule.points);
    }
    Points::Value(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(text: &str) -> Vec<PointRule> {
        ron::from_str(text).unwrap()
    }

    fn side(dxcc: u16, cont: &'static str) -> Side<'static> {
        Side { dxcc: Some(dxcc), cont: Some(cont), ..Side::default() }
    }

    #[test]
    fn kolejnosc_dopasowania_i_prawidlowe_zero() {
        let list = rules("[(when: [SameCountry], points: 0), (when: [Not(SameCont)], points: 3), (when: [], points: 1)]");
        let cx = |other| Context { station: side(269, "EU"), other, exchange: None };
        assert_eq!(evaluate(&list, &cx(side(269, "EU"))), Points::Value(0));
        assert_eq!(evaluate(&list, &cx(side(339, "AS"))), Points::Value(3));
        assert_eq!(evaluate(&list, &cx(side(230, "EU"))), Points::Value(1));
        assert_eq!(evaluate(&[], &cx(side(230, "EU"))), Points::Value(0));
    }

    #[test]
    fn brak_danych_zatrzymuje_ocene() {
        let list = rules("[(when: [Station(Dxcc([269])), OtherCont([\"EU\"])], points: 1), (when: [], points: 3)]");
        let mut cx = Context { station: side(269, "EU"), other: Side::default(), exchange: None };
        assert_eq!(evaluate(&list, &cx), Points::Missing);
        // Reguła odrzucona przez znany warunek nie wymaga brakujących danych.
        cx.station.dxcc = Some(230);
        assert_eq!(evaluate(&list, &cx), Points::Value(3));
        cx.station.dxcc = None;
        assert_eq!(evaluate(&list, &cx), Points::Missing);
    }

    #[test]
    fn rodzaj_wymiany() {
        let list = rules("[(when: [Exchange(\"hq\")], points: 1), (when: [], points: 5)]");
        let cx = |exchange| Context { exchange, ..Context::default() };
        assert_eq!(evaluate(&list, &cx(Some(Some("HQ")))), Points::Value(1));
        assert_eq!(evaluate(&list, &cx(Some(Some("itu")))), Points::Value(5));
        assert_eq!(evaluate(&list, &cx(Some(None))), Points::Value(5));
        assert_eq!(evaluate(&list, &cx(None)), Points::Missing);
    }

    #[test]
    fn bledne_reguly() {
        for (text, error) in [
            ("[(when: [OtherCont([\"XX\"])], points: 1)]", "kontynent"),
            ("[(when: [Not(StationCont([]))], points: 1)]", "kontynent"),
            ("[(when: [Exchange(\"official\")], points: 1)]", "wariantu"),
            ("[(when: [Other(Dxcc([]))], points: 1)]", "krajów"),
            ("[(when: [SameCountrySet(\"wae\")], points: 1)]", "zbiór"),
        ] {
            let message = check(&rules(text), &["hq"]).unwrap_err();
            assert!(message.contains(error), "{text}: {message}");
        }
        assert!(check(&rules("[(when: [Exchange(\"HQ\")], points: 1)]"), &["hq"]).is_ok());
    }
}
