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
    About,
    /// Okno DX-pedition (add-dxpedition-window D6).
    Dxpeditions,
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
    #[default]
    System,
    Light,
    Dark,
}

impl ThemePref {
    pub const ALL: [ThemePref; 3] = [ThemePref::System, ThemePref::Light, ThemePref::Dark];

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
    /// Granice pasm zmienione na karcie QRG; pozostałe pasma mają domyślne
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
            theme: ThemePref::System,
            wsjtx: crate::wsjtx::WsjtxSettings::default(),
            services: ServicesSettings::default(),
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

    /// Zaznaczenie emisji na karcie Emisje. Odznaczenie emisji wybranej na Band Mapie wyłącza
    /// filtr, żeby ponowne zaznaczenie nie włączyło go po cichu.
    pub fn show_mode(&mut self, mode: &'static str, on: bool) {
        if on {
            self.modes.insert(mode.to_owned());
        } else {
            self.modes.remove(mode);
            if self.band_map.mode_filter == mode {
                self.band_map.mode_filter.clear();
            }
        }
    }

    /// Filtr emisji Band Mapy; wartość, której nie ma na liście, oznacza wszystkie emisje.
    /// `contest`: emisje aktywnych zawodów, które też są na liście.
    pub fn band_map_filter(&self, contest: &[String]) -> &str {
        let filter = self.band_map.mode_filter.as_str();
        let listed = [crate::bandmap::PHONE, crate::bandmap::DIGITAL].contains(&filter) || self.mode_list().any(|m| m == filter) || contest.iter().any(|m| m == filter);
        if listed { filter } else { "" }
    }

    /// Obowiązujące granice pasm.
    pub fn band_plan(&self) -> BandPlan {
        BandPlan::with(self.band_limits.iter().map(|(band, s)| (band.as_str(), *s)))
    }

    /// Zmiana granic pasma na karcie QRG. Wartości równe domyślnym nie są zapisywane.
    pub fn set_band_limits(&mut self, band: &str, limits: Segments) {
        if default_segments(band) == Some(limits) {
            self.band_limits.remove(band);
        } else {
            self.band_limits.insert(band.to_owned(), limits);
        }
    }

    /// Ustawienia po wczytaniu: brakujące pola dostały wartości domyślne, a język
    /// przy pierwszym uruchomieniu pochodzi z systemu.
    pub fn upgraded(mut self, system_lang: Lang) -> Self {
        self.version = SETTINGS_VERSION;
        self.cw_wpm = self.cw_wpm.clamp(10, 50);
        self.lang.get_or_insert(system_lang);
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
        // Format karty Radio z `add-rig-control`, bez pól połączenia bezpośredniego.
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
    fn wyglad_domyslnie_systemowy_i_zapamietany() {
        let old: Settings = ron::from_str("(multi_op:true,cw_wpm:30)").unwrap();
        assert_eq!(old.theme, ThemePref::System);
        assert!(old.multi_op);
        assert_eq!(old.cw_wpm, 30);
        for theme in ThemePref::ALL {
            let settings = Settings { theme, ..old.clone() };
            let loaded: Settings = ron::from_str(&ron::to_string(&settings).unwrap()).unwrap();
            assert_eq!(loaded, settings);
        }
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
        assert!(s.mode_list().eq(oxilog_core::band::DEFAULT_MODES), "brak pola: domyślne");
        assert_eq!(s.band_map_filter(&[]), "");

        let mut s = Settings::default();
        s.show_mode("JT9", true);
        s.show_mode("CW", false);
        s.band_map.mode_filter = "JT9".into();
        let back = read(&ron::to_string(&s).unwrap());
        assert_eq!(back, s);
        assert_eq!(back.mode_list().next(), Some("SSB"));
        assert!(back.mode_list().any(|m| m == "JT9"));
        assert_eq!(back.band_map_filter(&[]), "JT9");
        s.show_mode("JT9", false);
        s.show_mode("JT9", true);
        assert_eq!(s.band_map_filter(&[]), "", "ponowne zaznaczenie nie przywraca filtra");

        s.modes.clear();
        assert_eq!(read(&ron::to_string(&s).unwrap()).mode_list().count(), 0, "pusty wybór zostaje");
        let s = read("(station_name: \"RUN1\", modes: [\"XYZ\", \"FT8\"], band_map: (mode_filter: \"XYZ\"))");
        assert!(s.mode_list().eq(["FT8"]));
        assert_eq!((s.band_map_filter(&[]), s.station_name.as_str()), ("", "RUN1"));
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
