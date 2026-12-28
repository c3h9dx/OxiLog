//! Aplikacja iced (design.md D1): wiadomości, aktualizacja stanu, okna (ramki albo okna systemowe).

use std::sync::Arc;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, mpsc};
use std::time::Duration;

use iced::futures::channel::mpsc as fmpsc;
use iced::futures::{Stream, StreamExt};
use iced::keyboard::{self, key::Named};
use iced::widget::{combo_box, operation, pane_grid};
use iced::{Event, Point, Size, Subscription, Task, event, window};

use oxilog_core::entry_messages::OperatingMode;
use oxilog_core::segments::{BandPlan, LimitError, Segments};
use oxilog_core::station_fields::STATION_FIELDS;
use oxilog_core::model::SolarIndices;
use oxilog_core::{Backend, Confirm, DeleteMode, NewQso, QsoEdit, Request, Service};
use uuid::Uuid;

use crate::fields::{parse_khz, parse_station, parse_value};
use crate::geom::{Rect, Vec2, pos2, vec2};
use crate::i18n::Lang;
use crate::listview::{Column, QsoTable};
use crate::settings::{WorkMode, STATION_NAME_MAX, Settings, WindowKind, WindowMode, validate_station_name};
use crate::state::{Command, ContestField, Core, DeleteDialog, Discard, EditQso, Effects, Kind, ProfileEditor, RefKind, SettingsTab};
use crate::windows::{Workspace, clamp_rect};

#[path = "contest_app.rs"]
pub(crate) mod contest_app;
#[path = "spot_app.rs"]
pub(crate) mod spot_app;
#[path = "pg_app.rs"]
pub(crate) mod pg_app;
#[path = "update_app.rs"]
pub(crate) mod update_app;
#[path = "sync_app.rs"]
pub(crate) mod sync_app;
#[path = "main_dialogs.rs"]
pub(crate) mod main_dialogs;

use crate::dock::Fit;
use main_dialogs::{MainDialog, menu_shortcut};

/// Wysokość paska stanu na dole okna głównego.
pub const STATUS_H: f32 = 30.0;
/// Identyfikator pola znaku w New QSO (fokus po zapisie).
pub const CALL_ID: &str = "entry-call";
pub const RECEIVED_RST_ID: &str = "contest-received-rst";
pub const SENT_RST_ID: &str = "contest-sent-rst";
pub const SENT_GROUP_ID: &str = "contest-sent-group";
pub const RECEIVED_GROUP_ID: &str = "contest-received-group";
pub const FREQ_ID: &str = "contest-freq";
pub const OPERATOR_ID: &str = "operator-new";
/// Opóźnienie zapisu ustawień po zmianie (D5): przeciąganie granic nie zapisuje przy każdym ruchu.
const SAVE_DELAY: Duration = Duration::from_millis(500);
/// Czas na ustalenie rozmiaru okna głównego po przełączeniu trybu (D4).
const SETTLE: Duration = Duration::from_millis(700);
/// Minimalny rozmiar ramki (D2).
pub const FRAME_MIN: f32 = 120.0;
/// Odstęp między ramkami w `pane_grid`.
pub const FRAME_SPACING: f32 = 6.0;
/// Margines wokół obszaru ramek w oknie głównym.
pub const FRAMES_PAD: f32 = 6.0;
/// Minimalny rozmiar okna głównego i okien systemowych.
const MAIN_MIN: Size = Size::new(520.0, 180.0);
const OS_WINDOW_MIN: Size = Size::new(320.0, 120.0);
/// Margines zawartości okna systemowego (`ui.rs`, widok okna).
const OS_WINDOW_PAD: f32 = 8.0;
/// Ramka Mapy wokół samej mapy: margines zawartości 6 px, obramowanie i pasek tytułu
/// (rework-map-window D4); z zapasem, żeby mapa nie była mniejsza niż `MAP_MIN`.
const MAP_FRAME_EXTRA: Size = Size::new(14.0, 46.0);

/// Minimalna zawartość ramki w trybie jednookienkowym: dla Mapy `MAP_MIN` z otoczeniem
/// ramki, dla pozostałych zero (pilnuje ich `FRAME_MIN` w `pane_grid`).
fn frame_min(k: WindowKind) -> Vec2 {
    let m = crate::map::MAP_MIN;
    if k == WindowKind::Map { vec2(m.width + MAP_FRAME_EXTRA.width, m.height + MAP_FRAME_EXTRA.height) } else { vec2(0.0, 0.0) }
}

/// Minimalny rozmiar okna systemowego w trybie wielookienkowym (D4 dla Mapy).
fn os_window_min(k: WindowKind) -> Size {
    if k == WindowKind::Map {
        let m = crate::map::MAP_MIN;
        Size::new(OS_WINDOW_MIN.width.max(m.width + 2.0 * OS_WINDOW_PAD), OS_WINDOW_MIN.height.max(m.height + 2.0 * OS_WINDOW_PAD))
    } else if k == WindowKind::QslPrint {
        // Podgląd naklejki, pola własnego formatu i rysunek arkusza bez przewijania.
        Size::new(960.0, 680.0)
    } else {
        OS_WINDOW_MIN
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryField {
    Ref(RefKind),
    Call,
    Freq,
    Band,
    Mode,
    RstSent,
    RstRcvd,
    Grid,
    Name,
    Qth,
    /// Komentarz do QSO (add-sota-csv-export).
    Comment,
    /// Moc w watach, w sekcji danych stacji (trim-station-fields D3).
    TxPwr,
    /// Propagacja i odbiór (add-qso-propagation-entry 3.1).
    PropMode,
    SatName,
    FreqRx,
    BandRx,
    VuccGrids,
    /// Ręczny czas QSO (add-manual-qso-time).
    QsoTime(crate::state::TimeField),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditField {
    Ref(RefKind),
    Call,
    Time,
    Freq,
    Band,
    Mode,
    RstSent,
    RstRcvd,
    Stx,
    Srx,
    SentText,
    ReceivedText,
    State,
    Cnty,
    Grid,
    Name,
    Qth,
    Comment,
    /// Moc w watach (trim-station-fields D3).
    TxPwr,
    /// Propagacja i satelita (add-vucc-award 2.1).
    PropMode,
    SatName,
    /// Odbiór i lokatory graniczne (add-qso-propagation-entry 2.2).
    FreqRx,
    BandRx,
    VuccGrids,
    /// Kraj DXCC i strefy (add-dxcc 2.3).
    Dxcc,
    Cont,
    Cqz,
    Ituz,
    QslDate(crate::state::QslKind),
    /// Data wysłania do serwisu (add-online-services 3.1).
    SentDate(oxilog_core::model::UploadService),
    /// Data wysłania i manager własnej karty QSL (add-qsl-card-sending 4.1).
    CardDate,
    CardManager,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableId {
    Log,
    Last,
    /// Spoty okna Cluster.
    Spots,
    Award,
}

impl TableId {
    /// Przewijane wiersze tabeli QSO.
    pub fn scroll_id(self) -> &'static str {
        match self {
            TableId::Log => "log-rows",
            TableId::Last => "last-rows",
            TableId::Spots => "spot-rows",
            TableId::Award => "award-rows",
        }
    }
}

/// Rodzaj filtra pasm wybierany w oknie Cluster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClusterFilterChoice {
    All,
    Current,
    Selected,
}

/// Pole serwera na karcie Cluster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerField {
    Name,
    Host,
    Port,
    Login,
    /// Polecenia po zalogowaniu (add-cluster-cc11 D2).
    Commands,
}


#[derive(Debug, Clone)]
pub enum Message {
    Cabrillo(crate::cabrillo_app::Action),
    /// Synchronizacja logów w sieci (add-log-sync-network).
    Sync(sync_app::Action),
    /// Okno „Aktualizacja” (add-self-update).
    Update(update_app::Action),
    Wake,
    /// Odświeżenie terminatora co minutę przy otwartej Mapie (D6).
    /// Przerysowanie co minutę okien zależnych od czasu (Mapa, DX-pedition).
    RedrawTick,
    /// Sprawdzenie ważności pogody kosmicznej (co minutę, także bez otwartej Mapy).
    SpaceWeatherCheck,
    /// Nowe wartości indeksu K i SFI z internetu albo z kopii (add-space-weather D3).
    SpaceWeather(crate::online::Cached<crate::space_weather::SpaceWeather>),
    /// Lista krajów DXCC z usługi `online` (add-dxcc D1).
    Cty(crate::online::Cached<String>),
    /// Lista Big CTY z usługi `online` (use-big-cty-in-standard).
    BigCty(crate::online::Cached<crate::cty::BigCty>),
    /// Lista ekspedycji z ADXO: kopia lokalna albo nowe pobranie (add-dxpedition-window D2).
    Dxpeditions(crate::online::Cached<Vec<crate::dxpedition::Expedition>>),
    /// Okno połączenia z logiem PostgreSQL.
    Postgres(pg_app::Action),
    /// Zapis ustawień po opóźnieniu (D5).
    SaveNow,
    /// Kliknięcie adresu w oknie O programie albo w dokumencie: otwarcie w przeglądarce systemu.
    OpenUrl(std::borrow::Cow<'static, str>),
    /// Interfejs grafiki i karta, którymi iced rysuje okna (log-graphics-adapter D2).
    GraphicsInfo { backend: String, adapter: String },
    /// Koniec ustalania rozmiaru okna głównego po przełączeniu trybu (D4).
    Settled,
    /// Rzeczywiste położenie i rozmiar okna głównego po ustaleniu.
    MainGeometry(Option<Point>, Size),
    Event(window::Id, Event, bool),
    Monitor(Option<Size>),
    /// Kliknięcie w New QSO zablokowane przez okno dialogowe (add-dialog-window D5).
    RaiseDialog,
    /// Rozmiar treści osobnego okna dialogowego (add-dialog-window D3).
    DialogMeasured(MainDialog, Size),
    /// Polecenie z paska menu w oknie (Windows, Linux).
    Cmd(Command),
    /// Rozwinięte menu paska w oknie (indeks) albo zamknięte.
    MenuBar(Option<usize>),
    // Ekran startowy
    StartBackend(Backend),
    StartCreate,
    StartOpen,
    StartOpenLast,
    /// Ostatnie połączenie z PostgreSQL z ekranu startowego.
    StartOpenPostgres,
    /// Plik wybrany w oknie zapisu nowego logu (`None`: anulowano).
    CreateLogAt(Option<PathBuf>),
    /// Plik wybrany w oknie otwierania logu (`None`: anulowano).
    OpenLogAt(Option<PathBuf>),
    // New QSO
    Entry(EntryField, String),
    EntryOverride(&'static str, String),
    EntrySubmit,
    ToggleRun,
    SendCwMacro(u8),
    /// Przejście do treści komunikatu w Ustawieniach (disable-idle-cw-buttons D3).
    OpenCwMacro(OperatingMode, usize),
    ContestEnter,
    ContestChoose(String),
    ContestProfile(Option<Uuid>),
    ContestProfileName(String),
    ContestStationCall(String),
    ContestAccept,
    ContestCancel,
    /// Tekst grupy wymiany nadawanej (`sent`) albo odebranej (redesign-contest-qso-entry).
    ContestGroup { sent: bool, value: String },
    /// Emisja wybrana z listy w układzie Contest.
    ContestMode(String),
    /// Naciśnięcie przycisku myszy w oknie `id` przy aktywnych zawodach.
    ContestPress(window::Id),
    /// Pole z fokusem po zmianie fokusu; `None`: żadne z identyfikatorem.
    ContestFocus(Option<iced::widget::Id>),
    /// Run albo S&P wybrane przyciskiem radiowym.
    SetRunMode(oxilog_core::entry_messages::OperatingMode),
    EditCwTemplate(OperatingMode, usize, bool, String),
    PickProfile(Uuid),
    ShowProfiles,
    ToggleStation,
    /// Sekcja „Propagacja i odbiór” w New QSO.
    TogglePropagation,
    /// Przełącznik „Czas teraz” w New QSO (add-manual-qso-time).
    EntryTimeNow(bool),
    // Log
    Search(QsoTable, String),
    FilterBand(QsoTable, Option<String>),
    FilterMode(QsoTable, Option<String>),
    FilterProfile(QsoTable, Option<Option<Uuid>>),
    FilterOperator(QsoTable, Option<Option<String>>),
    DateFrom(QsoTable, String),
    DateTo(QsoTable, String),
    ClearFilters(QsoTable),
    SortBy(QsoTable, Column),
    /// Okno Łączności dyplomu z QSO podmiotu, na wszystkich pasmach albo na jednym.
    AwardContacts(crate::listview::Subject, Option<String>),
    /// Własny znak wybrany w oknie Dyplomy; `None` = wszystkie.
    AwardsMyCall(Option<String>),
    /// Filtr własnego znaku w oknie Łączności dyplomu.
    FilterStationCall(Option<String>),
    /// Usunięcie filtra podmiotu w tym oknie.
    ClearSubject,
    /// Menu kolumn tabeli QSO: otwarcie prawym przyciskiem na nagłówku albo zamknięcie.
    ColumnMenu(Option<crate::column_menu::ColumnMenu>),
    ColumnShow(QsoTable, Column, bool),
    ColumnsReset(QsoTable),
    /// Ruch przeciąganej krawędzi kolumny, puszczenie przycisku i dwuklik na krawędzi.
    ColumnDrag(crate::column_resize::ColumnDrag),
    ColumnDragEnd,
    ColumnAutoWidth(QsoTable, Column),
    RowClick(Uuid),
    RowOpen(Uuid),
    Scrolled(TableId, f32),
    // Ustawienia
    SettingsTab(SettingsTab),
    /// Wpis na karcie Pasma i emisje: pasmo, numer granicy (0–3) i tekst.
    QrgField(&'static str, usize, String),
    QrgReset,
    Lang(Lang),
    Mode(WindowMode),
    MultiOp(bool),
    /// Emisja na listach wyboru: zaznaczona albo nie (karta Pasma i emisje).
    ShowMode(&'static str, bool),
    /// Pobieranie danych z internetu (add-space-weather D5); wyłączenie usuwa subskrypcje zbiorów.
    Internet(bool),
    /// Wyjście z pola znaku w New QSO (add-callbook-lookup D3).
    CallBlur,
    /// Wynik sprawdzenia znaku w callbookach dla generacji formularza.
    CallbookResult { call: String, generation: u64, resolution: crate::callbook::Resolution },
    /// Karta Serwisy: przełącznik, login albo hasło serwisu.
    ServiceLogin(crate::services::ServiceId, crate::state::LoginEdit),
    /// Karta Serwisy: pole konta Club Log.
    ClubLogEdit(crate::state::ClubLogEdit),
    /// QTH Nickname konta eQSL na karcie Serwisy (add-eqsl-sync).
    EqslNickname(String),
    /// Karta Serwisy: pole sekcji LoTW (add-lotw-sync).
    LotwEdit(crate::state::LotwEdit),
    /// Wynik sprawdzenia TQSL w tle.
    TqslProbed(Arc<crate::lotw::TqslProbe>),
    /// Odpowiedź protokołu serwisu na wysyłkę (add-online-services D8).
    ServiceUploaded(crate::services::ServiceId, Result<crate::services::UploadOutcome, crate::services::ServiceError>),
    /// Odpowiedź protokołu serwisu na pobranie potwierdzeń (ADIF).
    ServiceDownloaded(crate::services::ServiceId, Result<Vec<u8>, crate::services::ServiceError>),
    /// Zamówienia OQRS z Club Log dla logu o tym identyfikatorze.
    OrdersDownloaded(Uuid, Result<crate::clublog::Orders, crate::services::ServiceError>),
    /// Karta CAT (add-rig-control D5).
    /// Sposób sterowania radiem; `None` je wyłącza.
    RigControl(Option<crate::rig::RigConnection>),
    RigHost(String),
    RigPort(String),
    RigPoll(String),
    /// Zatwierdzenie pola odstępu odczytu (Enter): wartość spoza zakresu przycięta do niego.
    RigPollCommit,
    /// Sposób połączenia z radiem (add-hamlib-direct D5).
    /// Wyszukiwanie modelu Hamlib na karcie CAT.
    /// Tekst wpisany w polu modelu radia, otwarcie jego listy i zamknięcie bez wyboru.
    RigModelQuery(String),
    RigModelOpen,
    RigModelClose,
    RigModel(u32),
    /// Port szeregowy albo `host:port` radia (połączenie bezpośrednie).
    RigDevice(String),
    /// Prędkość portu szeregowego; `None`: domyślna modelu.
    RigSpeed(Option<u32>),
    /// „Wyłącz pamięć podręczną rigctld”.
    RigNoCache(bool),
    /// Ponowne odczytanie listy portów szeregowych.
    RigPorts,
    /// Karta Cluster (add-dx-cluster D5).
    ClusterOnStart(bool),
    /// Opcja „Nie wysyłaj spotów” (add-cluster-spotting D2).
    ClusterNoSpots(bool),
    ClusterFormat(crate::cluster::FormatChoice),
    /// Serwer wybrany do edycji na karcie Cluster.
    ClusterEdit(u32),
    ClusterAdd,
    ClusterRemove,
    ClusterField(ServerField, String),
    // Okno Cluster
    Cluster(u32, crate::cluster::ClusterEvent),
    /// Widoczność spotów WSJT-X w oknie Cluster.
    ClusterShowWsjtx(bool),
    // WSJT-X (add-wsjt-x-udp)
    Wsjtx(crate::wsjtx::WsjtxEvent),
    WsjtxEnabled(bool),
    WsjtxPort(String),
    /// Połączenie z serwerem (`true`) albo rozłączenie (`false`).
    ClusterToggle(u32, bool),
    /// Serwer, do którego idą polecenia z pola konsoli.
    ClusterTarget(u32),
    ClusterInput(String),
    ClusterSend,
    /// Wygaszanie starych spotów (D5) i odświeżenie ich wieku co 30 s (show-spot-age D2).
    ClusterTick,
    ClusterFilter(ClusterFilterChoice),
    ClusterBand(&'static str),
    ClusterConsole,
    SpotClick(u64),
    /// Band Map: kółko myszy (`true`: przybliżenie) i kliknięcie w skalę (Hz).
    BandMapZoom(bool),
    /// Filtr emisji Band Mapy (add-bandmap-mode-filter D4).
    BandMapMode(String),
    BandMapTune(i64),
    /// Menu podręczne Band Mapy: otwarcie w podanym miejscu albo zamknięcie.
    BandMapMenu(Option<crate::bandmap::MenuPlace>),
    /// Czyszczenie Band Mapy (add-bandmap-clear-menu D3): spoty starsze niż 15 minut z pasma
    /// podanego w menu albo wszystkie.
    BandMapClearOld(&'static str),
    BandMapClearAll,
    /// Menu podręczne tabeli spotów: otwarcie w miejscu względem tabeli albo zamknięcie.
    ClusterMenu(Option<iced::Point>),
    /// Menu serwera na pasku okna Cluster (add-cluster-spotting D7) i jego „Wysyłaj spoty tutaj”.
    ServerMenu(Option<(u32, iced::Point)>),
    ClusterSpotServer(u32),
    // Okno Spot
    SpotEdit(spot_app::SpotField, String),
    SpotSend,
    SpotClose,
    /// Usunięcie wszystkich spotów z programu (add-cluster-clear-menu D1).
    ClusterClearSpots,
    SpotOpen(u64),
    StationName(String),
    // Profile QSO
    NewProfile,
    ShowProfile(Uuid),
    Activate(Uuid),
    EdName(String),
    EdField(&'static str, String),
    EdSave,
    EdLock,
    EdRestore,
    EdDelete,
    /// Odpowiedzi na pytanie o niezapisane zmiany profilu.
    DiscardYes,
    DiscardNo,
    DelWith,
    DelKeep,
    DelCancel,
    ConfirmYes,
    ConfirmNo,
    // Edycja QSO
    Edit(EditField, String),
    EditOverride(&'static str, String),
    /// Wybór Profilu QSO w Edycji QSO (add-qso-edit-profile-picker).
    EditQsoProfile(Uuid),
    /// Stan potwierdzenia w Edycji QSO.
    EditQsl(crate::state::QslKind, oxilog_core::model::QslRcvd),
    /// Stan wysłania do serwisu w Edycji QSO.
    EditSent(oxilog_core::model::UploadService, oxilog_core::model::SentView),
    /// Stan i droga własnej karty QSL w Edycji QSO.
    EditCardState(oxilog_core::model::CardState),
    EditCardVia(Option<oxilog_core::model::CardVia>),
    EditSave,
    EditDelete,
    EditDeleteConfirm(bool),
    /// Pasek stanu: połącz z serwerem od razu i wyślij odrzucone QSO jeszcze raz.
    Reconnect,
    EditCancel,
    // Operator
    OpChoose(Option<String>),
    OpNew(String),
    OpSubmit,
    OpConfirm,
    LogInfoClose,
    ReportClose,
    /// Okno DXCC: licz eQSL jako potwierdzenie (add-dxcc D4).
    DxccCountEqsl(bool),
    /// Rozwinięcie listy mnożników w oknie Contest.
    ContestMultsToggle,
    /// Próg poziomu w oknie Dziennik (add-app-log).
    AppLogLevel(crate::applog::Level),
    /// Zdarzenia okna Dyplomy (add-awards).
    Awards(crate::ui::awards_view::AwardsMsg),
    /// Okno „Drukuj karty QSL” (add-qsl-label-printing).
    QslPrint(crate::qsl_print::Action),
    /// Wybór rodzaju importu potwierdzeń: plik, potem import (`None`: rezygnacja).
    /// Plik wybrany do importu potwierdzeń (`None`: rezygnacja w oknie wyboru).
    QslFile(oxilog_core::qsl::QslSource, Option<std::path::PathBuf>),
    /// Wybrany plik próśb o karty z Club Log.
    CardRequestFile(Option<std::path::PathBuf>),
    /// Plik wybrany do importu ADIF (`None`: rezygnacja w oknie wyboru).
    AdifImportFile(Option<std::path::PathBuf>),
    /// Plik ADIF odczytany w tle albo błąd odczytu.
    AdifParsed(Result<std::sync::Arc<oxilog_core::adif::Adif>, String>),
    AdifProfile(oxilog_core::ImportProfile),
    AdifImportStart,
    AdifImportClose,
    AdifExportScope(crate::adif_app::ExportScope),
    /// Przejście do wyboru pliku eksportu.
    AdifExportChoose,
    /// Plik wybrany do eksportu (`None`: rezygnacja).
    AdifExportFile(Option<std::path::PathBuf>),
    AdifExportClose,
    /// Okno eksportu SOTA CSV (add-sota-csv-export).
    SotaExportScope(crate::adif_app::ExportScope),
    SotaExportChoose,
    SotaExportFile(Option<std::path::PathBuf>),
    SotaExportClose,
    /// Okno „Problematyczne wpisy” (add-import-problems-window).
    Problems(crate::problems::Action),
    /// Odświeżenie paska postępu importu albo eksportu.
    AdifTick,
    // Ramki i okna
    Close(WindowKind),
    PaneClick(pane_grid::Pane),
    PaneDrag(pane_grid::DragEvent),
    PaneResize(pane_grid::ResizeEvent),
    /// Rozmiar obszaru ramek trybu jednookienkowego (do minimum okna głównego).
    GridSize(Size),
    /// Zdarzenie zadania radia (add-rig-control).
    Rig(crate::rig::RigEvent),
    /// Rozmiar paska menu w oknie (gdy jest) i paska stanu: otoczenie ramek.
    MenuBarSize(Size),
    StatusBarSize(Size),
}

/// Modele radia w polu z listą na karcie CAT (improve-cluster-and-radio-settings D3).
pub struct RigModels {
    pub list: &'static [crate::hamlib::Model],
    pub state: combo_box::State<crate::ui::Pick<u32>>,
}

impl RigModels {
    fn new(list: &'static [crate::hamlib::Model]) -> Self {
        Self { list, state: combo_box::State::new(list.iter().map(|m| crate::ui::pick(m.label(), m.number)).collect()) }
    }
}

pub struct App {
    pub core: Core,
    /// Stan serwisów internetowych i działania w toku (add-online-services D1, D8).
    pub(crate) services: crate::services::Runtime,
    /// Callbooki: sesje i pamięć podręczna (add-callbook-lookup).
    pub(crate) callbook: crate::callbook::Runtime,
    pub settings: Settings,
    /// Udostępnianie logu i okno „Logi w sieci” (add-log-sync-network).
    pub(crate) sync: sync_app::State,
    pub(crate) contest_dirs: contest_app::ContestDirs,
    pub(crate) contest_catalog: oxilog_core::contest::Catalog,
    pub(crate) contest_picker: Option<contest_app::ContestPicker>,
    contest_pending: Option<(Uuid, crate::settings::ContestSession)>,
    pub(crate) active_contest: Option<contest_app::ActiveContest>,
    pub(crate) contest_mults_open: bool,
    /// Próg poziomu okna Dziennik, na czas sesji (add-app-log D6).
    pub(crate) app_log_level: crate::applog::Level,
    /// Stan widoku okna Dyplomy (add-awards D6).
    pub(crate) awards_view: crate::ui::awards_view::AwardsView,
    /// Stan okna „Drukuj karty QSL” (add-qsl-label-printing).
    pub(crate) qsl: crate::qsl_print::QslPrint,
    pub(crate) updates: update_app::Updates,
    saved: Option<Settings>,
    save_pending: bool,
    pub ws: Workspace,
    pub settings_tab: SettingsTab,
    /// Pole treści komunikatu, które ma dostać kursor, gdy będzie widoczne (disable-idle-cw-buttons D3).
    macro_focus: Option<(OperatingMode, usize)>,
    pub station_name_edit: String,
    /// Pola karty CAT w trakcie wpisywania (port i odstęp przyjmowane, gdy są poprawne).
    pub rig_port_edit: String,
    pub rig_poll_edit: String,
    menu_rx: mpsc::Receiver<Command>,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    menu_tx: Option<mpsc::Sender<Command>>,
    #[cfg(target_os = "macos")]
    menu: Option<crate::menu_macos::NativeMenu>,
    /// Pasek menu w oknie: na Windows i Linuksie, na macOS tylko z `OXILOG_MENU_BAR=1` (test).
    pub menu_bar: bool,
    pub menu_bar_open: Option<usize>,
    pub main_id: window::Id,
    os_windows: BTreeMap<WindowKind, window::Id>,
    os_geom: BTreeMap<WindowKind, (Option<Point>, Size)>,
    main_pos: Option<Point>,
    pub main_size: Size,
    settling: bool,
    monitor: Option<Size>,
    /// Ramki trybu jednookienkowego (D2); `None` poza tym trybem albo bez ramek.
    pub panes: Option<pane_grid::State<WindowKind>>,
    /// Pionowe przewinięcie tabel (do rysowania tylko widocznych wierszy).
    pub scroll: [f32; 4],
    /// Fokus w New QSO według D9: Esc czyści wtedy łączność.
    entry_active: bool,
    pub contest_mode: OperatingMode,
    /// Częstotliwość i emisja z ostatniego wyjścia z Run, dla Alt+Q (add-contest-bandmap-jump D5).
    run_place: Option<(i64, String)>,
    /// Okno z fokusem klawiatury; puste, gdy aktywny jest inny program.
    focused: Option<window::Id>,
    /// Okna dialogowe okna głównego otwarte przy ostatnim sprawdzeniu (raise-main-dialogs D1).
    dialogs_seen: [bool; MainDialog::ALL.len()],
    /// Okno połączenia z logiem PostgreSQL.
    pub pg_window: Option<pg_app::PgWindow>,
    /// Katalog lokalnych kopii logów PostgreSQL (add-postgres-sync D3).
    pub copies: Option<PathBuf>,
    /// Osobne okno z oknem dialogowym i zmierzone wysokości treści (add-dialog-window D1, D3).
    pub(crate) dialog_window: Option<main_dialogs::DialogWindow>,
    dialog_heights: BTreeMap<MainDialog, f32>,
    /// Prośba o uaktywnienie okna dialogowego po ponownym poleceniu (raise-main-dialogs D2).
    raise_dialog: bool,
    /// Raport czeka na powrót użytkownika do programu (raise-main-dialogs D3).
    raise_on_return: bool,
    pub cw_error: Option<String>,
    cw_until: Option<std::time::Instant>,
    duplicate_key: Option<(Uuid, Uuid, String, String, String)>,
    pub map_cache: crate::map::MapCache,
    /// Skala Band Map w pamięci podręcznej i jej klucz (add-band-map D3).
    pub bandmap_cache: iced::widget::canvas::Cache,
    pub bandmap_key: std::cell::Cell<Option<crate::bandmap::ScaleKey>>,
    /// Numery spotów wyczyszczonych z Band Mapy; w `spots` zostają (add-bandmap-clear-menu D1).
    pub bandmap_hidden: std::collections::HashSet<u64>,
    /// Otwarte menu podręczne Band Mapy.
    pub bandmap_menu: Option<crate::bandmap::MenuPlace>,
    /// Otwarte menu podręczne tabeli spotów: miejsce kliknięcia względem tabeli.
    pub cluster_menu: Option<iced::Point>,
    /// Otwarte menu serwera na pasku okna Cluster: numer serwera i miejsce w oknie
    /// (add-cluster-spotting D7).
    pub server_menu: Option<(u32, iced::Point)>,
    /// Numer ostatniej próby wysłania spotu.
    spot_attempt: u64,
    /// Otwarte menu kolumn tabeli QSO.
    pub column_menu: Option<crate::column_menu::ColumnMenu>,
    /// Trwające przeciąganie krawędzi kolumny; do ustawień trafia po puszczeniu przycisku.
    pub column_drag: Option<crate::column_resize::ColumnDrag>,
    /// Radio: kanał poleceń zadania, bieżący stan (`None`: brak połączenia) i ostatnia
    /// wartość z radia dla reguły podążania (add-rig-control D3).
    rig_cmd: Option<tokio::sync::mpsc::UnboundedSender<crate::rig::RigCommand>>,
    pub rig_state: Option<crate::rig::RigState>,
    rig_last: Option<crate::rig::RigState>,
    /// Obszar ramek ostatnio zmierzony w widoku (`sensor`).
    grid_size: Option<Size>,
    /// Wysokości paska menu i paska stanu (stałe przy zmianie rozmiaru okna).
    menu_bar_h: f32,
    status_bar_h: f32,
    /// Minimum okna głównego ostatnio przekazane systemowi.
    main_min: Size,
    /// Miejsce potrzebne ramkom przy ostatnim ustaleniu minimum i rozmiar okna z tej chwili,
    /// którego minimum nie przekracza (keep-main-window-size D3).
    main_need: Size,
    main_cap: Size,
    /// Układ ramek zmienił się i Mapa może potrzebować miejsca (D2).
    fit_pending: bool,
    /// DX Cluster (add-dx-cluster D1, D5): połączenia według numeru serwera (każde to
    /// subskrypcja), wspólna lista spotów i podgląd konsoli.
    pub clusters: BTreeMap<u32, crate::cluster::ClusterConn>,
    /// Serwer edytowany na karcie Cluster i serwer, do którego idą polecenia z konsoli.
    pub cluster_edit: Option<u32>,
    pub spots: oxilog_core::spot::SpotList,
    /// Integracja UDP z WSJT-X: kanał poleceń zadania, błąd nasłuchu i wysłane wyróżnienia.
    pub wsjtx: crate::wsjtx::WsjtxState,
    /// Tekst pola portu WSJT-X w Ustawieniach.
    pub wsjtx_port_edit: String,
    /// Teksty wierszy karty Pasma i emisje zmienione od jej otwarcia (add-band-segments D10).
    pub qrg_edit: BTreeMap<&'static str, [String; 4]>,
    /// Granice pasm z ostatniego wpisu w Dzienniku (D11).
    qrg_logged: BandPlan,
    /// Oznaczenia nowości spotów według numeru spotu (add-dxcc D4): dopisywane dla nowych
    /// spotów, liczone od nowa po zmianie zestawienia, listy krajów albo ustawienia eQSL.
    pub spot_marks: HashMap<u64, crate::dxcc_state::SpotMarks>,
    /// Lista spotów zmieniła się od ostatniego liczenia oznaczeń.
    spots_changed: bool,
    /// Oznaczenia do przeliczenia w całości.
    marks_stale: bool,
    /// Czy przy ostatnim liczeniu oznaczeń był otwarty log.
    marks_log_open: bool,
    /// Ostatnie wartości indeksu K i SFI; w stanie aplikacji, więc gotowe przy otwarciu Mapy (D5).
    pub space_weather: Option<crate::space_weather::SpaceWeather>,
    /// Wartości pogody kosmicznej, których utrata ważności jest już w Dzienniku.
    space_weather_expired: Vec<crate::space_weather::Field>,
    /// Lista CTY (tryb Contest i funkcje zawodów); `None`: lista niedostępna (brak kopii i
    /// brak pobrania). Bieżące rozpoznania używają [`App::dxcc_list`].
    pub cty: Option<std::sync::Arc<oxilog_core::dxcc::CtyList>>,
    /// Lista Big CTY (tryb Standard); `None`: lista niedostępna.
    pub big_cty: Option<std::sync::Arc<oxilog_core::dxcc::CtyList>>,
    /// Ekspedycje z ADXO; `None`: brak kopii i brak pobrania.
    pub dxpeditions: Option<Vec<crate::dxpedition::Expedition>>,
    /// Źródło DXCC z ostatniego sprawdzenia: punkt odniesienia wpisu o zmianie źródła.
    dxcc_source_seen: crate::cty::Source,
    /// Liczba wpisów o zmianie źródła DXCC w tej sesji (sprawdzenie w testach).
    dxcc_source_changes: u32,
    /// Wpis o nieudanym łączeniu z radiem już dodany (bez wpisu po każdej próbie).
    rig_fail_logged: bool,
    /// Wyszukiwanie modelu Hamlib na karcie CAT.
    pub rig_model_query: String,
    /// Lista pola modelu radia; `None` bez biblioteki Hamlib i przed wejściem na kartę CAT.
    pub rig_models: Option<RigModels>,
    /// Porty szeregowe z chwili otwarcia karty CAT (podpowiedź pola urządzenia).
    pub rig_ports: Vec<String>,
    pub console: crate::cluster::Consoles,
    pub cluster_input: String,
    pub cluster_error: Option<String>,
    pub cluster_port_edit: String,
    pub show_console: bool,
    pub spot_selected: Option<u64>,
    /// Ostatnio kliknięto spot: Enter przenosi go do New QSO.
    spot_armed: bool,
    cluster_autostart_done: bool,
    /// Ostatnie sprawdzenie TQSL (add-lotw-sync D1); `None`: jeszcze nie sprawdzono.
    pub tqsl: Option<Arc<crate::lotw::TqslProbe>>,
    /// Skąd brać TQSL; w testach atrapa.
    pub tqsl_env: crate::lotw::TqslEnv,
    /// Ostatnie wpisy Dziennika o stanie TQSL: ten sam stan nie jest logowany ponownie.
    tqsl_logged: Vec<String>,
}

static WAKE_TX: OnceLock<fmpsc::UnboundedSender<()>> = OnceLock::new();
static WAKE_RX: Mutex<Option<fmpsc::UnboundedReceiver<()>>> = Mutex::new(None);

fn cw_key(key: Named) -> Option<u8> {
    [Named::F1, Named::F2, Named::F3, Named::F4, Named::F5, Named::F6, Named::F7, Named::F8]
        .iter().position(|&candidate| candidate == key).map(|index| index as u8 + 1)
}

fn inserted_space(old: &str, new: &str) -> bool {
    if new.len() != old.len() + 1 {
        return false;
    }
    let position = old.bytes().zip(new.bytes()).position(|(a, b)| a != b).unwrap_or(old.len());
    new.as_bytes()[position] == b' ' && old.as_bytes()[position..] == new.as_bytes()[position + 1..]
}

fn contest_text(value: &str) -> Option<String> {
    (!value.trim().is_empty()).then(|| value.to_owned())
}

fn parse_contest_serial(value: &str, field: &str) -> Result<Option<i64>, String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    value.parse().ok().filter(|&value| value >= 0).map(Some)
        .ok_or_else(|| tr!("contest-invalid-field", field = field))
}

fn wake() {
    if let Some(tx) = WAKE_TX.get() {
        let _ = tx.unbounded_send(());
    }
}

fn wake_stream() -> impl Stream<Item = Message> {
    let rx = WAKE_RX.lock().unwrap().take().expect("strumień wybudzeń uruchamiany raz");
    rx.map(|()| Message::Wake)
}

/// Okno wyboru pliku logu. Zawsze asynchroniczne: synchroniczne okno w obsłudze zdarzenia
/// uruchamia na macOS zagnieżdżoną pętlę zdarzeń, a zdarzenie myszy w tej pętli kończy się
/// paniką winit, której nie da się przechwycić (program przerywa pracę).
fn log_dialog() -> rfd::AsyncFileDialog {
    rfd::AsyncFileDialog::new().add_filter(tr!("file-filter"), &["oxilog", "sqlite"])
}

fn pick_log_file() -> Task<Message> {
    let dialog = log_dialog().pick_file();
    Task::perform(async move { dialog.await.map(|h| h.path().to_owned()) }, Message::OpenLogAt)
}

fn to_size(v: Vec2) -> Size {
    Size::new(v.x, v.y)
}

/// Wiadomość po upływie czasu, bez stałego taktu (D6).
fn after(d: Duration, msg: Message) -> Task<Message> {
    Task::perform(tokio::time::sleep(d), move |()| msg.clone())
}

impl App {
    pub fn boot() -> (Self, Task<Message>) {
        // `--debug` w dowolnym miejscu, pierwszy argument bez `--` to log (add-app-log D5).
        let args = crate::applog::parse_args(std::env::args_os().skip(1));
        crate::applog::set_debug(args.debug);
        let (settings, source) = crate::store::load();
        let booted = Self::boot_with(settings.upgraded(Lang::system()), args.path);
        // Po wpisie o starcie, który ma być pierwszy (log-settings-file D3).
        source.log();
        for arg in args.unknown {
            crate::applog::warn("app", format!("Unknown command-line argument {arg} was ignored."));
        }
        booted
    }

    fn boot_with(settings: Settings, start_path: Option<PathBuf>) -> (Self, Task<Message>) {
        let (tx, rx) = fmpsc::unbounded();
        let _ = WAKE_TX.set(tx);
        *WAKE_RX.lock().unwrap() = Some(rx);
        crate::applog::set_waker(wake);
        let svc = Service::start(wake).expect("nie udało się uruchomić rdzenia");
        crate::i18n::set_lang(settings.lang());
        let mode = match settings.work_mode {
            WorkMode::Standard => "Standard",
            WorkMode::Contest => "Contest",
        };
        let dir = crate::store::dir().map_or_else(|| "-".to_owned(), |d| d.display().to_string());
        crate::applog::info("app", format!("OxiLog {} started; data directory: {dir}; {mode} mode", env!("CARGO_PKG_VERSION")));
        if !settings.internet {
            crate::applog::info("online", "Internet connections are disabled: only local copies of data are used");
        }
        let (menu_tx, menu_rx) = mpsc::channel();
        let mut ws = Workspace::from_settings(&settings);
        let main_rect = ws.take_main_restore().flatten();
        let size = main_rect.map_or_else(|| ws.mode().default_main_size(), |r| r.size());
        let (main_id, open) = window::open(window::Settings {
            size: to_size(size),
            position: main_rect.map_or(window::Position::Default, |r| window::Position::Specific(Point::new(r.min.x, r.min.y))),
            min_size: Some(MAIN_MIN),
            exit_on_close_request: false,
            icon: crate::icon::window_icon(),
            ..window::Settings::default()
        });
        let mut core = Core::new(svc);
        core.last_log = settings.last_log.clone();
        core.count_eqsl = settings.dxcc.count_eqsl;
        let station_name_edit = settings.station_name.clone();
        let (rig_port_edit, rig_poll_edit) = (settings.rig.port.to_string(), settings.rig.poll_ms.to_string());
        let cluster_edit = settings.cluster.servers.first().map(|s| s.id);
        let wsjtx_port_edit = settings.wsjtx.port.to_string();
        let cluster_port_edit = settings.cluster.servers.first().map(|s| s.port.to_string()).unwrap_or_default();
        let menu_bar = cfg!(not(target_os = "macos")) || std::env::var_os("OXILOG_MENU_BAR").is_some_and(|v| v == "1");
        // Punkt odniesienia wpisu o zmianie źródła DXCC: tryb z chwili startu.
        let dxcc_source_seen = crate::cty::Source::for_mode(settings.work_mode);
        let contest_dirs = contest_app::ContestDirs::find();
        let mut spots = oxilog_core::spot::SpotList::default();
        spots.set_plan(settings.band_plan());
        let qrg_logged = settings.band_plan();
        let mut app = Self {
            core,
            saved: crate::store::exists().then(|| settings.clone()),
            save_pending: false,
            settings,
            contest_catalog: contest_app::load_catalog(&contest_dirs),
            contest_dirs,
            sync: Default::default(),
            updates: Default::default(),
            contest_picker: None,
            contest_pending: None,
            active_contest: None,
            contest_mults_open: false,
            awards_view: Default::default(),
            app_log_level: crate::applog::Level::default_threshold(crate::applog::debug_enabled()),
            ws,
            settings_tab: SettingsTab::default(),
            macro_focus: None,
            station_name_edit,
            rig_port_edit,
            rig_poll_edit,
            menu_rx,
            menu_tx: Some(menu_tx),
            #[cfg(target_os = "macos")]
            menu: None,
            menu_bar,
            menu_bar_open: None,
            main_id,
            os_windows: BTreeMap::new(),
            os_geom: BTreeMap::new(),
            main_pos: main_rect.map(|r| Point::new(r.min.x, r.min.y)),
            main_size: to_size(size),
            settling: false,
            monitor: None,
            panes: None,
            scroll: [0.0; 4],
            entry_active: true,
            contest_mode: OperatingMode::Run,
            run_place: None,
            focused: None,
            dialogs_seen: [false; MainDialog::ALL.len()],
            pg_window: None,
            copies: crate::store::dir().map(|d| d.join("offline")),
            dialog_window: None,
            dialog_heights: BTreeMap::new(),
            raise_dialog: false,
            raise_on_return: false,
            cw_error: None,
            cw_until: None,
            duplicate_key: None,
            map_cache: Default::default(),
            bandmap_cache: Default::default(),
            bandmap_key: Default::default(),
            bandmap_hidden: Default::default(),
            bandmap_menu: None,
            cluster_menu: None,
            server_menu: None,
            spot_attempt: 0,
            column_menu: None,
            column_drag: None,
            rig_cmd: None,
            rig_state: None,
            rig_last: None,
            grid_size: None,
            menu_bar_h: 0.0,
            status_bar_h: 0.0,
            main_min: MAIN_MIN,
            main_need: MAIN_MIN,
            main_cap: MAIN_MIN,
            fit_pending: false,
            clusters: BTreeMap::new(),
            cluster_edit,
            spots,
            wsjtx: Default::default(),
            wsjtx_port_edit,
            qrg_edit: BTreeMap::new(),
            qrg_logged,
            spot_marks: HashMap::new(),
            spots_changed: false,
            marks_stale: false,
            marks_log_open: false,
            // Kopia lokalna od razu, także przy wyłączonym pobieraniu (wymaganie „Wyłącznik
            // pobierania z internetu”: program korzysta wtedy z lokalnych kopii).
            cty: crate::cty::load_cached(),
            big_cty: crate::cty::load_cached_big(),
            dxpeditions: crate::dxpedition::load_cached(),
            dxcc_source_seen,
            dxcc_source_changes: 0,
            rig_fail_logged: false,
            rig_model_query: String::new(),
            rig_models: None,
            rig_ports: Vec::new(),
            space_weather: crate::space_weather::load_cached(),
            space_weather_expired: Vec::new(),
            console: Default::default(),
            cluster_input: String::new(),
            cluster_error: None,
            cluster_port_edit,
            show_console: false,
            spot_selected: None,
            spot_armed: false,
            cluster_autostart_done: false,
            services: crate::services::Runtime::default(),
            callbook: crate::callbook::Runtime::default(),
            qsl: Default::default(),
            tqsl: None,
            tqsl_env: crate::lotw::TqslEnv::default(),
            tqsl_logged: Vec::new(),
        };
        app.open_at_start(start_path);
        let tqsl = if app.settings.services.lotw.login.enabled { app.refresh_tqsl() } else { Task::none() };
        let monitor = window::monitor_size(main_id).map(Message::Monitor);
        // Po otwarciu okna, bo iced podaje kartę dopiero, gdy rysowanie już działa; wcześniej
        // zapytanie przepada bez odpowiedzi (log-graphics-adapter D2). Tylko raz, przy starcie.
        let graphics = iced::system::information()
            .map(|i| Message::GraphicsInfo { backend: i.graphics_backend, adapter: i.graphics_adapter });
        (app, Task::batch([open.discard().chain(monitor).chain(graphics), tqsl]))
    }

    fn open_at_start(&mut self, arg: Option<PathBuf>) {
        if arg.is_none() && self.settings.last_backend == oxilog_core::Backend::Postgres && self.settings.postgres.is_some() {
            let _ = self.open_last_postgres(false);
            return;
        }
        let path = match (arg, self.settings.last_log.clone()) {
            (Some(path), _) => path,
            (None, Some(last)) if last.is_file() => last,
            (None, Some(last)) => {
                self.core.start.reason = Some(tr!("start-last-missing", path = last.display().to_string()));
                return;
            }
            (None, None) => {
                self.core.start.reason = Some(tr!("start-no-log-yet"));
                return;
            }
        };
        self.open_log(path);
    }

    pub fn create_log(&mut self, path: PathBuf) {
        let multi_op = self.settings.multi_op;
        self.core.send(Request::CreateLog { path, multi_op }, Kind::Open);
    }

    pub fn open_log(&mut self, path: PathBuf) {
        let multi_op = self.settings.multi_op;
        self.core.send(Request::OpenLog { path, multi_op }, Kind::Open);
    }

    /// Motyw każdego okna programu; `None` to motyw systemu.
    pub fn theme(&self, _id: window::Id) -> Option<iced::Theme> {
        self.settings.theme.theme()
    }

    pub fn title(&self, id: window::Id) -> String {
        if id == self.main_id {
            return match self.ws.mode() {
                WindowMode::Multi if self.core.log.is_some() => format!("{} – OxiLog", tr!("window-new-qso")),
                _ => "OxiLog".to_owned(),
            };
        }
        if self.dialog_window.as_ref().is_some_and(|w| w.id == id) {
            return self.top_main_dialog().map_or_else(|| "OxiLog".to_owned(), |kind| self.dialog_title(kind));
        }
        match self.os_kind(id) {
            // Okno O programie ma w pasku tytułu samą nazwę programu.
            Some(WindowKind::About) => "OxiLog".to_owned(),
            Some(k) => format!("{} – OxiLog", tr!(k.title_key())),
            None => "OxiLog".to_owned(),
        }
    }

    /// Okno, w którym jest formularz New QSO: osobne okno New QSO albo główne okno z ramką.
    fn entry_window(&self, id: window::Id) -> bool {
        match self.os_kind(id) {
            Some(kind) => kind == WindowKind::NewQso,
            None => id == self.main_id,
        }
    }

    /// Czy okno systemowe zawiera Band Mapę: jej własne albo główne z ramkami.
    fn band_map_window_id(&self, id: window::Id) -> bool {
        self.os_windows.get(&WindowKind::BandMap).copied().unwrap_or(self.main_id) == id
    }

    /// Czy Band Mapa pokazuje skalę, a więc może mieć otwarte menu podręczne.
    fn band_map_has_scale(&self) -> bool {
        self.core.log.is_some()
            && self.ws.is_open(WindowKind::BandMap)
            && crate::bandmap::my_freq(self).is_some_and(|f| crate::bandmap::band_of(self, f).is_some())
    }

    /// Okno systemowe danego rodzaju (tryb wielookienkowy).
    pub(crate) fn os_window(&self, kind: WindowKind) -> Option<window::Id> {
        self.os_windows.get(&kind).copied()
    }

    /// Rodzaj okna systemowego o danym identyfikatorze (tryb wielookienkowy).
    pub fn os_kind(&self, id: window::Id) -> Option<WindowKind> {
        self.os_windows.iter().find(|(_, w)| **w == id).map(|(k, _)| *k)
    }

    /// Zbiory pobierane w tle, każdy z własną pętlą i kopią; żadne przy wyłączonym pobieraniu
    /// (wtedy tylko kopie lokalne wczytane przy starcie).
    pub(crate) fn online_feeds(&self) -> &'static [&'static str] {
        if self.settings.internet { &["space-weather", "cty", "big-cty", "adxo"] } else { &[] }
    }

    /// Przerysowanie co minutę tylko przy otwartym oknie zależnym od czasu: na Mapie przesuwa
    /// się terminator (D6), a lista DX-pedition zmienia się z dniem UTC.
    pub(crate) fn needs_redraw_tick(&self) -> bool {
        self.core.log.is_some() && [WindowKind::Map, WindowKind::Dxpeditions].into_iter().any(|k| self.ws.is_open(k))
    }

    /// Zegar „Czas teraz” w układzie Standard idzie co sekundę, tylko gdy go widać.
    pub(crate) fn needs_clock_tick(&self) -> bool {
        self.active_contest.is_none()
            && (self.ws.mode() == WindowMode::Multi || self.ws.is_open(WindowKind::NewQso))
            && self.core.log.as_ref().is_some_and(|log| log.entry.manual_time.is_none())
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            Subscription::run(wake_stream),
            event::listen_raw(|e, status, id| {
                let keep = matches!(
                    e,
                    Event::Keyboard(keyboard::Event::KeyPressed { .. })
                        | Event::Window(
                            window::Event::Moved(_)
                                | window::Event::Resized(_)
                                | window::Event::CloseRequested
                                | window::Event::Opened { .. }
                                | window::Event::Focused
                                | window::Event::Unfocused
                        )
                );
                keep.then(|| Message::Event(id, e, status == event::Status::Captured))
            }),
        ];
        if self.active_contest.is_some() {
            // Wyjście z pola myszą (highlight-contest-entry-errors D3); liczy się także
            // kliknięcie przechwycone przez widżet.
            subs.push(event::listen_raw(|e, _, id| {
                let pressed = matches!(
                    e,
                    Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)) | Event::Touch(iced::touch::Event::FingerPressed { .. })
                );
                pressed.then_some(Message::ContestPress(id))
            }));
        }
        if self.needs_redraw_tick() {
            subs.push(iced::time::every(Duration::from_secs(60)).map(|_| Message::RedrawTick));
        }
        if self.needs_clock_tick() {
            subs.push(iced::time::every(Duration::from_secs(1)).map(|_| Message::RedrawTick));
        }
        if self.space_weather.is_some() && self.space_weather_expired.len() < crate::space_weather::Field::ALL.len() {
            subs.push(iced::time::every(Duration::from_secs(60)).map(|_| Message::SpaceWeatherCheck));
        }
        if self.rig_active() {
            // Nowe ustawienia radia to nowe zadanie (D2); wyłączenie kończy zadanie.
            subs.push(Subscription::run_with(self.settings.rig.clone(), crate::rig::events).map(Message::Rig));
        }
        for (id, conn) in &self.clusters {
            // Nowy cel to nowe zadanie; usunięcie subskrypcji kończy połączenie (D1).
            subs.push(Subscription::run_with((*id, conn.target.clone()), crate::cluster::events).map(|(id, e)| Message::Cluster(id, e)));
        }
        if self.settings.wsjtx.enabled {
            // Nowy port to nowe gniazdo; wyłączenie zamyka gniazdo (add-wsjt-x-udp D1).
            subs.push(Subscription::run_with(self.settings.wsjtx.port, crate::wsjtx::events).map(Message::Wsjtx));
        }
        self.sync_subscriptions(&mut subs);
        // Wyłączenie pobierania usuwa subskrypcje, co kończy pętle zbiorów (D3).
        for id in self.online_feeds() {
            subs.push(match *id {
                "space-weather" => Subscription::run(|| crate::online::stream(&crate::space_weather::DATASET)).map(Message::SpaceWeather),
                "cty" => Subscription::run(|| crate::online::stream(&crate::cty::DATASET)).map(Message::Cty),
                "big-cty" => Subscription::run(crate::cty::big_stream).map(Message::BigCty),
                "adxo" => Subscription::run(crate::dxpedition::stream).map(Message::Dxpeditions),
                _ => continue,
            });
        }
        if !self.spots.is_empty() {
            subs.push(iced::time::every(Duration::from_secs(30)).map(|_| Message::ClusterTick));
        }
        if self.core.log.as_ref().is_some_and(|l| {
            l.adif_import.as_ref().is_some_and(|i| matches!(i.stage, crate::adif_app::ImportStage::Running { .. }))
                || l.adif_export.as_ref().is_some_and(|e| e.running.is_some())
        }) {
            subs.push(iced::time::every(Duration::from_millis(150)).map(|_| Message::AdifTick));
        }
        Subscription::batch(subs)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let mut tasks = vec![self.handle(message)];
        tasks.push(self.after_update());
        Task::batch(tasks)
    }

    fn handle(&mut self, message: Message) -> Task<Message> {
        if self.change_blocked(&message) {
            return Task::none();
        }
        match message {
            Message::Wake => {
                // Jedno polecenie naraz; następne po kolejnym wybudzeniu.
                if let Ok(cmd) = self.menu_rx.try_recv() {
                    #[cfg(target_os = "macos")]
                    if let Some(menu) = &mut self.menu {
                        menu.invalidate();
                    }
                    let t = self.run(cmd);
                    return t.chain(Task::done(Message::Wake));
                }
            }
            Message::RedrawTick => {}
            Message::SpaceWeather(c) => {
                self.space_weather = Some(c.data);
                self.check_space_weather(crate::online::now());
            }
            Message::SpaceWeatherCheck => self.check_space_weather(crate::online::now()),
            Message::Cty(c) => {
                if let Some(l) = crate::cty::list(&c) {
                    self.cty = Some(l);
                    // Oznaczenia spotów zależą od listy tylko wtedy, gdy jest aktywna.
                    self.marks_stale |= self.dxcc_source() == crate::cty::Source::Cty;
                }
            }
            Message::BigCty(c) => {
                if let Some(l) = crate::cty::big_list(&c) {
                    self.big_cty = Some(l);
                    self.marks_stale |= self.dxcc_source() == crate::cty::Source::BigCty;
                }
            }
            Message::Dxpeditions(c) => self.dxpeditions = Some(c.data),
            Message::SaveNow => {
                self.save_pending = false;
                self.save_if_changed();
            }
            Message::OpenUrl(url) => {
                if !crate::ui::is_web_url(&url) {
                    crate::applog::warn("app", format!("Link {url} not opened: only http and https links are supported"));
                } else if let Err(e) = crate::ui::browser_command(url.as_ref()).spawn() {
                    self.core.error(tr!("about-open-failed", url = url.as_ref(), error = e.to_string()));
                }
            }
            Message::GraphicsInfo { backend, adapter } => {
                crate::applog::info("app", format!("Graphics: {backend}, adapter: {adapter}"));
            }
            Message::Settled => {
                self.settling = false;
                // Ruchy okna w czasie ustalania nie były zapisywane: odczyt tego, gdzie okno jest naprawdę.
                let id = self.main_id;
                return window::position(id).then(move |p| window::size(id).map(move |s| Message::MainGeometry(p, s)));
            }
            Message::MainGeometry(p, s) => {
                self.main_pos = p.or(self.main_pos);
                self.main_size = s;
                self.main_cap = s;
                self.track_main();
            }
            Message::Event(id, e, captured) => return self.on_event(id, e, captured),
            Message::Monitor(m) => self.monitor = m,
            Message::RaiseDialog => self.raise_dialog = true,
            Message::DialogMeasured(kind, size) => return self.dialog_measured(kind, size),
            Message::Cabrillo(action) => return self.cabrillo_action(action),
            Message::Sync(action) => return self.sync_action(action),
            Message::Postgres(action) => return self.pg_action(action),
            Message::Reconnect => {
                if let Some(log) = self.core.log.as_mut().filter(|l| l.offline || !l.buffer.is_empty()) {
                    log.reconnecting = log.offline;
                    self.core.send(Request::Reconnect, Kind::Load);
                }
            }
            Message::Cmd(cmd) => {
                self.menu_bar_open = None;
                return self.run(cmd);
            }
            Message::MenuBar(i) => self.menu_bar_open = i,
            Message::StartBackend(b) => self.core.start.backend = Some(b),
            Message::StartCreate => {
                if self.core.start.backend == Some(oxilog_core::Backend::Postgres) {
                    return self.pg_action(pg_app::Action::Open(true));
                }
                if self.core.start.backend.is_some() {
                    let dialog = log_dialog().set_file_name("log.oxilog").save_file();
                    return Task::perform(async move { dialog.await.map(|h| h.path().to_owned()) }, Message::CreateLogAt);
                }
            }
            Message::StartOpen => return pick_log_file(),
            Message::CreateLogAt(path) => {
                if let Some(path) = path {
                    self.create_log(path);
                }
            }
            Message::OpenLogAt(path) => {
                if let Some(path) = path {
                    self.open_log(path);
                }
            }
            Message::StartOpenPostgres => return self.open_last_postgres(true),
            Message::StartOpenLast => {
                if let Some(last) = self.settings.last_log.clone() {
                    self.open_log(last);
                }
            }
            Message::Entry(f, v) => {
                self.entry_active = true;
                self.spot_armed = false;
                let field = match f {
                    EntryField::Call => Some(ContestField::Call),
                    EntryField::RstSent => Some(ContestField::RstSent),
                    EntryField::RstRcvd => Some(ContestField::RstRcvd),
                    EntryField::Freq => Some(ContestField::Freq),
                    _ => None,
                };
                if let Some(field) = field {
                    self.contest_field_edited(field);
                }
                if let Some(log) = &mut self.core.log {
                    let e = &mut log.entry;
                    match f {
                        EntryField::Freq => {
                            e.set_freq(v);
                            return Task::none();
                        }
                        EntryField::FreqRx => {
                            e.set_freq_rx(v);
                            return Task::none();
                        }
                        EntryField::Ref(k) => {
                            e.refs.set(k, v);
                            return Task::none();
                        }
                        EntryField::QsoTime(f) => {
                            if let Some(manual) = &mut e.manual_time {
                                match f {
                                    crate::state::TimeField::Date => manual.date = v,
                                    crate::state::TimeField::Time => manual.time = v,
                                }
                                manual.bad = None;
                            }
                            return Task::none();
                        }
                        _ => {}
                    }
                    let slot = match f {
                        EntryField::Call => &mut e.call,
                        EntryField::Freq => &mut e.freq_khz,
                        EntryField::Band => &mut e.band,
                        EntryField::Mode => &mut e.mode,
                        EntryField::RstSent => &mut e.rst_sent,
                        EntryField::RstRcvd => &mut e.rst_rcvd,
                        EntryField::Grid => &mut e.grid,
                        EntryField::Name => &mut e.name,
                        EntryField::Qth => &mut e.qth,
                        EntryField::Comment => &mut e.comment,
                        EntryField::TxPwr => &mut e.tx_pwr,
                        EntryField::PropMode => &mut e.prop_mode,
                        EntryField::SatName => &mut e.sat_name,
                        EntryField::FreqRx => &mut e.freq_rx_khz,
                        EntryField::BandRx => &mut e.band_rx,
                        EntryField::VuccGrids => &mut e.vucc_grids,
                        EntryField::Ref(_) | EntryField::QsoTime(_) => unreachable!("obsłużone wyżej"),
                    };
                    if self.settings.work_mode == WorkMode::Contest
                        && matches!(f, EntryField::Call | EntryField::RstRcvd)
                        && inserted_space(slot, &v)
                    {
                        // Spacja w znaku: do grupy odebranej (albo RST, gdy zawody nie mają innych
                        // składników); w RST odebranym: do grupy odebranej.
                        self.leave_contest_field();
                        return if f == EntryField::Call {
                            operation::focus(self.received_focus())
                        } else {
                            let has_group = !crate::contest_entry::components(self.contest_fields(false)).is_empty();
                            operation::focus(if has_group { RECEIVED_GROUP_ID } else { CALL_ID })
                        };
                    }
                    // Znak: najwyżej 15 znaków; zmiana znaku to nowa generacja formularza.
                    if f == EntryField::Call {
                        *slot = v.chars().take(15).collect();
                        e.next_generation();
                    } else {
                        *slot = v;
                        // Pole znaku opuszczone myszą: pierwszy wpis w innym polu działa jak
                        // wyjście z pola znaku (iced nie zgłasza utraty fokusu).
                        if !e.looked_up && !e.call.trim().is_empty() {
                            return self.call_blur();
                        }
                    }
                }
            }
            Message::EntryOverride(col, v) => {
                self.entry_active = true;
                if let Some(log) = &mut self.core.log {
                    // Przy aktywnym profilu dane stacji są tylko do odczytu.
                    if log.session.active_profile().is_none() {
                        log.entry.overrides.insert(col, v);
                    }
                }
            }
            Message::EntrySubmit => {
                if !self.operator_dialog_open() {
                    self.submit_qso();
                }
            }
            Message::ContestChoose(id) => self.choose_contest(id),
            Message::ContestProfile(profile) => {
                if let Some(picker) = &mut self.contest_picker && !picker.busy && !picker.new_only { picker.profile = profile; }
            }
            Message::ContestProfileName(name) => {
                if let Some(picker) = &mut self.contest_picker && !picker.busy { picker.new_name = name; }
            }
            Message::ContestStationCall(call) => {
                if let Some(picker) = &mut self.contest_picker && !picker.busy { picker.station_call = call; }
            }
            Message::ContestAccept => self.accept_contest(),
            Message::ContestCancel => self.cancel_contest(),
            Message::ContestGroup { sent, value } => {
                // Spacja w grupie to odstęp między składnikami (bez zmiany fokusu).
                self.entry_active = true;
                self.contest_field_edited(if sent { ContestField::GroupSent } else { ContestField::GroupRcvd });
                if let Some(log) = self.core.log.as_mut() {
                    *(if sent { &mut log.contest_sent_text } else { &mut log.contest_rcvd }) = Some(value);
                }
            }
            Message::ContestMode(mode) => self.choose_contest_mode(mode),
            Message::ContestPress(id) => {
                if self.entry_window(id) && self.core.log.as_ref().is_some_and(|log| log.entry.editing.is_some()) {
                    return crate::contest_entry::focused_id().map(Message::ContestFocus);
                }
            }
            Message::ContestFocus(focused) => self.contest_focus(focused.as_ref()),
            Message::SetRunMode(mode) => {
                // Przyciski są w New QSO, więc zaraz po kliknięciu działają też jego skróty.
                self.entry_active = true;
                self.set_contest_mode(mode);
            }
            Message::ContestEnter => {
                if !self.operator_dialog_open() {
                    return self.contest_enter();
                }
            }
            Message::EditCwTemplate(mode, index, label, value) => {
                if let Some(message) = self.settings.messages.bank_mut(mode).get_mut(index) {
                    if label { message.label = value; } else { message.text = value; }
                }
            }
            Message::ToggleRun => {
                if self.active_contest.is_some() {
                    self.set_contest_mode(match self.contest_mode {
                        OperatingMode::Run => OperatingMode::SearchAndPounce,
                        OperatingMode::SearchAndPounce => OperatingMode::Run,
                    });
                    return self.focus_call();
                }
            }
            Message::SendCwMacro(key) => {
                if self.active_contest.is_some() && (1..=8).contains(&key) {
                    self.entry_active = true;
                    self.send_cw(&[key]);
                }
            }
            Message::OpenCwMacro(mode, index) => {
                let tab = self.handle(Message::SettingsTab(SettingsTab::Messages));
                self.ws.open(WindowKind::Settings);
                self.macro_focus = Some((mode, index));
                // `gain_focus` pomija okno zminimalizowane.
                let restore = self.os_windows.get(&WindowKind::Settings).map_or_else(Task::none, |id| window::minimize(*id, false));
                return Task::batch([tab, restore.chain(self.raise(WindowKind::Settings))]);
            }
            Message::PickProfile(id) => {
                if self.active_contest.is_none() && self.core.log.as_ref().is_some_and(|l| l.session.active_profile() != Some(id)) {
                    self.core.send(Request::SetActiveProfile { id }, Kind::Session);
                }
            }
            Message::ShowProfiles => return self.show_profiles_tab(),
            Message::EntryTimeNow(now) => {
                self.entry_active = true;
                self.spot_armed = false;
                if let Some(log) = &mut self.core.log {
                    log.entry.manual_time = (!now).then(|| crate::state::ManualTime::from_utc(&oxilog_core::time::now_utc()));
                }
            }
            Message::TogglePropagation => {
                if let Some(log) = &mut self.core.log {
                    log.entry.show_propagation = !log.entry.show_propagation;
                }
            }
            Message::ToggleStation => {
                if let Some(log) = &mut self.core.log {
                    log.entry.show_station = !log.entry.show_station;
                }
            }
            Message::Search(t, s) => self.filter(t, |f| f.search = s),
            Message::FilterBand(t, v) => self.filter(t, |f| f.band = v),
            Message::FilterMode(t, v) => self.filter(t, |f| f.mode = v),
            // W trybie Contest filtr profilu okna Log jest zablokowany na profilu zawodów (lock-log-profile-filter-in-contest).
            Message::FilterProfile(t, v) => {
                if t != QsoTable::Log || self.core.log.as_ref().is_some_and(|log| log.contest_profile.is_none()) {
                    self.filter(t, |f| f.profile = v);
                }
            }
            Message::FilterOperator(t, v) => self.filter(t, |f| f.operator = v),
            Message::DateFrom(t, s) => self.filter(t, |f| f.date_from = s),
            Message::DateTo(t, s) => self.filter(t, |f| f.date_to = s),
            Message::ClearFilters(t) => {
                let locked = self.core.log.as_ref().and_then(|log| log.contest_profile).filter(|_| t == QsoTable::Log);
                self.filter(t, |f| {
                    f.clear();
                    if let Some(profile) = locked {
                        f.profile = Some(Some(profile));
                    }
                });
            }
            Message::SortBy(t, col) => {
                if let Some(log) = &mut self.core.log
                    && let Some((_, sort)) = log.list_mut(t)
                {
                    sort.click(col);
                    log.rows_changed();
                }
            }
            Message::AwardContacts(subject, band) => {
                // Wybór w Dyplomach zastępuje wszystkie filtry (add-award-contacts-window D5).
                let station_call = self.core.log.as_ref().and_then(|log| log.my_call().cloned());
                self.filter(QsoTable::Award, |f| {
                    *f = crate::listview::Filter { subject: Some(subject), band, station_call, ..Default::default() };
                });
                return self.run(Command::ShowWindow(WindowKind::AwardContacts));
            }
            Message::ClearSubject => self.filter(QsoTable::Award, |f| f.subject = None),
            Message::FilterStationCall(call) => self.filter(QsoTable::Award, |f| f.station_call = call),
            Message::AwardsMyCall(call) => {
                if let Some(log) = &mut self.core.log {
                    log.set_my_call(call);
                }
            }
            Message::ColumnMenu(menu) => self.column_menu = menu,
            Message::ColumnShow(table, column, on) => {
                self.settings.show_column(table, column, on);
                self.reset_hidden_sort();
            }
            Message::ColumnsReset(table) => {
                self.settings.reset_columns(table);
                self.reset_hidden_sort();
            }
            Message::ColumnDrag(drag) => self.column_drag = Some(drag),
            Message::ColumnDragEnd => {
                if let Some(drag) = self.column_drag.take() {
                    self.settings.set_column_width(drag.table, drag.column, Some(drag.width));
                }
            }
            Message::ColumnAutoWidth(table, column) => self.settings.set_column_width(table, column, None),
            Message::RowClick(id) => {
                self.spot_armed = false;
                if let Some(log) = &mut self.core.log {
                    log.selected = Some(id);
                }
            }
            Message::RowOpen(id) => return self.open_edit(id),
            Message::Scrolled(t, offset) => {
                self.scroll[t as usize] = offset;
            }
            Message::SettingsTab(t) => {
                if self.settings_tab == SettingsTab::Radio && t != SettingsTab::Radio {
                    self.commit_rig_poll();
                }
                if t != SettingsTab::Bands {
                    self.leave_qrg();
                }
                if t != SettingsTab::Profiles {
                    self.leave_profiles();
                }
                if t == SettingsTab::Radio && self.settings_tab != t {
                    self.rig_ports = crate::hamlib::serial_ports();
                    if self.rig_models.is_none() {
                        self.rig_models = crate::hamlib::models().ok().map(RigModels::new);
                    }
                }
                if t == SettingsTab::Cluster {
                    self.show_cluster_server();
                }
                let refresh = t == SettingsTab::Services && self.settings_tab != t;
                self.settings_tab = t;
                if refresh {
                    return self.refresh_tqsl();
                }
            }
            Message::QrgField(band, i, value) => {
                let mut row = self.qrg_texts(band);
                row[i] = value;
                if let Ok(limits) = parse_limits(band, &row) {
                    self.settings.set_band_limits(band, limits);
                }
                self.qrg_edit.insert(band, row);
                self.apply_band_plan();
            }
            Message::QrgReset => {
                self.qrg_edit.clear();
                if !self.settings.band_limits.is_empty() {
                    self.settings.band_limits.clear();
                    self.apply_band_plan();
                    crate::applog::info("settings", "Band limits restored to defaults");
                }
                self.qrg_logged = self.settings.band_plan();
            }
            Message::Lang(l) => self.set_language(l),
            Message::Mode(m) => self.set_mode(m),
            Message::RigControl(c) => self.set_rig_control(c),
            Message::RigHost(h) => self.settings.rig.host = h.trim().to_owned(),
            Message::RigPort(p) => {
                if let Some(port) = p.trim().parse::<u16>().ok().filter(|p| *p > 0) {
                    self.settings.rig.port = port;
                }
                self.rig_port_edit = p;
            }
            // Wartość z zakresu działa od razu; spoza zakresu dopiero przy zatwierdzeniu, przycięta
            // do najmniejszej albo największej (bez ponownego łączenia przy każdym znaku).
            Message::RigPoll(p) => {
                let range = crate::rig::RigSettings::POLL_MIN..=crate::rig::RigSettings::POLL_MAX;
                if let Some(ms) = p.trim().parse::<u64>().ok().filter(|ms| range.contains(ms)) {
                    self.settings.rig.poll_ms = ms;
                }
                self.rig_poll_edit = p;
            }
            Message::RigPollCommit => self.commit_rig_poll(),
            // Esc w tym polu tylko zamyka listę, więc New QSO przestaje być aktywne.
            Message::RigModelOpen => self.entry_active = false,
            Message::RigModelQuery(q) => self.rig_model_query = q,
            Message::RigModelClose => self.clear_rig_search(),
            Message::RigModel(n) => {
                self.rig_model_query.clear();
                self.settings.rig.model = Some(n);
                self.rig_fail_logged = false;
            }
            Message::RigDevice(d) => {
                self.settings.rig.device = d.trim().to_owned();
                self.rig_fail_logged = false;
            }
            Message::RigSpeed(v) => self.settings.rig.speed = v,
            Message::RigNoCache(on) => self.settings.rig.rigctld_no_cache = on,
            Message::RigPorts => self.rig_ports = crate::hamlib::serial_ports(),
            Message::ServiceUploaded(id, result) => self.service_uploaded(id, result),
            Message::OrdersDownloaded(log, result) => self.orders_downloaded(log, result),
            Message::ServiceDownloaded(id, result) => match result {
                Ok(data) => {
                    let source = self.account(id).confirmations.map(|c| c.source());
                    match (source, self.core.log.is_some()) {
                        (Some(source), true) => {
                            let at = oxilog_core::time::today_adif();
                            let cty = self.dxcc_list().cloned();
                            self.core.send(Request::ApplyDownload { key: id.key().to_owned(), source, data, at, cty }, Kind::Service(id));
                        }
                        _ => self.service_done(id, Err(crate::services::ServiceError::Protocol(tr!("service-log-closed")))),
                    }
                }
                Err(e) => self.service_done(id, Err(e)),
            },
            Message::ServiceLogin(id, edit) => {
                let enable = matches!(edit, crate::state::LoginEdit::Enabled(true));
                self.edit_service_login(id, edit);
                if id == crate::services::ServiceId::Lotw && enable {
                    return self.refresh_tqsl();
                }
            }
            Message::LotwEdit(edit) => return self.edit_lotw(edit),
            Message::TqslProbed(probe) => self.tqsl_probed(probe),
            Message::ClubLogEdit(edit) => self.edit_clublog(edit),
            Message::EqslNickname(v) => self.settings.services.eqsl.qth_nickname = v,
            Message::CallBlur => return self.call_blur(),
            Message::CallbookResult { call, generation, resolution } => self.callbook_result(call, generation, resolution),
            Message::Internet(on) => {
                if self.settings.internet != on {
                    self.settings.internet = on;
                    crate::applog::info(
                        "online",
                        if on {
                            "Internet connections enabled"
                        } else {
                            "Internet connections disabled: no data downloads and no connections to online services"
                        },
                    );
                }
            }
            Message::ShowMode(mode, on) => self.settings.show_mode(mode, on),
            Message::MultiOp(on) => {
                self.settings.multi_op = on;
                if self.core.log.is_some() {
                    self.core.send(Request::SetMultiOp(on), Kind::Session);
                }
            }
            Message::StationName(s) => {
                self.entry_active = false;
                if let Ok(name) = validate_station_name(&s) {
                    self.settings.station_name = name;
                }
                self.station_name_edit = s;
            }
            Message::NewProfile => {
                if !self.ask_discard(Discard::New)
                    && let Some(log) = &mut self.core.log
                {
                    log.editor = Some(ProfileEditor::new_profile());
                }
            }
            Message::ShowProfile(id) => {
                let shown = self.core.log.as_ref().and_then(|l| l.editor.as_ref()).and_then(|e| e.id);
                if shown != Some(id)
                    && !self.ask_discard(Discard::Show(id))
                    && let Some(log) = &mut self.core.log
                {
                    log.show_profile(id);
                }
            }
            Message::DiscardYes => {
                if let Some(log) = &mut self.core.log
                    && let Some(next) = log.discard.take()
                {
                    // Razem ze zmianami przepada pytanie o ich zapis.
                    (log.editor, log.confirm, log.delete) = (None, None, None);
                    match next {
                        Discard::Show(id) => log.show_profile(id),
                        Discard::New => log.editor = Some(ProfileEditor::new_profile()),
                        Discard::CloseSettings => return self.handle(Message::Close(WindowKind::Settings)),
                    }
                }
            }
            Message::DiscardNo => {
                if let Some(log) = &mut self.core.log {
                    log.discard = None;
                }
            }
            Message::Activate(id) => self.core.send(Request::SetActiveProfile { id }, Kind::Session),
            Message::EdName(s) => self.editor(|e| e.name = s),
            Message::EdField(col, s) => self.editor(|e| {
                e.fields.insert(col, s);
            }),
            Message::EdSave => self.editor_save(),
            Message::EdLock => {
                // Karta pokaże blokadę po odświeżeniu listy profili.
                let shown = self.core.log.as_ref().and_then(|l| l.editor.as_ref());
                if let Some((id, locked)) = shown.and_then(|ed| ed.id.map(|id| (id, !ed.locked))) {
                    self.core.send(Request::SetProfileLocked { id, locked }, Kind::Load);
                }
            }
            Message::EdRestore => {
                let id = self.core.log.as_ref().and_then(|l| l.editor.as_ref()).and_then(|e| e.id);
                if let Some(id) = id {
                    let req = Request::RestoreProfileData { id, confirm: Confirm::No };
                    self.core.send(req.clone(), Kind::Confirmable(Box::new(req)));
                }
            }
            Message::EdDelete => {
                let d = self
                    .core
                    .log
                    .as_ref()
                    .and_then(|l| l.editor.as_ref())
                    .and_then(|e| e.id.map(|id| DeleteDialog { id, name: e.name.clone(), qso_count: None }));
                if let Some(d) = d {
                    let id = d.id;
                    if let Some(log) = &mut self.core.log {
                        log.delete = Some(d);
                    }
                    self.core.send(Request::ProfileQsoCount { id }, Kind::DeleteCount(id));
                }
            }
            Message::DelWith | Message::DelKeep => {
                let mode = if matches!(message, Message::DelWith) { DeleteMode::WithQsos } else { DeleteMode::KeepQsos };
                if let Some(id) = self.core.log.as_ref().and_then(|l| l.delete.as_ref()).map(|d| d.id) {
                    let req = Request::DeleteProfile { id, mode, confirm: Confirm::No };
                    self.core.send(req.clone(), Kind::Confirmable(Box::new(req)));
                }
            }
            Message::DelCancel => {
                if let Some(log) = &mut self.core.log {
                    log.delete = None;
                }
            }
            Message::ConfirmYes => {
                if let Some(c) = self.core.log.as_mut().and_then(|l| l.confirm.take()) {
                    let req = c.request;
                    self.core.send(req.clone(), Kind::Confirmable(Box::new(req)));
                }
            }
            Message::ConfirmNo => {
                // Rezygnacja: profil i QSO pozostają bez zmian.
                if let Some(log) = &mut self.core.log {
                    log.confirm = None;
                }
            }
            Message::Edit(f, v) => {
                self.entry_active = false;
                if let Some(e) = self.core.log.as_mut().and_then(|l| l.edit.as_mut()) {
                    let slot = match f {
                        EditField::Call => &mut e.call,
                        EditField::Time => &mut e.qso_time,
                        EditField::Freq => &mut e.freq_khz,
                        EditField::Band => &mut e.band,
                        EditField::Mode => &mut e.mode,
                        EditField::RstSent => &mut e.rst_sent,
                        EditField::RstRcvd => &mut e.rst_rcvd,
                        EditField::Stx => &mut e.stx,
                        EditField::Srx => &mut e.srx,
                        EditField::SentText => &mut e.stx_string,
                        EditField::ReceivedText => &mut e.srx_string,
                        EditField::State => &mut e.state,
                        EditField::Cnty => &mut e.cnty,
                        EditField::Grid => &mut e.grid,
                        EditField::Name => &mut e.name,
                        EditField::Qth => &mut e.qth,
                        EditField::Comment => &mut e.comment,
                        EditField::TxPwr => &mut e.tx_pwr,
                        EditField::PropMode => &mut e.prop_mode,
                        EditField::SatName => &mut e.sat_name,
                        EditField::FreqRx => &mut e.freq_rx_khz,
                        EditField::BandRx => &mut e.band_rx,
                        EditField::VuccGrids => &mut e.vucc_grids,
                        EditField::Dxcc => &mut e.dxcc.dxcc,
                        EditField::Cont => &mut e.dxcc.cont,
                        EditField::Cqz => &mut e.dxcc.cqz,
                        EditField::Ituz => &mut e.dxcc.ituz,
                        EditField::QslDate(k) => &mut e.qsl[k as usize].date,
                        EditField::SentDate(s) => &mut e.upload[s as usize].date,
                        EditField::CardDate => &mut e.card.date,
                        EditField::CardManager => &mut e.card.manager,
                        EditField::Ref(k) => {
                            e.refs.set(k, v);
                            return Task::none();
                        }
                    };
                    *slot = v;
                }
            }
            Message::EditQsl(k, state) => {
                if let Some(e) = self.core.log.as_mut().and_then(|l| l.edit.as_mut()) {
                    e.qsl[k as usize].rcvd = state;
                }
            }
            Message::EditSent(service, view) => {
                if let Some(e) = self.core.log.as_mut().and_then(|l| l.edit.as_mut()) {
                    e.upload[service as usize].view = view;
                }
            }
            Message::EditCardState(state) => {
                if let Some(e) = self.core.log.as_mut().and_then(|l| l.edit.as_mut()) {
                    e.card.state = state;
                }
            }
            Message::EditCardVia(via) => {
                if let Some(e) = self.core.log.as_mut().and_then(|l| l.edit.as_mut()) {
                    e.card.via = via;
                }
            }
            Message::EditOverride(col, v) => {
                self.entry_active = false;
                if let Some(e) = self.core.log.as_mut().and_then(|l| l.edit.as_mut())
                    && !e.has_profile()
                {
                    e.overrides.insert(col, v);
                }
            }
            Message::EditQsoProfile(id) => {
                if let Some(e) = self.core.log.as_mut().and_then(|l| l.edit.as_mut()) {
                    e.profile = Some(id);
                }
            }
            Message::EditSave => self.edit_save(),
            Message::EditDelete => {
                if let Some(edit) = self.core.log.as_mut().and_then(|log| log.edit.as_mut())
                    && edit.qso.is_some() && !edit.deleting
                {
                    edit.confirming_delete = true;
                }
            }
            Message::EditDeleteConfirm(confirmed) => {
                if let Some(edit) = self.core.log.as_mut().and_then(|log| log.edit.as_mut())
                    && edit.confirming_delete && !edit.deleting
                {
                    edit.confirming_delete = false;
                    if confirmed {
                        edit.deleting = true;
                        let id = edit.id;
                        self.core.send(Request::DeleteQso { id }, Kind::QsoDeleted(id));
                    }
                }
            }
            Message::EditCancel => return self.handle(Message::Close(WindowKind::EditQso)),
            Message::OpChoose(call) => {
                if self.operator_dialog_open()
                    && !self.core.operator_choice_pending()
                    && !self.core.log_change_pending()
                {
                    self.core.send(Request::ChooseOperator(call), Kind::OperatorChosen);
                    self.core.send(Request::KnownOperators, Kind::Load);
                }
            }
            Message::OpNew(s) => {
                self.entry_active = false;
                if let Some(log) = &mut self.core.log {
                    log.new_operator = s;
                    log.highlighted_operator = None;
                }
            }
            Message::OpConfirm => {
                if let Some(choice) = self.core.log.as_ref().and_then(|log| log.highlighted_operator.clone()) {
                    return self.handle(Message::OpChoose(choice));
                }
                return self.handle(Message::OpSubmit);
            }
            Message::OpSubmit => {
                let call = self
                    .core
                    .log
                    .as_ref()
                    .filter(|l| !l.new_operator.trim().is_empty())
                    .map(|l| l.new_operator.clone());
                if let Some(call) = call {
                    return self.handle(Message::OpChoose(Some(call)));
                }
            }
            Message::QslFile(source, path) => {
                let Some(path) = path else { return Task::none() };
                match std::fs::read(&path) {
                    Ok(data) => {
                        self.core.info(tr!("msg-qsl-import-running"));
                        let cty = self.dxcc_list().cloned();
                        self.core.send(Request::ImportConfirmations { source, data, cty }, Kind::Load);
                    }
                    Err(e) => self.core.error(tr!("error-read-file", path = path.display().to_string(), detail = e.to_string())),
                }
            }
            Message::CardRequestFile(path) => {
                let Some(path) = path else { return Task::none() };
                match std::fs::read(&path) {
                    Ok(data) => self.core.send(Request::ImportCardRequests { data }, Kind::Load),
                    Err(e) => self.core.error(tr!("error-read-file", path = path.display().to_string(), detail = e.to_string())),
                }
            }
            Message::AdifImportFile(path) => {
                let Some(path) = path else { return Task::none() };
                let Some(log) = &mut self.core.log else { return Task::none() };
                log.adif_import = Some(crate::adif_app::AdifImport::new(&path));
                self.raise_dialog = true;
                return Task::perform(
                    async move { tokio::task::spawn_blocking(move || crate::adif_app::read(path)).await.unwrap_or_else(|e| Err(e.to_string())) },
                    Message::AdifParsed,
                );
            }
            Message::AdifParsed(result) => {
                use crate::adif_app::ImportStage;
                if let Some(import) = self.core.log.as_mut().and_then(|l| l.adif_import.as_mut())
                    && matches!(import.stage, ImportStage::Reading)
                {
                    import.stage = match result {
                        Ok(adif) => ImportStage::Ready(adif),
                        Err(error) => ImportStage::Failed { error, problems: Default::default() },
                    };
                }
            }
            Message::AdifProfile(id) => {
                if let Some(import) = self.core.log.as_mut().and_then(|l| l.adif_import.as_mut()) {
                    import.profile = id;
                }
            }
            Message::AdifImportStart => {
                use crate::adif_app::ImportStage;
                let Some(import) = self.core.log.as_mut().and_then(|l| l.adif_import.as_mut()) else { return Task::none() };
                let (ImportStage::Ready(adif), profile) = (&import.stage, import.profile) else { return Task::none() };
                let adif = adif.clone();
                let progress = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
                import.stage = ImportStage::Running { adif: adif.clone(), progress: progress.clone() };
                let contests = self.contest_catalog.names();
                self.core.send(Request::ImportAdif { adif, profile, contests, progress }, Kind::AdifImport);
            }
            Message::AdifImportClose => {
                if let Some(log) = &mut self.core.log
                    && !log.adif_import.as_ref().is_some_and(|i| i.busy())
                {
                    log.adif_import = None;
                }
            }
            Message::AdifExportScope(scope) => {
                if let Some(export) = self.core.log.as_mut().and_then(|l| l.adif_export.as_mut()) {
                    export.scope = scope;
                }
            }
            Message::AdifExportChoose => {
                let Some(log) = &self.core.log else { return Task::none() };
                let name = crate::adif_app::default_file_name(&log.info.location, &oxilog_core::time::now_utc(), "", "adi");
                let dialog = rfd::AsyncFileDialog::new().add_filter("ADIF", &["adi"]).set_file_name(name);
                return main_dialogs::file_over(self.dialog_host(), dialog, true).map(Message::AdifExportFile);
            }
            Message::AdifExportFile(path) => {
                use crate::adif_app::ExportScope;
                let (Some(path), Some(log)) = (path, &mut self.core.log) else { return Task::none() };
                let Some(export) = &log.adif_export else { return Task::none() };
                let (ids, total) = match export.scope {
                    ExportScope::All => (None, log.rows.len()),
                    ExportScope::Visible => {
                        let ids = crate::adif_app::visible_ids(log);
                        let n = ids.len();
                        (Some(ids), n)
                    }
                };
                let progress = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
                if let Some(export) = &mut log.adif_export {
                    export.running = Some((total, progress.clone()));
                }
                self.core.send(Request::ExportAdif { ids, path, progress }, Kind::AdifExport);
            }
            Message::SotaExportScope(scope) => {
                if let Some(d) = self.core.log.as_mut().and_then(|l| l.sota_export.as_mut()) {
                    d.scope = scope;
                }
            }
            Message::SotaExportChoose => {
                let Some(log) = &self.core.log else { return Task::none() };
                let name = crate::sota_app::file_name(&log.info.location, &oxilog_core::time::now_utc());
                let dialog = rfd::AsyncFileDialog::new().add_filter("CSV", &["csv"]).set_file_name(name);
                return main_dialogs::file_over(self.dialog_host(), dialog, true).map(Message::SotaExportFile);
            }
            Message::SotaExportFile(path) => {
                use crate::adif_app::ExportScope;
                // Anulowane okno zapisu: bez pliku, okno zakresu zostaje.
                let (Some(path), Some(log)) = (path, &mut self.core.log) else { return Task::none() };
                let Some(d) = &log.sota_export else { return Task::none() };
                let ids = (d.scope == ExportScope::Visible).then(|| crate::adif_app::visible_ids(log));
                if let Some(d) = &mut log.sota_export {
                    d.running = true;
                }
                self.core.send(Request::ExportSota { ids, path }, Kind::SotaExport);
            }
            Message::SotaExportClose => {
                if let Some(log) = &mut self.core.log
                    && log.sota_export.as_ref().is_some_and(|d| !d.running)
                {
                    log.sota_export = None;
                }
            }
            Message::AdifExportClose => {
                if let Some(log) = &mut self.core.log
                    && log.adif_export.as_ref().is_some_and(|e| e.running.is_none())
                {
                    log.adif_export = None;
                }
            }
            Message::Problems(action) => return self.problems_action(action),
            Message::QslPrint(action) => return self.qsl_print_action(action),
            Message::Update(action) => return self.update_action(action),
            Message::AdifTick => {}
            Message::ContestMultsToggle => self.contest_mults_open = !self.contest_mults_open,
            Message::AppLogLevel(level) => self.app_log_level = level,
            Message::Awards(m) => self.awards_view.update(m),
            Message::DxccCountEqsl(on) => {
                self.settings.dxcc.count_eqsl = on;
                self.core.count_eqsl = on;
                if let Some(log) = &mut self.core.log {
                    log.dxcc.set_count_eqsl(on);
                }
                self.marks_stale = true;
            }
            Message::ReportClose => {
                if let Some(log) = &mut self.core.log {
                    log.report = None;
                }
            }
            Message::LogInfoClose => {
                if let Some(log) = &mut self.core.log {
                    log.show_info = false;
                }
            }
            Message::Close(k) => {
                if k == WindowKind::Settings {
                    if self.ask_discard(Discard::CloseSettings) {
                        return Task::none();
                    }
                    self.commit_rig_poll();
                    self.leave_qrg();
                    self.leave_profiles();
                    self.clear_rig_search();
                }
                self.ws.close(k);
                if k == WindowKind::EditQso
                    && let Some(log) = &mut self.core.log
                {
                    log.edit = None;
                }
            }
            Message::PaneClick(p) => {
                // Kliknięcie w innej ramce niż New QSO zdejmuje „fokus w New QSO” (D9).
                let kind = self.panes.as_ref().and_then(|s| s.get(p)).copied();
                self.entry_active = kind == Some(WindowKind::NewQso);
            }
            Message::PaneDrag(pane_grid::DragEvent::Dropped { pane, target }) => {
                if let Some(state) = &mut self.panes {
                    state.drop(pane, target);
                    self.ws.dock_mut().set_from_grid(state);
                    self.fit_pending = true;
                }
            }
            Message::PaneDrag(_) => {}
            Message::PaneResize(pane_grid::ResizeEvent { split, ratio }) => {
                if let Some(state) = &mut self.panes {
                    let old = split_ratio(state.layout(), split);
                    let before = self.ws.dock().min_area(frame_min, FRAME_SPACING);
                    state.resize(split, ratio);
                    self.ws.dock_mut().set_from_grid(state);
                    // Ramka Mapy nie zmniejsza się poniżej minimum (rework-map-window D4).
                    let after = self.ws.dock().min_area(frame_min, FRAME_SPACING);
                    let too_small = |need: f32, prev: f32, have: f32| need > have + 0.5 && need > prev;
                    if let (Some(grid), Some(old)) = (self.grid_size, old)
                        && (too_small(after.x, before.x, grid.width) || too_small(after.y, before.y, grid.height))
                    {
                        state.resize(split, old);
                        self.ws.dock_mut().set_from_grid(state);
                    }
                }
            }
            Message::GridSize(s) => self.grid_size = Some(s),
            Message::Rig(ev) => self.on_rig(ev),
            Message::BandMapZoom(zoom_in) => {
                if let Some(freq) = crate::bandmap::my_freq(self)
                    && let Some((band, (lo, hi), _)) = crate::bandmap::band_of(self, freq)
                {
                    self.settings.band_map.zoom(band, hi - lo, zoom_in);
                }
            }
            Message::BandMapMode(filter) => self.settings.band_map.mode_filter = filter,
            Message::BandMapTune(hz) => {
                self.entry_active = true;
                self.tune(hz, None);
            }
            Message::BandMapMenu(place) => self.bandmap_menu = place,
            Message::BandMapClearOld(band) => {
                self.bandmap_menu = None;
                self.bandmap_hidden.extend(crate::bandmap::old_ids(self.spots.spots(), band, unix_now()));
            }
            Message::BandMapClearAll => {
                self.bandmap_menu = None;
                self.bandmap_hidden.extend(self.spots.spots().iter().map(|s| s.id));
            }
            Message::ClusterMenu(at) => {
                self.cluster_menu = at;
                self.server_menu = None;
            }
            Message::ServerMenu(at) => {
                self.server_menu = at;
                self.cluster_menu = None;
            }
            Message::ClusterSpotServer(id) => {
                self.server_menu = None;
                self.settings.cluster.spot_server = Some(id);
            }
            Message::SpotEdit(field, value) => self.edit_spot(field, value),
            Message::SpotSend => self.send_spot(),
            Message::SpotClose => {
                if let Some(log) = &mut self.core.log {
                    log.spot = None;
                }
            }
            Message::ClusterClearSpots => {
                self.cluster_menu = None;
                self.spots.clear();
                // `refresh_spot_marks` opróżni przez to oznaczenia i `bandmap_hidden` (D2).
                self.spots_changed = true;
                self.spot_selected = None;
                self.spot_armed = false;
                self.scroll[TableId::Spots as usize] = 0.0;
            }
            m @ (Message::Cluster(..)
            | Message::ClusterShowWsjtx(_)
            | Message::Wsjtx(_)
            | Message::WsjtxEnabled(_)
            | Message::WsjtxPort(_)
            | Message::ClusterToggle(..)
            | Message::ClusterTarget(_)
            | Message::ClusterInput(_)
            | Message::ClusterSend
            | Message::ClusterTick
            | Message::ClusterFilter(_)
            | Message::ClusterBand(_)
            | Message::ClusterConsole
            | Message::SpotClick(_)
            | Message::SpotOpen(_)
            | Message::ClusterOnStart(_)
            | Message::ClusterNoSpots(_)
            | Message::ClusterFormat(_)
            | Message::ClusterEdit(_)
            | Message::ClusterAdd
            | Message::ClusterRemove
            | Message::ClusterField(..)) => return self.on_cluster_message(m),
            Message::MenuBarSize(s) => self.menu_bar_h = s.height,
            Message::StatusBarSize(s) => self.status_bar_h = s.height,
        }
        Task::none()
    }

    fn filter(&mut self, table: QsoTable, f: impl FnOnce(&mut crate::listview::Filter)) {
        self.entry_active = false;
        if let Some(log) = &mut self.core.log
            && let Some((filter, _)) = log.list_mut(table)
        {
            f(filter);
            log.rows_changed();
            let scroll = if table == QsoTable::Award { TableId::Award } else { TableId::Log };
            self.scroll[scroll as usize] = 0.0;
        }
    }

    /// Pytanie o niezapisane zmiany pokazanego profilu; `false`, gdy nie ma o co pytać
    /// (reorganize-settings-tabs D6).
    fn ask_discard(&mut self, next: Discard) -> bool {
        let Some(log) = self.core.log.as_mut().filter(|l| l.editor.as_ref().is_some_and(|ed| ed.changed())) else { return false };
        log.discard = Some(next);
        true
    }

    /// Wyjście z karty Profile QSO: zostaje tylko profil z niezapisanymi zmianami, więc następne
    /// wejście pokazuje aktywny (reorganize-settings-tabs D5).
    fn leave_profiles(&mut self) {
        if let Some(log) = &mut self.core.log
            && log.editor.as_ref().is_some_and(|ed| !ed.changed())
        {
            log.editor = None;
        }
    }

    /// Profil na otwartej karcie Profile QSO, gdy żaden nie jest pokazany. Czeka na listę profili
    /// i przywrócenie aktywnego.
    fn fill_profiles_tab(&mut self) {
        if !self.ws.is_open(WindowKind::Settings) || self.settings_tab != SettingsTab::Profiles || self.core.profile_restore_pending() {
            return;
        }
        if let Some(log) = &mut self.core.log
            && log.editor.is_none()
            && log.profiles_loaded
            && !log.restore_profile
        {
            log.show_default_profile();
        }
    }

    fn editor(&mut self, f: impl FnOnce(&mut ProfileEditor)) {
        self.entry_active = false;
        if let Some(ed) = self.core.log.as_mut().and_then(|l| l.editor.as_mut()) {
            f(ed);
        }
    }

    /// Czy polecenie jest dostępne w bieżącym stanie logu.
    pub(crate) fn available(&self, cmd: Command) -> bool {
        cmd.available(self.core.log.is_some(), !self.offline(), self.sync.share.is_some())
    }

    /// Otwarty log PostgreSQL pracuje na lokalnej kopii.
    pub(crate) fn offline(&self) -> bool {
        self.core.log.as_ref().is_some_and(|l| l.offline)
    }

    /// Zmiana danych, na którą log teraz nie pozwala. Okna mają te pola nieaktywne, a wpisane
    /// wcześniej zmiany zostają (add-postgres-sync D8).
    fn change_blocked(&self, message: &Message) -> bool {
        let Some(log) = &self.core.log else { return false };
        match message {
            Message::Edit(..)
            | Message::EditQsl(..)
            | Message::EditSent(..)
            | Message::EditCardState(_)
            | Message::EditCardVia(_)
            | Message::EditOverride(..)
            | Message::EditQsoProfile(_)
            | Message::EditSave
            | Message::EditDelete
            | Message::EditDeleteConfirm(true) => log.edit.as_ref().is_some_and(|e| log.edit_block(e.id).is_some()),
            Message::NewProfile | Message::EdName(_) | Message::EdField(..) | Message::EdSave | Message::EdLock | Message::EdRestore | Message::EdDelete => log.offline,
            _ => false,
        }
    }

    /// Wykonuje polecenie z menu.
    pub fn run(&mut self, cmd: Command) -> Task<Message> {
        if cmd.needs_log() && self.core.log.is_none() {
            return Task::none();
        }
        if !self.available(cmd) {
            self.core.error(crate::i18n::core_error(&oxilog_core::Error::Offline));
            return Task::none();
        }
        match cmd {
            Command::NewLog => {
                if self.core.log.is_some() {
                    self.core.send(Request::CloseLog, Kind::Close);
                }
                self.core.start.backend = None;
            }
            Command::OpenLog => return pick_log_file(),
            Command::OpenPostgres => return self.pg_action(pg_app::Action::Open(false)),
            Command::ReturnToRun => return self.return_to_run(),
            Command::ToggleRun => return self.handle(Message::ToggleRun),
            Command::LogInfo => {
                self.raise_dialog = true;
                if let Some(log) = &mut self.core.log {
                    log.show_info = true;
                }
            }
            Command::RecalcDxcc => match self.dxcc_list().cloned() {
                Some(list) => {
                    self.core.info(tr!("msg-dxcc-recalc-running"));
                    self.core.send(Request::RecalcDxcc(list), Kind::Load);
                }
                None => self.core.error(tr!("dxcc-unavailable")),
            },
            Command::ImportConfirmations(source) => {
                // Okno wyboru pliku asynchronicznie: synchroniczne okno w obsłudze kliknięcia
                // uruchamia na macOS zagnieżdżoną pętlę zdarzeń, na której winit przerywa program.
                let dialog = rfd::AsyncFileDialog::new().add_filter("ADIF", &["adi", "adif", "ADI", "ADIF"]);
                return main_dialogs::file_over(self.dialog_host(), dialog, false).map(move |path| Message::QslFile(source, path));
            }
            Command::ImportCardRequests => {
                // Okno wyboru pliku asynchronicznie, jak przy imporcie potwierdzeń.
                let dialog = rfd::AsyncFileDialog::new().add_filter("ADIF", &["adi", "adif", "ADI", "ADIF"]);
                return main_dialogs::file_over(self.dialog_host(), dialog, false).map(Message::CardRequestFile);
            }
            Command::ServiceUpload(id) => self.service_upload(id),
            Command::ServiceDownload(id) => self.service_download(id),
            Command::ClubLogOrders => return self.download_orders(),
            Command::ImportAdif => {
                if self.core.log.as_ref().is_some_and(|l| l.adif_import.as_ref().is_some_and(|i| i.busy())) {
                    self.raise_dialog = true;
                    return Task::none();
                }
                // Okno wyboru pliku asynchronicznie, jak przy imporcie potwierdzeń.
                let dialog = rfd::AsyncFileDialog::new().add_filter("ADIF", &["adi", "adif", "ADI", "ADIF"]).pick_file();
                return Task::perform(async move { dialog.await.map(|h| h.path().to_owned()) }, Message::AdifImportFile);
            }
            Command::ExportCabrillo => {
                self.raise_dialog = true;
                return self.open_cabrillo();
            }
            Command::SendSpot => self.open_spot_dialog(),
            Command::ShareLog => self.toggle_share(),
            Command::NetworkLogs => self.open_network_logs(),
            Command::ExportSota => {
                self.raise_dialog = true;
                if let Some(log) = &mut self.core.log
                    && log.sota_export.is_none()
                {
                    log.sota_export = Some(crate::sota_app::SotaDialog::default());
                }
            }
            Command::ExportAdif => {
                self.raise_dialog = true;
                if let Some(log) = &mut self.core.log
                    && log.adif_export.is_none()
                {
                    log.adif_export = Some(crate::adif_app::AdifExport::default());
                }
            }
            Command::CloseLog => self.core.send(Request::CloseLog, Kind::Close),
            Command::ChangeOperator => {
                if let Some(log) = &mut self.core.log {
                    if log.session.operator_pending() {
                        // Okno już otwarte: wraca na wierzch z kursorem w polu.
                        log.focus_operator = true;
                        self.raise_dialog = true;
                    } else {
                        self.core.send(Request::RequestOperatorChange, Kind::Session);
                    }
                }
            }
            Command::Settings => {
                self.ws.open(WindowKind::Settings);
                return self.raise(WindowKind::Settings);
            }
            Command::ToggleWindow(kind) => {
                self.ws.toggle(kind);
                if self.ws.is_open(kind) {
                    return self.raise(kind);
                }
            }
            Command::ShowWindow(kind) => {
                self.ws.open(kind);
                return self.raise(kind);
            }
            Command::ToggleWorkMode => self.toggle_contest(),
            Command::NewContest => self.new_contest(),
            #[cfg(target_os = "macos")]
            Command::Quit => return self.quit(),
            Command::CheckUpdates => return self.check_updates(),
            Command::SetTheme(theme) => self.settings.theme = theme,
            Command::ToggleMode => self.set_mode(match self.ws.mode() {
                WindowMode::Single => WindowMode::Multi,
                WindowMode::Multi => WindowMode::Single,
            }),
        }
        Task::none()
    }

    /// Okno otwarte z menu, jeśli jest oknem systemowym, dostaje fokus.
    fn raise(&mut self, kind: WindowKind) -> Task<Message> {
        match self.os_windows.get(&kind) {
            Some(id) => window::gain_focus(*id),
            None => Task::none(),
        }
    }

    /// Okno z Edycją QSO na wierzch. W trybie jednookienkowym jest nim okno główne, a QSO mogło
    /// zostać otwarte z osobnego okna (add-award-contacts-window D11).
    fn raise_edit(&mut self) -> Task<Message> {
        match self.ws.mode() {
            // `gain_focus` pomija okno zminimalizowane.
            WindowMode::Single => window::minimize(self.main_id, false).chain(window::gain_focus(self.main_id)),
            WindowMode::Multi => self.raise(WindowKind::EditQso),
        }
    }

    pub fn set_mode(&mut self, mode: WindowMode) {
        if mode == self.ws.mode() {
            return;
        }
        self.settings.window_mode = mode;
        self.ws.switch(mode);
        self.panes = None;
        self.column_menu = None;
        self.cluster_menu = None;
        self.server_menu = None;
        self.column_drag = None;
    }

    pub fn set_language(&mut self, lang: Lang) {
        self.settings.lang = Some(lang);
        crate::i18n::set_lang(lang);
        #[cfg(target_os = "macos")]
        if let Some(menu) = &self.menu {
            menu.relabel();
        }
    }

    pub fn show_profiles_tab(&mut self) -> Task<Message> {
        self.leave_qrg();
        self.settings_tab = SettingsTab::Profiles;
        self.ws.open(WindowKind::Settings);
        self.raise(WindowKind::Settings)
    }

    pub fn open_edit(&mut self, id: Uuid) -> Task<Message> {
        let Some(log) = &mut self.core.log else { return Task::none() };
        log.edit = Some(EditQso::new(id));
        self.core.send(Request::GetQso { id }, Kind::EditLoaded);
        self.ws.open(WindowKind::EditQso);
        self.entry_active = false;
        self.raise_edit()
    }

    /// Pole odbieranej wymiany: grupa odebrana, a bez składników poza RST pole RST odebranego.
    fn received_focus(&self) -> &'static str {
        let fields = self.contest_fields(false);
        if !crate::contest_entry::components(fields).is_empty() {
            RECEIVED_GROUP_ID
        } else if fields.iter().any(|field| matches!(field, oxilog_core::contest::Field::Rst)) {
            RECEIVED_RST_ID
        } else {
            CALL_ID
        }
    }

    /// Widoczne pola drugiego wiersza Contest w kolejności Tab: znak, RST nadany, grupa
    /// nadawana, RST odebrany, grupa odebrana.
    pub(crate) fn contest_tab_ids(&self) -> Vec<&'static str> {
        use oxilog_core::contest::Field;
        let has_rst = |sent| self.contest_fields(sent).iter().any(|f| matches!(f, Field::Rst));
        let has_group = |sent| !crate::contest_entry::components(self.contest_fields(sent)).is_empty();
        let mut ids = vec![CALL_ID];
        for (sent, rst, group) in [(true, SENT_RST_ID, SENT_GROUP_ID), (false, RECEIVED_RST_ID, RECEIVED_GROUP_ID)] {
            if has_rst(sent) {
                ids.push(rst);
            }
            if has_group(sent) {
                ids.push(group);
            }
        }
        ids
    }

    fn contest_enter(&mut self) -> Task<Message> {
        use oxilog_core::entry_messages::{AfterMessage, esm};
        let Some(log) = self.core.log.as_ref() else { return Task::none() };
        // Brak składnika (a nie błędna wartość) to wymiana jeszcze nieodebrana; błędna
        // wartość przechodzi do zapisu, który wskazuje składnik.
        let missing = self.exchange_missing(false);
        let target = self.received_focus();
        let step = esm(self.contest_mode, log.entry.call.trim().is_empty(), missing);
        match step.after {
            AfterMessage::Save => {
                if self.submit_qso() {
                    self.send_cw(step.keys);
                }
                Task::none()
            }
            AfterMessage::KeepFocus | AfterMessage::FocusExchange => {
                self.send_cw(step.keys);
                if step.after == AfterMessage::FocusExchange {
                    self.check_started_exchange();
                    operation::focus(target)
                } else {
                    Task::none()
                }
            }
        }
    }

    /// Czy przycisk F1–F8 w New QSO jest aktywny (disable-idle-cw-buttons D1). Brak radia go nie
    /// wyłącza: kliknięcie pokazuje wtedy przyczynę.
    pub(crate) fn cw_macro_ready(&self, key: u8) -> bool {
        let cw = self.core.log.as_ref().is_some_and(|log| log.entry.mode.trim().eq_ignore_ascii_case("CW"));
        cw && !self.settings.messages.bank(self.contest_mode)[usize::from(key - 1)].text.trim().is_empty()
    }

    /// Kursor w polu treści komunikatu, gdy pole już istnieje i nie zasłania go okno dialogowe;
    /// nowe okno systemowe ma zawartość dopiero po `Opened` (disable-idle-cw-buttons D3).
    fn focus_macro(&mut self) -> Task<Message> {
        if !self.ws.is_open(WindowKind::Settings) || self.settings_tab != SettingsTab::Messages {
            self.macro_focus = None;
        }
        let covered = self.core.log.as_ref().is_some_and(|log| log.discard.is_some() || log.delete.is_some() || log.confirm.is_some());
        let shown = self.ws.mode() == WindowMode::Single || self.os_geom.contains_key(&WindowKind::Settings);
        if covered || !shown {
            return Task::none();
        }
        self.macro_focus.take().map_or_else(Task::none, |(mode, index)| crate::ui::focus_macro_text(mode, index))
    }

    fn send_cw(&mut self, keys: &[u8]) {
        use crate::rig::{MorseText, RigCommand};
        use oxilog_core::entry_messages::{MacroValues, expand_with_serial};
        if keys.is_empty() {
            return;
        }
        let Some(log) = &self.core.log else { return };
        let entry = &log.entry;
        let station_override = entry.overrides["station_call"].trim();
        let my_call = if station_override.is_empty() {
            log.active_profile().and_then(|p| p.station.text("station_call")).unwrap_or_default()
        } else {
            station_override
        };
        let sent = self.exchange_values(true);
        let serial = sent.get("serial").and_then(|value| crate::contest_entry::serial(value));
        let exchange = crate::contest_entry::join(self.contest_fields(true), &sent, self.contest_joined());
        let values = MacroValues { my_call, call: &entry.call, rst: &entry.rst_sent, exchange: &exchange };
        let bank = self.settings.messages.bank(self.contest_mode);
        let text = keys.iter().map(|&key| expand_with_serial(&bank[usize::from(key - 1)].text, &values, serial.as_deref())).collect::<Vec<_>>().join(" ");
        self.cw_error = if !entry.mode.trim().eq_ignore_ascii_case("CW") {
            Some(tr!("cw-requires-mode"))
        } else if !self.settings.rig.enabled || self.rig_state.is_none() {
            Some(tr!("cw-no-radio"))
        } else if let Some(text) = MorseText::parse(&text) {
            let duration = text.duration(self.settings.cw_wpm);
            if self.rig_cmd.as_ref().is_some_and(|tx| tx.send(RigCommand::SendMorse(text)).is_ok()) {
                let now = std::time::Instant::now();
                self.cw_until = Some(self.cw_until.unwrap_or(now).max(now) + duration);
                None
            } else {
                Some(tr!("cw-no-radio"))
            }
        } else {
            Some(tr!("cw-invalid-text"))
        };
    }

    fn set_cw_speed(&self) {
        if self.settings.rig.enabled && self.rig_state.is_some() && let Some(tx) = &self.rig_cmd {
            let _ = tx.send(crate::rig::RigCommand::KeySpeed(self.settings.cw_wpm));
        }
    }

    /// Jeden wpis INFO, gdy wartość pogody kosmicznej traci ważność bez nowszych danych;
    /// wartość znów ważna (nowe dane) może zgłosić utratę ponownie.
    pub(crate) fn check_space_weather(&mut self, now: i64) {
        let Some(sw) = self.space_weather else { return };
        self.space_weather_expired.retain(|f| now > sw.valid_until(*f));
        for f in crate::space_weather::Field::ALL {
            if now > sw.valid_until(f) && !self.space_weather_expired.contains(&f) {
                crate::applog::info(crate::online::SOURCE, format!("Space weather {} expired ({})", f.adif(), sw.period_text(f)));
                self.space_weather_expired.push(f);
            }
        }
    }

    /// Pogoda kosmiczna dla QSO z `call` o czasie `time` (UTC): wartości z rekordu (`given`)
    /// mają pierwszeństwo, brakujące uzupełniają wartości ważne w chwili QSO. Wpis DEBUG
    /// podaje pod nazwami ADIF wartości dopisane i pominięte (add-qso-space-weather).
    pub(crate) fn qso_solar(&self, call: &str, time: &str, given: SolarIndices) -> SolarIndices {
        let current = self
            .space_weather
            .zip(oxilog_core::time::parse_utc(time))
            .map(|(sw, t)| sw.for_qso(t))
            .unwrap_or_default();
        let out = SolarIndices {
            sfi: given.sfi.or(current.sfi),
            k_index: given.k_index.or(current.k_index),
            a_index: given.a_index.or(current.a_index),
        };
        if crate::applog::debug_enabled() {
            crate::applog::debug("app", solar_debug_text(call, time, given, out));
        }
        out
    }

    fn submit_qso(&mut self) -> bool {
        if self.active_contest.is_some() && self.core.qso_save_pending() {
            return false;
        }
        if self.active_contest.is_some() && let Some(log) = &mut self.core.log {
            log.entry.checked.extend(ContestField::ALL);
            log.entry.editing = None;
        }
        // Układ Contest zawsze zapisuje czas bieżący (add-manual-qso-time D4).
        let contest = self.active_contest.is_some();
        let manual = self.core.log.as_mut().and_then(|log| log.entry.manual_time.as_mut()).filter(|_| !contest);
        let time = match manual.map(|m| m.utc().inspect_err(|f| m.bad = Some(*f))).transpose() {
            Ok(time) => time,
            Err(field) => {
                self.core.error(match field {
                    crate::state::TimeField::Date => tr!("error-not-a-date", field = tr!("entry-date")),
                    crate::state::TimeField::Time => tr!("entry-time-invalid"),
                });
                return false;
            }
        };
        let Some(log) = &self.core.log else { return false };
        let e = &log.entry;
        let solar_time = time.clone().unwrap_or_else(oxilog_core::time::now_utc);
        let result = (|| {
            // Dane stacji pochodzą z aktywnego profilu (enforce-qso-profile-fields).
            let overrides = match log.session.active_profile() {
                Some(_) => Default::default(),
                None => parse_station(STATION_FIELDS.iter().map(|f| (f, &e.overrides[f.column])))?,
            };
            let mut qso = NewQso {
                call: e.call.clone(),
                freq_hz: parse_khz(&e.freq_khz)?,
                band: Some(e.band.clone()),
                mode: e.mode.clone(),
                rst_sent: Some(e.rst_sent.clone()),
                rst_rcvd: Some(e.rst_rcvd.clone()),
                stx_string: None,
                srx_string: None,
                stx: None,
                srx: None,
                state: None,
                cnty: None,
                grid: Some(e.grid.clone()),
                name: Some(e.name.clone()),
                qth: Some(e.qth.clone()),
                comment: Some(e.comment.clone()),
                // Układ Contest nie ma pola mocy: wartość z układu Standard nie trafia do QSO
                // (trim-station-fields D3).
                tx_pwr: if self.active_contest.is_some() { None } else { crate::fields::parse_power(&e.tx_pwr)? },
                solar: self.qso_solar(e.call.trim(), &solar_time, SolarIndices::default()),
                // Układ Contest nie pokazuje propagacji, więc wartości z układu Standard zostają
                // tylko w formularzu (add-qso-propagation-entry D5).
                prop: if self.active_contest.is_some() { Default::default() } else { e.propagation()? },
                refs: e.refs.to_refs(),
                // Kraj ze znaku według listy w chwili zapisu; bez listy QSO zapisuje się bez DXCC.
                dxcc: self
                    .dxcc_list()
                    .and_then(|l| l.lookup(&e.call))
                    .map(|i| oxilog_core::model::DxccFields::from_info(&i))
                    .unwrap_or_default(),
                overrides,
            };
            if let Some(active) = &self.active_contest {
                if active.state.is_none() {
                    return Err(tr!("contest-loading"));
                }
                // Układ Contest nie ma pola pasma, więc bez częstotliwości nie ma też pasma
                // (improve-contest-entry-mode D3).
                if qso.freq_hz.is_none() {
                    let kind = oxilog_core::error::Invalid::Required;
                    return Err(crate::i18n::core_error(&oxilog_core::Error::Validation { field: oxilog_core::field::FREQ, kind }));
                }
                if !active.definition.allows(self.contest_station_country(), qso.dxcc.dxcc, qso.band.as_deref(), &qso.mode) {
                    return Err(tr!("contest-ineligible"));
                }
                let sent = self.exchange_record(true)?;
                let received = self.exchange_record(false)?;
                qso.rst_sent = sent.rst.clone();
                qso.rst_rcvd = received.rst.clone();
                qso.stx_string = sent.text_value();
                qso.srx_string = received.text_value();
                qso.stx = sent.serial;
                qso.srx = received.serial;
                qso.state = received.state;
                qso.grid = received.grid.or(qso.grid);
                qso.cnty = received.cnty;
                qso.dxcc.cqz = received.cqz.or(qso.dxcc.cqz);
                qso.dxcc.ituz = received.ituz.or(qso.dxcc.ituz);
            }
            Ok::<_, String>(qso)
        })();
        match result {
            Ok(q) => {
                let manual_time = time.is_some();
                self.core.send(Request::SaveQso { qso: Box::new(q), time }, Kind::QsoSaved { manual_time });
                if let Some(log) = &mut self.core.log {
                    log.entry.next_generation();
                }
                true
            }
            Err(msg) => {
                self.core.error(msg);
                false
            }
        }
    }

    fn editor_save(&mut self) {
        let Some(ed) = self.core.log.as_mut().and_then(|l| l.editor.as_mut()) else { return };
        if ed.locked {
            return;
        }
        match parse_station(STATION_FIELDS.iter().map(|f| (f, &ed.fields[f.column]))) {
            Err(e) => ed.error = Some(e),
            Ok(station) => {
                ed.error = None;
                let name = ed.name.clone();
                let (req, kind) = match ed.id {
                    None => (Request::CreateProfile { name, station }, Kind::ProfileCreated),
                    Some(id) => {
                        let req = Request::EditProfile { id, name, station, confirm: Confirm::No };
                        (req.clone(), Kind::Confirmable(Box::new(req)))
                    }
                };
                self.core.send(req, kind);
            }
        }
    }

    fn edit_save(&mut self) {
        let space_weather = self.space_weather;
        let Some(edit) = self.core.log.as_mut().and_then(|l| l.edit.as_mut()) else { return };
        if edit.confirming_delete || edit.deleting {
            return;
        }
        let result = (|| {
            let mut ops = Vec::new();
            for f in STATION_FIELDS {
                let text = &edit.overrides[f.column];
                // Przy profilu wyjątek z importu zostaje bez zmian.
                if edit.has_profile() || text.trim() == edit.saved_override(f.column).trim() {
                    continue;
                }
                let column = f.column.to_owned();
                let value = parse_value(f, text)?;
                if let Some(value) = &value {
                    // Nadpisania idą po zapisie QSO: błąd musi zatrzymać całą edycję.
                    oxilog_core::StationValues::new().set(f.column, value.clone()).map_err(|e| crate::i18n::core_error(&e))?;
                }
                ops.push(match value {
                    Some(value) => Request::SetQsoOverride { id: edit.id, column, value },
                    None => Request::ClearQsoOverride { id: edit.id, column },
                });
            }
            let changes = QsoEdit {
                profile_id: edit.new_profile(),
                call: edit.call.clone(),
                qso_time: edit.qso_time.clone(),
                freq_hz: parse_khz(&edit.freq_khz)?,
                band: Some(edit.band.clone()),
                mode: edit.mode.clone(),
                rst_sent: Some(edit.rst_sent.clone()),
                rst_rcvd: Some(edit.rst_rcvd.clone()),
                stx_string: contest_text(&edit.stx_string),
                srx_string: contest_text(&edit.srx_string),
                stx: parse_contest_serial(&edit.stx, "STX")?,
                srx: parse_contest_serial(&edit.srx, "SRX")?,
                state: contest_text(&edit.state),
                cnty: Some(edit.cnty.clone()),
                grid: Some(edit.grid.clone()),
                name: Some(edit.name.clone()),
                qth: Some(edit.qth.clone()),
                comment: Some(edit.comment.clone()),
                tx_pwr: crate::fields::parse_power(&edit.tx_pwr)?,
                solar: space_weather
                    .zip(oxilog_core::time::parse_utc(&edit.qso_time.trim().to_uppercase()))
                    .map(|(sw, t)| sw.for_qso(t))
                    .unwrap_or_default(),
                prop_mode: Some(edit.prop_mode.clone()),
                sat_name: Some(edit.sat_name.clone()),
                band_rx: Some(edit.band_rx.clone()),
                freq_rx: crate::fields::parse_rx_khz(&edit.freq_rx_khz)?,
                vucc_grids: Some(edit.vucc_grids.clone()),
                refs: edit.refs.to_refs(),
                dxcc: edit.dxcc.to_fields().map_err(|field| {
                    crate::i18n::core_error(&oxilog_core::Error::Validation { field, kind: oxilog_core::Invalid::OutOfRange })
                })?,
                qsl: edit.confirmations(),
                upload: edit.upload_changes(),
                card_sent: edit.card_changes(),
            };
            Ok::<_, String>((changes, ops))
        })();
        match result {
            Ok((changes, ops)) => {
                edit.error = None;
                edit.pending = ops;
                let id = edit.id;
                self.core.send(Request::EditQso { id, edit: Box::new(changes) }, Kind::EditSaved);
            }
            Err(msg) => edit.error = Some(msg),
        }
    }

    /// Esc poza polem tekstowym zamyka najwyższe okno dialogowe (D3). Okna operatora nie da się
    /// zamknąć bez wyboru (operator-session).
    fn close_top_dialog(&mut self) -> Task<Message> {
        if self.contest_picker.is_some() {
            self.cancel_contest();
            return Task::none();
        }
        if self.menu_bar_open.take().is_some() {
            return Task::none();
        }
        if self.operator_dialog_open() {
            return Task::none();
        }
        if let Some(kind) = self.top_main_dialog() {
            return self.close_main_dialog(kind);
        }
        self.close_window_dialog()
    }

    /// Esc poza oknami dialogowymi okna głównego: okno dialogowe w Ustawieniach albo okno, które
    /// w trybie jednookienkowym jest oknem dialogowym.
    fn close_window_dialog(&mut self) -> Task<Message> {
        match self.window_dialog_close() {
            Some(close) => self.handle(close),
            None => Task::none(),
        }
    }

    fn window_dialog_close(&self) -> Option<Message> {
        let single = self.ws.mode() == WindowMode::Single;
        let log = self.core.log.as_ref();
        if log.is_some_and(|l| l.discard.is_some()) {
            Some(Message::DiscardNo)
        } else if log.is_some_and(|l| l.confirm.is_some()) {
            Some(Message::ConfirmNo)
        } else if log.is_some_and(|l| l.delete.is_some()) {
            Some(Message::DelCancel)
        } else if single && log.is_some() && self.ws.is_open(WindowKind::EditQso) {
            Some(Message::Close(WindowKind::EditQso))
        } else if single && self.ws.is_open(WindowKind::Settings) {
            Some(Message::Close(WindowKind::Settings))
        } else {
            None
        }
    }

    /// Czy otwarte jest jakieś okno dialogowe.
    fn dialog_open(&self) -> bool {
        self.top_main_dialog().is_some() || self.window_dialog_close().is_some()
    }

    fn operator_dialog_open(&self) -> bool {
        self.core.log.as_ref().is_some_and(|log| log.session.operator_pending())
    }

    fn on_event(&mut self, id: window::Id, e: Event, captured: bool) -> Task<Message> {
        match e {
            Event::Window(window::Event::Focused) | Event::Keyboard(_) => self.focused = Some(id),
            Event::Window(window::Event::Unfocused) if self.focused == Some(id) => self.focused = None,
            _ => {}
        }
        if self.dialog_window.as_ref().is_some_and(|w| w.id == id) {
            return match e {
                Event::Window(e) => self.dialog_window_event(&e),
                Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => self.dialog_key(&key, modifiers, captured),
                _ => Task::none(),
            };
        }
        if let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = &e
            && id == self.main_id
        {
            // Zablokowane New QSO: zostają tylko polecenia menu, tak jak na macOS.
            if self.main_blocked() {
                return menu_shortcut(key, *modifiers).map_or_else(Task::none, |cmd| self.run(cmd));
            }
            if self.operator_dialog_open()
                && let Some(task) = self.operator_key(key, *modifiers, captured)
            {
                return task;
            }
        }
        match e {
            Event::Window(window::Event::Opened { position, size }) => {
                if id == self.main_id {
                    self.main_pos = position.or(self.main_pos);
                    self.main_size = size;
                    #[cfg(target_os = "macos")]
                    if self.menu.is_none()
                        && let Some(tx) = self.menu_tx.take()
                    {
                        // Menu instalujemy, gdy NSApp już działa (po otwarciu pierwszego okna).
                        crate::run_keys::install(tx.clone(), wake);
                        self.menu = crate::menu_macos::install(tx, wake);
                    }
                    #[cfg(target_os = "macos")]
                    crate::icon::set_dock_icon();
                } else if let Some(k) = self.os_kind(id) {
                    self.os_geom.insert(k, (position, size));
                }
            }
            Event::Window(window::Event::Moved(p)) => {
                if id == self.main_id {
                    self.main_pos = Some(p);
                    self.track_main();
                } else if let Some(k) = self.os_kind(id) {
                    let g = self.os_geom.entry(k).or_insert((None, Size::ZERO));
                    g.0 = Some(p);
                    self.track_os(k);
                }
            }
            Event::Window(window::Event::Resized(s)) => {
                if id == self.main_id {
                    self.main_size = s;
                    self.track_main();
                } else if let Some(k) = self.os_kind(id) {
                    let g = self.os_geom.entry(k).or_insert((None, Size::ZERO));
                    g.1 = s;
                    self.track_os(k);
                }
            }
            Event::Window(window::Event::CloseRequested) => {
                if id == self.main_id {
                    return self.quit();
                }
                // Zamknięcie okna innego niż główne tylko je ukrywa.
                if let Some(k) = self.os_kind(id) {
                    return self.handle(Message::Close(k));
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => match key.as_ref() {
                // Fokus mógł zostać w polu pod oknem: Esc zamyka okno, a nie czyści New QSO.
                keyboard::Key::Named(Named::Escape)
                    if id == self.main_id
                        && matches!(self.top_main_dialog(), Some(MainDialog::Problems | MainDialog::Spot | MainDialog::Postgres)) =>
                {
                    return self.close_top_dialog();
                }
                keyboard::Key::Named(Named::Enter) if !captured && id == self.main_id && self.top_main_dialog() == Some(MainDialog::Spot) => {
                    return self.handle(Message::SpotSend);
                }
                _ if id == self.main_id && self.core.log.as_ref().is_some_and(|l| l.cabrillo.is_some()) => {
                    return match key.as_ref() {
                        keyboard::Key::Named(Named::Escape) => self.close_top_dialog(),
                        keyboard::Key::Named(Named::Tab) if !captured && modifiers.shift() => operation::focus_previous(),
                        keyboard::Key::Named(Named::Tab) if !captured => operation::focus_next(),
                        _ => Task::none(),
                    };
                }
                // Esc zamyka menu Band Mapy, zanim zatrzyma CW albo wyczyści New QSO
                // (add-bandmap-clear-menu D5).
                keyboard::Key::Named(Named::Escape) if self.bandmap_menu.is_some() && self.band_map_window_id(id) => {
                    self.bandmap_menu = None;
                }
                // Tak samo menu kolumn; okno dialogowe nad nim ma pierwszeństwo
                // (add-qso-table-columns D6).
                keyboard::Key::Named(Named::Escape)
                    if self.column_menu.is_some_and(|m| self.table_window(m.table) == id)
                        && !(id == self.main_id && self.dialog_open()) =>
                {
                    self.column_menu = None;
                }
                // I menu okna Cluster: tabeli spotów (add-cluster-clear-menu D5) i serwera.
                keyboard::Key::Named(Named::Escape)
                    if (self.cluster_menu.is_some() || self.server_menu.is_some())
                        && self.os_window(WindowKind::Cluster).unwrap_or(self.main_id) == id
                        && !(id == self.main_id && self.dialog_open()) =>
                {
                    self.cluster_menu = None;
                    self.server_menu = None;
                }
                // Skok po stacjach Band Mapy, także z kursorem w polu (add-contest-bandmap-jump D4).
                keyboard::Key::Named(named @ (Named::ArrowUp | Named::ArrowDown))
                    if modifiers.command() && self.contest_keys(id) && self.band_map_has_scale() =>
                {
                    return self.jump_spot(named == Named::ArrowUp);
                }
                // Contest: Tab i Shift+Tab krążą po polach drugiego wiersza (znak, raporty, grupy).
                keyboard::Key::Named(Named::Tab) if !captured && self.active_contest.is_some() && self.entry_window(id) => {
                    let ids = self.contest_tab_ids();
                    let back = modifiers.shift();
                    return crate::contest_entry::focused_id().then(move |focused| {
                        let next = focused.and_then(|f| ids.iter().find(|id| iced::widget::Id::new(id) == f).copied())
                            .and_then(|current| crate::contest_entry::cycle(&ids, current, back));
                        match next {
                            Some(next) => operation::focus(next),
                            None if back => operation::focus_previous(),
                            None => operation::focus_next(),
                        }
                    })
                    .chain(crate::contest_entry::focused_id().map(Message::ContestFocus));
                }
                keyboard::Key::Named(Named::Tab) if !captured => {
                    // Przed przejściem dalej: czy fokus opuszcza pole znaku (sprawdzenie w callbooku).
                    let back = modifiers.shift();
                    return operation::is_focused(CALL_ID).then(move |left_call| {
                        let next = if back { operation::focus_previous() } else { operation::focus_next() };
                        if left_call { Task::batch([Task::done(Message::CallBlur), next]) } else { next }
                    });
                }
                keyboard::Key::Named(Named::Escape) if self.cw_sending() && self.contest_keys(id) => self.stop_cw(),
                keyboard::Key::Named(named) if id == self.main_id && self.entry_active
                    && self.settings.work_mode == WorkMode::Contest
                    && matches!(named, Named::PageUp | Named::PageDown) =>
                {
                    let change = if named == Named::PageUp { 2 } else { -2 };
                    self.settings.cw_wpm = self.settings.cw_wpm.saturating_add_signed(change).clamp(10, 50);
                    self.set_cw_speed();
                }
                // Bez `SendCwMacro`: klawisz z innego okna nie czyni New QSO aktywnym, więc następny
                // Esc go nie wyczyści (widen-contest-shortcuts D2).
                keyboard::Key::Named(named) if cw_key(named).is_some() && self.contest_keys(id) => {
                    if let Some(key) = cw_key(named) {
                        self.send_cw(&[key]);
                    }
                }
                keyboard::Key::Named(Named::Escape) if captured && self.entry_active => {
                    // Esc w polu New QSO czyści łączność (qso-entry, D9).
                    self.clear_contact();
                }
                // W trybie wielookienkowym okno dialogowe zamyka tylko Esc w jego oknie.
                keyboard::Key::Named(Named::Escape) if !captured && self.main_blocked() => return self.close_window_dialog(),
                keyboard::Key::Named(Named::Escape) if !captured => return self.close_top_dialog(),
                // Enter na wybranym spocie: jak dwuklik (dx-cluster, „Spot do New QSO”).
                keyboard::Key::Named(Named::Enter) if !captured && self.spot_armed => {
                    if let Some(id) = self.spot_selected {
                        return self.open_spot(id);
                    }
                }
                _ => {
                    if let Some(cmd) = menu_shortcut(&key, modifiers) {
                        return self.run(cmd);
                    }
                }
            },
            _ => {}
        }
        Task::none()
    }

    fn track_main(&mut self) {
        if self.settling {
            return;
        }
        if let Some(p) = self.main_pos {
            self.ws.set_main_rect(Rect::from_min_size(pos2(p.x, p.y), vec2(self.main_size.width, self.main_size.height)));
        }
    }

    fn track_os(&mut self, k: WindowKind) {
        if let Some((Some(p), s)) = self.os_geom.get(&k).copied()
            && s.width > 0.0
        {
            self.ws.set_rect(k, Rect::from_min_size(pos2(p.x, p.y), vec2(s.width, s.height)));
        }
    }

    /// Zadanie radia działa: sterowanie jest włączone i wiadomo, z czym się łączyć.
    pub(crate) fn rig_active(&self) -> bool {
        self.settings.rig.enabled && !self.settings.rig.waits_for_model()
    }

    /// Lista „Sposób sterowania” (simplify-cat-and-services-settings D1): jedyny włącznik radia.
    /// `None` zostawia parametry obu sposobów w ustawieniach.
    fn set_rig_control(&mut self, control: Option<crate::rig::RigConnection>) {
        use crate::rig::RigConnection;
        let before = self.settings.rig.enabled.then_some(self.settings.rig.connection);
        // Bez biblioteki Hamlib połączenia bezpośredniego nie da się wybrać (add-hamlib-direct D1).
        if control == before || (control == Some(RigConnection::Direct) && crate::hamlib::library().is_err()) {
            return;
        }
        if let Some(c) = control {
            self.settings.rig.connection = c;
            if c == RigConnection::Direct {
                self.rig_ports = crate::hamlib::serial_ports();
            }
        }
        self.settings.rig.enabled = control.is_some();
        self.rig_fail_logged = false;
        // Poprzednie zadanie radia się kończy, a nowe może jeszcze czekać na wybór modelu.
        self.rig_cmd = None;
        self.rig_state = None;
        match (before, control) {
            (None, Some(_)) => crate::applog::info("rig", format!("Radio control enabled ({})", self.rig_target())),
            (_, None) => crate::applog::info("rig", "Radio control disabled"),
            _ => {}
        }
    }

    fn on_rig(&mut self, ev: crate::rig::RigEvent) {
        use crate::rig::RigEvent;
        // Spóźnione zdarzenie zakończonego zadania.
        if self.settings.rig.waits_for_model() {
            return;
        }
        match ev {
            RigEvent::Ready(tx) => {
                self.rig_cmd = Some(tx);
                self.rig_state = None;
            }
            RigEvent::State(s) => {
                if self.rig_state.is_none() {
                    self.rig_fail_logged = false;
                    crate::applog::info("rig", format!("Connected to the radio ({})", self.rig_target()));
                }
                if let Some(log) = &mut self.core.log {
                    log.entry.follow_rig(self.rig_last.as_ref(), &s);
                }
                self.rig_last = Some(s.clone());
                let connected = self.rig_state.replace(s).is_none();
                if connected && self.settings.work_mode == WorkMode::Contest { self.set_cw_speed(); }
            }
            RigEvent::Disconnected => {
                if self.rig_state.is_some() {
                    // Ponowienia po utracie bez kolejnych wpisów, do następnego połączenia.
                    self.rig_fail_logged = true;
                    crate::applog::warn("rig", format!("Lost connection to the radio ({}); retrying", self.rig_target()));
                } else if !self.rig_fail_logged {
                    self.rig_fail_logged = true;
                    // Wybrane połączenie bezpośrednie bez biblioteki: opis jak na karcie CAT.
                    let unavailable = (self.settings.rig.connection == crate::rig::RigConnection::Direct)
                        .then(crate::hamlib::library)
                        .and_then(Result::err);
                    match unavailable {
                        Some(why) => crate::applog::warn("rig", why.describe()),
                        None => crate::applog::warn("rig", format!("Cannot connect to the radio ({}); retrying", self.rig_target())),
                    }
                }
                self.rig_state = None;
                self.cw_until = None;
            }
            RigEvent::MorseRejected => {
                self.cw_until = None;
                let text = tr!("cw-radio-unsupported");
                crate::applog::warn("rig", text.clone());
                self.cw_error = Some(text);
            }
        }
    }

    /// Przestrojenie radia na prośbę innego okna (rig-control, „Przestrajanie radia z
    /// programu”): pola New QSO zawsze, radio tylko gdy jest połączone. `mode`: emisja w logu.
    pub fn tune(&mut self, freq_hz: i64, mode: Option<&str>) {
        if let Some(log) = &mut self.core.log {
            log.entry.set_freq(crate::fields::format_khz(Some(freq_hz)));
            if let Some(m) = mode {
                log.entry.mode = m.to_owned();
            }
        }
        let cmd = crate::rig::tune_command(self.settings.rig.enabled, self.rig_state.is_some(), freq_hz, mode);
        if let (Some(cmd), Some(tx)) = (cmd, &self.rig_cmd) {
            let _ = tx.send(cmd);
        }
    }

    // ---- DX Cluster (add-dx-cluster) ------------------------------------------------------------

    /// Oznaczenia nowości spotów (add-dxcc D4): wszystkie od nowa po zmianie zestawienia
    /// (`all`), listy krajów, eQSL albo otwarciu i zamknięciu logu; poza tym tylko dla
    /// nowych spotów. Lista ma najwyżej 1000 spotów.
    fn refresh_spot_marks(&mut self, all: bool) {
        let open = self.core.log.is_some();
        let all = all || std::mem::take(&mut self.marks_stale) || open != self.marks_log_open;
        self.marks_log_open = open;
        if !all && !std::mem::take(&mut self.spots_changed) {
            return;
        }
        if all {
            self.spot_marks.clear();
        }
        let ids: std::collections::HashSet<u64> = self.spots.spots().iter().map(|s| s.id).collect();
        // Emisja albo SOTA uzupełniona z drugiego serwera zmienia oznaczenia (add-cluster-cc11 D7).
        let updated = self.spots.take_updated();
        self.spot_marks.retain(|id, _| ids.contains(id) && !updated.contains(id));
        self.bandmap_hidden.retain(|id| ids.contains(id));
        let default = crate::dxcc_state::DxccState::default();
        let state = self.core.log.as_ref().map_or(&default, |l| &l.dxcc);
        let list = self.dxcc_list().cloned();
        let cty = list.as_deref();
        for s in self.spots.spots() {
            self.spot_marks.entry(s.id).or_insert_with(|| state.spot_marks(cty, s));
        }
    }

    fn on_cluster(&mut self, id: u32, ev: crate::cluster::ClusterEvent) {
        use crate::cluster::ClusterEvent;
        let Some(conn) = self.clusters.get_mut(&id) else { return };
        match ev {
            ClusterEvent::Ready(tx) => conn.cmd = Some(tx),
            ClusterEvent::Status(s) => {
                use crate::cluster::ClusterStatus;
                let server = conn.log_name(self.settings.cluster.server(id));
                match s {
                    ClusterStatus::Connecting if !conn.announced => {
                        conn.announced = true;
                        crate::applog::info("cluster", format!("Connecting to cluster {server}"));
                    }
                    ClusterStatus::Connecting => {}
                    ClusterStatus::Connected => {
                        conn.was_connected = true;
                        conn.fail_logged = false;
                        crate::applog::info("cluster", format!("Connected to cluster {server}"));
                    }
                    ClusterStatus::Disconnected if conn.was_connected => {
                        // Ponowienia po utracie bez kolejnych wpisów, do następnego połączenia.
                        conn.was_connected = false;
                        conn.fail_logged = true;
                        crate::applog::warn("cluster", format!("Lost connection to cluster {server}; retrying"));
                    }
                    ClusterStatus::Disconnected if !conn.fail_logged => {
                        conn.fail_logged = true;
                        crate::applog::warn("cluster", format!("Cannot connect to cluster {server}; retrying"));
                    }
                    ClusterStatus::Disconnected => {}
                }
                conn.status = s;
                conn.logged_in = false;
                conn.format = None;
            }
            ClusterEvent::LoggedIn => conn.logged_in = true,
            ClusterEvent::AcceptsCommands => {
                let Some(server) = self.settings.cluster.server(id) else { return };
                let Some(tx) = &conn.cmd else { return };
                let (name, commands) = (conn.log_name(Some(server)), server.commands());
                let format = server.spot_format;
                if format.command().is_some() {
                    crate::applog::info("cluster", format!("Requested {} spots from cluster {name}", format.name()));
                }
                if !commands.is_empty() {
                    // Sama liczba: w poleceniach może być hasło (add-cluster-cc11 D6).
                    let (count, noun) = (commands.len(), if commands.len() == 1 { "command" } else { "commands" });
                    crate::applog::info("cluster", format!("Sent {count} login {noun} to cluster {name}"));
                }
                // Najpierw format, żeby odpowiedzi na polecenia przyszły już w nim.
                for command in format.command().map(str::to_owned).into_iter().chain(commands) {
                    self.console.push(id, format!("> {command}"));
                    let _ = tx.send(crate::cluster::ClusterCommand::Send(command));
                }
            }
            ClusterEvent::SpotSent(attempt) => self.spot_result(id, attempt, true),
            ClusterEvent::SpotFailed(attempt) => self.spot_result(id, attempt, false),
            ClusterEvent::Received { lines, spots, format } => {
                if let Some(format) = format.filter(|f| conn.format != Some(*f)) {
                    conn.format = Some(format);
                    let name = match format {
                        oxilog_core::spot::SpotFormat::Text => "plain text",
                        oxilog_core::spot::SpotFormat::Cc11 => "CC11",
                        oxilog_core::spot::SpotFormat::Json => "JSON",
                    };
                    let server = conn.log_name(self.settings.cluster.server(id));
                    crate::applog::debug("cluster", format!("Spot format of cluster {server}: {name}"));
                }
                for l in lines {
                    self.console.push(id, l);
                }
                let now = unix_now();
                for mut s in spots {
                    s.sources = vec![oxilog_core::spot::SpotSource::Server(id)];
                    self.spots_changed |= self.spots.add(s, now);
                }
            }
        }
    }

    /// Zdarzenie odbiornika WSJT-X (add-wsjt-x-udp D2, D4, D5).
    fn on_wsjtx(&mut self, ev: crate::wsjtx::WsjtxEvent) {
        use crate::wsjtx::WsjtxEvent;
        match ev {
            WsjtxEvent::Listening(tx) => {
                crate::applog::info("wsjtx", format!("Listening for WSJT-X on UDP port {}", self.settings.wsjtx.port));
                self.wsjtx.cmd = Some(tx);
                self.wsjtx.error = None;
            }
            WsjtxEvent::Failed(e) => {
                crate::applog::error("wsjtx", format!("Cannot open UDP port {} for WSJT-X: {e}", self.settings.wsjtx.port));
                self.wsjtx.cmd = None;
                self.wsjtx.error = Some(e);
            }
            WsjtxEvent::Decode { from, period, call, live, low_confidence, spot } => {
                if let Some(s) = spot {
                    self.spots_changed |= self.spots.add(*s, unix_now());
                }
                if live
                    && !low_confidence
                    && let Some(call) = call
                {
                    let dxcc = self.core.log.as_ref().map(|l| &l.dxcc);
                    let list = self.dxcc_list().cloned();
                    self.wsjtx.offer_highlight(&from, &call, period, dxcc, list.as_deref());
                }
            }
            WsjtxEvent::LoggedAdif { adif, .. } => match &self.core.log {
                // Komunikat przy zamkniętym logu przepada: późniejsze otwarcie go nie zapisze.
                None => self.core.error(tr!("wsjtx-no-log")),
                Some(log) => {
                    let (log_id, profile) = (log.info.log_id, log.session.active_profile());
                    let cty = self.dxcc_list().cloned();
                    // Pogoda kosmiczna w chwili QSO z rekordu; pola podane przez WSJT-X zostają.
                    let record = oxilog_core::adif::parse(adif.as_bytes())
                        .ok()
                        .and_then(|a| a.records.into_iter().next())
                        .and_then(|r| oxilog_core::adif::to_qso(&r).ok());
                    let solar = record
                        .map(|r| self.qso_solar(&r.qso.call, &r.qso_time, r.qso.solar))
                        .unwrap_or_default();
                    self.core.send(Request::SaveLoggedAdif { log_id, profile, adif, cty, solar }, crate::state::Kind::WsjtxSaved);
                }
            },
        }
    }

    /// Łączenie z serwerem; bez znaku logowania odmowa z komunikatem w oknie. Przy zmianie
    /// celu (adres, port, znak) połączenie zaczyna się od nowa.
    fn cluster_connect(&mut self, id: u32) {
        let Some(server) = self.settings.cluster.server(id) else { return };
        let call = self.core.log.as_ref().and_then(|l| l.active_profile()).and_then(|p| p.station.text("station_call").map(str::to_owned));
        match crate::cluster::ClusterTarget::new(server, call.as_deref()) {
            Ok(t) => {
                self.cluster_error = None;
                if self.clusters.get(&id).map(|c| &c.target) != Some(&t) {
                    self.console.push(id, format!("— {}:{} ({})", t.host, t.port, t.login));
                    if let Some(old) = self.clusters.insert(id, crate::cluster::ClusterConn::new(t)) {
                        self.drop_connection(&old);
                    }
                }
                self.console.connected(id);
            }
            Err(_) => {
                let name = server.name.clone();
                self.cluster_disconnect(id);
                let text = tr!("cluster-no-login", server = name);
                crate::applog::warn("cluster", text.clone());
                self.cluster_error = Some(text);
            }
        }
    }

    fn cluster_disconnect(&mut self, id: u32) {
        if let Some(conn) = self.clusters.remove(&id) {
            self.drop_connection(&conn);
            let server = conn.log_name(self.settings.cluster.server(id));
            crate::applog::info("cluster", format!("Disconnected from cluster {server}"));
            if let Some(tx) = conn.cmd {
                let _ = tx.send(crate::cluster::ClusterCommand::Disconnect);
            }
        }
        // Historia i wybór w konsoli zostają (improve-cluster-window, D3).
    }

    /// Zmiana ustawień połączonego serwera: łączymy według nowych.
    fn cluster_settings_changed(&mut self, id: u32) {
        if self.clusters.contains_key(&id) {
            self.cluster_connect(id);
        }
    }

    /// Spot do New QSO i do radia (D5): pola łączności od nowa, fokus w polu znaku.
    fn open_spot(&mut self, id: u64) -> Task<Message> {
        let Some(spot) = self.spots.get(id).cloned() else { return Task::none() };
        self.spot_selected = Some(id);
        self.spot_armed = false;
        let Some(log) = &mut self.core.log else { return Task::none() };
        log.entry.apply_spot(&spot);
        log.contest_rcvd = None;
        self.tune(spot.freq_hz, spot.exact_mode());
        self.focus_entry()
    }

    /// Okno z New QSO na wierzch; kursor stawia w polu znaku `focus_call`.
    fn focus_entry(&mut self) -> Task<Message> {
        self.entry_active = true;
        match self.ws.mode() {
            WindowMode::Multi => window::gain_focus(self.main_id),
            WindowMode::Single => {
                self.ws.open(WindowKind::NewQso);
                Task::none()
            }
        }
    }

    /// New QSO na wierzch z kursorem w polu znaku. Bez `focus_call`, które uzupełniłoby też puste
    /// raporty (widen-contest-shortcuts D5).
    fn focus_call(&mut self) -> Task<Message> {
        Task::batch([self.focus_entry(), operation::focus(CALL_ID)])
    }

    /// Czyści pola łączności razem z grupą odebraną i stawia kursor w polu znaku.
    fn clear_contact(&mut self) {
        if let Some(log) = &mut self.core.log {
            log.entry.clear_contact();
            log.contest_rcvd = None;
        }
    }

    /// Czy w oknie `id` działa teraz grupa skrótów zawodów: skoki po Band Mapie, Alt+Q, Alt+U,
    /// F1–F8 i Esc przerywający CW (widen-contest-shortcuts D1). Ustawienia i Edycja QSO są
    /// wyłączone także jako osobne okna, jak w trybie jednookienkowym, gdzie są dialogami.
    pub(crate) fn contest_keys(&self, id: window::Id) -> bool {
        self.settings.work_mode == WorkMode::Contest
            && self.active_contest.is_some()
            && !matches!(self.os_kind(id), Some(WindowKind::Settings | WindowKind::EditQso))
            && !self.dialog_open()
    }

    /// Częstotliwość wpisana w New QSO.
    fn entry_freq(&self) -> Option<i64> {
        crate::fields::parse_khz(&self.core.log.as_ref()?.entry.freq_khz).ok().flatten()
    }

    /// Skok do następnej stacji z Band Mapy (add-contest-bandmap-jump D1–D3). Punktem wyjścia
    /// jest New QSO, bo odczyt z radia przychodzi z opóźnieniem.
    fn jump_spot(&mut self, up: bool) -> Task<Message> {
        let Some((active, state)) = self.active_contest.as_ref().and_then(|a| Some((a, a.state.as_ref()?))) else { return Task::none() };
        let Some(my_freq) = crate::bandmap::my_freq(self) else { return Task::none() };
        let Some(band) = oxilog_core::band::band_for_freq(my_freq) else { return Task::none() };
        let station = crate::bandmap::next_station(
            self.spots.spots(),
            &self.bandmap_hidden,
            self.settings.band_map_filter(),
            band,
            (self.entry_freq().unwrap_or(my_freq), self.spot_selected.and_then(|id| self.spots.get(id))),
            up,
            |s| state.is_dupe(&active.definition, &s.dx_call, s.band, s.mode.unwrap_or_default()),
        );
        let Some(id) = station.map(|s| s.id) else { return Task::none() };
        self.stop_cw();
        self.set_contest_mode(OperatingMode::SearchAndPounce);
        self.open_spot(id)
    }

    /// Run albo S&P. Wyjście z Run zapamiętuje jego częstotliwość i emisję
    /// (add-contest-bandmap-jump D5), a przejście na Run czyści łączność
    /// (widen-contest-shortcuts D4).
    fn set_contest_mode(&mut self, mode: OperatingMode) {
        let old = std::mem::replace(&mut self.contest_mode, mode);
        if self.active_contest.is_none() || old == mode {
            return;
        }
        if mode == OperatingMode::Run {
            self.clear_contact();
        } else if let Some(freq) = self.entry_freq()
            && let Some(log) = &self.core.log
        {
            self.run_place = Some((freq, log.entry.mode.clone()));
        }
    }

    /// Alt+Q: z S&P do Run z pustym wpisem, na zapamiętane miejsce, jeśli jest. W Run tylko
    /// kursor w polu znaku.
    fn return_to_run(&mut self) -> Task<Message> {
        if self.active_contest.is_none() {
            return Task::none();
        }
        if self.contest_mode != OperatingMode::Run {
            self.stop_cw();
            self.set_contest_mode(OperatingMode::Run);
            if let Some((freq, mode)) = self.run_place.clone() {
                self.tune(freq, Some(&mode).filter(|m| !m.is_empty()).map(String::as_str));
            }
        }
        self.focus_call()
    }

    fn cw_sending(&self) -> bool {
        self.cw_until.is_some_and(|end| end > std::time::Instant::now())
    }

    /// Przerywa nadawany komunikat CW.
    fn stop_cw(&mut self) {
        if self.cw_sending() {
            if let Some(tx) = &self.rig_cmd {
                let _ = tx.send(crate::rig::RigCommand::StopMorse);
            }
            self.cw_until = None;
        }
    }

    fn on_cluster_message(&mut self, message: Message) -> Task<Message> {
        use crate::cluster::BandFilter;
        match message {
            Message::Cluster(id, ev) => self.on_cluster(id, ev),
            Message::ClusterShowWsjtx(on) => self.settings.cluster.show_wsjtx = on,
            Message::Wsjtx(ev) => self.on_wsjtx(ev),
            Message::WsjtxEnabled(on) => {
                if self.settings.wsjtx.enabled && !on {
                    crate::applog::info("wsjtx", "WSJT-X integration disabled");
                }
                self.settings.wsjtx.enabled = on;
                // Wyłączenie zamyka gniazdo; włączenie zaczyna nasłuch od nowa.
                self.wsjtx = Default::default();
            }
            Message::WsjtxPort(v) => {
                if let Some(port) = v.trim().parse::<u16>().ok().filter(|p| *p > 0)
                    && port != self.settings.wsjtx.port
                {
                    self.settings.wsjtx.port = port;
                    self.wsjtx = Default::default();
                }
                self.wsjtx_port_edit = v;
            }
            Message::ClusterToggle(id, true) => self.cluster_connect(id),
            Message::ClusterToggle(id, false) => {
                self.cluster_disconnect(id);
                self.cluster_error = None;
            }
            Message::ClusterTarget(id) => self.console.select(id),
            Message::ClusterInput(v) => self.cluster_input = v,
            Message::ClusterSend => {
                let cmd = self.cluster_input.trim().to_owned();
                let target = self.console.target().and_then(|id| Some((id, self.clusters.get(&id)?.cmd.clone()?)));
                if !cmd.is_empty()
                    && let Some((id, tx)) = target
                {
                    self.console.push(id, format!("> {cmd}"));
                    let _ = tx.send(crate::cluster::ClusterCommand::Send(cmd));
                    self.cluster_input.clear();
                }
            }
            Message::ClusterTick => {
                self.spots_changed |= self.spots.expire(unix_now());
            }
            Message::ClusterFilter(choice) => {
                let c = &mut self.settings.cluster;
                c.band_filter = match choice {
                    ClusterFilterChoice::All => BandFilter::All,
                    ClusterFilterChoice::Current => BandFilter::Current,
                    ClusterFilterChoice::Selected => match &c.band_filter {
                        BandFilter::Selected(s) => BandFilter::Selected(s.clone()),
                        _ => BandFilter::Selected(Default::default()),
                    },
                };
                self.scroll[TableId::Spots as usize] = 0.0;
            }
            Message::ClusterBand(b) => {
                if let BandFilter::Selected(set) = &mut self.settings.cluster.band_filter
                    && !set.remove(b)
                {
                    set.insert(b.to_owned());
                }
            }
            Message::ClusterConsole => self.show_console = !self.show_console,
            Message::SpotClick(id) => {
                self.spot_selected = Some(id);
                self.spot_armed = true;
            }
            Message::SpotOpen(id) => return self.open_spot(id),
            Message::ClusterEdit(id) => {
                self.cluster_edit = Some(id);
                self.cluster_port_edit = self.settings.cluster.server(id).map(|s| s.port.to_string()).unwrap_or_default();
            }
            Message::ClusterAdd => {
                let id = self.settings.cluster.add(tr!("settings-cluster-new"));
                self.cluster_edit = Some(id);
                self.cluster_port_edit = crate::cluster::ClusterServer::default().port.to_string();
            }
            Message::ClusterRemove => {
                if let Some(id) = self.cluster_edit {
                    self.cluster_disconnect(id);
                    self.console.remove(id);
                    let c = &mut self.settings.cluster;
                    let at = c.servers.iter().position(|s| s.id == id).unwrap_or(0);
                    c.servers.retain(|s| s.id != id);
                    // Nowy serwer może dostać ten sam numer (add-cluster-spotting D2).
                    c.spot_server = c.spot_server.filter(|chosen| *chosen != id);
                    self.server_menu = self.server_menu.filter(|(server, _)| *server != id);
                    let next = c.servers.get(at.min(c.servers.len().saturating_sub(1))).map(|s| (s.id, s.port));
                    self.cluster_edit = next.map(|n| n.0);
                    self.cluster_port_edit = next.map(|n| n.1.to_string()).unwrap_or_default();
                }
            }
            Message::ClusterOnStart(v) => {
                if let Some(s) = self.cluster_edit.and_then(|id| self.settings.cluster.server_mut(id)) {
                    s.connect_on_start = v;
                }
            }
            Message::ClusterNoSpots(v) => {
                if let Some(s) = self.cluster_edit.and_then(|id| self.settings.cluster.server_mut(id)) {
                    s.no_spots = v;
                }
            }
            // Nie zmienia celu połączenia: działa od następnego (add-cluster-json D1).
            Message::ClusterFormat(v) => {
                if let Some(s) = self.cluster_edit.and_then(|id| self.settings.cluster.server_mut(id)) {
                    s.spot_format = v;
                }
            }
            Message::ClusterField(f, v) => {
                let Some(id) = self.cluster_edit else { return Task::none() };
                let Some(s) = self.settings.cluster.server_mut(id) else { return Task::none() };
                match f {
                    ServerField::Name => s.name = v,
                    ServerField::Host => s.host = v,
                    ServerField::Login => s.login = v,
                    ServerField::Commands => s.login_commands = v,
                    ServerField::Port => {
                        if let Some(p) = v.trim().parse::<u16>().ok().filter(|p| *p > 0) {
                            s.port = p;
                        }
                        self.cluster_port_edit = v;
                    }
                }
                // Nazwa i polecenia nie zmieniają celu połączenia, pozostałe pola tak.
                if !matches!(f, ServerField::Name | ServerField::Commands) {
                    self.cluster_settings_changed(id);
                }
            }
            _ => {}
        }
        Task::none()
    }

    /// Po zmianie układu ramek przesuwa granice, gdy Mapa ma za mało miejsca
    /// (keep-main-window-size D2). Czeka na ustalony rozmiar okna i pomiar obszaru ramek.
    fn fit_frames(&mut self) {
        if !self.fit_pending || self.settling {
            return;
        }
        let Some(grid) = self.grid_size.filter(|s| s.width > 0.0 && s.height > 0.0) else { return };
        let Some(state) = &mut self.panes else { return };
        self.fit_pending = false;
        self.main_cap = self.main_size;
        let fit = Fit { kind: WindowKind::Map, min: frame_min(WindowKind::Map), frame_min: FRAME_MIN, spacing: FRAME_SPACING };
        let dock = self.ws.dock_mut();
        dock.fit(&fit, vec2(grid.width, grid.height));
        dock.apply_ratios(state);
    }

    /// Minimum okna głównego: w trybie jednookienkowym z ramką Mapy tyle, żeby ramka Mapy
    /// miała swoje minimum przy obecnych proporcjach (rework-map-window D4), ale nie więcej niż
    /// rozmiar okna: system powiększyłby okno do minimum (keep-main-window-size D3).
    fn sync_main_min(&mut self) -> Option<Task<Message>> {
        let frames = self.ws.mode() == WindowMode::Single && self.core.log.is_some() && self.panes.is_some() && !self.settling;
        let mut want = MAIN_MIN;
        if frames {
            let need = self.ws.dock().min_area(frame_min, FRAME_SPACING);
            // Otoczenie ramek: margines obszaru ramek, pasek menu (gdy jest) i pasek stanu. Liczone
            // z wielkości niezależnych od rozmiaru okna, żeby minimum nie zmieniało się w trakcie
            // przeciągania krawędzi okna (każda zmiana minimum w tym czasie daje migotanie).
            let menu = if self.menu_bar { self.menu_bar_h } else { 0.0 };
            let chrome = Size::new(2.0 * FRAMES_PAD, 2.0 * FRAMES_PAD + menu + self.status_bar_h);
            if need.x > 0.0 {
                want = Size::new(want.width.max(need.x + chrome.width), want.height.max(need.y + chrome.height));
            }
        }
        if let Some(m) = self.monitor {
            want = Size::new(want.width.min(m.width), want.height.min(m.height));
        }
        let need = Size::new(want.width.ceil(), want.height.ceil());
        if need != self.main_need {
            self.main_need = need;
            self.main_cap = self.main_size;
        }
        // Rozmiar z chwili zmiany, a nie bieżący, żeby minimum nie zmieniało się w trakcie
        // przeciągania krawędzi okna.
        let within = |need: f32, cap: f32, min: f32| need.min(cap.floor()).max(min);
        let want = Size::new(within(need.width, self.main_cap.width, MAIN_MIN.width.min(need.width)), within(need.height, self.main_cap.height, MAIN_MIN.height.min(need.height)));
        if want == self.main_min {
            return None;
        }
        self.main_min = want;
        Some(window::set_min_size(self.main_id, Some(want)))
    }

    fn clamp_to_monitor(&self, r: Rect) -> Rect {
        match self.monitor {
            Some(m) => clamp_rect(r, Rect::from_min_size(pos2(0.0, 0.0), vec2(m.width, m.height))),
            None => r,
        }
    }

    /// Okna do pokazania: otwarte i, jeśli potrzebują logu, przy otwartym logu.
    fn visible_windows(&self) -> Vec<WindowKind> {
        self.ws.open_windows().filter(|k| !(k.needs_log() && self.core.log.is_none())).collect()
    }

    /// Ramki do pokazania: z drzewa, o ile log jest otwarty.
    fn sync_panes(&mut self) {
        let want = if self.core.log.is_some() { self.ws.dock().panes() } else { Vec::new() };
        let mut have: Vec<WindowKind> = self.panes.iter().flat_map(|s| s.iter().map(|(_, k)| *k)).collect();
        let mut sorted = want.clone();
        sorted.sort();
        have.sort();
        if sorted == have && (self.panes.is_some() || want.is_empty()) {
            return;
        }
        // Lista ramek się zmieniła (otwarcie, zamknięcie, log, tryb): stan budowany od nowa z drzewa.
        self.panes = match (want.is_empty(), self.ws.dock().configuration()) {
            (false, Some(cfg)) => Some(pane_grid::State::with_configuration(cfg)),
            _ => None,
        };
        self.fit_pending = true;
        if self.panes.is_none() {
            // Bez ramek nie ma pomiaru; po ich powrocie okno może mieć inny rozmiar.
            self.grid_size = None;
        }
    }

    /// Po każdej wiadomości: odpowiedzi rdzenia, widoki listy, okna, menu, fokus, zapis.
    fn refresh_duplicate(&mut self) {
        if self.active_contest.is_some() { self.duplicate_key = None; return; }
        let key = self.core.log.as_ref().and_then(|log| {
            let profile = log.session.active_profile()?;
            let entry = &log.entry;
            (!entry.call.is_empty() && !entry.band.is_empty() && !entry.mode.is_empty())
                .then(|| (log.info.log_id, profile, entry.call.clone(), entry.band.clone(), entry.mode.clone()))
        });
        if key == self.duplicate_key {
            return;
        }
        if let Some(log) = &mut self.core.log {
            log.entry.duplicate = false;
        }
        self.duplicate_key = key.clone();
        if let Some((log_id, profile, call, band, mode)) = key {
            self.core.send(Request::CheckDuplicate { call: call.clone(), band: band.clone(), mode: mode.clone() }, Kind::Duplicate(log_id, profile, call, band, mode));
        }
    }

    fn restore_profile(&mut self) {
        if self.core.log_change_pending() || self.contest_pending.is_some() {
            return;
        }
        let Some(log) = self.core.log.as_mut() else { return };
        if !log.profiles_loaded || !std::mem::take(&mut log.restore_profile) {
            return;
        }
        if log.session.active_profile().is_none()
            && let Some(&id) = self.settings.last_profiles.get(&log.info.log_id)
            && log.profiles.iter().any(|profile| profile.id == id)
        {
            self.core.send(Request::SetActiveProfile { id }, Kind::RestoreProfile);
        }
    }

    /// Pusty tekst wyszukiwania modelu radia i znów cała lista.
    fn clear_rig_search(&mut self) {
        self.rig_model_query.clear();
        if let Some(models) = &mut self.rig_models {
            *models = RigModels::new(models.list);
        }
    }

    /// Serwer na karcie Cluster: bez wybranego pierwszy z listy (improve-cluster-and-radio-settings D1).
    fn show_cluster_server(&mut self) {
        let servers = &self.settings.cluster.servers;
        if !servers.iter().any(|s| Some(s.id) == self.cluster_edit) {
            self.cluster_edit = servers.first().map(|s| s.id);
            self.cluster_port_edit = servers.first().map(|s| s.port.to_string()).unwrap_or_default();
        }
    }

    /// Zatwierdzenie pola odstępu odczytu (Enter, inna karta, zamknięcie Ustawień albo programu):
    /// liczba spoza zakresu ustawiana na najmniejszą albo największą wartość, tekst niebędący
    /// liczbą wraca do zapisanej wartości; pole pokazuje zapisaną wartość.
    fn commit_rig_poll(&mut self) {
        if let Some(ms) = crate::rig::RigSettings::poll_from_text(&self.rig_poll_edit) {
            self.settings.rig.poll_ms = ms;
        }
        self.rig_poll_edit = self.settings.rig.poll_ms.to_string();
    }

    // ---- Granice pasm (add-band-segments) ------------------------------------------------------

    /// Teksty wiersza karty Pasma i emisje: wpisane przez użytkownika albo obowiązujące granice.
    pub fn qrg_texts(&self, band: &'static str) -> [String; 4] {
        self.qrg_edit.get(band).cloned().unwrap_or_else(|| {
            let limits = self.spots.plan().get(band).map_or([0; 4], |s| s.values());
            limits.map(|hz| crate::fields::format_khz(Some(hz)))
        })
    }

    /// Numer błędnego pola wiersza i przyczyna błędu.
    pub fn qrg_error(&self, band: &'static str) -> Option<(usize, String)> {
        parse_limits(band, self.qrg_edit.get(band)?).err()
    }

    /// Czy jest co przywracać: zmienione granice albo niepoprawny wpis.
    pub fn qrg_changed(&self) -> bool {
        !self.settings.band_limits.is_empty() || self.qrg_edit.keys().any(|band| self.qrg_error(band).is_some())
    }

    /// Granice z ustawień do listy spotów. Oznaczenia nowości zależą od emisji spotu.
    fn apply_band_plan(&mut self) {
        if self.spots.set_plan(self.settings.band_plan()) {
            self.marks_stale = true;
        }
    }

    /// Koniec programu: zamknięcie okna głównego albo polecenie Zakończ.
    fn quit(&mut self) -> Task<Message> {
        self.stop_sharing();
        if let Some(log) = &self.core.log {
            pg_app::log_closed(&log.info.location);
        }
        crate::applog::info("app", "Closing OxiLog");
        self.commit_rig_poll();
        self.leave_qrg();
        self.save_if_changed();
        self.qsl.file.remove();
        iced::exit()
    }

    /// Koniec pracy na karcie Pasma i emisje: niedokończone wpisy przepadają, a zmienione pasma trafiają
    /// do Dziennika, po jednym wpisie (D11).
    fn leave_qrg(&mut self) {
        self.qrg_edit.clear();
        let plan = self.settings.band_plan();
        for ((band, now), (_, before)) in plan.iter().zip(self.qrg_logged.iter()) {
            if now != before {
                let values = now.values().map(|hz| crate::fields::format_khz(Some(hz))).join(" / ");
                crate::applog::info("settings", format!("Band limits changed: {band} {values} kHz"));
            }
        }
        self.qrg_logged = plan;
    }

    /// Radio do wpisów Dziennika: `rigctld host:port` albo opis połączenia bezpośredniego.
    fn rig_target(&self) -> String {
        let rig = &self.settings.rig;
        match rig.connection {
            crate::rig::RigConnection::Rigctld => format!("rigctld {}:{}", rig.host, rig.port),
            crate::rig::RigConnection::Direct => crate::hamlib::describe_rig(rig.model, &rig.device),
        }
    }

    /// Źródło listy krajów dla bieżącego trybu: Big CTY w Standard, CTY w Contest.
    pub(crate) fn dxcc_source(&self) -> crate::cty::Source {
        crate::cty::Source::for_mode(self.settings.work_mode)
    }

    /// Lista krajów bieżącego trybu; `None`, gdy tej listy brakuje (bez zastępowania drugą).
    pub(crate) fn dxcc_list(&self) -> Option<&std::sync::Arc<oxilog_core::dxcc::CtyList>> {
        match self.dxcc_source() {
            crate::cty::Source::Cty => self.cty.as_ref(),
            crate::cty::Source::BigCty => self.big_cty.as_ref(),
        }
    }

    /// Po zmianie trybu, skądkolwiek przyszła: jeden wpis INFO o zmianie źródła i nowe
    /// oznaczenia spotów. Odświeżenie tej samej listy nie zmienia źródła.
    fn check_dxcc_source(&mut self) {
        let now = self.dxcc_source();
        let before = std::mem::replace(&mut self.dxcc_source_seen, now);
        if before == now {
            return;
        }
        self.marks_stale = true;
        let mode = match self.settings.work_mode {
            WorkMode::Standard => "Standard",
            WorkMode::Contest => "Contest",
        };
        let text = if self.dxcc_list().is_some() {
            format!("DXCC source: {} → {} ({mode} mode)", before.name(), now.name())
        } else {
            format!("DXCC source: {} → {} ({mode} mode); the {} list is not available", before.name(), now.name(), now.name())
        };
        crate::applog::info("dxcc", text);
        self.dxcc_source_changes += 1;
    }

    /// Etykieta źródła w oknie DXCC i to, czy lista jest dostępna.
    pub(crate) fn dxcc_source_text(&self) -> (String, bool) {
        let source = self.dxcc_source().name();
        match self.dxcc_list() {
            Some(_) => (tr!("dxcc-source", source = source), true),
            None => (tr!("dxcc-source-missing", source = source), false),
        }
    }

    /// Sprawdzenie przed działaniem serwisu (D1): odmowa trafia na pasek stanu i do Dziennika
    /// bez zmiany stanu serwisu; zgoda ustawia stan „w toku”.
    fn service_start(&mut self, id: crate::services::ServiceId) -> Option<crate::services::Account> {
        use crate::services::{ServiceState, guard};
        let account = self.account(id);
        let state = self.services.state(id, &account.config);
        if let Err(e) = guard(self.settings.internet, &account.config, state) {
            let text = tr!("service-failed", service = id.name(), reason = e.reason());
            crate::applog::error("services", text.clone());
            self.core.status = Some((text, true));
            return None;
        }
        self.services.set(id, ServiceState::Busy);
        Some(account)
    }

    /// Polecenie „Wyślij oczekujące”: najpierw wybór QSO w rdzeniu (spec „Wysyłka
    /// oczekujących QSO”); bez protokołu wysyłki polecenie nic nie robi.
    fn service_upload(&mut self, id: crate::services::ServiceId) {
        if self.account(id).upload.is_none() {
            return;
        }
        let Some(account) = self.service_start(id) else { return };
        let Some((service, _)) = account.upload else { return };
        self.core.send(
            Request::PendingUploads { key: id.key().to_owned(), service, station_call: account.station_call },
            Kind::Service(id),
        );
    }

    /// Polecenie „Pobierz potwierdzenia”: najpierw data ostatniego pobrania z logu.
    fn service_download(&mut self, id: crate::services::ServiceId) {
        if self.account(id).confirmations.is_none() || self.service_start(id).is_none() {
            return;
        }
        self.core.send(Request::LastDownload { key: id.key().to_owned() }, Kind::Service(id));
    }

    /// Znaki stacji występujące w QSO logu, wielkimi literami (add-clublog-oqrs D2).
    fn station_calls(&self) -> Vec<String> {
        let rows = self.core.log.iter().flat_map(|l| &l.rows);
        let calls: std::collections::BTreeSet<String> =
            rows.filter_map(|r| r.station.text("station_call")).map(|c| c.trim().to_uppercase()).filter(|c| !c.is_empty()).collect();
        calls.into_iter().collect()
    }

    /// Polecenie „Pobierz zamówienia OQRS z Club Log”.
    fn download_orders(&mut self) -> Task<Message> {
        use crate::services::{Action, ServiceId, start_entry};
        let Some(log) = self.core.log.as_ref().map(|l| l.info.log_id) else { return Task::none() };
        if self.service_start(ServiceId::ClubLog).is_none() {
            return Task::none();
        }
        crate::services::log(&[start_entry(ServiceId::ClubLog, &Action::Orders)]);
        let download = crate::clublog::download_orders(&self.settings.services.clublog, self.station_calls());
        Task::perform(download, move |r| Message::OrdersDownloaded(log, r))
    }

    /// Pobrane zamówienia: oznaczenie kart w logu, dla którego były pobrane.
    fn orders_downloaded(&mut self, log: Uuid, result: Result<crate::clublog::Orders, crate::services::ServiceError>) {
        use crate::services::{ServiceError, ServiceId};
        match result {
            Ok(mut orders) if self.core.log.as_ref().is_some_and(|l| l.info.log_id == log) => {
                let records = std::mem::take(&mut orders.records);
                self.services.orders = orders;
                self.core.send(Request::ApplyCardOrders { orders: records }, Kind::Service(ServiceId::ClubLog));
            }
            Ok(_) => self.service_done(ServiceId::ClubLog, Err(ServiceError::Protocol(tr!("service-orders-log-closed")))),
            Err(e) => self.service_done(ServiceId::ClubLog, Err(e)),
        }
    }

    /// Oznaczone zamówienia: raport i odświeżona lista QSO (add-clublog-oqrs D6).
    fn orders_applied(&mut self, r: &oxilog_core::qsl::CardOrderReport) {
        use crate::services::{Outcome, ServiceId};
        let fetched = std::mem::take(&mut self.services.orders);
        let orders = r.orders + fetched.other_call;
        let mut lines = vec![
            tr!("report-orders-records", count = orders),
            tr!("report-orders-marked", count = r.marked),
            tr!("report-orders-unchanged", count = r.unchanged),
            tr!("report-orders-other-call", count = fetched.other_call),
            tr!("report-orders-unmatched", count = r.unmatched.len()),
        ];
        if !fetched.not_on_account.is_empty() {
            lines.push(tr!("report-orders-not-on-account", calls = fetched.not_on_account.join(", ")));
        }
        if let Some(log) = &mut self.core.log {
            log.show_report(tr!("report-orders-title"), lines, crate::state::qsl_problems(&r.unmatched));
        }
        if r.marked > 0 {
            self.core.send(Request::ListQsoRows, Kind::Load);
        }
        self.service_done(ServiceId::ClubLog, Ok(Outcome::Orders { orders, marked: r.marked }));
    }

    /// Koniec działania serwisu: stan po wyniku, wpisy Dziennika i pasek stanu (`on_result`).
    fn service_done(&mut self, id: crate::services::ServiceId, result: Result<crate::services::Outcome, crate::services::ServiceError>) {
        self.services.uploading.remove(&id);
        let done = crate::services::on_result(id, &result, oxilog_core::time::parse_utc(&oxilog_core::time::now_utc()).unwrap_or_default());
        crate::services::log(&done.entries);
        self.services.set(id, done.state);
        self.core.status = Some(done.status);
    }

    /// Krok działania serwisu po odpowiedzi rdzenia.
    fn service_event(&mut self, event: crate::services::ServiceEvent) -> Task<Message> {
        use crate::services::{Action, ServiceEvent, ServiceState, start_entry};
        match event {
            ServiceEvent::Pending(id, pending) => {
                let uploader = self.account(id).upload.map(|(_, u)| u);
                let Some(uploader) = uploader else {
                    self.services.set(id, ServiceState::Ready);
                    return Task::none();
                };
                if pending.qsos.is_empty() {
                    // Spec „Nic do wysłania”: tylko pasek stanu, bez łączenia z serwisem.
                    self.services.set(id, ServiceState::Ready);
                    self.core.info(tr!("service-nothing-to-upload", service = id.name(), skipped = pending.other_station));
                    return Task::none();
                }
                crate::services::log(&[start_entry(id, &Action::Upload { qsos: pending.qsos.len() })]);
                let qsos = pending.qsos.clone();
                self.services.uploading.insert(id, pending);
                Task::perform(uploader.upload(qsos), move |r| Message::ServiceUploaded(id, r))
            }
            ServiceEvent::LastDownload(id, since) => {
                let Some(source) = self.account(id).confirmations else {
                    self.services.set(id, ServiceState::Ready);
                    return Task::none();
                };
                crate::services::log(&[start_entry(id, &Action::Download)]);
                Task::perform(source.download(since), move |r| Message::ServiceDownloaded(id, r))
            }
            ServiceEvent::Downloaded(id, report) => {
                self.service_done(id, Ok(crate::services::download_outcome(&report)));
                Task::none()
            }
            ServiceEvent::Orders(report) => {
                self.orders_applied(&report);
                Task::none()
            }
            ServiceEvent::Failed(id, reason) => {
                self.service_done(id, Err(crate::services::ServiceError::Protocol(reason)));
                Task::none()
            }
        }
    }

    /// Odpowiedź serwisu na wysyłkę: przyjęte i już obecne QSO dostają „wysłane” z dzisiejszą
    /// datą UTC, odrzucone zachowują stan; raport w oknie, WARN dla każdego odrzuconego.
    fn service_uploaded(
        &mut self,
        id: crate::services::ServiceId,
        result: Result<crate::services::UploadOutcome, crate::services::ServiceError>,
    ) {
        let pending = self.services.uploading.remove(&id).unwrap_or_default();
        let outcome = match result {
            Ok(outcome) => outcome,
            Err(e) => return self.service_done(id, Err(e)),
        };
        let (report, uploaded) = crate::services::upload_report(&pending, &outcome);
        if let Some((service, _)) = self.account(id).upload
            && !uploaded.is_empty()
        {
            self.core.send(Request::MarkUploaded { service, ids: uploaded, date: oxilog_core::time::today_adif() }, Kind::Load);
            // Stany wysłania w kolumnach; rdzeń wykonuje polecenia po kolei.
            self.core.send(Request::ListQsoRows, Kind::Load);
        }
        crate::services::log(&report.warnings(id));
        if let Some(log) = &mut self.core.log {
            log.show_report(tr!("report-upload-title", service = id.name()), report.lines(), Vec::new());
        }
        // Przerwana wysyłka (D4): przyjęte QSO są już oznaczone, a błąd kończy działanie tak jak
        // błąd całej wysyłki (`AuthRejected` blokuje serwis).
        match outcome.interrupted {
            Some(e) => self.service_done(id, Err(e)),
            None => self.service_done(id, Ok(report.outcome())),
        }
    }

    /// Polecenia serwisów w menu QSL i Synchronizacja dla bieżącego stanu (menu w oknie i menu macOS).
    pub(crate) fn service_menu(&self) -> Vec<crate::services::MenuCommand> {
        crate::services::menu_commands(&crate::services::accounts(&self.settings, self.tqsl.as_deref()), &self.services, self.core.log.is_some() && !self.offline())
    }

    /// Pierwszy widoczny wiersz przewiniętej tabeli i jego miejsce; na początku listy `None`,
    /// żeby nowe QSO były widoczne.
    fn first_visible(&self, table: TableId) -> Option<(Uuid, usize)> {
        let log = self.core.log.as_ref()?;
        let view = if table == TableId::Log { &log.view } else { &log.award.view };
        let n = (self.scroll[table as usize] / crate::table::ROW_H) as usize;
        let row = view.get(n).filter(|_| n > 0)?;
        Some((log.rows.get(*row)?.id, n))
    }

    fn after_update(&mut self) -> Task<Message> {
        self.sync_update_window();
        let mut tasks = Vec::new();
        let mut fx = Effects::default();
        let anchors = [TableId::Log, TableId::Award].map(|t| (t, self.first_visible(t)));
        self.core.poll(&mut fx);
        for (log_id, profile) in std::mem::take(&mut fx.profile_changes) {
            if let Some(id) = profile {
                self.settings.last_profiles.insert(log_id, id);
            } else {
                self.settings.last_profiles.remove(&log_id);
            }
        }
        if fx.opened || self.core.log.is_none() {
            self.sync_log_closed();
        }
        for (job, result) in std::mem::take(&mut fx.sync) {
            self.sync_reply(job, result);
        }
        self.update_contest(&mut fx);
        for event in std::mem::take(&mut fx.service) {
            tasks.push(self.service_event(event));
        }
        self.check_dxcc_source();
        self.restore_profile();
        if fx.dxcc_changed || fx.opened { self.duplicate_key = None; }
        self.refresh_duplicate();
        if self.settings.work_mode == WorkMode::Contest
            && let Some(log) = &mut self.core.log
            && log.entry.focus_call
        {
            log.entry.default_reports();
        }
        for outcome in std::mem::take(&mut fx.postgres) {
            self.pg_outcome(outcome);
        }
        if fx.opened {
            self.settings.last_log = self.core.last_log.clone();
            self.settings.last_backend = self.core.log.as_ref().map(|l| l.info.backend).unwrap_or_default();
            self.scroll = [0.0; 4];
        }
        if fx.close_edit {
            self.ws.close(WindowKind::EditQso);
        }
        // Podmiot należy do logu, z którego go wybrano.
        if fx.opened || self.core.log.is_none() {
            self.ws.close(WindowKind::AwardContacts);
        }
        if let Some(result) = fx.cards_marked.take() {
            self.cards_marked(result);
        }
        self.sync_qsl_print(fx.opened);
        self.refresh_spot_marks(fx.dxcc_changed || fx.opened);
        if self.bandmap_menu.is_some() && !self.band_map_has_scale() {
            self.bandmap_menu = None;
        }
        if fx.opened || self.core.log.is_none() || self.column_menu.is_some_and(|m| !self.ws.is_open(m.table.window())) {
            self.column_menu = None;
        }
        if fx.opened || self.core.log.is_none() || !self.ws.is_open(WindowKind::Cluster) {
            self.cluster_menu = None;
            self.server_menu = None;
        }
        // Przerwane przeciąganie nie zmienia szerokości (resize-qso-table-columns D5).
        let contest = self.core.log.as_ref().map(|log| log.contest_profile.is_some());
        if fx.opened || self.column_drag.as_ref().is_some_and(|d| !self.ws.is_open(d.table.window()) || contest != Some(d.contest)) {
            self.column_drag = None;
        }
        #[cfg(target_os = "macos")]
        crate::run_keys::set_active(self.focused.is_some_and(|id| self.contest_keys(id)));
        if fx.show_profiles_tab {
            tasks.push(self.show_profiles_tab());
        }
        self.fill_profiles_tab();
        // Łączenie z clusterem przy starcie, gdy log jest otwarty (znak z aktywnego profilu).
        if !self.cluster_autostart_done
            && self.core.log.as_ref().is_some_and(|log| !log.restore_profile)
            && !self.core.profile_restore_pending()
        {
            self.cluster_autostart_done = true;
            let ids: Vec<u32> = self.settings.cluster.servers.iter().filter(|s| s.connect_on_start).map(|s| s.id).collect();
            for id in ids {
                self.cluster_connect(id);
            }
        }
        if let Some(log) = &mut self.core.log {
            log.refresh_views(self.ws.is_open(WindowKind::AwardContacts));
            if fx.keep_scroll && !fx.opened {
                for (table, anchor) in anchors {
                    let Some((id, old)) = anchor else { continue };
                    let view = if table == TableId::Log { &log.view } else { &log.award.view };
                    let Some(new) = view.iter().position(|&i| log.rows[i].id == id).filter(|new| *new != old) else { continue };
                    let y = (self.scroll[table as usize] + (new as f32 - old as f32) * crate::table::ROW_H).max(0.0);
                    self.scroll[table as usize] = y;
                    tasks.push(operation::scroll_to(table.scroll_id(), iced::widget::scrollable::AbsoluteOffset { x: None, y: Some(y) }));
                }
            }
            if log.edit.is_none() {
                self.ws.close(WindowKind::EditQso);
            }
            // Przy otwartym oknie Spot kursor pola znaku czeka na jego zamknięcie.
            if !log.session.operator_pending() && log.spot.is_none() && std::mem::take(&mut log.entry.focus_call) {
                tasks.push(operation::focus(CALL_ID));
            }
        }
        tasks.push(self.main_dialog_focus());

        // Zmiana trybu pracy, skądkolwiek przyszła: układ okien tego trybu (work-mode-layouts D3).
        if self.ws.work_mode() != self.settings.work_mode {
            self.ws.set_work_mode(self.settings.work_mode);
            self.panes = None;
        }

        // Okno główne po przełączeniu trybu: rozmiar i położenie zapisane dla nowego trybu (D4).
        if let Some(saved) = self.ws.take_main_restore() {
            let size = saved.map_or_else(|| self.ws.mode().default_main_size(), |r| r.size());
            self.settling = true;
            tasks.push(after(SETTLE, Message::Settled));
            if let Some(r) = saved {
                let r = self.clamp_to_monitor(r);
                tasks.push(window::move_to(self.main_id, Point::new(r.min.x, r.min.y)));
            }
            // Minimum poprzedniego układu mogłoby nie pozwolić na mniejsze okno, więc znika pierwsze.
            let resize = window::resize(self.main_id, to_size(size));
            tasks.push(match self.sync_main_min() {
                Some(min) => min.chain(resize),
                None => resize,
            });
        }

        // Okna systemowe: w trybie wielookienkowym wszystkie poza New QSO, w jednookienkowym
        // tylko okna zawsze osobne (Dziennik, add-app-log D6); reszta to ramki i okna dialogowe.
        let want: Vec<WindowKind> = match self.ws.mode() {
            WindowMode::Single => {
                self.sync_panes();
                self.fit_frames();
                self.visible_windows().into_iter().filter(|k| k.own_window()).collect()
            }
            WindowMode::Multi => {
                self.grid_size = None;
                self.visible_windows().into_iter().filter(|k| *k != WindowKind::NewQso).collect()
            }
        };
        let gone: Vec<WindowKind> = self.os_windows.keys().filter(|k| !want.contains(k)).copied().collect();
        for k in gone {
            if let Some(id) = self.os_windows.remove(&k) {
                tasks.push(window::close(id));
            }
            self.os_geom.remove(&k);
        }
        for k in want {
            if self.os_windows.contains_key(&k) {
                continue;
            }
            let fixed_size = (k == WindowKind::About).then(|| k.default_size());
            let saved = self.ws.restore_rect(k).map(|r| {
                let rect = fixed_size.map_or(r, |size| Rect::from_min_size(r.min, size));
                self.clamp_to_monitor(rect)
            });
            let size = to_size(fixed_size.unwrap_or_else(|| saved.map_or_else(|| k.default_size(), |r| r.size())));
            // Ustawienia zmieniają rozmiar, ale bez minimalizacji i powiększania. Iced łączy powiększanie
            // ze zmianą rozmiaru, więc ta włącza się po otwarciu (macOS włącza wtedy też powiększanie).
            let plain = k == WindowKind::Settings;
            let (id, open) = window::open(window::Settings {
                size,
                minimizable: !plain,
                position: saved.map_or(window::Position::Default, |r| window::Position::Specific(Point::new(r.min.x, r.min.y))),
                min_size: Some(fixed_size.map_or_else(|| os_window_min(k), to_size)),
                max_size: fixed_size.map(to_size),
                resizable: fixed_size.is_none() && !plain,
                exit_on_close_request: false,
                icon: crate::icon::window_icon(),
                ..window::Settings::default()
            });
            self.os_windows.insert(k, id);
            tasks.push(if plain { open.then(|id| window::set_resizable(id, true)) } else { open.discard() });
        }

        tasks.push(self.sync_dialog_window());
        tasks.push(self.focus_macro());

        if let Some(t) = self.sync_main_min() {
            tasks.push(t);
        }

        #[cfg(target_os = "macos")]
        let (services, online) = (self.service_menu(), !self.offline());
        #[cfg(target_os = "macos")]
        if let Some(menu) = &mut self.menu {
            let open = WindowKind::MENU.iter().map(|k| self.ws.is_open(*k)).collect();
            let app_log = self.ws.is_open(WindowKind::AppLog);
            menu.update(crate::menu_macos::MenuState {
                has_log: self.core.log.is_some(),
                online,
                sharing: self.sync.share.is_some(),
                mode: self.ws.mode(),
                open,
                app_log,
                theme: self.settings.theme,
                internet: self.settings.internet,
                services,
            });
        }

        // Zapis ustawień z opóźnieniem (D5).
        if !self.save_pending && self.saved.as_ref() != Some(&self.snapshot()) {
            self.save_pending = true;
            tasks.push(after(SAVE_DELAY, Message::SaveNow));
        }
        Task::batch(tasks)
    }

    /// Callbooki do sprawdzenia znaku, w kolejności QRZ.com, HamQTH: tylko te, które przechodzą
    /// `services::guard` (internet, przełącznik, stan, hasło).
    fn callbook_sources(&self) -> Vec<crate::callbook::Source> {
        use crate::services::{ServiceId, guard};
        ServiceId::ALL
            .iter()
            .filter(|id| id.is_callbook())
            .filter_map(|&id| {
                let cfg = self.account(id).config;
                if let Err(why) = guard(self.settings.internet, &cfg, self.services.state(id, &cfg)) {
                    if cfg.enabled {
                        crate::services::log(&[crate::callbook::skipped_entry(id, &why)]);
                    }
                    return None;
                }
                let login = id.login(&self.settings)?;
                let credentials = crate::callbook::Credentials { login: login.login.clone(), password: login.password.clone() };
                Some(crate::callbook::Source { provider: self.callbook.provider(id)?, credentials })
            })
            .collect()
    }

    /// Wyjście z niepustego pola znaku w układzie Standard: sprawdzenie w tle (spec „Sprawdzenie
    /// znaku po wyjściu z pola”), najpierw w pamięci podręcznej.
    fn call_blur(&mut self) -> Task<Message> {
        let Some((call, generation, run)) = self.callbook_request() else { return Task::none() };
        Task::perform(run, move |resolution| Message::CallbookResult { call: call.clone(), generation, resolution })
    }

    /// Zapytanie do callbooków dla bieżącego znaku: `(znak, generacja, zapytanie)`; `None`,
    /// gdy nie trzeba pytać (Contest, pusty znak, już sprawdzony, wynik w pamięci podręcznej,
    /// brak dostępnego callbooka).
    pub(crate) fn callbook_request(
        &mut self,
    ) -> Option<(String, u64, impl std::future::Future<Output = crate::callbook::Resolution> + Send + 'static)> {
        if self.settings.work_mode != WorkMode::Standard {
            return None;
        }
        let log = self.core.log.as_mut()?;
        let call = log.entry.call.trim().to_uppercase();
        if call.is_empty() || log.entry.looked_up {
            return None;
        }
        log.entry.looked_up = true;
        let generation = log.entry.generation;
        if let Some(hit) = self.callbook.cache.get(&call).cloned() {
            crate::services::log(&[crate::callbook::cache_entry(&call, &hit)]);
            if let Some(d) = hit {
                let fill = log.entry.fill_from_callbook(&d);
                crate::services::log(&[crate::callbook::fill_entry(&call, &fill)]);
            }
            return None;
        }
        let sources = self.callbook_sources();
        if sources.is_empty() {
            return None;
        }
        let run = crate::callbook::resolve(call.clone(), sources, self.callbook.sessions.clone());
        Some((call, generation, run))
    }

    /// Wynik callbooka: odrzucone hasła wstrzymują serwis, wynik bez błędu trafia do pamięci
    /// podręcznej, a formularz jest uzupełniany tylko dla tej samej generacji i znaku.
    fn callbook_result(&mut self, call: String, generation: u64, r: crate::callbook::Resolution) {
        crate::services::log(&crate::callbook::resolution_entries(&call, &r));
        let now = oxilog_core::time::parse_utc(&oxilog_core::time::now_utc()).unwrap_or_default();
        for a in &r.attempts {
            if a.result == Err(crate::services::ServiceError::AuthRejected) {
                self.services.set(a.service, crate::services::ServiceState::AuthRejected { at: now });
            }
        }
        if let Ok(data) = &r.data {
            self.callbook.cache.insert(call.clone(), data.clone());
        }
        let Some(log) = &mut self.core.log else { return };
        let e = &mut log.entry;
        if e.generation != generation || e.call.trim().to_uppercase() != call {
            if matches!(r.data, Ok(Some(_))) {
                crate::services::log(&[crate::callbook::stale_entry(&call, generation, e.generation)]);
            }
            return;
        }
        if let Ok(Some(d)) = &r.data {
            let fill = e.fill_from_callbook(d);
            crate::services::log(&[crate::callbook::fill_entry(&call, &fill)]);
        }
    }

    /// Konto serwisu z ustawień i ostatniego sprawdzenia TQSL.
    pub fn account(&self, id: crate::services::ServiceId) -> crate::services::Account {
        id.account_with(&self.settings, self.tqsl.as_deref())
    }

    /// Zadanie sprawdzenia TQSL dla bieżącego pola „Katalog TQSL” (blokujące).
    pub fn tqsl_job(&self) -> impl FnOnce() -> crate::lotw::TqslProbe + Send + 'static {
        let env = self.tqsl_env.clone();
        let dir = self.settings.services.lotw.tqsl_dir.clone();
        move || crate::lotw::probe(&env, dir)
    }

    /// Sprawdza TQSL w tle (ładowanie biblioteki albo `tqsl -v` może chwilę trwać).
    fn refresh_tqsl(&self) -> Task<Message> {
        let job = self.tqsl_job();
        let dir = self.settings.services.lotw.tqsl_dir.clone();
        Task::perform(async move { tokio::task::spawn_blocking(job).await }, move |r| match r {
            Ok(probe) => Message::TqslProbed(Arc::new(probe)),
            Err(e) => Message::TqslProbed(Arc::new(crate::lotw::TqslProbe::failed(dir.clone(), format!("TQSL check failed: {e}")))),
        })
    }

    /// Wynik sprawdzenia TQSL; starszy wynik (dla innego katalogu) jest pomijany. Znak stacji
    /// konta idzie za certyfikatem wybranej lokalizacji.
    fn tqsl_probed(&mut self, probe: Arc<crate::lotw::TqslProbe>) {
        if probe.dir != self.settings.services.lotw.tqsl_dir {
            return;
        }
        // Stan TQSL do Dziennika przy pierwszym sprawdzeniu w sesji i przy każdej zmianie.
        let entries = probe.log_entries();
        let texts: Vec<String> = entries.iter().map(|e| e.text.clone()).collect();
        if texts != self.tqsl_logged {
            crate::services::log(&entries);
            self.tqsl_logged = texts;
        }
        self.tqsl = Some(probe);
    }

    /// Zmiana pola sekcji LoTW działa od razu; zmiana katalogu TQSL sprawdza TQSL od nowa.
    fn edit_lotw(&mut self, edit: crate::state::LotwEdit) -> Task<Message> {
        use crate::state::LotwEdit;
        let lotw = &mut self.settings.services.lotw;
        match edit {
            LotwEdit::KeyPassword(v) => lotw.key_password = v,
            LotwEdit::PickTqslDir => {
                let mut dialog = rfd::AsyncFileDialog::new();
                if let Some(d) = &lotw.tqsl_dir {
                    dialog = dialog.set_directory(d);
                }
                let dialog = dialog.pick_folder();
                return Task::perform(async move { dialog.await.map(|h| h.path().to_owned()) }, |dir| match dir {
                    Some(d) => Message::LotwEdit(LotwEdit::TqslDir(Some(d))),
                    None => Message::Wake,
                });
            }
            LotwEdit::TqslDir(dir) => {
                if lotw.tqsl_dir == dir {
                    return Task::none();
                }
                lotw.tqsl_dir = dir;
                self.tqsl = None;
                return self.refresh_tqsl();
            }
        }
        Task::none()
    }

    /// Zmiana konta Club Log działa od razu, tak jak u callbooków; włączenie i wyłączenie
    /// trafia do Dziennika (wpis tylko do Dziennika, po angielsku).
    fn edit_clublog(&mut self, edit: crate::state::ClubLogEdit) {
        use crate::state::ClubLogEdit;
        let c = &mut self.settings.services.clublog;
        match edit {
            ClubLogEdit::Enabled(on) => {
                if c.enabled == on {
                    return;
                }
                c.enabled = on;
                crate::applog::info("services", format!("Club Log: service {}", if on { "enabled" } else { "disabled" }));
            }
            ClubLogEdit::Token(v) => c.token = v,
        }
        let id = crate::services::ServiceId::ClubLog;
        let cfg = self.account(id).config;
        let state = crate::services::settings_changed(self.services.state(id, &cfg), cfg.enabled);
        self.services.set(id, state);
    }

    /// Zmiana na karcie Serwisy działa od razu: nowy stan serwisu (zmiana danych logowania
    /// czyści odrzucenie), a włączenie i wyłączenie trafia do Dziennika. Zapis ustawień robi
    /// `after_update`.
    fn edit_service_login(&mut self, id: crate::services::ServiceId, edit: crate::state::LoginEdit) {
        use crate::state::LoginEdit;
        let Some(login) = id.login_mut(&mut self.settings) else { return };
        match edit {
            LoginEdit::Enabled(on) => {
                if login.enabled == on {
                    return;
                }
                login.enabled = on;
                crate::applog::info("services", format!("{}: service {}", id.name(), if on { "enabled" } else { "disabled" }));
            }
            LoginEdit::Login(v) => login.login = v,
            LoginEdit::Password(v) => login.password = v,
        }
        let enabled = login.enabled;
        if id.is_callbook() {
            self.callbook.reset();
        }
        let cfg = self.account(id).config;
        let state = crate::services::settings_changed(self.services.state(id, &cfg), enabled);
        self.services.set(id, state);
    }

    /// Ustawienia razem z bieżącym układem okien.
    fn snapshot(&self) -> Settings {
        let mut s = self.settings.clone();
        self.ws.save_into(&mut s);
        s
    }

    fn save_if_changed(&mut self) {
        let s = self.snapshot();
        if self.saved.as_ref() != Some(&s) {
            if let Err(e) = crate::store::save(&s) {
                self.core.error(tr!("settings-save-failed", error = e.to_string()));
            }
            self.saved = Some(s);
        }
    }

    pub fn station_name_error(&self) -> Option<String> {
        validate_station_name(&self.station_name_edit)
            .is_err()
            .then(|| tr!("settings-station-name-too-long", max = STATION_NAME_MAX))
    }
}

/// Granice pasma z tekstów wiersza karty Pasma i emisje; błąd podaje numer pola i przyczynę.
fn parse_limits(band: &str, row: &[String; 4]) -> Result<Segments, (usize, String)> {
    let mut values = [0; 4];
    for (i, (value, text)) in values.iter_mut().zip(row).enumerate() {
        *value = crate::fields::parse_khz(text).ok().flatten().ok_or_else(|| (i, tr!("qrg-error-number", band = band)))?;
    }
    let limits = Segments::from(values);
    limits.check(band).map_err(|(i, e)| {
        let khz = |hz| crate::fields::format_khz(Some(hz));
        let (lo, hi) = oxilog_core::band::band_edges(band).unwrap_or_default();
        let text = match e {
            LimitError::OutOfBand => tr!("qrg-error-band", band = band, from = khz(lo), to = khz(hi)),
            LimitError::Order => tr!("qrg-error-order", band = band),
        };
        (i, text)
    })?;
    Ok(limits)
}

pub fn unix_now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// Obecna proporcja podziału `split` w drzewie `pane_grid`.
fn split_ratio(node: &pane_grid::Node, split: pane_grid::Split) -> Option<f32> {
    match node {
        pane_grid::Node::Split { id, ratio, .. } if *id == split => Some(*ratio),
        pane_grid::Node::Split { a, b, .. } => split_ratio(a, split).or_else(|| split_ratio(b, split)),
        pane_grid::Node::Pane(_) => None,
    }
}

/// Wpis DEBUG o pogodzie kosmicznej dopisanej do QSO, po angielsku, z nazwami pól ADIF:
/// wartości (z rekordu oznaczone „(record)”) i pola pominięte.
fn solar_debug_text(call: &str, time: &str, given: SolarIndices, out: SolarIndices) -> String {
    let (mut values, mut skipped) = (Vec::new(), Vec::new());
    for ((_, name, value, _), (.., from_record, _)) in out.fields().into_iter().zip(given.fields()) {
        match (value, from_record) {
            (Some(v), Some(_)) => values.push(format!("{name}={v} (record)")),
            (Some(v), None) => values.push(format!("{name}={v}")),
            (None, _) => skipped.push(name),
        }
    }
    let mut text = format!("Space weather for QSO with {call} {time}: ");
    text.push_str(&if values.is_empty() { "none".to_owned() } else { values.join(", ") });
    if !skipped.is_empty() {
        text.push_str(&format!("; skipped {}", skipped.join(", ")));
    }
    text
}

#[cfg(test)]
#[path = "award_station_call_tests.rs"]
mod award_station_call_tests;

#[cfg(test)]
#[path = "award_contacts_tests.rs"]
mod award_contacts_tests;

#[cfg(test)]
#[path = "problems_tests.rs"]
mod problems_tests;

#[cfg(test)]
#[path = "window_background_tests.rs"]
mod window_background_tests;

#[cfg(test)]
#[path = "pg_app_tests.rs"]
mod pg_app_tests;

#[cfg(test)]
#[path = "main_dialogs_tests.rs"]
mod main_dialogs_tests;

#[cfg(test)]
#[path = "column_menu_tests.rs"]
mod column_menu_tests;

#[cfg(test)]
#[path = "main_size_tests.rs"]
mod main_size_tests;

#[cfg(test)]
#[path = "settings_tabs_tests.rs"]
mod settings_tabs_tests;

#[cfg(test)]
#[path = "cat_services_tabs_tests.rs"]
mod cat_services_tabs_tests;

#[cfg(test)]
#[path = "cluster_radio_tabs_tests.rs"]
mod cluster_radio_tabs_tests;

#[cfg(test)]
#[path = "spot_tests.rs"]
mod spot_tests;

#[cfg(test)]
#[path = "cluster_menu_tests.rs"]
mod cluster_menu_tests;

#[cfg(test)]
#[path = "cluster_status_tests.rs"]
mod cluster_status_tests;

#[cfg(test)]
#[path = "cluster_json_tests.rs"]
mod cluster_json_tests;

#[cfg(test)]
#[path = "cluster_cc11_tests.rs"]
mod cluster_cc11_tests;

#[cfg(test)]
#[path = "cluster_table_tests.rs"]
mod cluster_table_tests;

#[cfg(test)]
#[path = "qsl_print_tests.rs"]
mod qsl_print_tests;

#[cfg(test)]
#[path = "card_sent_tests.rs"]
mod card_sent_tests;

#[cfg(test)]
#[path = "manual_time_tests.rs"]
mod manual_time_tests;
#[cfg(test)]
#[path = "clublog_orders_tests.rs"]
mod clublog_orders_tests;

#[cfg(test)]
#[path = "column_resize_tests.rs"]
mod column_resize_tests;

#[cfg(test)]
#[path = "adif_columns_tests.rs"]
mod adif_columns_tests;

#[cfg(test)]
#[path = "new_contest_tests.rs"]
mod new_contest_tests;

#[cfg(test)]
#[path = "update_tests.rs"]
mod update_tests;

#[cfg(test)]
mod integration {
    use super::*;
    use std::path::Path;

    #[test]
    fn spacja_w_polu_contest() {
        assert!(inserted_space("DL1ABC", "DL1ABC "));
        assert!(inserted_space("JO62", "JO 62"));
        assert!(!inserted_space("JO62", "JO63"));
        assert!(!inserted_space("JO62", "JO62 KN09"));
    }

    fn app_summary(app: &App) -> oxilog_core::contest::Summary {
        app.active_contest.as_ref().and_then(|active| active.summary.clone()).unwrap_or_default()
    }

    pub(super) async fn until(app: &mut App, done: impl Fn(&App) -> bool) {
        for _ in 0..250 {
            let _task = app.after_update();
            if done(app) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        panic!("Nie osiągnięto oczekiwanego stanu aplikacji: {:?}", app.core.status);
    }

    /// Log z QSO do testów serwisów: `(znak, minuta, stan eQSL, nadpisany znak stacji)`.
    async fn log_for_services(qsos: &[(&str, u32, Option<char>, Option<&str>)], last_download: Option<&str>) -> (PathBuf, Vec<Uuid>) {
        use oxilog_core::model::{QsoRecord, SentState, UploadStatus};
        let (path, _, profile) = log_with_profile("Dom").await;
        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let mut ids = Vec::new();
        for (call, minute, eqsl, station) in qsos {
            let id = Uuid::now_v7();
            // Inny znak stacji to wyjątek z importu (ręcznie pola stacji nie da się zmienić).
            let mut overrides = oxilog_core::StationValues::new();
            if let Some(station) = station {
                overrides.set("station_call", *station).unwrap();
            }
            book.import_qsos(
                vec![QsoRecord {
                    id,
                    profile_id: Some(profile),
                    qso_time: format!("2026-12-01T12:{minute:02}:00Z"),
                    operator: None,
                    qso: oxilog_core::NewQso { call: (*call).into(), band: Some("20M".into()), mode: "CW".into(), overrides, ..Default::default() },
                    qsl: Default::default(),
                    upload: UploadStatus { eqsl: SentState { code: *eqsl, date: None }, ..Default::default() },
                    card_sent: Default::default(),
                    adif_extra: None,
                }],
                None,
            )
            .await
            .unwrap();
            ids.push(id);
        }
        if let Some(at) = last_download {
            book.import_downloaded_confirmations(oxilog_core::qsl::QslSource::Eqsl, "test", b"<EOH>", at, None).await.unwrap();
        }
        book.close().await;
        (path, ids)
    }

    pub(super) async fn open_book(path: &std::path::Path) -> oxilog_core::Logbook {
        oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(path).await.unwrap(), false)
    }

    pub(super) async fn boot_services(path: &std::path::Path, count: usize) -> App {
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.to_owned()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == count)).await;
        app
    }

    /// Scenariusze „Część QSO odrzucona”, „QSO z innym znakiem stacji”, „Odrzucone QSO
    /// w Dzienniku” i „Udane działanie” na atrapie serwisu (7.2, 7.4).
    #[tokio::test]
    async fn wysylka_czesc_qso_odrzucona() {
        use crate::applog::Level::{Info, Warn};
        use crate::services::{QsoResult, ServiceId, ServiceState, UploadOutcome, test_service};
        let fake = test_service::install("SP9ABC");
        let (path, ids) = log_for_services(
            &[("DL1REJ", 1, None, None), ("DL2REJ", 2, Some('R'), None), ("DL3REJ", 34, None, None), ("DL4REJ", 4, None, Some("SP9ABC/P")), ("DL5REJ", 5, Some('I'), None)],
            None,
        )
        .await;
        let mut app = boot_services(&path, 5).await;
        let start = log_count(Info, "services", &["Serwis testowy", "3 QSO"]);
        let _ = app.run(Command::ServiceUpload(ServiceId::Test));
        assert_eq!(app.services.state(ServiceId::Test, &fake_config()), ServiceState::Busy);
        until(&mut app, |app| app.services.uploading.contains_key(&ServiceId::Test)).await;
        assert_eq!(*fake.uploaded.lock().unwrap(), [vec![ids[0], ids[1], ids[2]]], "bez innego znaku stacji i bez „nie wysyłać”");
        assert!(log_count(Info, "services", &["Serwis testowy", "3 QSO"]) > start);

        let rejected = log_count(Warn, "services", &["DL3REJ", "2026-12-01 12:34 UTC", "Bad mode"]);
        let outcome = UploadOutcome {
            results: vec![(ids[0], QsoResult::Accepted), (ids[1], QsoResult::Present), (ids[2], QsoResult::Rejected("Bad mode".into()))],
            interrupted: None,
        };
        let _ = app.handle(Message::ServiceUploaded(ServiceId::Test, Ok(outcome)));
        assert!(log_count(Warn, "services", &["DL3REJ", "2026-12-01 12:34 UTC", "Bad mode"]) > rejected);
        assert!(log_count(Info, "services", &["Serwis testowy", "wysłano 1", "już obecne 1", "odrzucone 1", "pominięte (inny znak stacji) 1"]) > 0);
        assert_eq!(app.services.state(ServiceId::Test, &fake_config()), ServiceState::Ready);
        let crate::problems::Report { title, lines, .. } = app.core.log.as_ref().unwrap().report.clone().unwrap();
        assert!(title.contains("Serwis testowy"), "{title}");
        assert!(lines.iter().any(|l| l.contains("DL3REJ") && l.contains("Bad mode")), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("inny znak stacji") && l.ends_with('1')), "{lines:?}");

        until(&mut app, |app| app.core.pending_count() == 0).await;
        let book = open_book(&path).await;
        let today = oxilog_core::time::today_adif();
        for id in &ids[..2] {
            let q = book.qso(*id).await.unwrap();
            assert_eq!((q.upload.eqsl.code, q.upload.eqsl.date.as_deref()), (Some('Y'), Some(today.as_str())));
        }
        assert_eq!(book.qso(ids[2]).await.unwrap().upload.eqsl.code, None, "odrzucone: nadal „do wysłania”");
        assert_eq!(book.qso(ids[3]).await.unwrap().upload.eqsl.code, None);
        assert_eq!(book.qso(ids[4]).await.unwrap().upload.eqsl.code, Some('I'));
        book.close().await;
    }

    /// add-clublog-upload 2.2 (design D4): przerwana wysyłka zapisuje przyjęte QSO, pozostałe
    /// zostawia bez zmian, raport podaje niewysłane, a `AuthRejected` blokuje serwis.
    #[tokio::test]
    async fn przerwana_wysylka_z_czesciowym_wynikiem() {
        use crate::services::{QsoResult, ServiceError, ServiceId, ServiceState, UploadOutcome, test_service};
        let _fake = test_service::install("SP9ABC");
        let (path, ids) = log_for_services(&[("DL1PRZ", 1, None, None), ("DL2PRZ", 2, None, None), ("DL3PRZ", 3, None, None)], None).await;
        let mut app = boot_services(&path, 3).await;
        let _ = app.run(Command::ServiceUpload(ServiceId::Test));
        until(&mut app, |app| app.services.uploading.contains_key(&ServiceId::Test)).await;
        let outcome = UploadOutcome { results: vec![(ids[0], QsoResult::Accepted)], interrupted: Some(ServiceError::AuthRejected) };
        let _ = app.handle(Message::ServiceUploaded(ServiceId::Test, Ok(outcome)));
        assert!(matches!(app.services.state(ServiceId::Test, &fake_config()), ServiceState::AuthRejected { .. }));
        let (_, error) = app.core.status.clone().unwrap();
        assert!(error, "pasek stanu pokazuje błąd");
        let lines = app.core.log.as_ref().unwrap().report.clone().unwrap().lines;
        assert!(lines.iter().any(|l| l.contains("Wysłane") && l.ends_with('1')), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("Niewysłane") && l.ends_with('2')), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("Odrzucone") && l.ends_with('0')), "{lines:?}");

        until(&mut app, |app| app.core.pending_count() == 0).await;
        let book = open_book(&path).await;
        assert_eq!(book.qso(ids[0]).await.unwrap().upload.eqsl.code, Some('Y'));
        for id in &ids[1..] {
            assert_eq!(book.qso(*id).await.unwrap().upload.eqsl.code, None, "bez wyniku: stan bez zmian");
        }
        book.close().await;
    }

    /// add-eqsl-sync 1.1, 2.3, 3.1: eQSL na atrapie transportu. Login sp9abc wysyła tylko QSO
    /// stacji SP9ABC (scenariusz „Znak stacji konta”), duplikat w eQSL daje stan „wysłane”
    /// („Duplikat w eQSL”), a pobrana skrzynka potwierdza QSO z datą z eQSL („Nowe potwierdzenia
    /// w skrzynce”); pusta skrzynka daje 0 rekordów i nową datę pobrania („Pusta skrzynka”).
    #[tokio::test]
    async fn wysylka_i_pobieranie_eqsl() {
        use crate::eqsl::tests::{FakeTransport, Sent, install, ok, reply, sample};
        use crate::services::{ServiceId, ServiceState};
        let (path, ids) = log_for_services(
            &[("DL1EQA", 0, None, None), ("DL2EQB", 1, None, Some("SP9XYZ")), ("OK1XYZ", 2, Some('Y'), None)],
            Some("20261205"),
        )
        .await;
        let mut settings = Settings::default().upgraded(Lang::Pl);
        settings.services.eqsl.login =
            crate::settings::ServiceLogin { enabled: true, login: " sp9abc ".into(), password: crate::secret::Secret::new("tajne-haslo") };
        settings.services.eqsl.qth_nickname = "Dom".into();
        assert_eq!(ServiceId::Eqsl.account(&settings).station_call.as_deref(), Some("SP9ABC"));
        let inbox = b"<A HREF=\"../downloadedfiles/X.adi\">.ADI file</A> Your ADIF log file has been built".to_vec();
        let adi = b"<EOH><CALL:6>OK1XYZ<QSO_DATE:8:D>20261201<TIME_ON:4>1202<BAND:3>20M<MODE:2>CW<RST_SENT:3>599<QSL_SENT:1>Y<QSL_SENT_VIA:1>E<EQSL_QSL_RCVD:1>Y<EQSL_QSLRDATE:8>20261210 <EOR>".to_vec();
        let fake = FakeTransport::new(vec![
            reply(&["Warning: Y=2026 M=12 D=1 DL1EQA 20M CW Bad record: Duplicate", "Result: 0 out of 1 records added"]),
            ok(inbox),
            ok(adi),
            ok(sample("inbox-empty.html")),
        ]);
        install(fake.clone());
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 3)).await;
        let ready = |app: &App| app.services.state(ServiceId::Eqsl, &fake_config()) == ServiceState::Ready;

        // Wysyłka: tylko oczekujące QSO znaku konta.
        let _ = app.run(Command::ServiceUpload(ServiceId::Eqsl));
        until(&mut app, |app| app.services.uploading.contains_key(&ServiceId::Eqsl)).await;
        let qsos = app.services.uploading[&ServiceId::Eqsl].qsos.clone();
        assert_eq!(qsos.iter().map(|q| q.id).collect::<Vec<_>>(), [ids[0]]);
        assert_eq!(app.services.uploading[&ServiceId::Eqsl].other_station, 1);
        let (_, uploader) = ServiceId::Eqsl.account(&app.settings).upload.unwrap();
        let outcome = uploader.upload(qsos).await;
        let Sent::Post { url, file } = fake.sent.lock().unwrap()[0].clone() else { panic!("POST") };
        assert_eq!(url, crate::eqsl::IMPORT_URL);
        assert!(file.contains("<EQSL_USER:6>SP9ABC") && file.contains("<CALL:6>DL1EQA") && file.contains("<APP_EQSL_QTH_NICKNAME:3>Dom"), "{file}");
        let _ = app.handle(Message::ServiceUploaded(ServiceId::Eqsl, outcome));
        until(&mut app, |app| ready(app) && app.core.pending_count() == 0).await;

        // Pobranie skrzynki od daty ostatniego pobrania.
        let source = ServiceId::Eqsl.account(&app.settings).confirmations.unwrap();
        let _ = app.run(Command::ServiceDownload(ServiceId::Eqsl));
        until(&mut app, |app| !ready(app)).await;
        let data = source.download(Some("20261205".into())).await;
        let Sent::Get(url) = fake.sent.lock().unwrap()[1].clone() else { panic!("GET") };
        assert!(url.contains("RcvdSince=20261205") && url.contains("QTHNickname=Dom"), "{url}");
        let _ = app.handle(Message::ServiceDownloaded(ServiceId::Eqsl, data));
        until(&mut app, |app| ready(app) && app.core.pending_count() == 0).await;
        let book = open_book(&path).await;
        assert_eq!(book.qso(ids[0]).await.unwrap().upload.eqsl.code, Some('Y'), "duplikat to „wysłane”");
        assert_eq!(book.qso(ids[1]).await.unwrap().upload.eqsl.code, None, "inny znak stacji");
        let q = book.qso(ids[2]).await.unwrap();
        assert!(q.qsl.eqsl.received());
        assert_eq!(q.qsl.eqsl.date.as_deref(), Some("20261210"), "data z eQSL");
        book.close().await;

        // Pusta skrzynka: raport z zerem rekordów i nowa data pobrania.
        let _ = app.run(Command::ServiceDownload(ServiceId::Eqsl));
        until(&mut app, |app| !ready(app)).await;
        let data = source.download(Some("20261221".into())).await;
        let _ = app.handle(Message::ServiceDownloaded(ServiceId::Eqsl, data));
        until(&mut app, |app| ready(app) && app.core.pending_count() == 0).await;
        let lines = app.core.log.as_ref().unwrap().report.clone().unwrap().lines;
        assert!(lines.iter().any(|l| l.contains('0')), "{lines:?}");
        drop(app);
        let book = open_book(&path).await;
        assert_eq!(book.last_download("eqsl").await.unwrap(), Some(oxilog_core::time::today_adif()));
        book.close().await;
    }

    /// add-clublog-upload 2.4: Club Log w przebiegu „Wyślij oczekujące” na atrapie transportu:
    /// QSO `M` i „do wysłania” idą do Club Log i po przyjęciu mają stan „wysłane”, a QSO `N`
    /// („nie wysyłać”) i `Y` nie są wysyłane. Znak logu to znak stacji QSO: QSO z nadpisanym
    /// SP9ABC/P idzie z tym znakiem (design D8).
    #[tokio::test]
    async fn wysylka_do_club_log() {
        use crate::clublog::tests::{FakeTransport, install};
        use crate::services::{ServiceId, ServiceState};
        use oxilog_core::model::{QsoRecord, SentState, UploadStatus};
        let fake = std::sync::Arc::new(FakeTransport::default());
        install(fake.clone());
        let (path, _, profile) = log_with_profile("Dom").await;
        let book = open_book(&path).await;
        let mut ids = Vec::new();
        for (i, (call, code)) in
            [("DL1CLM", Some('M')), ("DL2CLD", None), ("DL3CLN", Some('N')), ("DL4CLY", Some('Y')), ("DL5CLP", None)].into_iter().enumerate()
        {
            let id = Uuid::now_v7();
            let upload = UploadStatus { clublog: SentState { code, date: None }, ..Default::default() };
            let mut qso = oxilog_core::NewQso { call: call.into(), band: Some("20M".into()), mode: "CW".into(), ..Default::default() };
            if i == 4 {
                // Wyjątek z importu: inny znak stacji.
                qso.overrides.set("station_call", "SP9ABC/P").unwrap();
            }
            let record = QsoRecord { id, profile_id: Some(profile), qso_time: format!("2026-12-01T12:{i:02}:00Z"), operator: None, qso, qsl: Default::default(), upload, card_sent: Default::default(), adif_extra: None };
            book.import_qsos(vec![record], None).await.unwrap();
            ids.push(id);
        }
        book.close().await;
        let mut settings = Settings::default().upgraded(Lang::Pl);
        settings.services.clublog =
            crate::settings::ClubLogSettings { enabled: true, token: crate::secret::Secret::new("cl_token") };
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 5)).await;
        let _ = app.run(Command::ServiceUpload(ServiceId::ClubLog));
        until(&mut app, |app| app.services.uploading.contains_key(&ServiceId::ClubLog)).await;
        let qsos = app.services.uploading[&ServiceId::ClubLog].qsos.clone();
        assert_eq!(qsos.iter().map(|q| q.id).collect::<Vec<_>>(), [ids[0], ids[1], ids[4]], "tylko M i „do wysłania”, każdego znaku");
        let (_, uploader) = ServiceId::ClubLog.account(&app.settings).upload.unwrap();
        let outcome = uploader.upload(qsos).await;
        let body = fake.bodies.lock().unwrap()[0].clone();
        assert!(body["qsos"][0]["adif"].as_str().unwrap().contains("DL1CLM"), "{body}");
        let calls: Vec<&str> = body["qsos"].as_array().unwrap().iter().map(|i| i["call"].as_str().unwrap()).collect();
        assert_eq!(calls, ["SP9ABC", "SP9ABC", "SP9ABC/P"]);
        let _ = app.handle(Message::ServiceUploaded(ServiceId::ClubLog, outcome));
        assert_eq!(app.services.state(ServiceId::ClubLog, &fake_config()), ServiceState::Ready);
        until(&mut app, |app| app.core.pending_count() == 0).await;
        drop(app);
        let book = open_book(&path).await;
        let today = oxilog_core::time::today_adif();
        for id in [ids[0], ids[1], ids[4]] {
            let q = book.qso(id).await.unwrap();
            assert_eq!((q.upload.clublog.code, q.upload.clublog.date.as_deref()), (Some('Y'), Some(today.as_str())));
        }
        assert_eq!(book.qso(ids[2]).await.unwrap().upload.clublog.code, Some('N'));
        assert_eq!(book.qso(ids[3]).await.unwrap().upload.clublog.date, None, "już wysłane: bez zmian");
        book.close().await;
        let _ = std::fs::remove_file(&path);
    }

    /// add-clublog-upload 5.2: wpis INFO po zmianie znaku w Profilu QSO z liczbą QSO oznaczonych
    /// `M` i nazwą profilu; zmiana samego lokatora nie daje wpisu.
    #[tokio::test]
    async fn zmiana_znaku_w_profilu_w_dzienniku() {
        use crate::applog::Level;
        use oxilog_core::model::{QsoRecord, SentState, UploadStatus};
        let name = format!("Dom {}", Uuid::now_v7());
        let (path, _, profile) = log_with_profile(&name).await;
        let book = open_book(&path).await;
        let upload = UploadStatus { clublog: SentState { code: Some('Y'), date: Some("20261202".into()) }, ..Default::default() };
        let qso = oxilog_core::NewQso { call: "DL1ABC".into(), band: Some("20M".into()), mode: "CW".into(), ..Default::default() };
        let record = QsoRecord { id: Uuid::now_v7(), profile_id: Some(profile), qso_time: "2026-12-01T12:00:00Z".into(), operator: None, qso, qsl: Default::default(), upload, card_sent: Default::default(), adif_extra: None };
        book.import_qsos(vec![record], None).await.unwrap();
        let station = book.profile(profile).await.unwrap().station;
        book.close().await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 1)).await;
        let entry = format!("Club Log: 1 QSO(s) marked as modified after the station callsign changed in QSO Profile \"{name}\"");
        let count = |text: &str| crate::applog::with(|l| l.shown(Level::Debug).filter(|e| e.level == Level::Info && e.text.contains(text)).count());
        let edit = |app: &mut App, station: oxilog_core::StationValues| {
            let req = Request::EditProfile { id: profile, name: name.clone(), station, confirm: oxilog_core::Confirm::Yes { affected: 1 } };
            app.core.send(req.clone(), Kind::Confirmable(Box::new(req)));
        };
        let mut grid = station.clone();
        grid.set("my_grid", "KN09ac").unwrap();
        edit(&mut app, grid.clone());
        until(&mut app, |app| app.core.pending_count() == 0).await;
        assert_eq!(count(&format!("QSO Profile \"{name}\"")), 0, "sam lokator: bez wpisu");
        let mut call = grid;
        call.set("station_call", "SQ9ABC").unwrap();
        edit(&mut app, call);
        until(&mut app, |app| app.core.pending_count() == 0 && count(&entry) == 1).await;
        drop(app);
        let _ = std::fs::remove_file(&path);
    }

    /// english-app-log 2.2: wpis o QSO zmienionym po wysłaniu do Club Log jest po angielsku
    /// przy polskim interfejsie.
    #[tokio::test]
    async fn zmiana_qso_po_wysylce_w_dzienniku() {
        use oxilog_core::model::{QsoRecord, SentState, UploadStatus};
        let (path, _, profile) = log_with_profile("Dom").await;
        let book = open_book(&path).await;
        let call = format!("DL{}", &Uuid::now_v7().simple().to_string()[..5]).to_uppercase();
        let upload = UploadStatus { clublog: SentState { code: Some('Y'), date: Some("20261202".into()) }, ..Default::default() };
        let qso = oxilog_core::NewQso { call: call.clone(), band: Some("20M".into()), mode: "CW".into(), ..Default::default() };
        let id = Uuid::now_v7();
        let record = QsoRecord { id, profile_id: Some(profile), qso_time: "2026-12-01T12:34:00Z".into(), operator: None, qso, qsl: Default::default(), upload, card_sent: Default::default(), adif_extra: None };
        book.import_qsos(vec![record], None).await.unwrap();
        let edit = oxilog_core::QsoEdit { rst_rcvd: Some("559".into()), ..book.qso(id).await.unwrap().to_edit() };
        book.close().await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 1)).await;
        app.core.send(Request::EditQso { id, edit: Box::new(edit) }, Kind::EditSaved);
        let text = format!("QSO with {call} at 2026-12-01 12:34 UTC was changed after upload to Club Log");
        until(&mut app, |_| log_count(crate::applog::Level::Info, "app", &[&text]) == 1).await;
        drop(app);
        let _ = std::fs::remove_file(&path);
    }

    fn fake_config() -> crate::services::ServiceConfig {
        crate::services::ServiceConfig { enabled: true, has_credentials: true }
    }

    /// Scenariusz „Nic do wysłania”: pasek stanu, bez łączenia z serwisem.
    #[tokio::test]
    async fn wysylka_nic_do_wyslania() {
        use crate::services::{ServiceId, ServiceState, test_service};
        let fake = test_service::install("SP9ABC");
        let (path, _) = log_for_services(&[("DL1NIC", 1, Some('Y'), None), ("DL2NIC", 2, Some('I'), None)], None).await;
        let mut app = boot_services(&path, 2).await;
        let _ = app.run(Command::ServiceUpload(ServiceId::Test));
        until(&mut app, |app| app.services.state(ServiceId::Test, &fake_config()) == ServiceState::Ready).await;
        assert!(fake.uploaded.lock().unwrap().is_empty(), "bez połączenia z serwisem");
        let (text, error) = app.core.status.clone().unwrap();
        assert!(text.contains("brak QSO do wysłania") && !error, "{text}");
    }

    /// Scenariusze „Drugie pobranie” i „Nieudane pobranie” na atrapie serwisu.
    #[tokio::test]
    async fn pobieranie_potwierdzen_z_serwisu() {
        use crate::applog::Level::{Error, Info};
        use crate::services::{ServiceError, ServiceId, ServiceState, test_service};
        let fake = test_service::install("SP9ABC");
        let (path, ids) = log_for_services(&[("DL1POB", 34, None, None)], Some("20261210")).await;
        let mut app = boot_services(&path, 1).await;
        let ready = |app: &App| app.services.state(ServiceId::Test, &fake_config()) == ServiceState::Ready;

        // Nieudane pobranie: log i data bez zmian, ERROR z przyczyną.
        let errors = log_count(Error, "services", &["Serwis testowy", "503"]);
        let _ = app.run(Command::ServiceDownload(ServiceId::Test));
        until(&mut app, |_| fake.since.lock().unwrap().len() == 1).await;
        let _ = app.handle(Message::ServiceDownloaded(ServiceId::Test, Err(ServiceError::Server(503))));
        assert!(ready(&app) && log_count(Error, "services", &["Serwis testowy", "503"]) > errors);
        let book = open_book(&path).await;
        assert_eq!(book.last_download("test").await.unwrap().as_deref(), Some("20261210"));
        assert!(!book.qso(ids[0]).await.unwrap().qsl.eqsl.received());
        book.close().await;

        // Drugie pobranie: zapytanie od daty ostatniego pobrania, raport importu, nowa data.
        let _ = app.run(Command::ServiceDownload(ServiceId::Test));
        until(&mut app, |_| fake.since.lock().unwrap().len() == 2).await;
        assert_eq!(*fake.since.lock().unwrap(), [Some("20261210".to_owned()), Some("20261210".to_owned())]);
        let adif = b"<CALL:6>DL1POB<QSO_DATE:8>20261201<TIME_ON:4>1234<BAND:3>20m<MODE:2>CW<EOR>".to_vec();
        let done = log_count(Info, "services", &["Serwis testowy", "pobrano 1", "potwierdzone QSO: 1"]);
        let _ = app.handle(Message::ServiceDownloaded(ServiceId::Test, Ok(adif)));
        until(&mut app, ready).await;
        assert!(log_count(Info, "services", &["Serwis testowy", "pobrano 1", "potwierdzone QSO: 1"]) > done);
        let title = app.core.log.as_ref().unwrap().report.clone().unwrap().title;
        assert!(title.contains("Serwis testowy"), "{title}");
        let book = open_book(&path).await;
        assert_eq!(book.last_download("test").await.unwrap(), Some(oxilog_core::time::today_adif()));
        assert!(book.qso(ids[0]).await.unwrap().qsl.eqsl.received());
        book.close().await;
    }

    /// Spec „Polecenia serwisów w menu” (move-lotw-eqsl-to-qsl-menu): wszystkie scenariusze.
    #[tokio::test]
    async fn polecenia_serwisow_w_menu() {
        use crate::services::{ServiceId, ServiceState};
        use crate::state::{ClubLogEdit, LoginEdit};
        use Command::{ServiceDownload as Down, ServiceUpload as Up};
        use ServiceId::{ClubLog, Eqsl, Lotw};
        const ALL: [Command; 6] = [Up(Lotw), Down(Lotw), Up(Eqsl), Down(Eqsl), Up(ClubLog), Command::ClubLogOrders];
        // Polecenia widoczne w obu menu paska i te z nich, które są dostępne.
        let shown = |app: &App| -> (Vec<Command>, Vec<Command>) {
            let service = |menu: &str| crate::menubar::entries(app, menu).into_iter().filter(|e| matches!(e.command, Up(_) | Down(_) | Command::ClubLogOrders)).collect::<Vec<_>>();
            let all: Vec<_> = service("menu-qsl").into_iter().chain(service("menu-sync")).chain(service("menu-log")).collect();
            (all.iter().map(|e| e.command).collect(), all.iter().filter(|e| e.enabled).map(|e| e.command).collect())
        };
        let login = |id: ServiceId, enabled: bool| {
            [LoginEdit::Enabled(enabled), LoginEdit::Login("sp9abc".into()), LoginEdit::Password(crate::secret::Secret::new("tajne"))]
                .map(|e| Message::ServiceLogin(id, e))
        };
        let token = [ClubLogEdit::Enabled(true), ClubLogEdit::Token(crate::secret::Secret::new("cl_token"))].map(Message::ClubLogEdit);

        // „Brak otwartego logu”.
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        for m in login(Lotw, true).into_iter().chain(login(Eqsl, true)).chain(token) {
            let _task = app.handle(m);
        }
        assert_eq!(shown(&app), (ALL.to_vec(), vec![]));
        drop(app);

        let (path, _) = log_for_services(&[], None).await;
        let mut app = boot_services(&path, 0).await;
        assert_eq!(shown(&app), (ALL.to_vec(), vec![]), "wyłączone serwisy są widoczne");
        // „Wyłączony serwis” i „Włączenie serwisu”.
        for m in login(Eqsl, false) {
            let _task = app.handle(m);
        }
        assert!(shown(&app).1.is_empty(), "same dane logowania nie wystarczą");
        let _task = app.handle(Message::ServiceLogin(Eqsl, LoginEdit::Enabled(true)));
        assert_eq!(shown(&app), (ALL.to_vec(), vec![Up(Eqsl), Down(Eqsl)]));
        // „LoTW bez TQSL”.
        app.tqsl = None;
        for m in login(Lotw, true) {
            let _task = app.handle(m);
        }
        assert_eq!(shown(&app).1, [Down(Lotw), Up(Eqsl), Down(Eqsl)]);
        // „Działanie w toku”.
        app.services.set(Eqsl, ServiceState::Busy);
        assert_eq!(shown(&app).1, [Down(Lotw)]);
        // „Club Log w menu Synchronizacja” i „Menu Log bez serwisów”.
        let sync = crate::menubar::entries(&app, "menu-sync");
        let items: Vec<_> = sync.iter().map(|e| (e.separated, e.label.trim(), e.enabled)).collect();
        assert_eq!(items, [(false, "Udostępnij log", true), (false, "Logi w sieci…", true), (true, "Wyślij oczekujące do Club Log", false), (false, "Pobierz zamówienia OQRS z Club Log", false)]);
        let log_menu: Vec<_> = crate::menubar::entries(&app, "menu-log").iter().map(|e| e.command).collect();
        assert_eq!(log_menu, Command::LOG_MENU.map(|(cmd, _)| cmd));
        drop(app);
        let _ = std::fs::remove_file(&path);
    }

    pub(super) async fn log_with_profile(name: &str) -> (PathBuf, Uuid, Uuid) {
        let path = std::env::temp_dir().join(format!("oxilog-profile-{}.oxilog", Uuid::now_v7()));
        let book = oxilog_core::Logbook::new(oxilog_core::Log::create_sqlite(&path).await.unwrap(), false);
        let id = book.info().log_id;
        let station = oxilog_core::StationValues::new().with("station_call", "SP9ABC").unwrap();
        let profile = book.create_profile(name, station).await.unwrap();
        book.close().await;
        (path, id, profile.id)
    }

    /// english-app-log 3.1, scenariusz „Błąd zapisu QSO”: komunikat z paska stanu trafia do
    /// Dziennika w tej samej polskiej postaci.
    #[tokio::test]
    async fn blad_zapisu_qso_po_polsku_w_dzienniku() {
        let (path, _, _) = log_with_profile("Bez aktywnego").await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1)).await;
        let call = format!("SP{}", &Uuid::now_v7().simple().to_string()[..6]).to_uppercase();
        let _task = app.handle(Message::Entry(EntryField::Call, call));
        let _task = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
        let _task = app.handle(Message::EntrySubmit);
        until(&mut app, |app| app.core.status.as_ref().is_some_and(|(_, err)| *err)).await;
        let expected = crate::i18n::core_error(&oxilog_core::Error::NoActiveProfile);
        assert_eq!(app.core.status, Some((expected.clone(), true)));
        crate::i18n::set_lang(Lang::En);
        assert_ne!(expected, crate::i18n::core_error(&oxilog_core::Error::NoActiveProfile), "komunikat po polsku");
        crate::i18n::set_lang(Lang::Pl);
        let logged = crate::applog::with(|l| l.shown(crate::applog::Level::Error).any(|e| e.source == "app" && e.text == expected));
        assert!(logged, "wpis ERROR z tą samą polską treścią");
        assert!(app.core.log.as_ref().unwrap().rows.is_empty());
        drop(app);
        let _ = std::fs::remove_file(path);
    }

    #[tokio::test]
    async fn komunikaty_paska_stanu_w_dzienniku() {
        use crate::applog::Level;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        let err = format!("błąd zapisu {}", Uuid::now_v7());
        let info = format!("zapisano {}", Uuid::now_v7());
        app.core.error(err.clone());
        assert_eq!(app.core.status, Some((err.clone(), true)), "pasek stanu jak dotąd");
        app.core.info(info.clone());
        assert_eq!(app.core.status, Some((info.clone(), false)), "nowa informacja zastępuje błąd na pasku");
        let found = |level: Level, text: &str| crate::applog::with(|l| l.shown(Level::Debug).any(|e| e.level == level && e.source == "app" && e.text == text));
        assert!(found(Level::Error, &err), "błąd zostaje w dzienniku");
        assert!(found(Level::Info, &info));
    }

    #[tokio::test]
    async fn karta_graficzna_w_dzienniku() {
        use crate::applog::Level::Info;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        // Znacznik odróżnia wpisy tego testu od wpisów testów równoległych (Dziennik jest wspólny).
        let tag = Uuid::now_v7().simple().to_string();
        for (backend, adapter) in [("Dx12", "Microsoft Basic Render Driver"), ("tiny-skia", "CPU")] {
            let adapter = format!("{adapter} {tag}");
            let parts = [backend, adapter.as_str()];
            assert_eq!(log_count(Info, "app", &parts), 0);
            drop(app.handle(Message::GraphicsInfo { backend: backend.into(), adapter: adapter.clone() }));
            assert_eq!(log_count(Info, "app", &parts), 1, "{backend}: jeden wpis INFO z interfejsem i kartą");
        }
    }

    /// Liczba wpisów Dziennika o danym poziomie i źródle, których tekst zawiera wszystkie części.
    pub(super) fn log_count(level: crate::applog::Level, source: &str, parts: &[&str]) -> usize {
        crate::applog::with(|l| l.shown(crate::applog::Level::Debug).filter(|e| e.level == level && e.source == source && parts.iter().all(|p| e.text.contains(p))).count())
    }

    #[tokio::test]
    async fn odstep_odczytu_spoza_zakresu_przyciety_przy_zatwierdzeniu() {
        use crate::rig::RigSettings;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        let _ = app.handle(Message::SettingsTab(SettingsTab::Radio));
        let _ = app.handle(Message::RigPoll("100".into()));
        assert_eq!(app.settings.rig.poll_ms, 100, "wartość z zakresu od razu");
        let _ = app.handle(Message::RigPoll("10".into()));
        assert_eq!(app.settings.rig.poll_ms, 100, "spoza zakresu dopiero przy zatwierdzeniu");
        let _ = app.handle(Message::RigPollCommit);
        assert_eq!((app.settings.rig.poll_ms, app.rig_poll_edit.as_str()), (RigSettings::POLL_MIN, "50"));
        let _ = app.handle(Message::RigPoll("99999".into()));
        let _ = app.handle(Message::SettingsTab(SettingsTab::General));
        assert_eq!((app.settings.rig.poll_ms, app.rig_poll_edit.as_str()), (RigSettings::POLL_MAX, "2000"), "zmiana karty");
        let _ = app.handle(Message::SettingsTab(SettingsTab::Radio));
        let _ = app.handle(Message::RigPoll("0".into()));
        let _ = app.handle(Message::Close(WindowKind::Settings));
        assert_eq!(app.settings.rig.poll_ms, RigSettings::POLL_MIN, "zamknięcie Ustawień");
        let _ = app.handle(Message::RigPoll("abc".into()));
        let _ = app.handle(Message::RigPollCommit);
        assert_eq!((app.settings.rig.poll_ms, app.rig_poll_edit.as_str()), (RigSettings::POLL_MIN, "50"), "nie liczba: zapisana wartość");
    }

    /// Wpisy połączenia bezpośredniego (add-hamlib-direct). Bez biblioteki (np.
    /// `OXILOG_HAMLIB=/nie/ma`) sprawdza jeden WARN z opisem z karty CAT.
    #[tokio::test]
    async fn wpisy_polaczenia_bezposredniego() {
        use crate::applog::Level::{Info, Warn};
        use crate::rig::{RigConnection, RigEvent, RigState};
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        let tag = Uuid::now_v7().simple().to_string();
        let device = format!("/dev/rig-{tag}");
        app.settings.rig.connection = RigConnection::Direct;
        app.settings.rig.model = Some(1);
        app.settings.rig.device = device.clone();
        let target = crate::hamlib::describe_rig(Some(1), &device);
        match crate::hamlib::library() {
            Err(why) => {
                // Połączenie bezpośrednie włączone wcześniej, gdy biblioteka jeszcze była. Opis bez
                // znacznika radia: liczymy wpisy dodane w tym teście.
                app.settings.rig.enabled = true;
                let before = log_count(Warn, "rig", &[&why.describe()]);
                for _ in 0..3 {
                    let _ = app.handle(Message::Rig(RigEvent::Disconnected));
                }
                assert_eq!(log_count(Warn, "rig", &[&why.describe()]), before + 1, "jeden WARN z opisem braku biblioteki");
            }
            Ok(_) => {
                let _ = app.handle(Message::RigControl(Some(RigConnection::Direct)));
                assert_eq!(log_count(Info, "rig", &[&format!("Radio control enabled ({target})")]), 1);
                for _ in 0..3 {
                    let _ = app.handle(Message::Rig(RigEvent::Disconnected));
                }
                assert!(target.starts_with("Hamlib Hamlib Dummy (1) /dev/rig-"), "{target}");
                assert_eq!(log_count(Warn, "rig", &[&format!("Cannot connect to the radio ({target}); retrying")]), 1);
                let state = RigState { freq_hz: 14_025_000, mode: "CW".into() };
                let _ = app.handle(Message::Rig(RigEvent::State(state.clone())));
                let _ = app.handle(Message::Rig(RigEvent::State(RigState { freq_hz: 14_026_000, ..state })));
                assert_eq!(log_count(Info, "rig", &[&format!("Connected to the radio ({target})")]), 1, "kolejne odczyty bez wpisu");
                let _ = app.handle(Message::Rig(RigEvent::Disconnected));
                let _ = app.handle(Message::Rig(RigEvent::Disconnected));
                assert_eq!(log_count(Warn, "rig", &[&format!("Lost connection to the radio ({target}); retrying")]), 1);
            }
        }
    }

    #[tokio::test]
    async fn wpisy_polaczen_clustera_radia_i_wsjtx() {
        use crate::applog::Level::{Error, Info, Warn};
        use crate::cluster::{ClusterEvent, ClusterServer, ClusterStatus};
        use crate::rig::{RigEvent, RigState};
        use crate::wsjtx::WsjtxEvent;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        let tag = Uuid::now_v7().simple().to_string();
        let port = 20000 + (std::process::id() % 20000) as u16;

        // Cluster: łączenie, jeden wpis przy kolejnych nieudanych próbach, połączenie, utrata, rozłączenie.
        let name = format!("Klaster {tag}");
        app.settings.cluster.servers.push(ClusterServer { id: 77, name: name.clone(), host: "127.0.0.1".into(), port, login: "SP9ABC".into(), connect_on_start: false, spot_format: Default::default(), no_spots: false, login_commands: String::new() });
        app.cluster_connect(77);
        let server = format!("{name} (127.0.0.1:{port})");
        let status = |app: &mut App, s: ClusterStatus| drop(app.handle(Message::Cluster(77, ClusterEvent::Status(s))));
        for _ in 0..3 {
            status(&mut app, ClusterStatus::Connecting);
            status(&mut app, ClusterStatus::Disconnected);
        }
        assert_eq!(log_count(Info, "cluster", &[&format!("Connecting to cluster {server}")]), 1);
        assert_eq!(log_count(Warn, "cluster", &[&format!("Cannot connect to cluster {server}; retrying")]), 1, "bez wpisu po każdej próbie");
        status(&mut app, ClusterStatus::Connecting);
        status(&mut app, ClusterStatus::Connected);
        status(&mut app, ClusterStatus::Disconnected);
        for _ in 0..2 {
            status(&mut app, ClusterStatus::Connecting);
            status(&mut app, ClusterStatus::Disconnected);
        }
        assert_eq!(log_count(Warn, "cluster", &[&format!("Cannot connect to cluster {server}; retrying")]), 1, "po utracie bez wpisu przy ponowieniach");
        status(&mut app, ClusterStatus::Connecting);
        status(&mut app, ClusterStatus::Connected);
        assert_eq!(log_count(Info, "cluster", &[&format!("Connected to cluster {server}")]), 2);
        assert_eq!(log_count(Warn, "cluster", &[&format!("Lost connection to cluster {server}; retrying")]), 1);
        app.cluster_disconnect(77);
        assert_eq!(log_count(Info, "cluster", &[&format!("Disconnected from cluster {server}")]), 1);
        assert_eq!(log_count(Info, "cluster", &[&tag, "SP9ABC"]), 0, "login nie trafia do wpisów");
        // Brak znaku do logowania.
        let bez = format!("Bez znaku {tag}");
        app.settings.cluster.servers.push(ClusterServer { id: 78, name: bez.clone(), host: "127.0.0.1".into(), port, login: String::new(), connect_on_start: false, spot_format: Default::default(), no_spots: false, login_commands: String::new() });
        app.cluster_connect(78);
        assert_eq!(log_count(Warn, "cluster", &[&bez, "brak znaku do logowania"]), 1);

        // Radio: jeden WARN przy wielu nieudanych próbach, połączenie, utrata, odrzucone CW, wyłączenie.
        app.settings.rig.host = format!("rig-{tag}");
        app.settings.rig.port = port;
        let address = format!("rig-{tag}:{port}");
        let _ = app.handle(Message::RigControl(Some(crate::rig::RigConnection::Rigctld)));
        assert_eq!(log_count(Info, "rig", &[&format!("Radio control enabled (rigctld {address})")]), 1);
        for _ in 0..4 {
            let _ = app.handle(Message::Rig(RigEvent::Disconnected));
        }
        assert_eq!(log_count(Warn, "rig", &[&format!("Cannot connect to the radio (rigctld {address}); retrying")]), 1);
        let state = RigState { freq_hz: 14_025_000, mode: "CW".into() };
        let _ = app.handle(Message::Rig(RigEvent::State(state.clone())));
        let _ = app.handle(Message::Rig(RigEvent::State(RigState { freq_hz: 14_026_000, ..state })));
        assert_eq!(log_count(Info, "rig", &[&format!("Connected to the radio (rigctld {address})")]), 1, "kolejne odczyty bez wpisu");
        let _ = app.handle(Message::Rig(RigEvent::Disconnected));
        let _ = app.handle(Message::Rig(RigEvent::Disconnected));
        assert_eq!(log_count(Warn, "rig", &[&format!("Lost connection to the radio (rigctld {address}); retrying")]), 1);
        assert_eq!(log_count(Warn, "rig", &[&format!("Cannot connect to the radio (rigctld {address}); retrying")]), 1, "po utracie bez wpisu o nieudanym połączeniu");
        let _ = app.handle(Message::Rig(RigEvent::MorseRejected));
        assert!(log_count(Warn, "rig", &[&tr!("cw-radio-unsupported")]) >= 1);
        let before = log_count(Info, "rig", &["Radio control disabled"]);
        let _ = app.handle(Message::RigControl(None));
        assert!(log_count(Info, "rig", &["Radio control disabled"]) > before);

        // WSJT-X: nasłuch, zajęty port (ERROR z portem i przyczyną), wyłączenie.
        let _ = app.handle(Message::WsjtxEnabled(true));
        let _ = app.handle(Message::WsjtxPort(port.to_string()));
        let cause = format!("Address already in use {tag}");
        let _ = app.handle(Message::Wsjtx(WsjtxEvent::Failed(cause.clone())));
        assert_eq!(log_count(Error, "wsjtx", &[&format!("Cannot open UDP port {port} for WSJT-X: {cause}")]), 1);
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let _ = app.handle(Message::Wsjtx(WsjtxEvent::Listening(tx)));
        assert!(log_count(Info, "wsjtx", &[&format!("Listening for WSJT-X on UDP port {port}")]) >= 1);
        let before = log_count(Info, "wsjtx", &["WSJT-X integration disabled"]);
        let _ = app.handle(Message::WsjtxEnabled(false));
        assert!(log_count(Info, "wsjtx", &["WSJT-X integration disabled"]) > before);
    }

    #[tokio::test]
    async fn wpisy_startu_profilu_operatora_i_zawodow() {
        use crate::applog::Level::{Info, Warn};
        let before = log_count(Info, "app", &["OxiLog ", "started; data directory:", "Standard mode"]);
        let name = format!("Profil {}", Uuid::now_v7().simple());
        let (path, _, profile) = log_with_profile(&name).await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        let dir = crate::store::dir().map_or_else(|| "-".to_owned(), |d| d.display().to_string());
        assert!(dir == "-" || dir.ends_with("oxilog"), "własny katalog danych OxiLog: {dir}");
        assert!(log_count(Info, "app", &[&format!("OxiLog {} started; data directory: {dir}; Standard mode", env!("CARGO_PKG_VERSION"))]) > before);
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1)).await;
        assert!(log_count(Info, "app", &["Otwarto log", &path.display().to_string()]) >= 1, "otwarcie logu w Dzienniku");

        // Profil i operator sesji.
        let _ = app.handle(Message::PickProfile(profile));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
        assert_eq!(log_count(Info, "session", &[&format!("Active QSO Profile: \"{name}\"")]), 1);
        let call = format!("SP{}", &Uuid::now_v7().simple().to_string()[..6]).to_uppercase();
        let _ = app.run(Command::ChangeOperator);
        until(&mut app, App::operator_dialog_open).await;
        let _ = app.handle(Message::OpChoose(Some(call.clone())));
        until(&mut app, |app| !app.operator_dialog_open()).await;
        assert_eq!(log_count(Info, "session", &[&format!("Session operator: {call}")]), 1);

        // Zawody: wejście z nazwą zawodów i profilu, powrót do Standard.
        let catalog = oxilog_core::contest::Catalog::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests"));
        app.toggle_contest();
        app.contest_catalog = catalog;
        app.choose_contest("cq-ww-cw".into());
        app.accept_contest();
        until(&mut app, |app| app.active_contest.as_ref().is_some_and(|c| c.state.is_some())).await;
        let contest = app.active_contest.as_ref().unwrap().name.clone();
        assert_eq!(log_count(Info, "mode", &[&format!("Contest mode: {contest}, profile \"")]).min(1), 1);
        let before = log_count(Info, "mode", &["Standard mode"]);
        app.toggle_contest();
        let _ = app.after_update();
        assert!(log_count(Info, "mode", &["Standard mode"]) > before);
        assert_eq!(log_count(Warn, "mode", &[&name]), 0);

        // Import ADIF.
        let before = log_count(Info, "app", &["Import ADIF zakończony: zaimportowane QSO: 1."]);
        let adif = std::sync::Arc::new(oxilog_core::adif::parse(b"<EOH><CALL:5>DL1AB<QSO_DATE:8>20261201<TIME_ON:4>1200<BAND:3>20M<MODE:2>CW<EOR>").unwrap());
        let progress = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
        let summary = log_count(Info, "adif", &["ADIF import completed: mode=profile, imported=1, duplicates=0, profiles_created=0"]);
        app.core.send(Request::ImportAdif { adif, profile: oxilog_core::ImportProfile::Profile(profile), contests: Default::default(), progress }, Kind::AdifImport);
        until(&mut app, |_| log_count(Info, "app", &["Import ADIF zakończony: zaimportowane QSO: 1."]) > before).await;
        assert!(log_count(Info, "adif", &["ADIF import completed: mode=profile, imported=1, duplicates=0, profiles_created=0"]) > summary, "podsumowanie INFO z trybem");

        // Zamknięcie logu.
        let before = log_count(Info, "app", &["Zamknięto log."]);
        app.core.send(Request::CloseLog, Kind::Close);
        until(&mut app, |app| app.core.log.is_none()).await;
        assert!(log_count(Info, "app", &["Zamknięto log."]) > before);
        drop(app);
        let _ = std::fs::remove_file(path);
    }

    #[tokio::test]
    async fn nieudane_przywrocenie_zawodow_w_dzienniku() {
        use crate::applog::Level::Warn;
        let before = log_count(Warn, "mode", &["Could not restore the contest session"]);
        let (path, _, _) = log_with_profile("Bez sesji").await;
        let settings = Settings { work_mode: WorkMode::Contest, ..Settings::default().upgraded(Lang::Pl) };
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        until(&mut app, |app| app.core.log.is_some()).await;
        assert_eq!(app.settings.work_mode, WorkMode::Standard);
        assert!(log_count(Warn, "mode", &["Could not restore the contest session; Standard mode"]) > before);
        drop(app);
        let _ = std::fs::remove_file(path);
    }

    #[tokio::test]
    async fn wybor_i_usuniecie_aktywnego_profilu_aktualizuja_ustawienia() {
        let (path, log_id, profile) = log_with_profile("Dom").await;
        let (mut app, _task) = App::boot_with(Settings::default(), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1)).await;
        let _task = app.handle(Message::PickProfile(profile));
        until(&mut app, |app| app.settings.last_profiles.get(&log_id) == Some(&profile)).await;
        assert!(app.save_pending);

        let req = Request::DeleteProfile { id: profile, mode: DeleteMode::KeepQsos, confirm: Confirm::No };
        app.core.send(req.clone(), Kind::Confirmable(Box::new(req)));
        until(&mut app, |app| !app.settings.last_profiles.contains_key(&log_id)).await;
        assert_eq!(app.core.log.as_ref().unwrap().session.active_profile(), None);
        drop(app);
        std::fs::remove_file(path).unwrap();
    }

    #[tokio::test]
    async fn przywraca_profil_po_starcie_i_osobno_dla_kazdego_logu() {
        let (a, id_a, home) = log_with_profile("Dom").await;
        let (b, id_b, contest) = log_with_profile("Zawody").await;
        let (mut app, _task) = App::boot_with(Settings::default(), Some(a.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| !log.restore_profile)).await;
        assert_eq!(app.core.log.as_ref().unwrap().session.active_profile(), None);
        let _task = app.handle(Message::PickProfile(home));
        until(&mut app, |app| app.settings.last_profiles.get(&id_a) == Some(&home)).await;

        app.open_log(b.clone());
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.info.log_id == id_b && !log.restore_profile)).await;
        let _task = app.handle(Message::PickProfile(contest));
        until(&mut app, |app| app.settings.last_profiles.get(&id_b) == Some(&contest)).await;
        let saved = app.snapshot();
        drop(app);

        let (mut app, _task) = App::boot_with(saved, None);
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.session.active_profile() == Some(contest))).await;
        let _task = app.handle(Message::Entry(EntryField::Call, "DL1ABC".into()));
        let _task = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
        assert!(app.submit_qso());
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.iter().any(|row| row.profile_id == Some(contest))).await;

        app.open_log(a.clone());
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.session.active_profile() == Some(home))).await;
        drop(app);
        std::fs::remove_file(a).unwrap();
        std::fs::remove_file(b).unwrap();
    }

    /// preserve-ssb-sideband 2.1: emisja z radia trafia do New QSO i zapisanego QSO bez
    /// sprowadzania wstęgi do SSB; tryb cyfrowy radia nie rusza ręcznie wybranego FT8.
    #[tokio::test]
    async fn emisja_z_radia_w_zapisanym_qso() {
        use crate::rig::{RigEvent, RigState};
        let (path, _, profile) = log_with_profile("Radio").await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| !log.restore_profile)).await;
        let _task = app.handle(Message::PickProfile(profile));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
        let rig = |app: &mut App, mode: &str| {
            let _ = app.handle(Message::Rig(RigEvent::State(RigState { freq_hz: 7_100_000, mode: mode.into() })));
            app.core.log.as_ref().unwrap().entry.mode.clone()
        };
        assert_eq!(rig(&mut app, "USB"), "USB");
        assert_eq!(rig(&mut app, "LSB"), "LSB");
        assert_eq!(rig(&mut app, "SSB"), "SSB");
        let _task = app.handle(Message::Entry(EntryField::Call, "DL1ABC".into()));
        assert!(app.submit_qso());
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.iter().any(|r| r.call == "DL1ABC")).await;
        assert_eq!(app.core.log.as_ref().unwrap().rows.iter().find(|r| r.call == "DL1ABC").unwrap().mode, "SSB");
        assert_eq!(rig(&mut app, "USB"), "USB");
        let _task = app.handle(Message::Entry(EntryField::Call, "DL2ABC".into()));
        assert!(app.submit_qso());
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.iter().any(|r| r.call == "DL2ABC")).await;
        assert_eq!(app.core.log.as_ref().unwrap().rows.iter().find(|r| r.call == "DL2ABC").unwrap().mode, "USB");
        let _task = app.handle(Message::Entry(EntryField::Mode, "FT8".into()));
        assert_eq!(rig(&mut app, "PKTUSB"), "FT8", "tryb cyfrowy radia nie zmienia emisji");
        drop(app);
        let _ = std::fs::remove_file(path);
    }

    /// Kolumny pogody kosmicznej zapisanego QSO odczytane prosto z SQLite.
    pub(super) async fn solar_columns(path: &Path, call: &str) -> (Option<i64>, Option<i64>, Option<i64>) {
        use sqlx::Row;
        let url = format!("sqlite://{}?mode=ro", path.display());
        let mut db = <sqlx::SqliteConnection as sqlx::Connection>::connect(&url).await.unwrap();
        let row = sqlx::query("SELECT sfi, k_index, a_index FROM qso WHERE call = ?").bind(call).fetch_one(&mut db).await.unwrap();
        (row.get(0), row.get(1), row.get(2))
    }

    /// add-qso-space-weather 2.2: ważne w chwili QSO wartości w New QSO (zaokrąglone) i z WSJT-X
    /// (pole z rekordu ma pierwszeństwo), QSO z WSJT-X sprzed trzech dni bez wartości, wpis
    /// DEBUG z polami dopisanymi i pominiętymi.
    #[tokio::test]
    async fn pogoda_kosmiczna_w_zapisanym_qso() {
        use crate::wsjtx::WsjtxEvent;
        let (path, _, profile) = log_with_profile("Pogoda").await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| !log.restore_profile)).await;
        let _task = app.handle(Message::PickProfile(profile));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
        let now = crate::online::now();
        let day = 24 * 3600;
        let sw = crate::space_weather::SpaceWeather {
            kp: 2.67,
            kp_time: now - 600,
            ap: 6,
            ap_day: now - now.rem_euclid(day) - day,
            sfi: 145.4,
            sfi_time: now - 3600,
        };
        app.space_weather = Some(sw);
        let save = |app: &mut App, call: &str| {
            let _task = app.handle(Message::Entry(EntryField::Call, call.into()));
            let _task = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
            assert!(app.submit_qso());
        };
        let saved = |app: &App, call: &str| app.core.log.as_ref().unwrap().rows.iter().any(|r| r.call == call);
        save(&mut app, "SP1SWA");
        until(&mut app, |app| saved(app, "SP1SWA")).await;
        assert_eq!(solar_columns(&path, "SP1SWA").await, (Some(145), Some(3), Some(6)), "Kp 2.67 → 3, SFI 145.4 → 145");

        // Nieważny K: pominięty, a wpis DEBUG podaje dopisane i pominięte pola.
        app.space_weather = Some(crate::space_weather::SpaceWeather { kp_time: now - 4 * 3600, ..sw });
        save(&mut app, "SP2SWA");
        until(&mut app, |app| saved(app, "SP2SWA")).await;
        assert_eq!(solar_columns(&path, "SP2SWA").await, (Some(145), None, Some(6)));

        // WSJT-X: SFI z rekordu zostaje, K i A dopisane; QSO sprzed trzech dni bez wartości.
        app.space_weather = Some(sw);
        let adif = |call: &str, t: i64, extra: &str| {
            let time = oxilog_core::time::format_utc(t);
            let (date, hms) = (time[..10].replace('-', ""), time[11..19].replace(':', ""));
            format!(
                "<adif_ver:5>3.1.0<EOH><call:{}>{call}<mode:3>FT8<qso_date:8>{date}<time_on:6>{hms}<band:3>20m<freq:9>14.075250{extra}<EOR>",
                call.len()
            )
        };
        let _ = app.handle(Message::Wsjtx(WsjtxEvent::LoggedAdif { adif: adif("SP3SWA", now - 60, "<SFI:3>150") }));
        until(&mut app, |app| saved(app, "SP3SWA")).await;
        assert_eq!(solar_columns(&path, "SP3SWA").await, (Some(150), Some(3), Some(6)));
        let _ = app.handle(Message::Wsjtx(WsjtxEvent::LoggedAdif { adif: adif("SP4SWA", now - 3 * day, "") }));
        until(&mut app, |app| saved(app, "SP4SWA")).await;
        assert_eq!(solar_columns(&path, "SP4SWA").await, (None, None, None), "QSO sprzed trzech dni");
        // Treść wpisu DEBUG (dodawanego tylko z `--debug`).
        let t = "2026-12-21T13:05:00Z";
        let none = SolarIndices::default();
        let all = SolarIndices { sfi: Some(145), k_index: Some(2), a_index: Some(6) };
        assert_eq!(super::solar_debug_text("DL1ABC", t, none, all), "Space weather for QSO with DL1ABC 2026-12-21T13:05:00Z: SFI=145, K_INDEX=2, A_INDEX=6");
        assert_eq!(
            super::solar_debug_text("DL1ABC", t, none, SolarIndices { k_index: None, ..all }),
            "Space weather for QSO with DL1ABC 2026-12-21T13:05:00Z: SFI=145, A_INDEX=6; skipped K_INDEX"
        );
        let record = SolarIndices { sfi: Some(150), ..none };
        assert_eq!(
            super::solar_debug_text("DL1ABC", t, record, SolarIndices { sfi: Some(150), ..all }),
            "Space weather for QSO with DL1ABC 2026-12-21T13:05:00Z: SFI=150 (record), K_INDEX=2, A_INDEX=6"
        );
        assert_eq!(super::solar_debug_text("DL1ABC", t, none, none), "Space weather for QSO with DL1ABC 2026-12-21T13:05:00Z: none; skipped SFI, K_INDEX, A_INDEX");
        drop(app);
        let _ = std::fs::remove_file(path);
    }

    #[tokio::test]
    async fn usuniety_profil_z_innej_kopii_nie_jest_aktywowany() {
        let (path, log_id, profile) = log_with_profile("SOTA").await;
        let mut book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        book.delete_profile(profile, DeleteMode::KeepQsos, Confirm::No).await.unwrap();
        book.close().await;

        let mut settings = Settings::default();
        settings.last_profiles.insert(log_id, profile);
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| !log.restore_profile)).await;
        assert!(!app.core.profile_restore_pending());
        assert_eq!(app.core.log.as_ref().unwrap().session.active_profile(), None);
        assert!(!app.core.status.as_ref().is_some_and(|(_, error)| *error));
        drop(app);
        std::fs::remove_file(path).unwrap();
    }

    #[tokio::test]
    async fn przywrocony_profil_nie_pomija_wyboru_operatora() {
        let (path, log_id, profile) = log_with_profile("RUN").await;
        let mut settings = Settings { multi_op: true, ..Settings::default() };
        settings.last_profiles.insert(log_id, profile);
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.session.active_profile() == Some(profile))).await;
        let session = &app.core.log.as_ref().unwrap().session;
        assert!(session.operator_pending());
        assert_eq!(session.operator(), None);
        drop(app);
        std::fs::remove_file(path).unwrap();
    }

    pub(super) fn operator_key(key: Named, modifiers: keyboard::Modifiers) -> Event {
        let key = keyboard::Key::Named(key);
        Event::Keyboard(keyboard::Event::KeyPressed {
            modified_key: key.clone(),
            key,
            physical_key: keyboard::key::Physical::Unidentified(keyboard::key::NativeCode::Unidentified),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        })
    }

    #[tokio::test]
    async fn operator_keyboard_confirms_highlight_once_and_uses_typed_call_after_editing() {
        let (path, _, _) = log_with_profile("Operator").await;
        let (mut app, _task) = App::boot_with(Settings::default(), Some(path.clone()));
        until(&mut app, |app| app.core.log.is_some()).await;
        let main = app.main_id;
        let other = window::Id::unique();
        let _ = app.run(Command::ChangeOperator);
        until(&mut app, App::operator_dialog_open).await;
        let _ = app.handle(Message::OpChoose(Some("SP9ABC".into())));
        until(&mut app, |app| !app.operator_dialog_open()).await;
        let _ = app.run(Command::ChangeOperator);
        until(&mut app, App::operator_dialog_open).await;

        app.core.log.as_mut().unwrap().operators = vec!["SP9DEF".into()];
        let _ = app.handle(Message::OpNew("SP9GHI".into()));
        let _ = app.on_event(other, operator_key(Named::ArrowDown, keyboard::Modifiers::COMMAND), false);
        let _ = app.on_event(other, operator_key(Named::Enter, keyboard::Modifiers::empty()), false);
        assert_eq!(app.core.log.as_ref().unwrap().highlighted_operator, None);
        assert!(!app.core.operator_choice_pending());
        let _ = app.on_event(main, operator_key(Named::ArrowDown, keyboard::Modifiers::COMMAND), true);
        assert_eq!(app.core.log.as_ref().unwrap().session.operator(), Some("SP9ABC"));
        let _ = app.on_event(main, operator_key(Named::Enter, keyboard::Modifiers::empty()), true);
        assert!(!app.core.operator_choice_pending());
        let _ = app.handle(Message::OpConfirm);
        let _ = app.handle(Message::OpConfirm);
        assert_eq!(app.core.pending_operator_choices(), 1);
        until(&mut app, |app| !app.operator_dialog_open()).await;
        assert_eq!(app.core.log.as_ref().unwrap().session.operator(), Some("SP9DEF"));

        let _ = app.run(Command::ChangeOperator);
        until(&mut app, App::operator_dialog_open).await;
        let now = oxilog_core::time::parse_utc("2026-12-19T12:34:00Z").unwrap();
        let spot = oxilog_core::spot::parse_line("DX de SP1ABC: 14030.0 DL1ABC CW 1234Z", now).unwrap().0;
        app.spots.add(spot, now);
        let _ = app.handle(Message::SpotClick(app.spots.spots()[0].id));
        let _ = app.handle(Message::EntrySubmit);
        assert!(!app.core.qso_save_pending());
        let _ = app.on_event(main, operator_key(Named::Enter, keyboard::Modifiers::empty()), false);
        assert!(!app.core.operator_choice_pending());
        assert!(app.spot_armed);
        assert!(app.core.log.as_ref().unwrap().entry.call.is_empty());
        let _ = app.on_event(main, operator_key(Named::ArrowDown, keyboard::Modifiers::COMMAND), false);
        let _ = app.handle(Message::OpNew("SP9GHI".into()));
        let _ = app.on_event(main, operator_key(Named::Enter, keyboard::Modifiers::empty()), false);
        until(&mut app, |app| !app.operator_dialog_open()).await;
        assert_eq!(app.core.log.as_ref().unwrap().session.operator(), Some("SP9GHI"));
        drop(app);
        std::fs::remove_file(path).unwrap();
    }

    /// enforce-qso-profile-fields 1.2: w New QSO z aktywnym profilem i w Edycji QSO powiązanego
    /// QSO dane stacji są tylko do odczytu, moc jest edytowalna, a wyjątek z importu zostaje
    /// po edycji mocy. Scenariusze „Moc wpisana przy QSO”, „Niepoprawna moc” i „Dane stacji
    /// w Edycji QSO” (trim-station-fields 3.2).
    #[tokio::test]
    async fn dane_stacji_i_moc_w_formularzach() {
        use oxilog_core::model::QsoRecord;
        let (path, _, profile) = log_with_profile("Dom").await;
        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let imported = Uuid::now_v7();
        let overrides = oxilog_core::StationValues::new().with("my_grid", "JO90").unwrap();
        let qso = oxilog_core::NewQso { call: "DL1ABC".into(), band: Some("20M".into()), mode: "CW".into(), overrides, ..Default::default() };
        let record = QsoRecord { id: imported, profile_id: Some(profile), qso_time: "2026-12-01T12:34:00Z".into(), operator: None, qso, qsl: Default::default(), upload: Default::default(), card_sent: Default::default(), adif_extra: None };
        book.import_qsos(vec![record], None).await.unwrap();
        book.close().await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 1 && !log.profiles.is_empty())).await;
        let _task = app.handle(Message::PickProfile(profile));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;

        // New QSO: dane stacji ignorowane, moc przyjęta i czyszczona po zapisie.
        let _task = app.handle(Message::ToggleStation);
        let _task = app.handle(Message::EntryOverride("my_grid", "KO00".into()));
        let _task = app.handle(Message::EntryOverride("station_call", "SP9ABC/P".into()));
        let _task = app.handle(Message::EntryOverride("my_sig", "WCA".into()));
        let entry = &app.core.log.as_ref().unwrap().entry;
        assert!(entry.overrides.values().all(String::is_empty), "{:?}", entry.overrides);
        assert_eq!(entry.tx_pwr, "", "bez podpowiedzi mocy");
        drop(app.view(app.main_id));
        let _task = app.handle(Message::Entry(EntryField::Call, "DL2ABC".into()));
        let _task = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
        for bad in ["-5", "QRP"] {
            let _task = app.handle(Message::Entry(EntryField::TxPwr, bad.into()));
            assert!(!app.submit_qso());
            let (message, error) = app.core.status.clone().unwrap();
            assert!(error && message.contains("Moc [W]"), "{message}");
        }
        let _task = app.handle(Message::Entry(EntryField::TxPwr, "10".into()));
        let _task = app.handle(Message::EntrySubmit);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 2).await;
        assert_eq!(app.core.log.as_ref().unwrap().entry.tx_pwr, "");
        let _task = app.handle(Message::Entry(EntryField::Call, "DL3ABC".into()));
        let _task = app.handle(Message::EntrySubmit);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 3).await;
        let id_of = |app: &App, call: &str| app.core.log.as_ref().unwrap().rows.iter().find(|r| r.call == call).unwrap().id;
        let (new_id, next_id) = (id_of(&app, "DL2ABC"), id_of(&app, "DL3ABC"));
        let edit_loaded = |app: &App| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some());
        let _task = app.open_edit(new_id);
        until(&mut app, edit_loaded).await;
        let saved = app.core.log.as_ref().unwrap().edit.as_ref().unwrap().qso.clone().unwrap();
        assert_eq!((saved.tx_pwr, saved.overridden.is_empty()), (Some(10.0), true));
        let _task = app.handle(Message::Close(WindowKind::EditQso));
        app.core.log.as_mut().unwrap().edit = None;
        let _task = app.open_edit(next_id);
        until(&mut app, edit_loaded).await;
        assert_eq!(app.core.log.as_ref().unwrap().edit.as_ref().unwrap().tx_pwr, "", "kolejne QSO bez mocy");
        app.core.log.as_mut().unwrap().edit = None;

        // Edycja QSO z wyjątkiem z importu: pole stacji ignorowane, moc z przecinkiem zapisana.
        let _task = app.open_edit(imported);
        until(&mut app, edit_loaded).await;
        assert!(app.core.log.as_ref().unwrap().edit.as_ref().unwrap().has_profile());
        let _task = app.handle(Message::EditOverride("my_grid", String::new()));
        assert_eq!(app.core.log.as_ref().unwrap().edit.as_ref().unwrap().overrides["my_grid"], "JO90");
        drop(app.view(app.main_id));
        let _task = app.handle(Message::Edit(EditField::TxPwr, "-5".into()));
        let _task = app.handle(Message::EditSave);
        assert!(app.core.log.as_ref().unwrap().edit.as_ref().unwrap().error.as_ref().unwrap().contains("Moc [W]"));
        let _task = app.handle(Message::Edit(EditField::TxPwr, "5,5".into()));
        let _task = app.handle(Message::EditSave);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.is_none()).await;
        let _task = app.open_edit(imported);
        until(&mut app, edit_loaded).await;
        let edit = app.core.log.as_ref().unwrap().edit.as_ref().unwrap();
        let saved = edit.qso.as_ref().unwrap();
        assert_eq!((saved.tx_pwr, edit.tx_pwr.as_str(), saved.profile_id), (Some(5.5), "5.5", Some(profile)));
        assert_eq!((saved.station.text("my_grid"), saved.is_overridden("my_grid")), (Some("JO90"), true));
        drop(app);
        let _ = std::fs::remove_file(path);
    }

    /// enforce-qso-profile-fields 3.1, 3.3, 3.4: Auto w pustym logu tworzy profil; plik
    /// z rekordem bez STATION_CALLSIGN jest odrzucany z ERROR w Dzienniku (PL i EN), a import
    /// do wskazanego profilu zapisuje WARN i podsumowanie INFO.
    #[tokio::test]
    async fn cabrillo_profile_filtr_anulowanie_i_dziennik() {
        use crate::cabrillo_app::Action;
        use crate::applog::Level::{Info,Warn,Error};
        let (path, _, _) = log_with_profile("Dom").await;
        let mut book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let mut ids=Vec::new();
        for name in ["A","B"] {
            let station=oxilog_core::StationValues::new().with("station_call","SP9ABC").unwrap().with("contest_id","CQ-WW-CW").unwrap();
            let p=book.create_profile(name,station).await.unwrap();
            book.set_active_profile(p.id).await.unwrap();
            book.save_qso(oxilog_core::NewQso{call:format!("DL1{name}"),mode:"CW".into(),freq_hz:Some(14_030_000),
                rst_sent:Some("599".into()),rst_rcvd:Some("599".into()),stx_string:Some("15".into()),srx_string:Some("14".into()),..Default::default()}).await.unwrap();
            ids.push(p.id);
        }
        book.close().await;
        let (mut app, _task)=App::boot_with(Settings::default().upgraded(Lang::Pl),Some(path.clone()));
        until(&mut app,|a|a.core.log.as_ref().is_some_and(|l|l.profiles.len()==3)).await;
        app.contest_catalog=oxilog_core::contest::Catalog::read(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests"));
        app.core.log.as_mut().unwrap().filter.search="NO-MATCH".into();
        let _task=app.handle(Message::Cmd(Command::ExportCabrillo));
        let send=|a:&mut App,m|{let _task=a.handle(Message::Cabrillo(m));};
        send(&mut app,Action::Profile(ids[0]));
        send(&mut app,Action::Profile(ids[1]));
        until(&mut app,|a|a.core.log.as_ref().unwrap().cabrillo.as_ref().unwrap().rows.is_some()).await;
        let dialog=app.core.log.as_ref().unwrap().cabrillo.as_ref().unwrap();
        assert_eq!(dialog.rows.as_ref().unwrap().len(),1);
        assert_eq!(dialog.rows.as_ref().unwrap()[0].call,"DL1B");
        let token=dialog.token;
        send(&mut app,Action::Category("CHECKLOG".into()));
        drop(app.view(app.main_id));
        send(&mut app,Action::Save);
        assert!(log_count(Warn,"cabrillo",&["LOCATION"])>0 || log_count(Warn,"cabrillo",&["NAME"])>0);
        let private="Private Contact Cabrillo Test";
        for (key,val) in [("NAME",private),("LOCATION","DX"),("ADDRESS-COUNTRY","POLAND")]{
            send(&mut app,Action::Value(key.into(),val.into()));
        }
        send(&mut app,Action::Save);
        assert!(app.core.log.as_ref().unwrap().cabrillo.as_ref().unwrap().busy);
        send(&mut app,Action::Finished(token,None,"CQ-WW-CW".into(),1));
        assert!(!app.core.log.as_ref().unwrap().cabrillo.as_ref().unwrap().busy);
        send(&mut app,Action::Save);
        send(&mut app,Action::Finished(token,Some(Err("write-failure".into())),"CQ-WW-CW".into(),1));
        assert!(log_count(Error,"cabrillo",&["write-failure"])>0);
        send(&mut app,Action::Save);
        send(&mut app,Action::Finished(token,Some(Ok(())),"CQ-WW-CW".into(),1));
        assert!(app.core.log.as_ref().unwrap().cabrillo.is_none());
        assert!(log_count(Info,"app",&["CQ-WW-CW","1"])>0);
        for level in [Info,Warn,Error] {
            for source in ["app","cabrillo"] {assert_eq!(log_count(level,source,&[private]),0);}
        }
        drop(app);
        let _=std::fs::remove_file(path);
    }

    /// preserve-ssb-sideband 1.2: wstęga z pliku przetrwa import do bazy i ponowny eksport,
    /// ogólne SSB nie dostaje SUBMODE, a obie operacje kończą się wpisem INFO bez ostrzeżeń.
    #[tokio::test]
    async fn wstega_ssb_w_imporcie_i_eksporcie() {
        use crate::adif_app::ImportStage;
        use crate::applog::Level::{Info, Warn};
        use oxilog_core::ImportProfile;
        let path = std::env::temp_dir().join(format!("oxilog-ssb-{}.oxilog", Uuid::now_v7()));
        oxilog_core::Log::create_sqlite(&path).await.unwrap().close().await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.is_some()).await;
        let rec = |call: &str, freq: &str, mode: &str, sub: Option<&str>| {
            let sub = sub.map(|s| format!("<SUBMODE:{}>{s}", s.len())).unwrap_or_default();
            format!(
                "<CALL:{}>{call}<QSO_DATE:8>20240501<TIME_ON:4>1830<FREQ:{}>{freq}<MODE:{}>{mode}{sub}<STATION_CALLSIGN:6>SP9SSB<EOR>\n",
                call.len(), freq.len(), mode.len()
            )
        };
        let text = [
            rec("DL1ABC", "7.1", "SSB", Some("USB")),
            rec("DL2ABC", "14.2", "SSB", Some("LSB")),
            rec("DL3ABC", "14.2", "USB", None),
            rec("DL4ABC", "7.1", "LSB", None),
            rec("DL5ABC", "7.1", "SSB", None),
        ]
        .concat();
        let file = std::env::temp_dir().join(format!("oxilog-ssb-{}.adi", Uuid::now_v7()));
        std::fs::write(&file, text).unwrap();
        // Dziennik jest wspólny dla równoległych testów: liczone tylko wpisy tego pliku.
        let ssb_warns = || ["SP9SSB", "SUBMODE", "DL5ABC"].iter().map(|p| log_count(Warn, "adif", &[p])).sum::<usize>();
        let warns = ssb_warns();
        let imported = log_count(Info, "adif", &["ADIF import completed: mode=auto, imported=5, duplicates=0, profiles_created=1"]);
        let _task = app.handle(Message::AdifImportFile(Some(file.clone())));
        let _task = app.handle(Message::AdifParsed(crate::adif_app::read(file.clone())));
        let _task = app.handle(Message::AdifProfile(ImportProfile::Auto));
        let _task = app.handle(Message::AdifImportStart);
        until(&mut app, |app| {
            app.core.log.as_ref().unwrap().adif_import.as_ref().is_some_and(|i| matches!(i.stage, ImportStage::Done { .. }))
                && app.core.log.as_ref().unwrap().rows.len() == 5
        })
        .await;
        assert!(log_count(Info, "adif", &["ADIF import completed: mode=auto, imported=5, duplicates=0, profiles_created=1"]) > imported);
        assert_eq!(ssb_warns(), warns, "brak wstęgi przy SSB nie jest ostrzeżeniem");
        let stored = |app: &App, call: &str| {
            app.core.log.as_ref().unwrap().rows.iter().find(|r| r.call == call).unwrap().mode.clone()
        };
        let modes: Vec<String> = ["DL1ABC", "DL2ABC", "DL3ABC", "DL4ABC", "DL5ABC"].iter().map(|c| stored(&app, c)).collect();
        assert_eq!(modes, ["USB", "LSB", "USB", "LSB", "SSB"]);
        let _task = app.handle(Message::AdifImportClose);

        let out = std::env::temp_dir().join(format!("oxilog-ssb-out-{}.adi", Uuid::now_v7()));
        let _task = app.run(Command::ExportAdif);
        let _task = app.handle(Message::AdifExportFile(Some(out.clone())));
        until(&mut app, |app| app.core.log.as_ref().unwrap().adif_export.is_none()).await;
        let exported = tr!("msg-adif-exported", count = 5, path = out.display().to_string());
        assert!(log_count(Info, "app", &[&exported]) > 0, "INFO po eksporcie");
        let adif = oxilog_core::adif::parse(&std::fs::read(&out).unwrap()).unwrap();
        let pair = |call: &str| {
            let r = adif.records.iter().find(|r| oxilog_core::adif::get(r, "CALL") == Some(call)).unwrap();
            (oxilog_core::adif::get(r, "MODE").map(str::to_owned), oxilog_core::adif::get(r, "SUBMODE").map(str::to_owned))
        };
        let s = |v: &str| Some(v.to_owned());
        assert_eq!(pair("DL1ABC"), (s("SSB"), s("USB")), "USB na 40 m");
        assert_eq!(pair("DL2ABC"), (s("SSB"), s("LSB")), "LSB na 20 m");
        assert_eq!(pair("DL3ABC"), (s("SSB"), s("USB")));
        assert_eq!(pair("DL4ABC"), (s("SSB"), s("LSB")));
        assert_eq!(pair("DL5ABC"), (s("SSB"), None), "ogólne SSB bez SUBMODE");
        assert_eq!(ssb_warns(), warns);
        drop(app);
        for f in [path, file, out] {
            let _ = std::fs::remove_file(f);
        }
    }

    /// add-qso-space-weather 1.4: jeden wpis INFO o utracie ważności K przy kolejnych
    /// sprawdzeniach i ponowny po nowych danych i kolejnej utracie.
    #[test]
    fn utrata_waznosci_pogody_kosmicznej() {
        use crate::applog::Level::Info;
        use oxilog_core::time::parse_utc;
        let t = |s: &str| parse_utc(s).unwrap();
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        // Okres unikalny dla testu, bo Dziennik jest wspólny.
        let sw = crate::space_weather::SpaceWeather {
            kp: 2.0,
            kp_time: t("2031-03-04T18:00:00Z"),
            ap: 6,
            ap_day: t("2031-03-04T00:00:00Z"),
            sfi: 140.0,
            sfi_time: t("2031-03-04T20:00:00Z"),
        };
        app.space_weather = Some(sw);
        app.space_weather_expired.clear();
        let text = "Space weather K_INDEX expired (period ended 2031-03-04T18:00:00Z)";
        let count = || log_count(Info, "online", &[text]);
        let before = count();
        app.check_space_weather(t("2031-03-04T21:30:00Z"));
        assert_eq!(count(), before, "jeszcze ważny");
        app.check_space_weather(t("2031-03-04T21:31:00Z"));
        app.check_space_weather(t("2031-03-04T21:32:00Z"));
        app.check_space_weather(t("2031-03-04T21:40:00Z"));
        assert_eq!(count(), before + 1, "jeden wpis");
        assert_eq!(log_count(Info, "online", &["Space weather A_INDEX expired (day 2031-03-04)"]), 0, "A jeszcze ważne");
        // Nowe dane: K znów ważny, a po kolejnej utracie nowy wpis.
        app.space_weather = Some(crate::space_weather::SpaceWeather { kp_time: t("2031-03-04T21:00:00Z"), ..sw });
        app.check_space_weather(t("2031-03-04T21:45:00Z"));
        app.check_space_weather(t("2031-03-05T00:31:00Z"));
        assert_eq!(log_count(Info, "online", &["Space weather K_INDEX expired (period ended 2031-03-04T21:00:00Z)"]), 1);
        assert_eq!(count(), before + 1);
    }

    #[tokio::test]
    async fn import_adif_auto_i_do_profilu() {
        use crate::adif_app::ImportStage;
        use crate::applog::Level::{Error, Info, Warn};
        use oxilog_core::ImportProfile;
        let path = std::env::temp_dir().join(format!("oxilog-auto-{}.oxilog", Uuid::now_v7()));
        oxilog_core::Log::create_sqlite(&path).await.unwrap().close().await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.is_some()).await;
        assert!(app.core.log.as_ref().unwrap().profiles.is_empty());
        let file = |name: &str, text: &str| {
            let file = std::env::temp_dir().join(format!("oxilog-{name}-{}.adi", Uuid::now_v7()));
            std::fs::write(&file, text).unwrap();
            file
        };
        let first = "<CALL:6>DL1ABC<QSO_DATE:8>20240501<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<STATION_CALLSIGN:6>SP9NEW<MY_GRIDSQUARE:4>JO90<EOR>\n";
        let without = "<CALL:6>DL2ABC<QSO_DATE:8>20240501<TIME_ON:4>1831<BAND:3>20m<MODE:2>CW<OPERATOR:5>SP9OP<EOR>\n";
        let run = |app: &mut App, path: std::path::PathBuf, profile: ImportProfile| {
            let _task = app.handle(Message::AdifImportFile(Some(path.clone())));
            let parsed = crate::adif_app::read(path);
            let _task = app.handle(Message::AdifParsed(parsed));
            let import = app.core.log.as_ref().unwrap().adif_import.as_ref().unwrap();
            assert_eq!(import.profile, ImportProfile::Auto, "Auto domyślnie, także bez profili");
            let _task = app.handle(Message::AdifProfile(profile));
            drop(app.view(app.main_id));
            let _task = app.handle(Message::AdifImportStart);
        };
        let done = |app: &App| app.core.log.as_ref().unwrap().adif_import.as_ref().is_some_and(|i| matches!(i.stage, ImportStage::Done { .. } | ImportStage::Failed { .. }));

        // Rekord bez znaku stacji: cały plik odrzucony, ERROR z treścią z paska stanu.
        let bad = file("bad", &format!("{first}{without}"));
        run(&mut app, bad.clone(), ImportProfile::Auto);
        until(&mut app, done).await;
        let (message, error) = app.core.status.clone().unwrap();
        assert!(error && message.contains("STATION_CALLSIGN: 1, pierwszy to rekord 2.") && message.contains("STATION_CALLSIGN"), "{message}");
        assert!(log_count(Error, "app", &[&message]) > 0);
        crate::i18n::set_lang(Lang::En);
        let en = crate::i18n::core_error(&oxilog_core::Error::MissingStationCall { records: vec![2] });
        assert!(en.contains("field: 1, the first is record 2.") && en.contains("STATION_CALLSIGN") && en.contains("QSO Profile"), "{en}");
        crate::i18n::set_lang(Lang::Pl);
        assert!(app.core.log.as_ref().unwrap().rows.is_empty());
        let _task = app.handle(Message::AdifImportClose);

        // Auto w pustym logu: nowy profil.
        let summary = log_count(Info, "adif", &["ADIF import completed: mode=auto, imported=1, duplicates=0, profiles_created=1"]);
        run(&mut app, file("auto", first), ImportProfile::Auto);
        until(&mut app, done).await;
        until(&mut app, |app| app.core.log.as_ref().unwrap().profiles.len() == 1).await;
        assert!(log_count(Info, "adif", &["ADIF import completed: mode=auto, imported=1, duplicates=0, profiles_created=1"]) > summary);
        let created = app.core.log.as_ref().unwrap().profiles[0].clone();
        assert_eq!(created.name, "SP9NEW JO90");
        let _task = app.handle(Message::AdifImportClose);

        // Ten sam plik z rekordem bez znaku ze wskazanym profilem: WARN dla różnicy lokatora.
        let mut station = created.station.clone();
        station.set("my_grid", "JO82").unwrap();
        let req = Request::EditProfile { id: created.id, name: created.name.clone(), station, confirm: oxilog_core::Confirm::Yes { affected: 1 } };
        app.core.send(req.clone(), Kind::Confirmable(Box::new(req)));
        until(&mut app, |app| app.core.log.as_ref().unwrap().profiles[0].station.text("my_grid") == Some("JO82")).await;
        let warn = log_count(Warn, "adif", &["ADIF import: record 1, profile SP9NEW JO90, MY_GRIDSQUARE: profile JO82, imported JO90"]);
        let more = first.replace("DL1ABC", "DL3ABC");
        run(&mut app, file("chosen", &format!("{more}{without}")), ImportProfile::Profile(created.id));
        until(&mut app, |app| done(app) && app.core.log.as_ref().unwrap().rows.len() == 3).await;
        assert!(log_count(Warn, "adif", &["ADIF import: record 1, profile SP9NEW JO90, MY_GRIDSQUARE: profile JO82, imported JO90"]) > warn);
        assert!(log_count(Info, "adif", &["ADIF import completed: mode=profile, imported=2, duplicates=0, profiles_created=0"]) > 0);
        drop(app);
        let _ = std::fs::remove_file(path);
    }

    /// name-import-profiles-by-contest 1.2: nazwa zawodów z definicji programu trafia do nazwy
    /// profilu utworzonego przez Auto.
    #[tokio::test]
    async fn import_auto_nazywa_profil_zawodami() {
        let path = std::env::temp_dir().join(format!("oxilog-auto-{}.oxilog", Uuid::now_v7()));
        oxilog_core::Log::create_sqlite(&path).await.unwrap().close().await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.is_some()).await;
        app.contest_catalog = oxilog_core::contest::Catalog::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests"));
        let file = std::env::temp_dir().join(format!("oxilog-contest-{}.adi", Uuid::now_v7()));
        std::fs::write(&file, "<CALL:6>DL1ABC<QSO_DATE:8>20241123<TIME_ON:4>1830<BAND:3>20m<MODE:2>CW<STATION_CALLSIGN:6>SP9NEW<CONTEST_ID:8>CQ-WW-CW<EOR>\n").unwrap();
        let _task = app.handle(Message::AdifImportFile(Some(file.clone())));
        let _task = app.handle(Message::AdifParsed(crate::adif_app::read(file.clone())));
        let _task = app.handle(Message::AdifImportStart);
        until(&mut app, |app| app.core.log.as_ref().unwrap().profiles.len() == 1).await;
        assert_eq!(app.core.log.as_ref().unwrap().profiles[0].name, "CQ WW DX CW");
        drop(app);
        let _ = std::fs::remove_file(file);
        let _ = std::fs::remove_file(path);
    }

    /// exact-adif-duplicates 2.3, „Import z duplikatami”: jedno podsumowanie INFO z liczbą
    /// duplikatów, bez wpisów o pojedynczych, i duplikaty w raporcie.
    #[tokio::test]
    async fn import_adif_z_duplikatami_w_dzienniku() {
        use crate::adif_app::ImportStage;
        use crate::applog::Level::{Debug, Error, Info, Warn};
        let path = std::env::temp_dir().join(format!("oxilog-dup-{}.oxilog", Uuid::now_v7()));
        oxilog_core::Log::create_sqlite(&path).await.unwrap().close().await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.is_some()).await;
        let rec = |time: &str| format!("<CALL:6>DL9DUP<QSO_DATE:8>20261220<TIME_ON:{}>{time}<BAND:3>20m<MODE:2>CW<STATION_CALLSIGN:6>SP9DUP<EOR>\n", time.len());
        let text: String = ["183000", "183300", "183000", "1833", "183300"].into_iter().map(rec).collect();
        let file = std::env::temp_dir().join(format!("oxilog-dup-{}.adi", Uuid::now_v7()));
        std::fs::write(&file, text).unwrap();
        let summary = "ADIF import completed: mode=auto, imported=2, duplicates=3, profiles_created=1";
        let before = log_count(Info, "adif", &[summary]);
        let _task = app.handle(Message::AdifImportFile(Some(file.clone())));
        let _task = app.handle(Message::AdifParsed(crate::adif_app::read(file.clone())));
        let _task = app.handle(Message::AdifImportStart);
        until(&mut app, |app| app.core.log.as_ref().unwrap().adif_import.as_ref().is_some_and(|i| matches!(i.stage, ImportStage::Done { .. }))).await;
        assert_eq!(log_count(Info, "adif", &[summary]), before + 1);
        for level in [Debug, Info, Warn, Error] {
            assert_eq!(log_count(level, "adif", &["DL9DUP"]), 0);
        }
        let ImportStage::Done { lines, problems } = &app.core.log.as_ref().unwrap().adif_import.as_ref().unwrap().stage else { panic!() };
        assert!(!lines.iter().any(|l| l.contains("DL9DUP")), "{lines:?}");
        assert!(problems.len() == 3 && problems.iter().all(|p| p.comment.contains("DL9DUP")), "{problems:?}");
        drop(app);
        let _ = std::fs::remove_file(file);
        let _ = std::fs::remove_file(path);
    }

    /// add-adif-profile-name 2.3: eksport całego logu i import w Auto do nowego logu odtwarza
    /// nazwy i dane profili oraz przypisanie QSO, także profili o tych samych danych; 1.1,
    /// „Wysyłka do serwisu”: rekordy dla LoTW, eQSL i Club Log nie mają nazwy profilu.
    #[tokio::test]
    async fn eksport_i_import_calego_logu_z_profilami() {
        use crate::adif_app::ImportStage;
        use crate::applog::Level::Info;
        let source = std::env::temp_dir().join(format!("oxilog-src-{}.oxilog", Uuid::now_v7()));
        let mut book = oxilog_core::Logbook::new(oxilog_core::Log::create_sqlite(&source).await.unwrap(), false);
        let station = |grid: &str| oxilog_core::StationValues::new().with("station_call", "SP9ABC").unwrap().with("my_grid", grid).unwrap();
        let mut expected = Vec::new();
        for (i, (name, grid)) in [("SP DX 2025", "JO90"), ("SP DX 2026", "JO90"), ("Góry Świętokrzyskie", "KO00")].into_iter().enumerate() {
            let profile = book.create_profile(name, station(grid)).await.unwrap();
            book.set_active_profile(profile.id).await.unwrap();
            for n in 0..2 {
                let call = format!("DL{i}AB{n}");
                let q = book.save_qso(oxilog_core::NewQso { call: call.clone(), freq_hz: Some(14_025_000), mode: "CW".into(), ..Default::default() }).await.unwrap();
                for record in [crate::lotw::record(&q), crate::eqsl::record(&q, None), crate::clublog::record(&q)] {
                    assert!(record.contains(&call) && !record.contains("OXILOG") && !record.contains(name), "{record}");
                }
                expected.push((call, name.to_owned(), profile.station.clone()));
            }
        }
        let file = std::env::temp_dir().join(format!("oxilog-src-{}.adi", Uuid::now_v7()));
        book.export_adif_file(None, &file, None).await.unwrap();
        book.close().await;

        let path = std::env::temp_dir().join(format!("oxilog-dst-{}.oxilog", Uuid::now_v7()));
        oxilog_core::Log::create_sqlite(&path).await.unwrap().close().await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.is_some()).await;
        let summary = "ADIF import completed: mode=auto, imported=6, duplicates=0, profiles_created=3";
        let before = log_count(Info, "adif", &[summary]);
        let _task = app.handle(Message::AdifImportFile(Some(file.clone())));
        let _task = app.handle(Message::AdifParsed(crate::adif_app::read(file.clone())));
        let _task = app.handle(Message::AdifImportStart);
        until(&mut app, |app| {
            let log = app.core.log.as_ref().unwrap();
            log.adif_import.as_ref().is_some_and(|i| matches!(i.stage, ImportStage::Done { .. })) && log.rows.len() == 6 && log.profiles.len() == 3
        })
        .await;
        assert_eq!(log_count(Info, "adif", &[summary]), before + 1);
        let log = app.core.log.as_ref().unwrap();
        let mut restored: Vec<_> = log
            .rows
            .iter()
            .map(|r| {
                let p = log.profiles.iter().find(|p| Some(p.id) == r.profile_id).unwrap();
                (r.call.clone(), p.name.clone(), p.station.clone())
            })
            .collect();
        restored.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(restored, expected);
        drop(app);
        for f in [source, file, path] {
            let _ = std::fs::remove_file(f);
        }
    }

    /// add-qso-edit-profile-picker 2.1: podgląd danych stacji z wybranego profilu, powrót do
    /// zapisanego profilu z jego wyjątkiem, anulowanie, zapis z wpisem INFO i QSO bez profilu.
    #[tokio::test]
    async fn wybor_profilu_w_edycji_qso() {
        use crate::applog::Level::Info;
        use oxilog_core::model::{QsoRecord, SentState, UploadStatus};
        async fn open(app: &mut App, id: Uuid) {
            let _task = app.open_edit(id);
            until(app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
        }
        fn shown(app: &App, column: &str) -> (String, bool) {
            let log = app.core.log.as_ref().unwrap();
            log.edit.as_ref().unwrap().station_value(&log.profiles, column)
        }
        let (path, _, home) = log_with_profile("Dom").await;
        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let station = |call: &str, grid: &str| oxilog_core::StationValues::new().with("station_call", call).unwrap().with("my_grid", grid).unwrap();
        let away = book.create_profile("Wakacje", station("SP9ABC/P", "JO82")).await.unwrap().id;
        let (linked, loose) = (Uuid::now_v7(), Uuid::now_v7());
        let call = format!("DL{}", &linked.simple().to_string()[26..]).to_uppercase();
        let record = |id, call: &str, profile_id, overrides, code| QsoRecord {
            id,
            profile_id,
            qso_time: "2026-12-01T12:34:00Z".into(),
            operator: None,
            qso: oxilog_core::NewQso { call: call.into(), band: Some("20M".into()), mode: "CW".into(), overrides, ..Default::default() },
            qsl: Default::default(),
            upload: UploadStatus { clublog: SentState { code, date: None }, ..Default::default() },
            card_sent: Default::default(),
            adif_extra: None,
        };
        let exception = oxilog_core::StationValues::new().with("my_grid", "JO91").unwrap();
        let records = vec![record(linked, &call, Some(home), exception, Some('Y')), record(loose, "OK1ABC", None, station("SP9OLD", "JO70"), None)];
        book.import_qsos(records, None).await.unwrap();
        book.close().await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 2 && log.profiles.len() == 2)).await;
        let grid = |app: &App, id| app.core.log.as_ref().unwrap().rows.iter().find(|r| r.id == id).unwrap().station.text("my_grid").map(str::to_owned);

        // Podgląd i anulowanie: QSO bez zmian.
        open(&mut app, linked).await;
        assert_eq!(shown(&app, "my_grid"), ("JO91".into(), true));
        let _task = app.handle(Message::EditQsoProfile(away));
        assert_eq!((shown(&app, "my_grid"), shown(&app, "station_call")), (("JO82".into(), false), ("SP9ABC/P".into(), false)));
        drop(app.view(app.main_id));
        let _task = app.handle(Message::EditQsoProfile(home));
        assert_eq!(shown(&app, "my_grid"), ("JO91".into(), true), "powrót do zapisanego profilu");
        assert_eq!(app.core.log.as_ref().unwrap().edit.as_ref().unwrap().new_profile(), None);
        let _task = app.handle(Message::EditQsoProfile(away));
        let _task = app.handle(Message::EditCancel);
        open(&mut app, linked).await;
        assert_eq!(app.core.log.as_ref().unwrap().edit.as_ref().unwrap().profile, Some(home));

        // Zapis: nowe dane stacji na liście i wpis o zmianie po wysłaniu do Club Log.
        let _task = app.handle(Message::EditQsoProfile(away));
        let _task = app.handle(Message::EditSave);
        until(&mut app, |app| grid(app, linked).as_deref() == Some("JO82")).await;
        let entry = format!("QSO with {call} at 2026-12-01 12:34 UTC was changed after upload to Club Log");
        assert_eq!(log_count(Info, "app", &[&entry]), 1);

        // QSO bez profilu: pola stacji edytowalne do chwili wyboru profilu.
        open(&mut app, loose).await;
        assert!(!app.core.log.as_ref().unwrap().edit.as_ref().unwrap().has_profile());
        drop(app.view(app.main_id));
        let _task = app.handle(Message::EditOverride("my_grid", "KN09".into()));
        assert_eq!(app.core.log.as_ref().unwrap().edit.as_ref().unwrap().overrides["my_grid"], "KN09");
        let _task = app.handle(Message::Edit(EditField::TxPwr, "5".into()));
        let _task = app.handle(Message::EditQsoProfile(away));
        assert!(app.core.log.as_ref().unwrap().edit.as_ref().unwrap().has_profile());
        drop(app.view(app.main_id));
        let _task = app.handle(Message::EditSave);
        until(&mut app, |app| grid(app, loose).as_deref() == Some("JO82")).await;
        open(&mut app, loose).await;
        let saved = app.core.log.as_ref().unwrap().edit.as_ref().unwrap().qso.clone().unwrap();
        assert_eq!((saved.profile_id, saved.station.text("station_call"), saved.overridden.is_empty()), (Some(away), Some("SP9ABC/P"), true));
        assert_eq!(saved.tx_pwr, Some(5.0), "moc zostaje przy zmianie profilu");
        drop(app);
        let _ = std::fs::remove_file(path);
    }

    /// trim-station-fields 3.3: „Pozycja z lokatora profilu”, „Zmiana aktywnego profilu” i „Profil
    /// bez pozycji” na mapie.
    #[tokio::test]
    async fn pozycja_stacji_z_aktywnego_profilu() {
        let (path, _, no_grid) = log_with_profile("Bez lokatora").await;
        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let mut with_grid = Vec::new();
        for (name, grid) in [("Dom", "KN09"), ("SOTA", "JO90")] {
            let station = oxilog_core::StationValues::new().with("station_call", "SP9ABC").unwrap().with("my_grid", grid).unwrap();
            with_grid.push((book.create_profile(name, station).await.unwrap().id, oxilog_core::geo::grid_center(grid)));
        }
        book.close().await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 3)).await;
        let _task = app.handle(Message::Entry(EntryField::Grid, "JO62".into()));
        for (profile, expected) in with_grid.into_iter().chain([(no_grid, None)]) {
            let _task = app.handle(Message::PickProfile(profile));
            until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
            let (me, dx) = crate::map::positions(&app);
            assert_eq!(me, expected);
            assert!(dx.is_some());
        }
        drop(app);
        let _ = std::fs::remove_file(path);
    }

    /// add-qso-edit-profile-picker 2.2: QSO przeniesione z profilu zawodów znika z ich wyniku.
    #[tokio::test]
    async fn przeniesienie_qso_poza_zawody() {
        let (mut app, path, catalog) = app_in_test_contest("test-region").await;
        let home = app.core.log.as_ref().unwrap().profiles.iter().find(|p| p.name == "Dom").unwrap().id;
        let contest = app.active_contest.as_ref().unwrap().profile;
        assert_ne!(home, contest);
        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let adif = "<EOH><call:6>DL1ABC<mode:2>CW<qso_date:8>20261110<time_on:6>200000<band:3>20m<EOR>";
        let id = book.save_logged_adif(adif, Some(contest), None).await.unwrap().unwrap().qso.id;
        book.close().await;
        // QSO dopisane obok programu: zestawienie odświeża też zawody.
        app.core.send(Request::WorkedSummary, Kind::Load);
        until(&mut app, |app| app_summary(app).qsos == 1).await;
        let _task = app.open_edit(id);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
        let _task = app.handle(Message::EditQsoProfile(home));
        let _task = app.handle(Message::EditSave);
        until(&mut app, |app| app_summary(app).qsos == 0).await;
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);
    }

    /// add-online-services 3.1, 3.2: stany wysłania w Edycji QSO (zapis i ponowny odczyt każdego
    /// stanu) oraz wpis INFO po zmianie QSO wysłanego do Club Log.
    #[tokio::test]
    async fn stany_wyslania_w_edycji_qso() {
        use crate::applog::Level::Info;
        use oxilog_core::model::{QsoRecord, SentState, SentView, UploadService, UploadStatus};
        let (path, _, profile) = log_with_profile("Dom").await;
        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let id = Uuid::now_v7();
        let yes = |date: &str| SentState { code: Some('Y'), date: Some(date.into()) };
        book.import_qsos(
            vec![QsoRecord {
                id,
                profile_id: Some(profile),
                qso_time: "2026-12-01T12:34:00Z".into(),
                operator: None,
                qso: oxilog_core::NewQso { call: "DL1ABC".into(), band: Some("20M".into()), mode: "CW".into(), rst_rcvd: Some("579".into()), ..Default::default() },
                qsl: Default::default(),
                upload: UploadStatus { lotw: yes("20261201"), eqsl: SentState::default(), clublog: yes("20261202") },
                card_sent: Default::default(),
                adif_extra: None,
            }],
            None,
        )
        .await
        .unwrap();
        book.close().await;

        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 1)).await;
        let edit_loaded = |app: &App| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some());
        let saved = |app: &App| app.core.log.as_ref().unwrap().edit.is_none();

        // Poprawka raportu w QSO wysłanym do Club Log: stan M i wpis INFO (scenariusz „Wpis po poprawce”).
        let before = log_count(Info, "app", &["DL1ABC", "12:34 UTC", "Club Log"]);
        let _task = app.open_edit(id);
        until(&mut app, edit_loaded).await;
        assert_eq!(app.core.log.as_ref().unwrap().edit.as_ref().unwrap().upload[2].view, SentView::Sent);
        let _task = app.handle(Message::Edit(EditField::RstRcvd, "559".into()));
        let _task = app.handle(Message::EditSave);
        until(&mut app, saved).await;
        until(&mut app, |_| log_count(Info, "app", &["DL1ABC", "12:34 UTC", "Club Log"]) > before).await;

        // Każdy stan każdego serwisu: zapis z formularza i ponowny odczyt w oknie.
        let mut cases = Vec::new();
        for service in UploadService::ALL {
            for view in [SentView::Excluded, SentView::Sent, SentView::Pending] {
                cases.push((service, view));
            }
        }
        cases.push((UploadService::ClubLog, SentView::Modified));
        for (service, view) in cases {
            let _task = app.open_edit(id);
            until(&mut app, edit_loaded).await;
            let _task = app.handle(Message::EditSent(service, view));
            let date = if view == SentView::Sent { "2026-12-05" } else { "" };
            let _task = app.handle(Message::Edit(EditField::SentDate(service), date.into()));
            let _task = app.handle(Message::EditSave);
            until(&mut app, saved).await;
            let _task = app.open_edit(id);
            until(&mut app, edit_loaded).await;
            let edit = app.core.log.as_ref().unwrap().edit.as_ref().unwrap();
            assert_eq!(edit.upload[service as usize].view, view, "{service:?}");
            assert_eq!(edit.upload[service as usize].date, date, "{service:?} {view:?}");
            let _task = app.handle(Message::Close(WindowKind::EditQso));
            app.core.log.as_mut().unwrap().edit = None;
        }
        drop(app);
        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let q = book.qso(id).await.unwrap();
        assert_eq!(q.rst_rcvd.as_deref(), Some("559"));
        assert_eq!(q.upload.lotw, SentState::default());
        assert_eq!(q.upload.clublog.code, Some('M'));
        book.close().await;
        let _ = std::fs::remove_file(&path);
    }

    /// add-lotw-qso-details 1.3, 2.3, 3.1: hrabstwo w Edycji QSO oraz import pliku LoTW z danymi
    /// korespondenta: raport, WARN o nadpisanym DXCC i odświeżona lista QSO.
    #[tokio::test]
    async fn hrabstwo_i_dane_korespondenta_z_lotw() {
        use crate::applog::Level::Warn;
        use oxilog_core::model::{DxccFields, QsoRecord};
        use oxilog_core::qsl::QslSource;
        let (path, _, profile) = log_with_profile("Dom").await;
        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let id = Uuid::now_v7();
        let dxcc = DxccFields { dxcc: Some(96), ..Default::default() };
        let qso = oxilog_core::NewQso { call: "J61SY".into(), band: Some("160M".into()), mode: "FT8".into(), dxcc, ..Default::default() };
        let record = QsoRecord { id, profile_id: Some(profile), qso_time: "2026-11-10T22:15:00Z".into(), operator: None, qso, qsl: Default::default(), upload: Default::default(), card_sent: Default::default(), adif_extra: None };
        book.import_qsos(vec![record], None).await.unwrap();
        book.close().await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 1)).await;

        // Wpisanie hrabstwa (ze spacją na końcu) i wyczyszczenie.
        for (typed, saved) in [("CT,Hartford ", Some("CT,Hartford")), ("", None)] {
            let _task = app.open_edit(id);
            until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
            let _task = app.handle(Message::Edit(EditField::Cnty, typed.into()));
            drop(app.view(app.main_id));
            let _task = app.handle(Message::EditSave);
            until(&mut app, |app| app.core.log.as_ref().unwrap().edit.is_none()).await;
            let _task = app.open_edit(id);
            until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
            assert_eq!(app.core.log.as_ref().unwrap().edit.as_ref().unwrap().cnty, saved.unwrap_or_default());
            assert_eq!(app.core.log.as_ref().unwrap().edit.as_ref().unwrap().qso.as_ref().unwrap().cnty.as_deref(), saved);
            let _task = app.handle(Message::Close(WindowKind::EditQso));
            app.core.log.as_mut().unwrap().edit = None;
        }

        let text = "LoTW: J61SY 2026-11-10 22:15 UTC: DXCC 96 -> 97";
        let data = |source: &str| format!("<eoh><CALL:5>J61SY<BAND:4>160M<MODE:3>FT8<QSO_DATE:8>20261110<TIME_ON:6>221500<QSL_RCVD:1>Y<DXCC:3>097<CQZ:2>08<GRIDSQUARE:4>FK93<NOTES:{}>{source}<EOR>", source.len()).into_bytes();
        let line = |n: usize| tr!("report-qsl-details", count = n);
        // eQSL: bez wiersza raportu o danych korespondenta i bez zmian.
        app.core.send(Request::ImportConfirmations { source: QslSource::Eqsl, data: data("eqsl"), cty: None }, Kind::Load);
        until(&mut app, |app| app.core.log.as_ref().unwrap().report.is_some()).await;
        let report = app.core.log.as_mut().unwrap().report.take().unwrap().lines;
        assert!(!report.contains(&line(0)) && !report.contains(&line(1)), "{report:?}");
        assert_eq!(log_count(Warn, "services", &[text]), 0);
        // LoTW: WARN o DXCC, bez WARN o strefie wpisanej w puste pole.
        app.core.send(Request::ImportConfirmations { source: QslSource::Lotw, data: data("lotw"), cty: None }, Kind::Load);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows[0].grid.as_deref() == Some("FK93")).await;
        let report = app.core.log.as_mut().unwrap().report.take().unwrap().lines;
        assert!(report.contains(&line(1)), "{report:?}");
        assert_eq!(log_count(Warn, "services", &[text]), 1);
        assert_eq!(log_count(Warn, "services", &["LoTW: J61SY", "CQZ"]), 0);
        // Te same wartości ponownie: bez nowych wpisów.
        app.core.send(Request::ImportConfirmations { source: QslSource::Lotw, data: data("lotw"), cty: None }, Kind::Load);
        until(&mut app, |app| app.core.log.as_ref().unwrap().report.is_some()).await;
        assert!(app.core.log.as_ref().unwrap().report.as_ref().unwrap().lines.contains(&line(0)));
        assert_eq!(log_count(Warn, "services", &[text]), 1);
        drop(app);
        let _ = std::fs::remove_file(&path);
    }

    /// add-vucc-award 5.2: VUCC nadąża za zapisem, edycją, importem ADIF i LoTW, zmianą profilu,
    /// nadpisaniem własnego lokatora i usunięciem QSO; 3.2: WARN o lokatorze przy imporcie pliku
    /// i przy pobraniu.
    #[tokio::test]
    async fn vucc_po_zmianach_logu() {
        use crate::applog::Level::Warn;
        use crate::awards::Award;
        use crate::state::QslKind;
        use crate::ui::awards_view::AwardsMsg;
        use oxilog_core::qsl::QslSource;
        /// `(lokatory 144 MHz, lokatory Satellite, QSO do uzupełnienia)`; `+` = potwierdzony.
        fn vucc(app: &App) -> (String, String, u64) {
            let s = app.core.log.as_ref().unwrap().vucc.as_ref().unwrap();
            let list = |c: usize| s.squares(c).iter().map(|(g, c)| format!("{g}{}", if *c { "+" } else { "" })).collect::<Vec<_>>().join(" ");
            (list(1), list(16), s.incomplete())
        }
        async fn expect(app: &mut App, squares: &str, satellite: &str, incomplete: u64) {
            let want = (squares.to_owned(), satellite.to_owned(), incomplete);
            for _ in 0..250 {
                let _task = app.after_update();
                if vucc(app) == want {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            assert_eq!(vucc(app), want);
        }
        async fn edit(app: &mut App, id: Uuid, changes: Vec<Message>) {
            let _task = app.open_edit(id);
            until(app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
            for m in changes {
                let _task = app.handle(m);
            }
            drop(app.view(app.main_id));
            let _task = app.handle(Message::EditSave);
            until(app, |app| app.core.log.as_ref().unwrap().edit.is_none()).await;
        }

        let (path, _, profile) = log_with_profile("Dom").await;
        // QSO bez profilu i bez własnego lokatora.
        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let adif = "<EOH><call:5>OK1AB<gridsquare:4>JO70<mode:3>FT8<qso_date:8>20261110<time_on:6>200000<band:2>2m<EOR>";
        let loose = book.save_logged_adif(adif, None, None).await.unwrap().unwrap().qso.id;
        book.close().await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1)).await;
        expect(&mut app, "JO70", "", 1).await;
        let _task = app.handle(Message::PickProfile(profile));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
        let _task = app.update(Message::Cmd(Command::ShowWindow(WindowKind::Awards)));
        let _task = app.after_update();
        let window = app.os_windows[&WindowKind::Awards];
        let _task = app.update(Message::Awards(AwardsMsg::Select(Award::Vucc)));
        let _task = app.update(Message::Awards(AwardsMsg::VuccCategory(1)));
        drop(app.view(window));

        // Zapis nowego QSO.
        for (field, value) in [(EntryField::Call, "DL1ABC"), (EntryField::Freq, "144050"), (EntryField::Grid, "JO90ab")] {
            let _task = app.handle(Message::Entry(field, value.into()));
        }
        let _task = app.handle(Message::EntrySubmit);
        expect(&mut app, "JO70 JO90", "", 2).await;
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 2).await;
        let id = app.core.log.as_ref().unwrap().rows.iter().find(|r| r.call == "DL1ABC").unwrap().id;

        // Lokator poprawiony według karty.
        edit(&mut app, id, vec![Message::Edit(EditField::Grid, "JO91".into()), Message::EditQsl(QslKind::Card, oxilog_core::model::QslRcvd::Yes)]).await;
        expect(&mut app, "JO70 JO91+", "", 2).await;
        drop(app.view(window));
        // „Oznaczenie łączności satelitarnej” i „Wyczyszczenie propagacji”.
        edit(&mut app, id, vec![Message::Edit(EditField::PropMode, "SAT".into()), Message::Edit(EditField::SatName, "RS-44 ".into())]).await;
        expect(&mut app, "JO70", "JO91+", 2).await;
        let _task = app.open_edit(id);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
        let e = app.core.log.as_mut().unwrap().edit.take().unwrap();
        assert_eq!((e.prop_mode.as_str(), e.sat_name.as_str()), ("SAT", "RS-44"));
        edit(&mut app, id, vec![Message::Edit(EditField::PropMode, String::new()), Message::Edit(EditField::SatName, String::new())]).await;
        expect(&mut app, "JO70 JO91+", "", 2).await;

        // Import ADIF.
        let adif = "<EOH><call:5>OM1AB<gridsquare:4>JN98<mode:2>CW<qso_date:8>20261110<time_on:6>221500<band:2>2m<EOR>";
        let adif = std::sync::Arc::new(oxilog_core::adif::parse(adif.as_bytes()).unwrap());
        app.core.send(Request::ImportAdif { adif, profile: oxilog_core::ImportProfile::Profile(profile), contests: Default::default(), progress: Default::default() }, Kind::AdifImport);
        expect(&mut app, "JN98 JO70 JO91+", "", 3).await;

        // Potwierdzenie LoTW z innym lokatorem: z pliku i pobrane.
        let data = b"<eoh><CALL:5>OM1AB<BAND:2>2M<MODE:2>CW<QSO_DATE:8>20261110<TIME_ON:6>221500<QSL_RCVD:1>Y<GRIDSQUARE:4>JN99<EOR>".to_vec();
        let text = "LoTW: OM1AB 2026-11-10 22:15 UTC: grid JN98 in the log, JN99 in LoTW";
        app.core.send(Request::ImportConfirmations { source: QslSource::Lotw, data: data.clone(), cty: None }, Kind::Load);
        expect(&mut app, "JN98+ JO70 JO91+", "", 3).await;
        assert_eq!(log_count(Warn, "services", &[text]), 1);
        let download = Request::ApplyDownload { key: "lotw".into(), source: QslSource::Lotw, data, at: "20261221".into(), cty: None };
        app.core.send(download, Kind::Service(crate::services::ServiceId::Lotw));
        until(&mut app, |_| log_count(Warn, "services", &[text]) == 2).await;

        // Własny lokator w profilu, potem nadpisany w QSO bez profilu.
        let station = oxilog_core::StationValues::new().with("station_call", "SP9ABC").unwrap().with("my_grid", "KN09").unwrap();
        let confirm = Confirm::Yes { affected: 2 };
        let req = Request::EditProfile { id: profile, name: "Dom".into(), station, confirm };
        app.core.send(req.clone(), Kind::Confirmable(Box::new(req)));
        expect(&mut app, "JN98+ JO70 JO91+", "", 1).await;
        edit(&mut app, loose, vec![Message::EditOverride("my_grid", "KN09".into())]).await;
        expect(&mut app, "JN98+ JO70 JO91+", "", 0).await;

        // Usunięcie QSO i widok w obu językach.
        app.core.send(Request::DeleteQso { id }, Kind::QsoDeleted(id));
        expect(&mut app, "JN98+ JO70", "", 0).await;
        for lang in [Lang::En, Lang::Pl] {
            crate::i18n::set_lang(lang);
            for category in [0, 1, 16] {
                let _task = app.update(Message::Awards(AwardsMsg::VuccCategory(category)));
                drop(app.view(window));
            }
        }
        app.core.log.as_mut().unwrap().vucc = Err("test".into());
        drop(app.view(window));
        drop(app);
        let _ = std::fs::remove_file(&path);
    }

    /// Synchroniczne okna plików w obsłudze zdarzeń przerywały program na macOS (panika winit
    /// w zagnieżdżonej pętli zdarzeń okna zapisu); kod aplikacji używa tylko `AsyncFileDialog`.
    #[test]
    fn okna_plikow_tylko_asynchroniczne() {
        let needle = ["rfd::", "FileDialog"].concat();
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for entry in std::fs::read_dir(&src).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                assert!(!text.contains(&needle), "synchroniczne okno pliku w {}", path.display());
            }
        }
    }

    /// rename-project-to-oxilog 3.2: log `log.oxilog` utworzony, zapisany i otwierany ponownie
    /// z menu, jako ostatni log i z argumentu uruchomienia.
    #[tokio::test]
    async fn log_oxilog_tworzenie_i_ponowne_otwarcie() {
        let dir = std::env::temp_dir().join(format!("oxilog-plik-{}", Uuid::now_v7()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("log.oxilog");
        let rows = |app: &App| app.core.log.as_ref().map(|log| log.rows.len());

        // Utworzenie nowego logu (jak z ekranu startowego) i zapamiętanie go jako ostatniego.
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        let _ = app.handle(Message::CreateLogAt(None));
        assert!(app.core.log.is_none() && !path.exists(), "anulowane okno zapisu nic nie tworzy");
        let _ = app.handle(Message::CreateLogAt(Some(path.clone())));
        until(&mut app, |app| app.core.log.is_some()).await;
        assert!(path.is_file());
        let mut settings = app.settings.clone();
        settings.last_log = app.core.last_log.clone();
        assert_eq!(settings.last_log.as_deref(), Some(path.as_path()));
        drop(app);

        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let station = oxilog_core::StationValues::new().with("station_call", "SP9ABC").unwrap();
        let profile = book.create_profile("Domyślny", station).await.unwrap().id;
        book.close().await;

        // Ponowne otwarcie z menu Log → Otwórz i zapis QSO.
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        let _ = app.handle(Message::OpenLogAt(None));
        assert!(app.core.log.is_none(), "anulowane okno otwierania nic nie otwiera");
        let _ = app.handle(Message::OpenLogAt(Some(path.clone())));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1)).await;
        let _ = app.handle(Message::PickProfile(profile));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
        let _ = app.handle(Message::Entry(EntryField::Call, "DL1ABC".into()));
        let _ = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
        let _ = app.handle(Message::EntrySubmit);
        until(&mut app, |app| rows(app) == Some(1)).await;
        drop(app);

        // Start z ostatnim logiem i start z plikiem w argumencie.
        let (mut app, _task) = App::boot_with(settings, None);
        until(&mut app, |app| rows(app) == Some(1)).await;
        drop(app);
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| rows(app) == Some(1)).await;
        drop(app);

        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let qsos = book.qsos().await.unwrap();
        assert_eq!(qsos.iter().map(|q| q.call.as_str()).collect::<Vec<_>>(), ["DL1ABC"]);
        book.close().await;
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// refine-operator-picker 2.1: bez multi-op Esc w oknie Operator wybiera „brak operatora”.
    #[tokio::test]
    async fn esc_w_oknie_operatora_wybiera_brak_operatora() {
        let (path, _, profile) = log_with_profile("Operator").await;
        let (mut app, _task) = App::boot_with(Settings::default(), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1)).await;
        let _ = app.handle(Message::PickProfile(profile));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
        let (main, other) = (app.main_id, window::Id::unique());
        let _ = app.run(Command::ChangeOperator);
        until(&mut app, App::operator_dialog_open).await;
        let _ = app.handle(Message::OpChoose(Some("SP9ABC".into())));
        until(&mut app, |app| !app.operator_dialog_open()).await;
        let save = |app: &mut App, call: &str| {
            let _ = app.handle(Message::Entry(EntryField::Call, call.into()));
            let _ = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
            let _ = app.handle(Message::EntrySubmit);
        };
        save(&mut app, "DL1ABC");
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1).await;

        // Okno Operator przy gotowych danych w New QSO, z wyróżnieniem i wpisywanym znakiem.
        let _ = app.run(Command::ChangeOperator);
        until(&mut app, App::operator_dialog_open).await;
        let _ = app.handle(Message::Entry(EntryField::Call, "OK1ABC".into()));
        app.core.log.as_mut().unwrap().operators = vec!["SP9DEF".into()];
        let _ = app.on_event(main, operator_key(Named::ArrowDown, keyboard::Modifiers::COMMAND), false);
        let _ = app.handle(Message::OpNew("SP9GH".into()));
        // Esc w innym oknie nie zmienia wyboru.
        let _ = app.on_event(other, operator_key(Named::Escape, keyboard::Modifiers::empty()), false);
        assert!(app.operator_dialog_open() && !app.core.operator_choice_pending());
        // Esc z fokusem w polu (przechwycony) i powtórzenia podczas zapisu: jedno żądanie.
        for _ in 0..3 {
            let _ = app.on_event(main, operator_key(Named::Escape, keyboard::Modifiers::empty()), true);
        }
        assert_eq!(app.core.pending_operator_choices(), 1);
        until(&mut app, |app| !app.operator_dialog_open()).await;
        let log = app.core.log.as_ref().unwrap();
        assert_eq!(log.session.operator(), None);
        assert_eq!(log.entry.call, "OK1ABC", "Esc nie czyści New QSO pod dialogiem");
        save(&mut app, "OK1ABC");
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 2).await;
        drop(app);

        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let qsos = book.qsos().await.unwrap();
        let op = |call: &str| qsos.iter().find(|q| q.call == call).unwrap().operator.clone();
        assert_eq!(op("DL1ABC").as_deref(), Some("SP9ABC"), "wcześniejsze QSO zachowuje operatora");
        assert_eq!(op("OK1ABC"), None);
        book.close().await;
        let _ = std::fs::remove_file(&path);
    }

    /// refine-operator-picker 2.2: przy multi-op Esc zostawia okno Operator otwarte i nic nie robi w tle.
    #[tokio::test]
    async fn esc_przy_multi_op_zostawia_okno() {
        let (path, _, _) = log_with_profile("Operator").await;
        let (mut app, _task) = App::boot_with(Settings { multi_op: true, ..Settings::default() }, Some(path.clone()));
        until(&mut app, App::operator_dialog_open).await;
        let main = app.main_id;
        let _ = app.handle(Message::Entry(EntryField::Call, "OK1ABC".into()));
        let _ = app.handle(Message::OpNew("SP9X".into()));
        for captured in [false, true] {
            let _ = app.on_event(main, operator_key(Named::Escape, keyboard::Modifiers::empty()), captured);
        }
        assert!(app.operator_dialog_open() && !app.core.operator_choice_pending());
        let log = app.core.log.as_ref().unwrap();
        assert_eq!((log.entry.call.as_str(), log.new_operator.as_str()), ("OK1ABC", "SP9X"));
        // Nawigacja i Enter nadal wybierają operatora.
        app.core.log.as_mut().unwrap().operators = vec!["SP9DEF".into()];
        let _ = app.on_event(main, operator_key(Named::ArrowDown, keyboard::Modifiers::COMMAND), false);
        let _ = app.on_event(main, operator_key(Named::Enter, keyboard::Modifiers::empty()), false);
        until(&mut app, |app| !app.operator_dialog_open()).await;
        assert_eq!(app.core.log.as_ref().unwrap().session.operator(), Some("SP9DEF"));
        drop(app);
        let _ = std::fs::remove_file(&path);
    }

    #[tokio::test]
    async fn operator_keyboard_can_retry_after_rejected_choice() {
        let (path, _, _) = log_with_profile("Operator").await;
        let (mut app, _task) = App::boot_with(Settings { multi_op: true, ..Settings::default() }, Some(path.clone()));
        until(&mut app, App::operator_dialog_open).await;
        let _ = app.handle(Message::OpNew("SP9DEF".into()));
        let _ = app.handle(Message::OpChoose(None));
        until(&mut app, |app| !app.core.operator_choice_pending()).await;
        assert!(app.operator_dialog_open());
        assert_eq!(app.core.log.as_ref().unwrap().new_operator, "SP9DEF");
        let _ = app.handle(Message::OpConfirm);
        until(&mut app, |app| !app.operator_dialog_open()).await;
        assert_eq!(app.core.log.as_ref().unwrap().session.operator(), Some("SP9DEF"));
        drop(app);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn edycja_numeru_zawodow_odrzuca_nieprawidlowa_wartosc() {
        assert_eq!(parse_contest_serial(" 132 ", "SRX").unwrap(), Some(132));
        assert_eq!(parse_contest_serial("", "SRX").unwrap(), None);
        assert_eq!(parse_contest_serial("0", "SRX").unwrap(), Some(0));
        for value in ["12A", "-1"] {
            assert!(parse_contest_serial(value, "SRX").unwrap_err().contains("SRX"));
        }
    }

    #[tokio::test]
    async fn sesja_zawodow_zapis_qso_i_powrot() {
        use crate::dxcc_state::{Mark, SpotMarks};
        use crate::ui::SpotLook;

        let path = std::env::temp_dir().join(format!("oxilog-contest-{}.sqlite", Uuid::now_v7()));
        let mut book = oxilog_core::Logbook::new(oxilog_core::Log::create_sqlite(&path).await.unwrap(), false);
        let home = book.create_profile("Dom", oxilog_core::StationValues::new().with("station_call", "SP9ABC").unwrap()).await.unwrap();
        book.set_active_profile(home.id).await.unwrap();
        let home_qso = book.save_qso(NewQso {
            call: "JA1ABC".into(), freq_hz: Some(14_025_000), band: Some("20M".into()), mode: "CW".into(),
            ..Default::default()
        }).await.unwrap();
        let other_station = home.station.clone().with("contest_id", "CQ-WW-CW").unwrap();
        let other = book.create_profile("Drugi profil CQ WW", other_station).await.unwrap();
        book.set_active_profile(other.id).await.unwrap();
        let other_qso = book.save_qso(NewQso {
            call: "JA1ABC".into(), freq_hz: Some(14_025_000), band: Some("20M".into()), mode: "CW".into(),
            srx_string: Some("25".into()),
            dxcc: oxilog_core::model::DxccFields { dxcc: Some(339), cqz: Some(25), ..Default::default() },
            ..Default::default()
        }).await.unwrap();
        book.close().await;

        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        let catalog_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests");
        app.cty = Some(std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()));
        app.big_cty = app.cty.clone();
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 2 && log.dxcc.is_loaded())).await;
        let _task = app.handle(Message::PickProfile(home.id));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(home.id)).await;
        let _task = app.handle(Message::FilterProfile(QsoTable::Log, Some(Some(home.id))));

        let now = unix_now();
        let spot = oxilog_core::spot::Spot { id: 0, time: now, dx_call: "JA1ABC".into(), freq_hz: 14_025_000, band: Some("20M"),
            mode: Some("CW"), spotter: String::new(), comment: String::new(), sota_ref: None, info: Default::default(), sources: Vec::new(), mode_source: Default::default(), outside: false };
        assert!(app.spots.add(spot.clone(), now));
        assert!(app.spots.add(oxilog_core::spot::Spot { band: Some("40M"), freq_hz: 7_025_000, ..spot }, now));
        app.spots_changed = true;
        let spot = app.spots.spots().iter().find(|spot| spot.band == Some("20M")).unwrap().clone();
        let spot_40m = app.spots.spots().iter().find(|spot| spot.band == Some("40M")).unwrap().clone();
        let _task = app.update(Message::SpotClick(spot.id));
        let selected = app.spot_selected;
        assert_eq!(selected, Some(spot.id));
        let standard_marks = app.spot_look(&spot);
        assert_eq!(standard_marks, SpotLook { marks: SpotMarks {
            row: Some(Mark::Unconfirmed), band: Some(Mark::Unconfirmed), mode: Some(Mark::Unconfirmed), sota: None,
        }, ..SpotLook::default() });
        let dupe = SpotLook { dupe: true, ..SpotLook::default() };

        app.toggle_contest();
        app.contest_catalog = oxilog_core::contest::Catalog::read(&catalog_path);
        app.cancel_contest();
        assert_eq!(app.settings.work_mode, WorkMode::Standard);
        app.toggle_contest();
        app.contest_catalog = oxilog_core::contest::Catalog::read(&catalog_path);
        app.choose_contest("cq-ww-cw".into());
        app.accept_contest();
        until(&mut app, |app| app.active_contest.as_ref().is_some_and(|contest| contest.state.is_some())).await;
        let profile = app.active_contest.as_ref().unwrap().profile;
        assert_ne!(profile, home.id);
        assert_eq!(app.core.log.as_ref().unwrap().filter.profile, Some(Some(profile)));
        assert_eq!(app.core.log.as_ref().unwrap().active_profile().unwrap().station.text("contest_id"), Some("CQ-WW-CW"));

        let _task = app.handle(Message::Entry(EntryField::Call, "JA1ABC".into()));
        let _task = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
        let _task = app.handle(Message::ContestGroup { sent: true, value: "15".into() });
        assert_eq!(app.exchange_values(false).get("zone").map(String::as_str), Some("25"));
        let (sender, mut commands) = tokio::sync::mpsc::unbounded_channel();
        app.rig_cmd = Some(sender);
        app.settings.rig.enabled = true;
        app.rig_state = Some(crate::rig::RigState { freq_hz: 14_025_000, mode: "CW".into() });
        app.settings.messages.run[0].text = "CQ {MYCALL}".into();
        app.settings.messages.search[0].text = "{CALL} {EXCH}".into();
        for expected in ["CQ SP9ABC", "JA1ABC 15"] {
            let _task = app.handle(Message::SendCwMacro(1));
            assert_eq!(commands.try_recv().unwrap(), crate::rig::RigCommand::SendMorse(crate::rig::MorseText::parse(expected).unwrap()));
            assert!(!app.core.qso_save_pending());
            let _task = app.handle(Message::ToggleRun);
        }
        // Powrót na Run wyczyścił wpis; `update` uzupełnia też domyślne raporty.
        let _task = app.update(Message::Entry(EntryField::Call, "JA1ABC".into()));
        app.rig_state = None;
        app.rig_cmd = None;
        app.settings.rig.enabled = false;
        app.cw_until = None;
        let multiplier = SpotLook { marks: SpotMarks { row: Some(Mark::New), ..Default::default() }, multiplier: true, dupe: false };
        assert_eq!(app.spot_look(&spot), multiplier);
        let _task = app.handle(Message::ContestGroup { sent: false, value: "41".into() });
        let _task = app.contest_enter();
        assert!(app.core.status.as_ref().is_some_and(|(message, error)| *error && message.contains(&tr!("contest-zone"))));
        assert!(app.cw_error.is_none());
        let _task = app.handle(Message::ContestGroup { sent: false, value: "25".into() });
        let _task = app.contest_enter();
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.iter().any(|row| row.profile_id == Some(profile))).await;
        let log = app.core.log.as_ref().unwrap();
        let row = log.rows.iter().find(|row| row.profile_id == Some(profile)).unwrap();
        let id = row.id;
        assert_eq!(row.station.text("contest_id"), Some("CQ-WW-CW"));
        assert!(!row.is_overridden("contest_id"));
        assert_eq!(row.stx_string.as_deref(), Some("15"));
        assert_eq!(row.srx_string.as_deref(), Some("25"));
        until(&mut app, |app| app.active_contest.as_ref().is_some_and(|active| active.state.is_some())).await;
        assert_eq!(app.spot_look(&spot), dupe);
        let summary = || app_summary(&app);
        // SP9ABC (EU) – JA1ABC (AS): 3 punkty, mnożniki JA i strefa 25 na 20 m.
        let s = summary();
        assert_eq!((s.qsos, s.points, s.score()), (1, Some(3), Some(6)));
        assert_eq!(s.bands.iter().map(|b| (b.band.as_str(), b.multipliers)).collect::<Vec<_>>(), [("20M", 2)]);
        let mut saved = app.settings.clone();
        saved.last_profiles.insert(app.core.log.as_ref().unwrap().info.log_id, home.id);

        let _task = app.handle(Message::Entry(EntryField::Call, "JA1ABC".into()));
        for mode in [WindowMode::Multi, WindowMode::Single] {
            app.set_mode(mode);
            let _task = app.after_update();
            let log = app.core.log.as_ref().unwrap();
            assert_eq!(log.view.iter().map(|&i| log.rows[i].id).collect::<Vec<_>>(), [id]);
            assert_eq!(log.last.1.iter().map(|&i| log.rows[i].id).collect::<Vec<_>>(), [id]);
        }

        let _task = app.open_edit(id);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|edit| edit.qso.is_some())).await;
        let _task = app.handle(Message::Edit(EditField::Band, "40M".into()));
        let _task = app.handle(Message::Edit(EditField::Freq, "7025".into()));
        let _task = app.handle(Message::EditSave);
        until(&mut app, |app| app.spot_look(&spot) == multiplier).await;
        until(&mut app, |app| app_summary(app).bands.iter().any(|b| b.band == "40M")).await;
        assert_eq!(app_summary(&app).bands.iter().map(|b| (b.band.as_str(), b.qsos)).collect::<Vec<_>>(), [("40M", 1)]);

        assert_eq!(app.spot_look(&spot_40m), dupe);
        let _task = app.open_edit(id);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|edit| edit.qso.is_some())).await;
        let _task = app.handle(Message::EditDelete);
        let _task = app.handle(Message::EditDeleteConfirm(false));
        assert_eq!(app.spot_look(&spot_40m), dupe);
        let _task = app.handle(Message::EditDelete);
        let _task = app.handle(Message::EditDeleteConfirm(true));
        until(&mut app, |app| app.spot_look(&spot_40m) == multiplier).await;
        until(&mut app, |app| app_summary(app).qsos == 0).await;
        assert_eq!(app_summary(&app).multipliers, []);
        assert_eq!(app.core.log.as_ref().unwrap().rows.iter().map(|row| row.id).collect::<Vec<_>>(), [home_qso.id, other_qso.id]);

        app.toggle_contest();
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(home.id)).await;
        assert_eq!(app.core.log.as_ref().unwrap().filter.profile, Some(Some(home.id)));
        assert_eq!(app.spot_look(&spot), standard_marks);

        app.toggle_contest();
        app.contest_catalog = oxilog_core::contest::Catalog::read(&catalog_path);
        app.choose_contest("cq-ww-cw".into());
        let _task = app.handle(Message::ContestProfile(Some(other.id)));
        app.accept_contest();
        until(&mut app, |app| app.active_contest.as_ref().is_some_and(|active| active.profile == other.id && active.state.is_some())).await;
        // QSO drugiego profilu zapisano bez kontynentu: zaliczone, ale bez oceny punktów.
        let s = app_summary(&app);
        assert_eq!((s.qsos, s.points, s.unscored), (1, Some(0), 1));
        // Spóźniona odpowiedź poprzedniej sesji nie nadpisuje bieżącego wyniku.
        let late = oxilog_core::contest::ContestQso {
            call: "DL1ABC".into(), band: Some("20M".into()), mode: "CW".into(), dxcc: Some(230),
            contest_id: Some("CQ-WW-CW".into()), ..Default::default()
        };
        let mut fx = Effects { contest_rows: Some((profile, vec![late.clone(), late])), ..Effects::default() };
        app.update_contest(&mut fx);
        assert_eq!(app_summary(&app).qsos, 1);
        assert_eq!(app.spot_look(&spot), dupe);
        assert_eq!(app.spot_look(&spot_40m), multiplier);
        assert_eq!(app.spots.get(spot.id), Some(&spot));
        assert_eq!(app.spot_selected, selected);
        drop(app);

        let (mut reopened, _task) = App::boot_with(saved, Some(path.clone()));
        reopened.contest_catalog = oxilog_core::contest::Catalog::read(&catalog_path);
        until(&mut reopened, |app| app.active_contest.as_ref().is_some_and(|contest| contest.state.is_some())).await;
        assert_eq!(reopened.active_contest.as_ref().unwrap().profile, profile);
        assert_eq!((app_summary(&reopened).qsos, app_summary(&reopened).points), (0, Some(0)));
        assert_eq!(reopened.core.log.as_ref().unwrap().session.active_profile(), Some(profile));
        drop(reopened);
        std::fs::remove_file(path).unwrap();
    }

    #[tokio::test]
    async fn wyglad_z_polecenia_dla_wszystkich_okien() {
        use crate::settings::ThemePref;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        let other = window::Id::unique();
        assert_eq!(app.theme(app.main_id), ThemePref::default().theme());
        for (pref, expected) in [(ThemePref::Dark, Some(iced::Theme::Dark)), (ThemePref::Light, Some(iced::Theme::Light)), (ThemePref::System, None)] {
            // Polecenie działa także bez otwartego logu.
            assert!(app.core.log.is_none());
            let _task = app.run(Command::SetTheme(pref));
            assert_eq!(app.settings.theme, pref);
            assert_eq!(app.theme(app.main_id), expected);
            assert_eq!(app.theme(other), expected);
        }
        let _task = app.run(Command::SetTheme(ThemePref::Dark));
        assert_eq!(app.snapshot().theme, ThemePref::Dark);
    }

    #[tokio::test]
    async fn wyglad_w_pasku_menu_okno() {
        use crate::settings::ThemePref;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        app.settings.theme = ThemePref::Dark;
        let items: Vec<_> = crate::menubar::entries(&app, "menu-window").into_iter().filter(|e| matches!(e.command, Command::SetTheme(_))).collect();
        // „Systemowy” tylko na macOS (add-platforms D11).
        assert_eq!(items.len(), if cfg!(target_os = "macos") { 3 } else { 2 });
        assert!(app.core.log.is_none() && items.iter().all(|e| e.enabled));
        let checked: Vec<_> = items.iter().filter(|e| e.label.starts_with('✓')).map(|e| e.command).collect();
        assert!(matches!(checked.as_slice(), [Command::SetTheme(ThemePref::Dark)]));
        assert!(items[0].label.contains(&tr!(ThemePref::default().menu_key())) && items[0].label.contains(&tr!("menu-theme")));
    }

    #[tokio::test]
    async fn about_window_without_log() {
        for mode in [WindowMode::Single, WindowMode::Multi] {
            let settings = Settings { window_mode: mode, ..Settings::default().upgraded(Lang::Pl) };
            let (mut app, _task) = App::boot_with(settings, None);
            assert!(app.core.log.is_none());
            let entries = crate::menubar::entries(&app, "menu-help");
            assert_eq!(entries.len(), 5, "Pomoc, Lista zmian, Sprawdź aktualizacje, O programie i Dziennik");
            let about = &entries[3];
            assert!(about.enabled);
            assert_eq!(about.label, tr!("menu-about"));
            for open in [true, false, true] {
                let _task = app.run(about.command);
                let _task = app.after_update();
                assert_eq!(app.ws.is_open(WindowKind::About), open);
                assert_eq!(app.os_windows.contains_key(&WindowKind::About), open);
                assert!(!app.ws.dock().panes().contains(&WindowKind::About));
                if open {
                    let id = app.os_windows[&WindowKind::About];
                    assert_eq!(app.title(id), "OxiLog", "pasek tytułu okna O programie");
                    // add-about-window 2.3: zmiana wyglądu przy otwartym oknie zmienia jego motyw;
                    // przy ustawieniu System motyw należy do systemu (iced rysuje okno ponownie).
                    use crate::settings::ThemePref;
                    for (pref, theme) in [
                        (ThemePref::Light, Some(iced::Theme::Light)),
                        (ThemePref::Dark, Some(iced::Theme::Dark)),
                        (ThemePref::Light, Some(iced::Theme::Light)),
                        (ThemePref::System, None),
                    ] {
                        let _task = app.run(Command::SetTheme(pref));
                        assert_eq!(app.theme(id), theme, "{pref:?}");
                        assert!(app.ws.is_open(WindowKind::About), "okno zostaje otwarte");
                    }
                }
            }
        }
    }

    /// add-help-documents 2.1 i 2.2: polecenia menu Pomoc bez logu otwierają osobne okna, które
    /// mogą być otwarte razem; ponowne polecenie ich nie zamyka.
    #[tokio::test]
    async fn okna_pomoc_i_lista_zmian() {
        let docs = [WindowKind::Help, WindowKind::Changelog];
        for mode in [WindowMode::Single, WindowMode::Multi] {
            let settings = Settings { window_mode: mode, ..Settings::default().upgraded(Lang::Pl) };
            let (mut app, _task) = App::boot_with(settings, None);
            assert!(app.core.log.is_none());
            let entries = crate::menubar::entries(&app, "menu-help");
            let commands: Vec<Command> = entries.iter().map(|e| e.command).collect();
            assert_eq!(
                commands,
                [
                    Command::ShowWindow(WindowKind::Help),
                    Command::ShowWindow(WindowKind::Changelog),
                    Command::CheckUpdates,
                    Command::ToggleWindow(WindowKind::About),
                    Command::ToggleWindow(WindowKind::AppLog),
                ]
            );
            assert!(entries.iter().all(|e| e.enabled), "dostępne bez logu");
            let window = crate::menubar::entries(&app, "menu-window");
            assert!(!window.iter().any(|e| docs.iter().any(|k| e.command == Command::ShowWindow(*k) || e.command == Command::ToggleWindow(*k))));

            let panes = app.ws.dock().panes();
            for kind in docs {
                let _task = app.update(Message::Cmd(Command::ShowWindow(kind)));
                let _task = app.after_update();
                let id = app.os_windows[&kind];
                let _task = app.update(Message::Cmd(Command::ShowWindow(kind)));
                let _task = app.after_update();
                assert_eq!(app.os_windows.get(&kind), Some(&id), "to samo okno po ponownym poleceniu");
                drop(app.view(id));
            }
            assert!(docs.iter().all(|k| app.ws.is_open(*k) && app.os_windows.contains_key(k)), "oba naraz, {mode:?}");
            assert_eq!(app.ws.dock().panes(), panes, "układ ramek bez zmian");
            let titles = docs.map(|k| app.title(app.os_windows[&k]));
            assert_eq!(titles, ["Pomoc – OxiLog", "Lista zmian – OxiLog"]);

            let id = app.os_windows[&WindowKind::Help];
            let _task = app.update(Message::Event(id, iced::Event::Window(window::Event::CloseRequested), false));
            let _task = app.after_update();
            assert!(!app.ws.is_open(WindowKind::Help) && !app.os_windows.contains_key(&WindowKind::Help));
            assert!(app.os_windows.contains_key(&WindowKind::Changelog), "drugie okno zostaje");
        }
        let en = crate::i18n::Localizer::new(Lang::En);
        let names = ["window-help", "window-changelog", "menu-check-updates", "menu-about", "window-app-log"].map(|k| en.format(k, None));
        assert_eq!(names, ["Help", "Changelog", "Check for updates…", "About OxiLog", "Program log"]);
    }

    /// add-help-documents 1.1: odnośnik spoza http i https nie trafia do systemu, tylko do Dziennika.
    #[tokio::test]
    async fn odnosnik_do_pliku_nie_jest_otwierany() {
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        let status = app.core.status.clone();
        let _task = app.update(Message::OpenUrl("shortcuts.md".into()));
        let expected = "Link shortcuts.md not opened: only http and https links are supported";
        let logged = crate::applog::with(|l| {
            l.shown(crate::applog::Level::Debug).any(|e| e.level == crate::applog::Level::Warn && e.source == "app" && e.text == expected)
        });
        assert!(logged);
        assert_eq!(app.core.status, status, "bez błędu na pasku stanu");
    }

    /// add-clublog-upload 1.1, scenariusz „Brak tokenu”: polecenie niedostępne, a sekcja
    /// wskazuje brak tokenu; po wpisaniu tokenu polecenie jest dostępne.
    #[tokio::test]
    async fn club_log_bez_tokenu() {
        use crate::secret::Secret;
        use crate::services::ServiceId;
        use crate::state::ClubLogEdit;
        let (path, _, _) = log_with_profile("Dom").await;
        let settings = Settings { window_mode: WindowMode::Multi, ..Settings::default().upgraded(Lang::Pl) };
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        until(&mut app, |app| app.core.log.is_some()).await;
        let _task = app.handle(Message::ClubLogEdit(ClubLogEdit::Enabled(true)));
        assert!(!app.settings.services.clublog.has_token());
        let upload = |app: &App| app.service_menu().into_iter().find(|c| c.command == Command::ServiceUpload(ServiceId::ClubLog)).unwrap();
        let cmd = upload(&app);
        assert!(!cmd.enabled, "bez tokenu polecenie niedostępne");
        assert!(cmd.label.contains("Club Log"), "{}", cmd.label);
        let _task = app.run(Command::Settings);
        let _task = app.after_update();
        let _task = app.handle(Message::SettingsTab(SettingsTab::Services));
        drop(app.view(app.os_windows[&WindowKind::Settings]));
        assert!(tr!("settings-clublog-no-token").contains("token"));
        let _task = app.handle(Message::ClubLogEdit(ClubLogEdit::Token(Secret::new("cl_token"))));
        assert!(upload(&app).enabled);
        drop(app);
        let _ = std::fs::remove_file(&path);
    }

    /// add-callbook-lookup 2.2, scenariusz „Karta bez otwartego logu”: karta Serwisy z sekcjami
    /// QRZ.com i HamQTH, zmiany od razu w ustawieniach i stanie serwisu, wpis INFO bez hasła.
    #[tokio::test]
    async fn karta_serwisy_bez_logu() {
        use crate::services::{ServiceId, ServiceState};
        use crate::state::LoginEdit;
        let settings = Settings { window_mode: WindowMode::Multi, ..Settings::default().upgraded(Lang::Pl) };
        let (mut app, _task) = App::boot_with(settings, None);
        assert!(app.core.log.is_none());
        let _task = app.run(Command::Settings);
        let _task = app.after_update();
        let _task = app.handle(Message::SettingsTab(SettingsTab::Services));
        let id = app.os_windows[&WindowKind::Settings];
        drop(app.view(id));
        for edit in [
            LoginEdit::Enabled(true),
            LoginEdit::Login("sp9abc".into()),
            LoginEdit::Password(crate::secret::Secret::new("tajne-hamqth")),
        ] {
            let _task = app.handle(Message::ServiceLogin(ServiceId::HamQth, edit));
        }
        drop(app.view(id));
        let saved = app.snapshot().services;
        assert!(saved.hamqth.enabled && saved.hamqth.has_credentials());
        assert_eq!(saved.hamqth.login, "sp9abc");
        assert!(!saved.qrz.enabled);
        let cfg = ServiceId::HamQth.account(&app.settings).config;
        assert_eq!(app.services.state(ServiceId::HamQth, &cfg), ServiceState::Ready);
        // Zmiana danych logowania czyści odrzucenie (add-online-services).
        app.services.set(ServiceId::HamQth, ServiceState::AuthRejected { at: 1 });
        let _task = app.handle(Message::ServiceLogin(ServiceId::HamQth, LoginEdit::Password(crate::secret::Secret::new("nowe"))));
        assert_eq!(app.services.state(ServiceId::HamQth, &cfg), ServiceState::Ready);
        let _task = app.handle(Message::ServiceLogin(ServiceId::HamQth, LoginEdit::Enabled(false)));
        assert_eq!(app.services.state(ServiceId::HamQth, &cfg), ServiceState::Disabled);
        let lines: Vec<String> = crate::applog::with(|l| l.shown(crate::applog::Level::Debug).map(|e| e.line()).filter(|t| t.contains("HamQTH")).collect());
        assert!(lines.iter().any(|t| t.contains("HamQTH: service enabled")), "{lines:?}");
        assert!(lines.iter().any(|t| t.contains("HamQTH: service disabled")), "{lines:?}");
        assert!(lines.iter().all(|t| !t.contains("tajne-hamqth") && !t.contains("nowe")), "{lines:?}");
        assert!(app.service_menu().iter().all(|c| !c.service.is_callbook()), "callbooki nie mają poleceń w menu");
    }

    /// reorganize-help-contest-menus 1.1: kolejność menu paska, przełącznik trybu w menu
    /// Contest (nieaktywny bez logu, Ctrl+L bez logu nie zmienia trybu), Dziennik w menu Pomoc
    /// i brak obu pozycji w menu Okno.
    #[tokio::test]
    async fn menu_contest_i_pomoc() {
        let titles: Vec<&str> = crate::menubar::MENUS.iter().map(|m| m.title).collect();
        assert_eq!(titles, ["menu-log", "menu-sync", "menu-operator", "menu-contest", "menu-awards", "menu-qsl", "menu-window", "menu-settings", "menu-help"]);
        let en = crate::i18n::Localizer::new(Lang::En);
        let names: Vec<String> = titles.iter().map(|t| en.format(t, None)).collect();
        assert_eq!(names, ["Log", "Sync", "Operator", "Contest", "Awards", "QSL", "Window", "Settings", "Help"]);
        let pl = crate::i18n::Localizer::new(Lang::Pl);
        assert_eq!([pl.format("menu-contest", None), pl.format("menu-qsl", None)], ["Contest", "QSL"], "te same nazwy po polsku");

        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        let has = |app: &App, menu: &str, cmd: Command| crate::menubar::entries(app, menu).into_iter().find(|e| e.command == cmd);
        let window = crate::menubar::entries(&app, "menu-window");
        assert!(!window.iter().any(|e| e.command == Command::ToggleWorkMode || e.command == Command::ToggleWindow(WindowKind::AppLog)), "menu Okno bez obu pozycji");
        let toggle = has(&app, "menu-contest", Command::ToggleWorkMode).expect("przełącznik w menu Contest");
        assert_eq!(toggle.shortcut.as_deref(), Some("Ctrl+L"));
        assert!(!toggle.enabled, "bez logu nieaktywny");
        let contest: Vec<_> = crate::menubar::entries(&app, "menu-contest").into_iter().map(|e| e.command).collect();
        assert_eq!(contest, [Command::ToggleWorkMode, Command::NewContest, Command::ExportCabrillo]);
        let new = has(&app, "menu-contest", Command::NewContest).unwrap();
        assert!(!new.enabled && new.shortcut.is_none(), "bez logu nieaktywne");
        assert_eq!([pl.format("menu-new-contest", None), en.format("menu-new-contest", None)], ["Nowe zawody…", "New contest…"]);
        let _task = app.run(Command::NewContest);
        assert!(app.contest_picker.is_none(), "bez logu bez okna");
        assert!(has(&app, "menu-help", Command::ToggleWindow(WindowKind::AppLog)).unwrap().enabled, "Dziennik bez logu");
        let _task = app.run(Command::ToggleWorkMode);
        assert_eq!(app.settings.work_mode, WorkMode::Standard, "Ctrl+L bez logu nie zmienia trybu");
        assert!(app.contest_pending.is_none());
    }

    #[tokio::test]
    async fn okno_dziennika_zawsze_osobne_i_bez_logu() {
        use crate::applog::Level;
        for mode in [WindowMode::Single, WindowMode::Multi] {
            let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
            app.set_mode(mode);
            let _task = app.after_update();
            assert!(app.core.log.is_none());
            // Pozycja w menu Pomoc dostępna bez logu (reorganize-help-contest-menus).
            let item = crate::menubar::entries(&app, "menu-help")
                .into_iter()
                .find(|e| matches!(e.command, Command::ToggleWindow(WindowKind::AppLog)))
                .expect("pozycja Dziennik");
            assert!(item.enabled && item.label.contains(&tr!("window-app-log")) && !item.label.starts_with('✓'));
            let _task = app.run(Command::ToggleWindow(WindowKind::AppLog));
            let _task = app.after_update();
            assert!(app.ws.is_open(WindowKind::AppLog), "{mode:?}");
            assert!(app.os_windows.contains_key(&WindowKind::AppLog), "okno systemowe w trybie {mode:?}");
            assert!(!app.ws.dock().panes().contains(&WindowKind::AppLog), "nie jest ramką");
            assert!(crate::menubar::entries(&app, "menu-help").iter().any(|e| matches!(e.command, Command::ToggleWindow(WindowKind::AppLog)) && e.label.starts_with('✓')));
            // Filtr progu.
            assert_eq!(app.app_log_level, Level::Info);
            let _task = app.update(Message::AppLogLevel(Level::Warn));
            assert_eq!(app.app_log_level, Level::Warn);
            // Zamknięcie okna systemowego.
            let id = app.os_windows[&WindowKind::AppLog];
            let _task = app.update(Message::Event(id, iced::Event::Window(window::Event::CloseRequested), false));
            assert!(!app.ws.is_open(WindowKind::AppLog) && !app.os_windows.contains_key(&WindowKind::AppLog));
        }
    }

    /// add-awards 3.1: Dyplomy zawsze w osobnym oknie, tylko przy otwartym logu.
    /// explain-dxcc-callsign-matches 2.1 i 2.2: podgląd KL7 → KL7S → KL7AR w otwartym oknie DXCC,
    /// zapis z New QSO z danymi podglądu i statystyki DXCC oraz WAZ z zapisanych pól.
    #[tokio::test]
    async fn podglad_i_zapis_dopasowan_dxcc() {
        use crate::awards::{ClosedAward, Group, Key};
        let (path, _, profile) = log_with_profile("Dom").await;
        let settings = Settings { window_mode: WindowMode::Multi, ..Settings::default().upgraded(Lang::Pl) };
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        let cty = std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap());
        app.cty = Some(cty.clone());
        app.big_cty = app.cty.clone();
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1 && log.dxcc.is_loaded())).await;
        let _task = app.handle(Message::PickProfile(profile));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
        let _task = app.run(Command::ToggleWindow(WindowKind::Dxcc));
        let _task = app.after_update();
        let id = app.os_windows[&WindowKind::Dxcc];
        for call in ["KL7", "KL7S", "KL7AR", "DL/SP9ABC/P", "RA0LQ/MM"] {
            let _task = app.handle(Message::Entry(EntryField::Call, call.into()));
            drop(app.view(id));
        }
        // Zapis KL7AR i RA0LQ/MM z New QSO.
        for (n, call) in ["KL7AR", "RA0LQ/MM"].into_iter().enumerate() {
            let _task = app.handle(Message::Entry(EntryField::Call, call.into()));
            let _task = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
            let _task = app.handle(Message::EntrySubmit);
            until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == n + 1).await;
        }
        let log = app.core.log.as_ref().unwrap();
        assert!(log.dxcc.entity(291).is_some() && log.dxcc.zone(4).is_some(), "stan DXCC z zapisanych pól");
        assert!(log.dxcc.entity(6).is_none(), "Alaska tylko w podglądzie prefiksu");
        let waz = log.awards.closed(ClosedAward::Waz);
        assert!(waz.cell(Key::Num(4), "20M", Group::Cw).is_some(), "WAZ ze strefy pełnego znaku");
        assert!(waz.cell(Key::Num(1), "20M", Group::Cw).is_none());
        drop(app);
        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let qsos = book.qsos().await.unwrap();
        let get = |call: &str| qsos.iter().find(|q| q.call == call).unwrap().dxcc.clone();
        let ar = get("KL7AR");
        assert_eq!((ar.dxcc, ar.cont.as_deref(), ar.cqz, ar.ituz), (Some(291), Some("NA"), Some(4), Some(7)));
        assert_eq!(oxilog_core::model::DxccFields::from_info(&cty.explain("KL7AR").unwrap().info), ar, "zapis jak podgląd");
        assert_eq!(get("RA0LQ/MM").dxcc, None, "stacja morska bez kraju DXCC");
        book.close().await;
        let _ = std::fs::remove_file(&path);
    }

    /// add-qso-propagation-entry 2.2 i 3.2: sekcja New QSO, dwa QSO przez satelitę, nieznany
    /// kod, spot, pola w Edycji QSO i błędna własna lista w QSO bez profilu.
    #[tokio::test]
    async fn propagacja_i_odbior_w_formularzach() {
        use crate::applog::Level;
        let path = std::env::temp_dir().join(format!("oxilog-prop-{}.oxilog", Uuid::now_v7()));
        let book = oxilog_core::Logbook::new(oxilog_core::Log::create_sqlite(&path).await.unwrap(), false);
        let station = oxilog_core::StationValues::new().with("station_call", "SP9ABC").unwrap().with("my_vucc_grids", "KN09,KN19").unwrap();
        let profile = book.create_profile("Granica", station).await.unwrap().id;
        let adif = "<EOH><call:6>OM1ABC<mode:2>CW<qso_date:8>20261218<time_on:6>123445<band:2>2m<station_callsign:6>SP9ABC<EOR>";
        let loose = book.save_logged_adif(adif, None, None).await.unwrap().unwrap().qso.id;
        book.close().await;
        let settings = Settings { window_mode: WindowMode::Multi, ..Settings::default().upgraded(Lang::Pl) };
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 1 && log.profiles.len() == 1)).await;
        let _task = app.handle(Message::PickProfile(profile));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
        fn enter(app: &mut App, fields: &[(EntryField, &str)]) {
            for (field, value) in fields {
                let _task = app.handle(Message::Entry(*field, (*value).into()));
            }
        }
        async fn load(app: &mut App, id: Uuid) {
            let _task = app.open_edit(id);
            until(app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
        }
        async fn saved(app: &mut App, call: &str) -> oxilog_core::Qso {
            until(app, |app| app.core.log.as_ref().unwrap().rows.iter().any(|r| r.call == call)).await;
            let id = app.core.log.as_ref().unwrap().rows.iter().find(|r| r.call == call).unwrap().id;
            load(app, id).await;
            app.core.log.as_mut().unwrap().edit.take().unwrap().qso.unwrap()
        }

        // Nieznany kod: bez zapisu, wartości zostają, błąd na pasku i w Dzienniku.
        let first = [(EntryField::Call, "DL1ABC"), (EntryField::Freq, "145950"), (EntryField::PropMode, "XYZ"), (EntryField::SatName, "RS-44"), (EntryField::FreqRx, "435640")];
        enter(&mut app, &first);
        enter(&mut app, &[(EntryField::Grid, "JO90"), (EntryField::VuccGrids, "JO90,JO91")]);
        let _task = app.handle(Message::EntrySubmit);
        until(&mut app, |app| app.core.status.as_ref().is_some_and(|(_, error)| *error)).await;
        let message = app.core.status.clone().unwrap().0;
        assert!(message.contains("Propagacja"), "{message}");
        assert!(log_count(Level::Error, "app", &[&message]) >= 1);
        let e = &app.core.log.as_ref().unwrap().entry;
        assert_eq!((e.call.as_str(), e.prop_mode.as_str()), ("DL1ABC", "XYZ"));

        // Widok zwinięty i rozwinięty w obu językach.
        for lang in [Lang::En, Lang::Pl] {
            crate::i18n::set_lang(lang);
            for _ in 0..2 {
                let _task = app.handle(Message::TogglePropagation);
                drop(app.view(app.main_id));
            }
        }

        // Dwa kolejne QSO: dane pracy zostają, lokatory graniczne nie.
        enter(&mut app, &[(EntryField::PropMode, "sat")]);
        let _task = app.handle(Message::EntrySubmit);
        let q = saved(&mut app, "DL1ABC").await;
        let mut expected = oxilog_core::model::Propagation {
            prop_mode: Some("SAT".into()),
            sat_name: Some("RS-44".into()),
            band_rx: Some("70CM".into()),
            freq_rx: Some(435_640_000),
            vucc_grids: Some("JO90,JO91".into()),
        };
        assert_eq!(q.prop, expected);
        assert_eq!((q.station.text("my_vucc_grids"), q.is_overridden("my_vucc_grids")), (Some("KN09,KN19"), false));
        enter(&mut app, &[(EntryField::Call, "DL2ABC")]);
        let _task = app.handle(Message::EntrySubmit);
        expected.vucc_grids = None;
        assert_eq!(saved(&mut app, "DL2ABC").await.prop, expected);

        // Edycja: odczyt, błąd listy, zapis.
        load(&mut app, q.id).await;
        drop(app.view(app.main_id));
        let e = app.core.log.as_ref().unwrap().edit.as_ref().unwrap();
        assert_eq!((e.freq_rx_khz.as_str(), e.band_rx.as_str(), e.vucc_grids.as_str()), ("435640", "70CM", "JO90,JO91"));
        let _task = app.handle(Message::Edit(EditField::VuccGrids, "JO90,JO92".into()));
        let _task = app.handle(Message::EditSave);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().unwrap().error.is_some()).await;
        let error = app.core.log.as_ref().unwrap().edit.as_ref().unwrap().error.clone().unwrap();
        assert!(error.contains("Lokatory graniczne korespondenta"), "{error}");
        for (field, value) in [(EditField::VuccGrids, ""), (EditField::FreqRx, "1296200"), (EditField::BandRx, "23cm")] {
            let _task = app.handle(Message::Edit(field, value.into()));
        }
        let _task = app.handle(Message::EditSave);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.is_none()).await;
        let p = saved(&mut app, "DL1ABC").await.prop;
        assert_eq!((p.band_rx.as_deref(), p.freq_rx, p.vucc_grids), (Some("23CM"), Some(1_296_200_000), None));

        // QSO bez profilu: błędna własna lista nie zapisuje także pozostałych zmian.
        load(&mut app, loose).await;
        let _task = app.handle(Message::Edit(EditField::Name, "Jan".into()));
        let _task = app.handle(Message::EditOverride("my_vucc_grids", "KN09,KN29".into()));
        let _task = app.handle(Message::EditSave);
        assert!(app.core.log.as_ref().unwrap().edit.as_ref().unwrap().error.is_some(), "błąd od razu, bez wysłania zmian");
        app.core.log.as_mut().unwrap().edit = None;
        assert_eq!(saved(&mut app, "OM1ABC").await.name, None);

        // Spot po pracy przez satelitę.
        let spot = oxilog_core::spot::parse_line("DX de SP9XYZ:  14025.0  JA1ABC  CW  1244Z", 1_797_000_000).unwrap().0;
        app.core.log.as_mut().unwrap().entry.apply_spot(&spot);
        let _task = app.handle(Message::EntrySubmit);
        assert_eq!(saved(&mut app, "JA1ABC").await.prop, Default::default());
        drop(app);
        let _ = std::fs::remove_file(&path);
    }

    /// „Zawody po pracy przez satelitę”: Contest nie zapisuje wartości z układu Standard.
    #[tokio::test]
    async fn propagacja_nie_trafia_do_zawodow() {
        let typed = [(EntryField::PropMode, "SAT"), (EntryField::SatName, "RS-44"), (EntryField::FreqRx, "abc")];
        let (mut app, path, _catalog) = app_in_test_contest_with("test-region", &typed).await;
        let _task = app.handle(Message::Entry(EntryField::Call, "DL1ABC".into()));
        let _task = app.handle(Message::ContestGroup { sent: false, value: "CA 007".into() });
        assert!(app.submit_qso());
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1).await;
        assert_eq!(app.core.log.as_ref().unwrap().entry.prop_mode, "SAT", "wartość zostaje w formularzu");
        let id = app.core.log.as_ref().unwrap().rows[0].id;
        let _task = app.open_edit(id);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
        assert_eq!(app.core.log.as_ref().unwrap().edit.as_ref().unwrap().qso.as_ref().unwrap().prop, Default::default());
        drop(app);
        let _ = std::fs::remove_file(&path);
    }

    /// add-callbook-lookup 1.3, scenariusz „Zapis z imieniem” (qso-entry): imię i QTH trafiają
    /// do QSO, a po zapisie pola New QSO są puste.
    #[tokio::test]
    async fn zapis_z_imieniem() {
        let (path, _, profile) = log_with_profile("Dom").await;
        let settings = Settings { window_mode: WindowMode::Multi, ..Settings::default().upgraded(Lang::Pl) };
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1)).await;
        let _task = app.handle(Message::PickProfile(profile));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
        for (field, value) in [
            (EntryField::Call, "DL1ABC"),
            (EntryField::Freq, "14025"),
            (EntryField::Name, "Hans"),
            (EntryField::Qth, "Berlin"),
            (EntryField::Comment, "PSE QSL direct"),
        ] {
            let _task = app.handle(Message::Entry(field, value.into()));
        }
        let _task = app.handle(Message::EntrySubmit);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1).await;
        let row = &app.core.log.as_ref().unwrap().rows[0];
        assert_eq!((row.name.as_deref(), row.qth.as_deref()), (Some("Hans"), Some("Berlin")));
        let id = row.id;
        let e = &app.core.log.as_ref().unwrap().entry;
        assert_eq!((e.call.as_str(), e.name.as_str(), e.qth.as_str(), e.comment.as_str()), ("", "", "", ""), "pola wyczyszczone po zapisie");
        // add-sota-csv-export: komentarz w QSO i jego poprawka w Edycji QSO.
        let edit_loaded = |app: &App| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some());
        let _task = app.open_edit(id);
        until(&mut app, edit_loaded).await;
        let edit = app.core.log.as_ref().unwrap().edit.as_ref().unwrap();
        assert_eq!(edit.qso.as_ref().unwrap().comment.as_deref(), Some("PSE QSL direct"));
        assert_eq!(edit.comment, "PSE QSL direct");
        drop(app.view(app.main_id));
        let _task = app.handle(Message::Edit(EditField::Comment, "tnx".into()));
        let _task = app.handle(Message::EditSave);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.is_none()).await;
        drop(app);
        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        assert_eq!(book.qso(id).await.unwrap().comment.as_deref(), Some("tnx"));
        book.close().await;
        let _ = std::fs::remove_file(&path);
    }

    /// Aplikacja z otwartym logiem, aktywnym profilem i włączonym HamQTH, z atrapą callbooka.
    async fn app_with_callbook(lookups: Vec<Result<crate::callbook::Lookup, crate::services::ServiceError>>) -> (App, std::sync::Arc<crate::callbook::fake::Fake>, PathBuf) {
        use crate::callbook::{Login, fake::Fake};
        use crate::services::ServiceId;
        let (path, _, profile) = log_with_profile("Dom").await;
        let mut settings = Settings { window_mode: WindowMode::Multi, ..Settings::default().upgraded(Lang::Pl) };
        settings.services.hamqth =
            crate::settings::ServiceLogin { enabled: true, login: "sp9abc".into(), password: crate::secret::Secret::new("tajne-ham") };
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1)).await;
        let _task = app.handle(Message::PickProfile(profile));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
        let logins = (0..4).map(|_| Ok(Login { session: crate::secret::Secret::new("sesja-ham"), message: None })).collect();
        let fake = Fake::new(ServiceId::HamQth, logins, lookups);
        app.callbook.providers.insert(ServiceId::HamQth, fake.clone());
        (app, fake, path)
    }

    /// Wykonuje zapytanie do callbooka tak jak zadanie iced i podaje wynik aplikacji.
    async fn run_lookup(app: &mut App) -> bool {
        let Some((call, generation, run)) = app.callbook_request() else { return false };
        let resolution = run.await;
        let _task = app.handle(Message::CallbookResult { call, generation, resolution });
        true
    }

    fn hans() -> Result<crate::callbook::Lookup, crate::services::ServiceError> {
        Ok(crate::callbook::Lookup::Found(crate::callbook::CallbookData {
            name: Some("Johann".into()),
            qth: Some("Berlin".into()),
            grid: Some("JO62QM".into()),
            raw: vec![],
        }))
    }

    fn entry_of(app: &App) -> (String, String, String) {
        let e = &app.core.log.as_ref().unwrap().entry;
        (e.name.clone(), e.qth.clone(), e.grid.clone())
    }

    fn filled(name: &str, qth: &str, grid: &str) -> (String, String, String) {
        (name.into(), qth.into(), grid.into())
    }

    /// add-callbook-lookup 4.1: scenariusze „Wyjście Tabem z pola znaku”, „Układ Contest”,
    /// „Wpisane imię” i wynik z niepoprawnym lokatorem.
    #[tokio::test]
    async fn sprawdzenie_znaku_w_callbooku() {
        let bad_grid = Ok(crate::callbook::Lookup::Found(crate::callbook::CallbookData {
            name: Some("Petr".into()),
            qth: None,
            grid: Some("XX99".into()),
            raw: vec![],
        }));
        let (mut app, fake, path) = app_with_callbook(vec![hans(), hans(), bad_grid]).await;
        // Wyjście z pola znaku: wynik uzupełnia puste pola.
        let _task = app.handle(Message::Entry(EntryField::Call, "dl1abc".into()));
        let _task = app.handle(Message::CallBlur);
        let _task = app.handle(Message::CallBlur);
        assert!(!run_lookup(&mut app).await, "znak tej generacji już wysłany do sprawdzenia");
        app.core.log.as_mut().unwrap().entry.looked_up = false;
        assert!(run_lookup(&mut app).await);
        assert_eq!(entry_of(&app), filled("Johann", "Berlin", "JO62QM"));
        assert_eq!(fake.seen.lock().unwrap().join("|"), "login sp9abc tajne-ham|lookup sesja-ham DL1ABC");
        // Wpisane imię zostaje; wpis w innym polu po opuszczeniu znaku myszą też uruchamia sprawdzenie.
        let _task = app.handle(Message::Entry(EntryField::Call, "".into()));
        app.core.log.as_mut().unwrap().entry.clear_contact();
        let _task = app.handle(Message::Entry(EntryField::Call, "DL2ABC".into()));
        let _task = app.handle(Message::Entry(EntryField::Name, "Hans".into()));
        assert!(app.core.log.as_ref().unwrap().entry.looked_up, "pierwszy wpis w innym polu");
        app.core.log.as_mut().unwrap().entry.looked_up = false;
        assert!(run_lookup(&mut app).await);
        assert_eq!(entry_of(&app), filled("Hans", "Berlin", "JO62QM"));
        // Niepoprawny lokator z callbooka jest pomijany.
        app.core.log.as_mut().unwrap().entry.clear_contact();
        let _task = app.handle(Message::Entry(EntryField::Call, "OK2CQR".into()));
        assert!(run_lookup(&mut app).await);
        assert_eq!(entry_of(&app), filled("Petr", "", ""));
        // Układ Contest: bez połączenia z callbookiem.
        let asked = fake.seen.lock().unwrap().len();
        app.settings.work_mode = WorkMode::Contest;
        app.core.log.as_mut().unwrap().entry.clear_contact();
        let _task = app.handle(Message::Entry(EntryField::Call, "SP9XYZ".into()));
        let _task = app.handle(Message::CallBlur);
        assert!(!run_lookup(&mut app).await);
        assert_eq!(fake.seen.lock().unwrap().len(), asked);
        drop(app);
        let _ = std::fs::remove_file(&path);
    }

    /// Scenariusz „Zapis przed odpowiedzią”: wynik dla zapisanego QSO nie zmienia ani QSO, ani
    /// pustych pól nowego QSO; wynik dla zmienionego znaku też jest pomijany.
    #[tokio::test]
    async fn wynik_callbooka_po_zapisie() {
        let (mut app, _fake, path) = app_with_callbook(vec![hans(), hans()]).await;
        let _task = app.handle(Message::Entry(EntryField::Call, "DL1ABC".into()));
        let _task = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
        let (call, generation, run) = app.callbook_request().unwrap();
        let _task = app.handle(Message::EntrySubmit);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1).await;
        let _task = app.handle(Message::CallbookResult { call, generation, resolution: run.await });
        assert_eq!(entry_of(&app), filled("", "", ""));
        assert_eq!(app.core.log.as_ref().unwrap().rows[0].name, None, "zapisane QSO bez zmian");
        // Znak zmieniony przed odpowiedzią.
        let _task = app.handle(Message::Entry(EntryField::Call, "DL2ABC".into()));
        let (call, generation, run) = app.callbook_request().unwrap();
        let _task = app.handle(Message::Entry(EntryField::Call, "DL2ABD".into()));
        let _task = app.handle(Message::CallbookResult { call, generation, resolution: run.await });
        assert_eq!(entry_of(&app), filled("", "", ""));
        drop(app);
        let _ = std::fs::remove_file(&path);
    }

    /// add-callbook-lookup 4.2: scenariusz „Drugie QSO z tym samym znakiem”, „nie znaleziono”
    /// w pamięci, brak wpisu po błędzie i czyszczenie po zmianie hasła.
    #[tokio::test]
    async fn pamiec_podreczna_callbooka() {
        use crate::callbook::Lookup;
        use crate::services::{ServiceError, ServiceId};
        let (mut app, fake, path) =
            app_with_callbook(vec![hans(), Ok(Lookup::NotFound), Err(ServiceError::Timeout), Ok(Lookup::NotFound), hans()]).await;
        let lookups = |fake: &crate::callbook::fake::Fake| fake.seen.lock().unwrap().iter().filter(|s| s.starts_with("lookup")).count();
        let check = async |app: &mut App, call: &str| {
            app.core.log.as_mut().unwrap().entry.clear_contact();
            let _task = app.handle(Message::Entry(EntryField::Call, call.into()));
            run_lookup(app).await
        };
        assert!(check(&mut app, "DL1ABC").await);
        assert!(!check(&mut app, "dl1abc").await, "drugie QSO: z pamięci, bez łączenia");
        assert_eq!(entry_of(&app), filled("Johann", "Berlin", "JO62QM"));
        assert!(check(&mut app, "SP9XYZ").await);
        assert!(!check(&mut app, "SP9XYZ").await, "„nie znaleziono” też jest zapamiętane");
        assert!(check(&mut app, "OK1AAA").await);
        assert_eq!(app.callbook.cache.get("OK1AAA"), None, "błąd nie trafia do pamięci");
        assert!(check(&mut app, "OK1AAA").await, "następne wyjście z pola pyta ponownie");
        assert_eq!(lookups(&fake), 4);
        let _task = app.handle(Message::ServiceLogin(ServiceId::HamQth, crate::state::LoginEdit::Password(crate::secret::Secret::new("nowe"))));
        assert!(app.callbook.cache.is_empty() && app.callbook.sessions.lock().unwrap().is_empty());
        assert!(check(&mut app, "DL1ABC").await, "po zmianie hasła pyta ponownie");
        assert_eq!(fake.seen.lock().unwrap().last().map(String::as_str), Some("lookup sesja-ham DL1ABC"));
        assert!(fake.seen.lock().unwrap().iter().any(|s| s == "login sp9abc nowe"));
        drop(app);
        let _ = std::fs::remove_file(&path);
    }

    /// add-callbook-lookup 4.3: scenariusze „Nieudane sprawdzenie” i „Brak sieci”: wpis WARN
    /// bez klucza sesji, pola bez zmian, bez okna z komunikatem, a QSO można zapisać.
    #[tokio::test]
    async fn nieudane_sprawdzenie_w_dzienniku() {
        use crate::services::ServiceError;
        let (mut app, _fake, path) =
            app_with_callbook(vec![Err(ServiceError::Server(503)), Err(ServiceError::Network("connection refused".into())), Err(ServiceError::Timeout)])
                .await;
        let lines = |call: &str| -> Vec<String> {
            crate::applog::with(|l| l.shown(crate::applog::Level::Info).map(|e| e.line()).filter(|t| t.contains(call)).collect())
        };
        // Przy polskim interfejsie przyczyna jest po angielsku; DL6ABC to scenariusz „Przekroczony
        // czas callbooka” (english-app-log 2.4).
        let reasons = [("DL7ABC", "server error 503"), ("DL8ABC", "network error: connection refused"), ("DL6ABC", "timeout")];
        for (call, reason) in reasons {
            app.core.log.as_mut().unwrap().entry.clear_contact();
            let _task = app.handle(Message::Entry(EntryField::Call, call.into()));
            assert!(run_lookup(&mut app).await);
            let warn = lines(call);
            let text = format!("HamQTH: could not check call {call}: {reason}");
            assert!(warn.iter().any(|t| t.contains("WARN") && t.ends_with(&text)), "{warn:?}");
            assert!(warn.iter().all(|t| !t.contains("sesja-ham") && !t.contains("tajne-ham")), "{warn:?}");
            assert_eq!(entry_of(&app), filled("", "", ""));
            assert!(app.core.log.as_ref().unwrap().confirm.is_none(), "bez okna z komunikatem");
        }
        // Wyłączony internet: bez połączenia z callbookiem, a QSO zapisuje się normalnie.
        let _task = app.handle(Message::Internet(false));
        app.core.log.as_mut().unwrap().entry.clear_contact();
        let _task = app.handle(Message::Entry(EntryField::Call, "DL9ABC".into()));
        assert!(!run_lookup(&mut app).await);
        let _task = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
        let _task = app.handle(Message::EntrySubmit);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1).await;
        drop(app);
        let _ = std::fs::remove_file(&path);
    }

    /// use-big-cty-in-standard 2.1–2.3: Big CTY w Standard, CTY w Contest (wejście i wyjście
    /// z sesji asynchronicznie), etykieta w oknie DXCC, wpisy w Dzienniku i brak listy.
    #[tokio::test]
    async fn zrodlo_dxcc_wedlug_trybu() {
        use crate::applog::Level;
        use std::sync::Arc;
        let parse = |t: &str| Arc::new(oxilog_core::dxcc::CtyList::parse(t).unwrap());
        let (cty, big) = (parse(include_str!("../../core/testdata/cty.csv")), parse(include_str!("../../core/testdata/big-cty.csv")));
        assert_eq!(cty.lookup("OR4TN").unwrap().dxcc, 209, "CTY: Belgia po prefiksie");
        assert_eq!(big.lookup("OR4TN").unwrap().dxcc, 13, "Big CTY: pełny znak w Antarktydzie");

        let (path, _, profile) = log_with_profile("Dom").await;
        let settings = Settings { window_mode: WindowMode::Multi, ..Settings::default().upgraded(Lang::Pl) };
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        app.cty = Some(cty.clone());
        app.big_cty = Some(big.clone());
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1 && log.dxcc.is_loaded())).await;
        let _task = app.handle(Message::PickProfile(profile));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
        let _task = app.run(Command::ToggleWindow(WindowKind::Dxcc));
        let _task = app.after_update();
        let win = app.os_windows[&WindowKind::Dxcc];
        let logged = |text: &str| crate::applog::with(|l| l.shown(Level::Info).any(|e| e.source == "dxcc" && e.text == text));
        let lookup = |app: &App| app.dxcc_list().and_then(|l| l.lookup("OR4TN")).map(|i| i.dxcc);

        // Standard: Big CTY, etykieta także przy pustym znaku i bez rozpoznania.
        assert_eq!(app.dxcc_source_text(), ("Lista krajów: Big CTY".to_owned(), true));
        drop(app.view(win));
        let _task = app.handle(Message::Entry(EntryField::Call, "Q0XYZ".into()));
        drop(app.view(win));
        let _task = app.handle(Message::Entry(EntryField::Call, "OR4TN".into()));
        drop(app.view(win));
        assert_eq!(lookup(&app), Some(13));
        let _task = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
        let _task = app.handle(Message::EntrySubmit);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1).await;
        assert_eq!(app.dxcc_source_changes, 0, "start ustala punkt odniesienia bez wpisu");

        // Wejście w Contest: odpowiedź rdzenia przychodzi później, źródło zmienia się z trybem.
        let catalog = oxilog_core::contest::Catalog::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests"));
        app.toggle_contest();
        app.contest_catalog = catalog;
        app.choose_contest("cq-ww-cw".into());
        app.accept_contest();
        until(&mut app, |app| app.active_contest.as_ref().is_some_and(|c| c.state.is_some())).await;
        assert_eq!(app.settings.work_mode, WorkMode::Contest);
        assert_eq!(app.dxcc_source_changes, 1);
        assert!(logged("DXCC source: Big CTY → CTY (Contest mode)"));
        assert_eq!(app.dxcc_source_text(), ("Lista krajów: CTY".to_owned(), true));
        drop(app.view(win));
        assert_eq!(lookup(&app), Some(209), "wynik z CTY bez ręcznego odświeżenia");

        // Nowe wydanie Big CTY w czasie zawodów: kopia się zmienia, CTY i źródło nie.
        let release = crate::cty::BigCty { release: "bigcty-20261201".into(), csv: include_str!("../../core/testdata/big-cty.csv").into() };
        let _task = app.update(Message::BigCty(crate::online::Cached { fetched_at: unix_now(), data: release }));
        assert!(!Arc::ptr_eq(app.big_cty.as_ref().unwrap(), &big), "nowa kopia Big CTY");
        assert!(Arc::ptr_eq(app.dxcc_list().unwrap(), &cty) && Arc::ptr_eq(app.cty.as_ref().unwrap(), &cty));
        assert_eq!(app.dxcc_source_changes, 1, "odświeżenie tej samej listy to nie zmiana źródła");

        // Zapis w Contest z danymi CTY.
        let _task = app.handle(Message::Entry(EntryField::Call, "OR4TN".into()));
        let _task = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
        let _task = app.handle(Message::ContestGroup { sent: true, value: "15".into() });
        let _task = app.handle(Message::ContestGroup { sent: false, value: "14".into() });
        let _task = app.contest_enter();
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 2).await;

        // Powrót do Standard.
        app.toggle_contest();
        let _task = app.after_update();
        assert_eq!(app.settings.work_mode, WorkMode::Standard);
        assert_eq!(app.dxcc_source_changes, 2);
        assert!(logged("DXCC source: CTY → Big CTY (Standard mode)"));
        assert_eq!(lookup(&app), Some(13));

        // Brak Big CTY w Standard: etykieta wskazuje brak, zapis bez danych DXCC.
        app.big_cty = None;
        assert_eq!(app.dxcc_source_text(), ("Lista krajów: Big CTY – niedostępna w tym trybie (brak poprawnej kopii)".to_owned(), false));
        drop(app.view(win));
        let _task = app.handle(Message::Entry(EntryField::Call, "DL1ABC".into()));
        let _task = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
        let _task = app.handle(Message::EntrySubmit);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 3).await;
        // Przełączenie na brakującą listę: wpis z informacją o niedostępności.
        app.settings.work_mode = WorkMode::Contest;
        let _task = app.after_update();
        app.settings.work_mode = WorkMode::Standard;
        let _task = app.after_update();
        assert!(logged("DXCC source: CTY → Big CTY (Standard mode); the Big CTY list is not available"));
        assert_eq!(app.dxcc_source_changes, 4);

        // Zapisane QSO zachowują dane z listy użytej przy zapisie.
        drop(app);
        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        let qsos = book.qsos().await.unwrap();
        let dxcc: Vec<_> = qsos.iter().map(|q| (q.call.as_str(), q.dxcc.dxcc)).collect();
        assert!(dxcc.contains(&("OR4TN", Some(13))), "{dxcc:?}");
        assert!(dxcc.contains(&("OR4TN", Some(209))), "{dxcc:?}");
        assert!(dxcc.contains(&("DL1ABC", None)), "{dxcc:?}");
        book.close().await;
        let _ = std::fs::remove_file(&path);
    }

    /// add-online-services 4.2: wpis INFO przy starcie z wyłączonym łączeniem z internetem
    /// i przy każdym przełączeniu.
    #[test]
    fn wpisy_wylacznika_internetu() {
        use crate::applog::Level::Info;
        let start = || log_count(Info, "online", &["Internet connections are disabled: only local copies"]);
        let off = || log_count(Info, "online", &["Internet connections disabled: no data downloads"]);
        let on = || log_count(Info, "online", &["Internet connections enabled"]);
        let before = start();
        let settings = Settings { internet: false, ..Settings::default().upgraded(Lang::Pl) };
        let (mut app, _task) = App::boot_with(settings, None);
        assert!(start() > before, "scenariusz „Start bez łączenia z internetem”");
        let (off0, on0) = (off(), on());
        let _ = app.handle(Message::Internet(true));
        assert!(app.settings.internet && on() > on0);
        let _ = app.handle(Message::Internet(true));
        assert_eq!(on(), on0 + 1, "bez zmiany stanu bez wpisu");
        let _ = app.handle(Message::Internet(false));
        assert!(!app.settings.internet && off() > off0);
        assert!(app.online_feeds().is_empty());
    }

    fn band_spot(call: &str, freq_hz: i64, age_min: i64) -> oxilog_core::spot::Spot {
        oxilog_core::spot::Spot { id: 0, time: unix_now() - age_min * 60, dx_call: call.into(), freq_hz,
            band: oxilog_core::band::band_for_freq(freq_hz), mode: Some("CW"), spotter: "SP9AAA".into(),
            comment: String::new(), sota_ref: None, info: Default::default(), sources: Vec::new(), mode_source: Default::default(), outside: false }
    }

    /// Znaki na skali pasma w całej jego szerokości.
    fn on_scale(app: &App, band: &str) -> Vec<String> {
        crate::bandmap::shown_spots(app.spots.spots(), &app.bandmap_hidden)
            .filter(|s| s.band == Some(band)).map(|s| s.dx_call.clone()).collect()
    }

    /// add-bandmap-clear-menu 1.2: oba polecenia, ich aktywność i lista Clustera bez zmian.
    #[tokio::test]
    async fn czyszczenie_band_mapy() {
        use crate::bandmap::{can_clear_old, shown_spots};
        let (mut app, _task) = App::boot_with(Settings { internet: false, ..Settings::default().upgraded(Lang::Pl) }, None);
        let old = |app: &App, now| can_clear_old(app.spots.spots(), &app.bandmap_hidden, "20M", now);
        let any = |app: &App| shown_spots(app.spots.spots(), &app.bandmap_hidden).next().is_some();
        assert!(!old(&app, unix_now()) && !any(&app), "bez spotów oba polecenia nieaktywne");

        app.spots.add(band_spot("OK1XYZ", 14_026_000, 5), unix_now());
        assert!(!old(&app, unix_now()) && any(&app), "same świeże spoty");
        // DL1ABC przy mojej częstotliwości, F5ABC daleko poza widocznym zakresem, G4ABC na 40M.
        for (call, freq) in [("DL1ABC", 14_025_000), ("F5ABC", 14_340_000), ("G4ABC", 7_025_000)] {
            app.spots.add(band_spot(call, freq, 20), unix_now());
        }
        app.spots_changed = true;
        let cluster = app.spots.spots().to_vec();
        assert!(old(&app, unix_now()));

        let _task = app.update(Message::BandMapClearOld("20M"));
        assert_eq!(on_scale(&app, "20M"), ["OK1XYZ"]);
        assert_eq!(on_scale(&app, "40M"), ["G4ABC"], "inne pasmo bez zmian");
        assert!(!old(&app, unix_now()) && any(&app));
        assert!(old(&app, unix_now() + 15 * 60), "spot, który zestarzał się później, zostaje do następnego czyszczenia");
        assert_eq!(on_scale(&app, "20M"), ["OK1XYZ"]);

        let _task = app.update(Message::BandMapClearAll);
        assert!(on_scale(&app, "20M").is_empty() && on_scale(&app, "40M").is_empty() && !any(&app));
        assert_eq!(app.spots.spots(), cluster, "okno Cluster ma wszystkie spoty");

        // Numery wygasłych spotów nie zostają w zbiorze ukrytych.
        assert_eq!(app.bandmap_hidden.len(), 4);
        app.spots_changed = app.spots.expire(unix_now() + 3601);
        app.refresh_spot_marks(false);
        assert!(app.bandmap_hidden.is_empty());
    }

    /// add-bandmap-clear-menu 2.1, 2.2: otwarcie menu niczego nie zmienia, a zamykają je
    /// polecenie, Esc w oknie z Band Mapą, zamknięcie okna i brak skali.
    #[tokio::test]
    async fn menu_band_mapy() {
        let place = crate::bandmap::MenuPlace { x: 10.0, y: 10.0, width: 200.0 };
        let esc = || operator_key(Named::Escape, keyboard::Modifiers::empty());
        for mode in [WindowMode::Single, WindowMode::Multi] {
            let (path, _, _) = log_with_profile("Dom").await;
            let settings = Settings { window_mode: mode, internet: false, ..Settings::default().upgraded(Lang::Pl) };
            let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
            until(&mut app, |app| app.core.log.is_some()).await;
            if !app.ws.is_open(WindowKind::BandMap) {
                let _task = app.run(Command::ToggleWindow(WindowKind::BandMap));
            }
            let _task = app.after_update();
            let window = app.os_windows.get(&WindowKind::BandMap).copied().unwrap_or(app.main_id);
            assert_eq!(window != app.main_id, mode == WindowMode::Multi);
            let _task = app.update(Message::Entry(EntryField::Call, "DL1ABC".into()));
            let _task = app.update(Message::Entry(EntryField::Freq, "14025".into()));
            let entry = |app: &App| {
                let e = &app.core.log.as_ref().unwrap().entry;
                (e.call.clone(), e.freq_khz.clone())
            };
            let filled = ("DL1ABC".to_owned(), "14025".to_owned());
            assert_eq!(entry(&app), filled);
            app.spots.add(band_spot("G4ABC", 14_025_000, 20), unix_now());
            let (sender, mut commands) = tokio::sync::mpsc::unbounded_channel();
            app.rig_cmd = Some(sender);

            // Otwarcie: bez zmian w New QSO i bez polecenia do radia.
            let open = |app: &mut App| {
                let _task = app.update(Message::BandMapMenu(Some(place)));
                assert_eq!(app.bandmap_menu, Some(place), "{mode:?}");
                drop(app.view(window));
            };
            open(&mut app);
            assert_eq!(entry(&app), filled);

            // Kliknięcie poza menu.
            let _task = app.update(Message::BandMapMenu(None));
            assert_eq!((app.bandmap_menu, entry(&app)), (None, filled.clone()));
            assert_eq!(on_scale(&app, "20M"), ["G4ABC"], "zamknięcie niczego nie czyści");

            // Esc z fokusem w polu znaku: najpierw menu, dopiero następny czyści New QSO.
            open(&mut app);
            if mode == WindowMode::Multi {
                let _task = app.on_event(app.main_id, esc(), false);
                assert_eq!(app.bandmap_menu, Some(place), "Esc w innym oknie");
            }
            let _task = app.on_event(window, esc(), true);
            assert_eq!((app.bandmap_menu, entry(&app)), (None, filled.clone()), "{mode:?}");
            assert!(commands.try_recv().is_err(), "menu nie wysyła poleceń do radia");
            app.entry_active = true;
            let _task = app.on_event(app.main_id, esc(), true);
            assert_eq!(entry(&app).0, "", "następny Esc działa jak dotąd");

            // Polecenia zamykają menu.
            for msg in [Message::BandMapClearOld("20M"), Message::BandMapClearAll] {
                open(&mut app);
                let _task = app.update(msg);
                assert_eq!(app.bandmap_menu, None);
            }
            assert!(on_scale(&app, "20M").is_empty());

            // Brak skali i zamknięcie okna.
            open(&mut app);
            let _task = app.update(Message::Entry(EntryField::Freq, String::new()));
            assert_eq!(app.bandmap_menu, None, "częstotliwość nieznana");
            let _task = app.update(Message::Entry(EntryField::Freq, "14025".into()));
            open(&mut app);
            let _task = app.update(Message::Cmd(Command::ToggleWindow(WindowKind::BandMap)));
            assert_eq!(app.bandmap_menu, None, "{mode:?}: okno zamknięte");
            drop(app);
            let _ = std::fs::remove_file(&path);
        }
    }

    /// add-bandmap-mode-filter 1.3: emisje na karcie Pasma i emisje bez otwartego logu, w obu językach.
    #[tokio::test]
    async fn karta_emisje_bez_logu() {
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        let _task = app.handle(Message::SettingsTab(SettingsTab::Bands));
        app.ws.open(WindowKind::Settings);
        let _task = app.after_update();
        for lang in [Lang::En, Lang::Pl] {
            crate::i18n::set_lang(lang);
            drop(app.view(app.main_id));
        }
        let _task = app.handle(Message::ShowMode("PSK31", false));
        let _task = app.handle(Message::ShowMode("JT9", true));
        let listed = |m| app.settings.mode_list().any(|x| x == m);
        assert!(!listed("PSK31") && listed("JT9") && listed("CW"));
    }

    /// add-band-segments 3.2–3.4: karta Pasma i emisje bez otwartego logu, kontrola wpisów i Dziennik.
    #[tokio::test]
    async fn karta_qrg_bez_logu() {
        let (mut app, _task) = App::boot_with(Settings { internet: false, ..Settings::default().upgraded(Lang::Pl) }, None);
        let entries = |text: &str| crate::applog::with(|l| {
            l.shown(crate::applog::Level::Info).filter(|e| e.source == "settings" && e.text.contains(text)).count()
        });
        for (call, freq) in [("DL1ABC", 7_055_000), ("K1ABC", 7_225_000), ("OK1ABC", 432_200_000)] {
            app.spots.add(oxilog_core::spot::Spot { mode: None, sources: vec![oxilog_core::spot::SpotSource::Server(1)], ..band_spot(call, freq, 1) }, unix_now());
        }
        app.spots_changed = true;
        let _task = app.after_update();
        let shown = |app: &App| {
            let mut calls: Vec<_> = app.cluster_spots().iter().map(|s| (s.dx_call.clone(), s.mode.unwrap_or_default())).collect();
            calls.sort();
            calls
        };
        let spots = |list: &[(&str, &'static str)]| list.iter().map(|(c, m)| ((*c).to_owned(), *m)).collect::<Vec<_>>();
        assert_eq!(shown(&app), spots(&[("DL1ABC", "DIGI"), ("OK1ABC", "")]));

        app.ws.open(WindowKind::Settings);
        let _task = app.update(Message::SettingsTab(SettingsTab::Bands));
        assert_eq!(app.qrg_texts("40M"), ["7000", "7040", "7060", "7200"]);
        assert_eq!(app.qrg_texts("30M")[2..], ["10150", "10150"]);
        assert!(!app.qrg_changed());

        // Wpis cyfra po cyfrze: do pełnej wartości obowiązują poprzednie granice.
        for text in ["7", "73", "730"] {
            let _task = app.update(Message::QrgField("40M", 3, text.into()));
            assert_eq!(app.qrg_error("40M").unwrap().0, 3);
            assert_eq!(shown(&app).len(), 2);
        }
        for lang in [Lang::En, Lang::Pl] {
            crate::i18n::set_lang(lang);
            drop(app.view(app.main_id));
        }
        let _task = app.update(Message::QrgField("40M", 3, "7300".into()));
        let _task = app.update(Message::QrgField("40M", 2, "7050".into()));
        assert_eq!(app.qrg_error("40M"), None);
        assert_eq!(shown(&app), spots(&[("DL1ABC", "SSB"), ("K1ABC", "SSB"), ("OK1ABC", "")]));
        assert_eq!(entries("7000 / 7040 / 7050 / 7300"), 0, "wpis dopiero po zakończeniu pracy na karcie");

        // Zła kolejność, wartość spoza pasma i tekst.
        for (i, text) in [(1, "7055"), (3, "7350"), (0, "abc")] {
            let _task = app.update(Message::QrgField("40M", i, text.into()));
            assert!(app.qrg_error("40M").is_some(), "{text}");
            assert_eq!(app.settings.band_plan().get("40M").unwrap().values(), [7_000_000, 7_040_000, 7_050_000, 7_300_000]);
        }
        let _task = app.update(Message::SettingsTab(SettingsTab::General));
        assert_eq!(entries("Band limits changed: 40M 7000 / 7040 / 7050 / 7300 kHz"), 1);
        let _task = app.update(Message::SettingsTab(SettingsTab::Bands));
        assert_eq!((app.qrg_texts("40M"), app.qrg_error("40M")), (["7000", "7040", "7050", "7300"].map(str::to_owned), None));
        let _task = app.update(Message::Close(WindowKind::Settings));
        assert_eq!(entries("7000 / 7040 / 7050 / 7300"), 1, "bez zmian bez wpisu");

        // Przywrócenie wszystkich pasm.
        let _task = app.update(Message::SettingsTab(SettingsTab::Bands));
        let _task = app.update(Message::QrgField("80M", 3, "3775".into()));
        let before = entries("Band limits restored to defaults");
        assert!(app.qrg_changed());
        let _task = app.update(Message::QrgReset);
        assert!(!app.qrg_changed() && app.settings.band_limits.is_empty());
        assert_eq!((app.qrg_texts("40M")[3].as_str(), app.qrg_texts("80M")[3].as_str()), ("7200", "3800"));
        assert_eq!(shown(&app), spots(&[("DL1ABC", "DIGI"), ("OK1ABC", "")]));
        assert_eq!(entries("Band limits restored to defaults"), before + 1);
        // Sam niepoprawny wpis też da się przywrócić.
        let _task = app.update(Message::QrgField("20M", 0, "x".into()));
        assert!(app.qrg_changed());
        let _task = app.update(Message::QrgReset);
        assert_eq!((app.qrg_error("20M"), app.qrg_changed()), (None, false));

        // Zamknięcie Ustawień zapisuje zmianę w Dzienniku.
        let _task = app.update(Message::QrgField("80M", 3, "3790".into()));
        let _task = app.update(Message::Close(WindowKind::Settings));
        assert_eq!(entries("Band limits changed: 80M 3500 / 3570 / 3600 / 3790 kHz"), 1);

        // Zamknięcie programu z otwartą kartą: okno główne i polecenie Zakończ.
        let _task = app.update(Message::SettingsTab(SettingsTab::Bands));
        let _task = app.update(Message::QrgField("80M", 3, "3780".into()));
        let _task = app.update(Message::Event(app.main_id, iced::Event::Window(window::Event::CloseRequested), false));
        assert_eq!(entries("Band limits changed: 80M 3500 / 3570 / 3600 / 3780 kHz"), 1);
        #[cfg(target_os = "macos")]
        {
            let _task = app.update(Message::QrgField("80M", 3, "3770".into()));
            let _task = app.run(Command::Quit);
            assert_eq!(entries("Band limits changed: 80M 3500 / 3570 / 3600 / 3770 kHz"), 1);
        }
    }

    /// add-band-segments 3.2, 4.2: oznaczenia trybu Standard po zmianie granic i skala w granicach.
    #[tokio::test]
    async fn granice_pasm_na_band_mapie() {
        let (mut app, path, catalog, mut commands) = app_for_jumps(&[("DL1ABC", 7_195)]).await;
        let range = |app: &App, freq: i64| {
            let (_, band, span) = crate::bandmap::band_of(app, freq).unwrap();
            crate::bandmap::scale_range(freq, span, band)
        };
        let khz = |r: crate::bandmap::Range| (r.lo / 1000, r.hi / 1000);
        app.settings.band_map.span_by_band.insert("40M".into(), 50_000);
        assert_eq!(khz(range(&app, 7_195_000)), (7_150, 7_200));

        // Radio powyżej końca pasma: skala przy granicy, skok w dół działa.
        app.rig_state = Some(crate::rig::RigState { freq_hz: 7_225_000, mode: "CW".into() });
        let _task = app.update(Message::Entry(EntryField::Freq, "7225".into()));
        assert_eq!(khz(range(&app, 7_225_000)), (7_150, 7_200));
        drop(app.view(app.main_id));
        jump(&mut app, Named::ArrowUp);
        assert!(commands.try_recv().is_err());
        jump(&mut app, Named::ArrowDown);
        assert_eq!(entry_now(&app), at("DL1ABC", 7_195));

        for _ in 0..10 {
            let _task = app.update(Message::BandMapZoom(false));
        }
        assert_eq!(khz(range(&app, 7_100_000)), (7_000, 7_200), "największe oddalenie");
        let _task = app.update(Message::QrgField("40M", 3, "7300".into()));
        assert_eq!(khz(range(&app, 7_299_000)).1, 7_300);
        let (_, uhf, _) = crate::bandmap::band_of(&app, 432_200_000).unwrap();
        assert_eq!(uhf, (420_000_000, 450_000_000), "pasmo spoza tabeli");

        // Czyszczenie obejmuje też spoty ukryte przez granice; w Clusterze wracają.
        let _task = app.update(Message::QrgReset);
        app.spots.add(oxilog_core::spot::Spot { sources: vec![oxilog_core::spot::SpotSource::Server(1)], ..band_spot("K1ABC", 7_225_000, 1) }, unix_now());
        let in_cluster = |app: &App| app.cluster_spots().iter().any(|s| s.dx_call == "K1ABC");
        assert!(!in_cluster(&app));
        let _task = app.update(Message::BandMapClearAll);
        let _task = app.update(Message::QrgField("40M", 3, "7300".into()));
        assert!(in_cluster(&app) && !on_scale(&app, "40M").contains(&"K1ABC".to_owned()));

        // QSO poza granicami zapisuje się z pasmem ADIF.
        let _task = app.update(Message::QrgReset);
        let _task = app.update(Message::Entry(EntryField::Freq, "7225".into()));
        assert_eq!(app.core.log.as_ref().unwrap().entry.band, "40M");
        finish(app, path, catalog);
    }

    /// add-band-segments 2.3, 4.3, 5.2, 5.3: spot bez nazwy emisji w zawodach z duplikatami dla
    /// pasma i emisji oraz te same oznaczenia w Clusterze i na Band Mapie.
    #[tokio::test]
    async fn spoty_bez_emisji_w_zawodach() {
        use crate::dxcc_state::{Mark, SpotMarks};
        let (mut app, path, catalog) = app_in_test_contest("spdxcontest").await;
        app.cty = Some(std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()));
        app.big_cty = app.cty.clone();
        if !app.ws.is_open(WindowKind::BandMap) {
            let _task = app.run(Command::ToggleWindow(WindowKind::BandMap));
        }
        for (call, freq) in [("DL1ABC", 7_150_000), ("DL2ABC", 7_160_000), ("DL3ABC", 7_050_900)] {
            app.spots.add(oxilog_core::spot::Spot { mode: None, ..band_spot(call, freq, 1) }, unix_now());
        }
        let look = |app: &App, call: &str| {
            let spot = app.spots.spots().iter().find(|s| s.dx_call == call).unwrap();
            let look = app.spot_look(spot);
            assert_eq!(look.marks, SpotMarks { row: look.marks.row, ..SpotMarks::default() });
            // Szare są te stacje, które pomija skok.
            let active = app.active_contest.as_ref().unwrap();
            let skipped = active.state.as_ref().unwrap().is_dupe(&active.definition, call, spot.band, spot.mode.unwrap_or_default());
            assert_eq!(look.dupe, skipped, "{call}");
            (look.marks.row, look.multiplier)
        };
        assert_eq!(look(&app, "DL1ABC"), (Some(Mark::New), true));
        assert_eq!(look(&app, "DL3ABC"), (None, false), "emisja cyfrowa niedozwolona");

        for (field, value) in [(EntryField::Freq, "7140"), (EntryField::Mode, "SSB"), (EntryField::Call, "DL1ABC")] {
            let _task = app.update(Message::Entry(field, value.into()));
        }
        let _task = app.update(Message::ContestGroup { sent: true, value: "K".into() });
        let _task = app.update(Message::ContestGroup { sent: false, value: "001".into() });
        assert!(app.submit_qso(), "{:?}", app.core.status);
        until(&mut app, |app| app.active_contest.as_ref().and_then(|a| a.state.as_ref()).is_some_and(|s| s.summary.qsos == 1)).await;
        assert_eq!(look(&app, "DL1ABC"), (None, false), "duplikat");
        assert_eq!(app.spots.spots().iter().filter(|s| app.spot_look(s).dupe).map(|s| s.dx_call.as_str()).collect::<Vec<_>>(), ["DL1ABC"]);
        drop(app.view(app.main_id));
        assert_eq!(look(&app, "DL2ABC"), (Some(Mark::New), false), "punkty bez mnożnika");
        let _task = app.update(Message::Entry(EntryField::Freq, "7140".into()));
        jump(&mut app, Named::ArrowUp);
        assert_eq!(entry_now(&app), at("DL2ABC", 7_160), "skok pomija duplikat");

        // Spot DIGI zmienia tylko częstotliwość, także w radiu.
        let (sender, mut commands) = tokio::sync::mpsc::unbounded_channel();
        app.rig_cmd = Some(sender);
        app.settings.rig.enabled = true;
        app.rig_state = Some(crate::rig::RigState { freq_hz: 7_160_000, mode: "LSB".into() });
        let id = app.spots.spots().iter().find(|s| s.dx_call == "DL3ABC").unwrap().id;
        let mode = app.core.log.as_ref().unwrap().entry.mode.clone();
        let _task = app.open_spot(id);
        assert_eq!(app.core.log.as_ref().unwrap().entry.mode, mode);
        assert_eq!(commands.try_recv().unwrap(), crate::rig::RigCommand::Tune { freq_hz: 7_050_900, mode: None });
        finish(app, path, catalog);
    }

    /// add-band-segments 3.2: nowa emisja spotu daje nowe oznaczenie w trybie Standard.
    #[tokio::test]
    async fn oznaczenia_po_zmianie_granic() {
        let (mut app, path) = app_with_windows(WindowMode::Single, false).await;
        app.cty = Some(std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()));
        app.big_cty = app.cty.clone();
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.dxcc.is_loaded())).await;
        app.spots.add(oxilog_core::spot::Spot { mode: None, ..band_spot("JA1ABC", 7_225_000, 1) }, unix_now());
        app.spots_changed = true;
        let _task = app.after_update();
        let id = app.spots.spots()[0].id;
        assert_eq!(app.spot_marks[&id].mode, None);
        let _task = app.update(Message::QrgField("40M", 3, "7300".into()));
        assert_eq!(app.spot_marks[&id].mode, Some(crate::dxcc_state::Mark::New));
        drop(app);
        let _ = std::fs::remove_file(path);
    }

    /// add-bandmap-mode-filter 1.3, 3.1: filtr zmienia tylko skalę Band Mapy.
    #[tokio::test]
    async fn filtr_emisji_band_mapy() {
        let (path, _, profile) = log_with_profile("Dom").await;
        let settings = Settings { window_mode: WindowMode::Single, internet: false, ..Settings::default().upgraded(Lang::Pl) };
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        until(&mut app, |app| app.core.log.is_some()).await;
        let _task = app.handle(Message::PickProfile(profile));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
        if !app.ws.is_open(WindowKind::BandMap) {
            let _task = app.run(Command::ToggleWindow(WindowKind::BandMap));
        }
        for (field, value) in [(EntryField::Call, "DL1ABC"), (EntryField::Freq, "14025")] {
            let _task = app.update(Message::Entry(field, value.into()));
        }
        app.spots.add(band_spot("G4ABC", 14_025_000, 1), unix_now());
        app.spots.add(oxilog_core::spot::Spot { mode: Some("SSB"), ..band_spot("OK1XYZ", 14_026_000, 1) }, unix_now());
        let (sender, mut commands) = tokio::sync::mpsc::unbounded_channel();
        app.rig_cmd = Some(sender);
        app.settings.rig.enabled = true;
        app.rig_state = Some(crate::rig::RigState { freq_hz: 14_025_000, mode: "CW".into() });
        let visible = |app: &App| -> Vec<String> {
            let range = crate::bandmap::Range { lo: 14_000_000, hi: 14_350_000 };
            let mut calls: Vec<String> = crate::bandmap::visible_spots(app.spots.spots(), &app.bandmap_hidden, app.settings.band_map_filter(), "20M", range)
                .iter().map(|s| s.dx_call.clone()).collect();
            calls.sort();
            calls
        };
        assert_eq!(visible(&app), ["G4ABC", "OK1XYZ"]);
        let _task = app.update(Message::BandMapMode("CW".into()));
        assert_eq!(visible(&app), ["G4ABC"]);
        assert_eq!(app.spots.spots().len(), 2, "okno Cluster ma oba spoty");
        let entry = &app.core.log.as_ref().unwrap().entry;
        assert_eq!((entry.call.as_str(), entry.freq_khz.as_str(), app.rig_state.as_ref().unwrap().freq_hz), ("DL1ABC", "14025", 14_025_000));
        assert!(commands.try_recv().is_err(), "bez polecenia do radia");
        for lang in [Lang::En, Lang::Pl] {
            crate::i18n::set_lang(lang);
            drop(app.view(app.main_id));
        }

        // Zmiana pasma zostawia wybór, a otwarcie listy zamyka menu podręczne.
        app.rig_state = Some(crate::rig::RigState { freq_hz: 7_025_000, mode: "CW".into() });
        let _task = app.update(Message::BandMapMenu(Some(crate::bandmap::MenuPlace { x: 10.0, y: 10.0, width: 200.0 })));
        assert!(app.bandmap_menu.is_some());
        let _task = app.update(Message::BandMapMenu(None));
        assert_eq!((app.bandmap_menu, app.settings.band_map_filter()), (None, "CW"));

        // Karta Emisje w Ustawieniach nie zmienia filtra (simplify-bandmap-mode-filter 2.2).
        let _task = app.update(Message::ShowMode("CW", false));
        assert_eq!((app.settings.band_map_filter(), visible(&app)), ("CW", vec!["G4ABC".to_owned()]));
        let _task = app.update(Message::BandMapMode(crate::bandmap::PHONE.into()));
        assert_eq!(visible(&app), ["OK1XYZ"]);
        let _task = app.update(Message::BandMapMode(String::new()));
        assert_eq!(visible(&app), ["G4ABC", "OK1XYZ"]);

        // Czyszczenie obejmuje spoty ukryte przez filtr.
        let _task = app.update(Message::BandMapMode("CW".into()));
        let _task = app.update(Message::BandMapClearAll);
        let _task = app.update(Message::BandMapMode(String::new()));
        assert!(visible(&app).is_empty());

        // QSO w emisji odznaczonej w Ustawieniach.
        let _task = app.update(Message::ShowMode("RTTY", false));
        let _task = app.update(Message::Entry(EntryField::Mode, "RTTY".into()));
        let _task = app.update(Message::EntrySubmit);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.iter().any(|r| r.call == "DL1ABC" && r.mode == "RTTY")).await;
        drop(app);
        let _ = std::fs::remove_file(&path);
    }

    /// Zawody z połączonym radiem na 14 025,0 kHz w CW, otwartą Band Mapą i stacjami `spots` w kHz.
    async fn app_for_jumps(spots: &[(&str, i64)]) -> (App, PathBuf, PathBuf, tokio::sync::mpsc::UnboundedReceiver<crate::rig::RigCommand>) {
        let (mut app, path, catalog) = app_in_test_contest("test-region").await;
        if !app.ws.is_open(WindowKind::BandMap) {
            let _task = app.run(Command::ToggleWindow(WindowKind::BandMap));
        }
        for (call, khz) in spots {
            app.spots.add(band_spot(call, khz * 1000, 1), unix_now());
        }
        let (sender, commands) = tokio::sync::mpsc::unbounded_channel();
        app.rig_cmd = Some(sender);
        app.settings.rig.enabled = true;
        app.rig_state = Some(crate::rig::RigState { freq_hz: 14_025_000, mode: "CW".into() });
        app.entry_active = true;
        (app, path, catalog, commands)
    }

    fn jump_from(app: &mut App, id: window::Id, key: Named) {
        let _task = app.update(Message::Event(id, operator_key(key, keyboard::Modifiers::COMMAND), true));
    }

    fn jump(app: &mut App, key: Named) {
        jump_from(app, app.main_id, key);
    }

    /// Znak i częstotliwość z New QSO.
    fn entry_now(app: &App) -> (String, String) {
        let e = &app.core.log.as_ref().unwrap().entry;
        (e.call.clone(), e.freq_khz.clone())
    }

    fn at(call: &str, khz: i64) -> (String, String) {
        (call.into(), crate::fields::format_khz(Some(khz * 1000)))
    }

    fn tuned(khz: i64) -> crate::rig::RigCommand {
        crate::rig::tune_command(true, true, khz * 1000, Some("CW")).unwrap()
    }

    pub(super) fn finish(app: App, path: PathBuf, catalog: PathBuf) {
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);
    }

    /// add-contest-bandmap-jump 2.1: skoki, duplikat, skok z Run i bez radia.
    #[tokio::test]
    async fn skok_po_stacjach_band_mapy() {
        use crate::rig::RigCommand;
        let (mut app, path, catalog, mut commands) = app_for_jumps(&[("DL1ABC", 14_027), ("OK1XYZ", 14_031)]).await;

        // Brak stacji w dół: Run i nadawanie zostają.
        app.cw_until = Some(std::time::Instant::now() + Duration::from_secs(60));
        let before = entry_now(&app);
        jump(&mut app, Named::ArrowDown);
        assert_eq!((entry_now(&app), app.contest_mode), (before, OperatingMode::Run));
        assert!(app.cw_until.is_some() && commands.try_recv().is_err());

        // Skok z Run przerywa CW przed przestrojeniem; drugi idzie dalej bez odczytu z radia.
        jump(&mut app, Named::ArrowUp);
        assert_eq!((entry_now(&app), app.contest_mode), (at("DL1ABC", 14_027), OperatingMode::SearchAndPounce));
        assert_eq!(app.core.log.as_ref().unwrap().entry.mode, "CW");
        assert_eq!((commands.try_recv(), commands.try_recv()), (Ok(RigCommand::StopMorse), Ok(tuned(14_027))));
        assert!(app.cw_until.is_none());
        jump(&mut app, Named::ArrowUp);
        assert_eq!((entry_now(&app), commands.try_recv()), (at("OK1XYZ", 14_031), Ok(tuned(14_031))));
        jump(&mut app, Named::ArrowUp);
        assert_eq!((entry_now(&app), commands.try_recv().is_err()), (at("OK1XYZ", 14_031), true), "koniec listy");

        // Bez radia tylko New QSO.
        app.settings.rig.enabled = false;
        app.rig_state = None;
        jump(&mut app, Named::ArrowDown);
        assert_eq!((entry_now(&app), commands.try_recv().is_err()), (at("DL1ABC", 14_027), true));
        assert!(app.core.status.as_ref().is_none_or(|(_, error)| !error));

        // Duplikat zostaje na skali, a skok go pomija.
        let _task = app.update(Message::ContestGroup { sent: false, value: "CA 1".into() });
        let _task = app.update(Message::EntrySubmit);
        until(&mut app, |app| {
            app.active_contest.as_ref().and_then(|a| Some(a.state.as_ref()?.is_dupe(&a.definition, "DL1ABC", Some("20M"), "CW"))) == Some(true)
        }).await;
        let _task = app.update(Message::Entry(EntryField::Freq, "14025".into()));
        jump(&mut app, Named::ArrowUp);
        assert_eq!(entry_now(&app), at("OK1XYZ", 14_031));
        assert!(on_scale(&app, "20M").contains(&"DL1ABC".to_owned()));
        finish(app, path, catalog);
    }

    /// Uaktywnienie okna dialogowego.
    const RAISE: usize = 1;

    async fn app_with_windows(window_mode: WindowMode, multi_op: bool) -> (App, PathBuf) {
        let (path, _, _) = log_with_profile("Okna").await;
        let (mut app, _task) = App::boot_with(Settings { window_mode, multi_op, ..Settings::default() }, Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1)).await;
        app.focused = Some(window::Id::unique());
        (app, path)
    }

    /// Odpowiedzi rdzenia bez `after_update`, żeby test sam odebrał polecenia fokusu.
    async fn poll_until(app: &mut App, done: impl Fn(&App) -> bool) {
        for _ in 0..250 {
            app.core.poll(&mut Effects::default());
            if done(app) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        panic!("brak odpowiedzi rdzenia");
    }

    /// raise-main-dialogs 1.1, 1.2: każde okno dialogowe wychodzi na wierzch raz, a ponowne
    /// polecenie robi to znowu bez zmiany treści. Okno systemowe jest już otwarte.
    #[tokio::test]
    async fn okna_dialogowe_na_wierzchu() {
        let (mut app, path) = app_with_windows(WindowMode::Multi, false).await;
        assert_eq!(app.main_dialog_focus().units(), 0);
        let _task = app.run(Command::LogInfo);
        assert_eq!(app.main_dialog_focus().units(), 0, "nowe okno samo jest na wierzchu");
        let _task = app.sync_dialog_window();
        assert!(app.dialog_window.is_some());
        for command in [Command::LogInfo, Command::ExportAdif, Command::ExportSota, Command::ExportCabrillo, Command::NetworkLogs] {
            let _task = app.run(command);
            assert_eq!(app.main_dialog_focus().units(), RAISE, "{command:?}");
            assert_eq!(app.main_dialog_focus().units(), 0, "{command:?}: następne komunikaty");
        }
        {
            let log = app.core.log.as_mut().unwrap();
            log.adif_export.as_mut().unwrap().scope = crate::adif_app::ExportScope::Visible;
            log.sota_export.as_mut().unwrap().scope = crate::adif_app::ExportScope::Visible;
        }
        let token = app.core.log.as_ref().unwrap().cabrillo.as_ref().unwrap().token;
        for command in [Command::LogInfo, Command::ExportAdif, Command::ExportSota, Command::ExportCabrillo, Command::NetworkLogs] {
            let _task = app.run(command);
            assert_eq!(app.main_dialog_focus().units(), RAISE, "{command:?}: ponownie");
        }
        let log = app.core.log.as_mut().unwrap();
        assert!(log.adif_export.as_ref().unwrap().scope == crate::adif_app::ExportScope::Visible);
        assert!(log.sota_export.as_ref().unwrap().scope == crate::adif_app::ExportScope::Visible);
        assert_eq!(log.cabrillo.as_ref().unwrap().token, token);
        // Zamknięcie jednego okna odsłania inne, ale nie zabiera fokusu.
        log.cabrillo = None;
        assert_eq!(app.main_dialog_focus().units(), 0);
        app.sync.logs = None;
        // Okno z adresem udostępnionego logu (add-log-sync-network).
        let _task = app.run(Command::ShareLog);
        assert_eq!(app.main_dialog_focus().units(), RAISE);
        let _task = app.run(Command::ShareLog);
        assert_eq!(app.main_dialog_focus().units(), 0);

        // Import ADIF: po wyborze pliku, ponownie w trakcie importu i po nowym pliku.
        // Zaraz po systemowym oknie wyboru pliku fokus może być jeszcze nieznany.
        app.focused = None;
        for _ in 0..2 {
            let _task = app.handle(Message::AdifImportFile(Some("test.adi".into())));
            assert_eq!(app.main_dialog_focus().units(), RAISE);
        }
        let _task = app.run(Command::ImportAdif);
        assert_eq!(app.main_dialog_focus().units(), RAISE);
        assert_eq!(app.core.log.as_ref().unwrap().adif_import.as_ref().unwrap().file, "test.adi");

        // Wybór zawodów: zwykła droga przez `update` zużywa prośbę, a zaznaczenie zostaje.
        let catalog = oxilog_core::contest::Catalog::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests"));
        let _task = app.run(Command::ToggleWorkMode);
        assert_eq!(app.main_dialog_focus().units(), RAISE);
        app.contest_catalog = catalog;
        app.choose_contest("cq-ww-cw".into());
        let _task = app.run(Command::ToggleWorkMode);
        assert_eq!(app.main_dialog_focus().units(), RAISE);
        assert_eq!(app.contest_picker.as_ref().unwrap().selected.as_deref(), Some("cq-ww-cw"));
        let _task = app.run(Command::ToggleWorkMode);
        let _task = app.after_update();
        assert_eq!(app.main_dialog_focus().units(), 0);
        drop(app);
        std::fs::remove_file(path).unwrap();
    }

    /// raise-main-dialogs 1.3: raport nie odbiera klawiatury innemu programowi.
    #[tokio::test]
    async fn raport_czeka_na_powrot_do_programu() {
        let (mut app, path) = app_with_windows(WindowMode::Multi, false).await;
        let log_window = window::Id::unique();
        let report = |app: &mut App| app.core.log.as_mut().unwrap().show_report("Raport".into(), vec![], vec![]);
        report(&mut app);
        let _task = app.after_update();
        assert!(app.dialog_window.is_some(), "aktywne okno programu");
        report(&mut app);
        assert_eq!(app.main_dialog_focus().units(), RAISE, "nowy raport w miejsce poprzedniego");

        let window_event = |e| Message::Event(log_window, Event::Window(e), false);
        let _task = app.handle(window_event(window::Event::Focused));
        let _task = app.handle(window_event(window::Event::Unfocused));
        report(&mut app);
        assert_eq!(app.main_dialog_focus().units(), 0);
        assert_eq!(app.main_dialog_focus().units(), 0);
        let _task = app.handle(window_event(window::Event::Focused));
        assert_eq!(app.main_dialog_focus().units(), RAISE);
        assert_eq!(app.main_dialog_focus().units(), 0);

        // Raport zamknięty przed powrotem.
        let _task = app.handle(window_event(window::Event::Unfocused));
        report(&mut app);
        assert_eq!(app.main_dialog_focus().units(), 0);
        let _task = app.update(Message::ReportClose);
        assert!(app.dialog_window.is_none());
        let _task = app.update(window_event(window::Event::Focused));
        assert!(app.dialog_window.is_none());

        // Bez otwartego okna dialogowego raport otwiera je dopiero po powrocie.
        let _task = app.update(window_event(window::Event::Unfocused));
        report(&mut app);
        let _task = app.after_update();
        assert!(app.dialog_window.is_none() && app.main_blocked());
        let _task = app.update(window_event(window::Event::Focused));
        assert_eq!(app.dialog_window.as_ref().unwrap().shown, MainDialog::Report);
        drop(app);
        std::fs::remove_file(path).unwrap();
    }

    /// raise-main-dialogs 2.1: okno Operator na wierzchu z kursorem w polu nowego operatora.
    #[tokio::test]
    async fn okno_operator_na_wierzchu_z_kursorem() {
        for (mode, raise) in [(WindowMode::Multi, RAISE), (WindowMode::Single, 0)] {
            let (mut app, path) = app_with_windows(mode, false).await;
            // Kursor dopiero w otwartym oknie, a nowe okno samo jest na wierzchu.
            let opened = |app: &mut App| {
                if mode == WindowMode::Multi {
                    assert_eq!(app.main_dialog_focus().units(), 0);
                    let _task = app.sync_dialog_window();
                    let opened = window::Event::Opened { position: None, size: Size::new(340.0, 180.0) };
                    let _task = app.handle(Message::Event(app.dialog_host(), Event::Window(opened), false));
                }
            };
            let _task = app.run(Command::ChangeOperator);
            poll_until(&mut app, App::operator_dialog_open).await;
            opened(&mut app);
            assert_eq!(app.main_dialog_focus().units(), 1, "{mode:?}");
            assert_eq!(app.main_dialog_focus().units(), 0, "{mode:?}: następne komunikaty");

            // Ponowny skrót: znak i wyróżnienie zostają, a do rdzenia nic nie idzie.
            app.core.log.as_mut().unwrap().new_operator = "SP9G".into();
            app.core.log.as_mut().unwrap().highlighted_operator = Some(None);
            let _task = app.run(Command::ChangeOperator);
            assert_eq!(app.main_dialog_focus().units(), raise + 1, "{mode:?}: ponowny skrót");
            let log = app.core.log.as_ref().unwrap();
            assert_eq!((log.new_operator.as_str(), &log.highlighted_operator), ("SP9G", &Some(None)));

            // Włączenie multi-op bez operatora.
            let _task = app.handle(Message::OpChoose(None));
            until(&mut app, |app| !app.operator_dialog_open()).await;
            let _task = app.handle(Message::MultiOp(true));
            poll_until(&mut app, App::operator_dialog_open).await;
            opened(&mut app);
            assert_eq!(app.main_dialog_focus().units(), 1, "{mode:?}: multi-op");
            drop(app);
            std::fs::remove_file(path).unwrap();

            // Początek sesji multi-op.
            let (path, _, _) = log_with_profile("Sesja").await;
            let (mut app, _task) = App::boot_with(Settings { window_mode: mode, multi_op: true, ..Settings::default() }, Some(path.clone()));
            poll_until(&mut app, App::operator_dialog_open).await;
            opened(&mut app);
            assert_eq!(app.main_dialog_focus().units(), 1, "{mode:?}: początek sesji");
            drop(app);
            std::fs::remove_file(path).unwrap();
        }
    }

    /// add-contest-bandmap-jump 2.2, 3.3: kiedy skok oraz Alt+Q i Alt+U działają.
    #[tokio::test]
    async fn warunki_skrotow_contest() {
        let (mut app, path, catalog, mut commands) = app_for_jumps(&[("DL1ABC", 14_027)]).await;
        let main = app.main_id;
        let start = entry_now(&app);
        assert!(app.contest_keys(main));
        // Widżet z Windows i Linuksa wokół prawdziwego widoku okna.
        let view: iced::Element<'_, Message> = crate::run_keys::RunKeys::new(app.view(main), crate::run_keys::Take::Shortcuts).into();
        drop(view);

        // Okna dialogowe, w tym Operator, w którym strzałki nadal wybierają operatora.
        app.core.log.as_mut().unwrap().show_info = true;
        assert!(!app.contest_keys(main));
        jump(&mut app, Named::ArrowUp);
        app.core.log.as_mut().unwrap().show_info = false;
        let _task = app.run(Command::ChangeOperator);
        until(&mut app, App::operator_dialog_open).await;
        assert!(!app.contest_keys(main));
        jump(&mut app, Named::ArrowDown);
        let _task = app.handle(Message::OpChoose(None));
        until(&mut app, |app| !app.operator_dialog_open()).await;
        app.entry_active = false;
        assert!(app.contest_keys(main), "aktywna inna ramka");
        app.ws.open(WindowKind::Settings);
        assert!(!app.contest_keys(main), "Ustawienia nad ramkami");
        app.ws.close(WindowKind::Settings);
        app.entry_active = true;

        // Zamknięta Band Mapa wyłącza skok, ale nie Alt+Q i Alt+U.
        let _task = app.run(Command::ToggleWindow(WindowKind::BandMap));
        jump(&mut app, Named::ArrowUp);
        assert!(app.contest_keys(main));
        let _task = app.run(Command::ToggleWindow(WindowKind::BandMap));
        assert_eq!((entry_now(&app), commands.try_recv().is_err()), (start.clone(), true));

        // Osobne okna: wszystkie poza Ustawieniami i Edycją QSO.
        app.set_mode(WindowMode::Multi);
        for kind in [WindowKind::BandMap, WindowKind::Log, WindowKind::Map, WindowKind::Settings] {
            app.ws.open(kind);
        }
        let _task = app.after_update();
        app.entry_active = false;
        let [log, map, band_map, settings] =
            [WindowKind::Log, WindowKind::Map, WindowKind::BandMap, WindowKind::Settings].map(|kind| app.os_windows[&kind]);
        assert!([main, log, map, band_map].into_iter().all(|id| app.contest_keys(id)));
        let edit = window::Id::unique();
        app.os_windows.insert(WindowKind::EditQso, edit);
        assert!(!app.contest_keys(settings) && !app.contest_keys(edit));
        app.os_windows.remove(&WindowKind::EditQso);
        jump_from(&mut app, settings, Named::ArrowUp);
        assert_eq!(entry_now(&app), start);
        jump_from(&mut app, log, Named::ArrowUp);
        assert_eq!(entry_now(&app), at("DL1ABC", 14_027));
        assert!(app.entry_active, "skok przechodzi do New QSO");
        assert_eq!(commands.try_recv(), Ok(tuned(14_027)));

        // Tryb Standard.
        app.toggle_contest();
        assert_eq!(app.settings.work_mode, WorkMode::Standard);
        assert_eq!(app.run_place, None, "wyjście z Contest kasuje miejsce Run");
        let _task = app.update(Message::Entry(EntryField::Freq, "14025".into()));
        let standard = entry_now(&app);
        assert!(!app.contest_keys(main) && !app.contest_keys(band_map));
        jump(&mut app, Named::ArrowUp);
        let _task = app.update(Message::Cmd(Command::ReturnToRun));
        assert_eq!((entry_now(&app), commands.try_recv().is_err()), (standard, true));
        finish(app, path, catalog);
    }

    /// disable-idle-cw-buttons 1.1, 1.2: przyciski F1–F8 i prawy przycisk myszy.
    #[tokio::test]
    async fn aktywnosc_przyciskow_cw() {
        let (mut app, path, catalog, mut commands) = app_for_jumps(&[]).await;
        let messages = &mut app.settings.messages;
        for (index, message) in messages.run.iter_mut().chain(messages.search.iter_mut()).enumerate() {
            message.text = format!("TEST {index}");
        }
        messages.run[6].label = "AGN".into();
        messages.run[6].text = "  ".into();
        messages.search[7].text = String::new();
        let ready = |app: &App| (1..=8).filter(|&key| app.cw_macro_ready(key)).collect::<Vec<_>>();
        // Prawy przycisk myszy: każdy klawisz bieżącego zestawu, z treścią i bez, i nic więcej.
        async fn edits(app: &App, expected: OperatingMode) {
            let messages = crate::ui::entry_panel_clicks(app, iced::mouse::Button::Right).await;
            let mut indexes: Vec<_> = messages
                .iter()
                .map(|m| match m {
                    Message::OpenCwMacro(mode, index) if *mode == expected => *index,
                    other => panic!("{other:?}"),
                })
                .collect();
            indexes.sort_unstable();
            assert_eq!(indexes, (0..8).collect::<Vec<_>>());
        }
        let _task = app.update(Message::SetRunMode(OperatingMode::Run));
        let _task = app.update(Message::ContestMode("CW".into()));
        assert_eq!(ready(&app), [1, 2, 3, 4, 5, 6, 8]);
        edits(&app, OperatingMode::Run).await;
        let _task = app.update(Message::SetRunMode(OperatingMode::SearchAndPounce));
        assert_eq!(ready(&app), [1, 2, 3, 4, 5, 6, 7]);

        // Kliknięcia w prawdziwym widoku: lewy tylko na aktywnych, prawy na wszystkich.
        let sent = |messages: Vec<Message>| {
            let mut keys: Vec<_> = messages.iter().filter_map(|m| if let Message::SendCwMacro(key) = m { Some(*key) } else { None }).collect();
            keys.sort_unstable();
            keys
        };
        assert_eq!(sent(crate::ui::entry_panel_clicks(&app, iced::mouse::Button::Left).await), [1, 2, 3, 4, 5, 6, 7]);
        edits(&app, OperatingMode::SearchAndPounce).await;

        // Emisja z radia: przy SSB wszystkie nieaktywne, a prawy przycisk myszy działa dalej.
        app.rig_last = app.rig_state.clone();
        rig_reads(&mut app, 14_200_000, "USB");
        assert!(ready(&app).is_empty());
        assert!(sent(crate::ui::entry_panel_clicks(&app, iced::mouse::Button::Left).await).is_empty());
        edits(&app, OperatingMode::SearchAndPounce).await;
        drop(app.view(app.main_id));
        while commands.try_recv().is_ok() {}
        let _task = app.update(Message::Event(app.main_id, operator_key(Named::F1, keyboard::Modifiers::empty()), false));
        assert_eq!((app.cw_error.clone(), commands.try_recv().is_err()), (Some(tr!("cw-requires-mode")), true), "klawisz pokazuje przyczynę");
        rig_reads(&mut app, 14_025_000, "CW");
        assert_eq!(ready(&app), [1, 2, 3, 4, 5, 6, 7]);

        // Brak radia nie wyłącza przycisków.
        app.rig_state = None;
        assert_eq!(ready(&app), [1, 2, 3, 4, 5, 6, 7]);
        finish(app, path, catalog);
    }

    /// disable-idle-cw-buttons 2.1, 2.2: karta Komunikaty z zatwierdzeniem poprzedniej karty
    /// i kursor w polu, gdy pole już istnieje.
    #[tokio::test]
    async fn przejscie_do_tresci_komunikatu() {
        use crate::rig::RigSettings;
        // Fokus i przewinięcie.
        const FOCUS: usize = 2;
        let open = || Message::OpenCwMacro(OperatingMode::SearchAndPounce, 7);
        let entries = |text: &str| log_count(crate::applog::Level::Info, "settings", &[text]);
        for (mode, khz) in [(WindowMode::Single, "7170"), (WindowMode::Multi, "7171")] {
            let (mut app, path) = app_with_windows(mode, false).await;
            let opened = |app: &mut App| {
                let id = app.os_windows[&WindowKind::Settings];
                let event = window::Event::Opened { position: None, size: Size::new(520.0, 560.0) };
                let _task = app.handle(Message::Event(id, Event::Window(event), false));
            };
            let _task = app.handle(open());
            assert!(app.ws.is_open(WindowKind::Settings) && app.settings_tab == SettingsTab::Messages, "{mode:?}");
            if mode == WindowMode::Multi {
                // Nowe okno: dopiero po `Opened`.
                assert_eq!(app.focus_macro().units(), 0);
                let _task = app.after_update();
                assert_eq!(app.macro_focus, Some((OperatingMode::SearchAndPounce, 7)));
                opened(&mut app);
            }
            assert_eq!(app.focus_macro().units(), FOCUS, "{mode:?}");
            assert_eq!(app.focus_macro().units(), 0, "{mode:?}: raz");

            // Ustawienia już otwarte na karcie CAT i Pasma i emisje z niedokończonym wpisem.
            let _task = app.update(Message::SettingsTab(SettingsTab::Radio));
            let _task = app.update(Message::RigPoll("99999".into()));
            let task = app.handle(open());
            assert_eq!(task.units(), if mode == WindowMode::Multi { 2 } else { 0 }, "{mode:?}: na wierzch");
            assert_eq!((app.settings.rig.poll_ms, app.settings_tab), (RigSettings::POLL_MAX, SettingsTab::Messages));
            assert_eq!(app.focus_macro().units(), FOCUS, "{mode:?}: otwarte okno");
            let _task = app.update(Message::SettingsTab(SettingsTab::Bands));
            let _task = app.update(Message::QrgField("40M", 3, khz.into()));
            let _task = app.update(Message::QrgField("80M", 3, "abc".into()));
            let _task = app.handle(open());
            assert_eq!(entries(&format!("Band limits changed: 40M 7000 / 7040 / 7060 / {khz} kHz")), 1);
            assert!(app.qrg_edit.is_empty(), "niedokończony wpis porzucony");
            assert_eq!(app.focus_macro().units(), FOCUS);

            // Okno dialogowe nad Ustawieniami: kursor dopiero po jego zamknięciu.
            let _task = app.handle(Message::SettingsTab(SettingsTab::Profiles));
            let _task = app.after_update();
            let _task = app.handle(Message::EdDelete);
            assert!(app.core.log.as_ref().unwrap().delete.is_some());
            let _task = app.handle(open());
            assert_eq!(app.focus_macro().units(), 0);
            let _task = app.handle(Message::DelCancel);
            assert_eq!(app.focus_macro().units(), FOCUS);

            // Zamknięcie Ustawień przed kursorem usuwa prośbę.
            let _task = app.handle(open());
            let _task = app.update(Message::Close(WindowKind::Settings));
            assert_eq!(app.macro_focus, None);
            app.ws.open(WindowKind::Settings);
            let _task = app.after_update();
            if mode == WindowMode::Multi {
                opened(&mut app);
            }
            assert_eq!(app.focus_macro().units(), 0, "{mode:?}: po ponownym otwarciu");

            // Prawdziwy widok w niskim oknie: pierwszy wiersz bez przewijania, ostatni po nim.
            let _task = app.update(Message::SettingsTab(SettingsTab::Messages));
            let id = if mode == WindowMode::Multi { app.os_windows[&WindowKind::Settings] } else { app.main_id };
            let size = Size::new(620.0, 400.0);
            let first = crate::ui::macro_text_shown(app.view(id), size, OperatingMode::Run, 0).await;
            assert_eq!(first, (0.0, true, true), "{mode:?}");
            let last = crate::ui::macro_text_shown(app.view(id), size, OperatingMode::SearchAndPounce, 7).await;
            assert!(last.0 > 0.0 && last.1 && last.2, "{mode:?}: {last:?}");
            drop(app);
            std::fs::remove_file(path).unwrap();
        }
    }

    /// widen-contest-shortcuts 1.2, 1.3, 2.2: F1–F8, Esc i Alt+Q spoza New QSO.
    #[tokio::test]
    async fn skroty_zawodow_z_innych_okien() {
        use crate::rig::RigCommand;
        let (mut app, path, catalog, mut commands) = app_for_jumps(&[("DL1ABC", 14_027)]).await;
        let main = app.main_id;
        let press = |app: &mut App, id, key, captured| {
            let _task = app.update(Message::Event(id, operator_key(key, keyboard::Modifiers::empty()), captured));
        };
        let _task = app.update(Message::Entry(EntryField::Call, "OK1XYZ".into()));
        let filled = entry_now(&app);

        // Jedno okno: przy oknie dialogowym F1 nie nadaje, a Esc zamyka je przed przerwaniem CW.
        app.entry_active = false;
        press(&mut app, main, Named::F1, false);
        assert!(matches!(commands.try_recv(), Ok(RigCommand::SendMorse(_))));
        assert!(app.cw_sending());
        app.ws.open(WindowKind::Settings);
        press(&mut app, main, Named::F1, false);
        press(&mut app, main, Named::Escape, false);
        assert!(!app.ws.is_open(WindowKind::Settings) && app.cw_sending() && commands.try_recv().is_err());
        // Otwarte menu Band Mapy też zamyka się pierwsze.
        app.bandmap_menu = Some(crate::bandmap::MenuPlace { x: 10.0, y: 10.0, width: 200.0 });
        press(&mut app, main, Named::Escape, false);
        assert!(app.bandmap_menu.is_none() && app.cw_sending());
        press(&mut app, main, Named::Escape, false);
        assert_eq!((app.cw_sending(), commands.try_recv()), (false, Ok(RigCommand::StopMorse)));

        // Osobne okna: Log i Mapa tak, Ustawienia nie.
        app.set_mode(WindowMode::Multi);
        for kind in [WindowKind::Log, WindowKind::Map, WindowKind::Settings] {
            app.ws.open(kind);
        }
        let _task = app.after_update();
        app.entry_active = false;
        let [log, map, settings] = [WindowKind::Log, WindowKind::Map, WindowKind::Settings].map(|kind| app.os_windows[&kind]);
        press(&mut app, settings, Named::F1, false);
        assert!(commands.try_recv().is_err());
        press(&mut app, map, Named::F1, false);
        assert!(matches!(commands.try_recv(), Ok(RigCommand::SendMorse(_))));
        press(&mut app, settings, Named::Escape, true);
        assert!(app.cw_sending() && commands.try_recv().is_err());
        press(&mut app, log, Named::Escape, true);
        assert_eq!((app.cw_sending(), commands.try_recv()), (false, Ok(RigCommand::StopMorse)));
        // Bez nadawania Esc w filtrze logu działa jak dotąd i nie rusza New QSO.
        assert!(!app.entry_active);
        press(&mut app, log, Named::Escape, true);
        assert_eq!(entry_now(&app), filled);

        // Alt+Q i Alt+U uaktywniają okno z New QSO i stawiają kursor w polu znaku.
        assert_eq!(app.run(Command::ToggleRun).units(), 2);
        assert!(app.entry_active);
        app.entry_active = false;
        assert_eq!(app.run(Command::ReturnToRun).units(), 2);
        assert!(app.entry_active);

        // Tryb Standard nie należy do zasięgu.
        app.cw_until = Some(std::time::Instant::now() + Duration::from_secs(60));
        while commands.try_recv().is_ok() {}
        app.toggle_contest();
        press(&mut app, log, Named::Escape, false);
        press(&mut app, main, Named::F1, false);
        assert!(app.cw_sending() && commands.try_recv().is_err());
        finish(app, path, catalog);
    }

    /// add-contest-bandmap-jump 3.1, 3.2: miejsce Run, Alt+Q i Alt+U.
    #[tokio::test]
    async fn powrot_do_run() {
        use crate::rig::RigCommand;
        let (mut app, path, catalog, mut commands) = app_for_jumps(&[("DL1ABC", 14_027), ("OK1XYZ", 14_031), ("G4ABC", 14_045)]).await;
        let back = |app: &mut App| { let _task = app.update(Message::Cmd(Command::ReturnToRun)); };
        let toggle = |app: &mut App| { let _task = app.update(Message::Cmd(Command::ToggleRun)); };
        let freq = |app: &mut App, khz: &str| { let _task = app.update(Message::Entry(EntryField::Freq, khz.into())); };

        // Bez zapamiętanego miejsca (pusta częstotliwość przy wyjściu z Run) częstotliwość zostaje.
        freq(&mut app, "");
        let _task = app.update(Message::SetRunMode(OperatingMode::SearchAndPounce));
        assert_eq!(app.run_place, None);
        freq(&mut app, "14027");
        let _task = app.update(Message::Entry(EntryField::Call, "DL1ABC".into()));
        back(&mut app);
        let empty = |khz: &str| (String::new(), khz.to_owned());
        assert_eq!((entry_now(&app), app.contest_mode, commands.try_recv().is_err()), (empty("14027"), OperatingMode::Run, true));

        // Kilka skoków z Run: powrót na pierwsze miejsce, z pustym wpisem i po przerwaniu CW.
        freq(&mut app, "14025");
        jump(&mut app, Named::ArrowUp);
        jump(&mut app, Named::ArrowUp);
        assert_eq!(entry_now(&app).0, "OK1XYZ");
        while commands.try_recv().is_ok() {}
        app.core.log.as_mut().unwrap().contest_rcvd = Some("CA 1".into());
        app.cw_until = Some(std::time::Instant::now() + Duration::from_secs(60));
        back(&mut app);
        assert_eq!((entry_now(&app), app.contest_mode), (at("", 14_025), OperatingMode::Run));
        assert_eq!(app.core.log.as_ref().unwrap().contest_rcvd, None);
        assert_eq!((commands.try_recv(), commands.try_recv()), (Ok(RigCommand::StopMorse), Ok(tuned(14_025))));

        // W Run skrót tylko stawia kursor w polu znaku, choć miejsce jest zapamiętane. Przycisk
        // Run też nie czyści wtedy pól.
        freq(&mut app, "14040");
        let _task = app.update(Message::Entry(EntryField::Call, "DL1ABC".into()));
        let before = entry_now(&app);
        app.entry_active = false;
        assert_eq!(app.return_to_run().units(), 1, "fokus w polu znaku");
        assert!(app.entry_active);
        let _task = app.update(Message::SetRunMode(OperatingMode::Run));
        assert_eq!((entry_now(&app), commands.try_recv().is_err()), (before.clone(), true));

        // Alt+U na S&P nie zmienia pól, także pustego raportu, a wyjście z Run daje nowe miejsce.
        app.core.log.as_mut().unwrap().entry.rst_rcvd.clear();
        toggle(&mut app);
        assert_eq!((entry_now(&app), app.contest_mode), (before, OperatingMode::SearchAndPounce));
        assert_eq!(app.core.log.as_ref().unwrap().entry.rst_rcvd, "");
        assert_eq!(app.run_place, Some((14_040_000, "CW".into())));
        // Z powrotem na Run: pola puste, częstotliwość bez zmian, CW trwa.
        app.cw_until = Some(std::time::Instant::now() + Duration::from_secs(60));
        toggle(&mut app);
        assert_eq!((entry_now(&app), app.contest_mode, commands.try_recv().is_err()), (empty("14040"), OperatingMode::Run, true));
        assert!(app.cw_sending());
        app.cw_until = None;
        // Przyciski myszą: S&P zostawia wpis, Run czyści także grupę odebraną.
        let _task = app.update(Message::Entry(EntryField::Call, "DL1ABC".into()));
        app.core.log.as_mut().unwrap().contest_rcvd = Some("CA 1".into());
        let _task = app.update(Message::SetRunMode(OperatingMode::SearchAndPounce));
        assert_eq!(entry_now(&app).0, "DL1ABC");
        let _task = app.update(Message::SetRunMode(OperatingMode::Run));
        assert_eq!((entry_now(&app), &app.core.log.as_ref().unwrap().contest_rcvd), (empty("14040"), &None));
        jump(&mut app, Named::ArrowUp);
        assert_eq!(entry_now(&app), at("G4ABC", 14_045));
        back(&mut app);
        assert_eq!(entry_now(&app), at("", 14_040));

        // Przycisk S&P kliknięty myszą zapamiętuje nowe miejsce, a Alt+Q działa zaraz po nim.
        freq(&mut app, "14050");
        app.entry_active = false;
        let _task = app.update(Message::SetRunMode(OperatingMode::SearchAndPounce));
        assert_eq!(app.run_place, Some((14_050_000, "CW".into())));
        assert!(app.contest_keys(app.main_id));

        // Inne pasmo i brak radia.
        app.settings.rig.enabled = false;
        app.rig_state = None;
        while commands.try_recv().is_ok() {}
        freq(&mut app, "7010");
        assert_eq!(app.core.log.as_ref().unwrap().entry.band, "40M");
        back(&mut app);
        assert_eq!((entry_now(&app), commands.try_recv().is_err()), (at("", 14_050), true));
        assert_eq!(app.core.log.as_ref().unwrap().entry.band, "20M");

        // Zmiana zawodów i zamknięcie logu kasują miejsce.
        assert!(app.run_place.is_some());
        let profile = app.active_contest.as_ref().unwrap().profile;
        let session = crate::settings::ContestSession { contest: "test-serial-zone".into(), profile, previous_profile: None };
        app.contest_pending = Some((app.core.log.as_ref().unwrap().info.log_id, session));
        app.update_contest(&mut Effects { contest_profile_selected: true, ..Default::default() });
        assert_eq!((app.active_contest.as_ref().unwrap().name.as_str(), &app.run_place), ("test-serial-zone", &None));
        toggle(&mut app);
        assert!(app.run_place.is_some());
        let _task = app.run(Command::CloseLog);
        until(&mut app, |app| app.core.log.is_none()).await;
        assert_eq!(app.run_place, None);
        finish(app, path, catalog);
    }

    /// Bez pobierania danych z internetu nie ma żadnej pętli pobierania; obie listy mają
    /// własne pętle, gdy pobieranie jest włączone.
    #[test]
    fn pobieranie_list_wylaczone() {
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        assert_eq!(app.online_feeds(), ["space-weather", crate::cty::DATASET.id, crate::cty::BIG_DATASET.id, crate::dxpedition::DATASET.id]);
        app.settings.internet = false;
        assert!(app.online_feeds().is_empty());
    }

    /// add-dxpedition-window: okno w obu trybach okien, przerysowanie co minutę tylko przy
    /// otwartym oknie, wyróżnienie ze spotem mimo filtra Clustera i do wygaśnięcia spotu.
    #[tokio::test]
    async fn okno_dxpedition() {
        use crate::dxpedition::Expedition;
        let day = |n: i64| oxilog_core::time::format_utc(unix_now() + n * 86_400)[..10].to_owned();
        for mode in [WindowMode::Single, WindowMode::Multi] {
            let (path, _, _) = log_with_profile("Dom").await;
            let settings = Settings { window_mode: mode, internet: false, ..Settings::default().upgraded(Lang::Pl) };
            let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
            until(&mut app, |app| app.core.log.is_some()).await;
            app.ws.close(WindowKind::Map);
            assert!(!app.needs_redraw_tick(), "{mode:?}: okno zamknięte");
            let _task = app.run(Command::ToggleWindow(WindowKind::Dxpeditions));
            let _task = app.after_update();
            assert!(app.needs_redraw_tick(), "{mode:?}: okno otwarte");
            let window = app.os_windows.get(&WindowKind::Dxpeditions).copied().unwrap_or(app.main_id);

            // Brak kopii, potem lista z pobrania bez ponownego uruchamiania.
            app.dxpeditions = None;
            drop(app.view(window));
            let list = vec![Expedition { entity: "Falkland Is".into(), calls: vec!["VP8TAA".into()], start: day(-3), end: day(3) }];
            let _task = app.update(Message::Dxpeditions(crate::online::Cached { fetched_at: unix_now(), data: list }));
            let marks = |app: &App, now| app.dxpedition_rows(now).iter().map(|r| (r.active, r.spotted)).collect::<Vec<_>>();
            assert_eq!(marks(&app, unix_now()), [(true, false)]);

            // Spot na 40M przy filtrze 20M, ukrytym źródle i poza granicami pasma: wiersz i tak wyróżniony.
            app.settings.cluster.band_filter = crate::cluster::BandFilter::Selected(["20M".to_owned()].into());
            let now = unix_now();
            let spot = oxilog_core::spot::Spot { id: 0, time: now, dx_call: "VP8TAA".into(), freq_hz: 7_225_000, band: Some("40M"),
                mode: Some("CW"), spotter: String::new(), comment: String::new(), sota_ref: None, info: Default::default(), sources: Vec::new(), mode_source: Default::default(), outside: false };
            assert!(app.spots.add(spot, now) && app.spots.spots()[0].outside);
            assert_eq!(marks(&app, now), [(true, true)]);
            drop(app.view(window));

            // Po 60 minutach spot znika z listy: zostaje tylko zaznaczenie trwającej ekspedycji.
            assert!(app.spots.expire(now + 3601));
            assert_eq!(marks(&app, now), [(true, false)]);

            let _task = app.run(Command::ToggleWindow(WindowKind::Dxpeditions));
            assert!(!app.needs_redraw_tick(), "{mode:?}: okno ponownie zamknięte");
            drop(app);
            let _ = std::fs::remove_file(&path);
        }
    }

    /// add-sota-csv-export 2.2: eksport całego logu i widocznych QSO z menu Dyplomy, komunikat
    /// z liczbą pominiętych, wpisy Dziennika ze źródłem `sota` bez treści komentarza.
    #[tokio::test]
    async fn eksport_sota_z_menu() {
        use crate::applog::Level::{Error, Info, Warn};
        let path = std::env::temp_dir().join(format!("oxilog-sota-{}.oxilog", Uuid::now_v7()));
        {
            let mut lb = oxilog_core::Logbook::new(oxilog_core::Log::create_sqlite(&path).await.unwrap(), false);
            let mut station = oxilog_core::StationValues::new();
            station.set("station_call", "SP9ABC/P").unwrap();
            station.set("my_sota_ref", "SP/BZ-001").unwrap();
            let p = lb.create_profile("Szczyt", station).await.unwrap();
            lb.set_active_profile(p.id).await.unwrap();
            let adif = "<CALL:5>G4ELZ<QSO_DATE:8>20261220<TIME_ON:4>1202<BAND:3>40m<FREQ:5>7.032<MODE:2>CW<COMMENT:17>SOTA-PRIVATE-NOTE<EOR>\n\
                        <CALL:5>G3NOH<QSO_DATE:8>20261221<TIME_ON:4>0900<BAND:3>20m<MODE:2>CW<EOR>";
            let adif = oxilog_core::adif::parse(adif.as_bytes()).unwrap();
            lb.import_adif(&adif, oxilog_core::ImportProfile::Profile(p.id), None).await.unwrap();
            // QSO SOTA bez Profilu QSO i bez znaku stacji.
            let mut overrides = oxilog_core::StationValues::new();
            overrides.set("my_sota_ref", "SP/BZ-001").unwrap();
            let record = oxilog_core::model::QsoRecord {
                id: Uuid::now_v7(),
                profile_id: None,
                qso_time: "2026-12-21T10:00:00Z".into(),
                operator: None,
                qso: oxilog_core::NewQso { call: "DL9SKP".into(), band: Some("20M".into()), mode: "CW".into(), overrides, ..Default::default() },
                qsl: Default::default(),
                upload: Default::default(),
                card_sent: Default::default(),
                adif_extra: None,
            };
            lb.import_qsos(vec![record], None).await.unwrap();
            lb.close().await;
        }
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|l| l.rows.len() == 3)).await;
        let _task = app.run(Command::ExportSota);
        assert!(app.core.log.as_ref().unwrap().sota_export.is_some(), "okno zakresu");
        // Anulowane okno zapisu: okno zakresu zostaje, pliku nie ma.
        let _task = app.handle(Message::SotaExportFile(None));
        assert!(app.core.log.as_ref().unwrap().sota_export.is_some());

        let out = std::env::temp_dir().join(format!("oxilog-sota-out-{}.csv", Uuid::now_v7()));
        let _task = app.handle(Message::SotaExportFile(Some(out.clone())));
        until(&mut app, |app| app.core.log.as_ref().unwrap().sota_export.is_none()).await;
        let file = std::fs::read_to_string(&out).unwrap();
        assert_eq!(file.lines().count(), 2, "{file}");
        assert!(file.starts_with("V2,SP9ABC/P,SP/BZ-001,20/12/26,1202,7.032MHz,CW,G4ELZ,,SOTA-PRIVATE-NOTE\r\n"), "{file}");
        let done = tr!("sota-exported", count = 2, skipped = 1, path = out.display().to_string());
        assert!(log_count(Info, "sota", &[&done]) > 0, "INFO z liczbą pominiętych");
        assert!(log_count(Warn, "sota", &["SOTA export skipped QSO with DL9SKP 2026-12-21T10:00:00Z: no station callsign"]) > 0);
        assert!(log_count(Warn, "sota", &["SP/BZ-001", "20/12/26, 21/12/26"]) > 0, "aktywacja w dwa dni");
        let (status, warn) = app.core.status.clone().unwrap();
        assert!(warn && status.starts_with(&done) && status.contains("SP/BZ-001"), "{status}");

        // Widoczne QSO: tylko 20M.
        let _task = app.run(Command::ExportSota);
        let _task = app.handle(Message::SotaExportScope(crate::adif_app::ExportScope::Visible));
        {
            let log = app.core.log.as_mut().unwrap();
            log.view = (0..log.rows.len()).filter(|&i| log.rows[i].band.as_deref() == Some("20M")).collect();
        }
        let _task = app.handle(Message::SotaExportFile(Some(out.clone())));
        until(&mut app, |app| app.core.log.as_ref().unwrap().sota_export.is_none()).await;
        let file = std::fs::read_to_string(&out).unwrap();
        assert_eq!(file, "V2,SP9ABC/P,SP/BZ-001,21/12/26,0900,14MHz,CW,G3NOH,,\r\n");

        // Błąd zapisu: ERROR ze źródłem `sota`.
        let bad = std::env::temp_dir().join("brak-katalogu-oxilog-sota-app").join("x.csv");
        let _task = app.run(Command::ExportSota);
        let _task = app.handle(Message::SotaExportFile(Some(bad)));
        until(&mut app, |app| app.core.log.as_ref().unwrap().sota_export.is_none()).await;
        assert!(app.core.status.as_ref().unwrap().1);
        assert!(log_count(Error, "sota", &[&tr!("sota-io", error = "")]) > 0);
        for level in [Info, Warn, Error] {
            assert_eq!(log_count(level, "sota", &["SOTA-PRIVATE-NOTE"]), 0, "komentarz poza Dziennikiem");
        }
        drop(app);
        let _ = std::fs::remove_file(&out);
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
    }

    #[tokio::test]
    async fn okno_dyplomow_osobne_i_z_logiem() {
        use crate::awards::{Award, Group, RefAward};
        use crate::ui::awards_view::AwardsMsg;
        for mode in [WindowMode::Single, WindowMode::Multi] {
            // Bez logu: jedyna pozycja menu Dyplomy (między Contest a Okno) nieaktywna, bez znacznika.
            let (app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
            assert_eq!(crate::menubar::MENUS[4].title, "menu-awards");
            let items = crate::menubar::entries(&app, "menu-awards");
            assert_eq!(items.len(), 2);
            assert!(matches!(items[0].command, Command::ShowWindow(WindowKind::Awards)));
            assert!(!items[0].enabled && items[0].label == tr!("window-awards"));
            assert!(matches!(items[1].command, Command::ExportSota));
            assert!(!items[1].enabled && items[1].label == tr!("menu-export-sota"));
            drop(app);

            let path = std::env::temp_dir().join(format!("oxilog-awards-{}.sqlite", Uuid::now_v7()));
            oxilog_core::Log::create_sqlite(&path).await.unwrap().close().await;
            let settings = Settings { window_mode: mode, ..Settings::default().upgraded(Lang::Pl) };
            let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
            until(&mut app, |app| app.core.log.is_some()).await;
            let _task = app.update(Message::Cmd(Command::ShowWindow(WindowKind::Awards)));
            let _task = app.after_update();
            assert!(app.ws.is_open(WindowKind::Awards), "{mode:?}");
            assert!(app.os_windows.contains_key(&WindowKind::Awards), "okno systemowe w trybie {mode:?}");
            assert!(!app.ws.dock().panes().contains(&WindowKind::Awards), "nie jest ramką");
            assert!(!crate::menubar::entries(&app, "menu-window").iter().any(|e| matches!(e.command, Command::ToggleWindow(WindowKind::Awards))), "nie ma go w menu Okno");
            assert!(crate::menubar::entries(&app, "menu-awards").iter().all(|e| e.enabled));
            // Ponowne kliknięcie nie zamyka okna.
            let _task = app.update(Message::Cmd(Command::ShowWindow(WindowKind::Awards)));
            let _task = app.after_update();
            assert!(app.ws.is_open(WindowKind::Awards) && app.os_windows.contains_key(&WindowKind::Awards));
            // Stan widoku: wybór dyplomu, grupy, filtrów; szukanie osobno dla każdego dyplomu.
            let _task = app.update(Message::Awards(AwardsMsg::Group(Group::Cw)));
            let _task = app.update(Message::Awards(AwardsMsg::Search("mon".into())));
            let sota = Award::Ref(RefAward::Sota);
            let _task = app.update(Message::Awards(AwardsMsg::Select(sota)));
            let _task = app.update(Message::Awards(AwardsMsg::Search("sp/".into())));
            let _task = app.update(Message::Awards(AwardsMsg::Select(Award::Ref(RefAward::Pota))));
            let _task = app.update(Message::Awards(AwardsMsg::Search("sp-".into())));
            let _task = app.update(Message::Awards(AwardsMsg::Select(sota)));
            let v = &app.awards_view;
            assert_eq!((v.award, v.group, v.closed_search[0].as_str()), (sota, Group::Cw, "mon"));
            assert_eq!(v.ref_search, ["sp/".to_owned(), "sp-".into(), String::new(), String::new()], "osobne szukanie dla każdego dyplomu");
            let names: Vec<&str> = Award::ALL.iter().map(|a| a.name()).collect();
            assert_eq!(names, ["DXCC", "WAZ", "WAC", "WAS", "VUCC", "SOTA", "POTA", "WWFF", "IOTA"]);
            // Rysowanie obu dyplomów, z listą krajów i bez niej.
            let id = app.os_windows[&WindowKind::Awards];
            drop(app.view(id));
            app.cty = Some(std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()));
            app.big_cty = app.cty.clone();
            let _task = app.update(Message::Awards(AwardsMsg::HideUnworked(true)));
            // Rysowanie każdego dyplomu.
            for a in Award::ALL {
                let _task = app.update(Message::Awards(AwardsMsg::Select(a)));
                drop(app.view(id));
            }
            // Zamknięcie logu zamyka okno systemowe.
            app.core.send(Request::CloseLog, Kind::Close);
            until(&mut app, |app| app.core.log.is_none()).await;
            let _task = app.after_update();
            assert!(!app.os_windows.contains_key(&WindowKind::Awards), "{mode:?}");
            let _ = std::fs::remove_file(&path);
        }
    }

    #[tokio::test]
    async fn uklady_okien_trybu_pracy() {
        for mode in [WindowMode::Single, WindowMode::Multi] {
            let path = std::env::temp_dir().join(format!("oxilog-work-layout-{}.sqlite", Uuid::now_v7()));
            oxilog_core::Log::create_sqlite(&path).await.unwrap().close().await;
            let settings = Settings { window_mode: mode, ..Settings::default().upgraded(Lang::Pl) };
            let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
            until(&mut app, |app| app.core.log.is_some()).await;
            app.ws.open(WindowKind::Map);
            app.ws.close(WindowKind::Contest);
            app.ws.open(WindowKind::Awards);
            let _task = app.after_update();

            // Wejście w Contest (jak z `contest_app`): kopia układu Standard, potem własne zmiany.
            app.settings.work_mode = WorkMode::Contest;
            let _task = app.after_update();
            assert_eq!(app.ws.work_mode(), WorkMode::Contest);
            assert!(app.ws.is_open(WindowKind::Map));
            let _task = app.run(Command::ToggleWindow(WindowKind::Map));
            let _task = app.run(Command::ToggleWindow(WindowKind::Contest));
            let _task = app.after_update();
            let shown = |app: &App, k: WindowKind| match mode {
                WindowMode::Multi => app.os_windows.contains_key(&k),
                WindowMode::Single => app.panes.as_ref().is_some_and(|p| p.iter().any(|(_, w)| *w == k)),
            };
            assert!(shown(&app, WindowKind::Contest) && !shown(&app, WindowKind::Map), "{mode:?}");

            // Powrót do Standard odtwarza jego okna, a ponowne wejście układ Contest.
            app.settings.work_mode = WorkMode::Standard;
            let _task = app.after_update();
            assert!(shown(&app, WindowKind::Map) && !shown(&app, WindowKind::Contest), "{mode:?}");
            // Dyplomy poza układami trybu pracy (add-awards): otwarte w obu trybach pracy.
            assert!(app.ws.is_open(WindowKind::Awards) && app.os_windows.contains_key(&WindowKind::Awards), "{mode:?}");
            app.settings.work_mode = WorkMode::Contest;
            let _task = app.after_update();
            assert!(shown(&app, WindowKind::Contest) && !shown(&app, WindowKind::Map), "{mode:?}");
            let saved = app.snapshot();
            assert!(saved.layout(mode).open.contains(&WindowKind::Map));
            let contest = match mode {
                WindowMode::Single => saved.contest_single_layout.as_ref(),
                WindowMode::Multi => saved.contest_multi_layout.as_ref(),
            };
            assert!(contest.unwrap().open.contains(&WindowKind::Contest));
            assert!(app.ws.is_open(WindowKind::Awards) && app.os_windows.contains_key(&WindowKind::Awards), "{mode:?}");
            let _ = std::fs::remove_file(&path);
        }
    }

    #[tokio::test]
    async fn wsjtx_wlaczenie_i_zmiana_portu() {
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        assert_eq!((app.settings.wsjtx.enabled, app.settings.wsjtx.port, app.wsjtx_port_edit.as_str()), (false, 2237, "2237"));
        let _task = app.handle(Message::WsjtxEnabled(true));
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let _task = app.handle(Message::Wsjtx(crate::wsjtx::WsjtxEvent::Listening(tx)));
        assert!(app.wsjtx.cmd.is_some());
        // Niepoprawny port nie zmienia nasłuchu.
        for bad in ["", "0", "70000", "abc"] {
            let _task = app.handle(Message::WsjtxPort(bad.into()));
            assert_eq!(app.settings.wsjtx.port, 2237);
            assert!(app.wsjtx.cmd.is_some());
        }
        // Nowy port: nowe gniazdo (stan zadania od nowa).
        let _task = app.handle(Message::WsjtxPort("2238".into()));
        assert_eq!(app.settings.wsjtx.port, 2238);
        assert!(app.wsjtx.cmd.is_none());
        let _task = app.handle(Message::Wsjtx(crate::wsjtx::WsjtxEvent::Failed("Address already in use".into())));
        assert_eq!(app.wsjtx.error.as_deref(), Some("Address already in use"));
        // Wyłączenie i ponowne włączenie zaczyna nasłuch od nowa; ustawienia trafiają do zapisu.
        let _task = app.handle(Message::WsjtxEnabled(false));
        let _task = app.handle(Message::WsjtxEnabled(true));
        assert!(app.wsjtx.error.is_none());
        assert_eq!(app.snapshot().wsjtx, crate::wsjtx::WsjtxSettings { enabled: true, port: 2238 });
    }

    /// add-wsjt-x-udp, zadanie 3.2: lokalny nadawca UDP jak WSJT-X, odbiornik OxiLog
    /// i aplikacja z otwartym logiem.
    #[tokio::test]
    async fn wsjtx_spoty_wyroznienia_i_zapis_qso() {
        use crate::wsjtx::{WsjtxEvent, bind, serve};
        use oxilog_core::spot::SpotSource;
        use oxilog_core::wsjtx::{self as proto, Decode, Status, sender};

        let path = std::env::temp_dir().join(format!("oxilog-wsjtx-{}.sqlite", Uuid::now_v7()));
        let mut book = oxilog_core::Logbook::new(oxilog_core::Log::create_sqlite(&path).await.unwrap(), false);
        let dom = book.create_profile("Dom", oxilog_core::StationValues::new().with("station_call", "SP9ABC").unwrap()).await.unwrap();
        book.set_active_profile(dom.id).await.unwrap();
        // Niemcy już zaliczone.
        let dl = NewQso { call: "DL1ABC".into(), band: Some("20M".into()), mode: "FT8".into(), dxcc: oxilog_core::model::DxccFields { dxcc: Some(230), ..Default::default() }, ..Default::default() };
        book.save_qso(dl).await.unwrap();
        book.close().await;

        let mut settings = Settings::default().upgraded(Lang::Pl);
        settings.wsjtx.enabled = true;
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        app.cty = Some(std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()));
        app.big_cty = app.cty.clone();
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1 && log.dxcc.is_loaded() && log.rows.len() == 1)).await;
        let _task = app.handle(Message::PickProfile(dom.id));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(dom.id)).await;

        // Odbiornik na wolnym porcie; zdarzenia idą do aplikacji jak z subskrypcji.
        let socket = bind(0).unwrap();
        let server = socket.local_addr().unwrap();
        let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ev_tx, mut ev_rx) = tokio::sync::mpsc::unbounded_channel();
        tokio::spawn(serve(socket, cmd_rx, ev_tx));
        let _task = app.handle(Message::Wsjtx(WsjtxEvent::Listening(cmd_tx)));
        let wsjtx = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let mut buf = vec![0u8; 4096];
        macro_rules! send_and_handle {
            ($data:expr) => {{
                wsjtx.send_to(&$data, server).await.unwrap();
                let ev = tokio::time::timeout(Duration::from_secs(2), ev_rx.recv()).await.expect("brak zdarzenia").unwrap();
                let _task = app.handle(Message::Wsjtx(ev));
            }};
        }
        macro_rules! highlighted {
            () => {
                match tokio::time::timeout(Duration::from_millis(300), wsjtx.recv_from(&mut buf)).await {
                    Ok(r) => Some(proto::decode(&buf[..r.unwrap().0]).unwrap()),
                    Err(_) => None,
                }
            };
        }
        wsjtx.send_to(&sender::status(2, "WSJT-X", &Status { dial_hz: 14_074_000, mode: "FT8".into(), dx_call: String::new(), de_call: "SP9ABC".into() }), server).await.unwrap();
        // Dekody z bieżącej doby, żeby spoty nie były za stare dla listy.
        let now_ms = (unix_now().rem_euclid(86_400) * 1000) as u32;
        let cq = |call: &str, period: u32| Decode { new: true, time_ms: period, snr: -12, df_hz: 1250, mode: "~".into(), message: format!("CQ {call} PM95"), ..Default::default() };

        // Nowy podmiot: spot WSJT-X w Clusterze i wyróżnienie w WSJT-X.
        send_and_handle!(sender::decode(2, "WSJT-X", &cq("JA1ABC", now_ms.saturating_sub(30_000))));
        let spot = app.spots.spots().iter().find(|s| s.dx_call == "JA1ABC").expect("spot").clone();
        assert_eq!((spot.freq_hz, spot.mode, spot.sources.as_slice()), (14_075_250, Some("FT8"), &[SpotSource::Wsjtx][..]));
        let h = highlighted!().expect("wyróżnienie");
        assert!(matches!(h.body, proto::Body::Other(13)));
        // Kraj zaliczony: bez wyróżnienia, ale ze spotem.
        send_and_handle!(sender::decode(2, "WSJT-X", &Decode { message: "CQ DL2ABC JO31".into(), df_hz: 800, ..cq("", now_ms.saturating_sub(15_000)) }));
        assert!(highlighted!().is_none());
        assert!(app.spots.spots().iter().any(|s| s.dx_call == "DL2ABC"));
        // Nowy kraj, ale dekod o niskiej pewności: spot z „?”, bez wyróżnienia.
        send_and_handle!(sender::decode(2, "WSJT-X", &Decode { low_confidence: true, df_hz: 2000, ..cq("VK2ABC", now_ms.saturating_sub(15_000)) }));
        assert!(highlighted!().is_none());
        assert!(app.spots.spots().iter().any(|s| s.dx_call == "VK2ABC" && s.comment.ends_with(" ?")));

        // Ukryte spoty WSJT-X i zamknięty Cluster: zapis QSO działa dalej.
        let _task = app.handle(Message::ClusterShowWsjtx(false));
        assert!(!app.settings.cluster.shows(&spot));
        assert!(!app.ws.is_open(WindowKind::Cluster));
        let adif = "<adif_ver:5>3.1.0<programid:6>WSJT-X<EOH><call:6>JA1ABC<gridsquare:4>PM95<mode:3>FT8<rst_sent:3>-10<rst_rcvd:3>-12<qso_date:8>20261218<time_on:6>123445<band:3>20m<freq:9>14.075250<EOR>";
        // QSOLogged przed LoggedADIF dla tej samej łączności: jeden wpis.
        wsjtx.send_to(&sender::qso_logged(2, "WSJT-X", "JA1ABC"), server).await.unwrap();
        send_and_handle!(sender::logged_adif(2, "WSJT-X", adif));
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 2).await;
        let row = app.core.log.as_ref().unwrap().rows.iter().find(|r| r.call == "JA1ABC").unwrap().clone();
        assert_eq!(row.qso_time, "2026-12-18T12:34:45Z");
        // Dyplomy (add-awards 2.2): Niemcy z wczytanego zestawienia, Japonia dopisana bez ponownego wczytania.
        {
            use crate::awards::{ClosedAward, Group, Key};
            use crate::dxcc_state::Status;
            let aw = app.core.log.as_ref().unwrap().awards.closed(ClosedAward::Dxcc);
            assert_eq!(aw.cell(Key::Num(230), "20M", Group::Data), Some(Status::Worked));
            assert_eq!(aw.cell(Key::Num(339), "20M", Group::Data), Some(Status::Worked));
            assert_eq!(aw.cell(Key::Num(339), "20M", Group::Cw), None);
        }
        // Japonia jest już zaliczona: kolejne dekody bez wyróżnienia.
        send_and_handle!(sender::decode(2, "WSJT-X", &cq("JA1XYZ", now_ms)));
        assert!(highlighted!().is_none());
        // Retransmisja tego samego rekordu.
        send_and_handle!(sender::logged_adif(2, "WSJT-X", adif));
        until(&mut app, |app| app.core.status.as_ref().is_some_and(|(m, _)| m == &tr!("msg-wsjtx-duplicate"))).await;
        assert_eq!(app.core.log.as_ref().unwrap().rows.len(), 2);

        // Zamknięty log: informacja, a QSO nie czeka na następne otwarcie.
        app.core.send(Request::CloseLog, Kind::Close);
        until(&mut app, |app| app.core.log.is_none()).await;
        send_and_handle!(sender::logged_adif(2, "WSJT-X", &adif.replace("123445", "130000")));
        assert_eq!(app.core.status.as_ref().map(|(m, e)| (m.clone(), *e)), Some((tr!("wsjtx-no-log"), true)));
        drop(app);
        let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
        assert_eq!(book.qsos().await.unwrap().len(), 2);
        book.close().await;
        std::fs::remove_file(path).unwrap();
    }

    #[tokio::test]
    async fn automatyczny_wybor_zawodow_i_profile_w_oknie() {
        let path = std::env::temp_dir().join(format!("oxilog-auto-contest-{}.sqlite", Uuid::now_v7()));
        let mut book = oxilog_core::Logbook::new(oxilog_core::Log::create_sqlite(&path).await.unwrap(), false);
        let station = oxilog_core::StationValues::new().with("station_call", "SP9ABC").unwrap();
        let home = book.create_profile("Dom", station.clone()).await.unwrap();
        let cw = book.create_profile("CQ CW", station.clone().with("contest_id", "cq-ww-cw").unwrap()).await.unwrap();
        book.create_profile("CQ SSB", station.with("contest_id", "CQ-WW-SSB").unwrap()).await.unwrap();
        for (profile, call, band) in [(home.id, "DL1ABC", "20M"), (cw.id, "JA1ABC", "20M"), (cw.id, "K1ABC", "40M")] {
            book.set_active_profile(profile).await.unwrap();
            book.save_qso(NewQso { call: call.into(), band: Some(band.into()), mode: "CW".into(), ..Default::default() }).await.unwrap();
        }
        book.close().await;
        let catalog_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests");
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 3)).await;
        let _task = app.handle(Message::PickProfile(cw.id));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(cw.id)).await;
        let _task = app.handle(Message::FilterProfile(QsoTable::Log, Some(Some(home.id))));
        let filter = app.core.log.as_ref().unwrap().filter.clone();

        // Jedna pasująca definicja: zawody bez okna wyboru, Log filtruje po profilu zawodów.
        app.contest_catalog = oxilog_core::contest::Catalog::read(&catalog_path);
        app.select_contest();
        assert!(app.contest_picker.is_none());
        until(&mut app, |app| app.active_contest.as_ref().is_some_and(|active| active.state.is_some())).await;
        let active = app.active_contest.as_ref().unwrap();
        assert_eq!((active.profile, active.name.as_str()), (cw.id, "CQ WW DX CW"));
        assert_eq!(app.settings.work_mode, WorkMode::Contest);
        assert_eq!(app.core.log.as_ref().unwrap().filter.profile, Some(Some(cw.id)));

        // Filtr profilu jest zablokowany; pozostałe filtry działają, a czyszczenie go zostawia.
        let view = |app: &mut App| {
            let _task = app.after_update();
            let log = app.core.log.as_ref().unwrap();
            log.view.iter().map(|&i| log.rows[i].call.clone()).collect::<Vec<_>>()
        };
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 3).await;
        for attempt in [None, Some(None), Some(Some(home.id))] {
            let _task = app.handle(Message::FilterProfile(QsoTable::Log, attempt));
            assert_eq!(app.core.log.as_ref().unwrap().filter.profile, Some(Some(cw.id)));
        }
        let _task = app.handle(Message::FilterBand(QsoTable::Log, Some("40M".into())));
        assert_eq!(view(&mut app), ["K1ABC"]);
        let _task = app.handle(Message::Search(QsoTable::Log, "ZZ".into()));
        assert!(view(&mut app).is_empty());
        let _task = app.handle(Message::ClearFilters(QsoTable::Log));
        let locked = crate::listview::Filter { profile: Some(Some(cw.id)), ..Default::default() };
        assert_eq!(app.core.log.as_ref().unwrap().filter, locked);
        let mut calls = view(&mut app);
        calls.sort();
        assert_eq!(calls, ["JA1ABC", "K1ABC"]);
        let _task = app.handle(Message::FilterBand(QsoTable::Log, Some("40M".into())));

        // Powrót do Standard: ten sam profil i wcześniejszy filtr, bez filtra pasma z zawodów.
        app.toggle_contest();
        assert_eq!(app.settings.work_mode, WorkMode::Standard);
        assert_eq!(app.core.log.as_ref().unwrap().filter, filter);
        until(&mut app, |app| !app.core.qso_save_pending() && app.core.log.as_ref().unwrap().session.active_profile() == Some(cw.id)).await;
        assert_eq!(app.core.log.as_ref().unwrap().session.active_profile(), Some(cw.id));
        let _task = app.handle(Message::FilterProfile(QsoTable::Log, None));
        assert_eq!(app.core.log.as_ref().unwrap().filter.profile, None);

        // Profil bez identyfikatora: okno „Zawody” i tryb Standard do zatwierdzenia.
        let _task = app.handle(Message::PickProfile(home.id));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(home.id)).await;
        app.select_contest();
        assert!(app.contest_picker.is_some());
        assert_eq!(app.settings.work_mode, WorkMode::Standard);
        let picked = |app: &App| app.contest_picker.as_ref().unwrap().profile;
        // Zapamiętany profil sesji CQ WW CW nadal pasuje.
        app.choose_contest("cq-ww-cw".into());
        assert_eq!(picked(&app), Some(cw.id));
        // Zmiana zawodów unieważnia zaznaczenie.
        app.choose_contest("cq-ww-ssb".into());
        assert_eq!(picked(&app), None);
        // Nieaktualne zaznaczenie zostaje odrzucone przy zatwierdzeniu.
        let _task = app.handle(Message::ContestProfile(Some(cw.id)));
        app.accept_contest();
        assert_eq!(picked(&app), None);
        assert!(app.contest_pending.is_none() && !app.contest_picker.as_ref().unwrap().busy);
        // Bez pasujących profili: nowy profil z identyfikatorem wybranych zawodów.
        app.choose_contest("spdxcontest".into());
        assert_eq!(picked(&app), None);
        app.accept_contest();
        until(&mut app, |app| app.active_contest.as_ref().is_some_and(|active| active.state.is_some())).await;
        let log = app.core.log.as_ref().unwrap();
        let created = log.active_profile().unwrap();
        assert!(![home.id, cw.id].contains(&created.id));
        assert_eq!(created.station.text("contest_id"), Some("SPDXCONTEST"));
        drop(app);
        std::fs::remove_file(path).unwrap();
    }

    /// add-bundled-contests: wejście w Contest wczytuje paczkę i katalog użytkownika od nowa,
    /// więc widać plik dodany po starcie; bez definicji program zostaje w trybie Standard.
    #[tokio::test]
    async fn definicje_z_paczki_i_uzytkownika_przy_wejsciu_w_contest() {
        let (path, _, _) = log_with_profile("Dom").await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.is_some()).await;
        let user = std::env::temp_dir().join(format!("oxilog-user-contests-{}", Uuid::now_v7()));
        app.contest_dirs = contest_app::ContestDirs { package: None, user: user.clone() };
        app.toggle_contest();
        assert!(app.contest_picker.is_some() && app.contest_catalog.definitions.is_empty());
        assert_eq!(app.settings.work_mode, WorkMode::Standard);
        drop(app.view(app.main_id));
        app.cancel_contest();

        let package = test_contests();
        app.contest_dirs.package = Some(package.clone());
        app.toggle_contest();
        assert_eq!(app.contest_catalog.definitions.len(), 7);
        app.cancel_contest();
        std::fs::create_dir(&user).unwrap();
        std::fs::copy(package.join("test-ssb.ron"), user.join("sp9-sprint.ron")).unwrap();
        app.toggle_contest();
        assert_eq!(app.contest_catalog.definitions.len(), 8);
        assert!(app.contest_catalog.definitions.contains_key("sp9-sprint"));
        drop(app);
        for dir in [package, user] {
            std::fs::remove_dir_all(dir).unwrap();
        }
        std::fs::remove_file(path).unwrap();
    }

    /// Testowe definicje zawodów: region i numer w obu kierunkach oraz numer nadany ze strefą
    /// odebraną (redesign-contest-qso-entry 1.4).
    pub(super) fn test_contests() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxilog-test-contests-{}", Uuid::now_v7()));
        std::fs::create_dir_all(&dir).unwrap();
        let region = r#"Text(name: "region", from_profile: Some("my_state"), check: Some(OneOf(["MA", "CA"])))"#;
        let zone = r#"Text(name: "zone", adif: Some(Cqz), check: Some(Range(1, 40)))"#;
        let grid = r#"Text(name: "locator", adif: Some(Grid), from_profile: Some("my_grid"), check: Some(Grid))"#;
        let section = r#"Text(name: "section", from_profile: Some("my_city"), check: Some(OneOf(["ACC", "NNV"])))"#;
        for (id, modes, sent, rcvd) in [
            ("test-region", "CW", format!("[Rst, {region}, Serial]"), format!("[Rst, {region}, Serial]")),
            ("test-serial-zone", "CW", "[Rst, Serial]".to_owned(), format!("[Rst, {zone}]")),
            ("test-ssb", "SSB", "[Rst, Serial]".to_owned(), "[Rst, Serial]".to_owned()),
            ("test-grid", "CW", format!("[Rst, Serial, {grid}]"), format!("[Rst, Serial, {grid}]")),
            ("test-section", "CW", format!("[Rst, Serial, {section}]"), format!("[Rst, Serial, {section}]")),
            ("test-serial-and-zone", "CW", "[Rst, Serial]".to_owned(), format!("[Rst, Serial, {zone}]")),
        ] {
            let ron = format!(
                r#"(name: "{id}", contest_id: "{id}", modes: ["{modes}"], dupe: PerBandMode,
                    exchange: [(when: Any, sent: {sent}, rcvd: {rcvd})], multipliers: [], scoring: [(points: 1)])"#
            );
            std::fs::write(dir.join(format!("{id}.ron")), ron).unwrap();
        }
        let any = r#"(name: "test-any-mode", contest_id: "test-any-mode", dupe: PerBandMode,
            exchange: [(when: Any, sent: [Rst, Serial], rcvd: [Rst, Serial])], multipliers: [], scoring: [(points: 1)])"#;
        std::fs::write(dir.join("test-any-mode.ron"), any).unwrap();
        dir
    }

    /// Aplikacja w trybie Contest z testową definicją `id` i profilem z regionem MA i lokatorem JO90.
    async fn app_in_test_contest(id: &str) -> (App, PathBuf, PathBuf) {
        app_in_test_contest_with(id, &[]).await
    }

    /// Jak [`app_in_test_contest`], z polami `typed` wpisanymi w New QSO przed wejściem w zawody.
    pub(super) async fn app_in_test_contest_with(id: &str, typed: &[(EntryField, &str)]) -> (App, PathBuf, PathBuf) {
        app_in_test_contest_as(id, typed, "SP9ABC", 269).await
    }

    /// Jak [`app_in_test_contest_with`], ze stacją `call` z kraju DXCC `country`.
    async fn app_in_test_contest_as(id: &str, typed: &[(EntryField, &str)], call: &str, country: i64) -> (App, PathBuf, PathBuf) {
        let path = std::env::temp_dir().join(format!("oxilog-groups-{}.oxilog", Uuid::now_v7()));
        let book = oxilog_core::Logbook::new(oxilog_core::Log::create_sqlite(&path).await.unwrap(), false);
        let station = oxilog_core::StationValues::new().with("station_call", call).unwrap().with("my_state", "MA").unwrap().with("my_grid", "JO90").unwrap()
            .with("my_dxcc", country).unwrap().with("my_city", "ACC").unwrap().with("my_cnty", if id == "pga-digi" { "LN" } else { "EL09" }).unwrap();
        let home = book.create_profile("Dom", station).await.unwrap();
        book.close().await;
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1)).await;
        let _task = app.handle(Message::PickProfile(home.id));
        until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(home.id)).await;
        for (field, value) in typed {
            let _task = app.handle(Message::Entry(*field, (*value).into()));
        }
        let catalog = test_contests();
        app.toggle_contest();
        app.contest_catalog = oxilog_core::contest::Catalog::read(&catalog);
        app.contest_catalog.definitions.extend(
            oxilog_core::contest::Catalog::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests")).definitions,
        );
        app.choose_contest(id.into());
        app.accept_contest();
        until(&mut app, |app| app.active_contest.as_ref().is_some_and(|active| active.state.is_some())).await;
        let _task = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
        (app, path, catalog)
    }

    /// Kolumny wymiany zapisanego QSO odczytane prosto z SQLite.
    async fn exchange_columns(path: &Path, call: &str) -> (Option<i64>, Option<String>, Option<i64>, Option<String>) {
        use sqlx::Row;
        let url = format!("sqlite://{}?mode=ro", path.display());
        let mut db = <sqlx::SqliteConnection as sqlx::Connection>::connect(&url).await.unwrap();
        let id: String = sqlx::query("SELECT id FROM qso WHERE call = ?").bind(call).fetch_one(&mut db).await.unwrap().get(0);
        let row = sqlx::query("SELECT stx, stx_string, srx, srx_string FROM qso WHERE id = ?").bind(id).fetch_one(&mut db).await.unwrap();
        (row.get(0), row.get(1), row.get(2), row.get(3))
    }

    /// Stan (`STATE`) korespondenta zapisanego QSO odczytany prosto z SQLite.
    async fn state_column(path: &Path, call: &str) -> Option<String> {
        use sqlx::Row;
        let url = format!("sqlite://{}?mode=ro", path.display());
        let mut db = <sqlx::SqliteConnection as sqlx::Connection>::connect(&url).await.unwrap();
        sqlx::query("SELECT state FROM qso WHERE call = ?").bind(call).fetch_one(&mut db).await.unwrap().get(0)
    }

    /// Powiat korespondenta zapisanego QSO odczytany prosto z SQLite.
    async fn county(path: &Path, call: &str) -> Option<String> {
        use sqlx::Row;
        let url = format!("sqlite://{}?mode=ro", path.display());
        let mut db = <sqlx::SqliteConnection as sqlx::Connection>::connect(&url).await.unwrap();
        sqlx::query("SELECT cnty FROM qso WHERE call = ?").bind(call).fetch_one(&mut db).await.unwrap().get(0)
    }

    /// trim-station-fields 3.2 i 4.1: „Pierwsze QSO w ARRL DX”, „Kolejne QSO”, „Moc w wymianie”
    /// i „Moc wpisana przed wejściem w zawody” (także niepoprawna nie blokuje zapisu).
    #[tokio::test]
    async fn moc_w_arrl_dx() {
        for typed in ["100", "QRP"] {
            let (mut app, path, catalog) = app_in_test_contest_with("arrl-dx-cw", &[(EntryField::TxPwr, typed)]).await;
            let cty = oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap();
            app.cty = Some(std::sync::Arc::new(cty));
            app.big_cty = app.cty.clone();
            assert_eq!(app.contest_group_text(true), "", "moc bez podpowiedzi");
            let _task = app.handle(Message::ContestGroup { sent: true, value: "100".into() });
            for call in ["W1AW", "K1ABC"] {
                let _task = app.update(Message::Entry(EntryField::Call, call.into()));
                assert_eq!(app.contest_group_text(true), "100");
                let _task = app.handle(Message::ContestGroup { sent: false, value: "CT".into() });
                assert!(app.submit_qso(), "{:?}", app.core.status);
                until(&mut app, |app| app.core.log.as_ref().unwrap().rows.iter().any(|r| r.call == call)).await;
                assert_eq!(exchange_columns(&path, call).await.1.as_deref(), Some("100"));
            }
            let book = oxilog_core::Logbook::new(oxilog_core::Log::open_sqlite(&path).await.unwrap(), false);
            assert!(book.qsos().await.unwrap().iter().all(|q| q.tx_pwr.is_none()));
            book.close().await;
            drop(app);
            let _ = std::fs::remove_file(path);
            let _ = std::fs::remove_dir_all(catalog);
        }
    }

    /// redesign-contest-qso-entry 1.2–1.4, 2.3: grupy z profilu i licznika, Spacja i Tab,
    /// błędny składnik, makro {EXCH}, zapis do kolumn QSO i kolejny numer.
    #[tokio::test]
    async fn grupy_wymiany_region_i_numer() {
        use oxilog_core::entry_messages::OperatingMode;
        let (mut app, path, catalog) = app_in_test_contest("test-region").await;
        // Propozycja z profilu i licznika; odebrana bez podpowiedzi.
        assert_eq!(app.contest_group_text(true), "MA 001");
        assert_eq!(app.contest_tab_ids(), [CALL_ID, SENT_RST_ID, SENT_GROUP_ID, RECEIVED_RST_ID, RECEIVED_GROUP_ID]);
        assert_eq!(crate::contest_entry::cycle(&app.contest_tab_ids(), RECEIVED_GROUP_ID, false), Some(CALL_ID));

        // Spacja ze znaku do grupy odebranej, „MA 001” w jednym polu, Tab bez zapisu i bez CW.
        let (sender, mut commands) = tokio::sync::mpsc::unbounded_channel();
        app.rig_cmd = Some(sender);
        app.settings.rig.enabled = true;
        app.rig_state = Some(crate::rig::RigState { freq_hz: 14_025_000, mode: "CW".into() });
        let _task = app.handle(Message::Entry(EntryField::Call, "DL1ABC".into()));
        let _task = app.handle(Message::Entry(EntryField::Call, "DL1ABC ".into()));
        assert_eq!(app.core.log.as_ref().unwrap().entry.call, "DL1ABC", "spacja nie trafia do znaku");
        for typed in ["M", "MA", "MA ", "MA 0", "MA 001"] {
            let _task = app.handle(Message::ContestGroup { sent: false, value: typed.into() });
        }
        assert_eq!(app.contest_group_text(false), "MA 001");
        let main = app.main_id;
        for shift in [false, true] {
            let modifiers = if shift { keyboard::Modifiers::SHIFT } else { keyboard::Modifiers::empty() };
            let _task = app.update(Message::Event(main, operator_key(Named::Tab, modifiers), false));
        }
        assert!(!app.core.qso_save_pending() && app.core.log.as_ref().unwrap().rows.is_empty());
        assert!(commands.try_recv().is_err(), "bez nadania CW");

        // Błędny drugi składnik: wpis zostaje, komunikat wskazuje grupę i numer, numer niezużyty.
        let _task = app.handle(Message::ContestGroup { sent: false, value: "MA XYZ".into() });
        assert!(!app.submit_qso());
        let (message, error) = app.core.status.clone().unwrap();
        assert!(error && message.contains(&tr!("contest-group-rcvd")) && message.contains(&tr!("contest-serial")), "{message}");
        let logged = crate::applog::with(|l| l.shown(crate::applog::Level::Error).any(|e| e.source == "app" && e.text == message));
        assert!(logged, "wpis ERROR w Dzienniku z treścią z paska stanu");
        assert_eq!(app.contest_group_text(false), "MA XYZ");
        assert_eq!(app.contest_group_text(true), "MA 001");

        // Ręczna poprawka własnej grupy i makro {EXCH} z numerem w kolejności z definicji.
        let _task = app.handle(Message::ContestGroup { sent: true, value: "MA 015".into() });
        let _task = app.handle(Message::ContestGroup { sent: false, value: "CA 007".into() });
        let _task = app.handle(Message::SetRunMode(OperatingMode::SearchAndPounce));
        let _task = app.handle(Message::SetRunMode(OperatingMode::SearchAndPounce));
        assert_eq!(app.contest_mode, OperatingMode::SearchAndPounce, "ponowne kliknięcie zostawia S&P");
        app.settings.messages.search[1].text = "{CALL} {RST} {EXCH}".into();
        let _task = app.handle(Message::SendCwMacro(2));
        assert_eq!(commands.try_recv().unwrap(), crate::rig::RigCommand::SendMorse(crate::rig::MorseText::parse("DL1ABC 599 MA 015").unwrap()));
        assert_eq!(app.contest_multiplier(), Vec::<String>::new(), "definicja bez mnożników");
        app.rig_cmd = None;

        // Zapis: numer do stx/srx, reszta do stx_string/srx_string; następne QSO dostaje MA 016.
        assert!(app.submit_qso());
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1 && app.active_contest.as_ref().unwrap().state.is_some()).await;
        assert_eq!(exchange_columns(&path, "DL1ABC").await, (Some(15), Some("MA".into()), Some(7), Some("CA".into())));
        until(&mut app, |app| app.contest_group_text(true) == "MA 016").await;
        assert_eq!(app.contest_group_text(false), "", "grupa odebrana czyszczona po zapisie");

        // Ręczny region przechodzi na kolejne QSO, a numer dalej z licznika.
        let _task = app.handle(Message::ContestGroup { sent: true, value: "CA 16".into() });
        let _task = app.handle(Message::Entry(EntryField::Call, "DL2ABC".into()));
        let _task = app.handle(Message::ContestGroup { sent: false, value: "MA 1".into() });
        assert!(app.submit_qso());
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 2 && app.contest_group_text(true) == "CA 017").await;
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);
    }

    /// redesign-contest-qso-entry 1.4: sam numer nadany i sama strefa odebrana (NULL w
    /// niewykorzystanych kolumnach), podpowiedź strefy ze znaku i jej zmiana po zmianie znaku.
    #[tokio::test]
    async fn grupy_wymiany_numer_i_strefa() {
        let (mut app, path, catalog) = app_in_test_contest("test-serial-zone").await;
        app.cty = Some(std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()));
        assert_eq!(app.contest_group_text(true), "001");
        let _task = app.handle(Message::Entry(EntryField::Call, "JA1ABC".into()));
        assert_eq!(app.contest_group_text(false), "25", "podpowiedź strefy CQ ze znaku");
        let _task = app.handle(Message::Entry(EntryField::Call, "W1AW".into()));
        assert_eq!(app.contest_group_text(false), "5", "zmiana znaku zmienia podpowiedź");
        let _task = app.handle(Message::Entry(EntryField::Call, "JA1ABC".into()));
        let _task = app.handle(Message::ContestGroup { sent: true, value: "015".into() });
        assert!(app.submit_qso());
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1).await;
        assert_eq!(exchange_columns(&path, "JA1ABC").await, (Some(15), None, None, Some("25".into())));
        until(&mut app, |app| app.contest_group_text(true) == "016").await;
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);
    }

    /// add-contest-grid-exchange 2.1, 2.2: odebrany lokator trafia do QSO i do VUCC, także
    /// zamiast lokatora z trybu Standard; błędny wstrzymuje zapis; poprawka tekstu wymiany go
    /// nie zmienia.
    #[tokio::test]
    async fn lokator_z_wymiany_w_qso() {
        fn row<'a>(app: &'a App, call: &str) -> &'a oxilog_core::QsoRow {
            app.core.log.as_ref().unwrap().rows.iter().find(|r| r.call == call).unwrap()
        }
        let (mut app, path, catalog) = app_in_test_contest_with("test-grid", &[(EntryField::Grid, "JO90")]).await;
        assert_eq!(app.core.log.as_ref().unwrap().entry.grid, "JO90", "lokator z trybu Standard został w formularzu");
        assert_eq!(app.contest_group_text(true), "001 JO90");
        let _task = app.handle(Message::Entry(EntryField::Freq, "144050".into()));
        let _task = app.handle(Message::Entry(EntryField::Call, "DL1ABC".into()));

        // Litera O zamiast zera i lokator dwuznakowy: bez zapisu, komunikat ze składnikiem i ERROR.
        for wrong in ["015 JO9O", "015 JO"] {
            app.core.status = None;
            let _task = app.handle(Message::ContestGroup { sent: false, value: wrong.into() });
            let text = tr!("contest-group-invalid", group = tr!("contest-group-rcvd"), field = "locator");
            let before = log_count(crate::applog::Level::Error, "app", &[&text]);
            assert!(!app.submit_qso());
            assert_eq!(app.core.status, Some((text.clone(), true)));
            assert_eq!(log_count(crate::applog::Level::Error, "app", &[&text]), before + 1);
            assert_eq!(app.contest_group_text(false), wrong, "wpis zostaje");
        }
        assert!(app.core.log.as_ref().unwrap().rows.is_empty());

        // Zapis: numer do srx, lokator do srx_string i do lokatora korespondenta, JO62 w VUCC.
        let _task = app.handle(Message::ContestGroup { sent: false, value: "015 jo62qm".into() });
        assert!(app.submit_qso(), "{:?}", app.core.status);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1).await;
        assert_eq!(exchange_columns(&path, "DL1ABC").await, (Some(1), Some("JO90".into()), Some(15), Some("JO62QM".into())));
        assert_eq!(row(&app, "DL1ABC").grid.as_deref(), Some("JO62QM"));
        until(&mut app, |app| {
            let vucc = app.core.log.as_ref().unwrap().vucc.as_ref().unwrap();
            vucc.squares(1).keys().map(String::as_str).eq(["JO62"])
        })
        .await;

        // Edycja samego tekstu wymiany zostawia lokator.
        let id = row(&app, "DL1ABC").id;
        let _task = app.open_edit(id);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
        let _task = app.handle(Message::Edit(EditField::ReceivedText, "JO63QM".into()));
        let _task = app.handle(Message::EditSave);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.is_none()).await;
        until(&mut app, |app| row(app, "DL1ABC").srx_string.as_deref() == Some("JO63QM")).await;
        assert_eq!(row(&app, "DL1ABC").grid.as_deref(), Some("JO62QM"));
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);

        // Zawody bez lokatora w wymianie: zostaje lokator z formularza.
        let (mut app, path, catalog) = app_in_test_contest_with("test-region", &[(EntryField::Grid, "JO90")]).await;
        let _task = app.handle(Message::Entry(EntryField::Call, "DL1ABC".into()));
        let _task = app.handle(Message::ContestGroup { sent: false, value: "CA 7".into() });
        assert!(app.submit_qso(), "{:?}", app.core.status);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1).await;
        assert_eq!(row(&app, "DL1ABC").grid.as_deref(), Some("JO90"));
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);
    }

    /// Podstawia radio na `freq_hz` i zwraca odbiornik jego poleceń.
    fn fake_rig(app: &mut App, freq_hz: i64, mode: &str) -> tokio::sync::mpsc::UnboundedReceiver<crate::rig::RigCommand> {
        let (sender, commands) = tokio::sync::mpsc::unbounded_channel();
        app.rig_cmd = Some(sender);
        app.settings.rig.enabled = true;
        app.rig_state = Some(crate::rig::RigState { freq_hz, mode: mode.into() });
        commands
    }

    /// Zapis z błędną grupą: brak QSO, komunikat w pasku i ERROR w Dzienniku, wpis zostaje.
    fn rejected_group(app: &mut App, text: &str) {
        let (rows, typed) = (app.core.log.as_ref().unwrap().rows.len(), app.contest_group_text(false));
        let before = log_count(crate::applog::Level::Error, "app", &[text]);
        app.core.status = None;
        assert!(!app.submit_qso());
        assert_eq!(app.core.status, Some((text.to_owned(), true)));
        assert_eq!(log_count(crate::applog::Level::Error, "app", &[text]), before + 1);
        assert_eq!(app.contest_group_text(false), typed);
        assert!(!app.core.qso_save_pending() && app.core.log.as_ref().unwrap().rows.len() == rows);
    }

    /// add-pga-contests 2.1: numer sklejony z sąsiednim składnikiem w zawodach z odstępem
    /// i jeden zapis własnej grupy w polu i w {EXCH}.
    #[tokio::test]
    async fn wpis_grupy_bez_odstepu() {
        use crate::rig::{MorseText, RigCommand};
        let (mut app, path, catalog) = app_in_test_contest("test-section").await;
        assert_eq!(app.contest_group_text(true), "001 ACC");
        for (index, typed) in ["004ACC", "4ACC", "004 ACC", "4 acc"].into_iter().enumerate() {
            let call = format!("DL{}ABC", index + 1);
            let _task = app.handle(Message::Entry(EntryField::Call, call.clone()));
            let _task = app.handle(Message::ContestGroup { sent: false, value: typed.into() });
            assert!(app.submit_qso(), "{typed}: {:?}", app.core.status);
            let next = format!("{:03} ACC", index + 2);
            until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == index + 1 && app.contest_group_text(true) == next).await;
            assert_eq!(exchange_columns(&path, &call).await, (Some(index as i64 + 1), Some("ACC".into()), Some(4), Some("ACC".into())), "{typed}");
        }
        // {EXCH} jak w polu, a poprawka operatora zostaje w polu i idzie w zapisie zawodów.
        let mut commands = fake_rig(&mut app, 14_025_000, "CW");
        app.settings.messages.search[1].text = "{EXCH}".into();
        app.contest_mode = oxilog_core::entry_messages::OperatingMode::SearchAndPounce;
        let _task = app.handle(Message::Entry(EntryField::Call, "DL9ABC".into()));
        for (typed, sent) in [(None, "005 ACC"), (Some("7ACC"), "007 ACC")] {
            if let Some(typed) = typed {
                let _task = app.handle(Message::ContestGroup { sent: true, value: typed.into() });
            }
            let _task = app.handle(Message::SendCwMacro(2));
            assert_eq!(commands.try_recv().unwrap(), RigCommand::SendMorse(MorseText::parse(sent).unwrap()));
            assert_eq!(app.contest_group_text(true), typed.unwrap_or(sent));
        }
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);

        // Numer na końcu grupy.
        let (mut app, path, catalog) = app_in_test_contest("test-region").await;
        let _task = app.handle(Message::Entry(EntryField::Call, "DL1ABC".into()));
        let _task = app.handle(Message::ContestGroup { sent: false, value: "MA015".into() });
        assert!(app.submit_qso(), "{:?}", app.core.status);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1).await;
        assert_eq!(exchange_columns(&path, "DL1ABC").await, (Some(1), Some("MA".into()), Some(15), Some("MA".into())));
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);

        // Same cyfry nie są dzielone na numer i strefę.
        let (mut app, path, catalog) = app_in_test_contest("test-serial-and-zone").await;
        let _task = app.handle(Message::Entry(EntryField::Call, "DL1ABC".into()));
        let _task = app.handle(Message::ContestGroup { sent: false, value: "0015".into() });
        rejected_group(&mut app, &tr!("contest-group-missing", group = tr!("contest-group-rcvd"), field = tr!("contest-zone")));
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);
    }

    /// add-pga-contests 2.1, 2.2, 3.3: PGA-TEST od wpisu przez CW do zgłoszenia, a w PGA-DIGI
    /// odrzucony skrót powiatu zamiast gminy i emisja bez oznaczenia w Cabrillo.
    #[tokio::test]
    async fn zawody_pga() {
        use crate::applog::Level::{Info, Warn};
        use crate::cabrillo_app::Action;
        use crate::rig::{MorseText, RigCommand};
        let cty = std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap());
        fn row<'a>(app: &'a App, call: &str) -> &'a oxilog_core::QsoRow {
            app.core.log.as_ref().unwrap().rows.iter().find(|r| r.call == call).unwrap()
        }
        let commune = |sent: bool| {
            let group = if sent { tr!("contest-group-sent") } else { tr!("contest-group-rcvd") };
            tr!("contest-group-invalid", group = group, field = tr!("contest-commune"))
        };

        let (mut app, path, catalog) = app_in_test_contest("pga-test").await;
        app.cty = Some(cty.clone());
        let _task = app.handle(Message::Entry(EntryField::Freq, "3520".into()));
        assert_eq!(app.contest_group_text(true), "001EL09");
        let _task = app.handle(Message::ContestGroup { sent: true, value: "3EL09".into() });
        let _task = app.handle(Message::Entry(EntryField::Call, "SP4HHI".into()));
        let _task = app.handle(Message::ContestGroup { sent: false, value: "012 ou01".into() });
        assert!(app.submit_qso(), "{:?}", app.core.status);
        until(&mut app, |app| app.contest_group_text(true) == "004EL09" && app.core.log.as_ref().unwrap().rows.len() == 1).await;

        let _task = app.handle(Message::Entry(EntryField::Call, "SP8OOB".into()));
        let mut commands = fake_rig(&mut app, 3_520_000, "CW");
        app.settings.messages.search[1].text = "{CALL} {RST} {EXCH}".into();
        app.contest_mode = oxilog_core::entry_messages::OperatingMode::SearchAndPounce;
        let _task = app.handle(Message::SendCwMacro(2));
        assert_eq!(commands.try_recv().unwrap(), RigCommand::SendMorse(MorseText::parse("SP8OOB 599 004EL09").unwrap()));
        app.rig_cmd = None;

        let _task = app.handle(Message::ContestGroup { sent: false, value: "001KS1".into() });
        rejected_group(&mut app, &commune(false));
        let _task = app.handle(Message::ContestGroup { sent: false, value: "001KS01".into() });
        assert!(app.submit_qso(), "{:?}", app.core.status);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 2 && app.contest_group_text(true) == "005EL09").await;
        assert_eq!(exchange_columns(&path, "SP8OOB").await, (Some(4), Some("EL09".into()), Some(1), Some("KS01".into())));
        assert_eq!(county(&path, "SP8OOB").await.as_deref(), Some("KS01"));

        // Stacja zagraniczna nadaje sam numer.
        let _task = app.handle(Message::Entry(EntryField::Call, "DL8UAA".into()));
        let _task = app.handle(Message::ContestGroup { sent: false, value: "031".into() });
        assert!(app.submit_qso(), "{:?}", app.core.status);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 3).await;
        assert_eq!(exchange_columns(&path, "DL8UAA").await, (Some(5), Some("EL09".into()), Some(31), None));
        assert_eq!(county(&path, "DL8UAA").await, None);

        // Poprawka tekstu wymiany nie zmienia powiatu.
        let id = row(&app, "SP8OOB").id;
        let _task = app.open_edit(id);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
        let _task = app.handle(Message::Edit(EditField::ReceivedText, "KS02".into()));
        let _task = app.handle(Message::EditSave);
        until(&mut app, |app| app.core.log.as_ref().unwrap().edit.is_none()).await;
        until(&mut app, |app| row(app, "SP8OOB").srx_string.as_deref() == Some("KS02")).await;
        assert_eq!(county(&path, "SP8OOB").await.as_deref(), Some("KS01"));
        until(&mut app, |app| app.active_contest.as_ref().is_some_and(|a| a.summary.as_ref().is_some_and(|s| s.score() == Some(3)))).await;

        // Zgłoszenie: zapis i wpis INFO w Dzienniku.
        let send = |app: &mut App, action| drop(app.handle(Message::Cabrillo(action)));
        let _task = app.handle(Message::Cmd(Command::ExportCabrillo));
        until(&mut app, |app| app.core.log.as_ref().unwrap().cabrillo.as_ref().is_some_and(|d| d.rows.is_some())).await;
        send(&mut app, Action::Category("SO-CW".into()));
        send(&mut app, Action::Value("NAME".into(), "Jan".into()));
        send(&mut app, Action::Save);
        let dialog = app.core.log.as_ref().unwrap().cabrillo.as_ref().unwrap();
        assert!(dialog.busy, "{:?}", dialog.error);
        let token = dialog.token;
        send(&mut app, Action::Finished(token, Some(Ok(())), "PGA-TEST".into(), 3));
        assert!(app.core.log.as_ref().unwrap().cabrillo.is_none());
        assert!(log_count(Info, "app", &["PGA-TEST", "3"]) > 0);
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);

        // Profil ze skrótem powiatu zamiast kodu gminy.
        let (mut app, path, catalog) = app_in_test_contest("pga-digi").await;
        app.cty = Some(cty);
        let _task = app.handle(Message::Entry(EntryField::Freq, "3590".into()));
        let _task = app.handle(Message::Entry(EntryField::Call, "SP8OOB".into()));
        let _task = app.handle(Message::ContestGroup { sent: false, value: "003KS01".into() });
        assert_eq!(app.contest_group_text(true), "001LN");
        rejected_group(&mut app, &commune(true));
        let _task = app.handle(Message::ContestGroup { sent: true, value: "001LN02".into() });
        assert!(app.submit_qso(), "{:?}", app.core.status);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1).await;

        app.contest_catalog.definitions.get_mut("pga-digi").unwrap().cabrillo.as_mut().unwrap().modes.clear();
        let _task = app.handle(Message::Cmd(Command::ExportCabrillo));
        until(&mut app, |app| app.core.log.as_ref().unwrap().cabrillo.as_ref().is_some_and(|d| d.rows.is_some())).await;
        send(&mut app, Action::Category("SO-DIGI".into()));
        send(&mut app, Action::Value("NAME".into(), "Jan".into()));
        send(&mut app, Action::Save);
        let dialog = app.core.log.as_ref().unwrap().cabrillo.as_ref().unwrap();
        let error = dialog.error.clone().unwrap();
        assert!(!dialog.busy && error.contains("SP8OOB") && error.contains("MODE"), "{error}");
        assert!(log_count(Warn, "cabrillo", &[&error]) > 0);
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);
    }

    /// Wpisuje i zapisuje w zawodach QSO z odebraną grupą, a potem czeka na jego wiersz i wynik.
    async fn log_contact(app: &mut App, call: &str, received: &str) {
        let rows = app.core.log.as_ref().unwrap().rows.len();
        let _task = app.handle(Message::Entry(EntryField::Call, call.into()));
        let _task = app.handle(Message::ContestGroup { sent: false, value: received.into() });
        assert!(app.submit_qso(), "{call}: {:?}", app.core.status);
        until(app, |app| {
            let summary = app.active_contest.as_ref().and_then(|active| active.summary.as_ref());
            app.core.log.as_ref().unwrap().rows.len() == rows + 1 && summary.is_some_and(|s| s.qsos as usize == rows + 1)
        })
        .await;
    }

    /// add-uba-ref-contests 2.1: departament trafia do STATE, 00 i prefiks terytorium nie, a zły
    /// departament i stacja spoza Francji wstrzymują zapis.
    #[tokio::test]
    async fn zawody_ref() {
        let (mut app, path, catalog) = app_in_test_contest("ref-cw").await;
        app.cty = Some(std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()));
        assert_eq!(app.contest_group_text(true), "001");
        let _task = app.handle(Message::Entry(EntryField::Call, "F6KQV".into()));
        let _task = app.handle(Message::ContestGroup { sent: false, value: "96".into() });
        rejected_group(&mut app, &tr!("contest-group-invalid", group = tr!("contest-group-rcvd"), field = tr!("contest-department")));

        for (call, received, state) in [("F6KQV", "67", Some("67")), ("FM5XX", "fm", None), ("F6REF", "00", None), ("TK5AA", "2a", Some("2A"))] {
            log_contact(&mut app, call, received).await;
            assert_eq!(state_column(&path, call).await.as_deref(), state, "{call}");
        }
        assert_eq!(exchange_columns(&path, "FM5XX").await, (Some(2), None, None, Some("FM".into())));
        let score = |app: &App| app.active_contest.as_ref().unwrap().summary.as_ref().unwrap().score();
        assert_eq!(score(&app), Some((1 + 3 + 1 + 1) * 4));

        let _task = app.handle(Message::Entry(EntryField::Call, "DL1ABC".into()));
        let _task = app.handle(Message::ContestGroup { sent: false, value: "001".into() });
        rejected_group(&mut app, &tr!("contest-ineligible"));
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);

        // Stacja francuska: departament z profilu i kraj jako mnożnik.
        let (mut app, path, catalog) = app_in_test_contest_as("ref-cw", &[], "F5ABC", 227).await;
        app.cty = Some(std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()));
        assert_eq!(app.contest_group_text(true), "MA", "wartość z pola Województwo / stan w profilu");
        let _task = app.handle(Message::ContestGroup { sent: true, value: "75".into() });
        log_contact(&mut app, "SP9ABC", "001").await;
        assert_eq!(app.contest_group_text(true), "75");
        assert_eq!(exchange_columns(&path, "SP9ABC").await, (None, Some("75".into()), Some(1), None));
        assert_eq!(score(&app), Some(1));
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);
    }

    /// add-uba-ref-contests 1.2, 3.1, 3.2: prefiks przed zapisem, zgłoszenie UBA DX z wpisami WARN
    /// i INFO oraz sekcja stacji belgijskiej przenoszona na następne QSO.
    #[tokio::test]
    async fn zawody_uba() {
        use crate::applog::Level::{Info, Warn};
        use crate::cabrillo_app::Action;
        let cty = std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap());
        let (mut app, path, catalog) = app_in_test_contest("uba-dx-cw").await;
        app.cty = Some(cty.clone());
        log_contact(&mut app, "ON4UN", "001ACC").await;
        let _task = app.handle(Message::Entry(EntryField::Freq, "14025".into()));
        for (call, expected) in [("ON4ABC", vec![]), ("OP4K", vec!["OP4"]), ("K1ABC", vec![])] {
            let _task = app.handle(Message::Entry(EntryField::Call, call.into()));
            assert_eq!(app.contest_multiplier(), expected, "{call}");
        }
        log_contact(&mut app, "ON4ABC", "2XXX").await;
        assert_eq!(exchange_columns(&path, "ON4ABC").await, (Some(2), None, Some(2), Some("XXX".into())));
        assert_eq!(app.active_contest.as_ref().unwrap().summary.as_ref().unwrap().score(), Some(20 * 2));

        let send = |app: &mut App, action| drop(app.handle(Message::Cabrillo(action)));
        let _task = app.handle(Message::Cmd(Command::ExportCabrillo));
        until(&mut app, |app| app.core.log.as_ref().unwrap().cabrillo.as_ref().is_some_and(|d| d.rows.is_some())).await;
        send(&mut app, Action::Category("SINGLE-OP".into()));
        for (key, value) in [("CATEGORY-POWER", "LOW"), ("CATEGORY-ASSISTED", "ASSISTED"), ("NAME", "Jan")] {
            send(&mut app, Action::Value(key.into(), value.into()));
        }
        send(&mut app, Action::Save);
        let dialog = app.core.log.as_ref().unwrap().cabrillo.as_ref().unwrap();
        let error = dialog.error.clone().unwrap();
        assert!(!dialog.busy && error.contains("EMAIL"), "{error}");
        assert!(log_count(Warn, "cabrillo", &[&error]) > 0);
        send(&mut app, Action::Value("EMAIL".into(), "test@example.org".into()));
        send(&mut app, Action::Save);
        let dialog = app.core.log.as_ref().unwrap().cabrillo.as_ref().unwrap();
        assert!(dialog.busy, "{:?}", dialog.error);
        let token = dialog.token;
        send(&mut app, Action::Finished(token, Some(Ok(())), "UBA-DX-CW".into(), 2));
        assert!(log_count(Info, "app", &["UBA-DX-CW", "2"]) > 0);
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);

        // Stacja z Belgii: sekcji nie ma w profilu, więc operator wpisuje ją raz.
        let (mut app, path, catalog) = app_in_test_contest_as("uba-dx-cw", &[], "ON4UN", 209).await;
        app.cty = Some(cty);
        let _task = app.handle(Message::Entry(EntryField::Call, "DL1ABC".into()));
        let _task = app.handle(Message::ContestGroup { sent: false, value: "007".into() });
        let missing = tr!("contest-group-missing", group = tr!("contest-group-sent"), field = tr!("contest-uba-section"));
        rejected_group(&mut app, &missing);
        let _task = app.handle(Message::ContestGroup { sent: true, value: "001ACC".into() });
        log_contact(&mut app, "DL1ABC", "007").await;
        assert_eq!(app.contest_group_text(true), "002 ACC");
        log_contact(&mut app, "ON5AZ", "012 NNV").await;
        assert_eq!(exchange_columns(&path, "ON5AZ").await, (Some(2), Some("ACC".into()), Some(12), Some("NNV".into())));
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);
    }

    /// preserve-ssb-sideband 3.1: w zawodach SSB New QSO zachowuje LSB przy wejściu, QSO na
    /// Wpis w New QSO: emisja, pasmo i oba raporty.
    fn signal(app: &App) -> (&str, &str, &str, &str) {
        let e = &app.core.log.as_ref().unwrap().entry;
        (&e.mode, &e.band, &e.rst_sent, &e.rst_rcvd)
    }

    fn rig_reads(app: &mut App, freq_hz: i64, mode: &str) {
        let _task = app.update(Message::Rig(crate::rig::RigEvent::State(crate::rig::RigState { freq_hz, mode: mode.into() })));
    }

    /// improve-contest-entry-mode 2.1, 2.4, 2.5: lista emisji, filtr Band Mapy, radio i RST.
    #[tokio::test]
    async fn emisja_z_listy_w_contest() {
        use crate::rig::RigCommand;
        let (mut app, path, catalog) = app_in_test_contest("spdxcontest").await;
        let mut commands = fake_rig(&mut app, 7_012_500, "CW");
        app.rig_last = app.rig_state.clone();
        let _task = app.update(Message::Entry(EntryField::Freq, "7012,5".into()));
        for (field, value) in [(EntryField::Call, "DL1ABC"), (EntryField::RstRcvd, "579")] {
            let _task = app.update(Message::Entry(field, value.into()));
        }
        let _task = app.update(Message::ContestGroup { sent: false, value: "001".into() });
        assert_eq!(app.contest_modes(), ["CW", "SSB", "USB", "LSB"]);
        assert_eq!((signal(&app), app.settings.band_map_filter()), (("CW", "40M", "599", "579"), ""));

        // Wybór: filtr, radio bez częstotliwości, domyślny raport; reszta wpisu zostaje.
        let _task = app.update(Message::ContestMode("SSB".into()));
        assert_eq!((signal(&app), app.settings.band_map_filter()), (("SSB", "40M", "59", "579"), "PHONE"));
        assert_eq!(commands.try_recv().unwrap(), RigCommand::Mode("LSB".into()));
        assert!(commands.try_recv().is_err());
        assert_eq!((app.core.log.as_ref().unwrap().entry.call.as_str(), app.contest_group_text(false).as_str()), ("DL1ABC", "001"));
        // Radio nie przyjęło emisji: odczyt bez zmiany nie cofa wyboru.
        rig_reads(&mut app, 7_012_500, "CW");
        assert_eq!(signal(&app).0, "SSB");
        // Radio przeszło na LSB: wstęga w polu i na liście, filtr bez zmian.
        rig_reads(&mut app, 7_012_500, "LSB");
        assert_eq!((signal(&app), app.settings.band_map_filter()), (("LSB", "40M", "59", "579"), "PHONE"));
        assert!(app.contest_modes().iter().any(|m| m == signal(&app).0));
        drop(app.view(app.main_id));
        // Ponowny wybór SSB zostawia wstęgę radia, ale ustawia filtr.
        let _task = app.update(Message::BandMapMode(String::new()));
        let _task = app.update(Message::ContestMode("SSB".into()));
        assert!(commands.try_recv().is_err());
        assert_eq!(app.settings.band_map_filter(), "PHONE");
        // Wstęga z listy przestawia radio na nią (expand-contest-mode-list 1.2).
        let _task = app.update(Message::ContestMode("USB".into()));
        assert_eq!(commands.try_recv().unwrap(), RigCommand::Mode("USB".into()));
        assert_eq!((signal(&app).0, app.settings.band_map_filter()), ("USB", "PHONE"));
        assert_eq!(app.core.log.as_ref().unwrap().entry.freq_khz, "7012,5");
        rig_reads(&mut app, 7_012_500, "USB");
        let _task = app.update(Message::ContestMode("LSB".into()));
        assert_eq!(commands.try_recv().unwrap(), RigCommand::Mode("LSB".into()));
        rig_reads(&mut app, 7_012_500, "LSB");

        // Zmiana w radiu: raport tak, filtr nie; pusty raport zostaje pusty.
        let _task = app.update(Message::Entry(EntryField::RstRcvd, String::new()));
        rig_reads(&mut app, 7_012_500, "USB");
        assert_eq!(signal(&app).2, "59", "zmiana wstęgi");
        rig_reads(&mut app, 7_012_500, "CW");
        assert_eq!((signal(&app), app.settings.band_map_filter()), (("CW", "40M", "599", ""), "PHONE"));

        // Spot w innej emisji nie zmienia filtra.
        let _task = app.update(Message::BandMapMode(String::new()));
        app.spots.add(oxilog_core::spot::Spot { mode: Some("SSB"), ..band_spot("OK1XYZ", 7_100_000, 1) }, unix_now());
        let id = app.spots.spots()[0].id;
        let _task = app.open_spot(id);
        let _task = app.after_update();
        assert_eq!((signal(&app), app.settings.band_map_filter()), (("SSB", "40M", "59", "59"), ""));

        // Bez radia wybór zmienia tylko New QSO.
        while commands.try_recv().is_ok() {}
        app.rig_state = None;
        app.core.status = None;
        let _task = app.update(Message::ContestMode("CW".into()));
        assert!(commands.try_recv().is_err() && app.core.status.is_none());
        assert_eq!(signal(&app).0, "CW");
        finish(app, path, catalog);
    }

    /// improve-contest-entry-mode 1.1, 2.1: definicja bez emisji.
    #[tokio::test]
    async fn zawody_bez_podanych_emisji() {
        let (mut app, path, catalog) = app_in_test_contest_with("test-any-mode", &[(EntryField::Mode, "RTTY")]).await;
        assert_eq!(signal(&app).0, "RTTY", "wejście w zawody zachowuje emisję");
        app.settings.modes = ["CW", "SSB", "FT8"].map(str::to_owned).into();
        assert_eq!(app.contest_modes(), ["CW", "SSB", "FT8"]);
        for (count, call, mode) in [(1, "DL1ABC", "CW"), (2, "DL2ABC", "FT8")] {
            let _task = app.update(Message::ContestMode(mode.into()));
            let _task = app.update(Message::Entry(EntryField::Call, call.into()));
            let _task = app.update(Message::ContestGroup { sent: false, value: "7".into() });
            assert!(app.submit_qso(), "{:?}", app.core.status);
            until(&mut app, |app| app.active_contest.as_ref().and_then(|a| a.state.as_ref()).is_some_and(|s| s.summary.qsos == count)).await;
        }
        assert_eq!(app.core.log.as_ref().unwrap().rows.len(), 2);
        // Bez emisji QSO się nie zapisuje.
        let _task = app.update(Message::Entry(EntryField::Mode, String::new()));
        let _task = app.update(Message::Entry(EntryField::Call, "DL3ABC".into()));
        let _task = app.update(Message::ContestGroup { sent: false, value: "8".into() });
        app.core.status = None;
        app.submit_qso();
        until(&mut app, |app| app.core.status.as_ref().is_some_and(|(_, error)| *error)).await;
        assert_eq!(app.core.log.as_ref().unwrap().rows.len(), 2);
        finish(app, path, catalog);
    }

    /// expand-contest-mode-list 1.2: lista zawiera tylko to, co zawody przyjmują.
    #[tokio::test]
    async fn emisje_zawodow_na_liscie() {
        for (id, expected) in [("cq-ww-cw", &["CW"][..]), ("spdxcontest", &["CW", "SSB", "USB", "LSB"]), ("pga-digi", &["RTTY", "PSK", "PSK31", "PSK63", "PSK125"])] {
            let (mut app, path, catalog) = app_in_test_contest(id).await;
            assert_eq!(app.contest_modes(), expected, "{id}");
            for definition in app.contest_catalog.definitions.values().cloned().collect::<Vec<_>>() {
                app.active_contest.as_mut().unwrap().definition = definition.clone();
                let modes = app.contest_modes();
                assert!(!modes.is_empty() && modes.iter().all(|m| definition.allows_mode(m)), "{modes:?}");
                assert_eq!(modes.iter().collect::<std::collections::HashSet<_>>().len(), modes.len(), "bez powtórzeń");
            }
            finish(app, path, catalog);
        }
    }

    /// simplify-bandmap-mode-filter 1.2, 2.1: grupa emisji wybranej w zawodach.
    #[tokio::test]
    async fn filtr_band_mapy_z_emisja_zawodow() {
        let (mut app, path, catalog) = app_in_test_contest("pga-digi").await;
        for (call, khz, mode) in [("SP1PSK", 3_581, Some("PSK31")), ("SP1RTT", 3_582, Some("RTTY")), ("SP1CWW", 3_583, Some("CW")), ("SP1DIG", 3_585, None), ("SP1SSB", 3_700, None)] {
            app.spots.add(oxilog_core::spot::Spot { mode, ..band_spot(call, khz * 1000, 1) }, unix_now());
        }
        let visible = |app: &App| -> Vec<String> {
            let range = crate::bandmap::Range { lo: 3_500_000, hi: 3_800_000 };
            let mut calls: Vec<_> = crate::bandmap::visible_spots(app.spots.spots(), &app.bandmap_hidden, app.settings.band_map_filter(), "80M", range).iter().map(|s| s.dx_call.clone()).collect();
            calls.sort();
            calls
        };
        for mode in ["RTTY", "PSK31"] {
            let _task = app.update(Message::BandMapMode(String::new()));
            let _task = app.update(Message::ContestMode(mode.into()));
            assert_eq!((signal(&app).0, app.settings.band_map_filter()), (mode, "DIGITAL"));
            assert_eq!(visible(&app), ["SP1DIG", "SP1PSK", "SP1RTT"]);
        }
        let _task = app.update(Message::BandMapMode("PHONE".into()));
        assert_eq!(visible(&app), ["SP1SSB"], "spot bez nazwy emisji");
        let _task = app.update(Message::BandMapMode("DIGITAL".into()));
        if !app.ws.is_open(WindowKind::BandMap) {
            let _task = app.run(Command::ToggleWindow(WindowKind::BandMap));
        }
        let _task = app.update(Message::Entry(EntryField::Freq, "3580".into()));
        drop(app.view(app.main_id));

        // Ponowne uruchomienie i wyjście z zawodów zostawiają filtr.
        let settings = app.settings.clone();
        let contests = std::mem::take(&mut app.contest_catalog);
        drop(app);
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        app.contest_catalog = contests;
        until(&mut app, |app| app.active_contest.is_some()).await;
        assert_eq!(app.settings.band_map_filter(), "DIGITAL");
        app.toggle_contest();
        assert_eq!(app.settings.band_map_filter(), "DIGITAL");
        finish(app, path, catalog);
    }

    /// improve-contest-entry-mode 2.3: pasmo tylko z częstotliwości.
    #[tokio::test]
    async fn pasmo_z_czestotliwosci_w_contest() {
        let (mut app, path, catalog) = app_in_test_contest_with("spdxcontest", &[(EntryField::Band, "40M")]).await;
        app.cty = Some(std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()));
        let fill = |app: &mut App, call: &str, khz: &str| {
            let _task = app.update(Message::Entry(EntryField::Freq, khz.into()));
            let _task = app.update(Message::Entry(EntryField::Call, call.into()));
            let _task = app.update(Message::ContestGroup { sent: true, value: "K".into() });
            let _task = app.update(Message::ContestGroup { sent: false, value: "001".into() });
        };
        let required = tr!("error-required", field = crate::i18n::field_label(oxilog_core::field::FREQ));
        // Pasmo wpisane w układzie Standard i skasowana częstotliwość.
        fill(&mut app, "DL1ABC", "");
        assert_eq!(signal(&app).1, "");
        assert!(!app.submit_qso());
        assert_eq!(app.core.status, Some((required.clone(), true)));
        assert!(crate::applog::with(|l| l.shown(crate::applog::Level::Error).any(|e| e.source == "app" && e.text == required)));
        assert_eq!(app.contest_group_text(false), "001", "wpis zostaje");
        // Częstotliwość poza pasmami zawodów.
        fill(&mut app, "DL1ABC", "10115");
        assert!(!app.submit_qso());
        assert_eq!(app.core.status, Some((tr!("contest-ineligible"), true)));

        fill(&mut app, "DL1ABC", "7012,5");
        assert!(app.submit_qso(), "{:?}", app.core.status);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1 && app.active_contest.as_ref().unwrap().state.is_some()).await;
        assert_eq!(app.core.log.as_ref().unwrap().rows[0].band.as_deref(), Some("40M"));
        // Duplikat zależy od samej częstotliwości.
        fill(&mut app, "DL1ABC", "7020");
        assert!(app.core.log.as_ref().unwrap().entry.duplicate);
        fill(&mut app, "DL1ABC", "14020");
        assert!(!app.core.log.as_ref().unwrap().entry.duplicate);

        // Układ Standard: samo pasmo wystarcza, a RST nie idzie za emisją.
        app.toggle_contest();
        until(&mut app, |app| {
            let log = app.core.log.as_ref().unwrap();
            log.profiles.iter().any(|p| p.name == "Dom" && Some(p.id) == log.session.active_profile())
        })
        .await;
        for (field, value) in [(EntryField::Call, "DL9ABC"), (EntryField::Freq, ""), (EntryField::Band, "20M"), (EntryField::RstSent, "599"), (EntryField::Mode, "SSB")] {
            let _task = app.update(Message::Entry(field, value.into()));
        }
        assert_eq!((signal(&app).1, signal(&app).2), ("20M", "599"));
        assert!(app.submit_qso());
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.iter().any(|r| r.call == "DL9ABC" && r.band.as_deref() == Some("20M"))).await;
        finish(app, path, catalog);
    }

    /// Pola układu Contest z czerwoną ramką.
    fn marked(app: &App) -> Vec<ContestField> {
        ContestField::ALL.into_iter().filter(|f| app.contest_field_marked(*f)).collect()
    }

    fn type_entry(app: &mut App, field: EntryField, value: &str) {
        let _task = app.update(Message::Entry(field, value.into()));
    }

    fn type_group(app: &mut App, sent: bool, value: &str) {
        let _task = app.update(Message::ContestGroup { sent, value: value.into() });
    }

    /// Wynik odczytu fokusu po Tab albo kliknięciu.
    fn focus_now(app: &mut App, id: Option<&'static str>) {
        let _task = app.update(Message::ContestFocus(id.map(iced::widget::Id::new)));
    }

    /// highlight-contest-entry-errors 1.2, 2.1: próba zapisu oznacza dokładnie błędne pola,
    /// a formularz bez błędu pola zapisuje QSO.
    #[tokio::test]
    async fn ramki_po_probie_zapisu() {
        use ContestField::*;
        // Stacja z Niemiec w SP DX: nadaje numer, odbiera województwo, tylko z Polską.
        let (mut app, path, catalog) = app_in_test_contest_as("spdxcontest", &[], "DL1XYZ", 230).await;
        app.cty = Some(std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()));
        let fill = |app: &mut App| {
            for (field, value) in [(EntryField::Freq, "14025"), (EntryField::Mode, "CW"), (EntryField::Call, "SP9ABC"), (EntryField::RstSent, "599"), (EntryField::RstRcvd, "599")] {
                type_entry(app, field, value);
            }
            type_group(app, true, "001");
            type_group(app, false, "K");
        };
        type Break = fn(&mut App);
        let cases: [(&[ContestField], Break); 16] = [
            (&[Call], |a| {
                type_entry(a, EntryField::Call, "");
                type_group(a, false, "K");
            }),
            // Skasowanie znaku czyści też grupę odebraną.
            (&[Call, GroupRcvd], |a| type_entry(a, EntryField::Call, "")),
            (&[Call], |a| {
                type_entry(a, EntryField::Call, "DL1ABC");
                type_group(a, false, "5");
            }),
            (&[RstSent], |a| type_entry(a, EntryField::RstSent, "")),
            (&[RstRcvd], |a| type_entry(a, EntryField::RstRcvd, " ")),
            (&[GroupSent], |a| type_group(a, true, "X")),
            (&[GroupSent], |a| type_group(a, true, "")),
            (&[GroupRcvd], |a| type_group(a, false, "")),
            (&[GroupRcvd], |a| type_group(a, false, "Q1")),
            (&[Freq], |a| type_entry(a, EntryField::Freq, "")),
            (&[Freq], |a| type_entry(a, EntryField::Freq, "abc")),
            (&[Freq], |a| type_entry(a, EntryField::Freq, "10115")),
            (&[Freq], |a| type_entry(a, EntryField::Freq, "13000")),
            (&[Mode], |a| type_entry(a, EntryField::Mode, "")),
            (&[Mode], |a| type_entry(a, EntryField::Mode, "FT8")),
            (&[GroupRcvd, Freq, Mode], |a| {
                type_group(a, false, "Q1");
                type_entry(a, EntryField::Freq, "10115");
                type_entry(a, EntryField::Mode, "FT8");
            }),
        ];
        for (index, (expected, spoil)) in cases.into_iter().enumerate() {
            fill(&mut app);
            spoil(&mut app);
            app.core.status = None;
            app.submit_qso();
            assert_eq!(marked(&app), expected, "przypadek {index}");
            until(&mut app, |app| app.core.status.as_ref().is_some_and(|(_, error)| *error)).await;
            assert!(app.core.log.as_ref().unwrap().rows.is_empty(), "przypadek {index}");
            assert_eq!(marked(&app), expected, "przypadek {index} po odpowiedzi rdzenia");
            drop(app.view(app.main_id));
            app.clear_contact();
        }

        // Dane zawodów jeszcze się wczytują: komunikat bez ramek.
        fill(&mut app);
        let state = app.active_contest.as_mut().unwrap().state.take();
        assert!(!app.submit_qso());
        assert_eq!((app.core.status.clone(), marked(&app)), (Some((tr!("contest-loading"), true)), vec![]));
        app.active_contest.as_mut().unwrap().state = state;

        // Poprawianie pola po polu, a potem zapis i pusty formularz bez ramek.
        type_group(&mut app, false, "Q1");
        type_entry(&mut app, EntryField::Mode, "FT8");
        assert!(!app.submit_qso());
        assert_eq!(marked(&app), [GroupRcvd, Mode]);
        type_group(&mut app, false, "Q");
        assert_eq!(marked(&app), [Mode], "zmiana treści usuwa ramkę tylko tego pola");
        let _task = app.update(Message::ContestMode("CW".into()));
        assert_eq!(marked(&app), [GroupRcvd], "wybór emisji to też wyjście z grupy");
        type_group(&mut app, false, "K");
        assert!(app.submit_qso(), "{:?}", app.core.status);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1).await;
        assert_eq!((entry_now(&app).0.as_str(), marked(&app)), ("", vec![]));
        finish(app, path, catalog);
    }

    /// highlight-contest-entry-errors 1.3, 2.2: wyjście z pola i znikanie ramek.
    #[tokio::test]
    async fn ramki_po_wyjsciu_z_pola() {
        use ContestField::*;
        let (mut app, path, catalog) = app_in_test_contest("test-region").await;
        type_entry(&mut app, EntryField::Call, "DL1ABC");
        app.core.status = None;
        for typed in ["M", "MA", "MA X"] {
            type_group(&mut app, false, typed);
            assert_eq!(marked(&app), [], "{typed}: w trakcie pisania");
        }
        // Kliknięcie we własne pole i w innym oknie nie jest wyjściem.
        focus_now(&mut app, Some(RECEIVED_GROUP_ID));
        let _task = app.update(Message::ContestPress(window::Id::unique()));
        assert_eq!(marked(&app), []);
        // Tab do znaku; bez komunikatu.
        focus_now(&mut app, Some(CALL_ID));
        assert_eq!((marked(&app), app.core.status.clone()), (vec![GroupRcvd], None));
        type_group(&mut app, false, "MA 1");
        assert_eq!(marked(&app), []);
        focus_now(&mut app, Some(CALL_ID));
        assert_eq!(marked(&app), [], "poprawna grupa");
        // Puste pole czeka do próby zapisu.
        type_group(&mut app, false, "");
        focus_now(&mut app, None);
        assert_eq!(marked(&app), []);
        // Zmiana innego pola bez odczytu fokusu i spacja w znaku też są wyjściem.
        type_group(&mut app, false, "ZZ 1");
        type_entry(&mut app, EntryField::Call, "DL1AB");
        assert_eq!(marked(&app), [GroupRcvd]);
        type_entry(&mut app, EntryField::Call, "DL1AB ");
        assert_eq!(app.core.log.as_ref().unwrap().entry.editing, None);
        // Esc czyści wszystko; spot także.
        for spot in [false, true] {
            type_group(&mut app, false, "ZZ 1");
            focus_now(&mut app, None);
            assert_eq!(marked(&app), [GroupRcvd]);
            if spot {
                app.spots.add(band_spot("OK1XYZ", 14_030_000, 1), unix_now());
                let id = app.spots.spots()[0].id;
                let _task = app.open_spot(id);
            } else {
                let _task = app.update(Message::Event(app.main_id, operator_key(Named::Escape, keyboard::Modifiers::empty()), true));
            }
            assert!(app.core.log.as_ref().unwrap().entry.checked.is_empty(), "spot: {spot}");
        }
        // Wyjście z zawodów z tym samym formularzem.
        type_entry(&mut app, EntryField::Freq, "abc");
        focus_now(&mut app, None);
        assert_eq!(marked(&app), [Freq]);
        app.toggle_contest();
        assert!(app.core.log.as_ref().unwrap().entry.checked.is_empty());
        assert_eq!(marked(&app), []);
        type_entry(&mut app, EntryField::Freq, "x");
        assert_eq!(app.core.log.as_ref().unwrap().entry.editing, None, "układ Standard nie śledzi pól");
        finish(app, path, catalog);
    }

    /// highlight-contest-entry-errors 2.1, 2.2: częstotliwość poza zawodami i przestrojenie.
    #[tokio::test]
    async fn ramka_czestotliwosci() {
        let (mut app, path, catalog) = app_in_test_contest("spdxcontest").await;
        app.cty = Some(std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()));
        // Grupa wpisana przed znakiem czeka z oceną na kraj korespondenta.
        type_group(&mut app, false, "001");
        focus_now(&mut app, Some(CALL_ID));
        assert_eq!(marked(&app), []);
        type_entry(&mut app, EntryField::Call, "DL1ABC");
        type_group(&mut app, false, "K");
        focus_now(&mut app, Some(CALL_ID));
        assert_eq!(marked(&app), [ContestField::GroupRcvd]);
        app.clear_contact();

        let _commands = fake_rig(&mut app, 10_115_000, "CW");
        app.rig_last = app.rig_state.clone();
        type_entry(&mut app, EntryField::Freq, "10115");
        assert_eq!(marked(&app), []);
        focus_now(&mut app, Some(CALL_ID));
        assert_eq!(marked(&app), [ContestField::Freq]);
        rig_reads(&mut app, 14_025_000, "CW");
        assert_eq!((app.core.log.as_ref().unwrap().entry.freq_khz.as_str(), marked(&app)), ("14025", vec![]));
        finish(app, path, catalog);
    }

    /// highlight-contest-entry-errors 2.3: Enter przy niepełnej wymianie.
    #[tokio::test]
    async fn ramka_niepelnej_wymiany() {
        use crate::rig::{MorseText, RigCommand};
        let (mut app, path, catalog) = app_in_test_contest("test-region").await;
        let mut commands = fake_rig(&mut app, 14_025_000, "CW");
        app.settings.messages.run[4].text = "F5".into();
        app.settings.messages.run[1].text = "F2".into();
        app.settings.messages.search[3].text = "F4".into();
        let sent = |text: &str| Ok(RigCommand::SendMorse(MorseText::parse(text).unwrap()));
        type_entry(&mut app, EntryField::Call, "DL1ABC");
        for (group, expected) in [("", vec![]), ("MA", vec![ContestField::GroupRcvd])] {
            type_group(&mut app, false, group);
            let _task = app.update(Message::ContestEnter);
            assert_eq!((commands.try_recv(), marked(&app)), (sent("F5 F2"), expected));
        }
        let _task = app.update(Message::SetRunMode(OperatingMode::SearchAndPounce));
        type_entry(&mut app, EntryField::Call, "DL1ABC");
        type_group(&mut app, false, "MA 1");
        type_entry(&mut app, EntryField::RstRcvd, "");
        let _task = app.update(Message::ContestEnter);
        assert_eq!((commands.try_recv(), marked(&app)), (sent("F4"), vec![ContestField::RstRcvd]));
        assert!(app.core.log.as_ref().unwrap().rows.is_empty());
        finish(app, path, catalog);
    }

    /// USB z radia zapisuje się i liczy do wyniku, a FT8 jest odrzucane.
    #[tokio::test]
    async fn wstegi_w_zawodach_ssb() {
        use crate::rig::{RigEvent, RigState};
        let (mut app, path, catalog) = app_in_test_contest_with("test-ssb", &[(EntryField::Mode, "LSB")]).await;
        assert_eq!(app.core.log.as_ref().unwrap().entry.mode, "LSB", "wejście w zawody zachowuje wstęgę");
        let _ = app.handle(Message::Rig(RigEvent::State(RigState { freq_hz: 14_200_000, mode: "USB".into() })));
        assert_eq!(app.core.log.as_ref().unwrap().entry.mode, "USB");
        let _task = app.handle(Message::Entry(EntryField::Call, "DL1ABC".into()));
        let _task = app.handle(Message::ContestGroup { sent: false, value: "7".into() });
        assert!(app.submit_qso(), "{:?}", app.core.status);
        until(&mut app, |app| app.core.log.as_ref().unwrap().rows.len() == 1).await;
        assert_eq!(app.core.log.as_ref().unwrap().rows[0].mode, "USB");
        until(&mut app, |app| {
            app.active_contest.as_ref().and_then(|a| a.state.as_ref()).is_some_and(|s| s.summary.qsos == 1)
        })
        .await;
        let _task = app.handle(Message::Entry(EntryField::Call, "DL2ABC".into()));
        let _task = app.handle(Message::Entry(EntryField::Mode, "FT8".into()));
        let _task = app.handle(Message::ContestGroup { sent: false, value: "8".into() });
        assert!(!app.submit_qso(), "FT8 poza zawodami SSB");
        assert_eq!(app.core.status.as_ref().map(|(m, e)| (m.clone(), *e)), Some((tr!("contest-ineligible"), true)));
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);
    }

    /// redesign-contest-qso-entry 2.1, 2.2: trasa w nagłówku (JO90 → JO62, przybliżony środek
    /// kraju, brak pozycji), Run/S&P z przycisków i Ctrl+R oraz widok w ramce i w osobnym oknie.
    #[tokio::test]
    async fn naglowek_trasy_i_run_sp() {
        use oxilog_core::entry_messages::OperatingMode;
        let (mut app, path, catalog) = app_in_test_contest("test-region").await;
        app.cty = Some(std::sync::Arc::new(oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()));
        assert_eq!(app.contest_route(), None, "bez korespondenta bez trasy");
        let _task = app.handle(Message::Entry(EntryField::Grid, "JO62".into()));
        let route = app.contest_route().unwrap();
        let sp: u16 = route.split_whitespace().nth(1).unwrap().trim_end_matches('°').parse().unwrap();
        assert!((295..=305).contains(&sp) && route.contains(&format!("LP {}°", (sp + 180) % 360)) && route.ends_with(" km"), "{route}");
        assert!(!route.starts_with('≈'));
        // Bez lokatora: przybliżony środek kraju DXCC ze znaku.
        let _task = app.handle(Message::Entry(EntryField::Grid, String::new()));
        let _task = app.handle(Message::Entry(EntryField::Call, "JA1ABC".into()));
        assert!(app.contest_route().is_some_and(|r| r.starts_with("≈ SP ")), "{:?}", app.contest_route());
        // Utrata pozycji korespondenta czyści trasę.
        let _task = app.handle(Message::Entry(EntryField::Call, String::new()));
        assert_eq!(app.contest_route(), None);

        // Run/S&P: przyciski i etykiety; dawny skrót Ctrl+R niczego nie zmienia.
        assert_eq!((tr!("contest-run"), tr!("contest-sp")), ("Run".to_owned(), "S&P".to_owned()));
        let _task = app.handle(Message::SetRunMode(OperatingMode::Run));
        let _task = app.handle(Message::SetRunMode(OperatingMode::Run));
        assert_eq!(app.contest_mode, OperatingMode::Run);
        app.entry_active = true;
        let ctrl_r = Event::Keyboard(keyboard::Event::KeyPressed {
            modified_key: keyboard::Key::Character("r".into()),
            key: keyboard::Key::Character("r".into()),
            physical_key: keyboard::key::Physical::Unidentified(keyboard::key::NativeCode::Unidentified),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::CTRL,
            text: None,
            repeat: false,
        });
        let _task = app.update(Message::Event(app.main_id, ctrl_r, false));
        assert_eq!(app.contest_mode, OperatingMode::Run);
        // Widok formularza w ramce i w osobnym oknie.
        for mode in [WindowMode::Single, WindowMode::Multi] {
            app.set_mode(mode);
            let _task = app.after_update();
            let id = app.os_windows.get(&WindowKind::NewQso).copied().unwrap_or(app.main_id);
            drop(app.view(id));
        }
        drop(app);
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(catalog);
    }

    #[tokio::test]
    async fn wymiana_sp_dx_i_iaru_w_formularzu() {
        let catalog_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests");
        let countries = std::sync::Arc::new(
            oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap(),
        );
        for (station, prefix, received_field, exchange, sent_serial) in [
            ("SP9ABC", "DL1", "serial", "40", false),
            ("DL1ABC", "SP9", "province", "K", true),
        ] {
            let path = std::env::temp_dir().join(format!("oxilog-sp-dx-{}.sqlite", Uuid::now_v7()));
            let book = oxilog_core::Logbook::new(oxilog_core::Log::create_sqlite(&path).await.unwrap(), false);
            let person = oxilog_core::StationValues::new()
                .with("station_call", station).unwrap()
                .with("my_state", "K").unwrap()
                .with("my_itu_zone", 28).unwrap();
            let home = book.create_profile("Dom", person).await.unwrap();
            book.close().await;
            let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
            app.cty = Some(countries.clone());
            app.big_cty = app.cty.clone();
            until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.profiles.len() == 1)).await;
            let _task = app.handle(Message::PickProfile(home.id));
            until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(home.id)).await;
            app.toggle_contest();
            app.contest_catalog = oxilog_core::contest::Catalog::read(&catalog_path);
            app.choose_contest("spdxcontest".into());
            app.accept_contest();
            until(&mut app, |app| app.active_contest.as_ref().is_some_and(|active| active.state.is_some())).await;
            let _task = app.handle(Message::Entry(EntryField::Freq, "14025".into()));

            for number in 1..=20 {
                let call = format!("{prefix}A{:02}", number);
                let _task = app.update(Message::Entry(EntryField::Call, call.clone()));
                if number == 1 {
                    assert!(!app.submit_qso());
                    let label = crate::ui::contest_field_label(received_field);
                    assert!(app.core.status.as_ref().is_some_and(|(message, error)| *error && message.contains(&label) && message.contains(&tr!("contest-group-rcvd"))));
                }
                let _task = app.handle(Message::ContestGroup { sent: false, value: exchange.into() });
                let _task = app.contest_enter();
                let _task = app.contest_enter();
                until(&mut app, |app| {
                    app.active_contest.as_ref().is_some_and(|active| active.state.is_some())
                        && app.core.log.as_ref().unwrap().rows.iter().any(|row| row.call == call)
                }).await;
                let log = app.core.log.as_ref().unwrap();
                let row = log.rows.iter().find(|row| row.call == call).unwrap();
                assert_eq!(row.stx, sent_serial.then_some(number));
                assert_eq!(row.srx, (!sent_serial).then_some(40));
                assert_eq!(row.state.as_deref(), sent_serial.then_some("K"));
                assert_eq!(log.rows.len() as i64, number);
            }

            if sent_serial {
                let id = app.core.log.as_ref().unwrap().selected.unwrap();
                let _task = app.open_edit(id);
                until(&mut app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|edit| edit.qso.is_some())).await;
                let _task = app.handle(Message::EditDelete);
                let _task = app.handle(Message::EditDeleteConfirm(true));
                until(&mut app, |app| app.exchange_values(true).get("serial").is_some_and(|serial| serial == "020")).await;
                assert_eq!(app.core.log.as_ref().unwrap().rows.len(), 19);
            } else {
                app.toggle_contest();
                until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(home.id)).await;
                app.toggle_contest();
                app.contest_catalog = oxilog_core::contest::Catalog::read(&catalog_path);
                app.choose_contest("iaru-hf".into());
                app.accept_contest();
                until(&mut app, |app| app.active_contest.as_ref().is_some_and(|active| active.state.is_some())).await;
                let _task = app.update(Message::Entry(EntryField::Call, "DL1HQ".into()));
                assert_eq!(app.exchange_values(false).get("itu_or_hq").map(String::as_str), Some("28"));
                let _task = app.handle(Message::ContestGroup { sent: false, value: "DARC".into() });
                assert_eq!(app.contest_multiplier(), ["HQ:DARC"]);
                let _task = app.contest_enter();
                until(&mut app, |app| app.core.log.as_ref().unwrap().rows.iter().any(|row| {
                    row.call == "DL1HQ" && row.srx_string.as_deref() == Some("DARC")
                })).await;
            }
            drop(app);
            std::fs::remove_file(path).unwrap();
        }
    }

    /// add-lotw-sync 3.1, 3.2: sekcja LoTW na atrapie TQSL. Scenariusze „Brak TQSL w systemie”,
    /// „Lista lokalizacji”, „TQSL w nietypowym katalogu”, „Katalog bez TQSL” i „TQSL bez
    /// lokalizacji”. Sprawdzenie TQSL idzie tą samą drogą co w programie (`tqsl_job`), tylko
    /// bez wątku w tle.
    #[tokio::test]
    async fn sekcja_lotw_z_atrapa_tqsl() {
        use crate::lotw::LotwStatus;
        use crate::lotw::tests::{fake_env, sample_data};
        use crate::services::ServiceId;
        use crate::state::{LoginEdit, LotwEdit};
        crate::i18n::set_lang(Lang::Pl);
        let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), None);
        let probe = |app: &mut App| {
            let p = (app.tqsl_job())();
            let _task = app.handle(Message::TqslProbed(Arc::new(p)));
        };
        let status = |app: &App| app.tqsl.as_ref().unwrap().status();

        // Brak TQSL w systemie: komunikat i niedostępna wysyłka (dostępność: `polecenia_serwisow_w_menu`).
        app.tqsl_env = fake_env(Some("/gdzie-indziej".into()), sample_data());
        let _task = app.handle(Message::ServiceLogin(ServiceId::Lotw, LoginEdit::Enabled(true)));
        probe(&mut app);
        assert_eq!(status(&app), LotwStatus::NoTqsl);
        assert!(status(&app).describe().unwrap().contains("TQSL"));
        assert!(app.account(ServiceId::Lotw).upload.is_none());
        assert!(app.account(ServiceId::Lotw).confirmations.is_some(), "pobieranie bez TQSL");
        let tqsl_lines = || -> Vec<String> {
            crate::applog::with(|l| l.shown(crate::applog::Level::Debug).map(|e| e.line()).filter(|t| t.contains("LoTW: ") && t.contains("TQSL")).collect())
        };
        let missing = tqsl_lines().into_iter().filter(|t| t.contains("ERROR") && t.contains("TQSL is not installed")).count();
        assert!(missing >= 1, "{:?}", tqsl_lines());
        probe(&mut app);
        let again = tqsl_lines().into_iter().filter(|t| t.contains("ERROR") && t.contains("TQSL is not installed")).count();
        assert_eq!(again, missing, "ten sam stan TQSL nie jest logowany ponownie");

        // Lista lokalizacji: wszystkie lokalizacje TQSL ze stanem certyfikatu, bez wyboru; konto
        // wysyła QSO wszystkich znaków stacji.
        app.tqsl_env = fake_env(None, sample_data());
        probe(&mut app);
        assert_eq!(status(&app), LotwStatus::Ready);
        let p = app.tqsl.as_ref().unwrap();
        let list: Vec<_> = p.locations.iter().map(|l| (l.location.name.as_str(), l.location.call.as_str(), l.has_certificate())).collect();
        assert_eq!(list, [("Dom", "SP9ABC", true), ("Działka", "SP9ABC/P", true), ("Bez certyfikatu", "SP9ZZZ", false), ("Wyspa", "SP9ABC", true)]);
        assert_eq!(app.account(ServiceId::Lotw).station_call, None);
        assert!(app.account(ServiceId::Lotw).upload.is_some());

        // TQSL w nietypowym katalogu: zmiana pola sprawdza TQSL od nowa, bez restartu.
        let custom = PathBuf::from("D:/Radio/TrustedQSL");
        app.tqsl_env = fake_env(Some(custom.clone()), sample_data());
        let _task = app.handle(Message::LotwEdit(LotwEdit::TqslDir(Some(custom.clone()))));
        assert!(app.tqsl.is_none(), "do nowego wyniku sekcja pokazuje sprawdzanie");
        let old = crate::lotw::probe(&app.tqsl_env, None);
        let _task = app.handle(Message::TqslProbed(Arc::new(old)));
        assert!(app.tqsl.is_none(), "wynik dla poprzedniego katalogu jest pomijany");
        probe(&mut app);
        let found = app.tqsl.as_ref().unwrap();
        assert_eq!(found.tqsl.as_ref().unwrap().version(), "2.8.8");
        assert!(found.tqsl.as_ref().unwrap().path().starts_with(&custom));
        assert_eq!(found.locations.len(), 4);
        assert_eq!(status(&app), LotwStatus::Ready);

        // Katalog bez TQSL.
        let base = std::env::temp_dir().join(format!("oxilog-lotw-test-{}", std::process::id()));
        let (empty, data) = (base.join("pusty"), base.join("dane"));
        std::fs::create_dir_all(&empty).unwrap();
        let _task = app.handle(Message::LotwEdit(LotwEdit::TqslDir(Some(empty.clone()))));
        probe(&mut app);
        assert_eq!(status(&app), LotwStatus::NotInDir);
        assert_eq!(status(&app).describe().unwrap(), tr!("lotw-tqsl-not-in-dir"));
        assert!(app.account(ServiceId::Lotw).upload.is_none());

        // TQSL bez lokalizacji: certyfikat jest, `station_data` nie ma.
        std::fs::create_dir_all(data.join("certs")).unwrap();
        std::fs::copy(sample_data().join("certs/user"), data.join("certs/user")).unwrap();
        app.tqsl_env = fake_env(None, data);
        let _task = app.handle(Message::LotwEdit(LotwEdit::TqslDir(None)));
        probe(&mut app);
        assert_eq!(status(&app), LotwStatus::NoLocations);
        assert_eq!(status(&app).describe().unwrap(), tr!("lotw-no-locations"));
        assert!(app.tqsl.as_ref().unwrap().data_error.is_none());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// add-lotw-sync 5.1 w programie: scenariusze „Nowe potwierdzenia” i „Błędny login do LoTW”.
    /// Pobieranie działa bez TQSL.
    #[tokio::test]
    async fn pobieranie_z_lotw() {
        use crate::lotw::upload_tests::{install, sample};
        use crate::services::{ServiceError, ServiceId, ServiceState};
        use oxilog_core::model::QsoRecord;
        let (path, _, profile) = log_with_profile("Dom").await;
        let book = open_book(&path).await;
        let id = Uuid::now_v7();
        let qso = oxilog_core::NewQso { call: "J61SY".into(), band: Some("160M".into()), mode: "FT8".into(), ..Default::default() };
        let record = QsoRecord { id, profile_id: Some(profile), qso_time: "2026-11-10T22:15:00Z".into(), operator: None, qso, qsl: Default::default(), upload: Default::default(), card_sent: Default::default(), adif_extra: None };
        book.import_qsos(vec![record], None).await.unwrap();
        book.close().await;

        let mut settings = Settings::default().upgraded(Lang::Pl);
        settings.services.lotw.login =
            crate::settings::ServiceLogin { enabled: true, login: "sp9abc".into(), password: crate::secret::Secret::new("lotw-tajne") };
        let fake = install(vec![Ok(sample("bad-login.html")), Ok(sample("report-confirmations.adi"))]);
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 1)).await;
        assert!(app.account(ServiceId::Lotw).upload.is_none(), "bez TQSL");
        let source = app.account(ServiceId::Lotw).confirmations.unwrap();
        let state = |app: &App| app.services.state(ServiceId::Lotw, &fake_config());

        // Błędny login: dane logowania odrzucone, log bez zmian.
        let _ = app.run(Command::ServiceDownload(ServiceId::Lotw));
        until(&mut app, |app| state(app) != ServiceState::Ready).await;
        let data = source.download(None).await;
        assert_eq!(data, Err(ServiceError::AuthRejected));
        let _ = app.handle(Message::ServiceDownloaded(ServiceId::Lotw, data));
        assert!(matches!(state(&app), ServiceState::AuthRejected { .. }), "{:?}", state(&app));
        assert!(app.core.status.as_ref().is_some_and(|(t, err)| *err && t.contains("LoTW")), "{:?}", app.core.status);
        let book = open_book(&path).await;
        assert!(!book.qso(id).await.unwrap().qsl.lotw.received());
        assert_eq!(book.last_download("lotw").await.unwrap(), None);
        book.close().await;

        // Nowe potwierdzenia: po poprawieniu hasła raport potwierdza QSO z datą z raportu.
        let _ = app.handle(Message::ServiceLogin(ServiceId::Lotw, crate::state::LoginEdit::Password(crate::secret::Secret::new("dobre"))));
        assert_eq!(state(&app), ServiceState::Ready, "zmiana hasła odblokowuje serwis");
        let source = app.account(ServiceId::Lotw).confirmations.unwrap();
        let _ = app.run(Command::ServiceDownload(ServiceId::Lotw));
        until(&mut app, |app| state(app) != ServiceState::Ready).await;
        let data = source.download(None).await;
        let _ = app.handle(Message::ServiceDownloaded(ServiceId::Lotw, data));
        until(&mut app, |app| state(app) == ServiceState::Ready && app.core.pending_count() == 0).await;
        let gets = fake.gets.lock().unwrap().clone();
        assert!(gets.iter().all(|u| u.contains("qso_qslsince=1900-01-01")), "{gets:?}");
        assert!(gets[1].contains("password=dobre"), "nowe hasło");
        let lines: Vec<String> = crate::applog::with(|l| l.shown(crate::applog::Level::Debug).map(|e| e.line()).collect());
        assert!(lines.iter().any(|t| t.contains("LoTW: downloading confirmations")), "{lines:?}");
        assert!(lines.iter().all(|t| !t.contains("lotw-tajne") && !t.contains("password=dobre")), "hasło w Dzienniku");
        drop(app);
        let book = open_book(&path).await;
        let q = book.qso(id).await.unwrap();
        assert!(q.qsl.lotw.received());
        assert_eq!(q.qsl.lotw.date.as_deref(), Some("20261220"), "data z raportu");
        assert_eq!(book.last_download("lotw").await.unwrap(), Some(oxilog_core::time::today_adif()));
        book.close().await;
    }

    /// add-lotw-sync 4.2, 4.4 w programie: polecenie wysyłki do LoTW jest dostępne dopiero przy
    /// lokalizacji z ważnym certyfikatem, bierze QSO wszystkich znaków stacji, a przyjęty plik
    /// daje stan LoTW „wysłane” z dzisiejszą datą. QSO bez pasującej lokalizacji zostaje
    /// „do wysłania”, a raport podaje jego kombinację danych stacji.
    #[tokio::test]
    async fn wysylka_do_lotw() {
        use crate::lotw::tests::{fake_env, sample_data};
        use crate::services::{ServiceId, ServiceState};
        let (path, ids) = log_for_services(&[("DL1LTA", 0, None, None), ("DL2LTB", 1, None, Some("SP9XYZ"))], None).await;
        let mut settings = Settings::default().upgraded(Lang::Pl);
        settings.services.lotw.login =
            crate::settings::ServiceLogin { enabled: true, login: "sp9abc".into(), password: crate::secret::Secret::new("lotw-tajne") };
        let fake = crate::lotw::upload_tests::install(vec![Ok(crate::lotw::upload_tests::sample("upload-accepted.html"))]);
        let (mut app, _task) = App::boot_with(settings, Some(path.clone()));
        until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 2)).await;
        let upload_menu = |app: &App| app.service_menu().into_iter().find(|c| c.command == Command::ServiceUpload(ServiceId::Lotw)).unwrap().enabled;
        assert!(!upload_menu(&app), "bez sprawdzonego TQSL nie ma wysyłki");

        // Lokalizacja z samym znakiem: pasuje do QSO profilu „Dom” (tylko znak stacji SP9ABC).
        let data = sample_data();
        std::fs::write(data.join("station_data"), "<StationDataFile><StationData name=\"Profil\"><CALL>SP9ABC</CALL></StationData></StationDataFile>").unwrap();
        app.tqsl_env = fake_env(None, data);
        let probe = (app.tqsl_job())();
        let _ = app.handle(Message::TqslProbed(Arc::new(probe)));
        assert!(upload_menu(&app));

        let _ = app.run(Command::ServiceUpload(ServiceId::Lotw));
        until(&mut app, |app| app.services.uploading.contains_key(&ServiceId::Lotw)).await;
        let qsos = app.services.uploading[&ServiceId::Lotw].qsos.clone();
        assert_eq!(qsos.iter().map(|q| q.id).collect::<Vec<_>>(), ids, "QSO wszystkich znaków stacji");
        let (_, uploader) = app.account(ServiceId::Lotw).upload.unwrap();
        let outcome = uploader.upload(qsos).await;
        assert_eq!(fake.sent.lock().unwrap().len(), 1);
        let _ = app.handle(Message::ServiceUploaded(ServiceId::Lotw, outcome));
        let report = app.core.log.as_ref().unwrap().report.clone().unwrap().lines;
        assert!(report.iter().any(|l| l.contains("CALL SP9XYZ") && l.ends_with("1 QSO")), "{report:?}");
        let ready = |app: &App| app.services.state(ServiceId::Lotw, &fake_config()) == ServiceState::Ready;
        until(&mut app, |app| ready(app) && app.core.pending_count() == 0).await;
        let book = open_book(&path).await;
        let today = oxilog_core::time::today_adif();
        let q = book.qso(ids[0]).await.unwrap();
        assert_eq!((q.upload.lotw.code, q.upload.lotw.date.as_deref()), (Some('Y'), Some(today.as_str())));
        assert_eq!(book.qso(ids[1]).await.unwrap().upload.lotw.code, None, "brak lokalizacji dla SP9XYZ");
    }
}
