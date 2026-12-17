//! Model domeny: Profil QSO i QSO.

use std::collections::BTreeSet;

use uuid::Uuid;

use crate::values::StationValues;

/// Nowy, globalnie unikalny identyfikator rekordu (UUID v7; design.md, D4).
pub fn new_id() -> Uuid {
    Uuid::now_v7()
}

/// Profil QSO: konfiguracja i lokalizacja stacji.
#[derive(Debug, Clone, PartialEq)]
pub struct QsoProfile {
    pub id: Uuid,
    pub name: String,
    pub locked: bool,
    /// Pola stacji; `station_call` jest wymagany.
    pub station: StationValues,
}

/// Dane nowego QSO wpisane przez użytkownika.
///
/// Czas, operator i Profil QSO uzupełnia rdzeń w chwili zapisu.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NewQso {
    pub call: String,
    pub freq_hz: Option<i64>,
    pub band: Option<String>,
    pub mode: String,
    pub rst_sent: Option<String>,
    pub rst_rcvd: Option<String>,
    /// Pola stacji nadpisane w tym QSO. Pozostałe dziedziczy z profilu.
    pub overrides: StationValues,
}

/// QSO gotowe do zapisu w repozytorium.
#[derive(Debug, Clone, PartialEq)]
pub struct QsoRecord {
    pub id: Uuid,
    pub profile_id: Option<Uuid>,
    pub qso_time: String,
    pub operator: Option<String>,
    pub qso: NewQso,
}

/// Odczytane QSO z wartościami efektywnymi pól stacji.
#[derive(Debug, Clone, PartialEq)]
pub struct Qso {
    pub id: Uuid,
    pub profile_id: Option<Uuid>,
    pub call: String,
    pub qso_time: String,
    pub freq_hz: Option<i64>,
    pub band: Option<String>,
    pub mode: String,
    pub rst_sent: Option<String>,
    pub rst_rcvd: Option<String>,
    pub operator: Option<String>,
    /// Wartości efektywne: nadpisanie z QSO, a gdy go brak, wartość z profilu.
    pub station: StationValues,
    /// Kolumny pól stacji nadpisanych w tym QSO.
    pub overridden: BTreeSet<&'static str>,
}

impl Qso {
    pub fn is_overridden(&self, column: &str) -> bool {
        self.overridden.contains(column)
    }
}
