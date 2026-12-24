//! Dane synchronizacji logów w JSON (add-log-sync-network D3–D5), opisane w `docs/sync-api.json`.
//!
//! Format jest ścisły: każde pole jest wymagane, także puste (`null`), a nieznane pole to błąd.
//! Zamiany rozkładają struktury bez `..`, więc nowe pole QSO nie skompiluje się bez decyzji.

use oxilog_core::adif::{Field, decode_fields, encode_fields};
use oxilog_core::model::{CardSent, CardState, CardVia, Confirmation, Confirmations, ContactedRefs, DxccFields, Propagation, QslRcvd, QsoRecord, SentState, SolarIndices, UploadService, UploadStatus};
use oxilog_core::station_fields::{FieldType, STATION_FIELDS};
use oxilog_core::sync::{FieldDiff, LogSnapshot, ProfileDiff, ProfileQuestion, QuestionKind};
use oxilog_core::{NewQso, QsoProfile, StationValues, Value};
use serde::de::{DeserializeOwned, Error as _};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use uuid::Uuid;

/// Wersja tego programu, podawana w każdej odpowiedzi.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Pole opcjonalne, które musi być w danych (serde domyślnie traktuje brak pola jak `null`).
fn required<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    Option::deserialize(d)
}

/// `GET /v1/info`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Info {
    /// Identyfikator kopii programu, taki jak nazwa instancji mDNS (D2).
    pub copy: String,
    pub station: String,
    /// Nazwa pliku logu.
    pub log: String,
    pub log_id: Uuid,
    pub version: String,
    pub qsos: u64,
}

/// `GET /v1/snapshot`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub version: String,
    pub profiles: Vec<Profile>,
    pub qsos: Vec<Qso>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
    pub locked: bool,
    pub station: Station,
}

/// Wszystkie pola stacji pod nazwami kolumn; puste to `null`.
#[derive(Debug, Clone, PartialEq)]
pub struct Station(pub StationValues);

/// QSO z polami nazwanymi jak kolumny bazy; `station` to pola stacji nadpisane w tym QSO.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Qso {
    pub id: Uuid,
    #[serde(deserialize_with = "required")]
    pub profile_id: Option<Uuid>,
    pub qso_time: String,
    #[serde(deserialize_with = "required")]
    pub operator: Option<String>,
    pub call: String,
    #[serde(deserialize_with = "required")]
    pub freq_hz: Option<i64>,
    #[serde(deserialize_with = "required")]
    pub band: Option<String>,
    pub mode: String,
    #[serde(deserialize_with = "required")]
    pub rst_sent: Option<String>,
    #[serde(deserialize_with = "required")]
    pub rst_rcvd: Option<String>,
    #[serde(deserialize_with = "required")]
    pub stx_string: Option<String>,
    #[serde(deserialize_with = "required")]
    pub srx_string: Option<String>,
    #[serde(deserialize_with = "required")]
    pub stx: Option<i64>,
    #[serde(deserialize_with = "required")]
    pub srx: Option<i64>,
    #[serde(deserialize_with = "required")]
    pub state: Option<String>,
    #[serde(deserialize_with = "required")]
    pub cnty: Option<String>,
    #[serde(deserialize_with = "required")]
    pub grid: Option<String>,
    #[serde(deserialize_with = "required")]
    pub name: Option<String>,
    #[serde(deserialize_with = "required")]
    pub qth: Option<String>,
    #[serde(deserialize_with = "required")]
    pub comment: Option<String>,
    #[serde(deserialize_with = "required")]
    pub tx_pwr: Option<f64>,
    #[serde(deserialize_with = "required")]
    pub sfi: Option<i64>,
    #[serde(deserialize_with = "required")]
    pub k_index: Option<i64>,
    #[serde(deserialize_with = "required")]
    pub a_index: Option<i64>,
    #[serde(deserialize_with = "required")]
    pub prop_mode: Option<String>,
    #[serde(deserialize_with = "required")]
    pub sat_name: Option<String>,
    #[serde(deserialize_with = "required")]
    pub band_rx: Option<String>,
    #[serde(deserialize_with = "required")]
    pub freq_rx: Option<i64>,
    #[serde(deserialize_with = "required")]
    pub vucc_grids: Option<String>,
    #[serde(deserialize_with = "required")]
    pub sota_ref: Option<String>,
    #[serde(deserialize_with = "required")]
    pub pota_ref: Option<String>,
    #[serde(deserialize_with = "required")]
    pub wwff_ref: Option<String>,
    #[serde(deserialize_with = "required")]
    pub iota: Option<String>,
    #[serde(deserialize_with = "required")]
    pub dxcc: Option<u16>,
    #[serde(deserialize_with = "required")]
    pub cont: Option<String>,
    #[serde(deserialize_with = "required")]
    pub cqz: Option<u8>,
    #[serde(deserialize_with = "required")]
    pub ituz: Option<u8>,
    #[serde(serialize_with = "rcvd_letter", deserialize_with = "rcvd")]
    pub lotw_qsl_rcvd: QslRcvd,
    #[serde(deserialize_with = "required")]
    pub lotw_qslrdate: Option<String>,
    #[serde(serialize_with = "rcvd_letter", deserialize_with = "rcvd")]
    pub eqsl_qsl_rcvd: QslRcvd,
    #[serde(deserialize_with = "required")]
    pub eqsl_qslrdate: Option<String>,
    #[serde(serialize_with = "rcvd_letter", deserialize_with = "rcvd")]
    pub qsl_rcvd: QslRcvd,
    #[serde(deserialize_with = "required")]
    pub qslrdate: Option<String>,
    #[serde(deserialize_with = "required")]
    pub lotw_qsl_sent: Option<char>,
    #[serde(deserialize_with = "required")]
    pub lotw_qslsdate: Option<String>,
    #[serde(deserialize_with = "required")]
    pub eqsl_qsl_sent: Option<char>,
    #[serde(deserialize_with = "required")]
    pub eqsl_qslsdate: Option<String>,
    #[serde(deserialize_with = "required")]
    pub clublog_qso_upload_status: Option<char>,
    #[serde(deserialize_with = "required")]
    pub clublog_qso_upload_date: Option<String>,
    /// Własna karta QSL: litera stanu jest zawsze (add-qsl-card-sending D5).
    #[serde(serialize_with = "card_state_letter", deserialize_with = "card_state")]
    pub qsl_sent: CardState,
    #[serde(deserialize_with = "required")]
    pub qslsdate: Option<String>,
    #[serde(serialize_with = "card_via_letter", deserialize_with = "card_via")]
    pub qsl_sent_via: Option<CardVia>,
    #[serde(deserialize_with = "required")]
    pub qsl_via: Option<String>,
    pub adif_extra: Vec<ExtraField>,
    pub station: Station,
}

fn card_state_letter<S: Serializer>(state: &CardState, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_char(state.code())
}

fn card_state<'de, D: Deserializer<'de>>(d: D) -> Result<CardState, D::Error> {
    CardState::from_code(char::deserialize(d)?).ok_or_else(|| D::Error::custom("invalid value of field `qsl_sent`"))
}

fn rcvd_letter<S: Serializer>(state: &QslRcvd, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_char(state.code())
}

fn rcvd<'de, D: Deserializer<'de>>(d: D) -> Result<QslRcvd, D::Error> {
    QslRcvd::from_code(char::deserialize(d)?).ok_or_else(|| D::Error::custom("invalid QSL received status"))
}

fn card_via_letter<S: Serializer>(via: &Option<CardVia>, s: S) -> Result<S::Ok, S::Error> {
    via.map(CardVia::code).serialize(s)
}

fn card_via<'de, D: Deserializer<'de>>(d: D) -> Result<Option<CardVia>, D::Error> {
    let bad = || D::Error::custom("invalid value of field `qsl_sent_via`");
    Option::<char>::deserialize(d)?.map(|c| CardVia::from_code(c).ok_or_else(bad)).transpose()
}

/// Pole ADIF, którego program nie obsługuje.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtraField {
    pub name: String,
    pub value: String,
}

/// Treść `POST /v1/profiles`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SendProfiles {
    pub version: String,
    pub profiles: Vec<Profile>,
    /// Pytania z odpowiedzi `approval-required`, na które zgodził się użytkownik.
    pub approved: Vec<Question>,
}

/// Odpowiedź `200` na `POST /v1/profiles`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfilesReceived {
    pub version: String,
    pub created: u64,
    pub already_present: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Copy,
    Duplicate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    pub kind: Kind,
    pub master: Profile,
    pub slave: Profile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Difference {
    pub field: String,
    #[serde(deserialize_with = "required")]
    pub master: Option<String>,
    #[serde(deserialize_with = "required")]
    pub slave: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifferentProfile {
    pub id: Uuid,
    pub name: String,
    pub differences: Vec<Difference>,
}

/// Rodzaj błędu: końcówka `type` po `urn:oxilog:problem:`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemType {
    ProfilesDiffer,
    ApprovalRequired,
    InvalidData,
    FormatMismatch,
    LogClosed,
    NotFound,
    MethodNotAllowed,
    UnsupportedMediaType,
    InternalError,
}

impl ProblemType {
    pub const ALL: [ProblemType; 9] = [
        ProblemType::ProfilesDiffer,
        ProblemType::ApprovalRequired,
        ProblemType::InvalidData,
        ProblemType::FormatMismatch,
        ProblemType::LogClosed,
        ProblemType::NotFound,
        ProblemType::MethodNotAllowed,
        ProblemType::UnsupportedMediaType,
        ProblemType::InternalError,
    ];

    /// Nazwa, kod HTTP i tytuł.
    pub fn describe(self) -> (&'static str, u16, &'static str) {
        match self {
            ProblemType::ProfilesDiffer => ("urn:oxilog:problem:profiles-differ", 409, "QSO Profiles differ"),
            ProblemType::ApprovalRequired => ("urn:oxilog:problem:approval-required", 409, "User approval required"),
            ProblemType::InvalidData => ("urn:oxilog:problem:invalid-data", 422, "Invalid data"),
            ProblemType::FormatMismatch => ("urn:oxilog:problem:format-mismatch", 400, "Unexpected data format"),
            ProblemType::LogClosed => ("urn:oxilog:problem:log-closed", 503, "The log is no longer shared"),
            ProblemType::NotFound => ("urn:oxilog:problem:not-found", 404, "Not found"),
            ProblemType::MethodNotAllowed => ("urn:oxilog:problem:method-not-allowed", 405, "Method not allowed"),
            ProblemType::UnsupportedMediaType => ("urn:oxilog:problem:unsupported-media-type", 415, "Content-Type must be application/json"),
            ProblemType::InternalError => ("urn:oxilog:problem:internal-error", 500, "Internal error"),
        }
    }
}

/// Błąd w formacie RFC 9457 (`application/problem+json`).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Problem {
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    pub status: u16,
    pub detail: String,
    pub version: String,
    /// Niezgodne profile (`profiles-differ`), poza tym pusta lista.
    pub profiles: Vec<DifferentProfile>,
    /// Pytania (`approval-required`), poza tym pusta lista.
    pub questions: Vec<Question>,
}

impl Problem {
    pub fn new(kind: ProblemType, detail: impl Into<String>) -> Self {
        let (name, status, title) = kind.describe();
        let detail = detail.into();
        Self {
            kind: name.into(),
            title: title.into(),
            status,
            detail: if detail.is_empty() { title.into() } else { detail },
            version: VERSION.into(),
            profiles: Vec::new(),
            questions: Vec::new(),
        }
    }

    /// Rodzaj błędu; `None` dla nieznanego.
    pub fn problem_type(&self) -> Option<ProblemType> {
        ProblemType::ALL.into_iter().find(|t| t.describe().0 == self.kind)
    }
}

/// Dane o innej budowie, niż zna ta wersja programu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatError {
    /// Wersja programu, który je przysłał, jeśli dało się ją odczytać.
    pub version: Option<String>,
    pub detail: String,
}

/// Ścisły odczyt. Wersja nadawcy jest czytana osobno, żeby podać ją także przy innym formacie.
pub fn decode<T: DeserializeOwned>(data: &[u8]) -> Result<T, FormatError> {
    serde_json::from_slice(data).map_err(|e| FormatError {
        version: serde_json::from_slice::<serde_json::Value>(data)
            .ok()
            .and_then(|v| v.get("version")?.as_str().map(|v| v.chars().take(40).collect())),
        detail: e.to_string(),
    })
}

pub fn encode<T: Serialize>(value: &T) -> Vec<u8> {
    serde_json::to_vec(value).expect("typy synchronizacji zawsze dają JSON")
}

impl Serialize for Station {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(STATION_FIELDS.len()))?;
        for f in STATION_FIELDS {
            match self.0.get(f.column) {
                None => map.serialize_entry(f.column, &None::<()>)?,
                Some(Value::Text(v)) => map.serialize_entry(f.column, v)?,
                Some(Value::Integer(v)) => map.serialize_entry(f.column, v)?,
            }
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for Station {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut data = serde_json::Map::deserialize(d)?;
        let mut out = StationValues::new();
        for f in STATION_FIELDS {
            let bad = || D::Error::custom(format!("invalid value of field `{}`", f.column));
            let value = match (data.remove(f.column).ok_or_else(|| D::Error::missing_field(f.column))?, f.ty) {
                (serde_json::Value::Null, _) => continue,
                (serde_json::Value::String(v), FieldType::Text) => Value::Text(v),
                (v, FieldType::Integer) => Value::Integer(v.as_i64().ok_or_else(bad)?),
                _ => return Err(bad()),
            };
            out.set(f.column, value.clone()).map_err(|_| bad())?;
            // Dane inne niż po normalizacji są odrzucane, a nie poprawiane po cichu.
            if out.get(f.column) != Some(&value) {
                return Err(bad());
            }
        }
        match data.keys().next() {
            Some(name) => Err(D::Error::custom(format!("unknown field `{name}`"))),
            None => Ok(Station(out)),
        }
    }
}

impl From<&QsoProfile> for Profile {
    fn from(p: &QsoProfile) -> Self {
        let QsoProfile { id, name, locked, station } = p.clone();
        Self { id, name, locked, station: Station(station) }
    }
}

impl From<Profile> for QsoProfile {
    fn from(p: Profile) -> Self {
        let Profile { id, name, locked, station } = p;
        Self { id, name, locked, station: station.0 }
    }
}

impl From<&QsoRecord> for Qso {
    fn from(r: &QsoRecord) -> Self {
        let QsoRecord { id, profile_id, qso_time, operator, qso, qsl, upload, card_sent, adif_extra } = r.clone();
        let NewQso {
            call, freq_hz, band, mode, rst_sent, rst_rcvd, stx_string, srx_string, stx, srx, state, cnty, grid, name, qth, comment, tx_pwr,
            solar: SolarIndices { sfi, k_index, a_index },
            prop: Propagation { prop_mode, sat_name, band_rx, freq_rx, vucc_grids },
            refs: ContactedRefs { sota_ref, pota_ref, wwff_ref, iota },
            dxcc: DxccFields { dxcc, cont, cqz, ituz },
            overrides,
        } = qso;
        let Confirmations { lotw, eqsl, card } = qsl;
        let Confirmation { rcvd: lotw_qsl_rcvd, date: lotw_qslrdate } = lotw;
        let Confirmation { rcvd: eqsl_qsl_rcvd, date: eqsl_qslrdate } = eqsl;
        let Confirmation { rcvd: qsl_rcvd, date: qslrdate } = card;
        let UploadStatus { lotw, eqsl, clublog } = upload;
        let SentState { code: lotw_qsl_sent, date: lotw_qslsdate } = lotw;
        let SentState { code: eqsl_qsl_sent, date: eqsl_qslsdate } = eqsl;
        let SentState { code: clublog_qso_upload_status, date: clublog_qso_upload_date } = clublog;
        let CardSent { state: qsl_sent, date: qslsdate, via: qsl_sent_via, manager: qsl_via } = card_sent;
        let adif_extra =
            adif_extra.as_deref().map(decode_fields).unwrap_or_default().into_iter().map(|Field { name, value }| ExtraField { name, value }).collect();
        let station = Station(overrides);
        Self {
            id, profile_id, qso_time, operator, call, freq_hz, band, mode, rst_sent, rst_rcvd, stx_string, srx_string, stx, srx, state, cnty, grid, name, qth, comment, tx_pwr, sfi, k_index, a_index, prop_mode, sat_name, band_rx, freq_rx, vucc_grids, sota_ref, pota_ref, wwff_ref, iota, dxcc, cont, cqz, ituz, lotw_qsl_rcvd, lotw_qslrdate, eqsl_qsl_rcvd, eqsl_qslrdate, qsl_rcvd, qslrdate, lotw_qsl_sent, lotw_qslsdate, eqsl_qsl_sent, eqsl_qslsdate, clublog_qso_upload_status, clublog_qso_upload_date, qsl_sent, qslsdate, qsl_sent_via, qsl_via, adif_extra, station
        }
    }
}

impl From<Qso> for QsoRecord {
    fn from(q: Qso) -> Self {
        let Qso {
            id, profile_id, qso_time, operator, call, freq_hz, band, mode, rst_sent, rst_rcvd, stx_string, srx_string, stx, srx, state, cnty, grid, name, qth, comment, tx_pwr, sfi, k_index, a_index, prop_mode, sat_name, band_rx, freq_rx, vucc_grids, sota_ref, pota_ref, wwff_ref, iota, dxcc, cont, cqz, ituz, lotw_qsl_rcvd, lotw_qslrdate, eqsl_qsl_rcvd, eqsl_qslrdate, qsl_rcvd, qslrdate, lotw_qsl_sent, lotw_qslsdate, eqsl_qsl_sent, eqsl_qslsdate, clublog_qso_upload_status, clublog_qso_upload_date, qsl_sent, qslsdate, qsl_sent_via, qsl_via, adif_extra, station
        } = q;
        let extra: Vec<Field> = adif_extra.into_iter().map(|ExtraField { name, value }| Field { name, value }).collect();
        Self {
            id,
            profile_id,
            qso_time,
            operator,
            qso: NewQso {
                call, freq_hz, band, mode, rst_sent, rst_rcvd, stx_string, srx_string, stx, srx, state, cnty, grid, name, qth, comment, tx_pwr,
                solar: SolarIndices { sfi, k_index, a_index },
                prop: Propagation { prop_mode, sat_name, band_rx, freq_rx, vucc_grids },
                refs: ContactedRefs { sota_ref, pota_ref, wwff_ref, iota },
                dxcc: DxccFields { dxcc, cont, cqz, ituz },
                overrides: station.0,
            },
            qsl: Confirmations {
                lotw: Confirmation { rcvd: lotw_qsl_rcvd, date: lotw_qslrdate },
                eqsl: Confirmation { rcvd: eqsl_qsl_rcvd, date: eqsl_qslrdate },
                card: Confirmation { rcvd: qsl_rcvd, date: qslrdate },
            },
            upload: UploadStatus {
                lotw: SentState { code: UploadService::Lotw.code_from_adif(lotw_qsl_sent), date: lotw_qslsdate },
                eqsl: SentState { code: UploadService::Eqsl.code_from_adif(eqsl_qsl_sent), date: eqsl_qslsdate },
                clublog: SentState { code: clublog_qso_upload_status, date: clublog_qso_upload_date },
            },
            card_sent: CardSent { state: qsl_sent, date: qslsdate, via: qsl_sent_via, manager: qsl_via },
            adif_extra: encode_fields(&extra),
        }
    }
}

impl From<&LogSnapshot> for Snapshot {
    fn from(s: &LogSnapshot) -> Self {
        let LogSnapshot { profiles, qsos } = s;
        Self { version: VERSION.into(), profiles: profiles.iter().map(Into::into).collect(), qsos: qsos.iter().map(Into::into).collect() }
    }
}

impl From<Snapshot> for LogSnapshot {
    fn from(s: Snapshot) -> Self {
        let Snapshot { version: _, profiles, qsos } = s;
        Self { profiles: profiles.into_iter().map(Into::into).collect(), qsos: qsos.into_iter().map(Into::into).collect() }
    }
}

impl From<&ProfileQuestion> for Question {
    fn from(q: &ProfileQuestion) -> Self {
        let kind = match q.kind {
            QuestionKind::Copy => Kind::Copy,
            QuestionKind::Duplicate => Kind::Duplicate,
        };
        Self { kind, master: (&q.master).into(), slave: (&q.slave).into() }
    }
}

impl From<Question> for ProfileQuestion {
    fn from(q: Question) -> Self {
        let kind = match q.kind {
            Kind::Copy => QuestionKind::Copy,
            Kind::Duplicate => QuestionKind::Duplicate,
        };
        Self { kind, master: q.master.into(), slave: q.slave.into() }
    }
}

impl From<&ProfileDiff> for DifferentProfile {
    fn from(p: &ProfileDiff) -> Self {
        let ProfileDiff { id, name, differences } = p.clone();
        let differences = differences.into_iter().map(|FieldDiff { field, master, slave }| Difference { field, master, slave }).collect();
        Self { id, name, differences }
    }
}

impl From<DifferentProfile> for ProfileDiff {
    fn from(p: DifferentProfile) -> Self {
        let DifferentProfile { id, name, differences } = p;
        let differences = differences.into_iter().map(|Difference { field, master, slave }| FieldDiff { field, master, slave }).collect();
        Self { id, name, differences }
    }
}

#[cfg(test)]
#[path = "sync_api_tests.rs"]
pub(crate) mod tests;
