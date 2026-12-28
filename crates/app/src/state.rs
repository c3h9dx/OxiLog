//! Stan aplikacji i obsługa wyników z rdzenia: przeniesione z `crates/app/src/app.rs`
//! bez części zależnych od egui.

use std::collections::{BTreeMap, HashMap};

use oxilog_core::station_fields::STATION_FIELDS;
use oxilog_core::{
    Backend, Confirm, DeleteMode, Error, LogInfo, Qso, QsoProfile, QsoRow, Reply, Request, RequestId, Session,
};
use oxilog_core::store::{PendingQso, PendingState, StoreEvent};
use uuid::Uuid;

use crate::fields::format_value;
use crate::listview::{Filter, QsoTable, Sort};
use crate::settings::WindowKind;

/// Karta okna Ustawień (app-settings).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SettingsTab {
    #[default]
    General,
    Profiles,
    Radio,
    Cluster,
    /// Emisje na listach wyboru i granice pasm (add-bandmap-mode-filter D5, add-band-segments D10).
    Bands,
    Messages,
    /// Konta serwisów internetowych (add-callbook-lookup D5).
    Services,
}

/// Zmiana pól LoTW na karcie Serwisy (poza loginem i hasłem, które idą przez [`LoginEdit`]).
#[derive(Debug, Clone)]
pub enum LotwEdit {
    KeyPassword(crate::secret::Secret),
    /// Okno wyboru katalogu TQSL.
    PickTqslDir,
    /// Wybrany katalog TQSL; `None`: typowe miejsca.
    TqslDir(Option<std::path::PathBuf>),
}

/// Zmiana konta Club Log na karcie Serwisy; token od razu jako `Secret`.
#[derive(Debug, Clone)]
pub enum ClubLogEdit {
    Enabled(bool),
    Token(crate::secret::Secret),
}

/// Zmiana danych logowania serwisu na karcie Serwisy. Hasło jest od razu typem `Secret`,
/// więc nie pojawi się w `Debug` komunikatu.
#[derive(Debug, Clone)]
pub enum LoginEdit {
    Enabled(bool),
    Login(String),
    Password(crate::secret::Secret),
}

/// Polecenia programu, wspólne dla menu systemowego macOS i skrótów (D8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    NewLog,
    OpenLog,
    /// Log → Otwórz log z PostgreSQL… (add-postgres-backend D10).
    OpenPostgres,
    LogInfo,
    /// Uzupełnienie kraju DXCC w QSO bez kraju (add-dxcc 2.2).
    RecalcDxcc,
    /// Import potwierdzeń LoTW albo eQSL z pliku ADIF: od razu wybór pliku (add-dxcc 2.4).
    ImportConfirmations(oxilog_core::qsl::QslSource),
    /// Import próśb o karty z pliku Club Log OQRS (add-clublog-oqrs-bureau D5).
    ImportCardRequests,
    /// Import pliku ADIF do otwartego logu (add-adif-exchange D5).
    ImportAdif,
    /// Eksport logu albo QSO widocznych w oknie Log do pliku ADIF.
    ExportAdif,
    ExportCabrillo,
    /// Log → Wyślij spot… i przycisk Spot w New QSO (add-cluster-spotting D6).
    SendSpot,
    /// Dyplomy → Eksportuj SOTA CSV… (add-sota-csv-export).
    ExportSota,
    /// Synchronizacja → Udostępnij log: włącza i wyłącza (add-log-sync-network).
    ShareLog,
    /// Synchronizacja → Logi w sieci….
    NetworkLogs,
    CloseLog,
    ChangeOperator,
    Settings,
    ToggleWindow(WindowKind),
    /// Otwarcie okna (albo fokus, gdy jest otwarte) bez zamykania: przycisk Dyplomy (add-awards).
    ShowWindow(WindowKind),
    ToggleMode,
    ToggleWorkMode,
    /// Contest → Nowe zawody… (add-new-contest-command).
    NewContest,
    /// Alt+Q: powrót do Run na zapamiętaną częstotliwość (add-contest-bandmap-jump D6).
    ReturnToRun,
    /// Alt+U: Run ↔ S&P bez zmiany częstotliwości.
    ToggleRun,
    /// Pomoc → Sprawdź aktualizacje… (add-self-update).
    CheckUpdates,
    /// Wygląd interfejsu z menu Okno (add-theme-switch).
    SetTheme(crate::settings::ThemePref),
    /// Wysyłka oczekujących QSO: menu QSL, a dla Club Log menu Synchronizacja.
    ServiceUpload(crate::services::ServiceId),
    /// Menu QSL: pobranie potwierdzeń z serwisu.
    ServiceDownload(crate::services::ServiceId),
    /// Pobranie kart zamówionych przez OQRS w Club Log (add-clublog-oqrs).
    ClubLogOrders,
    /// OxiLog → Zakończ na macOS. Systemowa pozycja menu kończy proces z pominięciem programu,
    /// więc bez wpisów w Dzienniku (add-band-segments D11).
    #[cfg(target_os = "macos")]
    Quit,
}

impl Command {
    /// Pozycje menu Log, w kolejności.
    pub const LOG_MENU: [(Command, &'static str); 9] = [
        (Command::NewLog, "menu-new-log"),
        (Command::OpenLog, "menu-open-log"),
        (Command::OpenPostgres, "menu-open-postgres"),
        (Command::LogInfo, "menu-log-info"),
        (Command::RecalcDxcc, "menu-recalc-dxcc"),
        (Command::ImportAdif, "menu-import-adif"),
        (Command::ExportAdif, "menu-export-adif"),
        (Command::SendSpot, "menu-send-spot"),
        (Command::CloseLog, "menu-close-log"),
    ];

    /// Pierwsza pozycja menu QSL (add-qsl-label-printing D7).
    pub const PRINT_CARDS: (Command, &'static str) = (Command::ShowWindow(WindowKind::QslPrint), "menu-print-cards");

    /// Druga pozycja menu QSL, w grupie własnych kart.
    pub const CARD_REQUESTS: (Command, &'static str) = (Command::ImportCardRequests, "menu-import-card-requests");

    /// Grupy serwisów w menu QSL, w kolejności, z importem z pliku na końcu grupy
    /// (move-lotw-eqsl-to-qsl-menu).
    pub const QSL_GROUPS: [(crate::services::ServiceId, Command, &'static str); 2] = [
        (crate::services::ServiceId::Lotw, Command::ImportConfirmations(oxilog_core::qsl::QslSource::Lotw), "menu-import-lotw"),
        (crate::services::ServiceId::Eqsl, Command::ImportConfirmations(oxilog_core::qsl::QslSource::Eqsl), "menu-import-eqsl"),
    ];

    /// Polecenie wymaga otwartego logu.
    pub fn needs_log(self) -> bool {
        match self {
            Command::LogInfo
            | Command::RecalcDxcc
            | Command::ImportConfirmations(_)
            | Command::ImportCardRequests
            | Command::ImportAdif
            | Command::ExportCabrillo
            | Command::SendSpot
            | Command::ExportSota
            | Command::ShareLog
            | Command::NetworkLogs
            | Command::ExportAdif
            | Command::CloseLog
            | Command::ChangeOperator
            | Command::ServiceUpload(_)
            | Command::ServiceDownload(_)
            | Command::ClubLogOrders
            | Command::ReturnToRun
            | Command::ToggleRun
            | Command::NewContest
            | Command::ToggleWorkMode => true,
            Command::ToggleWindow(k) | Command::ShowWindow(k) => k.needs_log(),
            _ => false,
        }
    }

    /// Polecenie zmienia log na serwerze albo potrzebuje jego pełnych danych, więc w trybie
    /// offline jest nieaktywne (add-postgres-sync D8).
    pub fn needs_online(self) -> bool {
        matches!(
            self,
            Command::RecalcDxcc
                | Command::ImportConfirmations(_)
                | Command::ImportCardRequests
                | Command::ImportAdif
                | Command::ShareLog
                | Command::NetworkLogs
                | Command::NewContest
                | Command::ServiceUpload(_)
                | Command::ServiceDownload(_)
                | Command::ClubLogOrders
        )
    }

    /// Czy polecenie jest dostępne. Trwające udostępnianie można wyłączyć także offline.
    pub fn available(self, has_log: bool, online: bool, sharing: bool) -> bool {
        (has_log || !self.needs_log()) && (online || !self.needs_online() || (self == Command::ShareLog && sharing))
    }
}

/// Co zrobić z wynikiem danego polecenia.
#[derive(Debug, Clone)]
pub enum Kind {
    CabrilloRows(Uuid),
    Open,
    Close,
    /// Otwarcie albo utworzenie logu PostgreSQL z tym połączeniem.
    PgOpen(Box<crate::app::pg_app::PgConnection>),
    PgCheck(Box<crate::app::pg_app::PgConnection>),
    Load,
    LoadProfiles,
    RestoreProfile,
    ProfileCreated,
    ContestProfileCreated,
    ContestProfileSelected,
    /// Polecenie, które może wymagać potwierdzenia; przechowujemy je, żeby ponowić.
    Confirmable(Box<Request>),
    DeleteCount(Uuid),
    Session,
    OperatorChosen,
    /// Zapis nowego QSO; `manual_time`: z czasem podanym przez operatora.
    QsoSaved { manual_time: bool },
    Duplicate(Uuid, Uuid, String, String, String),
    Row,
    EditLoaded,
    EditSaved,
    QsoDeleted(Uuid),
    EditOverride,
    /// Import ADIF: błąd trafia do okna importu.
    AdifImport,
    /// Eksport ADIF: zakończenie zamyka okno eksportu.
    AdifExport,
    /// Eksport SOTA: zakończenie zamyka okno, błąd idzie do Dziennika ze źródłem `sota`.
    SotaExport,
    /// Zapis QSO z `LoggedADIF` WSJT-X (add-wsjt-x-udp D5).
    WsjtxSaved,
    /// Krok działania serwisu (add-online-services D8): błąd kończy działanie.
    Service(crate::services::ServiceId),
    /// Odczyt danych VUCC logu o tym identyfikatorze (add-vucc-award D7).
    Vucc(Uuid),
    /// Karty w kolejce do druku logu o tym identyfikatorze (add-qsl-label-printing D1).
    QueuedCards(Uuid),
    /// Oznaczenie wydrukowanych kart jako wysłanych.
    CardsMarked,
    /// Synchronizacja logów: wynik i błąd obsługuje `App` (add-log-sync-network).
    Sync(crate::app::sync_app::Job),
}

/// Rodzaj referencji korespondenta (qso-logging, „Referencje korespondenta”).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RefKind {
    Sota,
    Pota,
    Wwff,
    Iota,
}

impl RefKind {
    pub const ALL: [RefKind; 4] = [RefKind::Sota, RefKind::Pota, RefKind::Wwff, RefKind::Iota];

    /// Kolumna w bazie i identyfikator pola w komunikatach błędów.
    pub fn column(self) -> &'static str {
        match self {
            RefKind::Sota => oxilog_core::field::SOTA_REF,
            RefKind::Pota => oxilog_core::field::POTA_REF,
            RefKind::Wwff => oxilog_core::field::WWFF_REF,
            RefKind::Iota => oxilog_core::field::IOTA,
        }
    }

    /// Nazwa programu, taka sama w każdym języku.
    pub fn programme(self) -> &'static str {
        match self {
            RefKind::Sota => "SOTA",
            RefKind::Pota => "POTA",
            RefKind::Wwff => "WWFF",
            RefKind::Iota => "IOTA",
        }
    }

    /// Przykład referencji do podpowiedzi w polu i w komunikacie błędu.
    pub fn example(self) -> &'static str {
        match self {
            RefKind::Sota => "OK/KR-001",
            RefKind::Pota => "SP-0001",
            RefKind::Wwff => "SPFF-0001",
            RefKind::Iota => "EU-024",
        }
    }
}

/// Pola tekstowe referencji korespondenta w New QSO i Edycji QSO.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RefFields {
    pub sota: String,
    pub pota: String,
    pub wwff: String,
    pub iota: String,
}

impl RefFields {
    pub fn get(&self, k: RefKind) -> &str {
        match k {
            RefKind::Sota => &self.sota,
            RefKind::Pota => &self.pota,
            RefKind::Wwff => &self.wwff,
            RefKind::Iota => &self.iota,
        }
    }

    pub fn set(&mut self, k: RefKind, v: String) {
        let slot = match k {
            RefKind::Sota => &mut self.sota,
            RefKind::Pota => &mut self.pota,
            RefKind::Wwff => &mut self.wwff,
            RefKind::Iota => &mut self.iota,
        };
        *slot = v;
    }

    /// Wartości do zapisu; puste pola to brak referencji, format sprawdza rdzeń.
    pub fn to_refs(&self) -> oxilog_core::model::ContactedRefs {
        let o = |s: &str| Some(s.to_owned());
        oxilog_core::model::ContactedRefs { sota_ref: o(&self.sota), pota_ref: o(&self.pota), wwff_ref: o(&self.wwff), iota: o(&self.iota) }
    }

    pub fn from_refs(r: &oxilog_core::model::ContactedRefs) -> Self {
        let s = |v: &Option<String>| v.clone().unwrap_or_default();
        Self { sota: s(&r.sota_ref), pota: s(&r.pota_ref), wwff: s(&r.wwff_ref), iota: s(&r.iota) }
    }
}

/// Rodzaj potwierdzenia QSO (add-dxcc, qsl-confirmations).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QslKind {
    Lotw,
    Eqsl,
    Card,
}

impl QslKind {
    pub const ALL: [QslKind; 3] = [QslKind::Lotw, QslKind::Eqsl, QslKind::Card];

    /// Identyfikator pola daty w błędach rdzenia i kluczach tłumaczeń.
    pub fn date_field(self) -> &'static str {
        match self {
            QslKind::Lotw => oxilog_core::field::LOTW_QSLRDATE,
            QslKind::Eqsl => oxilog_core::field::EQSL_QSLRDATE,
            QslKind::Card => oxilog_core::field::QSLRDATE,
        }
    }

    fn get(self, q: &oxilog_core::model::Confirmations) -> &oxilog_core::model::Confirmation {
        match self {
            QslKind::Lotw => &q.lotw,
            QslKind::Eqsl => &q.eqsl,
            QslKind::Card => &q.card,
        }
    }
}

/// Potwierdzenie w formularzu: stan i data `RRRR-MM-DD`, która liczy się tylko przy otrzymanym
/// (pusta = dzisiejsza przy zapisie).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QslField {
    pub rcvd: oxilog_core::model::QslRcvd,
    pub date: String,
}

/// Kraj pokazywany w Edycji QSO przy numerze DXCC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DxccEntity<'a> {
    Name(&'a str),
    NotOnList,
    /// Numer 0: stacja poza podmiotem DXCC (accept-dxcc-zero D5).
    Outside,
}

/// Kraj DXCC w formularzu Edycji QSO; liczby jako tekst, sprawdzane przy zapisie.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DxccForm {
    pub dxcc: String,
    pub cont: String,
    pub cqz: String,
    pub ituz: String,
}

impl DxccForm {
    pub fn from_fields(d: &oxilog_core::model::DxccFields) -> Self {
        let n = |v: Option<u16>| v.map(|v| v.to_string()).unwrap_or_default();
        Self {
            dxcc: n(d.dxcc),
            cont: d.cont.clone().unwrap_or_default(),
            cqz: n(d.cqz.map(u16::from)),
            ituz: n(d.ituz.map(u16::from)),
        }
    }

    /// Kraj wpisanego numeru według listy krajów (remove-qso-country D3). `None`, gdy numer jest
    /// pusty albo niepoprawny lub gdy nie ma listy; numer spoza listy to np. kraj skreślony.
    /// Zero nie wymaga listy.
    pub fn entity<'a>(&self, list: Option<&'a oxilog_core::dxcc::CtyList>) -> Option<DxccEntity<'a>> {
        let dxcc = self.dxcc.trim().parse::<u16>().ok().filter(|n| (0..=999).contains(n))?;
        if dxcc == 0 {
            return Some(DxccEntity::Outside);
        }
        Some(list?.name(dxcc).map_or(DxccEntity::NotOnList, DxccEntity::Name))
    }

    /// Pola do zapisu; niepoprawna liczba wskazuje swoje pole.
    pub fn to_fields(&self) -> Result<oxilog_core::model::DxccFields, &'static str> {
        fn num<T: std::str::FromStr>(s: &str, field: &'static str) -> Result<Option<T>, &'static str> {
            let s = s.trim();
            if s.is_empty() { Ok(None) } else { s.parse().map(Some).map_err(|_| field) }
        }
        use oxilog_core::field;
        Ok(oxilog_core::model::DxccFields {
            dxcc: num(&self.dxcc, field::DXCC)?,
            cont: Some(self.cont.clone()),
            cqz: num(&self.cqz, field::CQZ)?,
            ituz: num(&self.ituz, field::ITUZ)?,
        })
    }
}

/// Data ADIF `YYYYMMDD` jako `RRRR-MM-DD` i z powrotem (inne teksty bez zmian: sprawdza rdzeń).
pub fn adif_date_to_form(d: &str) -> String {
    if d.len() == 8 { format!("{}-{}-{}", &d[..4], &d[4..6], &d[6..]) } else { d.to_owned() }
}

pub fn form_date_to_adif(d: &str) -> String {
    let t = d.trim();
    let b = t.as_bytes();
    if b.len() == 10 && b[4] == b'-' && b[7] == b'-' { t.replace('-', "") } else { t.to_owned() }
}

/// Stan wysłania do jednego serwisu w Edycji QSO (add-online-services 3.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentField {
    pub view: oxilog_core::model::SentView,
    /// Data wysłania w formacie formularza (`RRRR-MM-DD`).
    pub date: String,
}

impl Default for SentField {
    fn default() -> Self {
        Self { view: oxilog_core::model::SentView::Pending, date: String::new() }
    }
}

impl SentField {
    fn from_state(s: &oxilog_core::model::SentState, service: oxilog_core::model::UploadService) -> Self {
        Self { view: s.view(service), date: s.date.as_deref().map(adif_date_to_form).unwrap_or_default() }
    }
}

/// Własna karta QSL w Edycji QSO (add-qsl-card-sending D2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CardForm {
    pub state: oxilog_core::model::CardState,
    /// Data wysłania w formacie formularza (`RRRR-MM-DD`); liczy się tylko przy „wysłana”.
    pub date: String,
    pub via: Option<oxilog_core::model::CardVia>,
    pub manager: String,
}

impl CardForm {
    fn from_card(c: &oxilog_core::model::CardSent) -> Self {
        Self {
            state: c.state,
            date: c.date.as_deref().map(adif_date_to_form).unwrap_or_default(),
            via: c.via,
            manager: c.manager.clone().unwrap_or_default(),
        }
    }

    /// Dane zmienione względem zapisanych; nieruszone zostają `None` (bez zmian, D3).
    fn changes(&self, saved: &oxilog_core::model::CardSent) -> oxilog_core::model::CardEdit {
        use oxilog_core::model::{CardEdit, CardState};
        let saved = Self::from_card(saved);
        let sent = self.state == CardState::Sent;
        CardEdit {
            state: (self.state != saved.state || sent && self.date.trim() != saved.date)
                .then(|| (self.state, Some(form_date_to_adif(&self.date)).filter(|d| sent && !d.is_empty()))),
            via: (self.via != saved.via).then_some(self.via),
            manager: (self.manager.trim() != saved.manager).then(|| Some(self.manager.clone())),
        }
    }
}

/// Okno Edycja QSO (log-view).
pub struct EditQso {
    pub id: Uuid,
    pub qso: Option<Qso>,
    /// Profil wybrany w formularzu; `None`: QSO bez profilu (add-qso-edit-profile-picker D3).
    pub profile: Option<Uuid>,
    pub call: String,
    pub qso_time: String,
    pub freq_khz: String,
    pub band: String,
    pub mode: String,
    pub rst_sent: String,
    pub rst_rcvd: String,
    pub stx: String,
    pub srx: String,
    pub stx_string: String,
    pub srx_string: String,
    pub state: String,
    pub cnty: String,
    pub grid: String,
    pub name: String,
    pub qth: String,
    pub comment: String,
    /// Moc w watach.
    pub tx_pwr: String,
    /// Kod propagacji ADIF; pusty = brak.
    pub prop_mode: String,
    pub sat_name: String,
    pub freq_rx_khz: String,
    pub band_rx: String,
    pub vucc_grids: String,
    pub refs: RefFields,
    pub dxcc: DxccForm,
    /// Potwierdzenia w kolejności [`QslKind::ALL`].
    pub qsl: [QslField; 3],
    /// Stany wysłania w kolejności [`oxilog_core::model::UploadService::ALL`].
    pub upload: [SentField; 3],
    pub card: CardForm,
    pub overrides: BTreeMap<&'static str, String>,
    pub pending: Vec<Request>,
    pub confirming_delete: bool,
    pub deleting: bool,
    pub error: Option<String>,
}

impl EditQso {
    pub fn new(id: Uuid) -> Self {
        Self {
            id,
            qso: None,
            profile: None,
            call: String::new(),
            qso_time: String::new(),
            freq_khz: String::new(),
            band: String::new(),
            mode: String::new(),
            rst_sent: String::new(),
            rst_rcvd: String::new(),
            stx: String::new(),
            srx: String::new(),
            stx_string: String::new(),
            srx_string: String::new(),
            state: String::new(),
            cnty: String::new(),
            grid: String::new(),
            name: String::new(),
            qth: String::new(),
            comment: String::new(),
            tx_pwr: String::new(),
            prop_mode: String::new(),
            sat_name: String::new(),
            freq_rx_khz: String::new(),
            band_rx: String::new(),
            vucc_grids: String::new(),
            refs: RefFields::default(),
            dxcc: DxccForm::default(),
            qsl: Default::default(),
            upload: Default::default(),
            card: CardForm::default(),
            overrides: empty_fields(),
            pending: Vec::new(),
            confirming_delete: false,
            deleting: false,
            error: None,
        }
    }

    pub fn load(&mut self, q: Qso) {
        self.profile = q.profile_id;
        self.call = q.call.clone();
        self.qso_time = q.qso_time.clone();
        self.freq_khz = crate::fields::format_khz(q.freq_hz);
        self.band = q.band.clone().unwrap_or_default();
        self.mode = q.mode.clone();
        self.rst_sent = q.rst_sent.clone().unwrap_or_default();
        self.rst_rcvd = q.rst_rcvd.clone().unwrap_or_default();
        self.stx = q.stx.map(|n| n.to_string()).unwrap_or_default();
        self.srx = q.srx.map(|n| n.to_string()).unwrap_or_default();
        self.stx_string = q.stx_string.clone().unwrap_or_default();
        self.srx_string = q.srx_string.clone().unwrap_or_default();
        self.state = q.state.clone().unwrap_or_default();
        self.cnty = q.cnty.clone().unwrap_or_default();
        self.grid = q.grid.clone().unwrap_or_default();
        self.name = q.name.clone().unwrap_or_default();
        self.qth = q.qth.clone().unwrap_or_default();
        self.comment = q.comment.clone().unwrap_or_default();
        self.tx_pwr = q.tx_pwr.map(|p| p.to_string()).unwrap_or_default();
        self.prop_mode = q.prop.prop_mode.clone().unwrap_or_default();
        self.sat_name = q.prop.sat_name.clone().unwrap_or_default();
        self.freq_rx_khz = crate::fields::format_khz(q.prop.freq_rx);
        self.band_rx = q.prop.band_rx.clone().unwrap_or_default();
        self.vucc_grids = q.prop.vucc_grids.clone().unwrap_or_default();
        self.refs = RefFields::from_refs(&q.refs);
        self.dxcc = DxccForm::from_fields(&q.dxcc);
        self.qsl = QslKind::ALL.map(|k| {
            let c = k.get(&q.qsl);
            QslField { rcvd: c.rcvd, date: c.date.as_deref().map(adif_date_to_form).unwrap_or_default() }
        });
        self.upload = oxilog_core::model::UploadService::ALL.map(|s| SentField::from_state(q.upload.get(s), s));
        self.card = CardForm::from_card(&q.card_sent);
        for f in STATION_FIELDS {
            let text = if q.is_overridden(f.column) { format_value(q.station.get(f.column)) } else { String::new() };
            self.overrides.insert(f.column, text);
        }
        self.qso = Some(q);
    }

    /// W formularzu jest wybrany Profil QSO (dane stacji tylko do odczytu).
    pub fn has_profile(&self) -> bool {
        self.profile.is_some()
    }

    /// Profil do zapisu, gdy użytkownik wybrał inny niż zapisany w QSO.
    pub fn new_profile(&self) -> Option<Uuid> {
        self.profile.filter(|p| self.qso.as_ref().is_some_and(|q| q.profile_id != Some(*p)))
    }

    /// Wartość pola stacji zapisana w QSO i czy jest jego nadpisaniem; po wyborze innego
    /// profilu wartość z tego profilu.
    pub fn station_value(&self, profiles: &[QsoProfile], column: &str) -> (String, bool) {
        if let Some(id) = self.new_profile() {
            let value = profiles.iter().find(|p| p.id == id).and_then(|p| p.station.get(column));
            return (format_value(value), false);
        }
        self.qso.as_ref().map_or_else(Default::default, |q| (format_value(q.station.get(column)), q.is_overridden(column)))
    }

    /// Stan po odznaczeniu „otrzymane”: zapisany w QSO, np. zamówione, a po cofnięciu
    /// otrzymanego brak (constrain-adif-columns D3).
    pub fn not_received(&self, k: QslKind) -> oxilog_core::model::QslRcvd {
        self.qso.as_ref().map(|q| k.get(&q.qsl).rcvd).filter(|s| *s != oxilog_core::model::QslRcvd::Yes).unwrap_or_default()
    }

    /// Potwierdzenia do zapisu (data w formacie ADIF); datę nieotrzymanego pomija rdzeń.
    pub fn confirmations(&self) -> oxilog_core::model::Confirmations {
        let c = |k: QslKind| {
            let f = &self.qsl[k as usize];
            oxilog_core::model::Confirmation {
                rcvd: f.rcvd,
                date: Some(form_date_to_adif(&f.date)).filter(|d| !d.is_empty()),
            }
        };
        oxilog_core::model::Confirmations { lotw: c(QslKind::Lotw), eqsl: c(QslKind::Eqsl), card: c(QslKind::Card) }
    }

    /// Stany wysłania zmienione w formularzu; nieruszone zostają `None` (bez zmian, D5).
    pub fn upload_changes(&self) -> oxilog_core::model::UploadEdit {
        use oxilog_core::model::{SentChange, SentView, UploadEdit, UploadService};
        let mut out = UploadEdit::default();
        let Some(q) = &self.qso else { return out };
        for (i, service) in UploadService::ALL.into_iter().enumerate() {
            let field = &self.upload[i];
            if *field == SentField::from_state(q.upload.get(service), service) {
                continue;
            }
            let date = Some(form_date_to_adif(&field.date)).filter(|d| !d.is_empty() && field.view == SentView::Sent);
            out.set(service, Some(SentChange { view: field.view, date }));
        }
        out
    }

    /// Zmiany własnej karty QSL.
    pub fn card_changes(&self) -> oxilog_core::model::CardEdit {
        self.qso.as_ref().map(|q| self.card.changes(&q.card_sent)).unwrap_or_default()
    }

    pub fn saved_override(&self, column: &str) -> String {
        self.qso
            .as_ref()
            .filter(|q| q.is_overridden(column))
            .map(|q| format_value(q.station.get(column)))
            .unwrap_or_default()
    }
}

pub struct ConfirmDialog {
    pub message: String,
    pub request: Request,
}

pub struct DeleteDialog {
    pub id: Uuid,
    pub name: String,
    pub qso_count: Option<u64>,
}

/// Co zrobić po zgodzie na odrzucenie niezapisanych zmian profilu (reorganize-settings-tabs D6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Discard {
    Show(Uuid),
    New,
    CloseSettings,
}

/// Profil pokazany na karcie Profile QSO; bez `id` to formularz nowego (reorganize-settings-tabs D5).
pub struct ProfileEditor {
    pub id: Option<Uuid>,
    pub name: String,
    pub locked: bool,
    pub fields: BTreeMap<&'static str, String>,
    pub error: Option<String>,
    /// Nazwa i pola bez zmian użytkownika.
    saved: (String, BTreeMap<&'static str, String>),
}

impl ProfileEditor {
    pub fn new_profile() -> Self {
        Self::with(None, String::new(), false, empty_fields())
    }

    pub fn edit(p: &QsoProfile) -> Self {
        let fields = STATION_FIELDS.iter().map(|f| (f.column, format_value(p.station.get(f.column)))).collect();
        Self::with(Some(p.id), p.name.clone(), p.locked, fields)
    }

    fn with(id: Option<Uuid>, name: String, locked: bool, fields: BTreeMap<&'static str, String>) -> Self {
        Self { id, saved: (name.clone(), fields.clone()), name, locked, fields, error: None }
    }

    /// Czy są niezapisane zmiany; tekst cofnięty do zapisanego nie jest zmianą.
    pub fn changed(&self) -> bool {
        self.name != self.saved.0 || self.fields != self.saved.1
    }

    pub fn saved_name(&self) -> &str {
        &self.saved.0
    }
}

pub fn empty_fields() -> BTreeMap<&'static str, String> {
    STATION_FIELDS.iter().map(|f| (f.column, String::new())).collect()
}

/// Pole układu Contest, które może dostać czerwoną ramkę (highlight-contest-entry-errors).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ContestField {
    Call,
    RstSent,
    GroupSent,
    RstRcvd,
    GroupRcvd,
    Freq,
    Mode,
}

impl ContestField {
    pub const ALL: [ContestField; 7] =
        [Self::Call, Self::RstSent, Self::GroupSent, Self::RstRcvd, Self::GroupRcvd, Self::Freq, Self::Mode];
}

/// Wpis o SFI, K i A zmienionych razem z czasem QSO (add-manual-qso-time D7).
fn solar_change_text(old: &Qso, new: &Qso) -> Option<String> {
    let text = |v: Option<i64>| v.map_or("none".to_owned(), |v| v.to_string());
    let changes: Vec<String> = old
        .solar
        .fields()
        .into_iter()
        .zip(new.solar.fields())
        .filter(|(a, b)| a.2 != b.2)
        .map(|(a, b)| format!("{} {} -> {}", a.1, text(a.2), text(b.2)))
        .collect();
    (old.qso_time != new.qso_time && !changes.is_empty())
        .then(|| format!("Space weather of QSO with {} updated for new time {}: {}", new.call, new.qso_time, changes.join(", ")))
}

/// Pole ręcznego czasu QSO.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeField {
    Date,
    Time,
}

/// Ręczny czas QSO w układzie Standard (add-manual-qso-time D3): teksty pól formularza.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualTime {
    pub date: String,
    pub time: String,
    /// Pole, które uniemożliwiło zapis; do następnej zmiany.
    pub bad: Option<TimeField>,
}

impl ManualTime {
    /// Czas `now` (`YYYY-MM-DDTHH:MM:SSZ`) bez sekund.
    pub fn from_utc(now: &str) -> Self {
        Self { date: now[..10].to_owned(), time: now[11..16].to_owned(), bad: None }
    }

    /// Czas QSO jako `YYYY-MM-DDTHH:MM:SSZ` albo błędne pole; brak sekund to `:00`.
    pub fn utc(&self) -> Result<String, TimeField> {
        let (date, time) = (self.date.trim(), self.time.trim());
        if !oxilog_core::time::is_utc(&format!("{date}T00:00:00Z")) {
            return Err(TimeField::Date);
        }
        let seconds = if time.len() == 5 { ":00" } else { "" };
        let utc = format!("{date}T{time}{seconds}Z");
        if oxilog_core::time::is_utc(&utc) { Ok(utc) } else { Err(TimeField::Time) }
    }
}

/// Panel wpisu nowego QSO.
pub struct Entry {
    /// Ręczny czas QSO; `None` to „Czas teraz”. Zostaje po zapisie, Esc i wybraniu spotu.
    pub manual_time: Option<ManualTime>,
    pub call: String,
    pub freq_khz: String,
    pub band: String,
    pub mode: String,
    pub rst_sent: String,
    pub rst_rcvd: String,
    /// Domyślny raport, według którego wypełniono RST w układzie Contest; pusty przed
    /// wypełnieniem (improve-contest-entry-mode D8).
    pub report: &'static str,
    pub duplicate: bool,
    pub grid: String,
    pub name: String,
    pub qth: String,
    /// Komentarz do QSO; tylko w układzie Standard (add-sota-csv-export).
    pub comment: String,
    /// Moc w watach; tylko w układzie Standard, czyszczona po zapisie (trim-station-fields D3).
    pub tx_pwr: String,
    pub refs: RefFields,
    /// Propagacja i odbiór (add-qso-propagation-entry D5): zostają po zapisie QSO, znikają po
    /// wybraniu spotu. Tylko w układzie Standard.
    pub prop_mode: String,
    pub sat_name: String,
    pub freq_rx_khz: String,
    pub band_rx: String,
    /// Lokatory graniczne korespondenta; czyszczone jak lokator.
    pub vucc_grids: String,
    pub show_propagation: bool,
    pub overrides: BTreeMap<&'static str, String>,
    pub show_station: bool,
    pub focus_call: bool,
    /// Generacja formularza (add-callbook-lookup D3): rośnie przy każdej zmianie znaku,
    /// zapisie i wyczyszczeniu; wynik callbooka z inną generacją jest pomijany.
    pub generation: u64,
    /// Znak bieżącej generacji został już wysłany do sprawdzenia w callbooku.
    pub looked_up: bool,
    /// Pola układu Contest sprawdzone przy próbie zapisu albo po wyjściu z pola: tylko one
    /// mogą mieć czerwoną ramkę (highlight-contest-entry-errors D1).
    pub checked: std::collections::BTreeSet<ContestField>,
    /// Pole układu Contest ostatnio zmienione przez operatora, jeszcze nieopuszczone (D3).
    pub editing: Option<ContestField>,
}

impl Entry {
    /// Nowa generacja formularza: nieaktualne wyniki callbooka będą pominięte.
    pub fn next_generation(&mut self) {
        self.generation += 1;
        self.looked_up = false;
    }

    /// Uzupełnia puste pola imienia, QTH i lokatora danymi z callbooka (spec „Uzupełnianie
    /// pustych pól”); niepoprawny lokator jest pomijany.
    pub fn fill_from_callbook(&mut self, d: &crate::callbook::CallbookData) -> crate::callbook::Fill {
        let mut filled = Vec::new();
        let raw = d.grid.as_deref().map(str::to_uppercase);
        let grid = raw.clone().filter(|g| oxilog_core::logbook::is_maidenhead(g));
        let rejected_grid = raw.filter(|g| !oxilog_core::logbook::is_maidenhead(g));
        for (field, slot, value) in [
            ("name", &mut self.name, d.name.clone()),
            ("qth", &mut self.qth, d.qth.clone()),
            ("grid", &mut self.grid, grid),
        ] {
            if let Some(v) = value
                && slot.trim().is_empty()
            {
                *slot = v;
                filled.push(field);
            }
        }
        crate::callbook::Fill { filled, rejected_grid }
    }

    /// Wpis częstotliwości; gdy leży w paśmie, ustawia też pole pasma (qso-entry,
    /// „Pasmo z częstotliwości”). Częstotliwość poza pasmami zostawia pasmo bez zmian.
    pub fn set_freq(&mut self, khz: String) {
        if let Some(band) = crate::fields::parse_khz(&khz).ok().flatten().and_then(oxilog_core::band::band_for_freq) {
            self.band = band.to_owned();
        }
        self.freq_khz = khz;
    }

    /// Wpis częstotliwości odbioru; pasmo odbioru według tej samej reguły co [`Self::set_freq`].
    pub fn set_freq_rx(&mut self, khz: String) {
        if let Some(band) = crate::fields::parse_khz(&khz).ok().flatten().and_then(oxilog_core::band::band_for_freq) {
            self.band_rx = band.to_owned();
        }
        self.freq_rx_khz = khz;
    }

    /// Propagacja i odbiór do zapisu; kody i listy sprawdza rdzeń.
    pub fn propagation(&self) -> Result<oxilog_core::model::Propagation, String> {
        Ok(oxilog_core::model::Propagation {
            prop_mode: Some(self.prop_mode.clone()),
            sat_name: Some(self.sat_name.clone()),
            band_rx: Some(self.band_rx.clone()),
            freq_rx: crate::fields::parse_rx_khz(&self.freq_rx_khz)?,
            vucc_grids: Some(self.vucc_grids.clone()),
        })
    }

    /// Niepuste wartości propagacji i odbioru do nagłówka zwiniętej sekcji.
    pub fn propagation_summary(&self) -> String {
        let freq = self.freq_rx_khz.trim();
        let freq = if freq.is_empty() { String::new() } else { format!("{freq} kHz") };
        [self.prop_mode.trim(), self.sat_name.trim(), &freq, self.band_rx.trim(), self.vucc_grids.trim()]
            .into_iter()
            .filter(|v| !v.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
    }

    /// Nowy stan radia według reguły „ostatniej wartości z radia” (add-rig-control D3):
    /// pole zmienia się tylko, gdy w radiu zmieniła się odpowiadająca mu wartość, więc ręczny
    /// wpis przetrwa kolejne odczyty bez zmiany. Emisje cyfrowe radia nie zmieniają emisji.
    pub fn follow_rig(&mut self, last: Option<&crate::rig::RigState>, new: &crate::rig::RigState) {
        if last.is_none_or(|l| l.freq_hz != new.freq_hz) {
            self.set_freq(crate::fields::format_khz(Some(new.freq_hz)));
        }
        if last.is_none_or(|l| l.mode != new.mode)
            && let Some(mode) = oxilog_core::band::log_mode_for_hamlib(&new.mode)
        {
            self.mode = mode.to_owned();
        }
    }

    /// Spot z okna Cluster (D5): pola łączności, propagacja i odbiór od nowa, potem znak, częstotliwość, pasmo,
    /// emisja (gdy znana) i referencja SOTA (gdy jest); kursor w polu znaku.
    pub fn apply_spot(&mut self, s: &oxilog_core::spot::Spot) {
        self.clear_contact();
        // Spot to inna łączność: SAT i pasmo odbioru poprzedniej byłyby błędem.
        for field in [&mut self.prop_mode, &mut self.sat_name, &mut self.freq_rx_khz, &mut self.band_rx] {
            field.clear();
        }
        self.call = s.dx_call.chars().take(15).collect();
        self.band = s.band.unwrap_or_default().to_owned();
        self.set_freq(crate::fields::format_khz(Some(s.freq_hz)));
        if let Some(m) = s.exact_mode() {
            self.mode = m.to_owned();
        }
        self.refs.sota = s.sota_ref.clone().unwrap_or_default();
        self.focus_call = true;
    }

    /// Domyślny raport bieżącej emisji.
    fn default_report(&self) -> &'static str {
        use oxilog_core::band::{ModeGroup, mode_group};
        if mode_group(&self.mode) == Some(ModeGroup::Phone) { "59" } else { "599" }
    }

    /// Po zmianie emisji raport równy poprzedniemu domyślnemu dostaje nową wartość domyślną;
    /// inny wpis operatora i puste pole zostają (improve-contest-entry-mode D8).
    pub fn follow_mode_report(&mut self) {
        let new = self.default_report();
        let old = std::mem::replace(&mut self.report, new);
        if !old.is_empty() && old != new {
            for slot in [&mut self.rst_sent, &mut self.rst_rcvd] {
                if slot.trim() == old {
                    *slot = new.into();
                }
            }
        }
    }

    /// Pasmo wyłącznie z częstotliwości: pusta, błędna albo poza pasmami daje brak pasma
    /// (układ Contest, improve-contest-entry-mode D3).
    pub fn band_from_freq(&mut self) {
        let band = crate::fields::parse_khz(&self.freq_khz).ok().flatten().and_then(oxilog_core::band::band_for_freq).unwrap_or_default();
        if self.band != band {
            self.band = band.to_owned();
        }
    }

    pub fn default_reports(&mut self) {
        let report = self.default_report();
        if self.rst_sent.is_empty() {
            self.rst_sent = report.into();
        }
        if self.rst_rcvd.is_empty() {
            self.rst_rcvd = report.into();
        }
    }

    /// Czyści pola łączności tak jak po zapisie QSO: ręczny czas, częstotliwość, pasmo, emisja,
    /// propagacja, satelita i dane odbioru zostają.
    pub fn clear_contact(&mut self) {
        *self = Entry {
            manual_time: self.manual_time.take(),
            freq_khz: std::mem::take(&mut self.freq_khz),
            band: std::mem::take(&mut self.band),
            mode: std::mem::take(&mut self.mode),
            prop_mode: std::mem::take(&mut self.prop_mode),
            sat_name: std::mem::take(&mut self.sat_name),
            freq_rx_khz: std::mem::take(&mut self.freq_rx_khz),
            band_rx: std::mem::take(&mut self.band_rx),
            show_propagation: self.show_propagation,
            show_station: self.show_station,
            generation: self.generation + 1,
            ..Entry::default()
        };
    }
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            manual_time: None,
            call: String::new(),
            freq_khz: String::new(),
            band: String::new(),
            mode: "CW".into(),
            rst_sent: String::new(),
            rst_rcvd: String::new(),
            report: "",
            duplicate: false,
            grid: String::new(),
            name: String::new(),
            qth: String::new(),
            comment: String::new(),
            tx_pwr: String::new(),
            refs: RefFields::default(),
            prop_mode: String::new(),
            sat_name: String::new(),
            freq_rx_khz: String::new(),
            band_rx: String::new(),
            vucc_grids: String::new(),
            show_propagation: false,
            overrides: empty_fields(),
            show_station: false,
            focus_call: true,
            generation: 0,
            looked_up: false,
            checked: Default::default(),
            editing: None,
        }
    }
}

/// Lista QSO z własnym filtrem i sortowaniem.
#[derive(Default)]
pub struct QsoList {
    pub filter: Filter,
    pub sort: Sort,
    /// Indeksy wierszy po filtrze i sortowaniu.
    pub view: Vec<usize>,
}

/// Dlaczego QSO nie można teraz zmienić ani usunąć.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditBlock {
    /// QSO z serwera w trybie offline.
    Offline,
    /// QSO z bufora mogło już dotrzeć na serwer.
    Uncertain,
}

impl EditBlock {
    pub fn text(self) -> String {
        match self {
            EditBlock::Offline => tr!("edit-offline"),
            EditBlock::Uncertain => tr!("error-qso-uncertain"),
        }
    }
}

/// Otwarty log w UI.
pub struct OpenLog {
    pub info: LogInfo,
    /// Log PostgreSQL pracuje na lokalnej kopii (add-postgres-sync D5).
    pub offline: bool,
    /// QSO, których nie ma jeszcze na serwerze.
    pub buffer: HashMap<Uuid, PendingQso>,
    /// Użytkownik kazał połączyć się od razu i czeka na wynik.
    pub reconnecting: bool,
    /// Ostatnio pokazany błąd powrotu do pracy z serwerem.
    reconnect_error: Option<String>,
    pub session: Session,
    pub profiles: Vec<QsoProfile>,
    pub profiles_loaded: bool,
    pub restore_profile: bool,
    pub rows: Vec<QsoRow>,
    pub contest_profile: Option<Uuid>,
    pub previous_filter: Option<Filter>,
    pub previous_sort: Option<Sort>,
    /// Wartości składników własnej wymiany: z profilu, licznika i poprawek operatora
    /// przeniesionych z grupy po zapisie (redesign-contest-qso-entry).
    pub contest_sent: BTreeMap<String, String>,
    /// Grupa nadawana wpisana przez operatora; `None` pokazuje propozycję z `contest_sent`.
    pub contest_sent_text: Option<String>,
    /// Grupa odebrana wpisana przez operatora; `None` pokazuje podpowiedź ze znaku.
    pub contest_rcvd: Option<String>,
    pub contest_call: String,
    pub filter: Filter,
    pub sort: Sort,
    /// Indeksy wierszy okna Log po filtrze i sortowaniu (przeliczane po każdej zmianie).
    pub view: Vec<usize>,
    /// Wiersze Last QSO dla znaku.
    pub last: (String, Vec<usize>),
    /// Lista okna Łączności dyplomu (add-award-contacts-window D5).
    pub award: QsoList,
    pub views_dirty: bool,
    /// Karty w kolejce do druku; `None` przed pierwszym odczytem (add-qsl-label-printing D1).
    pub cards: Option<Vec<crate::qsl_labels::Group>>,
    /// QSO zmieniły się od ostatniego odczytu kart.
    pub cards_stale: bool,
    pub operators: Vec<String>,
    pub selected: Option<Uuid>,
    pub edit: Option<EditQso>,
    pub entry: Entry,
    pub editor: Option<ProfileEditor>,
    pub confirm: Option<ConfirmDialog>,
    pub delete: Option<DeleteDialog>,
    /// Pytanie o niezapisane zmiany pokazanego profilu.
    pub discard: Option<Discard>,
    pub new_operator: String,
    pub highlighted_operator: Option<Option<String>>,
    pub focus_operator: bool,
    /// Raport pokazany od ostatniego sprawdzenia okien dialogowych (raise-main-dialogs D1).
    pub report_shown: bool,
    pub show_info: bool,
    /// Raport z polecenia (przeliczenie DXCC, import potwierdzeń).
    pub report: Option<crate::problems::Report>,
    /// Okno „Problematyczne wpisy” nad podsumowaniem importu.
    pub problems_view: Option<crate::problems::ProblemsView>,
    /// Okno „Import ADIF” (add-adif-exchange D5).
    pub adif_import: Option<crate::adif_app::AdifImport>,
    /// Okno „Eksport ADIF”.
    pub cabrillo: Option<crate::cabrillo_app::Dialog>,
    pub adif_export: Option<crate::adif_app::AdifExport>,
    pub sota_export: Option<crate::sota_app::SotaDialog>,
    /// Okno Spot (add-cluster-spotting D5).
    pub spot: Option<crate::app::spot_app::SpotDialog>,
    /// Ostatnie QSO zapisane w New QSO od otwarcia logu: dane spotu przy pustym polu znaku.
    pub last_saved: Option<Qso>,
    /// Stan „zrobione/potwierdzone” logu (add-dxcc D4).
    pub dxcc: crate::dxcc_state::DxccState,
    /// Stan okna Dyplomy (add-awards D2).
    pub awards: crate::awards::AwardsState,
    /// Postęp VUCC albo opis błędu odczytu (add-vucc-award D7).
    pub vucc: Result<oxilog_core::vucc::VuccState, String>,
    /// Stany dyplomów i VUCC z samych QSO każdego własnego znaku (add-awards-station-call-filter D3).
    awards_by_call: BTreeMap<String, crate::awards::AwardsState>,
    vucc_by_call: BTreeMap<String, oxilog_core::vucc::VuccState>,
    /// Znak wybrany w oknie Dyplomy; `None` = wszystkie.
    my_call: Option<String>,
}

/// Stan ze wszystkich wierszy i osobne stany dla każdego własnego znaku.
fn by_call<R, S: Default>(rows: &[R], call: impl Fn(&R) -> Option<&String>, add: impl Fn(&mut S, &R)) -> (S, BTreeMap<String, S>) {
    let (mut all, mut calls) = (S::default(), BTreeMap::<String, S>::new());
    for r in rows {
        add(&mut all, r);
        if let Some(call) = call(r) {
            match calls.get_mut(call) {
                Some(state) => add(state, r),
                None => add(calls.entry(call.clone()).or_default(), r),
            }
        }
    }
    (all, calls)
}

impl OpenLog {
    /// Pokazuje raport w oknie głównym; `problems` to problematyczne wpisy importu.
    pub fn show_report(&mut self, title: String, lines: Vec<String>, problems: Vec<oxilog_core::adif::Problem>) {
        self.report = Some(crate::problems::Report { title, lines, problems: problems.into() });
        self.report_shown = true;
    }

    pub fn new(info: LogInfo, session: Session) -> Self {
        let focus_operator = session.operator_pending();
        Self {
            info,
            session,
            offline: false,
            buffer: HashMap::new(),
            reconnecting: false,
            reconnect_error: None,
            profiles: Vec::new(),
            profiles_loaded: false,
            restore_profile: true,
            rows: Vec::new(),
            contest_profile: None,
            previous_filter: None,
            previous_sort: None,
            contest_sent: BTreeMap::new(),
            contest_sent_text: None,
            contest_rcvd: None,
            contest_call: String::new(),
            filter: Filter::default(),
            sort: Sort::default(),
            view: Vec::new(),
            last: (String::new(), Vec::new()),
            award: QsoList::default(),
            views_dirty: true,
            cards: None,
            cards_stale: true,
            operators: Vec::new(),
            selected: None,
            edit: None,
            entry: Entry::default(),
            editor: None,
            confirm: None,
            delete: None,
            discard: None,
            new_operator: String::new(),
            highlighted_operator: None,
            focus_operator,
            report_shown: false,
            show_info: false,
            report: None,
            problems_view: None,
            adif_import: None,
            adif_export: None,
            sota_export: None,
            spot: None,
            last_saved: None,
            cabrillo: None,
            dxcc: Default::default(),
            awards: Default::default(),
            vucc: Ok(Default::default()),
            awards_by_call: BTreeMap::new(),
            vucc_by_call: BTreeMap::new(),
            my_call: None,
        }
    }

    /// Dlaczego QSO nie można teraz zmienić ani usunąć; `None`, gdy można.
    pub fn edit_block(&self, id: Uuid) -> Option<EditBlock> {
        match self.buffer.get(&id).map(|p| p.state) {
            Some(PendingState::Uncertain) => Some(EditBlock::Uncertain),
            Some(PendingState::Waiting | PendingState::Rejected) => None,
            None => self.offline.then_some(EditBlock::Offline),
        }
    }

    /// Liczba QSO czekających na wysłanie i odrzuconych przez serwer.
    pub fn buffer_counts(&self) -> (usize, usize) {
        let rejected = self.buffer.values().filter(|p| p.state == PendingState::Rejected).count();
        (self.buffer.len() - rejected, rejected)
    }

    /// QSO zmienione i usunięte przez inne stacje, bez zmiany zaznaczenia i otwartej edycji.
    fn apply_changes(&mut self, rows: Vec<QsoRow>, deleted: &[Uuid]) {
        let mut rows: HashMap<Uuid, QsoRow> = rows.into_iter().map(|r| (r.id, r)).collect();
        self.rows.retain(|r| !deleted.contains(&r.id));
        for slot in &mut self.rows {
            if let Some(row) = rows.remove(&slot.id) {
                *slot = row;
            }
        }
        let mut new: Vec<QsoRow> = rows.into_values().collect();
        new.sort_by(|a, b| (&a.qso_time, a.id).cmp(&(&b.qso_time, b.id)));
        self.rows.extend(new);
        if self.selected.is_some_and(|id| deleted.contains(&id)) {
            self.selected = None;
        }
        self.cards_stale = true;
        self.rows_changed();
    }

    /// Dopisuje zapisane QSO do stanu DXCC i dyplomów bez ponownego odczytu logu.
    fn add_worked(&mut self, q: &Qso) {
        self.dxcc.add_qso(q);
        self.awards.add_qso(q);
        let call = q.station.text("station_call");
        if let Some(call) = call {
            self.awards_by_call.entry(call.to_owned()).or_default().add_qso(q);
        }
        if let Ok(vucc) = &mut self.vucc {
            let row = q.into();
            vucc.add(&row);
            if let Some(call) = call {
                self.vucc_by_call.entry(call.to_owned()).or_default().add(&row);
            }
        }
    }

    /// Nowe zestawienie dyplomów. Znak, który zniknął z logu, przestaje być wybrany (D4).
    fn set_worked(&mut self, rows: &[oxilog_core::model::WorkedRow]) {
        (self.awards, self.awards_by_call) = by_call(rows, |r| r.station_call.as_ref(), crate::awards::AwardsState::add_row);
        self.set_my_call(self.my_call.clone());
    }

    /// Własne znaki z QSO logu, alfabetycznie.
    pub fn my_calls(&self) -> impl Iterator<Item = &String> {
        self.awards_by_call.keys()
    }

    pub fn my_call(&self) -> Option<&String> {
        self.my_call.as_ref()
    }

    /// Znak, z którego QSO liczą się dyplomy; spoza logu: wszystkie.
    pub fn set_my_call(&mut self, call: Option<String>) {
        self.my_call = call.filter(|c| self.awards_by_call.contains_key(c));
    }

    /// Dyplomy wybranego znaku.
    pub fn shown_awards(&self) -> &crate::awards::AwardsState {
        self.my_call.as_ref().and_then(|c| self.awards_by_call.get(c)).unwrap_or(&self.awards)
    }

    /// VUCC wybranego znaku; bez danych tego znaku stan pusty, a nie stan wszystkich znaków (D4).
    pub fn shown_vucc(&self) -> Result<&oxilog_core::vucc::VuccState, &str> {
        static EMPTY: std::sync::LazyLock<oxilog_core::vucc::VuccState> = std::sync::LazyLock::new(Default::default);
        let all = self.vucc.as_ref().map_err(String::as_str)?;
        Ok(self.my_call.as_ref().map_or(all, |c| self.vucc_by_call.get(c).unwrap_or(&EMPTY)))
    }

    pub fn rows_changed(&mut self) {
        self.views_dirty = true;
    }

    pub fn operator_options(&self) -> impl Iterator<Item = Option<&str>> {
        self.operators.iter().map(|call| Some(call.as_str())).chain(self.session.allows_no_operator().then_some(None))
    }

    pub fn move_operator_highlight(&mut self, down: bool) -> Option<usize> {
        let len = self.operator_options().count();
        let last = len.checked_sub(1)?;
        // Na krańcach listy wyróżnienie zawija się na drugi koniec.
        let index = match self.highlighted_operator.as_ref().and_then(|selected| {
            self.operator_options().position(|option| option == selected.as_deref())
        }) {
            Some(index) if down => (index + 1) % len,
            Some(index) => (index + len - 1) % len,
            None if down => 0,
            None => last,
        };
        let highlight = self.operator_options().nth(index).map(|call| call.map(str::to_owned));
        self.highlighted_operator = highlight;
        Some(index)
    }

    fn sync_operator_highlight(&mut self) {
        if !self.session.operator_pending()
            || self.highlighted_operator.as_ref().is_some_and(|selected| {
                !self.operator_options().any(|option| option == selected.as_deref())
            })
        {
            self.highlighted_operator = None;
        }
    }

    pub fn upsert_row(&mut self, row: QsoRow) {
        match self.rows.iter_mut().find(|r| r.id == row.id) {
            Some(slot) => *slot = row,
            None => self.rows.push(row),
        }
        self.cards_stale = true;
        self.rows_changed();
    }

    /// Filtr i sortowanie okna z listą QSO; Last QSO ich nie ma.
    pub fn list_mut(&mut self, table: QsoTable) -> Option<(&mut Filter, &mut Sort)> {
        match table {
            QsoTable::Log => Some((&mut self.filter, &mut self.sort)),
            QsoTable::Last => None,
            QsoTable::Award => Some((&mut self.award.filter, &mut self.award.sort)),
        }
    }

    /// Przelicza widoki listy, gdy zmieniły się wiersze, filtr, sortowanie albo znak w New QSO.
    /// Łączności dyplomu tylko przy otwartym oknie (`award_open`).
    pub fn refresh_views(&mut self, award_open: bool) {
        let call = self.entry.call.trim().to_uppercase();
        if self.views_dirty {
            self.view = crate::listview::view(&self.rows, &self.filter, self.sort);
            self.award.view =
                if award_open { crate::listview::view(&self.rows, &self.award.filter, self.award.sort) } else { Vec::new() };
        }
        if self.views_dirty || self.last.0 != call {
            let mut v = crate::listview::last_qso(&self.rows, &call);
            if let Some(profile) = self.contest_profile {
                v.retain(|&index| self.rows[index].profile_id == Some(profile));
            }
            self.last = (call, v);
        }
        self.views_dirty = false;
    }

    pub fn active_profile(&self) -> Option<&QsoProfile> {
        let id = self.session.active_profile()?;
        self.profiles.iter().find(|p| p.id == id)
    }

    /// Pokazuje na karcie Profile QSO profil aktywny, a bez niego pierwszy z listy albo pusty
    /// formularz nowego (reorganize-settings-tabs D5).
    pub fn show_default_profile(&mut self) {
        let active = self.session.active_profile();
        let shown = self.profiles.iter().find(|p| Some(p.id) == active).or(self.profiles.first());
        self.editor = Some(shown.map_or_else(ProfileEditor::new_profile, ProfileEditor::edit));
    }

    pub fn show_profile(&mut self, id: Uuid) {
        if let Some(p) = self.profiles.iter().find(|p| p.id == id) {
            self.editor = Some(ProfileEditor::edit(p));
        }
    }

    /// Wykonane polecenie z karty Profile QSO: zapisany profil zostaje na karcie, a po usunięciu
    /// karta wybiera profil od nowa.
    fn profile_changed(&mut self, done: Request) {
        match done {
            Request::EditProfile { id, name, station, .. } => {
                let Some(p) = self.profiles.iter_mut().find(|p| p.id == id) else { return };
                (p.name, p.station) = (name.trim().to_owned(), station);
                if self.editor.as_ref().is_some_and(|ed| ed.id == Some(id)) {
                    self.show_profile(id);
                }
            }
            Request::DeleteProfile { id, .. } => {
                self.profiles.retain(|p| p.id != id);
                if self.editor.as_ref().is_some_and(|ed| ed.id == Some(id)) {
                    self.editor = None;
                }
            }
            _ => {}
        }
    }

    /// Nowe dane z listy profili dla pokazanego profilu, o ile użytkownik niczego w nim nie zmienił.
    fn refresh_editor(&mut self) {
        let Some(ed) = self.editor.as_mut().filter(|ed| !ed.changed()) else { return };
        let Some(id) = ed.id else { return };
        match self.profiles.iter().find(|p| p.id == id) {
            Some(p) => *ed = ProfileEditor { error: ed.error.take(), ..ProfileEditor::edit(p) },
            None => self.editor = None,
        }
    }

    pub fn profile_name(&self, id: Uuid) -> String {
        self.profiles.iter().find(|p| p.id == id).map(|p| p.name.clone()).unwrap_or_default()
    }
}

/// Ekran startowy (bez otwartego logu).
#[derive(Default)]
pub struct Start {
    pub backend: Option<Backend>,
    pub reason: Option<String>,
}

/// Wynik obsługi odpowiedzi rdzenia, który dotyczy okien (obsługiwany w `App`).
#[derive(Default)]
pub struct Effects {
    pub show_profiles_tab: bool,
    pub close_edit: bool,
    pub opened: bool,
    /// Wyniki okna połączenia z PostgreSQL.
    pub postgres: Vec<crate::app::pg_app::Outcome>,
    pub profile_changes: BTreeMap<Uuid, Option<Uuid>>,
    pub contest_rows: Option<(Uuid, Vec<oxilog_core::contest::ContestQso>)>,
    pub contest_profile_created: Option<Uuid>,
    pub contest_profile_selected: bool,
    /// Inna stacja usunęła aktywny Profil QSO.
    pub profile_deleted: bool,
    /// Wiersze zmieniły się bez działania użytkownika: listy pokazują nadal te same QSO.
    pub keep_scroll: bool,
    pub contest_error: bool,
    /// Zapisano QSO: poprawki własnej grupy przechodzą na następne QSO.
    pub contest_saved: bool,
    /// Zmienił się stan DXCC logu (zestawienie albo zapis QSO): oznaczenia spotów do przeliczenia.
    pub dxcc_changed: bool,
    /// Wyniki kroków działań serwisów, obsługiwane w `App` (add-online-services D8).
    pub service: Vec<crate::services::ServiceEvent>,
    /// Wyniki poleceń synchronizacji logów (add-log-sync-network).
    pub sync: Vec<(crate::app::sync_app::Job, Result<Reply, Error>)>,
    /// Wynik oznaczenia kart: liczba QSO albo błąd dla Dziennika i dla okna (add-qsl-label-printing D6).
    pub cards_marked: Option<Result<u64, (String, String)>>,
}

/// Wiersze raportu potwierdzeń: import z pliku i pobranie z serwisu (ten sam raport).
fn qsl_report_lines(r: &oxilog_core::qsl::ImportReport) -> Vec<String> {
    let mut lines = vec![
        tr!("report-qsl-records", count = r.records),
        tr!("report-qsl-confirmed", count = r.confirmed),
        tr!("report-qsl-already", count = r.already),
    ];
    if r.not_confirmations > 0 {
        lines.push(tr!("report-qsl-not-confirmations", count = r.not_confirmations));
    }
    // Tylko LoTW podaje dane korespondenta.
    if let Some(count) = r.details_changed {
        lines.push(tr!("report-qsl-details", count = count));
    }
    lines.push(tr!("report-qsl-unmatched", count = r.unmatched.len()));
    lines
}

/// Raport z importu próśb o karty (add-clublog-oqrs-bureau D6).
fn card_request_lines(r: &oxilog_core::qsl::CardRequestReport) -> Vec<String> {
    vec![
        tr!("report-requests-station", call = r.station.as_str()),
        tr!("report-qsl-records", count = r.records),
        tr!("report-requests-queued", count = r.queued),
        tr!("report-requests-route", count = r.route_filled),
        tr!("report-requests-unchanged", count = r.unchanged),
        tr!("report-requests-skipped", count = r.skipped),
        tr!("report-requests-unmatched", count = r.unmatched.len()),
    ]
}

/// Rekordy bez pasującego QSO jako problematyczne wpisy (add-import-problems-window D2).
pub(crate) fn qsl_problems(unmatched: &[oxilog_core::qsl::Unmatched]) -> Vec<oxilog_core::adif::Problem> {
    let comment = |u: &oxilog_core::qsl::Unmatched| tr!("qsl-problem-unmatched", number = u.record, qso = u.description.as_str());
    unmatched.iter().map(|u| oxilog_core::adif::Problem { comment: comment(u), record: u.fields.clone() }).collect()
}

/// Dane logu i komunikacja z rdzeniem.
pub struct Core {
    pub svc: oxilog_core::Service,
    pending: HashMap<RequestId, Kind>,
    pub log: Option<OpenLog>,
    pub start: Start,
    pub status: Option<(String, bool)>,
    pub last_log: Option<std::path::PathBuf>,
    /// Ustawienie okna DXCC „licz eQSL” (kopia z ustawień programu).
    pub count_eqsl: bool,
}

impl Core {
    /// Po zapisie potwierdzeń (z pliku i z serwisu): nadpisane dane i niezgodne lokatory w
    /// Dzienniku, nowe zestawienie DXCC i dyplomów, a po zmianie potwierdzeń albo danych korespondenta także lista QSO.
    fn confirmations_applied(&mut self, r: &oxilog_core::qsl::ImportReport) {
        crate::services::log(&crate::services::confirmation_warnings(r));
        if r.confirmed > 0 || r.details_changed.is_some_and(|n| n > 0) {
            self.send(Request::ListQsoRows, Kind::Load);
        }
        self.reload_worked();
    }

    pub fn new(svc: oxilog_core::Service) -> Self {
        Self { svc, pending: HashMap::new(), log: None, start: Start::default(), status: None, last_log: None, count_eqsl: false }
    }

    pub fn send(&mut self, req: Request, kind: Kind) {
        let id = self.svc.send(req);
        self.pending.insert(id, kind);
    }

    pub fn qso_save_pending(&self) -> bool {
        self.pending.values().any(|kind| matches!(kind, Kind::QsoSaved { .. }))
    }

    pub fn log_change_pending(&self) -> bool {
        self.pending.values().any(|kind| matches!(kind, Kind::Open | Kind::Close | Kind::PgOpen(_)))
    }

    pub fn operator_choice_pending(&self) -> bool {
        self.pending.values().any(|kind| matches!(kind, Kind::OperatorChosen))
    }

    /// Liczba poleceń rdzenia bez wyniku.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    pub fn profile_restore_pending(&self) -> bool {
        self.pending.values().any(|kind| matches!(kind, Kind::RestoreProfile))
    }

    /// Informacja na pasku stanu, także jako wpis INFO w dzienniku (add-app-log D4).
    pub fn info(&mut self, msg: impl Into<String>) {
        let msg = msg.into();
        crate::applog::info("app", msg.clone());
        self.status = Some((msg, false));
    }

    /// Błąd na pasku stanu, także jako wpis ERROR w dzienniku (add-app-log D4).
    pub fn error(&mut self, msg: impl Into<String>) {
        let msg = msg.into();
        crate::applog::error("app", msg.clone());
        self.status = Some((msg, true));
    }

    /// Nowe zestawienie DXCC i dyplomów oraz dane VUCC. Rdzeń wykonuje polecenia po kolei, więc
    /// odczyt widzi zmiany wysłane przed nim, także nadpisania pól stacji.
    fn reload_worked(&mut self) {
        self.send(Request::WorkedSummary, Kind::Load);
        if let Some(log) = &self.log {
            let id = log.info.log_id;
            self.send(Request::VuccRows, Kind::Vucc(id));
        }
    }

    pub fn reload(&mut self) {
        self.send(Request::ListProfiles, Kind::LoadProfiles);
        self.send(Request::ListQsoRows, Kind::Load);
        self.send(Request::KnownOperators, Kind::Load);
        self.send(Request::GetSession, Kind::Session);
        self.reload_worked();
    }

    /// Dane zmienione przez synchronizację: nowe QSO albo Profile QSO.
    pub fn sync_changed(&mut self, qsos: bool, profiles: bool) {
        if self.log.is_none() {
            return;
        }
        if profiles {
            self.send(Request::ListProfiles, Kind::LoadProfiles);
        }
        if qsos {
            self.send(Request::ListQsoRows, Kind::Load);
            self.reload_worked();
        }
    }

    /// Odbiera wszystkie gotowe wyniki z rdzenia.
    pub fn poll(&mut self, fx: &mut Effects) {
        while let Some((id, result)) = self.svc.try_recv() {
            let kind = self.pending.remove(&id);
            if let Some(Kind::Sync(job)) = kind {
                fx.sync.push((job, result));
                continue;
            }
            match result {
                Ok(reply) => self.on_reply(kind, reply, fx),
                Err(err) => self.on_error(kind, err, fx),
            }
        }
    }

    fn on_reply(&mut self, kind: Option<Kind>, reply: Reply, fx: &mut Effects) {
        match reply {
            Reply::Duplicate(duplicate) => {
                if let (Some(Kind::Duplicate(log_id, profile, call, band, mode)), Some(log)) = (kind, &mut self.log)
                    && log.info.log_id == log_id
                    && log.session.active_profile() == Some(profile)
                    && log.entry.call == call && log.entry.band == band && log.entry.mode == mode
                {
                    log.entry.duplicate = duplicate;
                }
            }
            Reply::Opened { info, session, offline } => {
                if let Some(old) = &self.log {
                    crate::app::pg_app::log_closed(&old.info.location);
                }
                if !offline {
                    crate::app::pg_app::log_opened(&info.location);
                }
                if let Some(file) = info.location.file() {
                    self.last_log = Some(file.into());
                }
                if let Some(Kind::PgOpen(c)) = kind {
                    fx.postgres.push(crate::app::pg_app::Outcome::Opened(c));
                }
                self.start.reason = None;
                let path = info.location.to_string();
                self.info(tr!("msg-log-opened", path = path));
                self.log = Some(OpenLog { offline, ..OpenLog::new(info, session) });
                fx.opened = true;
                self.reload();
            }
            Reply::PostgresProbed(state) => {
                if let Some(Kind::PgCheck(c)) = kind {
                    fx.postgres.push(crate::app::pg_app::Outcome::Checked(c, Ok(state)));
                }
            }
            Reply::Event(event) => self.on_event(event, fx),
            Reply::Reconnecting => {}
            Reply::Closed => {
                if let Some(old) = self.log.take() {
                    crate::app::pg_app::log_closed(&old.info.location);
                }
                self.info(tr!("msg-log-closed"));
            }
            Reply::Profiles(p) => {
                if let Some(log) = &mut self.log {
                    log.profiles = p;
                    log.profiles_loaded = true;
                    log.refresh_editor();
                }
            }
            Reply::Qsos(rows) => {
                if let Some(Kind::CabrilloRows(token)) = kind
                    && let Some(dialog) = self.log.as_mut().and_then(|l| l.cabrillo.as_mut())
                    && dialog.token == token {
                    dialog.rows = Some(rows);
                }
            }
            Reply::Rows(rows) => {
                if let Some(log) = &mut self.log {
                    log.rows = rows;
                    fx.keep_scroll = true;
                    log.cards_stale = true;
                    log.rows_changed();
                }
            }
            Reply::Row(row) => {
                if let Some(log) = &mut self.log {
                    log.upsert_row(row);
                }
            }
            Reply::Operators(o) => {
                if let Some(log) = &mut self.log {
                    log.operators = o;
                    log.sync_operator_highlight();
                }
            }
            Reply::LoggedAdif(Some(saved)) => {
                let q = saved.qso;
                self.info(tr!("msg-wsjtx-saved", call = q.call.as_str()));
                // Pola stacji z WSJT-X różne od profilu: ostrzeżenie w dzienniku, nie na pasku
                // stanu (wsjtx-inherit-profile-fields D5, enforce-qso-profile-fields).
                let profile = self.log.as_ref().and_then(|l| l.profiles.iter().find(|p| Some(p.id) == q.profile_id));
                if let Some(text) = crate::wsjtx::override_warning(&q, profile, &saved.kept_profile) {
                    crate::applog::warn("wsjtx", text);
                }
                if let Some(log) = &mut self.log {
                    // Kolejne dekody korzystają już z odświeżonego stanu DXCC (D4).
                    log.add_worked(&q);
                    fx.dxcc_changed = true;
                }
                self.send(Request::QsoRow { id: q.id }, Kind::Row);
            }
            Reply::LoggedAdif(None) => self.info(tr!("msg-wsjtx-duplicate")),
            Reply::Worked(rows) => {
                if let Some(log) = &mut self.log {
                    log.set_worked(&rows);
                    log.dxcc = crate::dxcc_state::DxccState::from_rows(rows, self.count_eqsl);
                    fx.dxcc_changed = true;
                }
            }
            Reply::Vucc(rows) => {
                if let (Some(Kind::Vucc(log_id)), Some(log)) = (kind, &mut self.log)
                    && log.info.log_id == log_id
                {
                    let (all, calls) = by_call(&rows, |r| r.station_call.as_ref(), oxilog_core::vucc::VuccState::add);
                    (log.vucc, log.vucc_by_call) = (Ok(all), calls);
                }
            }
            Reply::Imported(r) => {
                self.info(tr!("msg-qsl-import-done", count = r.confirmed));
                self.confirmations_applied(&r);
                if let Some(log) = &mut self.log {
                    log.show_report(tr!("report-qsl-title"), qsl_report_lines(&r), qsl_problems(&r.unmatched));
                }
            }
            Reply::CardRequests(r) => {
                crate::applog::debug(
                    "app",
                    format!(
                        "Club Log OQRS file: station {}, {} record(s), {} queued, {} route filled, {} unchanged, {} skipped, {} unmatched",
                        r.station, r.records, r.queued, r.route_filled, r.unchanged, r.skipped, r.unmatched.len()
                    ),
                );
                self.info(tr!("msg-requests-done", count = r.queued));
                if r.queued + r.route_filled > 0 {
                    self.send(Request::ListQsoRows, Kind::Load);
                }
                if let Some(log) = &mut self.log {
                    log.cards_stale = true;
                    log.show_report(tr!("report-requests-title"), card_request_lines(&r), qsl_problems(&r.unmatched));
                }
            }
            Reply::CardOrders(r) => fx.service.push(crate::services::ServiceEvent::Orders(r)),
            Reply::QueuedCards(cards) => {
                if let (Some(Kind::QueuedCards(log_id)), Some(log)) = (kind, &mut self.log)
                    && log.info.log_id == log_id
                {
                    log.cards = Some(crate::qsl_labels::groups(&cards));
                }
            }
            Reply::PendingUploads { key, pending } => {
                if let Some(id) = crate::services::ServiceId::from_key(&key) {
                    fx.service.push(crate::services::ServiceEvent::Pending(id, pending));
                }
            }
            Reply::LastDownload { key, last } => {
                if let Some(id) = crate::services::ServiceId::from_key(&key) {
                    fx.service.push(crate::services::ServiceEvent::LastDownload(id, last));
                }
            }
            Reply::Downloaded { key, report } => {
                self.confirmations_applied(&report);
                if let Some(id) = crate::services::ServiceId::from_key(&key) {
                    if let Some(log) = &mut self.log {
                        log.show_report(tr!("report-download-title", service = id.name()), qsl_report_lines(&report), qsl_problems(&report.unmatched));
                    }
                    fx.service.push(crate::services::ServiceEvent::Downloaded(id, report));
                }
            }
            Reply::AdifImported(r) => {
                crate::adif_app::log_import(&r);
                self.info(tr!("msg-adif-imported", count = r.imported));
                if r.profiles_created > 0 {
                    self.send(Request::ListProfiles, Kind::LoadProfiles);
                }
                if r.imported > 0 {
                    self.send(Request::ListQsoRows, Kind::Load);
                    self.reload_worked();
                }
                use crate::adif_app::{ImportStage, problems, report_lines};
                if let Some(import) = self.log.as_mut().and_then(|l| l.adif_import.as_mut())
                    && let ImportStage::Running { adif, .. } = &import.stage
                {
                    import.stage = ImportStage::Done { lines: report_lines(&r), problems: problems(&r, adif).into() };
                }
            }
            Reply::SotaExported { path, report } => {
                if let Some(log) = &mut self.log {
                    log.sota_export = None;
                }
                let (entries, status) = crate::sota_app::messages(&path, &report);
                for (level, text) in entries {
                    crate::applog::add(level, crate::sota_app::SOURCE, text);
                }
                self.status = Some(status);
            }
            Reply::AdifExported { path, count } => {
                if let Some(log) = &mut self.log {
                    log.adif_export = None;
                }
                self.info(tr!("msg-adif-exported", count = count, path = path.display().to_string()));
            }
            Reply::DxccRecalc(r) => {
                self.info(tr!("msg-dxcc-recalc-done"));
                // Kraj, kontynent i strefy są w kolumnach listy (add-qso-table-columns D2).
                self.send(Request::ListQsoRows, Kind::Load);
                self.reload_worked();
                if let Some(log) = &mut self.log {
                    log.show_report(
                        tr!("report-dxcc-title"),
                        vec![
                            tr!("report-dxcc-filled", count = r.filled),
                            tr!("report-dxcc-unassigned", count = r.unassigned),
                        ],
                        Vec::new(),
                    );
                }
            }
            Reply::ContestQsos { profile, rows } => fx.contest_rows = Some((profile, rows)),
            Reply::Session(s) => {
                fx.contest_profile_selected = matches!(kind, Some(Kind::ContestProfileSelected));
                if let Some(log) = &mut self.log {
                    if log.session.active_profile() != s.active_profile() {
                        fx.profile_changes.insert(log.info.log_id, s.active_profile());
                        let name = s.active_profile().and_then(|id| log.profiles.iter().find(|p| p.id == id)).map(|p| p.name.clone());
                        crate::applog::info("session", match name {
                            Some(name) => format!("Active QSO Profile: \"{name}\""),
                            None => "No active QSO Profile".to_owned(),
                        });
                    }
                    if matches!(kind, Some(Kind::OperatorChosen)) || (log.session.operator() != s.operator() && !s.operator_pending()) {
                        crate::applog::info("session", match s.operator() {
                            Some(op) => format!("Session operator: {op}"),
                            None => "Session operator: no operator".to_owned(),
                        });
                    }
                    if s.operator_pending() && !log.session.operator_pending() {
                        log.focus_operator = true;
                    }
                    if !s.operator_pending() && log.session.operator_pending() {
                        log.new_operator.clear();
                    }
                    log.session = s;
                    log.sync_operator_highlight();
                }
            }
            Reply::Profile(p) => {
                if matches!(kind, Some(Kind::ContestProfileCreated)) {
                    fx.contest_profile_created = Some(p.id);
                    if let Some(log) = &mut self.log {
                        log.profiles.push(p);
                    }
                    return;
                }
                if let Some(log) = &mut self.log
                    && matches!(kind, Some(Kind::ProfileCreated))
                {
                    log.editor = Some(ProfileEditor::edit(&p));
                    let id = p.id;
                    log.profiles.push(p);
                    if log.session.active_profile().is_none() {
                        self.send(Request::SetActiveProfile { id }, Kind::Session);
                    }
                }
                self.send(Request::ListProfiles, Kind::LoadProfiles);
            }
            Reply::Qso(q) => self.on_qso(kind, q, fx),
            Reply::QsoEdited(r) => {
                if r.clublog_modified {
                    // add-online-services 3.2: QSO wysłane do Club Log zmienione po wysłaniu.
                    let time = r.qso.qso_time.get(..16).unwrap_or(&r.qso.qso_time).replace('T', " ");
                    crate::applog::info("app", format!("QSO with {} at {time} UTC was changed after upload to Club Log", r.qso.call));
                }
                self.on_qso(kind, r.qso, fx)
            }
            Reply::QsoDeleted(id) => {
                if let Some(log) = &mut self.log {
                    log.rows.retain(|row| row.id != id);
                    log.cards_stale = true;
                    log.rows_changed();
                    if log.selected == Some(id) {
                        log.selected = None;
                    }
                    if log.edit.as_ref().is_some_and(|edit| edit.id == id) {
                        log.edit = None;
                        fx.close_edit = true;
                    }
                    self.reload_worked();
                    fx.dxcc_changed = true;
                }
                self.info(tr!("msg-qso-deleted"));
            }
            Reply::ProfileEdited(e) => {
                if e.clublog_modified > 0 {
                    // add-clublog-upload D7: wpis tylko do Dziennika, po angielsku.
                    crate::applog::info(
                        "app",
                        format!(
                            "Club Log: {} QSO(s) marked as modified after the station callsign changed in QSO Profile \"{}\"",
                            e.clublog_modified, e.name
                        ),
                    );
                }
                self.on_reply(kind, Reply::Count(e.affected), fx)
            }
            Reply::Count(n) => match kind {
                Some(Kind::CardsMarked) => {
                    fx.cards_marked = Some(Ok(n));
                    if let Some(log) = &mut self.log {
                        log.cards_stale = true;
                    }
                }
                Some(Kind::DeleteCount(id)) => {
                    if let Some(d) = self.log.as_mut().and_then(|l| l.delete.as_mut()).filter(|d| d.id == id) {
                        d.qso_count = Some(n);
                    }
                }
                Some(Kind::Confirmable(req)) => {
                    let msg = match &*req {
                        Request::EditProfile { .. } => tr!("msg-profile-saved", count = n),
                        Request::RestoreProfileData { .. } => tr!("msg-profile-restored", count = n),
                        Request::DeleteProfile { mode: DeleteMode::WithQsos, .. } => {
                            tr!("msg-profile-deleted-with-qsos", count = n)
                        }
                        Request::DeleteProfile { .. } => tr!("msg-profile-deleted-keep-qsos", count = n),
                        _ => String::new(),
                    };
                    if let Some(log) = &mut self.log {
                        log.delete = None;
                        log.profile_changed(*req);
                    }
                    self.info(msg);
                    self.reload();
                }
                _ => {}
            },
            // Obsługiwane przez `Kind::Sync` w `poll`.
            Reply::SyncSnapshot { .. } | Reply::SyncImported(_) | Reply::ProfilesReceived(_) => {}
        }
    }

    /// Zdarzenie w logu PostgreSQL, o które program nie prosił (add-postgres-sync D2, D8).
    pub(crate) fn on_event(&mut self, event: StoreEvent, fx: &mut Effects) {
        let Some(log) = &mut self.log else { return };
        crate::app::pg_app::log_event(&log.info.location, &event);
        match event {
            StoreEvent::Offline(_) => {
                log.offline = true;
                log.reconnect_error = None;
            }
            StoreEvent::Online => {
                log.offline = false;
                log.reconnecting = false;
                self.reload();
            }
            StoreEvent::ReconnectFailed(e) => {
                let asked = std::mem::take(&mut log.reconnecting);
                let text = crate::i18n::core_error(&e);
                // Brak sieci pokazuje już pasek stanu; błąd do naprawienia raz, a nie co 10 s.
                let new = log.reconnect_error.as_ref() != Some(&text) && !matches!(*e, Error::ConnectionLost(_));
                if asked || new {
                    log.reconnect_error = Some(text.clone());
                    self.status = Some((text, true));
                }
            }
            StoreEvent::Pending(list) => {
                log.buffer = list.into_iter().map(|p| (p.id, p)).collect();
            }
            StoreEvent::Changed { rows, deleted, profiles, operators } => {
                if !rows.is_empty() || !deleted.is_empty() {
                    log.apply_changes(rows, &deleted);
                    fx.keep_scroll = true;
                    self.reload_worked();
                }
                if profiles {
                    self.send(Request::ListProfiles, Kind::LoadProfiles);
                }
                if operators {
                    self.send(Request::KnownOperators, Kind::Load);
                }
            }
            StoreEvent::Reload(_) => self.reload(),
            StoreEvent::ActiveProfileDeleted(id) => {
                let name = log.profile_name(id);
                crate::applog::warn("session", format!("Active QSO Profile \"{name}\" was deleted by another station"));
                self.status = Some((tr!("msg-active-profile-deleted", name = name), true));
                fx.profile_deleted = true;
            }
            StoreEvent::ProfileRestored(name) => self.status = Some((tr!("msg-profile-recreated", name = name), true)),
            StoreEvent::Connection(_)
            | StoreEvent::Buffered { .. }
            | StoreEvent::Uploaded { .. }
            | StoreEvent::Rejected { .. }
            | StoreEvent::CopyFailed(_) => {}
        }
    }

    fn on_qso(&mut self, kind: Option<Kind>, q: Qso, fx: &mut Effects) {
        let Some(log) = &mut self.log else { return };
        let id = q.id;
        match kind {
            Some(Kind::QsoSaved { manual_time }) => {
                if manual_time {
                    crate::applog::info("app", format!("QSO with {} saved with manual time {}", q.call, q.qso_time));
                }
                log.add_worked(&q);
                fx.dxcc_changed = true;
                log.entry.clear_contact();
                log.contest_rcvd = None;
                log.contest_sent.remove("serial");
                fx.contest_saved = true;
                log.selected = Some(id);
                log.last_saved = Some(q);
                self.send(Request::QsoRow { id }, Kind::Row);
            }
            Some(Kind::EditLoaded) => {
                if let Some(edit) = log.edit.as_mut().filter(|e| e.id == id) {
                    edit.load(q);
                }
            }
            Some(Kind::EditSaved) => {
                if let Some(old) = log.edit.as_ref().filter(|e| e.id == id).and_then(|e| e.qso.as_ref())
                    && let Some(text) = solar_change_text(old, &q)
                {
                    crate::applog::info("app", text);
                }
                let pending = log.edit.as_mut().filter(|e| e.id == id).map(|e| std::mem::take(&mut e.pending));
                log.edit = None;
                fx.close_edit = true;
                for req in pending.unwrap_or_default() {
                    self.send(req, Kind::EditOverride);
                }
                self.send(Request::QsoRow { id }, Kind::Row);
                self.reload_worked();
                self.info(tr!("msg-qso-edited", call = q.call.as_str()));
            }
            _ => self.send(Request::QsoRow { id }, Kind::Row),
        }
    }

    pub(crate) fn on_error(&mut self, kind: Option<Kind>, err: Error, fx: &mut Effects) {
        if matches!(kind, Some(Kind::LoadProfiles)) && let Some(log) = &mut self.log {
            log.profiles_loaded = true;
        }
        if let Some(Kind::Vucc(log_id)) = kind {
            // Błąd odczytu zamkniętego już logu nic nie mówi o otwartym.
            if let Some(log) = self.log.as_mut().filter(|l| l.info.log_id == log_id) {
                crate::applog::error("app", format!("VUCC: failed to read the log: {err}"));
                log.vucc = Err(crate::i18n::core_error(&err));
            }
            return;
        }
        if let Some(Kind::QsoDeleted(id)) = kind.as_ref()
            && let Some(edit) = self.log.as_mut().and_then(|log| log.edit.as_mut()).filter(|edit| edit.id == *id)
        {
            edit.deleting = false;
            edit.error = Some(crate::i18n::core_error(&err));
            return;
        }
        if let Some(Kind::PgCheck(c)) = kind {
            fx.postgres.push(crate::app::pg_app::Outcome::Checked(c, Err(crate::i18n::core_error(&err))));
            return;
        }
        if matches!(kind, Some(Kind::PgOpen(_))) {
            fx.postgres.push(crate::app::pg_app::Outcome::Failed(crate::i18n::core_error(&err)));
        }
        if matches!(kind, Some(Kind::ContestProfileCreated | Kind::ContestProfileSelected)) {
            fx.contest_error = true;
        }
        if matches!(kind, Some(Kind::CardsMarked)) {
            fx.cards_marked = Some(Err((err.to_string(), crate::i18n::core_error(&err))));
            return;
        }
        if let Some(Kind::Service(id)) = kind {
            fx.service.push(crate::services::ServiceEvent::Failed(id, crate::i18n::core_error(&err)));
            return;
        }

        if let (Error::NeedsConfirmation { affected }, Some(Kind::Confirmable(req))) = (&err, &kind) {
            let affected = *affected;
            let Some(log) = &mut self.log else { return };
            let mut request = (**req).clone();
            let message = match &mut request {
                Request::EditProfile { id, confirm, .. } => {
                    *confirm = Confirm::Yes { affected };
                    tr!("confirm-edit-profile", name = log.profile_name(*id), count = affected)
                }
                Request::RestoreProfileData { id, confirm } => {
                    *confirm = Confirm::Yes { affected };
                    tr!("confirm-restore", name = log.profile_name(*id), count = affected)
                }
                Request::DeleteProfile { id, confirm, .. } => {
                    *confirm = Confirm::Yes { affected };
                    tr!("confirm-delete-with-qsos", name = log.profile_name(*id), count = affected)
                }
                _ => return,
            };
            log.confirm = Some(ConfirmDialog { message, request });
            return;
        }
        if matches!(err, Error::NoActiveProfile) {
            fx.show_profiles_tab = true;
        }
        if let Some(log) = &mut self.log
            && matches!(kind, Some(Kind::QsoSaved { .. }))
        {
            log.entry.focus_call = true;
            if let Error::Validation { kind: oxilog_core::error::Invalid::InFuture, .. } = &err
                && let Some(manual) = &mut log.entry.manual_time
            {
                let today = &oxilog_core::time::now_utc()[..10];
                manual.bad = Some(if manual.date.trim() > today { TimeField::Date } else { TimeField::Time });
            }
        }
        let mut msg = crate::i18n::core_error(&err);
        if matches!(kind, Some(Kind::SotaExport)) {
            if let Some(log) = &mut self.log {
                log.sota_export = None;
            }
            let msg = tr!("sota-io", error = msg.as_str());
            crate::applog::error(crate::sota_app::SOURCE, msg.clone());
            self.status = Some((msg, true));
            return;
        }
        if matches!(kind, Some(Kind::WsjtxSaved)) {
            msg = tr!("wsjtx-save-failed", error = msg.as_str());
        }
        if let Some(log) = &mut self.log {
            match kind {
                Some(Kind::AdifImport) => {
                    use crate::adif_app::{ImportStage, failed_problems};
                    if let Some(import) = &mut log.adif_import {
                        let problems = match &import.stage {
                            ImportStage::Running { adif, .. } => failed_problems(&err, adif),
                            _ => Vec::new(),
                        };
                        import.stage = ImportStage::Failed { error: tr!("adif-import-failed", error = msg.as_str()), problems: problems.into() };
                    }
                }
                Some(Kind::CabrilloRows(token)) => {
                    if let Some(dialog) = &mut log.cabrillo && dialog.token == token {
                        dialog.error = Some(msg.clone());
                    }
                }
                Some(Kind::AdifExport) => log.adif_export = None,
                _ => {}
            }
        }
        if matches!(kind, Some(Kind::Open)) && self.log.is_none() {
            self.start.reason = Some(tr!("start-open-failed", error = msg.as_str()));
        }
        if matches!(kind, Some(Kind::EditSaved) | Some(Kind::EditOverride) | Some(Kind::EditLoaded))
            && let Some(edit) = self.log.as_mut().and_then(|l| l.edit.as_mut())
        {
            edit.error = Some(msg.clone());
        }
        if let Some(editor) = self.log.as_mut().and_then(|l| l.editor.as_mut())
            && match &kind {
                Some(Kind::ProfileCreated) => true,
                Some(Kind::Confirmable(r)) => matches!(**r, Request::EditProfile { .. }),
                _ => false,
            }
        {
            editor.error = Some(msg.clone());
        }
        self.error(msg);
    }
}

#[cfg(test)]
impl Core {
    pub fn pending_operator_choices(&self) -> usize {
        self.pending.values().filter(|kind| matches!(kind, Kind::OperatorChosen)).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// remove-qso-country D3: nazwa nadąża za numerem; kraj skreślony (81) jest spoza listy.
    #[test]
    fn nazwa_kraju_przy_numerze_dxcc() {
        let cty = oxilog_core::dxcc::CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap();
        let entity = |dxcc: &str| DxccForm { dxcc: dxcc.into(), ..Default::default() }.entity(Some(&cty));
        assert_eq!(entity("230"), Some(DxccEntity::Name("Fed. Rep. of Germany")));
        assert_eq!(entity(" 291 "), Some(DxccEntity::Name("United States")));
        assert_eq!(entity("24"), Some(DxccEntity::Name("Bouvet")));
        assert_eq!(entity("81"), Some(DxccEntity::NotOnList));
        for bad in ["", "1000", "DL"] {
            assert_eq!(entity(bad), None, "{bad:?}");
        }
        for dxcc in ["230", "81"] {
            assert_eq!(DxccForm { dxcc: dxcc.into(), ..Default::default() }.entity(None), None, "bez listy krajów");
        }
        // accept-dxcc-zero, „Numer 0”: opis także bez listy krajów; zero trafia do zapisu.
        let zero = DxccForm { dxcc: "0".into(), ..Default::default() };
        assert_eq!((zero.entity(None), zero.entity(Some(&cty))), (Some(DxccEntity::Outside), Some(DxccEntity::Outside)));
        assert_eq!(zero.to_fields().unwrap().dxcc, Some(0));
        assert_eq!(DxccForm::from_fields(&zero.to_fields().unwrap()).dxcc, "0");
        // Numer spoza listy nie blokuje zapisu.
        assert_eq!(DxccForm { dxcc: "81".into(), ..Default::default() }.to_fields().unwrap().dxcc, Some(81));
    }

    /// add-vucc-award D7: dane VUCC tylko dla otwartego logu; błąd odczytu jako ERROR w Dzienniku
    /// i komunikat zamiast liczb, do następnego udanego odczytu.
    #[test]
    fn odczyt_vucc() {
        use oxilog_core::vucc::VuccRow;
        let id = Uuid::now_v7();
        let info = LogInfo { log_id: id, backend: Backend::Sqlite, created_at: String::new(), location: oxilog_core::LogLocation::Memory };
        let mut core = Core::new(oxilog_core::Service::start(|| {}).unwrap());
        let mut fx = Effects::default();
        let rows = || {
            let row = VuccRow { qso_time: "2026-12-01T10:00:00Z".into(), band: Some("2M".into()), grid: Some("JO90".into()), ..Default::default() };
            Reply::Vucc(vec![row])
        };
        let reason = format!("test {id}");
        let logged = || {
            let text = format!("VUCC: failed to read the log: corrupt log data: {reason}");
            crate::applog::with(|l| l.shown(crate::applog::Level::Debug).filter(|e| e.level == crate::applog::Level::Error && e.text == text).count())
        };
        // Zamknięty log: odpowiedź i błąd są pomijane.
        core.on_reply(Some(Kind::Vucc(id)), rows(), &mut fx);
        core.on_error(Some(Kind::Vucc(id)), Error::Corrupt(reason.clone()), &mut fx);
        assert!(core.log.is_none() && core.status.is_none() && logged() == 0);
        // Otwarty inny log.
        core.log = Some(OpenLog::new(info, Session::start(false)));
        core.on_reply(Some(Kind::Vucc(Uuid::now_v7())), rows(), &mut fx);
        core.on_error(Some(Kind::Vucc(Uuid::now_v7())), Error::Corrupt(reason.clone()), &mut fx);
        assert_eq!((core.log.as_ref().unwrap().vucc.clone(), logged()), (Ok(Default::default()), 0));
        core.on_reply(Some(Kind::Vucc(id)), rows(), &mut fx);
        assert_eq!(core.log.as_ref().unwrap().vucc.as_ref().unwrap().worked_total(), 1);
        core.on_error(Some(Kind::Vucc(id)), Error::Corrupt(reason.clone()), &mut fx);
        assert!(core.log.as_ref().unwrap().vucc.as_ref().is_err_and(|e| e.contains(&reason)));
        assert_eq!(logged(), 1);
        core.on_reply(Some(Kind::Vucc(id)), rows(), &mut fx);
        assert!(core.log.as_ref().unwrap().vucc.is_ok());
    }

    #[test]
    fn operator_highlight_follows_visible_options() {
        let mut log = OpenLog::new(
            LogInfo { log_id: Uuid::nil(), backend: Backend::Sqlite, created_at: String::new(), location: oxilog_core::LogLocation::Memory },
            Session::start(false),
        );
        log.session.request_operator_change();
        log.operators = vec!["SP9ABC".into(), "SP9DEF".into()];
        assert_eq!(log.move_operator_highlight(true), Some(0));
        // ↑ na pierwszej pozycji: ostatnia, czyli „brak operatora”.
        assert_eq!(log.move_operator_highlight(false), Some(2));
        assert_eq!(log.highlighted_operator, Some(None));
        // ↓ na „brak operatora”: pierwszy znak, a ↑ wraca na „brak operatora”.
        assert_eq!(log.move_operator_highlight(true), Some(0));
        assert_eq!(log.highlighted_operator, Some(Some("SP9ABC".into())));
        assert_eq!(log.move_operator_highlight(false), Some(2));
        assert_eq!(log.move_operator_highlight(true), Some(0));
        assert_eq!(log.move_operator_highlight(true), Some(1));
        assert_eq!(log.move_operator_highlight(true), Some(2));
        log.highlighted_operator = None;
        assert_eq!(log.move_operator_highlight(false), Some(2));
        assert_eq!(log.move_operator_highlight(false), Some(1));

        log.operators.reverse();
        log.sync_operator_highlight();
        assert_eq!(log.highlighted_operator, Some(Some("SP9DEF".into())));
        log.operators.remove(0);
        log.sync_operator_highlight();
        assert_eq!(log.highlighted_operator, None);

        log.move_operator_highlight(true);
        log.session = Session::start(false);
        log.sync_operator_highlight();
        assert_eq!(log.highlighted_operator, None);

        log.operators.clear();
        log.session = Session::start(true);
        assert_eq!(log.move_operator_highlight(true), None);
        assert_eq!(log.move_operator_highlight(false), None);

        // Multi-op (bez „brak operatora”): zawijanie między znakami.
        log.operators = vec!["SP9ABC".into(), "SP9DEF".into()];
        assert_eq!(log.move_operator_highlight(false), Some(1));
        assert_eq!(log.move_operator_highlight(true), Some(0));
        assert_eq!(log.move_operator_highlight(false), Some(1));
        assert_eq!(log.highlighted_operator, Some(Some("SP9DEF".into())));
        // Jedna pozycja: zostaje na niej w obu kierunkach.
        log.operators = vec!["SP9ABC".into()];
        log.highlighted_operator = None;
        for down in [true, true, false, false] {
            assert_eq!(log.move_operator_highlight(down), Some(0));
        }
    }

    #[test]
    fn polecenia_adif_w_menu_log_wymagaja_logu() {
        for (cmd, key) in [(Command::ImportAdif, "menu-import-adif"), (Command::ExportAdif, "menu-export-adif")] {
            assert!(cmd.needs_log(), "{cmd:?}");
            assert!(Command::LOG_MENU.contains(&(cmd, key)), "{cmd:?} w menu Log");
        }
        assert!(!Command::NewLog.needs_log() && !Command::OpenLog.needs_log());
    }

    #[test]
    fn pasmo_z_wpisanej_czestotliwosci() {
        let mut e = Entry::default();
        e.set_freq("7012,5".into());
        assert_eq!((e.freq_khz.as_str(), e.band.as_str()), ("7012,5", "40M"));
        // Inne pasmo niż wpisane: pasmo się zmienia.
        e.band = "20M".into();
        e.set_freq("3525".into());
        assert_eq!(e.band, "80M");
        // Poza pasmami i niepełny wpis: pasmo bez zmian.
        e.set_freq("10000".into());
        assert_eq!(e.band, "80M");
        e.set_freq("".into());
        assert_eq!((e.freq_khz.as_str(), e.band.as_str()), ("", "80M"));
        // Wpisywanie cyfra po cyfrze: „1”, „14”, … „14025” kończy na 20M.
        let mut e = Entry::default();
        for t in ["1", "14", "140", "1402", "14025"] {
            e.set_freq(t.into());
        }
        assert_eq!(e.band, "20M");
    }

    #[test]
    fn podazanie_za_radiem() {
        use crate::rig::RigState;
        let st = |hz: i64, m: &str| RigState { freq_hz: hz, mode: m.into() };
        let mut e = Entry::default();
        let mut last: Option<RigState> = None;
        let mut rig = |e: &mut Entry, s: RigState| {
            e.follow_rig(last.as_ref(), &s);
            last = Some(s);
        };
        // Pierwszy odczyt ustawia pola.
        rig(&mut e, st(14_025_000, "CW"));
        assert_eq!((e.freq_khz.as_str(), e.band.as_str(), e.mode.as_str()), ("14025", "20M", "CW"));
        // Zmiana w radiu nadpisuje pola.
        rig(&mut e, st(7_012_500, "CW"));
        assert_eq!((e.freq_khz.as_str(), e.band.as_str()), ("7012.5", "40M"));
        // Ręczny wpis przetrwa kolejne odczyty bez zmiany.
        e.set_freq("3525".into());
        rig(&mut e, st(7_012_500, "CW"));
        rig(&mut e, st(7_012_500, "CW"));
        assert_eq!((e.freq_khz.as_str(), e.band.as_str()), ("3525", "80M"));
        // Następna zmiana w radiu go nadpisuje.
        rig(&mut e, st(7_013_000, "CW"));
        assert_eq!(e.freq_khz, "7013");
        // USB → LSB → SSB na tej samej częstotliwości; zmiana emisji nie rusza częstotliwości
        // wpisanej ręcznie.
        e.set_freq("7020".into());
        rig(&mut e, st(7_013_000, "USB"));
        assert_eq!((e.freq_khz.as_str(), e.mode.as_str()), ("7020", "USB"));
        rig(&mut e, st(7_013_000, "LSB"));
        assert_eq!(e.mode, "LSB");
        rig(&mut e, st(7_013_000, "SSB"));
        assert_eq!(e.mode, "SSB");
        // Emisja cyfrowa nie zmienia pola emisji (ręcznie FT8).
        e.mode = "FT8".into();
        rig(&mut e, st(7_013_000, "PKTUSB"));
        assert_eq!(e.mode, "FT8");
    }

    #[test]
    fn czyszczenie_po_zapisie() {
        let mut e = Entry { call: "OK1ABC/P".into(), ..Default::default() };
        e.set_freq("14062".into());
        e.mode = "CW".into();
        e.rst_sent = "599".into();
        e.grid = "JO70".into();
        for k in RefKind::ALL {
            e.refs.set(k, k.example().into());
        }
        e.clear_contact();
        // Częstotliwość, pasmo i emisja zostają; znak, RST, lokator i referencje znikają.
        assert_eq!((e.freq_khz.as_str(), e.band.as_str(), e.mode.as_str()), ("14062", "20M", "CW"));
        assert_eq!((e.call.as_str(), e.rst_sent.as_str(), e.grid.as_str()), ("", "", ""));
        assert_eq!(e.refs, RefFields::default(), "referencja nie przechodzi na kolejne QSO");
    }

    /// add-qso-propagation-entry 3.1: pasmo odbioru z częstotliwości, zachowanie po zapisie
    /// i Esc (oba czyszczą przez `clear_contact`) oraz czyszczenie po spocie.
    #[test]
    fn propagacja_i_odbior_w_new_qso() {
        let mut e = Entry { prop_mode: "SAT".into(), sat_name: "RS-44".into(), vucc_grids: "JO90,JO91".into(), show_propagation: true, ..Default::default() };
        e.set_freq("145950".into());
        e.set_freq_rx("435640".into());
        assert_eq!((e.freq_khz.as_str(), e.band.as_str(), e.band_rx.as_str()), ("145950", "2M", "70CM"));
        assert_eq!(e.propagation_summary(), "SAT · RS-44 · 435640 kHz · 70CM · JO90,JO91");
        e.set_freq_rx("27000".into());
        assert_eq!(e.band_rx, "70CM", "częstotliwość poza pasmami zostawia pasmo");
        e.set_freq_rx("435640".into());
        e.clear_contact();
        assert_eq!(e.propagation_summary(), "SAT · RS-44 · 435640 kHz · 70CM", "lokatory graniczne wyczyszczone");
        assert!(e.show_propagation);

        e.vucc_grids = "JO90,JO91".into();
        let spot = oxilog_core::spot::parse_line("DX de SP9XYZ:  14025.0  JA1ABC  CW  1244Z", 1_797_000_000).unwrap().0;
        e.apply_spot(&spot);
        assert_eq!(e.propagation_summary(), "");
        assert!(e.show_propagation, "spot nie zwija sekcji");
    }

    #[test]
    fn referencje_do_zapisu_i_z_powrotem() {
        let mut f = RefFields::default();
        f.set(RefKind::Sota, "ok/kr-001".into());
        let r = f.to_refs();
        assert_eq!(r.sota_ref.as_deref(), Some("ok/kr-001"), "normalizację robi rdzeń");
        assert_eq!(r.pota_ref.as_deref(), Some(""));
        let saved = oxilog_core::model::ContactedRefs { sota_ref: Some("OK/KR-001".into()), ..Default::default() };
        assert_eq!(RefFields::from_refs(&saved).get(RefKind::Sota), "OK/KR-001");
        assert_eq!(RefFields::from_refs(&saved).get(RefKind::Iota), "");
    }

    #[test]
    fn raporty_contest_po_wyczyszczeniu_lacznosci() {
        let mut entry = Entry { rst_sent: "579".into(), mode: "CW".into(), ..Entry::default() };
        entry.default_reports();
        assert_eq!((entry.rst_sent.as_str(), entry.rst_rcvd.as_str()), ("579", "599"));
        entry.mode = "SSB".into();
        entry.clear_contact();
        entry.default_reports();
        assert_eq!((entry.rst_sent.as_str(), entry.rst_rcvd.as_str()), ("59", "59"));
    }

    #[test]
    fn spot_do_new_qso() {
        let spot = oxilog_core::spot::parse_line("DX de SOTAWATCH:  14062.0  OK1ABC/P     SOTA OK/KR-001 CW   1244Z", 1_797_000_000).unwrap().0;
        let mut e = Entry { call: "DL1ABC".into(), rst_sent: "599".into(), grid: "JO62".into(), mode: "SSB".into(), ..Default::default() };
        e.set_freq("7150".into());
        e.refs.set(RefKind::Pota, "SP-0001".into());
        e.focus_call = false;
        e.apply_spot(&spot);
        assert_eq!((e.call.as_str(), e.band.as_str(), e.mode.as_str()), ("OK1ABC/P", "20M", "CW"));
        assert_eq!(crate::fields::parse_khz(&e.freq_khz), Ok(Some(14_062_000)));
        assert_eq!(e.refs.sota, "OK/KR-001");
        assert_eq!((e.rst_sent.as_str(), e.grid.as_str(), e.refs.pota.as_str()), ("", "", ""), "pozostałe pola łączności wyczyszczone");
        assert!(e.focus_call);
        // Spot bez znanej emisji zostawia emisję z New QSO.
        let spot = oxilog_core::spot::parse_line("DX de SP9XYZ:  14074.0  JA1XYZ  -12dB  1244Z", 1_797_000_000).unwrap().0;
        e.apply_spot(&spot);
        assert_eq!((e.mode.as_str(), e.refs.sota.as_str()), ("CW", ""));
        // Tak samo spot z nieznaną emisją cyfrową (add-band-segments D5).
        for mode in ["RTTY", "CW", "SSB"] {
            e.mode = mode.into();
            e.apply_spot(&oxilog_core::spot::Spot { mode: Some("DIGI"), ..spot.clone() });
            assert_eq!(e.mode, mode);
        }
    }
}
