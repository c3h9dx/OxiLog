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

/// Referencje programów dyplomowych korespondenta (kolumny ADIF `SOTA_REF`, `POTA_REF`,
/// `WWFF_REF`, `IOTA`); format sprawdza [`crate::refs`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContactedRefs {
    pub sota_ref: Option<String>,
    pub pota_ref: Option<String>,
    pub wwff_ref: Option<String>,
    pub iota: Option<String>,
}

/// Kraj DXCC korespondenta zapisany w QSO (kolumny ADIF `DXCC`, `COUNTRY`, `CONT`, `CQZ`,
/// `ITUZ`; add-dxcc D3). Ustala go aplikacja z listy krajów w chwili zapisu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DxccFields {
    pub dxcc: Option<u16>,
    pub country: Option<String>,
    pub cont: Option<String>,
    pub cqz: Option<u8>,
    pub ituz: Option<u8>,
}

impl DxccFields {
    /// Pola z wyniku wyszukiwania kraju ze znaku.
    pub fn from_info(i: &crate::dxcc::DxccInfo) -> Self {
        Self { dxcc: Some(i.dxcc), country: Some(i.name.clone()), cont: Some(i.cont.clone()), cqz: Some(i.cqz), ituz: Some(i.ituz) }
    }
}

/// Jedno potwierdzenie otrzymane od korespondenta (`*_QSL_RCVD` = Y i data `*_QSLRDATE`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Confirmation {
    pub rcvd: bool,
    /// Data otrzymania `YYYYMMDD` (jak w ADIF).
    pub date: Option<String>,
}

/// Potwierdzenia QSO: LoTW, eQSL i karta QSL (add-dxcc, qsl-confirmations).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Confirmations {
    pub lotw: Confirmation,
    pub eqsl: Confirmation,
    pub card: Confirmation,
}

/// Wiersz zestawienia „zrobione/potwierdzone” (add-dxcc D4): jedna kombinacja kraju,
/// pasma, emisji, strefy i referencji z logu, z informacją o potwierdzeniach.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkedRow {
    pub dxcc: Option<u16>,
    /// Pasmo wielkimi literami (z kolumny `band`, a gdy jej brak, z częstotliwości).
    pub band: Option<String>,
    pub mode: String,
    pub cqz: Option<u8>,
    /// Kontynent z QSO (add-zone-continent-state-awards D1).
    pub cont: Option<String>,
    /// Stan z QSO wielkimi literami, bez spacji na brzegach; `None`, gdy pusty.
    pub state: Option<String>,
    pub refs: ContactedRefs,
    /// Któreś QSO ma potwierdzenie LoTW albo kartą.
    pub confirmed: bool,
    /// Któreś QSO ma potwierdzenie eQSL.
    pub eqsl: bool,
    /// Liczba QSO w tej kombinacji (add-awards D1).
    pub qsos: u32,
    /// Czas najwcześniejszego QSO w tej kombinacji (UTC, jak `qso_time`).
    pub first: Option<String>,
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
    pub stx_string: Option<String>,
    pub srx_string: Option<String>,
    pub stx: Option<i64>,
    pub srx: Option<i64>,
    pub state: Option<String>,
    /// Lokator korespondenta (Maidenhead).
    pub grid: Option<String>,
    pub refs: ContactedRefs,
    /// Kraj DXCC; pusty, gdy lista krajów jest niedostępna albo znak nie ma kraju.
    pub dxcc: DxccFields,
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
    pub stx_string: Option<String>,
    pub srx_string: Option<String>,
    pub stx: Option<i64>,
    pub srx: Option<i64>,
    pub state: Option<String>,
    pub grid: Option<String>,
    pub refs: ContactedRefs,
    pub dxcc: DxccFields,
    pub qsl: Confirmations,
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
    pub stx_string: Option<String>,
    pub srx_string: Option<String>,
    pub stx: Option<i64>,
    pub srx: Option<i64>,
    pub state: Option<String>,
    pub contest_id: Option<String>,
    pub grid: Option<String>,
    pub operator: Option<String>,
    pub station_call: Option<String>,
    pub my_grid: Option<String>,
    pub profile_id: Option<Uuid>,
    pub profile_name: Option<String>,
    /// Maska nadpisanych pól profilu dostępnych w wierszu.
    pub overridden: u8,
}

impl QsoRow {
    pub const OVR_STATION_CALL: u8 = 1;
    pub const OVR_MY_GRID: u8 = 2;
    pub const OVR_CONTEST_ID: u8 = 4;

    /// Czy pole stacji o podanej kolumnie jest nadpisane w tym QSO (tylko kolumny wiersza).
    pub fn is_overridden(&self, column: &str) -> bool {
        let bit = match column {
            "station_call" => Self::OVR_STATION_CALL,
            "my_grid" => Self::OVR_MY_GRID,
            "contest_id" => Self::OVR_CONTEST_ID,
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
    /// Potwierdzenia (przy imporcie ADIF; nowe QSO z New QSO ich nie ma).
    pub qsl: Confirmations,
    /// Pola dodatkowe ADIF w zapisie kolumny `adif_extra` (add-adif-exchange D3).
    pub adif_extra: Option<String>,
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
    pub stx_string: Option<String>,
    pub srx_string: Option<String>,
    pub stx: Option<i64>,
    pub srx: Option<i64>,
    pub state: Option<String>,
    pub grid: Option<String>,
    pub refs: ContactedRefs,
    pub dxcc: DxccFields,
    pub qsl: Confirmations,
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
            stx_string: self.stx_string.clone(),
            srx_string: self.srx_string.clone(),
            stx: self.stx,
            srx: self.srx,
            state: self.state.clone(),
            grid: self.grid.clone(),
            refs: self.refs.clone(),
            dxcc: self.dxcc.clone(),
            qsl: self.qsl.clone(),
        }
    }
}
