use super::{Field, to_record};
use std::collections::BTreeMap;

/// Składniki grupy: pola wymiany bez RST, w kolejności z definicji.
pub fn components(fields: &[Field]) -> Vec<&Field> {
    fields
        .iter()
        .filter(|field| !matches!(field, Field::Rst))
        .collect()
}

/// Powód odrzucenia grupy, z nazwą składnika z definicji.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupError {
    /// Brak wartości składnika.
    Missing(String),
    /// Wartość niezgodna z regułą składnika.
    Invalid(String),
    /// Więcej wartości niż składników.
    Extra,
    /// Tekst ze spacjami da się podzielić na składniki na więcej niż jeden sposób.
    Ambiguous,
}

fn valid(field: &Field, value: &str) -> bool {
    let values = BTreeMap::from([(field.name().to_owned(), value.to_owned())]);
    to_record(std::slice::from_ref(field), &values).is_ok()
}

/// Podziały `tokens` na `parts` niepustych, kolejnych kawałków.
fn splits(tokens: &[&str], parts: usize) -> Vec<Vec<String>> {
    if parts == 1 {
        return vec![vec![tokens.join(" ")]];
    }
    (1..=tokens.len() - (parts - 1))
        .flat_map(|first| {
            splits(&tokens[first..], parts - 1)
                .into_iter()
                .map(move |mut rest| {
                    rest.insert(0, tokens[..first].join(" "));
                    rest
                })
        })
        .collect()
}

/// Wartości składników odczytane z tekstu grupy. Jeden składnik dostaje cały tekst; przy
/// kilku składnikach wartości są oddzielone odstępami. Tekst ze spacjami wewnątrz wartości
/// jest przyjmowany tylko przy jednym podziale zgodnym z regułami składników.
pub fn split(fields: &[Field], text: &str) -> Result<BTreeMap<String, String>, GroupError> {
    split_components(&components(fields), text)
}

/// Słowa grupy. Numer łączności na początku albo na końcu grupy może być sklejony z sąsiednim
/// składnikiem (`004ACC`, `MA015`): numerem jest cały ciąg cyfr z tej strony
/// (add-pga-contests D3). Samych cyfr program nie dzieli.
pub fn tokens<'a>(comps: &[&Field], text: &'a str) -> Vec<&'a str> {
    let mut tokens: Vec<&str> = text.split_whitespace().collect();
    if comps.len() < 2 {
        return tokens;
    }
    if let (Some(Field::Serial), Some(word)) = (comps.first(), tokens.first().copied()) {
        let rest = word.trim_start_matches(|c: char| c.is_ascii_digit());
        if !rest.is_empty() && rest.len() < word.len() {
            tokens.splice(..1, [&word[..word.len() - rest.len()], rest]);
        }
    }
    if let (Some(Field::Serial), Some(word)) = (comps.last(), tokens.last().copied()) {
        let rest = word.trim_end_matches(|c: char| c.is_ascii_digit());
        if !rest.is_empty() && rest.len() < word.len() {
            tokens.pop();
            tokens.extend([rest, &word[rest.len()..]]);
        }
    }
    tokens
}

/// Składniki grupy w zapisie zawodów: oddzielone odstępem albo pisane łącznie.
pub fn write(parts: &[String], joined: bool) -> String {
    parts.join(if joined { "" } else { " " })
}

pub fn split_components(
    comps: &[&Field],
    text: &str,
) -> Result<BTreeMap<String, String>, GroupError> {
    let tokens = tokens(comps, text);
    let assign = |values: Vec<String>| {
        comps
            .iter()
            .map(|f| f.name().to_owned())
            .zip(values)
            .collect::<BTreeMap<_, _>>()
    };
    match comps.len() {
        0 if tokens.is_empty() => return Ok(BTreeMap::new()),
        0 => return Err(GroupError::Extra),
        1 => {
            let field = comps[0];
            return match tokens.join(" ") {
                value if value.is_empty() => Err(GroupError::Missing(field.name().to_owned())),
                value if !valid(field, &value) => Err(GroupError::Invalid(field.name().to_owned())),
                value => Ok(assign(vec![value])),
            };
        }
        _ => {}
    }
    if tokens.len() <= comps.len() {
        // Każdy składnik ma najwyżej jedno słowo: pierwszy błędny albo brakujący składnik.
        for (index, field) in comps.iter().enumerate() {
            match tokens.get(index) {
                None => return Err(GroupError::Missing(field.name().to_owned())),
                Some(value) if !valid(field, value) => {
                    return Err(GroupError::Invalid(field.name().to_owned()));
                }
                Some(_) => {}
            }
        }
        return Ok(assign(tokens.iter().map(|t| (*t).to_owned()).collect()));
    }
    let mut fitting = splits(&tokens, comps.len()).into_iter().filter(|values| {
        comps
            .iter()
            .zip(values)
            .all(|(field, value)| valid(field, value))
    });
    match (fitting.next(), fitting.next()) {
        (Some(values), None) => Ok(assign(values)),
        (Some(_), Some(_)) => Err(GroupError::Ambiguous),
        (None, _) => Err(GroupError::Extra),
    }
}
