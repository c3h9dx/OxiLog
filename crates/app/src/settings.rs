//! Ustawienia tej kopii programu (design.md D4 zmiany `add-workspace`, D5 zmiany `switch-to-iced`).
//!
//! Zapisywane lokalnie (`store`), nigdy w logu. Każde pole ma wartość domyślną, więc
//! starsze zapisy (np. z `add-log-core`: tylko multi-op i ostatni log) wczytują się bez
//! utraty danych.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::dock::Dock;
use crate::geom::Rect;
use crate::i18n::Lang;

/// Klucz ustawień w magazynie eframe wersji egui (import, `store`).
pub const SETTINGS_KEY: &str = "hlog.settings";

/// Bieżąca wersja formatu ustawień.
pub const SETTINGS_VERSION: u32 = 3;

/// Najdłuższa nazwa stanowiska w znakach (app-settings, „Nazwa stanowiska”).
pub const STATION_NAME_MAX: usize = 32;

/// Tryb okien programu (workspace-windows).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowMode {
    /// Ramki wewnątrz okna głównego (tryb domyślny).
    #[default]
    Single,
    /// Każde okno jest osobnym oknem systemowym.
    Multi,
}

/// Okna programu, których układ zapamiętujemy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum WindowKind {
    NewQso,
    Log,
    LastQso,
    Map,
    Cluster,
    BandMap,
    /// Okno DXCC (add-dxcc D6).
    Dxcc,
    Settings,
    EditQso,
}

/// Układ okien jednego trybu (D3).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    /// Okna otwarte przy zapisie.
    pub open: BTreeSet<WindowKind>,
    /// Prostokąty okien systemowych w układzie ekranu (tryb wielookienkowy).
    pub rects: BTreeMap<WindowKind, Rect>,
    /// Układ ramek (tryb jednookienkowy).
    pub dock: Dock,
    /// Prostokąt okna głównego w tym trybie.
    pub main: Option<Rect>,
}

/// Ustawienia tej kopii programu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Wersja formatu; zapis z `add-log-core` jej nie miał (wersja 1).
    pub version: u32,
    pub window_mode: WindowMode,
    /// Język interfejsu; `None` do pierwszego uruchomienia, potem język systemu albo wybór użytkownika.
    pub lang: Option<Lang>,
    /// Nazwa stanowiska, pusta albo do [`STATION_NAME_MAX`] znaków.
    pub station_name: String,
    /// Opcja multi-op (operator-session).
    pub multi_op: bool,
    /// Ostatnio otwarty log.
    pub last_log: Option<PathBuf>,
    pub single_layout: Layout,
    pub multi_layout: Layout,
    /// Sterowanie radiem (add-rig-control D5).
    pub rig: crate::rig::RigSettings,
    /// DX Cluster (add-dx-cluster D5).
    pub cluster: crate::cluster::ClusterSettings,
    /// Band Map (add-band-map D1).
    pub band_map: crate::bandmap::BandMapSettings,
    /// Pobieranie danych z internetu (add-space-weather D5); brak pola w starym pliku daje `true`.
    pub online_data: bool,
    /// Okno DXCC (add-dxcc D4, D6).
    pub dxcc: DxccSettings,
}

/// Ustawienia okna DXCC.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DxccSettings {
    /// Licz QSO potwierdzone tylko przez eQSL jako potwierdzone (domyślnie nie).
    pub count_eqsl: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            window_mode: WindowMode::default(),
            lang: None,
            station_name: String::new(),
            multi_op: false,
            last_log: None,
            single_layout: Layout::default(),
            multi_layout: Layout::default(),
            rig: crate::rig::RigSettings::default(),
            cluster: crate::cluster::ClusterSettings::default(),
            band_map: crate::bandmap::BandMapSettings::default(),
            online_data: true,
            dxcc: DxccSettings::default(),
        }
    }
}

/// Nazwa stanowiska jest za długa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StationNameTooLong;

/// Sprawdza nazwę stanowiska: usuwa spacje z brzegów i pilnuje limitu długości.
pub fn validate_station_name(name: &str) -> Result<String, StationNameTooLong> {
    let name = name.trim();
    if name.chars().count() > STATION_NAME_MAX {
        return Err(StationNameTooLong);
    }
    Ok(name.to_owned())
}

impl Settings {
    /// Ustawienia po wczytaniu: brakujące pola dostały wartości domyślne, a język
    /// przy pierwszym uruchomieniu pochodzi z systemu.
    pub fn upgraded(mut self, system_lang: Lang) -> Self {
        self.version = SETTINGS_VERSION;
        self.lang.get_or_insert(system_lang);
        if validate_station_name(&self.station_name).is_err() {
            self.station_name.clear();
        }
        self
    }

    pub fn lang(&self) -> Lang {
        self.lang.unwrap_or(Lang::En)
    }

    pub fn layout(&self, mode: WindowMode) -> &Layout {
        match mode {
            WindowMode::Single => &self.single_layout,
            WindowMode::Multi => &self.multi_layout,
        }
    }

    #[cfg(test)]
    pub fn layout_mut(&mut self, mode: WindowMode) -> &mut Layout {
        match mode {
            WindowMode::Single => &mut self.single_layout,
            WindowMode::Multi => &mut self.multi_layout,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::pos2;

    #[test]
    fn ustawienia_z_add_log_core_wczytuja_sie_bez_utraty() {
        // Format zapisywany przez `add-log-core` (RON, jak w magazynie eframe).
        let old = r#"(multi_op:true,last_log:Some("/Users/op/log.hlog"))"#;
        let s: Settings = ron::from_str(old).unwrap();
        let s = s.upgraded(Lang::Pl);
        assert!(s.multi_op);
        assert_eq!(s.last_log, Some(PathBuf::from("/Users/op/log.hlog")));
        assert_eq!(s.version, SETTINGS_VERSION);
        assert_eq!(s.window_mode, WindowMode::Single);
        assert_eq!(s.lang, Some(Lang::Pl), "pierwsze uruchomienie: język systemu");
        assert!(s.station_name.is_empty());
    }

    #[test]
    fn zapisany_jezyk_nie_jest_zastepowany_systemowym() {
        let s = Settings { lang: Some(Lang::En), ..Settings::default() }.upgraded(Lang::Pl);
        assert_eq!(s.lang(), Lang::En);
    }

    #[test]
    fn zapis_i_odczyt_pelnych_ustawien() {
        let mut s = Settings::default().upgraded(Lang::En);
        s.window_mode = WindowMode::Multi;
        s.station_name = "RUN1".into();
        let layout = s.layout_mut(WindowMode::Multi);
        layout.open.insert(WindowKind::Log);
        layout.rects.insert(WindowKind::Log, Rect::from_min_max(pos2(10.0, 20.0), pos2(410.0, 320.0)));
        let back: Settings = ron::from_str(&ron::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
        assert!(back.layout(WindowMode::Single).open.is_empty(), "układy trybów są osobne");
    }

    #[test]
    fn nazwa_stanowiska_ma_limit_32_znakow() {
        assert_eq!(validate_station_name("  RUN1 ").unwrap(), "RUN1");
        assert_eq!(validate_station_name("").unwrap(), "");
        let max = "Ż".repeat(STATION_NAME_MAX);
        assert_eq!(validate_station_name(&max).unwrap(), max, "limit liczony w znakach, nie bajtach");
        assert_eq!(validate_station_name(&"A".repeat(STATION_NAME_MAX + 1)), Err(StationNameTooLong));
    }
}
