//! Jedna lista pól stacji (design.md, D5).
//!
//! Te same kolumny są w `qso_profile` i w `qso`. W profilu przechowują dane stacji,
//! a w QSO nadpisania, gdzie NULL oznacza „dziedzicz z profilu”. Lista steruje
//! widokiem `qso_effective`, propagacją i obiema ścieżkami usuwania profilu.
//! Dodanie pola wymaga zmiany tutaj i nowej migracji. Testy zgodności pilnują,
//! żeby migracje i ta lista się nie rozjechały.

/// Typ wartości pola stacji w bazie (design.md, D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldType {
    /// `TEXT`; znaki, lokatory i referencje zapisujemy wielkimi literami.
    Text,
    /// `INTEGER` (DXCC, strefy).
    Integer,
    /// `REAL` (współrzędne w stopniach dziesiętnych, wysokość w metrach, moc w watach).
    Real,
}

/// Opis jednego pola stacji.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StationField {
    /// Nazwa kolumny w `qso_profile`, `qso` i `qso_effective`.
    pub column: &'static str,
    /// Odpowiadające pole ADIF (do przyszłego eksportu).
    pub adif: &'static str,
    pub ty: FieldType,
    /// Nazwa pola w interfejsie.
    pub label: &'static str,
    /// Wartość zapisywana wielkimi literami (znaki, lokatory, referencje; design.md, D4).
    pub uppercase: bool,
}

const fn f(column: &'static str, adif: &'static str, ty: FieldType, label: &'static str) -> StationField {
    StationField { column, adif, ty, label, uppercase: false }
}

/// Pole tekstowe zapisywane wielkimi literami.
const fn up(column: &'static str, adif: &'static str, label: &'static str) -> StationField {
    StationField { column, adif, ty: FieldType::Text, label, uppercase: true }
}

use FieldType::{Integer, Real, Text};

/// Wszystkie pola stacji, w kolejności kolumn w schemacie.
pub const STATION_FIELDS: &[StationField] = &[
    up("station_call", "STATION_CALLSIGN", "Znak stacji"),
    up("my_grid", "MY_GRIDSQUARE", "Lokator"),
    f("my_city", "MY_CITY", Text, "QTH"),
    f("my_dxcc", "MY_DXCC", Integer, "DXCC"),
    f("my_cq_zone", "MY_CQ_ZONE", Integer, "Strefa CQ"),
    f("my_itu_zone", "MY_ITU_ZONE", Integer, "Strefa ITU"),
    f("my_state", "MY_STATE", Text, "Województwo"),
    f("my_cnty", "MY_CNTY", Text, "Powiat"),
    f("my_lat", "MY_LAT", Real, "Szerokość geograficzna"),
    f("my_lon", "MY_LON", Real, "Długość geograficzna"),
    f("my_altitude", "MY_ALTITUDE", Real, "Wysokość n.p.m. [m]"),
    up("my_sota_ref", "MY_SOTA_REF", "Referencja SOTA"),
    up("my_pota_ref", "MY_POTA_REF", "Referencja POTA"),
    up("my_wwff_ref", "MY_WWFF_REF", "Referencja WWFF"),
    up("my_iota", "MY_IOTA", "Referencja IOTA"),
    up("my_sig", "MY_SIG", "Inny program dyplomowy"),
    up("my_sig_info", "MY_SIG_INFO", "Referencja innego programu"),
    f("my_rig", "MY_RIG", Text, "Sprzęt"),
    f("my_antenna", "MY_ANTENNA", Text, "Antena"),
    f("tx_pwr", "TX_PWR", Real, "Moc [W]"),
];

/// Pole stacji o podanej nazwie kolumny.
pub fn by_column(column: &str) -> Option<&'static StationField> {
    STATION_FIELDS.iter().find(|f| f.column == column)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Pola wymienione w specyfikacji `qso-profiles`, wymaganie „Pola Profilu QSO”
    /// (oprócz nazwy profilu, która nie jest polem stacji).
    #[test]
    fn lista_zawiera_pola_ze_specyfikacji() {
        let spec = [
            ("znak stacji", "station_call"),
            ("lokator", "my_grid"),
            ("QTH", "my_city"),
            ("DXCC", "my_dxcc"),
            ("strefa CQ", "my_cq_zone"),
            ("strefa ITU", "my_itu_zone"),
            ("województwo", "my_state"),
            ("powiat", "my_cnty"),
            ("szerokość geograficzna", "my_lat"),
            ("długość geograficzna", "my_lon"),
            ("wysokość n.p.m.", "my_altitude"),
            ("referencja SOTA", "my_sota_ref"),
            ("referencja POTA", "my_pota_ref"),
            ("referencja WWFF", "my_wwff_ref"),
            ("referencja IOTA", "my_iota"),
            ("inny program dyplomowy: nazwa", "my_sig"),
            ("inny program dyplomowy: referencja", "my_sig_info"),
            ("sprzęt", "my_rig"),
            ("antena", "my_antenna"),
            ("moc", "tx_pwr"),
        ];
        for (nazwa, kolumna) in spec {
            assert!(by_column(kolumna).is_some(), "brak pola „{nazwa}” ({kolumna})");
        }
        assert_eq!(STATION_FIELDS.len(), spec.len(), "lista ma pola spoza specyfikacji");
    }

    #[test]
    fn nazwy_kolumn_i_pol_adif_sa_unikalne() {
        let cols: HashSet<_> = STATION_FIELDS.iter().map(|f| f.column).collect();
        let adif: HashSet<_> = STATION_FIELDS.iter().map(|f| f.adif).collect();
        assert_eq!(cols.len(), STATION_FIELDS.len());
        assert_eq!(adif.len(), STATION_FIELDS.len());
    }

    #[test]
    fn nazwy_kolumn_sa_bezpiecznymi_identyfikatorami_sql() {
        // Nazwy trafiają do generowanego SQL, więc dopuszczamy tylko [a-z0-9_].
        for f in STATION_FIELDS {
            assert!(f.column.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'), "{}", f.column);
        }
    }
}
