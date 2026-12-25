//! Repozytoria (design.md, D3): cechy niezależne od bazy, wybór bazy i wspólny odczyt wierszy.
//!
//! Repozytoria tylko zapisują i czytają dane. Reguły ze specyfikacji (walidacja,
//! potwierdzenia, sesja) są w [`crate::logbook`]. Zapytania każdej bazy są w jej module.

use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use uuid::Uuid;

use crate::contest::ContestNames;
use crate::error::{Error, Result};
use crate::model::{CardSent, CardState, CardVia, Confirmation, Confirmations, ContactedRefs, DxccFields, ImportItem, ImportWrite, NewQso, Propagation, QslRcvd, Qso, QsoEdit, QsoProfile, QsoRecord, QsoRow, SentState, SolarIndices, UploadService, UploadStatus, WorkedRow};
use crate::qsl::{CardChange, CardRow, ContactDetails, DetailsUpdate, MatchRow, QslSource};
use crate::station_fields::{FieldType, STATION_FIELDS};
use crate::sync::{LogSnapshot, ProfileQuestion, ProfilesOutcome, SyncOutcome};
use crate::values::{StationValues, Value};
use crate::vucc::VuccRow;

mod copy;
mod postgres;
mod shared;
mod sqlite;

pub use copy::{PendingQso, PendingState};
pub use postgres::ConnectionEvent;
pub use shared::{OfflineReason, SharedStore, StoreEvent, local_copy_path};
pub use sqlite::SqliteStore;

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
    /// QSO z efektywnym znakiem stacji `station` do dopasowania próśb o karty
    /// (add-clublog-oqrs-bureau D3).
    fn card_rows(&self, station: &str) -> impl Future<Output = Result<Vec<CardRow>>> + Send;
    /// Karty poproszone przez biuro, w jednej transakcji: „w kolejce do druku” i pusta droga na
    /// „biuro”. Karta w międzyczasie wysłana albo oznaczona „nie wysyłać” zostaje. Zwraca
    /// identyfikatory zmienionych QSO.
    fn queue_cards(&self, changes: &[CardChange]) -> impl Future<Output = Result<Vec<Uuid>>> + Send;
    /// Karty od korespondentów zamówione przez operatora, w jednej transakcji: tylko
    /// nieotrzymane stają się zamówione (add-clublog-oqrs D4). Zwraca zmienione QSO.
    fn order_cards(&self, ids: &[Uuid]) -> impl Future<Output = Result<Vec<Uuid>>> + Send;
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

/// Działania na całym logu.
pub(crate) trait LogRepository {
    /// Profile i QSO odczytane jako jeden stan bazy, więc równoczesny zapis nie rozdzieli QSO
    /// od jego profilu.
    fn snapshot(&self) -> impl Future<Output = Result<LogSnapshot>> + Send;
    /// Plan i zapis importu w jednej transakcji z blokadą zapisu (add-log-sync-import D5);
    /// bez zgody i po błędzie transakcja jest wycofywana.
    fn sync_import(&self, slave: &LogSnapshot, approved: &[ProfileQuestion]) -> impl Future<Output = Result<SyncOutcome>> + Send;
    /// Przyjęcie profili na slave w jednej transakcji (add-log-sync-import D7).
    fn receive_profiles(&self, sent: &[QsoProfile], approved: &[ProfileQuestion]) -> impl Future<Output = Result<ProfilesOutcome>> + Send;
    /// QSO profilu do stanu zawodów z wartościami efektywnymi (nadpisania QSO albo profil),
    /// od najstarszego; o zaliczeniu do zawodów decyduje `contest_id` (add-contest-score-window).
    fn contest_qsos(&self, profile: Uuid) -> impl Future<Output = Result<Vec<crate::contest::ContestQso>>> + Send;
    /// Odczyt QSO do eksportu ADIF z polami dodatkowymi, od najstarszego: wszystkie albo podane
    /// (paczkami po 500, kolejność czasu w obrębie paczki). Każde QSO trafia do `f`.
    fn export_rows(&self, ids: Option<&[Uuid]>, f: ExportRow<'_>) -> impl Future<Output = Result<()>>;
    /// Emisje QSO ze znakiem na paśmie w Profilu QSO.
    fn qso_modes_for(&self, call: &str, band: &str, profile: Uuid) -> impl Future<Output = Result<Vec<String>>> + Send;
}

/// Odbiorca QSO z polami dodatkowymi przy eksporcie.
pub(crate) type ExportRow<'a> = &'a mut dyn FnMut(Qso, Option<String>) -> Result<()>;

/// Repozytoria otwartego logu w jego bazie (add-postgres-backend D1).
#[derive(Debug, Clone)]
pub enum Store {
    Sqlite(SqliteStore),
    Postgres(SharedStore),
}

/// Wywołuje to samo na repozytorium wybranej bazy.
macro_rules! on_store {
    ($self:ident, $s:ident => $call:expr) => {
        match $self {
            Store::Sqlite($s) => $call.await,
            Store::Postgres($s) => $call.await,
        }
    };
}

impl Store {
    /// Repozytoria SQLite, gdy log jest w pliku.
    pub fn sqlite(&self) -> Option<&SqliteStore> {
        match self {
            Store::Sqlite(s) => Some(s),
            Store::Postgres(_) => None,
        }
    }

    pub(crate) async fn close(&self) {
        match self {
            Store::Sqlite(s) => s.pool().close().await,
            Store::Postgres(s) => s.close().await,
        }
    }

    /// Dowolne polecenie SQL, tylko dla testów.
    #[doc(hidden)]
    pub async fn execute_raw(&self, sql: &str) -> Result<()> {
        let sql = sqlx::raw_sql(sqlx::AssertSqlSafe(sql.to_owned()));
        match self {
            Store::Sqlite(s) => sql.execute(s.pool()).await.map(|_| ())?,
            Store::Postgres(s) => sql.execute(&s.server().pool()).await.map(|_| ())?,
        }
        Ok(())
    }

    /// Log PostgreSQL, gdy nie jest w pliku.
    pub fn shared(&self) -> Option<&SharedStore> {
        match self {
            Store::Sqlite(_) => None,
            Store::Postgres(s) => Some(s),
        }
    }

    /// Następne zdarzenie w logu PostgreSQL; plik nie ma żadnych.
    pub(crate) async fn next_event(&self) -> StoreEvent {
        match self {
            Store::Sqlite(_) => std::future::pending().await,
            Store::Postgres(s) => s.next_event().await,
        }
    }

    /// Zdarzenia, które już przyszły; plik nie ma żadnych.
    pub fn take_events(&self) -> Vec<StoreEvent> {
        match self {
            Store::Sqlite(_) => Vec::new(),
            Store::Postgres(s) => s.take_events(),
        }
    }
}

impl ProfileRepository for Store {
    async fn insert_profile(&self, p: &QsoProfile) -> Result<()> {
        on_store!(self, s => s.insert_profile(p))
    }

    async fn get_profile(&self, id: Uuid) -> Result<Option<QsoProfile>> {
        on_store!(self, s => s.get_profile(id))
    }

    async fn list_profiles(&self) -> Result<Vec<QsoProfile>> {
        on_store!(self, s => s.list_profiles())
    }

    async fn update_profile(&self, p: &QsoProfile, mark_clublog: bool) -> Result<Option<u64>> {
        on_store!(self, s => s.update_profile(p, mark_clublog))
    }

    async fn set_profile_locked(&self, id: Uuid, locked: bool) -> Result<bool> {
        on_store!(self, s => s.set_profile_locked(id, locked))
    }

    async fn count_profile_qsos(&self, id: Uuid) -> Result<u64> {
        on_store!(self, s => s.count_profile_qsos(id))
    }

    async fn count_qsos_inheriting(&self, id: Uuid, columns: &[&'static str]) -> Result<u64> {
        on_store!(self, s => s.count_qsos_inheriting(id, columns))
    }

    async fn count_qsos_with_overrides(&self, id: Uuid) -> Result<u64> {
        on_store!(self, s => s.count_qsos_with_overrides(id))
    }

    async fn clear_overrides(&self, id: Uuid) -> Result<u64> {
        on_store!(self, s => s.clear_overrides(id))
    }

    async fn delete_profile_with_qsos(&self, id: Uuid) -> Result<u64> {
        on_store!(self, s => s.delete_profile_with_qsos(id))
    }

    async fn delete_profile_keep_qsos(&self, id: Uuid) -> Result<u64> {
        on_store!(self, s => s.delete_profile_keep_qsos(id))
    }
}

impl QsoRepository for Store {
    async fn insert_qso(&self, q: &QsoRecord) -> Result<()> {
        on_store!(self, s => s.insert_qso(q))
    }

    async fn insert_qsos(&self, records: &[QsoRecord], progress: Option<&AtomicU64>) -> Result<u64> {
        on_store!(self, s => s.insert_qsos(records, progress))
    }

    async fn insert_import(&self, items: &[ImportItem], contests: &ContestNames, progress: Option<&AtomicU64>) -> Result<ImportWrite> {
        on_store!(self, s => s.insert_import(items, contests, progress))
    }

    async fn insert_qso_if_new(&self, q: &QsoRecord) -> Result<bool> {
        on_store!(self, s => s.insert_qso_if_new(q))
    }

    async fn adif_extra(&self, id: Uuid) -> Result<Option<String>> {
        on_store!(self, s => s.adif_extra(id))
    }

    async fn dup_keys(&self) -> Result<Vec<DupKey>> {
        on_store!(self, s => s.dup_keys())
    }

    async fn get_qso(&self, id: Uuid) -> Result<Option<Qso>> {
        on_store!(self, s => s.get_qso(id))
    }

    async fn profile_qsos(&self, profile: Uuid) -> Result<Vec<Qso>> {
        on_store!(self, s => s.profile_qsos(profile))
    }

    async fn list_qsos(&self) -> Result<Vec<Qso>> {
        on_store!(self, s => s.list_qsos())
    }

    async fn update_qso(&self, id: Uuid, e: &QsoEdit, upload: &UploadStatus, card_sent: &CardSent, adif_extra: Option<Option<String>>) -> Result<bool> {
        on_store!(self, s => s.update_qso(id, e, upload, card_sent, adif_extra))
    }

    async fn delete_qso(&self, id: Uuid) -> Result<bool> {
        on_store!(self, s => s.delete_qso(id))
    }

    async fn list_qso_rows(&self) -> Result<Vec<QsoRow>> {
        on_store!(self, s => s.list_qso_rows())
    }

    async fn get_qso_row(&self, id: Uuid) -> Result<Option<QsoRow>> {
        on_store!(self, s => s.get_qso_row(id))
    }

    async fn set_qso_override(&self, id: Uuid, column: &'static str, value: Option<Value>) -> Result<bool> {
        on_store!(self, s => s.set_qso_override(id, column, value))
    }

    async fn qsos_without_dxcc(&self) -> Result<Vec<(Uuid, String)>> {
        on_store!(self, s => s.qsos_without_dxcc())
    }

    async fn fill_dxcc(&self, batch: &[(Uuid, DxccFields)]) -> Result<u64> {
        on_store!(self, s => s.fill_dxcc(batch))
    }

    async fn worked_summary(&self) -> Result<Vec<WorkedRow>> {
        on_store!(self, s => s.worked_summary())
    }

    async fn vucc_rows(&self) -> Result<Vec<VuccRow>> {
        on_store!(self, s => s.vucc_rows())
    }

    async fn qso_match_rows(&self, source: QslSource) -> Result<Vec<MatchRow>> {
        on_store!(self, s => s.qso_match_rows(source))
    }

    async fn set_confirmations(&self, source: QslSource, items: &[(Uuid, String)], details: &[DetailsUpdate], sync: Option<(&str, &str)>) -> Result<u64> {
        on_store!(self, s => s.set_confirmations(source, items, details, sync))
    }

    async fn pending_uploads(&self, service: UploadService) -> Result<Vec<Qso>> {
        on_store!(self, s => s.pending_uploads(service))
    }

    async fn mark_uploaded(&self, service: UploadService, ids: &[Uuid], date: &str) -> Result<u64> {
        on_store!(self, s => s.mark_uploaded(service, ids, date))
    }

    async fn queued_cards(&self) -> Result<Vec<Qso>> {
        on_store!(self, s => s.queued_cards())
    }

    async fn mark_cards_sent(&self, ids: &[Uuid], date: &str) -> Result<u64> {
        on_store!(self, s => s.mark_cards_sent(ids, date))
    }

    async fn card_rows(&self, station: &str) -> Result<Vec<CardRow>> {
        on_store!(self, s => s.card_rows(station))
    }

    async fn queue_cards(&self, changes: &[CardChange]) -> Result<Vec<Uuid>> {
        on_store!(self, s => s.queue_cards(changes))
    }

    async fn order_cards(&self, ids: &[Uuid]) -> Result<Vec<Uuid>> {
        on_store!(self, s => s.order_cards(ids))
    }

    async fn last_download(&self, service: &str) -> Result<Option<String>> {
        on_store!(self, s => s.last_download(service))
    }
}

impl OperatorRepository for Store {
    async fn add_operator(&self, call: &str) -> Result<()> {
        on_store!(self, s => s.add_operator(call))
    }

    async fn list_operators(&self) -> Result<Vec<String>> {
        on_store!(self, s => s.list_operators())
    }
}

impl LogRepository for Store {
    async fn snapshot(&self) -> Result<LogSnapshot> {
        on_store!(self, s => s.snapshot())
    }

    async fn sync_import(&self, slave: &LogSnapshot, approved: &[ProfileQuestion]) -> Result<SyncOutcome> {
        on_store!(self, s => s.sync_import(slave, approved))
    }

    async fn receive_profiles(&self, sent: &[QsoProfile], approved: &[ProfileQuestion]) -> Result<ProfilesOutcome> {
        on_store!(self, s => s.receive_profiles(sent, approved))
    }

    async fn contest_qsos(&self, profile: Uuid) -> Result<Vec<crate::contest::ContestQso>> {
        on_store!(self, s => s.contest_qsos(profile))
    }

    async fn export_rows(&self, ids: Option<&[Uuid]>, f: ExportRow<'_>) -> Result<()> {
        on_store!(self, s => s.export_rows(ids, f))
    }

    async fn qso_modes_for(&self, call: &str, band: &str, profile: Uuid) -> Result<Vec<String>> {
        on_store!(self, s => s.qso_modes_for(call, band, profile))
    }
}

/// Odczyt kolumny wiersza niezależnie od bazy (add-postgres-backend D2).
trait Columns {
    fn text(&self, column: &str) -> Result<Option<String>>;
    fn int(&self, column: &str) -> Result<Option<i64>>;
    fn real(&self, column: &str) -> Result<Option<f64>>;

    fn col<T: FromColumn>(&self, column: &str) -> Result<T>
    where
        Self: Sized,
    {
        T::from_column(self, column)
    }
}

/// Typ, który da się odczytać z kolumny; typ bez `Option` nie przyjmuje `NULL`.
trait FromColumn: Sized {
    fn from_column(row: &impl Columns, column: &str) -> Result<Self>;
}

impl FromColumn for Option<String> {
    fn from_column(row: &impl Columns, column: &str) -> Result<Self> {
        row.text(column)
    }
}

impl FromColumn for Option<i64> {
    fn from_column(row: &impl Columns, column: &str) -> Result<Self> {
        row.int(column)
    }
}

impl FromColumn for Option<f64> {
    fn from_column(row: &impl Columns, column: &str) -> Result<Self> {
        row.real(column)
    }
}

fn required<T>(value: Option<T>, column: &str) -> Result<T> {
    value.ok_or_else(|| Error::Corrupt(format!("no value in column {column}")))
}

impl FromColumn for String {
    fn from_column(row: &impl Columns, column: &str) -> Result<Self> {
        required(row.text(column)?, column)
    }
}

impl FromColumn for i64 {
    fn from_column(row: &impl Columns, column: &str) -> Result<Self> {
        required(row.int(column)?, column)
    }
}

/// Lista kolumn pól stacji z prefiksem, np. `p.my_grid, p.my_city`.
fn cols(prefix: &str) -> String {
    STATION_FIELDS.iter().map(|f| format!("{prefix}{}", f.column)).collect::<Vec<_>>().join(", ")
}

/// Odczytuje pola stacji z kolumn o tych samych nazwach.
fn read_station(row: &impl Columns) -> Result<StationValues> {
    let mut v = StationValues::new();
    for f in STATION_FIELDS {
        let value = match f.ty {
            FieldType::Text => row.col::<Option<String>>(f.column)?.map(Value::Text),
            FieldType::Integer => row.col::<Option<i64>>(f.column)?.map(Value::Integer),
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

fn read_profile(row: &impl Columns) -> Result<QsoProfile> {
    Ok(QsoProfile {
        id: parse_id(&row.col::<String>("id")?)?,
        name: row.col("name")?,
        locked: row.col::<i64>("locked")? != 0,
        station: read_station(row)?,
    })
}

/// Potwierdzenie z kolumn `*_qsl_rcvd` i daty, którą ma tylko otrzymane.
fn read_qsl(row: &impl Columns, rcvd: &str, date: &str) -> Result<Confirmation> {
    let code = row.col::<Option<String>>(rcvd)?.and_then(|v| v.chars().next());
    let rcvd = code.and_then(QslRcvd::from_code).unwrap_or_default();
    Ok(Confirmation { rcvd, date: if rcvd == QslRcvd::Yes { row.col(date)? } else { None } })
}

/// Litera kolumny `*_qsl_rcvd`, która nie przyjmuje `NULL`.
fn rcvd_code(c: &Confirmation) -> String {
    c.rcvd.code().to_string()
}

/// Własna karta QSL; literę spoza listy odrzuca baza.
fn read_card_sent(row: &impl Columns) -> Result<CardSent> {
    let code = |v: Option<String>| v.and_then(|v| v.chars().next());
    Ok(CardSent {
        state: code(row.col("qsl_sent")?).and_then(CardState::from_code).unwrap_or_default(),
        date: row.col("qslsdate")?,
        via: code(row.col("qsl_sent_via")?).and_then(CardVia::from_code),
        manager: row.col("qsl_via")?,
    })
}

/// Stan wysłania z kolumn litery i daty (add-online-services D5).
fn read_sent(row: &impl Columns, service: UploadService) -> Result<SentState> {
    let (code, date) = service.columns();
    let code = row.col::<Option<String>>(code)?.and_then(|c| c.trim().chars().next()).map(|c| c.to_ascii_uppercase());
    Ok(SentState { code: service.code_from_adif(code), date: row.col(date)? })
}

fn read_upload(row: &impl Columns) -> Result<UploadStatus> {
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

fn read_solar(row: &impl Columns) -> Result<SolarIndices> {
    Ok(SolarIndices { sfi: row.col("sfi")?, k_index: row.col("k_index")?, a_index: row.col("a_index")? })
}

fn read_prop(row: &impl Columns) -> Result<Propagation> {
    Ok(Propagation {
        prop_mode: row.col("prop_mode")?,
        sat_name: row.col("sat_name")?,
        band_rx: row.col("band_rx")?,
        freq_rx: row.col("freq_rx")?,
        vucc_grids: row.col("vucc_grids")?,
    })
}

fn read_refs(row: &impl Columns) -> Result<ContactedRefs> {
    Ok(ContactedRefs {
        sota_ref: row.col("sota_ref")?,
        pota_ref: row.col("pota_ref")?,
        wwff_ref: row.col("wwff_ref")?,
        iota: row.col("iota")?,
    })
}

fn read_dxcc(row: &impl Columns) -> Result<DxccFields> {
    Ok(DxccFields {
        dxcc: row.col::<Option<i64>>("dxcc")?.and_then(|v| u16::try_from(v).ok()),
        cont: row.col("cont")?,
        cqz: row.col::<Option<i64>>("cqz")?.and_then(|v| u8::try_from(v).ok()),
        ituz: row.col::<Option<i64>>("ituz")?.and_then(|v| u8::try_from(v).ok()),
    })
}

fn read_confirmations(row: &impl Columns) -> Result<Confirmations> {
    Ok(Confirmations {
        lotw: read_qsl(row, "lotw_qsl_rcvd", "lotw_qslrdate")?,
        eqsl: read_qsl(row, "eqsl_qsl_rcvd", "eqsl_qslrdate")?,
        card: read_qsl(row, "qsl_rcvd", "qslrdate")?,
    })
}

fn read_qso(row: &impl Columns) -> Result<Qso> {
    let mut overridden = std::collections::BTreeSet::new();
    for f in STATION_FIELDS {
        if row.col::<i64>(format!("o_{}", f.column).as_str())? != 0 {
            overridden.insert(f.column);
        }
    }
    Ok(Qso {
        id: parse_id(&row.col::<String>("id")?)?,
        profile_id: row.col::<Option<String>>("profile_id")?.as_deref().map(parse_id).transpose()?,
        call: row.col("call")?,
        qso_time: row.col("qso_time")?,
        freq_hz: row.col("freq_hz")?,
        band: row.col("band")?,
        mode: row.col("mode")?,
        rst_sent: row.col("rst_sent")?,
        rst_rcvd: row.col("rst_rcvd")?,
        stx_string: row.col("stx_string")?,
        srx_string: row.col("srx_string")?,
        stx: row.col("stx")?,
        srx: row.col("srx")?,
        state: row.col("state")?,
        cnty: row.col("cnty")?,
        grid: row.col("grid")?,
        name: row.col("name")?,
        qth: row.col("qth")?,
        comment: row.col("comment")?,
        tx_pwr: row.col("tx_pwr")?,
        solar: read_solar(row)?,
        prop: read_prop(row)?,
        refs: read_refs(row)?,
        dxcc: read_dxcc(row)?,
        qsl: read_confirmations(row)?,
        upload: read_upload(row)?,
        card_sent: read_card_sent(row)?,
        operator: row.col("operator")?,
        station: read_station(row)?,
        overridden,
    })
}

/// Flagi nadpisań pól stacji z `qso AS q`.
fn override_flags() -> String {
    STATION_FIELDS.iter().map(|f| format!("(q.{0} IS NOT NULL) AS o_{0}", f.column)).collect::<Vec<_>>().join(", ")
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

/// Zapytanie o wiersze listy QSO. Maska nadpisań ma bit na pozycję w `STATION_FIELDS`;
/// `to_int` zamienia warunek na liczbę tam, gdzie baza nie robi tego sama.
fn row_select(to_int: &str, where_order: &str) -> String {
    let mask: Vec<_> =
        STATION_FIELDS.iter().enumerate().map(|(bit, f)| format!("((q.{} IS NOT NULL){to_int} << {bit})", f.column)).collect();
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

fn read_row(row: &impl Columns, shared: &mut SharedStations) -> Result<QsoRow> {
    let profile_id = row.col::<Option<String>>("profile_id")?.as_deref().map(parse_id).transpose()?;
    let mask: i64 = row.col("overridden")?;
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
        id: parse_id(&row.col::<String>("id")?)?,
        qso_time: row.col("qso_time")?,
        call: row.col("call")?,
        freq_hz: row.col("freq_hz")?,
        band: row.col("band")?,
        mode: row.col("mode")?,
        rst_sent: row.col("rst_sent")?,
        rst_rcvd: row.col("rst_rcvd")?,
        stx_string: row.col("stx_string")?,
        srx_string: row.col("srx_string")?,
        stx: row.col("stx")?,
        srx: row.col("srx")?,
        state: row.col("state")?,
        cnty: row.col("cnty")?,
        grid: row.col("grid")?,
        name: row.col("name")?,
        qth: row.col("qth")?,
        comment: row.col("comment")?,
        tx_pwr: row.col("tx_pwr")?,
        solar: read_solar(row)?,
        prop: read_prop(row)?,
        refs: read_refs(row)?,
        dxcc: read_dxcc(row)?,
        qsl: read_confirmations(row)?,
        upload: read_upload(row)?,
        operator: row.col("operator")?,
        profile_id,
        profile_name: row.col("profile_name")?,
        station,
        overridden,
    })
}

/// Wiersz zestawienia „zrobione/potwierdzone”.
fn read_worked(row: &impl Columns) -> Result<WorkedRow> {
    let band: Option<String> = row.col("band")?;
    let freq: Option<i64> = row.col("freq")?;
    Ok(WorkedRow {
        dxcc: row.col::<Option<i64>>("dxcc")?.and_then(|v| u16::try_from(v).ok()),
        band: band.map(|b| b.to_uppercase()).or_else(|| freq.and_then(crate::band::band_for_freq).map(str::to_owned)),
        mode: row.col("mode")?,
        cqz: row.col::<Option<i64>>("cqz")?.and_then(|v| u8::try_from(v).ok()),
        cont: row.col("cnt")?,
        state: row.col("st")?,
        refs: ContactedRefs {
            sota_ref: row.col("sota_ref")?,
            pota_ref: row.col("pota_ref")?,
            wwff_ref: row.col("wwff_ref")?,
            iota: row.col("iota")?,
        },
        confirmed: row.col::<i64>("confirmed")? != 0,
        eqsl: row.col::<i64>("eqsl")? != 0,
        qsos: u32::try_from(row.col::<i64>("qsos")?).unwrap_or(u32::MAX),
        first: row.col("first")?,
        station_call: row.col("own_call")?,
    })
}

/// Dane QSO do VUCC.
fn read_vucc(row: &impl Columns) -> Result<VuccRow> {
    Ok(VuccRow {
        id: parse_id(&row.col::<String>("id")?)?,
        qso_time: row.col("qso_time")?,
        band: row.col("band")?,
        freq_hz: row.col("freq_hz")?,
        prop_mode: row.col("prop_mode")?,
        band_rx: row.col("band_rx")?,
        freq_rx: row.col("freq_rx")?,
        grid: row.col("grid")?,
        vucc_grids: row.col("vucc_grids")?,
        my_grid: row.col("my_grid")?,
        my_vucc_grids: row.col("my_vucc_grids")?,
        profile_id: row.col::<Option<String>>("profile_id")?.as_deref().map(parse_id).transpose()?,
        confirmed: row.col::<i64>("confirmed")? != 0,
        station_call: row.col("station_call")?,
    })
}

/// Dane QSO do dopasowania potwierdzeń; `None`, gdy czas QSO jest niepoprawny.
fn read_match(row: &impl Columns) -> Result<Option<MatchRow>> {
    let time: String = row.col("qso_time")?;
    let Some(time) = crate::time::parse_utc(&time) else { return Ok(None) };
    let band: Option<String> = row.col("band")?;
    let freq: Option<i64> = row.col("freq_hz")?;
    let mode: String = row.col("mode")?;
    Ok(Some(MatchRow {
        id: parse_id(&row.col::<String>("id")?)?,
        call: row.col("call")?,
        time,
        band: band.or_else(|| freq.and_then(crate::band::band_for_freq).map(str::to_owned)),
        group: crate::band::mode_group(&mode),
        mode,
        confirmed: row.col::<Option<String>>("rcvd")?.is_some_and(|v| v == "Y"),
        details: ContactDetails {
            dxcc: row.col::<Option<i64>>("dxcc")?.and_then(|v| u16::try_from(v).ok()),
            cqz: row.col::<Option<i64>>("cqz")?.and_then(|v| u8::try_from(v).ok()),
            ituz: row.col::<Option<i64>>("ituz")?.and_then(|v| u8::try_from(v).ok()),
            grid: row.col("grid")?,
            state: row.col("state")?,
            cnty: row.col("cnty")?,
            iota: row.col("iota")?,
            prop_mode: row.col("prop_mode")?,
            sat_name: row.col("sat_name")?,
            vucc_grids: row.col("vucc_grids")?,
        },
        band_rx: row.col("band_rx")?,
        freq_rx: row.col("freq_rx")?,
    }))
}

const CARD_ROWS: &str = "SELECT id, call, qso_time, band, freq_hz, mode, dxcc, cqz, ituz, grid, state, cnty, iota, prop_mode, sat_name,
    vucc_grids, band_rx, freq_rx, qsl_rcvd AS rcvd, qsl_sent, qsl_sent_via FROM qso_effective WHERE UPPER(TRIM(station_call)) = ";

fn read_card_row(row: &impl Columns) -> Result<Option<CardRow>> {
    let Some(qso) = read_match(row)? else { return Ok(None) };
    let code = |column: &str| -> Result<Option<char>> { Ok(row.col::<Option<String>>(column)?.and_then(|v| v.chars().next())) };
    let via = code("qsl_sent_via")?;
    Ok(Some(CardRow {
        qso,
        rcvd: code("rcvd")?.and_then(QslRcvd::from_code).unwrap_or_default(),
        state: code("qsl_sent")?.and_then(CardState::from_code).unwrap_or_default(),
        via: CardVia::ALL.into_iter().find(|v| Some(v.code()) == via),
    }))
}

/// QSO do stanu zawodów.
fn read_contest(row: &impl Columns) -> Result<crate::contest::ContestQso> {
    let u16_of = |column: &str| -> Result<Option<u16>> { Ok(row.col::<Option<i64>>(column)?.and_then(|v| u16::try_from(v).ok())) };
    let u8_of = |column: &str| -> Result<Option<u8>> { Ok(row.col::<Option<i64>>(column)?.and_then(|v| u8::try_from(v).ok())) };
    Ok(crate::contest::ContestQso {
        call: row.col("call")?,
        band: row.col("band")?,
        mode: row.col("mode")?,
        // DXCC 0 to w zawodach brak kraju (accept-dxcc-zero D2).
        dxcc: u16_of("dxcc")?.filter(|n| *n != 0),
        cont: row.col("cont")?,
        cqz: u8_of("cqz")?,
        ituz: u8_of("ituz")?,
        serial: row.col("stx")?,
        exchange: row.col("srx_string")?,
        contest_id: row.col("contest_id")?,
        station: crate::contest::StationSide {
            call: row.col("station_call")?,
            dxcc: u16_of("my_dxcc")?,
            cqz: u8_of("my_cq_zone")?,
            ituz: u8_of("my_itu_zone")?,
        },
    })
}

/// Klucz duplikatu; pasmo z częstotliwości, gdy QSO nie ma pasma.
fn read_dup_key(row: &impl Columns) -> Result<DupKey> {
    let band: Option<String> = row.col("band")?;
    let freq: Option<i64> = row.col("freq_hz")?;
    let band = band.map(|b| b.to_uppercase()).or_else(|| freq.and_then(crate::band::band_for_freq).map(str::to_owned));
    Ok((row.col::<String>("call")?.to_uppercase(), band, row.col::<String>("mode")?.to_uppercase(), row.col("qso_time")?))
}

/// QSO z polami dodatkowymi.
fn read_with_extra(row: &impl Columns) -> Result<(Qso, Option<String>)> {
    Ok((read_qso(row)?, row.col("adif_extra")?))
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

/// Rekord importu z Profilem QSO. Rekord Auto dziedziczy dane stacji z pierwszego profilu
/// o tych samych polach (i nazwie, gdy podał ją plik); bez takiego dodaje nowy na koniec `profiles`.
fn resolve_profile(item: &ImportItem, profiles: &mut Vec<QsoProfile>, contests: &ContestNames) -> QsoRecord {
    let mut r = item.record.clone();
    if !item.auto {
        return r;
    }
    let key = std::mem::take(&mut r.qso.overrides);
    let name = item.profile_name.as_deref();
    let id = match profiles.iter().find(|p| name.is_none_or(|n| p.name == n) && p.station.same_as(&key)) {
        Some(p) => p.id,
        None => {
            // Nazwa z pliku bez dopisku, także zajęta: następny plik ma do niej pasować.
            let name = name.map_or_else(|| auto_profile_name(&key, profiles, contests), str::to_owned);
            let p = QsoProfile { id: crate::model::new_id(), name, locked: false, station: key };
            let id = p.id;
            profiles.push(p);
            id
        }
    };
    r.profile_id = Some(id);
    r
}
