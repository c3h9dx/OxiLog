//! Repozytoria (design.md, D3): cechy niezależne od bazy i implementacja dla SQLite.
//!
//! Repozytoria tylko zapisują i czytają dane. Reguły ze specyfikacji (walidacja,
//! potwierdzenia, sesja) są w [`crate::logbook`].

use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use futures_util::TryStreamExt;
use sqlx::sqlite::{SqliteArguments, SqliteRow};
use sqlx::{AssertSqlSafe, Row, Sqlite, SqlitePool};
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::qsl::{ContactDetails, DetailsUpdate, MatchRow, QslSource};
use crate::contest::ContestNames;
use crate::model::{CardSent, CardState, CardVia, Confirmation, Confirmations, ContactedRefs, DxccFields, ImportItem, ImportWrite, NewQso, Propagation, QslRcvd, Qso, QsoEdit, QsoProfile, QsoRecord, QsoRow, SentState, SolarIndices, UploadService, UploadStatus, WorkedRow};
use crate::station_fields::{FieldType, STATION_FIELDS};
use crate::sync::{LogSnapshot, ProfileQuestion, ProfilesOutcome, SyncOutcome};
use crate::values::{StationValues, Value};
use crate::vucc::VuccRow;

/// Klucz duplikatu QSO: znak, pasmo, emisja i czas UTC.
pub type DupKey = (String, Option<String>, String, String);

/// Profile QSO.
pub trait ProfileRepository {
    fn insert_profile(&self, p: &QsoProfile) -> impl Future<Output = Result<()>> + Send;
    fn get_profile(&self, id: Uuid) -> impl Future<Output = Result<Option<QsoProfile>>> + Send;
    /// Wszystkie profile, posortowane po nazwie.
    fn list_profiles(&self) -> impl Future<Output = Result<Vec<QsoProfile>>> + Send;
    /// Zapisuje nazwę i pola stacji niezablokowanego profilu. `false`, gdy profil
    /// nie istnieje albo jest zablokowany.
    /// Zapisuje profil, gdy nie jest zablokowany; `None`, gdy go nie zapisano. Przy
    /// `mark_clublog` w tej samej transakcji ustawia `M` w QSO profilu, które dziedziczą znak
    /// stacji i mają stan Club Log `Y`, i zwraca ich liczbę (add-clublog-upload D7).
    fn update_profile(&self, p: &QsoProfile, mark_clublog: bool) -> impl Future<Output = Result<Option<u64>>> + Send;
    /// `false`, gdy profil nie istnieje.
    fn set_profile_locked(&self, id: Uuid, locked: bool) -> impl Future<Output = Result<bool>> + Send;
    fn count_profile_qsos(&self, id: Uuid) -> impl Future<Output = Result<u64>> + Send;
    /// QSO profilu, które dziedziczą co najmniej jedno z podanych pól stacji.
    fn count_qsos_inheriting(&self, id: Uuid, columns: &[&'static str]) -> impl Future<Output = Result<u64>> + Send;
    /// QSO profilu z co najmniej jednym nadpisanym polem stacji.
    fn count_qsos_with_overrides(&self, id: Uuid) -> impl Future<Output = Result<u64>> + Send;
    /// Usuwa nadpisania pól stacji we wszystkich QSO profilu; zwraca liczbę zmienionych QSO.
    fn clear_overrides(&self, id: Uuid) -> impl Future<Output = Result<u64>> + Send;
    /// Usuwa profil razem z jego QSO w jednej transakcji; zwraca liczbę usuniętych QSO.
    fn delete_profile_with_qsos(&self, id: Uuid) -> impl Future<Output = Result<u64>> + Send;
    /// Przepisuje wartości efektywne do QSO profilu, odłącza je i usuwa profil,
    /// w jednej transakcji; zwraca liczbę zachowanych QSO.
    fn delete_profile_keep_qsos(&self, id: Uuid) -> impl Future<Output = Result<u64>> + Send;
}

/// QSO.
pub trait QsoRepository {
    fn insert_qso(&self, q: &QsoRecord) -> impl Future<Output = Result<()>> + Send;
    /// Wstawia paczkę QSO w jednej transakcji (wszystkie albo żadne). `progress` dostaje
    /// liczbę wstawionych dotąd QSO.
    fn insert_qsos(&self, records: &[QsoRecord], progress: Option<&AtomicU64>) -> impl Future<Output = Result<u64>> + Send;
    /// Zapis importu w jednej transakcji z blokadą zapisu (enforce-qso-profile-fields):
    /// rekordy Auto dostają pierwszy w kolejności identyfikatora profil o tych samych polach
    /// stacji (i nazwie, gdy podał ją plik) albo nowy profil z tymi danymi; błąd wycofuje profile i QSO.
    fn insert_import(&self, items: &[ImportItem], contests: &ContestNames, progress: Option<&AtomicU64>) -> impl Future<Output = Result<ImportWrite>> + Send;
    /// Wstawia QSO, jeśli w logu nie ma QSO z tym samym znakiem, czasem, pasmem i emisją
    /// (wielkość liter bez znaczenia); sprawdzenie i wstawienie w jednej transakcji
    /// (add-wsjt-x-udp D6). Zwraca, czy QSO zostało wstawione.
    fn insert_qso_if_new(&self, q: &QsoRecord) -> impl Future<Output = Result<bool>> + Send;
    /// Pola dodatkowe ADIF QSO (kolumna `adif_extra`); `None`, gdy ich brak albo QSO nie istnieje.
    fn adif_extra(&self, id: Uuid) -> impl Future<Output = Result<Option<String>>> + Send;
    /// Klucze duplikatów wszystkich QSO: znak, pasmo (z częstotliwości, gdy brak pasma),
    /// emisja (wszystko wielkimi literami) i czas.
    fn dup_keys(&self) -> impl Future<Output = Result<Vec<DupKey>>> + Send;
    fn get_qso(&self, id: Uuid) -> impl Future<Output = Result<Option<Qso>>> + Send;
    /// Wszystkie QSO, od najstarszego.
    fn profile_qsos(&self, profile: Uuid) -> impl Future<Output = Result<Vec<Qso>>> + Send;
    fn list_qsos(&self) -> impl Future<Output = Result<Vec<Qso>>> + Send;
    /// Zapisuje pola łączności QSO (bez operatora, profilu i pól stacji), stany wysłania
    /// i, gdy podano `Some`, nową wartość pól dodatkowych. `false`, gdy QSO nie istnieje.
    fn update_qso(
        &self,
        id: Uuid,
        e: &QsoEdit,
        upload: &UploadStatus,
        card_sent: &CardSent,
        adif_extra: Option<Option<String>>,
    ) -> impl Future<Output = Result<bool>> + Send;
    fn delete_qso(&self, id: Uuid) -> impl Future<Output = Result<bool>> + Send;
    /// Lekkie wiersze wszystkich QSO, od najstarszego.
    fn list_qso_rows(&self) -> impl Future<Output = Result<Vec<QsoRow>>> + Send;
    fn get_qso_row(&self, id: Uuid) -> impl Future<Output = Result<Option<QsoRow>>> + Send;
    /// Ustawia (`Some`) albo usuwa (`None`) nadpisanie pola stacji. `false`, gdy QSO nie istnieje.
    fn set_qso_override(
        &self,
        id: Uuid,
        column: &'static str,
        value: Option<Value>,
    ) -> impl Future<Output = Result<bool>> + Send;
    /// Identyfikatory i znaki QSO bez kraju DXCC (`dxcc` NULL), w kolejności czasu.
    fn qsos_without_dxcc(&self) -> impl Future<Output = Result<Vec<(Uuid, String)>>> + Send;
    /// Ustawia kraj DXCC w podanych QSO, które nadal go nie mają, w jednej transakcji.
    /// Zwraca liczbę zmienionych QSO.
    fn fill_dxcc(&self, batch: &[(Uuid, DxccFields)]) -> impl Future<Output = Result<u64>> + Send;
    /// Zestawienie „zrobione/potwierdzone” całego logu (add-dxcc D4).
    fn worked_summary(&self) -> impl Future<Output = Result<Vec<WorkedRow>>> + Send;

    /// Dane wszystkich QSO do VUCC (add-vucc-award D7).
    fn vucc_rows(&self) -> impl Future<Output = Result<Vec<VuccRow>>> + Send;
    /// Lekkie wiersze wszystkich QSO do dopasowania potwierdzeń danego rodzaju.
    fn qso_match_rows(&self, source: QslSource) -> impl Future<Output = Result<Vec<MatchRow>>> + Send;
    /// Oznacza potwierdzenie danego rodzaju (`Y` i data `YYYYMMDD`) w podanych QSO, w jednej
    /// transakcji, razem ze zmianami danych korespondenta `details` (add-lotw-qso-details D2);
    /// inne pola zostają bez zmian. Zwraca liczbę potwierdzonych QSO.
    /// Z `sync` = `(serwis, data)` w tej samej transakcji zapisuje chwilę pobrania
    /// potwierdzeń z serwisu (add-online-services D8).
    fn set_confirmations(
        &self,
        source: QslSource,
        items: &[(Uuid, String)],
        details: &[DetailsUpdate],
        sync: Option<(&str, &str)>,
    ) -> impl Future<Output = Result<u64>> + Send;
    /// QSO ze stanem „do wysłania” w serwisie (dla Club Log także `M`), od najstarszego.
    fn pending_uploads(&self, service: UploadService) -> impl Future<Output = Result<Vec<Qso>>> + Send;
    /// Stan „wysłane” z datą `YYYYMMDD` w podanych QSO, w jednej transakcji; usuwa z pól
    /// dodatkowych niepoprawne wartości pól stanu i daty tego serwisu. Zwraca liczbę zmienionych QSO.
    fn mark_uploaded(&self, service: UploadService, ids: &[Uuid], date: &str) -> impl Future<Output = Result<u64>> + Send;
    /// QSO z kartą „w kolejce do druku”, od najstarszego (add-qsl-label-printing D1).
    fn queued_cards(&self) -> impl Future<Output = Result<Vec<Qso>>> + Send;
    /// Karta „wysłana” z datą w tych z podanych QSO, które nadal są w kolejce; wszystkie albo
    /// żadna (add-qsl-label-printing D6). Zwraca liczbę oznaczonych.
    fn mark_cards_sent(&self, ids: &[Uuid], date: &str) -> impl Future<Output = Result<u64>> + Send;
    /// Data ostatniego udanego pobrania potwierdzeń z serwisu.
    fn last_download(&self, service: &str) -> impl Future<Output = Result<Option<String>>> + Send;
}

/// Znani operatorzy logu.
pub trait OperatorRepository {
    /// Dodaje operatora; istniejący znak pozostaje bez zmian.
    fn add_operator(&self, call: &str) -> impl Future<Output = Result<()>> + Send;
    /// Znaki operatorów, alfabetycznie.
    fn list_operators(&self) -> impl Future<Output = Result<Vec<String>>> + Send;
}

/// Repozytoria na bazie SQLite.
#[derive(Debug, Clone)]
pub struct SqliteStore {
    pool: SqlitePool,
}

type Q<'q> = sqlx::query::Query<'q, Sqlite, SqliteArguments>;

/// Lista kolumn pól stacji z prefiksem, np. `p.my_grid, p.my_city`.
fn cols(prefix: &str) -> String {
    STATION_FIELDS.iter().map(|f| format!("{prefix}{}", f.column)).collect::<Vec<_>>().join(", ")
}

/// Dołącza wartości wszystkich pól stacji w kolejności z listy.
fn bind_station<'q>(mut q: Q<'q>, v: &StationValues) -> Q<'q> {
    for f in STATION_FIELDS {
        q = bind_value(q, f.ty, v.get(f.column).cloned());
    }
    q
}

fn bind_value<'q>(q: Q<'q>, ty: FieldType, v: Option<Value>) -> Q<'q> {
    match ty {
        FieldType::Text => q.bind(v.and_then(|v| v.as_text().map(str::to_owned))),
        FieldType::Integer => q.bind(v.and_then(|v| if let Value::Integer(i) = v { Some(i) } else { None })),
    }
}

/// Odczytuje pola stacji z kolumn o tych samych nazwach.
fn read_station(row: &SqliteRow) -> Result<StationValues> {
    let mut v = StationValues::new();
    for f in STATION_FIELDS {
        let value = match f.ty {
            FieldType::Text => row.try_get::<Option<String>, _>(f.column)?.map(Value::Text),
            FieldType::Integer => row.try_get::<Option<i64>, _>(f.column)?.map(Value::Integer),
        };
        if let Some(value) = value {
            v.insert_raw(f.column, value);
        }
    }
    Ok(v)
}

fn parse_id(s: &str) -> Result<Uuid> {
    Uuid::parse_str(s).map_err(|_| Error::Corrupt(format!("invalid id {s}")))
}

fn read_profile(row: &SqliteRow) -> Result<QsoProfile> {
    Ok(QsoProfile {
        id: parse_id(row.try_get("id")?)?,
        name: row.try_get("name")?,
        locked: row.try_get::<i64, _>("locked")? != 0,
        station: read_station(row)?,
    })
}

/// Potwierdzenie z kolumn `*_qsl_rcvd` i daty, którą ma tylko otrzymane.
fn read_qsl(row: &SqliteRow, rcvd: &str, date: &str) -> Result<Confirmation> {
    let code = row.try_get::<Option<String>, _>(rcvd)?.and_then(|v| v.chars().next());
    let rcvd = code.and_then(QslRcvd::from_code).unwrap_or_default();
    Ok(Confirmation { rcvd, date: if rcvd == QslRcvd::Yes { row.try_get(date)? } else { None } })
}

/// Litera kolumny `*_qsl_rcvd`, która nie przyjmuje `NULL`.
fn rcvd_code(c: &Confirmation) -> String {
    c.rcvd.code().to_string()
}

/// Własna karta QSL; literę spoza listy odrzuca baza.
fn read_card_sent(row: &SqliteRow) -> Result<CardSent> {
    let code = |v: Option<String>| v.and_then(|v| v.chars().next());
    Ok(CardSent {
        state: code(row.try_get("qsl_sent")?).and_then(CardState::from_code).unwrap_or_default(),
        date: row.try_get("qslsdate")?,
        via: code(row.try_get("qsl_sent_via")?).and_then(CardVia::from_code),
        manager: row.try_get("qsl_via")?,
    })
}

/// Stan wysłania z kolumn litery i daty (add-online-services D5).
fn read_sent(row: &SqliteRow, service: UploadService) -> Result<SentState> {
    let (code, date) = service.columns();
    let code = row.try_get::<Option<String>, _>(code)?.and_then(|c| c.trim().chars().next()).map(|c| c.to_ascii_uppercase());
    Ok(SentState { code: service.code_from_adif(code), date: row.try_get(date)? })
}

fn read_upload(row: &SqliteRow) -> Result<UploadStatus> {
    Ok(UploadStatus {
        lotw: read_sent(row, UploadService::Lotw)?,
        eqsl: read_sent(row, UploadService::Eqsl)?,
        clublog: read_sent(row, UploadService::ClubLog)?,
    })
}

/// Litera kolumny stanu wysłania. „Do wysłania” to N w LoTW i eQSL, a `NULL` w Club Log
/// (constrain-adif-columns D4).
fn sent_code(upload: &UploadStatus, service: UploadService) -> Option<String> {
    upload.get(service).code.or((service != UploadService::ClubLog).then_some('N')).map(String::from)
}

fn read_solar(row: &SqliteRow) -> Result<SolarIndices> {
    Ok(SolarIndices { sfi: row.try_get("sfi")?, k_index: row.try_get("k_index")?, a_index: row.try_get("a_index")? })
}

fn read_prop(row: &SqliteRow) -> Result<Propagation> {
    Ok(Propagation {
        prop_mode: row.try_get("prop_mode")?,
        sat_name: row.try_get("sat_name")?,
        band_rx: row.try_get("band_rx")?,
        freq_rx: row.try_get("freq_rx")?,
        vucc_grids: row.try_get("vucc_grids")?,
    })
}

fn read_refs(row: &SqliteRow) -> Result<ContactedRefs> {
    Ok(ContactedRefs {
        sota_ref: row.try_get("sota_ref")?,
        pota_ref: row.try_get("pota_ref")?,
        wwff_ref: row.try_get("wwff_ref")?,
        iota: row.try_get("iota")?,
    })
}

fn read_dxcc(row: &SqliteRow) -> Result<DxccFields> {
    Ok(DxccFields {
        dxcc: row.try_get::<Option<i64>, _>("dxcc")?.and_then(|v| u16::try_from(v).ok()),
        cont: row.try_get("cont")?,
        cqz: row.try_get::<Option<i64>, _>("cqz")?.and_then(|v| u8::try_from(v).ok()),
        ituz: row.try_get::<Option<i64>, _>("ituz")?.and_then(|v| u8::try_from(v).ok()),
    })
}

fn read_confirmations(row: &SqliteRow) -> Result<Confirmations> {
    Ok(Confirmations {
        lotw: read_qsl(row, "lotw_qsl_rcvd", "lotw_qslrdate")?,
        eqsl: read_qsl(row, "eqsl_qsl_rcvd", "eqsl_qslrdate")?,
        card: read_qsl(row, "qsl_rcvd", "qslrdate")?,
    })
}

fn read_qso(row: &SqliteRow) -> Result<Qso> {
    let mut overridden = std::collections::BTreeSet::new();
    for f in STATION_FIELDS {
        if row.try_get::<i64, _>(format!("o_{}", f.column).as_str())? != 0 {
            overridden.insert(f.column);
        }
    }
    Ok(Qso {
        id: parse_id(row.try_get("id")?)?,
        profile_id: row.try_get::<Option<String>, _>("profile_id")?.as_deref().map(parse_id).transpose()?,
        call: row.try_get("call")?,
        qso_time: row.try_get("qso_time")?,
        freq_hz: row.try_get("freq_hz")?,
        band: row.try_get("band")?,
        mode: row.try_get("mode")?,
        rst_sent: row.try_get("rst_sent")?,
        rst_rcvd: row.try_get("rst_rcvd")?,
        stx_string: row.try_get("stx_string")?,
        srx_string: row.try_get("srx_string")?,
        stx: row.try_get("stx")?,
        srx: row.try_get("srx")?,
        state: row.try_get("state")?,
        cnty: row.try_get("cnty")?,
        grid: row.try_get("grid")?,
        name: row.try_get("name")?,
        qth: row.try_get("qth")?,
        comment: row.try_get("comment")?,
        tx_pwr: row.try_get("tx_pwr")?,
        solar: read_solar(row)?,
        prop: read_prop(row)?,
        refs: read_refs(row)?,
        dxcc: read_dxcc(row)?,
        qsl: read_confirmations(row)?,
        upload: read_upload(row)?,
        card_sent: read_card_sent(row)?,
        operator: row.try_get("operator")?,
        station: read_station(row)?,
        overridden,
    })
}

/// Flagi nadpisań pól stacji z `qso AS q`.
fn override_flags() -> String {
    STATION_FIELDS.iter().map(|f| format!("(q.{0} IS NOT NULL) AS o_{0}", f.column)).collect::<Vec<_>>().join(", ")
}

/// Odczytuje profile i QSO na jednym połączeniu (add-log-sync-import D1). Wiersz z samej
/// tabeli `qso` ma w kolumnach stacji surowe nadpisania.
async fn read_snapshot(conn: &mut sqlx::SqliteConnection) -> Result<LogSnapshot> {
    let rows = sqlx::query("SELECT * FROM qso_profile ORDER BY id").fetch_all(&mut *conn).await?;
    let profiles = rows.iter().map(read_profile).collect::<Result<_>>()?;
    let sql = format!("SELECT q.*, {} FROM qso AS q ORDER BY q.qso_time, q.id", override_flags());
    let mut qsos = Vec::new();
    let mut rows = sqlx::query(AssertSqlSafe(sql)).fetch(&mut *conn);
    while let Some(row) = rows.try_next().await? {
        qsos.push(record(read_qso(&row)?, row.try_get("adif_extra")?));
    }
    Ok(LogSnapshot { profiles, qsos })
}

/// Rekord do zapisu z QSO odczytanego z surowymi nadpisaniami. Rozkład bez `..`: nowe pole
/// QSO musi trafić do migawki.
fn record(q: Qso, adif_extra: Option<String>) -> QsoRecord {
    let Qso {
        id, profile_id, call, qso_time, freq_hz, band, mode, rst_sent, rst_rcvd, stx_string, srx_string, stx, srx, state, cnty,
        grid, name, qth, comment, tx_pwr, solar, prop, refs, dxcc, qsl, upload, card_sent, operator, station, overridden: _,
    } = q;
    let qso = NewQso {
        call, freq_hz, band, mode, rst_sent, rst_rcvd, stx_string, srx_string, stx, srx, state, cnty, grid, name, qth, comment,
        tx_pwr, solar, prop, refs, dxcc, overrides: station,
    };
    QsoRecord { id, profile_id, qso_time, operator, qso, qsl, upload, card_sent, adif_extra }
}

/// Pola dodatkowe QSO bez pól `names`, w zapisie kolumny `adif_extra`.
async fn extra_without(tx: &mut sqlx::SqliteConnection, id: Uuid, names: &[&str]) -> Result<Option<String>> {
    let old: Option<String> = sqlx::query_scalar("SELECT adif_extra FROM qso WHERE id = ?").bind(id.to_string()).fetch_optional(tx).await?.flatten();
    let fields = old.as_deref().map(crate::adif::decode_fields).unwrap_or_default();
    let kept: Vec<crate::adif::Field> = fields.into_iter().filter(|f| !names.contains(&f.name.as_str())).collect();
    Ok(crate::adif::encode_fields(&kept))
}

/// Zapytanie o QSO: wartości efektywne z `qso_effective` i flagi nadpisań z `qso`.
fn qso_select(where_order: &str) -> String {
    let flags = override_flags();
    format!("SELECT e.*, {flags} FROM qso_effective AS e JOIN qso AS q ON q.id = e.id {where_order}")
}

/// Kolumny wiersza listy poza polami stacji i nazwą profilu.
const ROW_COLUMNS: &str = "e.id, e.profile_id, e.qso_time, e.call, e.freq_hz, e.band, e.mode, e.rst_sent, e.rst_rcvd,
    e.stx_string, e.srx_string, e.stx, e.srx, e.state, e.cnty, e.grid, e.name, e.qth, e.comment, e.tx_pwr,
    e.sfi, e.k_index, e.a_index, e.prop_mode, e.sat_name, e.band_rx, e.freq_rx, e.vucc_grids,
    e.sota_ref, e.pota_ref, e.wwff_ref, e.iota, e.dxcc, e.cont, e.cqz, e.ituz,
    e.lotw_qsl_rcvd, e.lotw_qslrdate, e.eqsl_qsl_rcvd, e.eqsl_qslrdate, e.qsl_rcvd, e.qslrdate,
    e.lotw_qsl_sent, e.lotw_qslsdate, e.eqsl_qsl_sent, e.eqsl_qslsdate,
    e.clublog_qso_upload_status, e.clublog_qso_upload_date, e.operator";

/// Zapytanie o wiersze listy QSO. Maska nadpisań ma bit na pozycję w `STATION_FIELDS`.
fn row_select(where_order: &str) -> String {
    let mask: Vec<_> =
        STATION_FIELDS.iter().enumerate().map(|(bit, f)| format!("((q.{} IS NOT NULL) << {bit})", f.column)).collect();
    format!(
        "SELECT {ROW_COLUMNS}, {}, p.name AS profile_name, ({}) AS overridden
         FROM qso_effective AS e
         JOIN qso AS q ON q.id = e.id
         LEFT JOIN qso_profile AS p ON p.id = e.profile_id
         {where_order}",
        cols("e."),
        mask.join(" | ")
    )
}

/// Pola stacji wspólne dla wierszy bez nadpisań, według profilu (add-qso-table-columns D2).
type SharedStations = HashMap<Option<Uuid>, Arc<StationValues>>;

fn read_row(row: &SqliteRow, shared: &mut SharedStations) -> Result<QsoRow> {
    let profile_id = row.try_get::<Option<String>, _>("profile_id")?.as_deref().map(parse_id).transpose()?;
    let mask: i64 = row.try_get("overridden")?;
    let overridden = u16::try_from(mask).map_err(|_| Error::Corrupt(format!("invalid override mask {mask}")))?;
    let station = match shared.get(&profile_id) {
        Some(station) if overridden == 0 => station.clone(),
        _ => {
            let station = Arc::new(read_station(row)?);
            if overridden == 0 {
                shared.insert(profile_id, station.clone());
            }
            station
        }
    };
    Ok(QsoRow {
        id: parse_id(row.try_get("id")?)?,
        qso_time: row.try_get("qso_time")?,
        call: row.try_get("call")?,
        freq_hz: row.try_get("freq_hz")?,
        band: row.try_get("band")?,
        mode: row.try_get("mode")?,
        rst_sent: row.try_get("rst_sent")?,
        rst_rcvd: row.try_get("rst_rcvd")?,
        stx_string: row.try_get("stx_string")?,
        srx_string: row.try_get("srx_string")?,
        stx: row.try_get("stx")?,
        srx: row.try_get("srx")?,
        state: row.try_get("state")?,
        cnty: row.try_get("cnty")?,
        grid: row.try_get("grid")?,
        name: row.try_get("name")?,
        qth: row.try_get("qth")?,
        comment: row.try_get("comment")?,
        tx_pwr: row.try_get("tx_pwr")?,
        solar: read_solar(row)?,
        prop: read_prop(row)?,
        refs: read_refs(row)?,
        dxcc: read_dxcc(row)?,
        qsl: read_confirmations(row)?,
        upload: read_upload(row)?,
        operator: row.try_get("operator")?,
        profile_id,
        profile_name: row.try_get("profile_name")?,
        station,
        overridden,
    })
}

/// Zapytanie wstawiające QSO ze wszystkimi kolumnami zapisu.
fn profile_insert_query(p: &QsoProfile) -> Q<'_> {
    let sql = format!(
        "INSERT INTO qso_profile (id, name, locked, {}) VALUES (?, ?, ?{})",
        cols(""),
        ", ?".repeat(STATION_FIELDS.len())
    );
    let q = sqlx::query(AssertSqlSafe(sql)).bind(p.id.to_string()).bind(p.name.clone()).bind(i64::from(p.locked));
    bind_station(q, &p.station)
}

/// Nazwa profilu tworzonego przez import Auto (name-import-profiles-by-contest D2): nazwa
/// zawodów albo ich identyfikator, a gdy jest zajęta, z dopisanym znakiem i lokatorem. Bez
/// zawodów sam znak i lokator. Ostatnia próba dodaje kolejny wolny numer.
fn auto_profile_name(station: &StationValues, taken: &[QsoProfile], contests: &ContestNames) -> String {
    let free = |name: &str| !taken.iter().any(|p| p.name == name);
    let contest = station.text("contest_id").map(|id| contests.get(id).map_or(id, String::as_str));
    if let Some(name) = contest.filter(|name| free(name)) {
        return name.to_owned();
    }
    let base = [contest, station.text("station_call"), station.text("my_grid")].into_iter().flatten().collect::<Vec<_>>().join(" ");
    if free(&base) {
        return base;
    }
    (2..).map(|n| format!("{base} {n}")).find(|name| free(name)).expect("wolna nazwa")
}

fn insert_query(r: &QsoRecord) -> Q<'_> {
    let sql = format!(
        "INSERT INTO qso (id, profile_id, call, qso_time, freq_hz, band, mode, rst_sent, rst_rcvd, grid, name, qth, comment, tx_pwr, sfi, k_index, a_index,
             prop_mode, sat_name, band_rx, freq_rx, vucc_grids,
             sota_ref, pota_ref, wwff_ref, iota, dxcc, cont, cqz, ituz, stx_string, srx_string, stx, srx, state, cnty, operator,
             lotw_qsl_rcvd, lotw_qslrdate, eqsl_qsl_rcvd, eqsl_qslrdate, qsl_rcvd, qslrdate,
             lotw_qsl_sent, lotw_qslsdate, eqsl_qsl_sent, eqsl_qslsdate, clublog_qso_upload_status, clublog_qso_upload_date,
             qsl_sent, qslsdate, qsl_sent_via, qsl_via, adif_extra, {})
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?{})",
        cols(""),
        ", ?".repeat(STATION_FIELDS.len())
    );
    let q = sqlx::query(AssertSqlSafe(sql))
        .bind(r.id.to_string())
        .bind(r.profile_id.map(|p| p.to_string()))
        .bind(r.qso.call.clone())
        .bind(r.qso_time.clone())
        .bind(r.qso.freq_hz)
        .bind(r.qso.band.clone())
        .bind(r.qso.mode.clone())
        .bind(r.qso.rst_sent.clone())
        .bind(r.qso.rst_rcvd.clone())
        .bind(r.qso.grid.clone())
        .bind(r.qso.name.clone())
        .bind(r.qso.qth.clone())
        .bind(r.qso.comment.clone())
        .bind(r.qso.tx_pwr)
        .bind(r.qso.solar.sfi)
        .bind(r.qso.solar.k_index)
        .bind(r.qso.solar.a_index)
        .bind(r.qso.prop.prop_mode.clone())
        .bind(r.qso.prop.sat_name.clone())
        .bind(r.qso.prop.band_rx.clone())
        .bind(r.qso.prop.freq_rx)
        .bind(r.qso.prop.vucc_grids.clone())
        .bind(r.qso.refs.sota_ref.clone())
        .bind(r.qso.refs.pota_ref.clone())
        .bind(r.qso.refs.wwff_ref.clone())
        .bind(r.qso.refs.iota.clone())
        .bind(r.qso.dxcc.dxcc.map(i64::from))
        .bind(r.qso.dxcc.cont.clone())
        .bind(r.qso.dxcc.cqz.map(i64::from))
        .bind(r.qso.dxcc.ituz.map(i64::from))
        .bind(r.qso.stx_string.clone())
        .bind(r.qso.srx_string.clone())
        .bind(r.qso.stx)
        .bind(r.qso.srx)
        .bind(r.qso.state.clone())
        .bind(r.qso.cnty.clone())
        .bind(r.operator.clone())
        .bind(rcvd_code(&r.qsl.lotw))
        .bind(r.qsl.lotw.date.clone())
        .bind(rcvd_code(&r.qsl.eqsl))
        .bind(r.qsl.eqsl.date.clone())
        .bind(rcvd_code(&r.qsl.card))
        .bind(r.qsl.card.date.clone())
        .bind(sent_code(&r.upload, UploadService::Lotw))
        .bind(r.upload.lotw.date.clone())
        .bind(sent_code(&r.upload, UploadService::Eqsl))
        .bind(r.upload.eqsl.date.clone())
        .bind(sent_code(&r.upload, UploadService::ClubLog))
        .bind(r.upload.clublog.date.clone())
        .bind(r.card_sent.state.code().to_string())
        .bind(r.card_sent.date.clone())
        .bind(r.card_sent.via.map(|v| v.code().to_string()))
        .bind(r.card_sent.manager.clone())
        .bind(r.adif_extra.clone());
    bind_station(q, &r.qso.overrides)
}

impl SqliteStore {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Profile i QSO odczytane w jednej transakcji, więc równoczesny zapis nie rozdzieli QSO
    /// od jego profilu.
    pub(crate) async fn snapshot(&self) -> Result<LogSnapshot> {
        let mut tx = self.pool.begin().await?;
        let snapshot = read_snapshot(&mut tx).await?;
        tx.commit().await?;
        Ok(snapshot)
    }

    /// Plan i zapis importu w jednej transakcji z blokadą zapisu (add-log-sync-import D5);
    /// bez zgody i po błędzie transakcja jest wycofywana.
    pub(crate) async fn sync_import(&self, slave: &LogSnapshot, approved: &[ProfileQuestion]) -> Result<SyncOutcome> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let master = read_snapshot(&mut tx).await?;
        let plan = crate::sync::plan(&master, slave)?;
        if !crate::sync::is_approved(&plan.questions, approved) {
            return Ok(SyncOutcome::NeedsApproval(plan.questions));
        }
        for p in &plan.profiles {
            profile_insert_query(p).execute(&mut *tx).await?;
        }
        for r in &plan.qsos {
            insert_query(r).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(SyncOutcome::Done(plan.report))
    }

    /// Przyjęcie profili na slave w jednej transakcji (add-log-sync-import D7).
    pub(crate) async fn receive_profiles(&self, sent: &[QsoProfile], approved: &[ProfileQuestion]) -> Result<ProfilesOutcome> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let rows = sqlx::query("SELECT * FROM qso_profile ORDER BY id").fetch_all(&mut *tx).await?;
        let present = rows.iter().map(read_profile).collect::<Result<Vec<_>>>()?;
        let plan = crate::sync::plan_profiles(&present, sent)?;
        if !crate::sync::is_approved(&plan.questions, approved) {
            return Ok(ProfilesOutcome::NeedsApproval(plan.questions));
        }
        for p in &plan.profiles {
            profile_insert_query(p).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(ProfilesOutcome::Done { created: plan.profiles.len() as u64, already_present: plan.already_present })
    }
}

impl ProfileRepository for SqliteStore {
    async fn insert_profile(&self, p: &QsoProfile) -> Result<()> {
        profile_insert_query(p).execute(&self.pool).await?;
        Ok(())
    }

    async fn get_profile(&self, id: Uuid) -> Result<Option<QsoProfile>> {
        let row = sqlx::query("SELECT * FROM qso_profile WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await?;
        row.as_ref().map(read_profile).transpose()
    }

    async fn list_profiles(&self) -> Result<Vec<QsoProfile>> {
        let rows = sqlx::query("SELECT * FROM qso_profile ORDER BY name, id").fetch_all(&self.pool).await?;
        rows.iter().map(read_profile).collect()
    }

    async fn update_profile(&self, p: &QsoProfile, mark_clublog: bool) -> Result<Option<u64>> {
        let set = STATION_FIELDS.iter().map(|f| format!("{} = ?", f.column)).collect::<Vec<_>>().join(", ");
        let sql = format!("UPDATE qso_profile SET name = ?, {set} WHERE id = ? AND locked = 0");
        let mut tx = self.pool.begin().await?;
        let q = sqlx::query(AssertSqlSafe(sql)).bind(p.name.clone());
        let r = bind_station(q, &p.station).bind(p.id.to_string()).execute(&mut *tx).await?;
        if r.rows_affected() != 1 {
            return Ok(None);
        }
        let mut marked = 0;
        if mark_clublog {
            marked = sqlx::query(
                "UPDATE qso SET clublog_qso_upload_status = 'M' \
                 WHERE profile_id = ? AND station_call IS NULL AND UPPER(TRIM(clublog_qso_upload_status)) = 'Y'",
            )
            .bind(p.id.to_string())
            .execute(&mut *tx)
            .await?
            .rows_affected();
        }
        tx.commit().await?;
        Ok(Some(marked))
    }

    async fn set_profile_locked(&self, id: Uuid, locked: bool) -> Result<bool> {
        let r = sqlx::query("UPDATE qso_profile SET locked = ? WHERE id = ?")
            .bind(i64::from(locked))
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(r.rows_affected() == 1)
    }

    async fn count_profile_qsos(&self, id: Uuid) -> Result<u64> {
        let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM qso WHERE profile_id = ?")
            .bind(id.to_string())
            .fetch_one(&self.pool)
            .await?;
        Ok(n as u64)
    }

    async fn count_qsos_inheriting(&self, id: Uuid, columns: &[&'static str]) -> Result<u64> {
        if columns.is_empty() {
            return Ok(0);
        }
        // Nazwy kolumn pochodzą wyłącznie z listy pól stacji.
        debug_assert!(columns.iter().all(|c| crate::station_fields::by_column(c).is_some()));
        let any_null = columns.iter().map(|c| format!("{c} IS NULL")).collect::<Vec<_>>().join(" OR ");
        let sql = format!("SELECT COUNT(*) FROM qso WHERE profile_id = ? AND ({any_null})");
        let n: i64 = sqlx::query_scalar(AssertSqlSafe(sql)).bind(id.to_string()).fetch_one(&self.pool).await?;
        Ok(n as u64)
    }

    async fn count_qsos_with_overrides(&self, id: Uuid) -> Result<u64> {
        let any = STATION_FIELDS.iter().map(|f| format!("{} IS NOT NULL", f.column)).collect::<Vec<_>>().join(" OR ");
        let sql = format!("SELECT COUNT(*) FROM qso WHERE profile_id = ? AND ({any})");
        let n: i64 = sqlx::query_scalar(AssertSqlSafe(sql)).bind(id.to_string()).fetch_one(&self.pool).await?;
        Ok(n as u64)
    }

    async fn clear_overrides(&self, id: Uuid) -> Result<u64> {
        let set = STATION_FIELDS.iter().map(|f| format!("{} = NULL", f.column)).collect::<Vec<_>>().join(", ");
        let any = STATION_FIELDS.iter().map(|f| format!("{} IS NOT NULL", f.column)).collect::<Vec<_>>().join(" OR ");
        let sql = format!("UPDATE qso SET {set} WHERE profile_id = ? AND ({any})");
        let r = sqlx::query(AssertSqlSafe(sql)).bind(id.to_string()).execute(&self.pool).await?;
        Ok(r.rows_affected())
    }

    async fn delete_profile_with_qsos(&self, id: Uuid) -> Result<u64> {
        let mut tx = self.pool.begin().await?;
        let r = sqlx::query("DELETE FROM qso WHERE profile_id = ?").bind(id.to_string()).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM qso_profile WHERE id = ?").bind(id.to_string()).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(r.rows_affected())
    }

    async fn delete_profile_keep_qsos(&self, id: Uuid) -> Result<u64> {
        let set = STATION_FIELDS
            .iter()
            .map(|f| format!("{0} = COALESCE({0}, (SELECT p.{0} FROM qso_profile AS p WHERE p.id = qso.profile_id))", f.column))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!("UPDATE qso SET {set}, profile_id = NULL WHERE profile_id = ?");
        let mut tx = self.pool.begin().await?;
        let r = sqlx::query(AssertSqlSafe(sql)).bind(id.to_string()).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM qso_profile WHERE id = ?").bind(id.to_string()).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(r.rows_affected())
    }
}

impl SqliteStore {
    /// QSO profilu do stanu zawodów z wartościami efektywnymi (nadpisania QSO albo profil),
    /// od najstarszego; o zaliczeniu do zawodów decyduje `contest_id` (add-contest-score-window).
    pub(crate) async fn contest_qsos(&self, profile: Uuid) -> Result<Vec<crate::contest::ContestQso>> {
        let mut rows = sqlx::query(
            "SELECT call, band, mode, dxcc, cont, cqz, ituz, stx, srx_string, contest_id,
                    station_call, my_dxcc, my_cq_zone, my_itu_zone
             FROM qso_effective WHERE profile_id = ? ORDER BY qso_time, id",
        )
        .bind(profile.to_string())
        .fetch(&self.pool);
        let small = |row: &SqliteRow, column: &str| -> Result<Option<i64>> { Ok(row.try_get::<Option<i64>, _>(column)?) };
        let mut qsos = Vec::new();
        while let Some(row) = rows.try_next().await? {
            let u16_of = |column| -> Result<Option<u16>> { Ok(small(&row, column)?.and_then(|v| u16::try_from(v).ok())) };
            let u8_of = |column| -> Result<Option<u8>> { Ok(small(&row, column)?.and_then(|v| u8::try_from(v).ok())) };
            qsos.push(crate::contest::ContestQso {
                call: row.try_get("call")?,
                band: row.try_get("band")?,
                mode: row.try_get("mode")?,
                // DXCC 0 to w zawodach brak kraju (accept-dxcc-zero D2).
                dxcc: u16_of("dxcc")?.filter(|n| *n != 0),
                cont: row.try_get("cont")?,
                cqz: u8_of("cqz")?,
                ituz: u8_of("ituz")?,
                serial: row.try_get("stx")?,
                exchange: row.try_get("srx_string")?,
                contest_id: row.try_get("contest_id")?,
                station: crate::contest::StationSide {
                    call: row.try_get("station_call")?,
                    dxcc: u16_of("my_dxcc")?,
                    cqz: u8_of("my_cq_zone")?,
                    ituz: u8_of("my_itu_zone")?,
                },
            });
        }
        Ok(qsos)
    }

    /// Odczyt QSO do eksportu ADIF z polami dodatkowymi, od najstarszego: wszystkie albo podane
    /// (paczkami po 500, kolejność czasu w obrębie paczki). Każde QSO trafia do `f`.
    pub(crate) async fn export_rows(
        &self,
        ids: Option<&[Uuid]>,
        f: &mut dyn FnMut(Qso, Option<String>) -> Result<()>,
    ) -> Result<()> {
        let one = |row: &SqliteRow| -> Result<(Qso, Option<String>)> { Ok((read_qso(row)?, row.try_get("adif_extra")?)) };
        match ids {
            None => {
                let mut rows = sqlx::query(AssertSqlSafe(qso_select("ORDER BY e.qso_time, e.id"))).fetch(&self.pool);
                while let Some(row) = rows.try_next().await? {
                    let (q, extra) = one(&row)?;
                    f(q, extra)?;
                }
            }
            Some(ids) => {
                for chunk in ids.chunks(500) {
                    let marks = vec!["?"; chunk.len()].join(", ");
                    let sql = qso_select(&format!("WHERE e.id IN ({marks}) ORDER BY e.qso_time, e.id"));
                    let mut q = sqlx::query(AssertSqlSafe(sql));
                    for id in chunk {
                        q = q.bind(id.to_string());
                    }
                    for row in q.fetch_all(&self.pool).await? {
                        let (q, extra) = one(&row)?;
                        f(q, extra)?;
                    }
                }
            }
        }
        Ok(())
    }

    pub(crate) async fn qso_modes_for(&self, call: &str, band: &str, profile: Uuid) -> Result<Vec<String>> {
        Ok(sqlx::query_scalar("SELECT DISTINCT mode FROM qso WHERE call = ? AND band = ? AND profile_id = ?")
            .bind(call)
            .bind(band)
            .bind(profile.to_string())
            .fetch_all(&self.pool)
            .await?)
    }
}

impl QsoRepository for SqliteStore {
    async fn qsos_without_dxcc(&self) -> Result<Vec<(Uuid, String)>> {
        let rows: Vec<(String, String)> =
            sqlx::query_as("SELECT id, call FROM qso WHERE dxcc IS NULL ORDER BY qso_time, id").fetch_all(&self.pool).await?;
        rows.into_iter().map(|(id, call)| Ok((parse_id(&id)?, call))).collect()
    }

    async fn worked_summary(&self) -> Result<Vec<WorkedRow>> {
        // Częstotliwość tylko dla QSO bez pasma, żeby grupowanie nie rozbijało się na kHz.
        let sql = "SELECT dxcc, band, CASE WHEN band IS NULL THEN freq_hz END AS freq, mode, cqz,
                          UPPER(cont) AS cnt, NULLIF(UPPER(TRIM(state)), '') AS st,
                          sota_ref, pota_ref, wwff_ref, iota,
                          MAX(IFNULL(lotw_qsl_rcvd, '') = 'Y' OR IFNULL(qsl_rcvd, '') = 'Y') AS confirmed,
                          MAX(IFNULL(eqsl_qsl_rcvd, '') = 'Y') AS eqsl,
                          COUNT(*) AS qsos, MIN(qso_time) AS first,
                          COALESCE(q.station_call, p.station_call) AS own_call
                   FROM qso q LEFT JOIN qso_profile p ON p.id = q.profile_id
                   GROUP BY dxcc, band, freq, mode, cqz, cnt, st, sota_ref, pota_ref, wwff_ref, iota, own_call";
        let mut out = Vec::new();
        let mut rows = sqlx::query(sql).fetch(&self.pool);
        while let Some(row) = rows.try_next().await? {
            let band: Option<String> = row.try_get("band")?;
            let freq: Option<i64> = row.try_get("freq")?;
            out.push(WorkedRow {
                dxcc: row.try_get::<Option<i64>, _>("dxcc")?.and_then(|v| u16::try_from(v).ok()),
                band: band.map(|b| b.to_uppercase()).or_else(|| freq.and_then(crate::band::band_for_freq).map(str::to_owned)),
                mode: row.try_get("mode")?,
                cqz: row.try_get::<Option<i64>, _>("cqz")?.and_then(|v| u8::try_from(v).ok()),
                cont: row.try_get("cnt")?,
                state: row.try_get("st")?,
                refs: ContactedRefs {
                    sota_ref: row.try_get("sota_ref")?,
                    pota_ref: row.try_get("pota_ref")?,
                    wwff_ref: row.try_get("wwff_ref")?,
                    iota: row.try_get("iota")?,
                },
                confirmed: row.try_get::<i64, _>("confirmed")? != 0,
                eqsl: row.try_get::<i64, _>("eqsl")? != 0,
                qsos: u32::try_from(row.try_get::<i64, _>("qsos")?).unwrap_or(u32::MAX),
                first: row.try_get("first")?,
                station_call: row.try_get("own_call")?,
            });
        }
        Ok(out)
    }

    async fn vucc_rows(&self) -> Result<Vec<VuccRow>> {
        let sql = "SELECT id, qso_time, band, freq_hz, prop_mode, band_rx, freq_rx, grid, vucc_grids, my_grid, my_vucc_grids, profile_id, station_call,
                          (IFNULL(lotw_qsl_rcvd, '') = 'Y' OR IFNULL(qsl_rcvd, '') = 'Y') AS confirmed
                   FROM qso_effective";
        let mut out = Vec::new();
        let mut rows = sqlx::query(sql).fetch(&self.pool);
        while let Some(row) = rows.try_next().await? {
            out.push(VuccRow {
                id: parse_id(row.try_get("id")?)?,
                qso_time: row.try_get("qso_time")?,
                band: row.try_get("band")?,
                freq_hz: row.try_get("freq_hz")?,
                prop_mode: row.try_get("prop_mode")?,
                band_rx: row.try_get("band_rx")?,
                freq_rx: row.try_get("freq_rx")?,
                grid: row.try_get("grid")?,
                vucc_grids: row.try_get("vucc_grids")?,
                my_grid: row.try_get("my_grid")?,
                my_vucc_grids: row.try_get("my_vucc_grids")?,
                profile_id: row.try_get::<Option<String>, _>("profile_id")?.as_deref().map(parse_id).transpose()?,
                confirmed: row.try_get::<i64, _>("confirmed")? != 0,
                station_call: row.try_get("station_call")?,
            });
        }
        Ok(out)
    }

    async fn qso_match_rows(&self, source: QslSource) -> Result<Vec<MatchRow>> {
        let rcvd = match source {
            QslSource::Lotw => "lotw_qsl_rcvd",
            QslSource::Eqsl => "eqsl_qsl_rcvd",
        };
        let sql = format!("SELECT id, call, qso_time, band, freq_hz, mode, dxcc, cqz, ituz, grid, state, cnty, iota,
                    prop_mode, sat_name, vucc_grids, band_rx, freq_rx, {rcvd} AS rcvd FROM qso");
        let mut out = Vec::new();
        let mut rows = sqlx::query(AssertSqlSafe(sql)).fetch(&self.pool);
        while let Some(row) = rows.try_next().await? {
            let time: String = row.try_get("qso_time")?;
            let Some(time) = crate::time::parse_utc(&time) else { continue };
            let band: Option<String> = row.try_get("band")?;
            let freq: Option<i64> = row.try_get("freq_hz")?;
            let mode: String = row.try_get("mode")?;
            out.push(MatchRow {
                id: parse_id(row.try_get("id")?)?,
                call: row.try_get("call")?,
                time,
                band: band.or_else(|| freq.and_then(crate::band::band_for_freq).map(str::to_owned)),
                group: crate::band::mode_group(&mode),
                mode,
                confirmed: row.try_get::<Option<String>, _>("rcvd")?.is_some_and(|v| v == "Y"),
                details: ContactDetails {
                    dxcc: row.try_get::<Option<i64>, _>("dxcc")?.and_then(|v| u16::try_from(v).ok()),
                    cqz: row.try_get::<Option<i64>, _>("cqz")?.and_then(|v| u8::try_from(v).ok()),
                    ituz: row.try_get::<Option<i64>, _>("ituz")?.and_then(|v| u8::try_from(v).ok()),
                    grid: row.try_get("grid")?,
                    state: row.try_get("state")?,
                    cnty: row.try_get("cnty")?,
                    iota: row.try_get("iota")?,
                    prop_mode: row.try_get("prop_mode")?,
                    sat_name: row.try_get("sat_name")?,
                    vucc_grids: row.try_get("vucc_grids")?,
                },
                band_rx: row.try_get("band_rx")?,
                freq_rx: row.try_get("freq_rx")?,
            });
        }
        Ok(out)
    }

    async fn set_confirmations(
        &self,
        source: QslSource,
        items: &[(Uuid, String)],
        details: &[DetailsUpdate],
        sync: Option<(&str, &str)>,
    ) -> Result<u64> {
        let sql = match source {
            QslSource::Lotw => "UPDATE qso SET lotw_qsl_rcvd = 'Y', lotw_qslrdate = ? WHERE id = ?",
            QslSource::Eqsl => "UPDATE qso SET eqsl_qsl_rcvd = 'Y', eqsl_qslrdate = ? WHERE id = ?",
        };
        let mut tx = self.pool.begin().await?;
        let mut n = 0;
        for (id, date) in items {
            n += sqlx::query(sql).bind(date).bind(id.to_string()).execute(&mut *tx).await?.rows_affected();
        }
        for d in details {
            sqlx::query(
                "UPDATE qso SET cont = CASE WHEN ?1 IS NULL THEN cont ELSE ?2 END, dxcc = COALESCE(?1, dxcc),
                     cqz = COALESCE(?3, cqz), ituz = COALESCE(?4, ituz), grid = COALESCE(?5, grid),
                     state = COALESCE(?6, state), cnty = COALESCE(?7, cnty), iota = COALESCE(?8, iota),
                     prop_mode = COALESCE(?9, prop_mode), sat_name = COALESCE(?10, sat_name), vucc_grids = COALESCE(?11, vucc_grids)
                 WHERE id = ?12",
            )
            .bind(d.set.dxcc.map(i64::from))
            .bind(&d.cont)
            .bind(d.set.cqz.map(i64::from))
            .bind(d.set.ituz.map(i64::from))
            .bind(&d.set.grid)
            .bind(&d.set.state)
            .bind(&d.set.cnty)
            .bind(&d.set.iota)
            .bind(&d.set.prop_mode)
            .bind(&d.set.sat_name)
            .bind(&d.set.vucc_grids)
            .bind(d.id.to_string())
            .execute(&mut *tx)
            .await?;
        }
        if let Some((service, at)) = sync {
            sqlx::query("INSERT INTO service_sync (service, last_download) VALUES (?, ?) ON CONFLICT (service) DO UPDATE SET last_download = excluded.last_download")
                .bind(service)
                .bind(at)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(n)
    }

    async fn pending_uploads(&self, service: UploadService) -> Result<Vec<Qso>> {
        let (code, _) = service.columns();
        // Litery bez stanu „wysłane” i „nie wysyłać” (SentState::view).
        let done = match service {
            UploadService::Lotw | UploadService::Eqsl => "'Y', 'I'",
            UploadService::ClubLog => "'Y', 'N'",
        };
        let sql = qso_select(&format!("WHERE e.{code} IS NULL OR UPPER(SUBSTR(TRIM(e.{code}), 1, 1)) NOT IN ({done}) ORDER BY e.qso_time, e.id"));
        let rows = sqlx::query(AssertSqlSafe(sql)).fetch_all(&self.pool).await?;
        rows.iter().map(read_qso).collect()
    }

    async fn mark_uploaded(&self, service: UploadService, ids: &[Uuid], date: &str) -> Result<u64> {
        let (code, date_col) = service.columns();
        let (status_field, date_field) = service.adif_fields();
        let sql = format!("UPDATE qso SET {code} = 'Y', {date_col} = ?, adif_extra = ? WHERE id = ?");
        let mut tx = self.pool.begin().await?;
        let mut n = 0;
        for id in ids {
            let kept = extra_without(&mut tx, *id, &[status_field, date_field]).await?;
            n += sqlx::query(AssertSqlSafe(sql.clone()))
                .bind(date)
                .bind(kept)
                .bind(id.to_string())
                .execute(&mut *tx)
                .await?
                .rows_affected();
        }
        tx.commit().await?;
        Ok(n)
    }

    async fn queued_cards(&self) -> Result<Vec<Qso>> {
        let sql = qso_select("WHERE e.qsl_sent = 'Q' ORDER BY e.qso_time, e.id");
        sqlx::query(AssertSqlSafe(sql)).fetch_all(&self.pool).await?.iter().map(read_qso).collect()
    }

    async fn mark_cards_sent(&self, ids: &[Uuid], date: &str) -> Result<u64> {
        let mut tx = self.pool.begin().await?;
        let mut n = 0;
        for id in ids {
            let kept = extra_without(&mut tx, *id, &["QSL_SENT", "QSLSDATE"]).await?;
            n += sqlx::query("UPDATE qso SET qsl_sent = 'Y', qslsdate = ?, adif_extra = ? WHERE id = ? AND qsl_sent = 'Q'")
                .bind(date)
                .bind(kept)
                .bind(id.to_string())
                .execute(&mut *tx)
                .await?
                .rows_affected();
        }
        tx.commit().await?;
        Ok(n)
    }

    async fn last_download(&self, service: &str) -> Result<Option<String>> {
        Ok(sqlx::query_scalar("SELECT last_download FROM service_sync WHERE service = ?").bind(service).fetch_optional(&self.pool).await?)
    }

    async fn fill_dxcc(&self, batch: &[(Uuid, DxccFields)]) -> Result<u64> {
        let mut tx = self.pool.begin().await?;
        let mut n = 0;
        for (id, d) in batch {
            let r = sqlx::query("UPDATE qso SET dxcc = ?, cont = ?, cqz = ?, ituz = ? WHERE id = ? AND dxcc IS NULL")
                .bind(d.dxcc.map(i64::from))
                .bind(d.cont.clone())
                .bind(d.cqz.map(i64::from))
                .bind(d.ituz.map(i64::from))
                .bind(id.to_string())
                .execute(&mut *tx)
                .await?;
            n += r.rows_affected();
        }
        tx.commit().await?;
        Ok(n)
    }

    async fn insert_qso(&self, r: &QsoRecord) -> Result<()> {
        insert_query(r).execute(&self.pool).await?;
        Ok(())
    }

    async fn insert_qsos(&self, records: &[QsoRecord], progress: Option<&AtomicU64>) -> Result<u64> {
        let mut tx = self.pool.begin().await?;
        for (i, r) in records.iter().enumerate() {
            insert_query(r).execute(&mut *tx).await?;
            if let Some(p) = progress {
                p.store(i as u64 + 1, Ordering::Relaxed);
            }
        }
        tx.commit().await?;
        Ok(records.len() as u64)
    }

    async fn insert_import(&self, items: &[ImportItem], contests: &ContestNames, progress: Option<&AtomicU64>) -> Result<ImportWrite> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        // Profile czytane w transakcji: równoległy import czeka na blokadę i widzi profile
        // utworzone tutaj.
        let mut profiles: Vec<QsoProfile> = if items.iter().any(|i| i.auto) {
            let rows = sqlx::query("SELECT * FROM qso_profile ORDER BY id").fetch_all(&mut *tx).await?;
            rows.iter().map(read_profile).collect::<Result<_>>()?
        } else {
            Vec::new()
        };
        let mut out = ImportWrite::default();
        for (i, item) in items.iter().enumerate() {
            if item.auto {
                let mut r = item.record.clone();
                // QSO dziedziczy wszystkie dane stacji z dopasowanego profilu.
                let key = std::mem::take(&mut r.qso.overrides);
                let name = item.profile_name.as_deref();
                let profile = match profiles.iter().find(|p| name.is_none_or(|n| p.name == n) && p.station.same_as(&key)) {
                    Some(p) => p.id,
                    None => {
                        // Nazwa z pliku bez dopisku, także zajęta: następny plik ma do niej pasować.
                        let name = name.map_or_else(|| auto_profile_name(&key, &profiles, contests), str::to_owned);
                        let p = QsoProfile { id: crate::model::new_id(), name, locked: false, station: key };
                        profile_insert_query(&p).execute(&mut *tx).await?;
                        out.profiles_created += 1;
                        let id = p.id;
                        profiles.push(p);
                        id
                    }
                };
                r.profile_id = Some(profile);
                insert_query(&r).execute(&mut *tx).await?;
            } else {
                insert_query(&item.record).execute(&mut *tx).await?;
            }
            out.imported += 1;
            if let Some(p) = progress {
                p.store(i as u64 + 1, Ordering::Relaxed);
            }
        }
        tx.commit().await?;
        Ok(out)
    }

    async fn insert_qso_if_new(&self, r: &QsoRecord) -> Result<bool> {
        // IMMEDIATE: blokada zapisu od początku, więc równoczesne zapisy tego samego QSO
        // sprawdzają duplikat po kolei.
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let band = r.qso.band.as_deref().map(str::to_owned).or_else(|| r.qso.freq_hz.and_then(crate::band::band_for_freq).map(str::to_owned));
        let same: Option<i64> = sqlx::query_scalar(
            "SELECT 1 FROM qso WHERE upper(call) = upper(?) AND qso_time = ? AND upper(mode) = upper(?) AND upper(coalesce(band, '')) = upper(?) LIMIT 1",
        )
        .bind(&r.qso.call)
        .bind(&r.qso_time)
        .bind(&r.qso.mode)
        .bind(band.unwrap_or_default())
        .fetch_optional(&mut *tx)
        .await?;
        if same.is_some() {
            return Ok(false);
        }
        insert_query(r).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(true)
    }

    async fn adif_extra(&self, id: Uuid) -> Result<Option<String>> {
        Ok(sqlx::query_scalar("SELECT adif_extra FROM qso WHERE id = ?").bind(id.to_string()).fetch_optional(&self.pool).await?.flatten())
    }

    async fn dup_keys(&self) -> Result<Vec<DupKey>> {
        let mut out = Vec::new();
        let mut rows = sqlx::query("SELECT call, band, freq_hz, mode, qso_time FROM qso").fetch(&self.pool);
        while let Some(row) = rows.try_next().await? {
            let band: Option<String> = row.try_get("band")?;
            let freq: Option<i64> = row.try_get("freq_hz")?;
            let band = band.map(|b| b.to_uppercase()).or_else(|| freq.and_then(crate::band::band_for_freq).map(str::to_owned));
            out.push((row.try_get::<String, _>("call")?.to_uppercase(), band, row.try_get::<String, _>("mode")?.to_uppercase(), row.try_get("qso_time")?));
        }
        Ok(out)
    }

    async fn get_qso(&self, id: Uuid) -> Result<Option<Qso>> {
        let row = sqlx::query(AssertSqlSafe(qso_select("WHERE e.id = ?")))
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await?;
        row.as_ref().map(read_qso).transpose()
    }

    async fn profile_qsos(&self, profile: Uuid) -> Result<Vec<Qso>> {
        let sql = qso_select("WHERE e.profile_id = ? ORDER BY e.qso_time, e.id");
        sqlx::query(AssertSqlSafe(sql)).bind(profile.to_string()).fetch_all(&self.pool).await?.iter().map(read_qso).collect()
    }

    async fn list_qsos(&self) -> Result<Vec<Qso>> {
        let rows = sqlx::query(AssertSqlSafe(qso_select("ORDER BY e.qso_time, e.id"))).fetch_all(&self.pool).await?;
        rows.iter().map(read_qso).collect()
    }

    async fn update_qso(&self, id: Uuid, e: &QsoEdit, upload: &UploadStatus, card_sent: &CardSent, adif_extra: Option<Option<String>>) -> Result<bool> {
        // Nowy profil: pola stacji tracą wyjątki i dziedziczą jego wartości.
        let profile = if e.profile_id.is_some() {
            let inherit: String = STATION_FIELDS.iter().map(|f| format!(", {} = NULL", f.column)).collect();
            format!("profile_id = ?{inherit}, ")
        } else {
            String::new()
        };
        let sql = format!(
            "UPDATE qso SET {profile}call = ?, qso_time = ?, freq_hz = ?, band = ?, mode = ?, rst_sent = ?, rst_rcvd = ?, grid = ?, name = ?, qth = ?, comment = ?, tx_pwr = ?,
                 prop_mode = ?, sat_name = ?, band_rx = ?, freq_rx = ?, vucc_grids = ?,
                 sota_ref = ?, pota_ref = ?, wwff_ref = ?, iota = ?,
                 dxcc = ?, cont = ?, cqz = ?, ituz = ?, stx_string = ?, srx_string = ?, stx = ?, srx = ?, state = ?, cnty = ?,
                 lotw_qsl_rcvd = ?, lotw_qslrdate = ?, eqsl_qsl_rcvd = ?, eqsl_qslrdate = ?, qsl_rcvd = ?, qslrdate = ?,
                 lotw_qsl_sent = ?, lotw_qslsdate = ?, eqsl_qsl_sent = ?, eqsl_qslsdate = ?,
                 clublog_qso_upload_status = ?, clublog_qso_upload_date = ?,
                 qsl_sent = ?, qslsdate = ?, qsl_sent_via = ?, qsl_via = ?,
                 adif_extra = CASE WHEN ? THEN ? ELSE adif_extra END
             WHERE id = ?"
        );
        let mut q = sqlx::query(AssertSqlSafe(sql));
        if let Some(profile) = e.profile_id {
            q = q.bind(profile.to_string());
        }
        let r = q
        .bind(e.call.clone())
        .bind(e.qso_time.clone())
        .bind(e.freq_hz)
        .bind(e.band.clone())
        .bind(e.mode.clone())
        .bind(e.rst_sent.clone())
        .bind(e.rst_rcvd.clone())
        .bind(e.grid.clone())
        .bind(e.name.clone())
        .bind(e.qth.clone())
        .bind(e.comment.clone())
        .bind(e.tx_pwr)
        .bind(e.prop_mode.clone())
        .bind(e.sat_name.clone())
        .bind(e.band_rx.clone())
        .bind(e.freq_rx)
        .bind(e.vucc_grids.clone())
        .bind(e.refs.sota_ref.clone())
        .bind(e.refs.pota_ref.clone())
        .bind(e.refs.wwff_ref.clone())
        .bind(e.refs.iota.clone())
        .bind(e.dxcc.dxcc.map(i64::from))
        .bind(e.dxcc.cont.clone())
        .bind(e.dxcc.cqz.map(i64::from))
        .bind(e.dxcc.ituz.map(i64::from))
        .bind(e.stx_string.as_deref())
        .bind(e.srx_string.as_deref())
        .bind(e.stx)
        .bind(e.srx)
        .bind(e.state.as_deref())
        .bind(e.cnty.as_deref())
        .bind(rcvd_code(&e.qsl.lotw))
        .bind(e.qsl.lotw.date.clone())
        .bind(rcvd_code(&e.qsl.eqsl))
        .bind(e.qsl.eqsl.date.clone())
        .bind(rcvd_code(&e.qsl.card))
        .bind(e.qsl.card.date.clone())
        .bind(sent_code(upload, UploadService::Lotw))
        .bind(upload.lotw.date.clone())
        .bind(sent_code(upload, UploadService::Eqsl))
        .bind(upload.eqsl.date.clone())
        .bind(sent_code(upload, UploadService::ClubLog))
        .bind(upload.clublog.date.clone())
        .bind(card_sent.state.code().to_string())
        .bind(card_sent.date.clone())
        .bind(card_sent.via.map(|v| v.code().to_string()))
        .bind(card_sent.manager.clone())
        .bind(adif_extra.is_some())
        .bind(adif_extra.flatten())
        .bind(id.to_string())
        .execute(&self.pool)
        .await?;
        Ok(r.rows_affected() == 1)
    }

    async fn delete_qso(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query("DELETE FROM qso WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() == 1)
    }

    async fn list_qso_rows(&self) -> Result<Vec<QsoRow>> {
        // Strumieniowo: surowe wiersze bazy nie są trzymane w pamięci wszystkie naraz (D6).
        let mut out = Vec::new();
        let mut shared = SharedStations::new();
        let mut rows = sqlx::query(AssertSqlSafe(row_select("ORDER BY e.qso_time, e.id"))).fetch(&self.pool);
        while let Some(row) = rows.try_next().await? {
            out.push(read_row(&row, &mut shared)?);
        }
        out.shrink_to_fit();
        Ok(out)
    }

    async fn get_qso_row(&self, id: Uuid) -> Result<Option<QsoRow>> {
        let row = sqlx::query(AssertSqlSafe(row_select("WHERE e.id = ?")))
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await?;
        row.as_ref().map(|row| read_row(row, &mut SharedStations::new())).transpose()
    }

    async fn set_qso_override(&self, id: Uuid, column: &'static str, value: Option<Value>) -> Result<bool> {
        let field = crate::station_fields::by_column(column).ok_or_else(|| Error::UnknownField(column.to_owned()))?;
        let sql = format!("UPDATE qso SET {} = ? WHERE id = ?", field.column);
        let q = bind_value(sqlx::query(AssertSqlSafe(sql)), field.ty, value);
        let r = q.bind(id.to_string()).execute(&self.pool).await?;
        Ok(r.rows_affected() == 1)
    }
}

impl OperatorRepository for SqliteStore {
    async fn add_operator(&self, call: &str) -> Result<()> {
        sqlx::query("INSERT INTO operator (call) VALUES (?) ON CONFLICT (call) DO NOTHING")
            .bind(call.to_owned())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list_operators(&self) -> Result<Vec<String>> {
        Ok(sqlx::query_scalar("SELECT call FROM operator ORDER BY call").fetch_all(&self.pool).await?)
    }
}
