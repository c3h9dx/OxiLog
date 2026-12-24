//! Jedna lista pól stacji (design.md, D5).
//!
//! Te same kolumny są w `qso_profile` i w `qso`. W profilu przechowują dane stacji,
//! a w QSO nadpisania, gdzie NULL oznacza „dziedzicz z profilu”. Lista steruje
//! widokiem `qso_effective`, propagacją i obiema ścieżkami usuwania profilu.
//! Nazwy pól w interfejsie są w tłumaczeniach aplikacji (klucze `field-<kolumna>`).
//! Dodanie pola wymaga zmiany tutaj i w schemacie (do pierwszego wydania w `0001_init.sql`,
//! potem w nowej migracji). Testy zgodności pilnują, żeby schemat i ta lista się nie rozjechały.

/// Typ wartości pola stacji w bazie (design.md, D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldType {
    /// `TEXT`; znaki, lokatory i referencje zapisujemy wielkimi literami.
    Text,
    /// `INTEGER` (DXCC, strefy).
    Integer,
}

/// Opis jednego pola stacji.
///
/// W QSO powiązanym z profilem każde pole jest tylko do odczytu, a wszystkie razem są kluczem
/// dopasowania profilu przy imporcie Auto (enforce-qso-profile-fields, trim-station-fields D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StationField {
    /// Nazwa kolumny w `qso_profile`, `qso` i `qso_effective`.
    pub column: &'static str,
    /// Odpowiadające pole ADIF.
    pub adif: &'static str,
    pub ty: FieldType,
    /// Wartość zapisywana wielkimi literami (znaki, lokatory, referencje; design.md, D4).
    pub uppercase: bool,
}

const fn f(column: &'static str, adif: &'static str, ty: FieldType) -> StationField {
    StationField { column, adif, ty, uppercase: false }
}

/// Pole tekstowe zapisywane wielkimi literami.
const fn up(column: &'static str, adif: &'static str) -> StationField {
    StationField { column, adif, ty: FieldType::Text, uppercase: true }
}

use FieldType::{Integer, Text};

/// Wszystkie pola stacji w kolejności wyświetlania.
pub const STATION_FIELDS: &[StationField] = &[
    up("station_call", "STATION_CALLSIGN"),
    up("contest_id", "CONTEST_ID"),
    up("my_grid", "MY_GRIDSQUARE"),
    up("my_vucc_grids", "MY_VUCC_GRIDS"),
    f("my_city", "MY_CITY", Text),
    f("my_dxcc", "MY_DXCC", Integer),
    f("my_cq_zone", "MY_CQ_ZONE", Integer),
    f("my_itu_zone", "MY_ITU_ZONE", Integer),
    f("my_state", "MY_STATE", Text),
    f("my_cnty", "MY_CNTY", Text),
    up("my_sota_ref", "MY_SOTA_REF"),
    up("my_pota_ref", "MY_POTA_REF"),
    up("my_wwff_ref", "MY_WWFF_REF"),
    up("my_iota", "MY_IOTA"),
    up("my_sig", "MY_SIG"),
    up("my_sig_info", "MY_SIG_INFO"),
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
            ("identyfikator zawodów", "contest_id"),
            ("lokator", "my_grid"),
            ("lokatory graniczne", "my_vucc_grids"),
            ("QTH", "my_city"),
            ("DXCC", "my_dxcc"),
            ("strefa CQ", "my_cq_zone"),
            ("strefa ITU", "my_itu_zone"),
            ("województwo", "my_state"),
            ("powiat", "my_cnty"),
            ("referencja SOTA", "my_sota_ref"),
            ("referencja POTA", "my_pota_ref"),
            ("referencja WWFF", "my_wwff_ref"),
            ("referencja IOTA", "my_iota"),
            ("inny program lub wydarzenie", "my_sig"),
            ("referencja programu lub wydarzenia", "my_sig_info"),
        ];
        for (nazwa, kolumna) in spec {
            assert!(by_column(kolumna).is_some(), "brak pola „{nazwa}” ({kolumna})");
        }
        assert_eq!(STATION_FIELDS.len(), spec.len(), "lista ma pola spoza specyfikacji");
    }

    /// trim-station-fields 1.1: dokładnie 16 pól własnej stacji ze specyfikacji `qso-logging`;
    /// moc i GRIDSQUARE korespondenta nie są polami stacji.
    #[test]
    fn szesnascie_pol_stacji() {
        let names: Vec<_> = STATION_FIELDS.iter().map(|f| f.adif).collect();
        assert_eq!(
            names,
            [
                "STATION_CALLSIGN", "CONTEST_ID", "MY_GRIDSQUARE", "MY_VUCC_GRIDS", "MY_CITY", "MY_DXCC", "MY_CQ_ZONE",
                "MY_ITU_ZONE", "MY_STATE", "MY_CNTY", "MY_SOTA_REF", "MY_POTA_REF", "MY_WWFF_REF", "MY_IOTA", "MY_SIG",
                "MY_SIG_INFO",
            ]
        );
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
