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
    /// Lokator korespondenta (Maidenhead).
    pub grid: Option<String>,
    /// Pola stacji nadpisane w tym QSO. Pozostałe dziedziczy z profilu.
    pub overrides: StationValues,
}

/// Zmiany w zapisanym QSO: pola łączności bez operatora, profilu i pól stacji.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QsoEdit {
    pub call: String,
    /// Czas UTC w formacie `YYYY-MM-DDTHH:MM:SSZ`.
    pub qso_time: String,
    pub freq_hz: Option<i64>,
    pub band: Option<String>,
    pub mode: String,
    pub rst_sent: Option<String>,
    pub rst_rcvd: Option<String>,
    pub grid: Option<String>,
}

/// Lekki wiersz listy QSO (okna Log i Last QSO; design.md D6 zmiany `add-workspace`).
///
/// Wartości są efektywne. Pełny rekord [`Qso`] pobiera się dopiero do edycji.
#[derive(Debug, Clone, PartialEq)]
pub struct QsoRow {
    pub id: Uuid,
    pub qso_time: String,
    pub call: String,
    pub freq_hz: Option<i64>,
    pub band: Option<String>,
    pub mode: String,
    pub rst_sent: Option<String>,
    pub rst_rcvd: Option<String>,
    pub grid: Option<String>,
    pub operator: Option<String>,
    pub station_call: Option<String>,
    pub my_grid: Option<String>,
    pub profile_id: Option<Uuid>,
    pub profile_name: Option<String>,
    /// Maska nadpisanych kolumn wiersza: [`QsoRow::OVR_STATION_CALL`], [`QsoRow::OVR_MY_GRID`].
    pub overridden: u8,
}

impl QsoRow {
    pub const OVR_STATION_CALL: u8 = 1;
    pub const OVR_MY_GRID: u8 = 2;

    /// Czy pole stacji o podanej kolumnie jest nadpisane w tym QSO (tylko kolumny wiersza).
    pub fn is_overridden(&self, column: &str) -> bool {
        let bit = match column {
            "station_call" => Self::OVR_STATION_CALL,
            "my_grid" => Self::OVR_MY_GRID,
            _ => return false,
        };
        self.overridden & bit != 0
    }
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
    pub grid: Option<String>,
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

    /// Pola łączności do edycji.
    pub fn to_edit(&self) -> QsoEdit {
        QsoEdit {
            call: self.call.clone(),
            qso_time: self.qso_time.clone(),
            freq_hz: self.freq_hz,
            band: self.band.clone(),
            mode: self.mode.clone(),
            rst_sent: self.rst_sent.clone(),
            rst_rcvd: self.rst_rcvd.clone(),
            grid: self.grid.clone(),
        }
    }
}
