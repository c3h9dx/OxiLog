//! Wartości pól stacji.

use std::collections::BTreeMap;

use crate::error::{Error, Invalid, Result};
use crate::station_fields::{FieldType, STATION_FIELDS, StationField, by_column};

/// Wartość pola stacji.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    Integer(i64),
    Real(f64),
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Text(s) => f.write_str(s),
            Value::Integer(v) => write!(f, "{v}"),
            Value::Real(v) => write!(f, "{v}"),
        }
    }
}

impl Value {
    /// Równość wartości znormalizowanych: tekst po usunięciu spacji z brzegów
    /// z rozróżnieniem wielkości liter, liczby rzeczywiste z tolerancją 1e-6.
    pub fn same_as(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Text(a), Value::Text(b)) => a.trim() == b.trim(),
            (Value::Integer(a), Value::Integer(b)) => a == b,
            (Value::Real(a), Value::Real(b)) => (a - b).abs() <= 1e-6,
            (Value::Real(a), Value::Integer(b)) | (Value::Integer(b), Value::Real(a)) => (a - *b as f64).abs() <= 1e-6,
            _ => false,
        }
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            Value::Text(s) => Some(s),
            _ => None,
        }
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::Text(s.to_owned())
    }
}

impl From<i64> for Value {
    fn from(v: i64) -> Self {
        Value::Integer(v)
    }
}

impl From<f64> for Value {
    fn from(v: f64) -> Self {
        Value::Real(v)
    }
}

/// Zestaw wartości pól stacji. Brak pola oznacza wartość pustą (NULL).
///
/// W profilu to dane stacji, w nowym QSO nadpisania, a w odczytanym QSO
/// wartości efektywne.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StationValues(BTreeMap<&'static str, Value>);

impl StationValues {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ustawia pole po sprawdzeniu typu i normalizacji. Pusty tekst usuwa wartość.
    pub fn set(&mut self, column: &str, value: impl Into<Value>) -> Result<()> {
        let field = by_column(column).ok_or_else(|| Error::UnknownField(column.to_owned()))?;
        match normalize(field, value.into())? {
            Some(v) => self.0.insert(field.column, v),
            None => self.0.remove(field.column),
        };
        Ok(())
    }

    /// Jak [`Self::set`], w stylu budowniczego.
    pub fn with(mut self, column: &str, value: impl Into<Value>) -> Result<Self> {
        self.set(column, value)?;
        Ok(self)
    }

    pub fn remove(&mut self, column: &str) {
        self.0.remove(column);
    }

    pub fn get(&self, column: &str) -> Option<&Value> {
        self.0.get(column)
    }

    pub fn text(&self, column: &str) -> Option<&str> {
        self.get(column).and_then(Value::as_text)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Kolumny, których wartości różnią się między dwoma zestawami.
    pub fn changed_columns(&self, other: &StationValues) -> Vec<&'static str> {
        STATION_FIELDS
            .iter()
            .map(|f| f.column)
            .filter(|c| self.get(c) != other.get(c))
            .collect()
    }

    /// Usuwa pola równe wartościom `base` (np. profilu), żeby były dziedziczone
    /// (wsjtx-inherit-profile-fields D1, D2). Pola nieobecne w `base` zostają.
    pub fn retain_different(&mut self, base: &StationValues) {
        self.0.retain(|column, v| !base.get(column).is_some_and(|b| v.same_as(b)));
    }

    /// Wartości pól chronionych (klucz profilu przy imporcie Auto).
    pub fn protected_part(&self) -> StationValues {
        StationValues(self.0.iter().filter(|(c, _)| by_column(c).is_some_and(|f| f.protected)).map(|(c, v)| (*c, v.clone())).collect())
    }

    /// Te same wartości wszystkich pól chronionych; brak pola równa się tylko brakowi.
    pub fn same_protected(&self, other: &StationValues) -> bool {
        crate::station_fields::protected().all(|f| match (self.get(f.column), other.get(f.column)) {
            (None, None) => true,
            (Some(a), Some(b)) => a.same_as(b),
            _ => false,
        })
    }

    /// Usuwa wartości pól chronionych (QSO dziedziczy je z profilu).
    pub fn remove_protected(&mut self) {
        self.0.retain(|c, _| !by_column(c).is_some_and(|f| f.protected));
    }

    pub(crate) fn insert_raw(&mut self, column: &'static str, value: Value) {
        self.0.insert(column, value);
    }
}

fn normalize(field: &'static StationField, value: Value) -> Result<Option<Value>> {
    Ok(match (field.ty, value) {
        (FieldType::Text, Value::Text(s)) => {
            let s = s.trim();
            if s.is_empty() {
                None
            } else if field.column == "my_vucc_grids" {
                // Lista graniczna w zapisie kolumny (add-qso-propagation-entry D2).
                let list = crate::vucc::parse_grid_list(s).ok_or(Error::Validation { field: field.column, kind: Invalid::NotAGridList })?;
                Some(Value::Text(list))
            } else if field.uppercase {
                Some(Value::Text(s.to_uppercase()))
            } else {
                Some(Value::Text(s.to_owned()))
            }
        }
        (FieldType::Integer, Value::Integer(v)) => Some(Value::Integer(v)),
        (FieldType::Real, Value::Real(v)) if v.is_finite() => Some(Value::Real(v)),
        (FieldType::Real, Value::Integer(v)) => Some(Value::Real(v as f64)),
        _ => return Err(Error::WrongType(field.column)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizacja_wartosci() {
        let v = StationValues::new()
            .with("station_call", " sp9xyz/p ").unwrap()
            .with("my_grid", "KN09ab").unwrap()
            .with("my_city", "Bielsko-Biała").unwrap()
            .with("tx_pwr", 5_i64).unwrap()
            .with("my_rig", "  ").unwrap();
        assert_eq!(v.text("station_call"), Some("SP9XYZ/P"));
        assert_eq!(v.text("my_grid"), Some("KN09AB"));
        assert_eq!(v.text("my_city"), Some("Bielsko-Biała"));
        assert_eq!(v.get("tx_pwr"), Some(&Value::Real(5.0)));
        assert_eq!(v.get("my_rig"), None, "pusty tekst oznacza brak wartości");
    }

    #[test]
    fn bledny_typ_i_nieznane_pole() {
        assert!(matches!(StationValues::new().set("my_dxcc", "SP"), Err(Error::WrongType(_))));
        assert!(matches!(StationValues::new().set("cos", "x"), Err(Error::UnknownField(_))));
    }
}
