//! Usługa rdzenia dla UI (design.md, D2).
//!
//! Rdzeń działa na środowisku tokio w osobnym wątku. UI wysyła polecenia przez
//! kanał i nigdy nie czeka na bazę. Wyniki wracają w kolejności poleceń, a po
//! każdym wyniku usługa wywołuje funkcję wybudzającą UI (w eframe:
//! `ctx.request_repaint()`).

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::mpsc as std_mpsc;
use std::thread::JoinHandle;
use std::time::Duration;

use tokio::sync::mpsc;
use uuid::Uuid;

use crate::adif::{Adif, ImportSummary};
use crate::error::{Error, Result};
use crate::log::{Log, LogInfo};
use crate::logbook::{Confirm, DeleteMode, Logbook};
use crate::model::{NewQso, Qso, QsoEdit, QsoProfile, QsoRow};
use crate::session::Session;
use crate::sync::{LogSnapshot, ProfileQuestion, ProfilesOutcome, SyncOutcome};
use crate::values::{StationValues, Value};

/// Polecenie dla rdzenia.
#[derive(Debug, Clone)]
pub enum Request {
    /// Tworzy log SQLite i otwiera go (zamykając poprzedni).
    CreateLog { path: PathBuf, multi_op: bool },
    /// Otwiera istniejący log (zamykając poprzedni).
    OpenLog { path: PathBuf, multi_op: bool },
    /// Tworzy log w pustej bazie PostgreSQL i otwiera go; po błędzie zostaje poprzedni log.
    CreatePostgres { config: Box<crate::pg::PgConfig>, multi_op: bool },
    /// Otwiera log PostgreSQL; po błędzie zostaje poprzedni log.
    OpenPostgres { config: Box<crate::pg::PgConfig>, multi_op: bool },
    /// Sprawdza bazę PostgreSQL, bez zmian w niej i w otwartym logu.
    ProbePostgres(Box<crate::pg::PgConfig>),
    CloseLog,
    ListProfiles,
    CreateProfile { name: String, station: StationValues },
    EditProfile { id: Uuid, name: String, station: StationValues, confirm: Confirm },
    RestoreProfileData { id: Uuid, confirm: Confirm },
    SetProfileLocked { id: Uuid, locked: bool },
    DeleteProfile { id: Uuid, mode: DeleteMode, confirm: Confirm },
    ProfileQsoCount { id: Uuid },
    SetActiveProfile { id: Uuid },
    ClearActiveProfile,
    ListQsos,
    ProfileQsos(Uuid),
    ContestQsos { profile: Uuid },
    CheckDuplicate { call: String, band: String, mode: String },
    /// Lekkie wiersze wszystkich QSO (okna Log i Last QSO).
    ListQsoRows,
    /// Lekki wiersz jednego QSO.
    QsoRow { id: Uuid },
    /// Pełny rekord QSO (okno Edycja QSO).
    GetQso { id: Uuid },
    SaveQso(Box<NewQso>),
    EditQso { id: Uuid, edit: Box<QsoEdit> },
    DeleteQso { id: Uuid },
    SetQsoOverride { id: Uuid, column: String, value: Value },
    ClearQsoOverride { id: Uuid, column: String },
    RequestOperatorChange,
    ChooseOperator(Option<String>),
    KnownOperators,
    SetMultiOp(bool),
    /// Bieżący stan sesji (np. po usunięciu aktywnego profilu).
    GetSession,
    /// Uzupełnia kraj DXCC w QSO bez kraju według podanej listy (add-dxcc D3).
    RecalcDxcc(std::sync::Arc<crate::dxcc::CtyList>),
    /// Import potwierdzeń z zawartości pliku ADIF (add-dxcc D5); `cty`: lista krajów dla danych z LoTW.
    ImportConfirmations { source: crate::qsl::QslSource, data: Vec<u8>, cty: Option<Arc<crate::dxcc::CtyList>> },
    /// QSO do wysłania do serwisu `key` ze znakiem stacji konta (add-online-services D8).
    /// `station_call: None`: QSO wszystkich znaków stacji (add-clublog-upload D8).
    PendingUploads { key: String, service: crate::model::UploadService, station_call: Option<String> },
    /// Stan „wysłane” z datą `YYYYMMDD` w podanych QSO.
    MarkUploaded { service: crate::model::UploadService, ids: Vec<Uuid>, date: String },
    /// QSO z kartą „w kolejce do druku” (add-qsl-label-printing D1).
    QueuedCards,
    /// Karta „wysłana” z datą `YYYYMMDD` w podanych QSO, które nadal są w kolejce.
    MarkCardsSent { ids: Vec<Uuid>, date: String },
    /// Data ostatniego udanego pobrania potwierdzeń z serwisu `key`.
    LastDownload { key: String },
    /// Potwierdzenia pobrane z serwisu `key` z datą pobrania `at` (`YYYYMMDD`).
    ApplyDownload { key: String, source: crate::qsl::QslSource, data: Vec<u8>, at: String, cty: Option<Arc<crate::dxcc::CtyList>> },
    /// Zestawienie „zrobione/potwierdzone” (add-dxcc D4).
    WorkedSummary,
    /// Dane wszystkich QSO do VUCC (add-vucc-award D7).
    VuccRows,
    /// Import odczytanego pliku ADIF do Profilu QSO (add-adif-exchange D4); `progress`
    /// dostaje liczbę zapisanych dotąd QSO.
    /// `contests`: nazwy zawodów dla profili tworzonych w trybie Auto.
    ImportAdif { adif: Arc<Adif>, profile: crate::ImportProfile, contests: crate::contest::ContestNames, progress: Arc<AtomicU64> },
    /// Eksport do pliku ADIF całego logu (`ids` = `None`) albo podanych QSO (D6).
    ExportAdif { ids: Option<Vec<Uuid>>, path: PathBuf, progress: Arc<AtomicU64> },
    /// Eksport QSO SOTA do pliku CSV (add-sota-csv-export).
    ExportSota { ids: Option<Vec<Uuid>>, path: PathBuf },
    /// Zapis QSO z `LoggedADIF` WSJT-X (add-wsjt-x-udp D5) w logu `log_id` i Profilu QSO
    /// z chwili odbioru; inny otwarty log daje [`Error::LogChanged`].
    /// `solar`: pogoda kosmiczna dla pól, których rekord nie podaje (add-qso-space-weather).
    SaveLoggedAdif { log_id: Uuid, profile: Option<Uuid>, adif: String, cty: Option<Arc<crate::dxcc::CtyList>>, solar: crate::model::SolarIndices },
    /// Migawka otwartego logu dla drugiego programu (add-log-sync-import D8).
    SyncSnapshot,
    /// Import migawki logu slave do logu `log_id`; inny otwarty log daje [`Error::LogChanged`].
    /// `approved`: pytania z poprzedniej odpowiedzi, na które zgodził się użytkownik.
    SyncImport { log_id: Uuid, slave: Arc<LogSnapshot>, approved: Vec<ProfileQuestion> },
    /// Przyjęcie profili z mastera w logu `log_id`, na tych samych zasadach.
    ReceiveProfiles { log_id: Uuid, profiles: Vec<QsoProfile>, approved: Vec<ProfileQuestion> },
}

/// Wynik polecenia. Pełny rekord QSO (z DXCC i potwierdzeniami) jest największym wariantem;
/// odpowiedzi są rzadkie, więc nie opłaca się go pakować w `Box`.
#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant)]
pub enum Reply {
    /// Log otwarty; sesja zaczyna się od nowa.
    Opened { info: LogInfo, session: Session },
    Closed,
    /// Wynik sprawdzenia bazy PostgreSQL.
    PostgresProbed(crate::pg::PgState),
    /// Utrata albo powrót połączenia z serwerem otwartego logu; przychodzi z numerem 0, przed
    /// wynikiem polecenia, przy którym to zauważono.
    Connection(crate::store::ConnectionEvent),
    Profiles(Vec<QsoProfile>),
    Profile(QsoProfile),
    /// Liczba QSO, których dotyczyła operacja.
    Count(u64),
    Qsos(Vec<Qso>),
    Duplicate(bool),
    ContestQsos { profile: Uuid, rows: Vec<crate::contest::ContestQso> },
    Qso(Qso),
    /// QSO po edycji, ze znacznikiem zmiany stanu Club Log na „zmienione po wysłaniu”.
    QsoEdited(crate::logbook::QsoEdited),
    ProfileEdited(crate::logbook::ProfileEdited),
    QsoDeleted(Uuid),
    Rows(Vec<QsoRow>),
    Row(QsoRow),
    Operators(Vec<String>),
    /// Stan sesji po zmianie (aktywny profil, operator, multi-op).
    Session(Session),
    /// Wynik przeliczenia DXCC.
    DxccRecalc(crate::logbook::DxccRecalc),
    /// Raport z importu potwierdzeń.
    Imported(crate::qsl::ImportReport),
    Worked(Vec<crate::model::WorkedRow>),
    Vucc(Vec<crate::vucc::VuccRow>),
    /// Raport importu ADIF.
    AdifImported(ImportSummary),
    /// Eksport ADIF zakończony: plik i liczba QSO.
    AdifExported { path: PathBuf, count: u64 },
    SotaExported { path: PathBuf, report: crate::sota::SotaExport },
    /// QSO z WSJT-X zapisane albo `None`, gdy to samo QSO już było w logu.
    LoggedAdif(Option<crate::model::LoggedAdifSaved>),
    /// QSO do wysłania do serwisu `key`.
    PendingUploads { key: String, pending: crate::logbook::PendingUploads },
    /// Karty „w kolejce do druku”, od najstarszego QSO.
    QueuedCards(Vec<Qso>),
    /// Data ostatniego pobrania potwierdzeń z serwisu `key`.
    LastDownload { key: String, last: Option<String> },
    /// Raport potwierdzeń pobranych z serwisu `key`.
    Downloaded { key: String, report: crate::qsl::ImportReport },
    /// Migawka logu `log_id`.
    SyncSnapshot { log_id: Uuid, snapshot: Arc<LogSnapshot> },
    /// Raport importu ze slave albo pytania o profile.
    SyncImported(SyncOutcome),
    /// Wynik przyjęcia profili albo pytania o nie.
    ProfilesReceived(ProfilesOutcome),
}

/// Identyfikator polecenia, powtarzany w jego wyniku.
pub type RequestId = u64;

/// Uchwyt usługi po stronie UI. Zatrzymanie: upuszczenie uchwytu
/// (otwarty log zostaje zamknięty, a wątek kończy pracę).
pub struct Service {
    tx: Option<mpsc::UnboundedSender<(RequestId, Request)>>,
    rx: std_mpsc::Receiver<(RequestId, Result<Reply>)>,
    next_id: RequestId,
    thread: Option<JoinHandle<()>>,
}

impl Service {
    /// Uruchamia rdzeń w osobnym wątku. `wake` jest wywoływane po każdym wyniku.
    pub fn start(wake: impl Fn() + Send + 'static) -> std::io::Result<Service> {
        let (tx, mut cmd_rx) = mpsc::unbounded_channel::<(RequestId, Request)>();
        let (out_tx, rx) = std_mpsc::channel();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        let thread = std::thread::Builder::new().name("oxilog-core".into()).spawn(move || {
            runtime.block_on(async move {
                let mut book: Option<Logbook> = None;
                while let Some((id, req)) = cmd_rx.recv().await {
                    let reply = handle(&mut book, req).await;
                    let events = book.as_ref().map(|b| b.take_connection_events()).unwrap_or_default();
                    for event in events {
                        let _ = out_tx.send((0, Ok(Reply::Connection(event))));
                    }
                    if out_tx.send((id, reply)).is_err() {
                        break;
                    }
                    wake();
                }
                if let Some(b) = book.take() {
                    b.close().await;
                }
            });
        })?;
        Ok(Service { tx: Some(tx), rx, next_id: 0, thread: Some(thread) })
    }

    /// Wysyła polecenie bez czekania na wynik.
    pub fn send(&mut self, req: Request) -> RequestId {
        self.next_id += 1;
        if let Some(tx) = &self.tx {
            // Błąd oznacza zakończony wątek rdzenia; wynik po prostu nie przyjdzie.
            let _ = tx.send((self.next_id, req));
        }
        self.next_id
    }

    /// Następny gotowy wynik, bez czekania (do wywołania w każdej klatce UI).
    pub fn try_recv(&self) -> Option<(RequestId, Result<Reply>)> {
        self.rx.try_recv().ok()
    }

    /// Następny wynik, z czekaniem najwyżej `timeout` (do testów i zamykania programu).
    pub fn recv_timeout(&self, timeout: Duration) -> Option<(RequestId, Result<Reply>)> {
        self.rx.recv_timeout(timeout).ok()
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

async fn handle(book: &mut Option<Logbook>, req: Request) -> Result<Reply> {
    use Request as R;
    match req {
        R::CreateLog { path, multi_op } => open(book, Log::create_sqlite(&path).await?, multi_op).await,
        R::OpenLog { path, multi_op } => open(book, Log::open_sqlite(&path).await?, multi_op).await,
        R::CreatePostgres { config, multi_op } => open(book, Log::create_postgres(&config).await?, multi_op).await,
        R::OpenPostgres { config, multi_op } => open(book, Log::open_postgres(&config).await?, multi_op).await,
        R::ProbePostgres(config) => Ok(Reply::PostgresProbed(crate::pg::probe(&config).await?)),
        R::CloseLog => {
            if let Some(b) = book.take() {
                b.close().await;
            }
            Ok(Reply::Closed)
        }
        req => {
            let b = book.as_mut().ok_or(Error::NoLogOpen)?;
            match req {
                R::ListProfiles => Ok(Reply::Profiles(b.profiles().await?)),
                R::CreateProfile { name, station } => Ok(Reply::Profile(b.create_profile(&name, station).await?)),
                R::EditProfile { id, name, station, confirm } => {
                    Ok(Reply::ProfileEdited(b.edit_profile(id, &name, station, confirm).await?))
                }
                R::RestoreProfileData { id, confirm } => Ok(Reply::Count(b.restore_profile_data(id, confirm).await?)),
                R::SetProfileLocked { id, locked } => {
                    b.set_profile_locked(id, locked).await?;
                    Ok(Reply::Profile(b.profile(id).await?))
                }
                R::DeleteProfile { id, mode, confirm } => Ok(Reply::Count(b.delete_profile(id, mode, confirm).await?)),
                R::ProfileQsoCount { id } => Ok(Reply::Count(b.profile_qso_count(id).await?)),
                R::SetActiveProfile { id } => {
                    b.set_active_profile(id).await?;
                    Ok(Reply::Session(b.session().clone()))
                }
                R::ContestQsos { profile } => Ok(Reply::ContestQsos { profile, rows: b.contest_qsos(profile).await? }),
                R::CheckDuplicate { call, band, mode } => Ok(Reply::Duplicate(b.is_duplicate(&call, &band, &mode).await?)),
                R::ClearActiveProfile => {
                    b.clear_active_profile();
                    Ok(Reply::Session(b.session().clone()))
                }
                R::ProfileQsos(id) => Ok(Reply::Qsos(b.profile_qsos(id).await?)),
                R::ListQsos => Ok(Reply::Qsos(b.qsos().await?)),
                R::ListQsoRows => Ok(Reply::Rows(b.qso_rows().await?)),
                R::QsoRow { id } => Ok(Reply::Row(b.qso_row(id).await?)),
                R::GetQso { id } => Ok(Reply::Qso(b.qso(id).await?)),
                R::SaveQso(q) => Ok(Reply::Qso(b.save_qso(*q).await?)),
                R::EditQso { id, edit } => Ok(Reply::QsoEdited(b.edit_qso_checked(id, *edit).await?)),
                R::DeleteQso { id } => {
                    b.delete_qso(id).await?;
                    Ok(Reply::QsoDeleted(id))
                }
                R::SetQsoOverride { id, column, value } => Ok(Reply::Qso(b.set_qso_override(id, &column, value).await?)),
                R::ClearQsoOverride { id, column } => Ok(Reply::Qso(b.clear_qso_override(id, &column).await?)),
                R::RequestOperatorChange => {
                    b.request_operator_change();
                    Ok(Reply::Session(b.session().clone()))
                }
                R::ChooseOperator(call) => {
                    b.choose_operator(call.as_deref()).await?;
                    Ok(Reply::Session(b.session().clone()))
                }
                R::KnownOperators => Ok(Reply::Operators(b.known_operators().await?)),
                R::SetMultiOp(on) => {
                    b.set_multi_op(on);
                    Ok(Reply::Session(b.session().clone()))
                }
                R::GetSession => Ok(Reply::Session(b.session().clone())),
                R::WorkedSummary => Ok(Reply::Worked(b.worked_summary().await?)),
                R::VuccRows => Ok(Reply::Vucc(b.vucc_rows().await?)),
                R::ImportConfirmations { source, data, cty } => Ok(Reply::Imported(b.import_confirmations(source, &data, cty.as_deref()).await?)),
                R::PendingUploads { key, service, station_call } => {
                    Ok(Reply::PendingUploads { pending: b.pending_uploads(service, station_call.as_deref()).await?, key })
                }
                R::MarkUploaded { service, ids, date } => Ok(Reply::Count(b.mark_uploaded(service, &ids, &date).await?)),
                R::QueuedCards => Ok(Reply::QueuedCards(b.queued_cards().await?)),
                R::MarkCardsSent { ids, date } => Ok(Reply::Count(b.mark_cards_sent(&ids, &date).await?)),
                R::LastDownload { key } => Ok(Reply::LastDownload { last: b.last_download(&key).await?, key }),
                R::ApplyDownload { key, source, data, at, cty } => {
                    Ok(Reply::Downloaded { report: b.import_downloaded_confirmations(source, &key, &data, &at, cty.as_deref()).await?, key })
                }
                R::ImportAdif { adif, profile, contests, progress } => {
                    Ok(Reply::AdifImported(b.import_adif_named(&adif, profile, &contests, Some(&progress)).await?))
                },
                R::ExportAdif { ids, path, progress } => {
                    let count = b.export_adif_file(ids.as_deref(), &path, Some(&progress)).await?;
                    Ok(Reply::AdifExported { path, count })
                }
                R::ExportSota { ids, path } => {
                    let report = b.export_sota_file(ids.as_deref(), &path).await?;
                    Ok(Reply::SotaExported { path, report })
                }
                R::RecalcDxcc(list) => Ok(Reply::DxccRecalc(b.recalc_dxcc(&list).await?)),
                R::SaveLoggedAdif { log_id, profile, adif, cty, solar } => {
                    if b.info().log_id != log_id {
                        return Err(Error::LogChanged);
                    }
                    Ok(Reply::LoggedAdif(b.save_logged_adif_with(&adif, profile, cty.as_deref(), solar).await?))
                }
                R::SyncSnapshot => Ok(Reply::SyncSnapshot { log_id: b.info().log_id, snapshot: Arc::new(b.snapshot().await?) }),
                R::SyncImport { log_id, slave, approved } => {
                    if b.info().log_id != log_id {
                        return Err(Error::LogChanged);
                    }
                    Ok(Reply::SyncImported(b.sync_import(&slave, &approved).await?))
                }
                R::ReceiveProfiles { log_id, profiles, approved } => {
                    if b.info().log_id != log_id {
                        return Err(Error::LogChanged);
                    }
                    Ok(Reply::ProfilesReceived(b.receive_profiles(&profiles, &approved).await?))
                }
                R::CreateLog { .. } | R::OpenLog { .. } | R::CreatePostgres { .. } | R::OpenPostgres { .. } | R::ProbePostgres(_) | R::CloseLog => unreachable!("obsłużone wyżej"),
            }
        }
    }
}

async fn open(book: &mut Option<Logbook>, log: Log, multi_op: bool) -> Result<Reply> {
    if let Some(b) = book.take() {
        b.close().await;
    }
    let b = Logbook::new(log, multi_op);
    let reply = Reply::Opened { info: b.info().clone(), session: b.session().clone() };
    *book = Some(b);
    Ok(reply)
}
