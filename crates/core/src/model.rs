//! Model domeny: Profil QSO i QSO.

use std::collections::BTreeSet;
use std::sync::Arc;

use uuid::Uuid;

use crate::station_fields::STATION_FIELDS;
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

/// Kraj DXCC korespondenta zapisany w QSO (kolumny ADIF `DXCC`, `CONT`, `CQZ`, `ITUZ`;
/// add-dxcc D3). Ustala go aplikacja z listy krajów w chwili zapisu. Nazwę kraju daje
/// [`crate::dxcc::CtyList::name`] z numeru.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DxccFields {
    /// `None`: nie wiadomo; 0: stacja poza podmiotem DXCC. Gdy liczy się kraj, używaj
    /// [`DxccFields::country`] (accept-dxcc-zero D2).
    pub dxcc: Option<u16>,
    pub cont: Option<String>,
    pub cqz: Option<u8>,
    pub ituz: Option<u8>,
}

impl DxccFields {
    /// Pola z wyniku wyszukiwania kraju ze znaku.
    pub fn from_info(i: &crate::dxcc::DxccInfo) -> Self {
        Self { dxcc: Some(i.dxcc), cont: Some(i.cont.clone()), cqz: Some(i.cqz), ituz: Some(i.ituz) }
    }

    /// Numer kraju: bez 0, które oznacza stację poza podmiotem DXCC.
    pub fn country(&self) -> Option<u16> {
        self.dxcc.filter(|n| *n != 0)
    }
}

/// Stan potwierdzenia (ADIF `*_QSL_RCVD`, constrain-adif-columns D3). QSO potwierdza tylko
/// [`QslRcvd::Yes`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum QslRcvd {
    #[default]
    No,
    Yes,
    /// Zamówione.
    Requested,
    /// Pomijane.
    Ignored,
}

impl QslRcvd {
    pub const ALL: [QslRcvd; 4] = [QslRcvd::No, QslRcvd::Yes, QslRcvd::Requested, QslRcvd::Ignored];

    /// Litera ADIF, zawsze wielka.
    pub fn code(self) -> char {
        match self {
            QslRcvd::No => 'N',
            QslRcvd::Yes => 'Y',
            QslRcvd::Requested => 'R',
            QslRcvd::Ignored => 'I',
        }
    }

    pub fn from_code(code: char) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.code() == code)
    }
}

/// Jedno potwierdzenie od korespondenta: stan i data otrzymania (`*_QSLRDATE`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Confirmation {
    pub rcvd: QslRcvd,
    /// Data otrzymania `YYYYMMDD` (jak w ADIF).
    pub date: Option<String>,
}

impl Confirmation {
    /// Czy potwierdzenie jest otrzymane.
    pub fn received(&self) -> bool {
        self.rcvd == QslRcvd::Yes
    }
}

/// Potwierdzenia QSO: LoTW, eQSL i karta QSL (add-dxcc, qsl-confirmations).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Confirmations {
    pub lotw: Confirmation,
    pub eqsl: Confirmation,
    pub card: Confirmation,
}

/// Serwis, do którego QSO jest wysyłane (add-online-services D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum UploadService {
    Lotw,
    Eqsl,
    ClubLog,
}

impl UploadService {
    pub const ALL: [UploadService; 3] = [UploadService::Lotw, UploadService::Eqsl, UploadService::ClubLog];

    /// Kolumny stanu i daty wysłania (te same nazwy co pola ADIF, małymi literami).
    pub fn columns(self) -> (&'static str, &'static str) {
        match self {
            UploadService::Lotw => ("lotw_qsl_sent", "lotw_qslsdate"),
            UploadService::Eqsl => ("eqsl_qsl_sent", "eqsl_qslsdate"),
            UploadService::ClubLog => ("clublog_qso_upload_status", "clublog_qso_upload_date"),
        }
    }

    /// Pola ADIF stanu i daty wysłania.
    pub fn adif_fields(self) -> (&'static str, &'static str) {
        match self {
            UploadService::Lotw => ("LOTW_QSL_SENT", "LOTW_QSLSDATE"),
            UploadService::Eqsl => ("EQSL_QSL_SENT", "EQSL_QSLSDATE"),
            UploadService::ClubLog => ("CLUBLOG_QSO_UPLOAD_STATUS", "CLUBLOG_QSO_UPLOAD_DATE"),
        }
    }

    /// Litery ADIF dozwolone w polu stanu tego serwisu.
    pub fn codes(self) -> &'static [char] {
        match self {
            UploadService::Lotw | UploadService::Eqsl => &['Y', 'N', 'R', 'Q', 'I'],
            UploadService::ClubLog => &['Y', 'N', 'M'],
        }
    }

    /// Litera z pliku, bazy albo synchronizacji w zapisie modelu: N w LoTW i eQSL to „do
    /// wysłania”, czyli `None`. W Club Log N znaczy „nie wysyłać” (constrain-adif-columns D4).
    pub fn code_from_adif(self, code: Option<char>) -> Option<char> {
        code.filter(|c| *c != 'N' || self == UploadService::ClubLog)
    }

    /// Kanoniczna litera stanu z interfejsu; `None` dla „do wysłania” (brak pola).
    pub fn code_for(self, view: SentView) -> Option<char> {
        match (view, self) {
            (SentView::Pending, _) => None,
            (SentView::Sent, _) => Some('Y'),
            (SentView::Excluded, UploadService::ClubLog) => Some('N'),
            (SentView::Excluded, _) => Some('I'),
            (SentView::Modified, UploadService::ClubLog) => Some('M'),
            // LoTW i eQSL nie mają stanu „zmienione”; traktujemy jak „do wysłania”.
            (SentView::Modified, _) => None,
        }
    }
}

/// Stan wysłania pokazywany w interfejsie (spec `adif-exchange`: „Stany wysłania w ADIF”).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SentView {
    /// „do wysłania”
    Pending,
    /// „wysłane”
    Sent,
    /// „nie wysyłać”
    Excluded,
    /// „zmienione po wysłaniu” (tylko Club Log)
    Modified,
}

/// Stan wysłania QSO do jednego serwisu: surowa litera ADIF i data `YYYYMMDD` (D5).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SentState {
    pub code: Option<char>,
    pub date: Option<String>,
}

impl SentState {
    /// Stan dla interfejsu według mapowania liter ADIF danego serwisu.
    pub fn view(&self, service: UploadService) -> SentView {
        match (self.code, service) {
            (Some('Y'), _) => SentView::Sent,
            (Some('I'), UploadService::Lotw | UploadService::Eqsl) => SentView::Excluded,
            (Some('N'), UploadService::ClubLog) => SentView::Excluded,
            (Some('M'), UploadService::ClubLog) => SentView::Modified,
            _ => SentView::Pending,
        }
    }
}

/// Stany wysłania QSO do LoTW, eQSL i Club Log.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UploadStatus {
    pub lotw: SentState,
    pub eqsl: SentState,
    pub clublog: SentState,
}

impl UploadStatus {
    pub fn get(&self, service: UploadService) -> &SentState {
        match service {
            UploadService::Lotw => &self.lotw,
            UploadService::Eqsl => &self.eqsl,
            UploadService::ClubLog => &self.clublog,
        }
    }

    pub fn get_mut(&mut self, service: UploadService) -> &mut SentState {
        match service {
            UploadService::Lotw => &mut self.lotw,
            UploadService::Eqsl => &mut self.eqsl,
            UploadService::ClubLog => &mut self.clublog,
        }
    }
}

/// Zmiana stanu wysłania z Edycji QSO: stan z interfejsu i data `YYYYMMDD` (dla „wysłane”).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentChange {
    pub view: SentView,
    pub date: Option<String>,
}

/// Zmiany stanów wysłania w edycji QSO; `None` = bez zmian (D5).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UploadEdit {
    pub lotw: Option<SentChange>,
    pub eqsl: Option<SentChange>,
    pub clublog: Option<SentChange>,
}

impl UploadEdit {
    pub fn get(&self, service: UploadService) -> Option<&SentChange> {
        match service {
            UploadService::Lotw => self.lotw.as_ref(),
            UploadService::Eqsl => self.eqsl.as_ref(),
            UploadService::ClubLog => self.clublog.as_ref(),
        }
    }

    pub fn set(&mut self, service: UploadService, change: Option<SentChange>) {
        match service {
            UploadService::Lotw => self.lotw = change,
            UploadService::Eqsl => self.eqsl = change,
            UploadService::ClubLog => self.clublog = change,
        }
    }
}

/// Stan własnej karty QSL (ADIF `QSL_SENT`, add-qsl-card-sending D2). Osobny od [`UploadService`]:
/// brak wartości znaczy tu „niewysłana”, a nie „do wysłania”.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CardState {
    #[default]
    No,
    /// Korespondent poprosił o kartę.
    Requested,
    /// W kolejce do druku.
    Queued,
    Sent,
    /// Nie wysyłać.
    Ignored,
}

impl CardState {
    pub const ALL: [CardState; 5] = [CardState::No, CardState::Requested, CardState::Queued, CardState::Sent, CardState::Ignored];

    /// Litera ADIF, zawsze wielka.
    pub fn code(self) -> char {
        match self {
            CardState::No => 'N',
            CardState::Requested => 'R',
            CardState::Queued => 'Q',
            CardState::Sent => 'Y',
            CardState::Ignored => 'I',
        }
    }

    pub fn from_code(code: char) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.code() == code)
    }
}

/// Droga wysłania własnej karty (ADIF `QSL_SENT_VIA`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardVia {
    Bureau,
    Direct,
    Electronic,
}

impl CardVia {
    pub const ALL: [CardVia; 3] = [CardVia::Bureau, CardVia::Direct, CardVia::Electronic];

    /// Litera ADIF, zawsze wielka.
    pub fn code(self) -> char {
        match self {
            CardVia::Bureau => 'B',
            CardVia::Direct => 'D',
            CardVia::Electronic => 'E',
        }
    }

    pub fn from_code(code: char) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.code() == code)
    }
}

/// Własna karta QSL dla korespondenta. Droga i manager nie zależą od stanu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CardSent {
    pub state: CardState,
    /// Data wysłania `YYYYMMDD`, tylko przy [`CardState::Sent`]; import może jej nie mieć.
    pub date: Option<String>,
    pub via: Option<CardVia>,
    /// Manager QSL korespondenta (ADIF `QSL_VIA`), dowolny tekst.
    pub manager: Option<String>,
}

/// Zmiany własnej karty w Edycji QSO; zewnętrzne `None` = bez zmian (add-qsl-card-sending D3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CardEdit {
    /// Stan i data `YYYYMMDD`; „wysłana” bez daty dostaje dzisiejszą.
    pub state: Option<(CardState, Option<String>)>,
    pub via: Option<Option<CardVia>>,
    pub manager: Option<Option<String>>,
}

/// Wiersz zestawienia „zrobione/potwierdzone” (add-dxcc D4): jedna kombinacja kraju,
/// pasma, emisji, strefy, referencji i znaku stacji z logu, z informacją o potwierdzeniach.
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
    /// Efektywny znak stacji (add-awards-station-call-filter D1).
    pub station_call: Option<String>,
}

/// Dane nowego QSO wpisane przez użytkownika.
///
/// Czas, operator i Profil QSO uzupełnia rdzeń w chwili zapisu.
/// Pogoda kosmiczna w chwili QSO: ADIF `SFI` (0–300), `K_INDEX` (0–9) i `A_INDEX` (0–400);
/// `None` = brak wartości.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SolarIndices {
    pub sfi: Option<i64>,
    pub k_index: Option<i64>,
    pub a_index: Option<i64>,
}

impl SolarIndices {
    /// Pola z nazwą kolumny, nazwą ADIF, wartością i zakresem ADIF.
    pub fn fields(&self) -> [(&'static str, &'static str, Option<i64>, i64); 3] {
        [("sfi", "SFI", self.sfi, 300), ("k_index", "K_INDEX", self.k_index, 9), ("a_index", "A_INDEX", self.a_index, 400)]
    }

    /// Wartości po zmianie czasu QSO o `shift` sekund: `current` (ważne w nowym czasie) mają
    /// pierwszeństwo, a bez nich dotychczasowa zostaje tylko przy zmianie nie większej niż okres
    /// odświeżania: 3 h dla K, doba dla A i SFI (add-manual-qso-time D7).
    pub fn after_time_change(&self, current: SolarIndices, shift: i64) -> SolarIndices {
        const HOUR: i64 = 3600;
        let pick = |new: Option<i64>, old: Option<i64>, period| new.or(old.filter(|_| shift.abs() <= period));
        SolarIndices {
            sfi: pick(current.sfi, self.sfi, 24 * HOUR),
            k_index: pick(current.k_index, self.k_index, 3 * HOUR),
            a_index: pick(current.a_index, self.a_index, 24 * HOUR),
        }
    }

    /// Kolumna pierwszej wartości spoza zakresu ADIF.
    pub fn out_of_range(&self) -> Option<&'static str> {
        self.fields().into_iter().find(|(_, _, v, max)| v.is_some_and(|v| !(0..=*max).contains(&v))).map(|(c, ..)| c)
    }
}

/// Propagacja, odbiór i lokatory graniczne korespondenta (add-vucc-award D3); `None` = brak wartości.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Propagation {
    /// Kod propagacji (ADIF `PROP_MODE`), np. `SAT`, `ES`.
    pub prop_mode: Option<String>,
    /// Nazwa satelity (ADIF `SAT_NAME`), np. `RS-44`.
    pub sat_name: Option<String>,
    /// Pasmo odbioru (ADIF `BAND_RX`), gdy inne niż nadawania.
    pub band_rx: Option<String>,
    /// Częstotliwość odbioru w Hz (ADIF `FREQ_RX`).
    pub freq_rx: Option<i64>,
    /// Lokatory korespondenta na granicy pól (ADIF `VUCC_GRIDS`), np. `JO90,JO91`.
    pub vucc_grids: Option<String>,
}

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
    /// Hrabstwo korespondenta (ADIF `CNTY`), np. `CT,HARTFORD`.
    pub cnty: Option<String>,
    /// Lokator korespondenta (Maidenhead).
    pub grid: Option<String>,
    /// Imię korespondenta (ADIF `NAME`).
    pub name: Option<String>,
    /// QTH korespondenta (ADIF `QTH`).
    pub qth: Option<String>,
    /// Komentarz do QSO (ADIF `COMMENT`).
    pub comment: Option<String>,
    /// Moc nadawania w watach (ADIF `TX_PWR`); należy tylko do QSO, nie do profilu.
    pub tx_pwr: Option<f64>,
    /// SFI, K i A w chwili QSO (add-qso-space-weather).
    pub solar: SolarIndices,
    pub prop: Propagation,
    pub refs: ContactedRefs,
    /// Kraj DXCC; pusty, gdy lista krajów jest niedostępna albo znak nie ma kraju.
    pub dxcc: DxccFields,
    /// Pola stacji nadpisane w tym QSO. Pozostałe dziedziczy z profilu.
    pub overrides: StationValues,
}

/// Zmiany w zapisanym QSO: pola łączności bez operatora, profilu i pól stacji.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QsoEdit {
    /// Nowy Profil QSO; `None`: bez zmian (add-qso-edit-profile-picker D1).
    pub profile_id: Option<Uuid>,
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
    /// Hrabstwo korespondenta (ADIF `CNTY`), np. `CT,HARTFORD`.
    pub cnty: Option<String>,
    pub grid: Option<String>,
    pub name: Option<String>,
    pub qth: Option<String>,
    pub comment: Option<String>,
    /// Moc nadawania w watach (ADIF `TX_PWR`).
    pub tx_pwr: Option<f64>,
    /// SFI, K i A ważne w `qso_time`; liczą się tylko przy zmianie czasu
    /// (add-manual-qso-time D7).
    pub solar: SolarIndices,
    /// Kod propagacji (ADIF `PROP_MODE`).
    pub prop_mode: Option<String>,
    /// Nazwa satelity (ADIF `SAT_NAME`).
    pub sat_name: Option<String>,
    /// Pasmo odbioru (ADIF `BAND_RX`).
    pub band_rx: Option<String>,
    /// Częstotliwość odbioru w Hz (ADIF `FREQ_RX`).
    pub freq_rx: Option<i64>,
    /// Lokatory graniczne korespondenta (ADIF `VUCC_GRIDS`).
    pub vucc_grids: Option<String>,
    pub refs: ContactedRefs,
    pub dxcc: DxccFields,
    pub qsl: Confirmations,
    /// Zmiany stanów wysłania; domyślnie bez zmian.
    pub upload: UploadEdit,
    /// Zmiany własnej karty QSL; domyślnie bez zmian.
    pub card_sent: CardEdit,
}

/// Wiersz listy QSO (okna Log i Last QSO) ze wszystkimi danymi, które można pokazać w kolumnach
/// (add-qso-table-columns D2).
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
    pub cnty: Option<String>,
    pub grid: Option<String>,
    pub name: Option<String>,
    pub qth: Option<String>,
    pub comment: Option<String>,
    pub tx_pwr: Option<f64>,
    pub solar: SolarIndices,
    pub prop: Propagation,
    pub refs: ContactedRefs,
    pub dxcc: DxccFields,
    pub qsl: Confirmations,
    pub upload: UploadStatus,
    pub operator: Option<String>,
    pub profile_id: Option<Uuid>,
    pub profile_name: Option<String>,
    /// Pola stacji. QSO bez nadpisań z tego samego profilu dzielą na liście jeden obiekt.
    pub station: Arc<StationValues>,
    /// Maska nadpisanych pól stacji: bit to pozycja w [`STATION_FIELDS`].
    pub overridden: u16,
}

// Każde pole stacji ma bit w masce nadpisań.
const _: () = assert!(STATION_FIELDS.len() <= u16::BITS as usize);

impl QsoRow {
    /// Czy pole stacji o podanej kolumnie jest nadpisane w tym QSO.
    pub fn is_overridden(&self, column: &str) -> bool {
        STATION_FIELDS.iter().position(|f| f.column == column).is_some_and(|bit| self.overridden & (1 << bit) != 0)
    }
}

/// Wartość pola stacji otrzymana z WSJT-X, różna od profilu i pominięta przy zapisie:
/// QSO dziedziczy wartość profilu (enforce-qso-profile-fields).
#[derive(Debug, Clone, PartialEq)]
pub struct StationDiff {
    pub column: &'static str,
    /// Wartość profilu; `None`, gdy pole profilu jest puste.
    pub profile: Option<crate::values::Value>,
    pub received: crate::values::Value,
}

/// QSO zapisane z `LoggedADIF` z pominiętymi różnicami pól stacji.
#[derive(Debug, Clone, PartialEq)]
pub struct LoggedAdifSaved {
    pub qso: Qso,
    pub kept_profile: Vec<StationDiff>,
}

/// Rekord importu: QSO z profilem albo do dopasowania profilu w trybie Auto
/// (enforce-qso-profile-fields), wtedy `record.profile_id` jest ustalany przy zapisie.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportItem {
    pub record: QsoRecord,
    pub auto: bool,
    /// Nazwa profilu z pliku; w trybie Auto profil musi mieć też tę nazwę
    /// (add-adif-profile-name D4).
    pub profile_name: Option<String>,
}

/// Wynik zapisu importu.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImportWrite {
    pub imported: u64,
    pub profiles_created: u64,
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
    /// Stany wysłania (przy imporcie ADIF; nowe QSO mają wszystkie „do wysłania”).
    pub upload: UploadStatus,
    /// Własna karta QSL (nowe QSO: „niewysłana”).
    pub card_sent: CardSent,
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
    /// Hrabstwo korespondenta (ADIF `CNTY`), np. `CT,HARTFORD`.
    pub cnty: Option<String>,
    pub grid: Option<String>,
    pub name: Option<String>,
    pub qth: Option<String>,
    pub comment: Option<String>,
    /// Moc nadawania w watach (ADIF `TX_PWR`).
    pub tx_pwr: Option<f64>,
    pub solar: SolarIndices,
    pub prop: Propagation,
    pub refs: ContactedRefs,
    pub dxcc: DxccFields,
    pub qsl: Confirmations,
    pub upload: UploadStatus,
    pub card_sent: CardSent,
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
            profile_id: None,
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
            cnty: self.cnty.clone(),
            grid: self.grid.clone(),
            name: self.name.clone(),
            qth: self.qth.clone(),
            comment: self.comment.clone(),
            tx_pwr: self.tx_pwr,
            solar: SolarIndices::default(),
            prop_mode: self.prop.prop_mode.clone(),
            sat_name: self.prop.sat_name.clone(),
            band_rx: self.prop.band_rx.clone(),
            freq_rx: self.prop.freq_rx,
            vucc_grids: self.prop.vucc_grids.clone(),
            refs: self.refs.clone(),
            dxcc: self.dxcc.clone(),
            qsl: self.qsl.clone(),
            upload: UploadEdit::default(),
            card_sent: CardEdit::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(code: Option<char>, service: UploadService) -> SentView {
        SentState { code, date: None }.view(service)
    }

    /// Mapowanie liter ADIF na stany interfejsu (spec `adif-exchange`: „Stany wysłania w ADIF”).
    #[test]
    fn litery_adif_na_stany_wyslania() {
        use SentView::*;
        for s in [UploadService::Lotw, UploadService::Eqsl] {
            assert_eq!(view(Some('Y'), s), Sent);
            assert_eq!(view(Some('I'), s), Excluded);
            for c in [None, Some('N'), Some('R'), Some('Q'), Some('M'), Some('X')] {
                assert_eq!(view(c, s), Pending, "{s:?} {c:?}");
            }
        }
        let c = UploadService::ClubLog;
        assert_eq!(view(Some('Y'), c), Sent);
        assert_eq!(view(Some('N'), c), Excluded);
        assert_eq!(view(Some('M'), c), Modified);
        for code in [None, Some('I'), Some('R'), Some('Q')] {
            assert_eq!(view(code, c), Pending, "{code:?}");
        }
    }

    /// Litery kanoniczne zapisywane z Edycji QSO (design D5) dają z powrotem ten sam stan.
    #[test]
    fn litery_kanoniczne_z_interfejsu() {
        use SentView::*;
        assert_eq!(UploadService::Lotw.code_for(Excluded), Some('I'));
        assert_eq!(UploadService::ClubLog.code_for(Excluded), Some('N'));
        assert_eq!(UploadService::ClubLog.code_for(Modified), Some('M'));
        for s in UploadService::ALL {
            assert_eq!(s.code_for(Pending), None);
            assert_eq!(s.code_for(Sent), Some('Y'));
            for v in [Pending, Sent, Excluded] {
                assert_eq!(view(s.code_for(v), s), v, "{s:?} {v:?}");
                if let Some(c) = s.code_for(v) {
                    assert!(s.codes().contains(&c));
                }
            }
        }
        assert_eq!(view(UploadService::ClubLog.code_for(Modified), UploadService::ClubLog), Modified);
    }
}
