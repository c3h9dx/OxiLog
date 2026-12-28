//! Ustawienia tej kopii programu (design.md D4 zmiany `add-workspace`, D5 zmiany `switch-to-iced`).
//!
//! Zapisywane lokalnie (`store`), nigdy w logu. Każde pole ma wartość domyślną, więc
//! starsze zapisy (np. z `add-log-core`: tylko multi-op i ostatni log) wczytują się bez
//! utraty danych.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use oxilog_core::segments::{BandPlan, Segments, default_segments};
use serde::{Deserialize, Serialize};

use crate::dock::Dock;
use crate::geom::Rect;
use crate::i18n::Lang;
use crate::listview::{Column, ColumnGroup, QsoTable};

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
    /// Okno wyniku zawodów (add-contest-score-window).
    Contest,
    /// Okno dziennika programu (add-app-log D6), zawsze osobne okno systemowe.
    AppLog,
    /// Okno Dyplomy (add-awards D6), zawsze osobne okno systemowe.
    Awards,
    /// Okno Łączności dyplomu (add-award-contacts-window), zawsze osobne okno systemowe.
    AwardContacts,
    About,
    /// Okno DX-pedition (add-dxpedition-window D6).
    Dxpeditions,
    /// Okna dokumentów (add-help-documents D2), zawsze osobne okna systemowe.
    Help,
    Changelog,
    /// Okno „Drukuj karty QSL” (add-qsl-label-printing D1), zawsze osobne okno systemowe.
    QslPrint,
    /// Okno „Aktualizacja” (add-self-update D5), zawsze osobne okno systemowe.
    Update,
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

/// Wygląd interfejsu (add-theme-switch): motyw systemu albo wymuszony jasny lub ciemny.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemePref {
    /// Tylko na macOS (add-platforms D11).
    #[cfg_attr(target_os = "macos", default)]
    System,
    #[cfg_attr(not(target_os = "macos"), default)]
    Light,
    Dark,
}

impl ThemePref {
    /// Pozycje menu na tym systemie.
    #[cfg(target_os = "macos")]
    pub const ALL: [ThemePref; 3] = [ThemePref::System, ThemePref::Light, ThemePref::Dark];
    #[cfg(not(target_os = "macos"))]
    pub const ALL: [ThemePref; 2] = [ThemePref::Light, ThemePref::Dark];

    /// Motyw okien; `None` zostawia motyw systemu (iced śledzi też jego zmiany).
    pub fn theme(self) -> Option<iced::Theme> {
        match self {
            ThemePref::System => None,
            ThemePref::Light => Some(iced::Theme::Light),
            ThemePref::Dark => Some(iced::Theme::Dark),
        }
    }

    /// Klucz tłumaczenia pozycji menu.
    pub fn menu_key(self) -> &'static str {
        match self {
            ThemePref::System => "menu-theme-system",
            ThemePref::Light => "menu-theme-light",
            ThemePref::Dark => "menu-theme-dark",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkMode {
    #[default]
    Standard,
    Contest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CwMessage {
    pub label: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CwMessages {
    pub run: [CwMessage; 8],
    pub search: [CwMessage; 8],
}

impl CwMessages {
    pub fn bank(&self, mode: oxilog_core::entry_messages::OperatingMode) -> &[CwMessage; 8] {
        match mode {
            oxilog_core::entry_messages::OperatingMode::Run => &self.run,
            oxilog_core::entry_messages::OperatingMode::SearchAndPounce => &self.search,
        }
    }

    pub fn bank_mut(&mut self, mode: oxilog_core::entry_messages::OperatingMode) -> &mut [CwMessage; 8] {
        match mode {
            oxilog_core::entry_messages::OperatingMode::Run => &mut self.run,
            oxilog_core::entry_messages::OperatingMode::SearchAndPounce => &mut self.search,
        }
    }
}

impl Default for CwMessages {
    fn default() -> Self {
        let bank = |first, first_label, third| {
            [first, "{RST} {EXCH}", third, "{MYCALL}", "{CALL}", "?", "AGN", "NR?"]
                .into_iter().zip([first_label, "EXCH", "TU", "MYCALL", "CALL", "?", "AGN", "NR?"])
                .map(|(text, label)| CwMessage { label: label.to_owned(), text: text.to_owned() })
                .collect::<Vec<_>>().try_into().expect("osiem komunikatów")
        };
        Self { run: bank("CQ {MYCALL} TEST", "CQ", "TU {MYCALL}"), search: bank("{MYCALL}", "MYCALL", "TU") }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContestSession {
    pub contest: String,
    pub profile: uuid::Uuid,
    pub previous_profile: Option<uuid::Uuid>,
}

/// Ustawienia tej kopii programu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Wersja formatu; zapis z `add-log-core` jej nie miał (wersja 1).
    pub version: u32,
    pub window_mode: WindowMode,
    #[serde(alias = "entry_layout")]
    pub work_mode: WorkMode,
    pub contest_sessions: BTreeMap<uuid::Uuid, ContestSession>,
    pub messages: CwMessages,
    pub cw_wpm: u8,
    /// Język interfejsu; `None` do pierwszego uruchomienia, potem język systemu albo wybór użytkownika.
    pub lang: Option<Lang>,
    /// Nazwa stanowiska, pusta albo do [`STATION_NAME_MAX`] znaków.
    pub station_name: String,
    /// Opcja multi-op (operator-session).
    pub multi_op: bool,
    /// Ostatnio otwarty log.
    pub last_log: Option<PathBuf>,
    /// Ostatnie udane połączenie z logiem PostgreSQL (add-postgres-backend D9).
    pub postgres: Option<crate::app::pg_app::PgConnection>,
    /// Czy ostatni log był z pliku, czy z bazy.
    pub last_backend: oxilog_core::Backend,
    /// Ostatnio aktywny profil według identyfikatora logu.
    pub last_profiles: BTreeMap<uuid::Uuid, uuid::Uuid>,
    /// Układy okien trybu pracy Standard.
    pub single_layout: Layout,
    pub multi_layout: Layout,
    /// Układy okien trybu pracy Contest; brak to „jeszcze nie zapisany” (work-mode-layouts D1).
    pub contest_single_layout: Option<Layout>,
    pub contest_multi_layout: Option<Layout>,
    /// Sterowanie radiem (add-rig-control D5).
    pub rig: crate::rig::RigSettings,
    /// DX Cluster (add-dx-cluster D5).
    pub cluster: crate::cluster::ClusterSettings,
    /// Band Map (add-band-map D1).
    pub band_map: crate::bandmap::BandMapSettings,
    /// Emisje zaznaczone na karcie Emisje: jedna lista do wyboru dla całego programu
    /// (add-bandmap-mode-filter D2). Do odczytu służy [`Settings::mode_list`].
    pub modes: BTreeSet<String>,
    /// Granice pasm zmienione na karcie Pasma i emisje; pozostałe pasma mają domyślne
    /// (add-band-segments D1). Do odczytu służy [`Settings::band_plan`].
    pub band_limits: BTreeMap<String, Segments>,
    /// Łączenie z internetem: pobieranie zbiorów danych i serwisy (add-online-services D4);
    /// brak pola daje `true`. Dawne pole `online_data` jest pomijane bez przenoszenia wartości.
    pub internet: bool,
    /// Okno DXCC (add-dxcc D4, D6).
    pub dxcc: DxccSettings,
    /// Wygląd interfejsu; brak pola w starym pliku daje System.
    pub theme: ThemePref,
    /// Integracja UDP z WSJT-X (add-wsjt-x-udp D1).
    pub wsjtx: crate::wsjtx::WsjtxSettings,
    /// Konta serwisów internetowych (add-callbook-lookup D5); brak sekcji daje wyłączone serwisy.
    pub services: ServicesSettings,
    /// Ostatni adres udostępnionego logu, z którym program się połączył (add-log-sync-network).
    pub sync_address: String,
    /// Kolumny tabel QSO (add-qso-table-columns D3). Do odczytu służy [`Settings::visible_columns`].
    pub columns: QsoColumns,
    /// Arkusz naklejek QSL i przesunięcie wydruku (add-qsl-label-printing D4).
    pub labels: crate::qsl_labels::LabelSettings,
}

/// Wybrane kolumny okien Log i Last QSO według [`Column::name`]. Teksty, bo nieznany wariant
/// enuma unieważniłby cały plik ustawień.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QsoColumns {
    log: BTreeSet<String>,
    last_qso: BTreeSet<String>,
    /// Ręczne szerokości w pikselach (resize-qso-table-columns D1). `f32`, bo ujemna albo
    /// ułamkowa liczba w polu całkowitym unieważniłaby cały plik.
    log_widths: BTreeMap<String, f32>,
    last_qso_widths: BTreeMap<String, f32>,
    /// Okno Łączności dyplomu (add-award-contacts-window D7).
    award: BTreeSet<String>,
    award_widths: BTreeMap<String, f32>,
}

/// Granice ręcznej szerokości kolumny.
pub const COLUMN_MIN: f32 = 40.0;
pub const COLUMN_MAX: f32 = 1000.0;

impl Default for QsoColumns {
    fn default() -> Self {
        Self {
            log: default_columns(QsoTable::Log),
            last_qso: default_columns(QsoTable::Last),
            log_widths: BTreeMap::new(),
            last_qso_widths: BTreeMap::new(),
            award: default_columns(QsoTable::Award),
            award_widths: BTreeMap::new(),
        }
    }
}

impl QsoColumns {
    fn get(&self, table: QsoTable) -> &BTreeSet<String> {
        match table {
            QsoTable::Log => &self.log,
            QsoTable::Last => &self.last_qso,
            QsoTable::Award => &self.award,
        }
    }

    fn get_mut(&mut self, table: QsoTable) -> &mut BTreeSet<String> {
        match table {
            QsoTable::Log => &mut self.log,
            QsoTable::Last => &mut self.last_qso,
            QsoTable::Award => &mut self.award,
        }
    }

    fn widths(&self, table: QsoTable) -> &BTreeMap<String, f32> {
        match table {
            QsoTable::Log => &self.log_widths,
            QsoTable::Last => &self.last_qso_widths,
            QsoTable::Award => &self.award_widths,
        }
    }

    fn widths_mut(&mut self, table: QsoTable) -> &mut BTreeMap<String, f32> {
        match table {
            QsoTable::Log => &mut self.log_widths,
            QsoTable::Last => &mut self.last_qso_widths,
            QsoTable::Award => &mut self.award_widths,
        }
    }
}

fn default_columns(table: QsoTable) -> BTreeSet<String> {
    let names: &[&str] = match table {
        QsoTable::Log | QsoTable::Award => &[
            "qso_time", "call", "freq_hz", "band", "mode", "rst_sent", "rst_rcvd", "grid", "name", "qth", "operator",
            "station_call", "my_grid", "profile_name",
        ],
        QsoTable::Last => &["qso_time", "call", "band", "mode", "operator", "profile_name"],
    };
    names.iter().map(|&name| name.to_owned()).collect()
}

/// Dane logowania serwisu: przełącznik, login jawny i hasło zaszyfrowane w pliku ustawień.
/// (W design D5 nazwane `Account`; ta nazwa w `services.rs` oznacza już konto z protokołami.)
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServiceLogin {
    pub enabled: bool,
    pub login: String,
    pub password: crate::secret::Secret,
}

impl ServiceLogin {
    /// Login i hasło są wpisane, a hasło daje się odszyfrować.
    pub fn has_credentials(&self) -> bool {
        !self.login.trim().is_empty() && self.password.expose().is_some()
    }
}

/// Konta serwisów, w kolejności karty „Serwisy”.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServicesSettings {
    pub qrz: ServiceLogin,
    pub hamqth: ServiceLogin,
    pub clublog: ClubLogSettings,
    pub eqsl: EqslSettings,
    pub lotw: LotwSettings,
}

/// Konto LoTW (add-lotw-sync): login i hasło do raportu potwierdzeń, opcjonalne hasło klucza
/// prywatnego i katalog instalacji TQSL (D1; pusty: typowe miejsca). Lokalizację stacji do
/// każdego QSO dobiera wysyłka (D8), więc ustawienia jej nie mają.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LotwSettings {
    pub login: ServiceLogin,
    pub key_password: crate::secret::Secret,
    pub tqsl_dir: Option<std::path::PathBuf>,
}

/// Konto eQSL (add-eqsl-sync D4): login (znak konta), hasło zaszyfrowane i opcjonalny QTH
/// Nickname, gdy znak ma w eQSL kilka kont.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EqslSettings {
    pub login: ServiceLogin,
    pub qth_nickname: String,
}

impl EqslSettings {
    /// Znak stacji konta: login bez spacji na brzegach, wielkimi literami.
    pub fn station_call(&self) -> String {
        self.login.login.trim().to_uppercase()
    }

    /// QTH Nickname bez spacji na brzegach; `None`, gdy pusty.
    pub fn nickname(&self) -> Option<String> {
        let n = self.qth_nickname.trim();
        (!n.is_empty()).then(|| n.to_owned())
    }
}

/// Konto Club Log (add-clublog-upload D3, D8): tylko token REST API, zaszyfrowany w pliku
/// ustawień. Znak logu Club Log to znak stacji każdego QSO.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClubLogSettings {
    pub enabled: bool,
    /// Token utworzony przez użytkownika w Club Log (Settings → API).
    pub token: crate::secret::Secret,
}

impl ClubLogSettings {
    /// Token jest wpisany i daje się odszyfrować.
    pub fn has_token(&self) -> bool {
        self.token.expose().is_some()
    }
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
            work_mode: WorkMode::default(),
            contest_sessions: BTreeMap::new(),
            messages: CwMessages::default(),
            cw_wpm: 26,
            lang: None,
            station_name: String::new(),
            multi_op: false,
            last_log: None,
            postgres: None,
            last_backend: Default::default(),
            last_profiles: BTreeMap::new(),
            single_layout: Layout::default(),
            multi_layout: Layout::default(),
            contest_single_layout: None,
            contest_multi_layout: None,
            rig: crate::rig::RigSettings::default(),
            cluster: crate::cluster::ClusterSettings::default(),
            band_map: crate::bandmap::BandMapSettings::default(),
            modes: oxilog_core::band::DEFAULT_MODES.map(str::to_owned).into(),
            band_limits: BTreeMap::new(),
            internet: true,
            dxcc: DxccSettings::default(),
            theme: ThemePref::default(),
            wsjtx: crate::wsjtx::WsjtxSettings::default(),
            services: ServicesSettings::default(),
            sync_address: String::new(),
            columns: QsoColumns::default(),
            labels: crate::qsl_labels::LabelSettings::default(),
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
    /// Emisje do wyboru w kolejności katalogu; nazwy spoza katalogu są pomijane.
    pub fn mode_list(&self) -> impl Iterator<Item = &'static str> {
        oxilog_core::band::MODES.into_iter().filter(|m| self.modes.contains(*m))
    }

    /// Zaznaczenie emisji na karcie Emisje.
    pub fn show_mode(&mut self, mode: &'static str, on: bool) {
        if on {
            self.modes.insert(mode.to_owned());
        } else {
            self.modes.remove(mode);
        }
    }

    /// Filtr emisji Band Mapy; wartość, której nie ma na liście, oznacza wszystkie emisje
    /// (simplify-bandmap-mode-filter D3).
    pub fn band_map_filter(&self) -> &str {
        let filter = self.band_map.mode_filter.as_str();
        if crate::bandmap::FILTERS.contains(&filter) { filter } else { "" }
    }

    /// Obowiązujące granice pasm.
    pub fn band_plan(&self) -> BandPlan {
        BandPlan::with(self.band_limits.iter().map(|(band, s)| (band.as_str(), *s)))
    }

    /// Zmiana granic pasma na karcie Pasma i emisje. Wartości równe domyślnym nie są zapisywane.
    pub fn set_band_limits(&mut self, band: &str, limits: Segments) {
        if default_segments(band) == Some(limits) {
            self.band_limits.remove(band);
        } else {
            self.band_limits.insert(band.to_owned(), limits);
        }
    }

    /// Czy kolumna jest w zapisanym wyborze, niezależnie od trybu pracy.
    pub fn column_selected(&self, table: QsoTable, column: Column) -> bool {
        self.columns.get(table).contains(column.name())
    }

    /// Kolumny tabeli w stałej kolejności; w trybie Contest zawsze także numery i wymiana,
    /// poza Łącznościami dyplomu, które obejmują cały log.
    pub fn visible_columns(&self, table: QsoTable, contest: bool) -> Vec<Column> {
        let exchange = contest && table != QsoTable::Award;
        Column::ALL
            .into_iter()
            .filter(|&c| self.column_selected(table, c) || (exchange && c.group() == ColumnGroup::Exchange))
            .collect()
    }

    /// Czy to jedyna wybrana kolumna tabeli, której nie można odznaczyć.
    pub fn is_only_column(&self, table: QsoTable, column: Column) -> bool {
        self.columns.get(table).len() == 1 && self.column_selected(table, column)
    }

    /// Zmiana jednej kolumny. Ostatnia wybrana kolumna zostaje.
    pub fn show_column(&mut self, table: QsoTable, column: Column, on: bool) {
        if on {
            self.columns.get_mut(table).insert(column.name().to_owned());
        } else if !self.is_only_column(table, column) {
            self.columns.get_mut(table).remove(column.name());
        }
    }

    /// Ręczna szerokość kolumny, także ukrytej.
    pub fn column_width(&self, table: QsoTable, column: Column) -> Option<f32> {
        self.columns.widths(table).get(column.name()).copied()
    }

    /// Ustala ręczną szerokość kolumny w dozwolonych granicach albo ją usuwa.
    pub fn set_column_width(&mut self, table: QsoTable, column: Column, width: Option<f32>) {
        let widths = self.columns.widths_mut(table);
        match width {
            Some(width) => widths.insert(column.name().to_owned(), width.round().clamp(COLUMN_MIN, COLUMN_MAX)),
            None => widths.remove(column.name()),
        };
    }

    /// Czy tabela ma domyślne kolumny i żadnej ręcznej szerokości.
    pub fn has_default_columns(&self, table: QsoTable) -> bool {
        *self.columns.get(table) == default_columns(table) && self.columns.widths(table).is_empty()
    }

    pub fn reset_columns(&mut self, table: QsoTable) {
        *self.columns.get_mut(table) = default_columns(table);
        self.columns.widths_mut(table).clear();
    }

    /// Ustawienia po wczytaniu: brakujące pola dostały wartości domyślne, a język
    /// przy pierwszym uruchomieniu pochodzi z systemu.
    pub fn upgraded(mut self, system_lang: Lang) -> Self {
        self.version = SETTINGS_VERSION;
        self.cw_wpm = self.cw_wpm.clamp(10, 50);
        self.lang.get_or_insert(system_lang);
        // Plik z macOS albo z wcześniejszej wersji może mieć wygląd, którego tu nie ma.
        if !ThemePref::ALL.contains(&self.theme) {
            self.theme = ThemePref::default();
        }
        if validate_station_name(&self.station_name).is_err() {
            self.station_name.clear();
        }
        self.band_limits.retain(|band, limits| {
            let ok = default_segments(band).is_some() && limits.check(band).is_ok();
            if !ok {
                crate::applog::warn("settings", format!("Invalid band limits for {band} in the settings file; using defaults"));
            }
            ok
        });
        for (table, window) in [(QsoTable::Log, "Log"), (QsoTable::Last, "Last QSO"), (QsoTable::Award, "Award contacts")] {
            let known = |name: &str| {
                let known = Column::ALL.iter().any(|c| c.name() == name);
                if !known {
                    crate::applog::warn("settings", format!("Unknown column {name} for {window} in the settings file; ignored"));
                }
                known
            };
            let columns = self.columns.get_mut(table);
            columns.retain(|name| known(name));
            if columns.is_empty() {
                *columns = default_columns(table);
            }
            self.columns.widths_mut(table).retain(|name, width| {
                if !known(name) {
                    return false;
                }
                // Także `NaN` i nieskończoność.
                let ok = (COLUMN_MIN..=COLUMN_MAX).contains(width);
                if !ok {
                    let text = format!("Invalid width of column {name} for {window} in the settings file; using default");
                    crate::applog::warn("settings", text);
                }
                ok
            });
        }
        self
    }

    pub fn lang(&self) -> Lang {
        self.lang.unwrap_or(Lang::En)
    }

    #[cfg(test)]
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
    fn ustawienia_radia_z_add_rig_control() {
        use crate::rig::{RigConnection, RigSettings};
        // Format karty CAT z `add-rig-control`, bez pól połączenia bezpośredniego.
        let old: Settings = ron::from_str("(rig:(enabled:true,host:\"10.0.0.5\",port:4533,poll_ms:250))").unwrap();
        assert!(old.rig.enabled);
        assert_eq!((old.rig.host.as_str(), old.rig.port, old.rig.poll_ms), ("10.0.0.5", 4533, 250));
        assert_eq!(old.rig.connection, RigConnection::Rigctld);
        assert!(!old.rig.rigctld_no_cache);
        assert_eq!((old.rig.model, old.rig.device.as_str(), old.rig.speed), (None, "", None));
        let direct = Settings {
            rig: RigSettings { connection: RigConnection::Direct, model: Some(3073), device: "/dev/cu.usbserial-1".into(), speed: Some(19200), rigctld_no_cache: true, ..old.rig.clone() },
            ..old
        };
        let loaded: Settings = ron::from_str(&ron::to_string(&direct).unwrap()).unwrap();
        assert_eq!(loaded.rig, direct.rig, "wybrany model i pola zapamiętane");
    }

    #[test]
    fn wyglad_domyslny_i_zapamietany() {
        let old: Settings = ron::from_str("(multi_op:true,cw_wpm:30)").unwrap();
        let default = if cfg!(target_os = "macos") { ThemePref::System } else { ThemePref::Light };
        assert_eq!(old.theme, default);
        let system: Settings = ron::from_str("(theme:System)").unwrap();
        assert_eq!(system.upgraded(Lang::Pl).theme, default);
        assert!(old.multi_op);
        assert_eq!(old.cw_wpm, 30);
        for theme in ThemePref::ALL {
            let settings = Settings { theme, ..old.clone() };
            let loaded: Settings = ron::from_str(&ron::to_string(&settings).unwrap()).unwrap();
            assert_eq!(loaded, settings);
        }
    }

    fn names(settings: &Settings, table: QsoTable) -> Vec<&'static str> {
        settings.visible_columns(table, false).into_iter().map(Column::name).collect()
    }

    const LOG: [&str; 14] = [
        "qso_time", "call", "freq_hz", "band", "mode", "rst_sent", "rst_rcvd", "grid", "name", "qth", "operator", "station_call",
        "my_grid", "profile_name",
    ];
    const LAST: [&str; 6] = ["qso_time", "call", "band", "mode", "operator", "profile_name"];

    /// add-qso-table-columns 2.2: domyślne zestawy, także gdy plik ma tylko jedno okno.
    #[test]
    fn kolumny_domyslne() {
        for (text, log, last) in [
            ("()", &LOG[..], &LAST[..]),
            ("(columns:(last_qso:[\"call\"]))", &LOG[..], &["call"][..]),
            ("(columns:(log:[\"call\",\"stx\"]))", &["call", "stx"][..], &LAST[..]),
        ] {
            let settings = ron::from_str::<Settings>(text).unwrap().upgraded(Lang::Pl);
            assert_eq!((names(&settings, QsoTable::Log), names(&settings, QsoTable::Last)), (log.to_vec(), last.to_vec()), "{text}");
        }
    }

    /// add-qso-table-columns 2.2: niezależne okna, zapis i odczyt, przywracanie i ostatnia kolumna.
    #[test]
    fn wybor_kolumn() {
        let mut settings = Settings::default().upgraded(Lang::Pl);
        settings.show_column(QsoTable::Last, Column::Operator, false);
        settings.show_column(QsoTable::Log, Column::Qth, false);
        // Kolejność stała, niezależnie od kolejności zaznaczania („Kolejność po dodaniu kolumny”).
        settings.show_column(QsoTable::Last, Column::Freq, true);
        let loaded = ron::from_str::<Settings>(&ron::to_string(&settings).unwrap()).unwrap().upgraded(Lang::Pl);
        assert_eq!(loaded, settings);
        assert_eq!(names(&loaded, QsoTable::Last), ["qso_time", "call", "freq_hz", "band", "mode", "profile_name"]);
        assert_eq!(names(&loaded, QsoTable::Log), LOG.into_iter().filter(|n| *n != "qth").collect::<Vec<_>>());

        settings.reset_columns(QsoTable::Last);
        assert!(settings.has_default_columns(QsoTable::Last) && !settings.has_default_columns(QsoTable::Log));
        for column in Column::ALL {
            settings.show_column(QsoTable::Last, column, false);
        }
        assert_eq!(names(&settings, QsoTable::Last), ["profile_name"], "ostatnia kolumna zostaje");
        assert!(settings.is_only_column(QsoTable::Last, Column::Profile));
    }

    /// add-qso-table-columns: „Nieznana kolumna w pliku ustawień” i „Pusty wybór w pliku ustawień”.
    #[test]
    fn bledny_wybor_kolumn_w_pliku() {
        let text = "(station_name:\"RUN1\",columns:(log:[],last_qso:[\"call\",\"xyz\"]))";
        let settings = ron::from_str::<Settings>(text).unwrap().upgraded(Lang::Pl);
        assert_eq!(settings.station_name, "RUN1");
        assert_eq!((names(&settings, QsoTable::Log), names(&settings, QsoTable::Last)), (LOG.to_vec(), vec!["call"]));
        let entry = "Unknown column xyz for Last QSO in the settings file; ignored";
        let warn = crate::applog::Level::Warn;
        assert!(crate::applog::with(|log| log.shown(warn).any(|e| e.level == warn && e.source == "settings" && e.text == entry)));
        // Same nieznane nazwy: kolumny domyślne.
        let settings = ron::from_str::<Settings>("(columns:(last_qso:[\"abc\"]))").unwrap().upgraded(Lang::Pl);
        assert_eq!(names(&settings, QsoTable::Last), LAST);
    }

    /// Łączności dyplomu (add-award-contacts-window 2.1): starszy plik, „Niezależne kolumny”,
    /// „Nieznana kolumna w pliku ustawień” i błędna szerokość.
    #[test]
    fn kolumny_lacznosci_dyplomu() {
        let load = |text: &str| ron::from_str::<Settings>(text).unwrap().upgraded(Lang::Pl);
        let mut settings = load("(columns:(log:[\"call\"],log_widths:{\"call\":200}))");
        assert_eq!((names(&settings, QsoTable::Award), settings.has_default_columns(QsoTable::Award)), (LOG.to_vec(), true));
        settings.reset_columns(QsoTable::Log);
        settings.show_column(QsoTable::Award, Column::Qth, false);
        settings.set_column_width(QsoTable::Award, Column::Call, Some(150.0));
        let settings = load(&ron::to_string(&settings).unwrap());
        assert_eq!(names(&settings, QsoTable::Award), LOG.into_iter().filter(|n| *n != "qth").collect::<Vec<_>>());
        assert_eq!((settings.column_width(QsoTable::Award, Column::Call), settings.column_width(QsoTable::Log, Column::Call)), (Some(150.0), None));
        assert_eq!(names(&settings, QsoTable::Log), LOG);

        let settings = load("(columns:(award:[\"call\",\"xyz\"],award_widths:{\"call\":5}))");
        assert_eq!((names(&settings, QsoTable::Award), settings.column_width(QsoTable::Award, Column::Call)), (vec!["call"], None));
        let warn = crate::applog::Level::Warn;
        for entry in [
            "Unknown column xyz for Award contacts in the settings file; ignored",
            "Invalid width of column call for Award contacts in the settings file; using default",
        ] {
            assert!(crate::applog::with(|log| log.shown(warn).any(|e| e.level == warn && e.source == "settings" && e.text == entry)), "{entry}");
        }
    }

    /// resize-qso-table-columns 1.1: zapis i odczyt, niezależne okna, granice, „Ukrycie i ponowne
    /// pokazanie” i „Przywrócenie szerokości”.
    #[test]
    fn szerokosci_kolumn() {
        use QsoTable::{Last, Log};
        let mut settings = Settings::default().upgraded(Lang::Pl);
        assert_eq!((settings.column_width(Log, Column::Call), settings.has_default_columns(Log)), (None, true));
        settings.set_column_width(Log, Column::Call, Some(150.4));
        settings.set_column_width(Last, Column::Call, Some(70.0));
        let mut settings = ron::from_str::<Settings>(&ron::to_string(&settings).unwrap()).unwrap().upgraded(Lang::Pl);
        assert_eq!((settings.column_width(Log, Column::Call), settings.column_width(Last, Column::Call)), (Some(150.0), Some(70.0)));

        for (width, stored) in [(1.0, COLUMN_MIN), (5000.0, COLUMN_MAX), (300.0, 300.0)] {
            settings.set_column_width(Log, Column::Comment, Some(width));
            assert_eq!(settings.column_width(Log, Column::Comment), Some(stored));
        }
        settings.show_column(Log, Column::Comment, true);
        settings.show_column(Log, Column::Comment, false);
        settings.show_column(Log, Column::Comment, true);
        assert_eq!(settings.column_width(Log, Column::Comment), Some(300.0));

        assert!(!settings.has_default_columns(Last), "sama szerokość włącza przywracanie");
        settings.reset_columns(Last);
        assert_eq!((settings.column_width(Last, Column::Call), settings.has_default_columns(Last)), (None, true));
        assert_eq!(settings.column_width(Log, Column::Call), Some(150.0));
        settings.set_column_width(Log, Column::Call, None);
        assert_eq!((settings.column_width(Log, Column::Call), settings.column_width(Log, Column::Comment)), (None, Some(300.0)));
    }

    /// resize-qso-table-columns 1.2: „Nieznana kolumna i szerokość poza granicami”.
    #[test]
    fn bledne_szerokosci_w_pliku() {
        let text = "(station_name:\"RUN1\",columns:(log_widths:{\"xyz\":100,\"call\":5,\"name\":200,\"band\":NaN,\"mode\":inf,\"qth\":-80.5}))";
        let settings = ron::from_str::<Settings>(text).unwrap().upgraded(Lang::Pl);
        assert_eq!((settings.station_name.as_str(), names(&settings, QsoTable::Log)), ("RUN1", LOG.to_vec()));
        let widths: Vec<_> = Column::ALL.into_iter().filter_map(|c| Some((c, settings.column_width(QsoTable::Log, c)?))).collect();
        assert_eq!(widths, [(Column::Name, 200.0)]);
        let warn = crate::applog::Level::Warn;
        for entry in [
            "Unknown column xyz for Log in the settings file; ignored",
            "Invalid width of column call for Log in the settings file; using default",
            "Invalid width of column band for Log in the settings file; using default",
        ] {
            assert!(crate::applog::with(|log| log.shown(warn).any(|e| e.level == warn && e.source == "settings" && e.text == entry)), "{entry}");
        }
    }

    /// add-qso-table-columns: „Last QSO w zawodach” i „Wymiana w trybie Standard”.
    #[test]
    fn kolumny_wymiany() {
        let mut settings = Settings::default().upgraded(Lang::Pl);
        let exchange = [Column::Stx, Column::Srx, Column::StxText, Column::SrxText];
        let contest = settings.visible_columns(QsoTable::Last, true);
        assert_eq!(contest[..6].iter().map(|c| c.name()).collect::<Vec<_>>(), LAST);
        assert_eq!(contest[6..], exchange);
        assert_eq!(names(&settings, QsoTable::Last), LAST, "zapisany wybór bez zmian");
        settings.show_column(QsoTable::Log, Column::Srx, true);
        assert_eq!(settings.visible_columns(QsoTable::Log, false).last(), Some(&Column::Srx));
        assert_eq!(settings.visible_columns(QsoTable::Log, true)[14..], exchange);
    }

    #[test]
    fn stary_plik_i_zapis_ukladu_contest() {
        let mut settings: Settings = ron::from_str("()").unwrap();
        assert_eq!(settings.work_mode, WorkMode::Standard);
        let legacy: Settings = ron::from_str("(entry_layout:Contest)").unwrap();
        assert_eq!(legacy.work_mode, WorkMode::Contest);
        assert_eq!(settings.messages.run[0].text, "CQ {MYCALL} TEST");
        settings.work_mode = WorkMode::Contest;
        settings.messages.run[0].text = "CQ TEST {MYCALL}".into();
        let loaded: Settings = ron::from_str(&ron::to_string(&settings).unwrap()).unwrap();
        assert_eq!(loaded.work_mode, WorkMode::Contest);
        assert_eq!(loaded.messages.run[0].text, "CQ TEST {MYCALL}");
    }

    #[test]
    fn ustawienia_z_add_log_core_wczytuja_sie_bez_utraty() {
        // Format zapisywany przez `add-log-core` (RON, jak w magazynie eframe).
        let old = r#"(multi_op:true,last_log:Some("/Users/op/log.oxilog"))"#;
        let s: Settings = ron::from_str(old).unwrap();
        let s = s.upgraded(Lang::Pl);
        assert!(s.multi_op);
        assert_eq!(s.last_log, Some(PathBuf::from("/Users/op/log.oxilog")));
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

    /// add-bandmap-mode-filter 1.2, 2.1: lista emisji i filtr w pliku ustawień.
    #[test]
    fn lista_emisji_i_filtr_band_mapy() {
        let read = |s: &str| ron::from_str::<Settings>(s).unwrap();
        let s = read("(station_name: \"RUN1\", band_map: ())");
        assert_eq!(s.sync_address, "", "plik bez adresu synchronizacji");
        assert!(s.mode_list().eq(oxilog_core::band::DEFAULT_MODES), "brak pola: domyślne");
        assert_eq!(s.band_map_filter(), "");

        let mut s = Settings::default();
        s.show_mode("JT9", true);
        s.show_mode("CW", false);
        s.band_map.mode_filter = "CW".into();
        let back = read(&ron::to_string(&s).unwrap());
        assert_eq!(back, s);
        assert_eq!(back.mode_list().next(), Some("SSB"));
        assert!(back.mode_list().any(|m| m == "JT9"));
        assert_eq!(back.band_map_filter(), "CW", "karta Emisje nie zmienia filtra");
        for filter in crate::bandmap::FILTERS {
            s.band_map.mode_filter = filter.into();
            assert_eq!(read(&ron::to_string(&s).unwrap()).band_map_filter(), filter);
        }

        s.modes.clear();
        assert_eq!(read(&ron::to_string(&s).unwrap()).mode_list().count(), 0, "pusty wybór zostaje");
        let s = read("(station_name: \"RUN1\", modes: [\"XYZ\", \"FT8\"], band_map: (mode_filter: \"RTTY\"))");
        assert!(s.mode_list().eq(["FT8"]));
        assert_eq!((s.band_map_filter(), s.station_name.as_str()), ("", "RUN1"));
    }

    /// add-band-segments 3.1: granice pasm w pliku ustawień.
    #[test]
    fn granice_pasm() {
        let read = |text: &str| ron::from_str::<Settings>(text).unwrap().upgraded(Lang::Pl);
        assert_eq!(read("(multi_op: true)").band_plan(), BandPlan::default(), "brak pola: domyślne");

        let mut s = Settings::default().upgraded(Lang::Pl);
        s.set_band_limits("40M", [7_000_000, 7_040_000, 7_060_000, 7_300_000].into());
        let back = read(&ron::to_string(&s).unwrap());
        assert_eq!(back, s);
        assert_eq!(back.band_plan().get("40M").unwrap().end, 7_300_000);
        s.set_band_limits("40M", default_segments("40M").unwrap());
        assert!(s.band_limits.is_empty(), "wartości domyślne nie są zapisywane");

        let s = read("(station_name: \"RUN1\", band_limits: {\"40M\": (start: 7100000, cw_end: 7040000, digital_end: 7060000, end: 7050000), \"80M\": (start: 3500000, cw_end: 3560000, digital_end: 3600000, end: 3800000)})");
        assert_eq!((s.station_name.as_str(), s.band_plan().get("40M")), ("RUN1", default_segments("40M")));
        assert_eq!(s.band_plan().get("80M").unwrap().cw_end, 3_560_000, "poprawne pasmo zostaje");
        assert!(crate::applog::with(|l| l.shown(crate::applog::Level::Warn).any(|e| e.source == "settings" && e.text.contains("40M"))));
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
