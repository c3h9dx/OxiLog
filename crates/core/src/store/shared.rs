//! Otwarty log PostgreSQL: serwer, lokalna kopia, tryb offline i zmiany z innych stacji
//! (add-postgres-sync D2, D5–D7).
//!
//! Online odczyty i zapisy idą do serwera, offline odczyty do kopii, a nowe QSO do bufora.
//! Nasłuch, sprawdzanie połączenia i wysyłka bufora działają w osobnym zadaniu, więc nie
//! wstrzymują poleceń.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sqlx::postgres::PgListener;
use tokio::sync::{Notify, mpsc};
use tokio::time::Instant;
use uuid::Uuid;

use super::copy::{LocalCopy, PendingQso, PendingState, copy_path};
use super::postgres::{ConnectionEvent, PgStore, Saved};
use super::*;
use crate::pg::PgConfig;

pub(super) type Events = mpsc::UnboundedSender<StoreEvent>;

/// Odstęp sprawdzeń działającego połączenia; z limitem odpowiedzi daje najwyżej 13 s.
const HEARTBEAT: Duration = Duration::from_secs(10);
/// Pierwsza próba po utracie połączenia i odstęp następnych.
const FIRST_RETRY: Duration = Duration::from_secs(2);
const RETRY: Duration = Duration::from_secs(10);
/// Odstęp dwóch udanych sprawdzeń przed powrotem do pracy z serwerem.
const CONFIRM: Duration = Duration::from_secs(1);
/// Najdłuższe oczekiwanie zapisu QSO na lokalną kopię; później kopiuje się w tle.
const COPY_WAIT: Duration = Duration::from_millis(100);
/// Zbieranie powiadomień i najkrótszy odstęp ich obsługi.
const COLLECT: Duration = Duration::from_millis(200);
const INTERVAL: Duration = Duration::from_secs(1);

/// Dlaczego log pracuje offline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfflineReason {
    /// Utrata połączenia w trakcie pracy.
    Lost,
    /// Serwer niedostępny przy otwieraniu: log z kopii z podanego czasu.
    Opened { updated_at: String, reason: String },
    /// Serwer działa, ale najpierw trzeba wysłać dane z bufora z poprzedniej sesji.
    Unsent,
}

/// Zdarzenie w otwartym logu, o które interfejs nie prosił.
#[derive(Debug, Clone)]
pub enum StoreEvent {
    Connection(ConnectionEvent),
    Offline(OfflineReason),
    /// Bufor wysłany; log trzeba wczytać od nowa.
    Online,
    /// Nieudana próba powrotu do pracy z serwerem.
    ReconnectFailed(Arc<Error>),
    /// Bieżąca zawartość bufora.
    Pending(Vec<PendingQso>),
    /// Nowe QSO zapisane w buforze.
    Buffered { call: String },
    /// Wynik wysłania bufora.
    Uploaded { sent: u64, rejected: u64 },
    Rejected { call: String, qso_time: String, reason: String },
    /// Profil usunięty na serwerze, odtworzony dla QSO z bufora.
    ProfileRestored(String),
    /// Zmiany z innych stacji.
    Changed { rows: Vec<QsoRow>, deleted: Vec<Uuid>, profiles: bool, operators: bool },
    /// Cały log trzeba wczytać od nowa, z przyczyną do Dziennika.
    Reload(&'static str),
    /// Inna stacja usunęła aktywny Profil QSO.
    ActiveProfileDeleted(Uuid),
    /// Błąd lokalnej kopii; praca z serwerem trwa dalej.
    CopyFailed(String),
}

#[derive(Debug)]
struct Inner {
    config: PgConfig,
    log_id: Uuid,
    server: PgStore,
    copy: LocalCopy,
    online: AtomicBool,
    /// Czy bufor nie jest pusty; bez niego odczyty online nie sięgają do kopii.
    has_pending: AtomicBool,
    events: Events,
    received: tokio::sync::Mutex<mpsc::UnboundedReceiver<StoreEvent>>,
    /// Zapis do bufora, zmiana jego QSO i powrót do trybu online wykluczają się nawzajem.
    gate: tokio::sync::Mutex<()>,
    lost: Notify,
    /// Polecenie użytkownika: połącz teraz albo wyślij odrzucone jeszcze raz.
    kick: Notify,
    /// Własne QSO potwierdzone w trakcie czytania migawki, której mogło w niej nie być.
    own: Mutex<Option<Vec<QsoRecord>>>,
    task: Mutex<Option<tokio::task::AbortHandle>>,
}

/// Repozytoria otwartego logu PostgreSQL.
#[derive(Debug, Clone)]
pub struct SharedStore {
    inner: Arc<Inner>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl SharedStore {
    /// Log otwarty na serwerze. Pierwsza kopia powstaje przed otwarciem, a następne odświeżają
    /// się w tle (D4).
    pub(crate) async fn online(config: &PgConfig, dir: &Path, log_id: Uuid, created_at: &str) -> Result<SharedStore> {
        let (copy, damaged) = LocalCopy::open_or_create(dir, log_id, created_at).await?;
        let first = copy.updated_at().await?.is_none();
        let pending = copy.pending().await?;
        let unsent = pending.iter().any(|p| p.state != PendingState::Rejected) || !copy.uploads().await?.is_empty();
        copy.retry_rejected().await?;
        let store = Self::new(config, log_id, copy, !unsent);
        if let Some(path) = damaged {
            store.inner.emit(StoreEvent::CopyFailed(format!("the damaged local copy was kept as {}", path.display())));
        }
        store.inner.publish_pending().await?;
        if unsent {
            store.inner.emit(StoreEvent::Offline(OfflineReason::Unsent));
            store.spawn(None, false);
            return Ok(store);
        }
        // Najpierw nasłuch, potem czytanie logu: żadna zmiana nie ginie między nimi (D2).
        let listener = store.inner.server.listen().await?;
        if first {
            store.inner.copy.refresh(&store.inner.server.state().await?, &[]).await?;
        }
        if !pending.is_empty() {
            store.inner.kick.notify_one();
        }
        store.spawn(Some(listener), !first);
        Ok(store)
    }

    /// Log otwarty z kopii, gdy serwer jest niedostępny; `None` bez gotowej kopii (D9).
    pub(crate) async fn offline(config: &PgConfig, dir: &Path, log_id: Uuid, reason: &str) -> Result<Option<(SharedStore, String)>> {
        if !copy_path(dir, log_id).is_file() {
            return Ok(None);
        }
        let copy = LocalCopy::open(dir, log_id).await?;
        let Some(updated_at) = copy.updated_at().await? else { return Ok(None) };
        let created_at = copy.created_at().await?;
        let store = Self::new(config, log_id, copy, false);
        store.inner.emit(StoreEvent::Offline(OfflineReason::Opened { updated_at, reason: reason.to_owned() }));
        store.inner.publish_pending().await?;
        store.spawn(None, false);
        Ok(Some((store, created_at)))
    }

    fn new(config: &PgConfig, log_id: Uuid, copy: LocalCopy, online: bool) -> SharedStore {
        let (events, received) = mpsc::unbounded_channel();
        SharedStore {
            inner: Arc::new(Inner {
                config: config.clone(),
                log_id,
                server: PgStore::new(config.clone(), events.clone()),
                copy,
                online: AtomicBool::new(online),
                has_pending: AtomicBool::new(false),
                events,
                received: tokio::sync::Mutex::new(received),
                gate: tokio::sync::Mutex::new(()),
                lost: Notify::new(),
                kick: Notify::new(),
                own: Mutex::new(None),
                task: Mutex::new(None),
            }),
        }
    }

    fn spawn(&self, listener: Option<PgListener>, refresh: bool) {
        let task = tokio::spawn(run(Arc::clone(&self.inner), listener, refresh));
        *lock(&self.inner.task) = Some(task.abort_handle());
    }

    pub fn is_online(&self) -> bool {
        self.inner.is_online()
    }

    /// Następne zdarzenie. Przerwane oczekiwanie niczego nie gubi.
    pub async fn next_event(&self) -> StoreEvent {
        match self.inner.received.lock().await.recv().await {
            Some(event) => event,
            // Nadawca jest w `inner`, więc kanał się nie zamyka.
            None => std::future::pending().await,
        }
    }

    /// Zdarzenia, które już przyszły.
    pub fn take_events(&self) -> Vec<StoreEvent> {
        let Ok(mut received) = self.inner.received.try_lock() else { return Vec::new() };
        std::iter::from_fn(|| received.try_recv().ok()).collect()
    }

    /// Łączy się od razu, a odrzucone QSO wysyła jeszcze raz.
    pub async fn reconnect(&self) -> Result<()> {
        let retried = {
            let _gate = self.inner.gate.lock().await;
            self.inner.copy.retry_rejected().await?
        };
        if retried > 0 {
            self.inner.publish_pending().await?;
        }
        if retried > 0 || !self.is_online() {
            self.inner.kick.notify_one();
        }
        Ok(())
    }

    pub(super) async fn close(&self) {
        if let Some(task) = lock(&self.inner.task).take() {
            task.abort();
        }
        self.inner.server.close().await;
        self.inner.copy.store.pool().close().await;
    }

    #[doc(hidden)]
    pub(super) fn server(&self) -> &PgStore {
        &self.inner.server
    }

    /// Stan QSO w buforze.
    async fn pending_state(&self, id: Uuid) -> Result<Option<PendingState>> {
        if !self.inner.has_pending.load(Ordering::SeqCst) {
            return Ok(None);
        }
        self.inner.copy.state(id).await
    }

    /// Zapis nowego QSO: najpierw serwer, a bez połączenia bufor (D6).
    async fn save_new(&self, r: &QsoRecord, if_new: bool) -> Result<bool> {
        let inner = &self.inner;
        loop {
            let mut failed = None;
            if inner.is_online() {
                failed = match inner.server.save(r, if_new).await? {
                    Saved::Done(new) => {
                        if new {
                            // Trwające odświeżanie kopii nie może wstrzymać potwierdzenia QSO.
                            let (inner, r) = (Arc::clone(inner), r.clone());
                            let copied = tokio::spawn(async move { inner.add_own(&r).await });
                            let _ = tokio::time::timeout(COPY_WAIT, copied).await;
                        }
                        return Ok(new);
                    }
                    Saved::NotSent(_) => Some(PendingState::Waiting),
                    Saved::Unknown(_) => Some(PendingState::Uncertain),
                };
            }
            let _gate = inner.gate.lock().await;
            match failed {
                // Połączenie wróciło, zanim QSO trafiło do bufora.
                None if inner.is_online() => continue,
                None => {}
                Some(_) => inner.go_offline(),
            }
            let new = inner.copy.buffer(r, failed.unwrap_or(PendingState::Waiting), if_new).await?;
            if new {
                inner.emit(StoreEvent::Buffered { call: r.qso.call.clone() });
                inner.publish_pending().await?;
            }
            return Ok(new);
        }
    }

    /// Zmiana QSO z bufora; `None`, gdy QSO nie jest w buforze.
    async fn change_pending(&self, id: Uuid, change: impl Future<Output = Result<bool>>) -> Result<Option<bool>> {
        let inner = &self.inner;
        if self.pending_state(id).await?.is_none() {
            return Ok(None);
        }
        let _gate = inner.gate.lock().await;
        // Wysyłka mogła w tej chwili wziąć albo wysłać to QSO.
        match inner.copy.state(id).await? {
            None => return Ok(None),
            Some(PendingState::Uncertain) => return Err(Error::QsoUncertain),
            Some(PendingState::Waiting | PendingState::Rejected) => {}
        }
        let done = change.await?;
        if inner.copy.store.get_qso(id).await?.is_some() {
            inner.copy.set_state(id, PendingState::Waiting, None).await?;
            if inner.is_online() {
                inner.kick.notify_one();
            }
        }
        inner.publish_pending().await?;
        Ok(Some(done))
    }

    /// QSO, których nie ma jeszcze na serwerze.
    async fn pending_list(&self) -> Result<Vec<Uuid>> {
        if !self.inner.has_pending.load(Ordering::SeqCst) {
            return Ok(Vec::new());
        }
        Ok(self.inner.copy.pending().await?.into_iter().map(|p| p.id).collect())
    }
}

impl Inner {
    fn is_online(&self) -> bool {
        self.online.load(Ordering::SeqCst)
    }

    fn emit(&self, event: StoreEvent) {
        let _ = self.events.send(event);
    }

    fn go_offline(&self) {
        if self.online.swap(false, Ordering::SeqCst) {
            self.emit(StoreEvent::Offline(OfflineReason::Lost));
            self.lost.notify_one();
        }
    }

    /// Wynik działania na serwerze; utrata połączenia przełącza w tryb offline.
    fn check<T>(&self, r: Result<T>) -> Result<T> {
        if let Err(Error::ConnectionLost(_)) = &r {
            self.go_offline();
        }
        r
    }

    async fn publish_pending(&self) -> Result<()> {
        let list = self.copy.pending().await?;
        if self.has_pending.swap(!list.is_empty(), Ordering::SeqCst) || !list.is_empty() {
            self.emit(StoreEvent::Pending(list));
        }
        Ok(())
    }

    fn copy_failed(&self, e: &Error) {
        self.emit(StoreEvent::CopyFailed(e.to_string()));
    }

    async fn add_own(&self, r: &QsoRecord) {
        if let Some(own) = &mut *lock(&self.own) {
            own.push(r.clone());
        }
        if let Err(e) = self.copy.add_own(r).await {
            self.copy_failed(&e);
        }
    }

    /// Doprowadza kopię do stanu serwera. Błąd samej kopii nie zatrzymuje pracy z serwerem.
    async fn refresh_copy(&self) -> Result<()> {
        *lock(&self.own) = Some(Vec::new());
        let state = self.server.state().await;
        let own = lock(&self.own).take().unwrap_or_default();
        if let Err(e) = self.copy.refresh(&state?, &own).await {
            self.copy_failed(&e);
        }
        Ok(())
    }

    /// Wysyła bufor od najstarszego QSO (D7). Zwraca, czy coś dotarło na serwer.
    async fn upload(&self) -> Result<bool> {
        let (mut sent, mut rejected) = (0, 0);
        let result = self.upload_all(&mut sent, &mut rejected).await;
        if sent + rejected > 0 {
            self.publish_pending().await?;
            self.emit(StoreEvent::Uploaded { sent, rejected });
        }
        result.map(|()| sent > 0)
    }

    async fn upload_all(&self, sent: &mut u64, rejected: &mut u64) -> Result<()> {
        loop {
            // Nowe QSO zapisane w trakcie wysyłki idą w tym samym przebiegu.
            let list = self.copy.pending().await?;
            let mut list = list.into_iter().filter(|p| p.state != PendingState::Rejected).peekable();
            if list.peek().is_none() {
                return Ok(());
            }
            for p in list {
                let mut conn = self.server.acquire().await?;
                let taken = {
                    let _gate = self.gate.lock().await;
                    self.copy.take(p.id).await?
                };
                let Some(out) = taken else { continue };
                match self.server.upload(&mut conn, &out.record, out.profile.as_ref()).await {
                    Ok(restored) => {
                        self.copy.sent(p.id).await?;
                        *sent += 1;
                        if let (true, Some(profile)) = (restored, out.profile) {
                            self.emit(StoreEvent::ProfileRestored(profile.name));
                        }
                    }
                    // Wynik niepewny; to samo QSO można bezpiecznie wysłać jeszcze raz.
                    Err(e @ Error::ConnectionLost(_)) => return Err(e),
                    Err(e @ Error::DatabaseBusy) => {
                        self.copy.set_state(p.id, out.before, None).await?;
                        return Err(e);
                    }
                    Err(e) => {
                        let reason = e.to_string();
                        self.copy.set_state(p.id, PendingState::Rejected, Some(&reason)).await?;
                        *rejected += 1;
                        let (call, qso_time) = (out.record.qso.call, out.record.qso_time);
                        self.emit(StoreEvent::Rejected { call, qso_time, reason });
                    }
                }
            }
        }
    }

    /// Zapisuje na serwerze stany „wysłane” zapamiętane bez połączenia (D7).
    async fn upload_states(&self) -> Result<()> {
        for (service, date, ids) in self.copy.uploads().await? {
            match self.server.mark_uploaded(service, &ids, &date).await {
                Ok(_) => self.copy.forget_uploads(service, &ids).await?,
                Err(e @ (Error::ConnectionLost(_) | Error::DatabaseBusy)) => return Err(e),
                Err(e) => self.copy_failed(&e),
            }
        }
        Ok(())
    }

    /// Powrót do pracy z serwerem; zwraca trwający nasłuch.
    async fn come_back(&self, asked: bool) -> Result<PgListener> {
        self.same_log().await?;
        if !asked {
            // Dwa udane sprawdzenia, żeby krótkie przerwy nie powodowały wczytywania logu.
            tokio::time::sleep(CONFIRM).await;
            self.same_log().await?;
        }
        tokio::select! {
            r = self.resume() => r,
            e = self.heartbeat() => Err(e),
        }
    }

    async fn same_log(&self) -> Result<()> {
        let (id, _) = crate::pg::open(&self.config).await?;
        if id == self.log_id { Ok(()) } else { Err(Error::OtherLog) }
    }

    async fn resume(&self) -> Result<PgListener> {
        let listener = self.server.listen().await?;
        loop {
            self.upload().await?;
            self.upload_states().await?;
            self.refresh_copy().await?;
            let _gate = self.gate.lock().await;
            let pending = self.copy.pending().await?;
            if pending.iter().all(|p| p.state == PendingState::Rejected) {
                self.online.store(true, Ordering::SeqCst);
                self.emit(StoreEvent::Online);
                return Ok(listener);
            }
        }
    }

    /// Kończy się błędem, gdy serwer przestanie odpowiadać.
    async fn heartbeat(&self) -> Error {
        loop {
            tokio::time::sleep(HEARTBEAT).await;
            if let Err(e @ Error::ConnectionLost(_)) = self.server.ping().await {
                return e;
            }
        }
    }

    async fn wait_offline(&self) {
        while self.is_online() {
            self.lost.notified().await;
        }
    }

    /// Praca online do utraty połączenia albo samego nasłuchu.
    async fn work(&self, listener: PgListener, refresh: bool) {
        let (tx, rx) = mpsc::unbounded_channel();
        tokio::select! {
            () = forward(listener, tx) => {}
            () = self.wait_offline() => {}
            _ = self.heartbeat() => self.go_offline(),
            e = self.follow(rx, refresh) => {
                let _ = self.check(Err::<(), _>(e));
            }
        }
    }

    /// Nanosi cudze i własne zmiany na kopię, a o cudzych mówi interfejsowi.
    async fn follow(&self, mut notices: mpsc::UnboundedReceiver<Notice>, refresh: bool) -> Error {
        if refresh && let Err(e) = self.refresh_copy().await {
            return e;
        }
        loop {
            let mut batch = Batch::default();
            tokio::select! {
                n = notices.recv() => match n {
                    Some(n) => batch.add(n, self),
                    // Koniec nasłuchu kończy całą pracę w `work`.
                    None => std::future::pending().await,
                },
                () = self.kick.notified() => {
                    match self.upload().await {
                        Ok(true) => self.emit(StoreEvent::Reload("buffered QSOs sent")),
                        Ok(false) => {}
                        Err(e @ Error::ConnectionLost(_)) => return e,
                        Err(e) => {
                            // Np. zajęta baza: te QSO nadal czekają.
                            self.emit(StoreEvent::ReconnectFailed(Arc::new(e)));
                            tokio::time::sleep(FIRST_RETRY).await;
                            self.kick.notify_one();
                        }
                    }
                    continue;
                }
            }
            tokio::time::sleep(COLLECT).await;
            while let Ok(n) = notices.try_recv() {
                batch.add(n, self);
            }
            let started = Instant::now();
            match self.apply(batch).await {
                Err(e @ Error::ConnectionLost(_)) => return e,
                Err(e) => {
                    self.copy_failed(&e);
                    self.emit(StoreEvent::Reload("changes could not be applied"));
                }
                Ok(()) => {}
            }
            tokio::time::sleep_until(started + INTERVAL).await;
        }
    }

    async fn apply(&self, batch: Batch) -> Result<()> {
        if batch.all {
            self.refresh_copy().await?;
        } else if !batch.is_empty() {
            let ids: Vec<Uuid> = batch.qsos.iter().copied().collect();
            let state = self.server.changes(&ids).await?;
            self.copy.apply(&ids, &state).await?;
        }
        if let Some(reason) = batch.reload {
            self.emit(StoreEvent::Reload(reason));
        } else if !batch.foreign.is_empty() || batch.profiles || batch.operators {
            let ids: Vec<Uuid> = batch.foreign.iter().copied().collect();
            let rows = self.copy.store.rows_of(&ids).await?;
            let deleted = ids.into_iter().filter(|id| rows.iter().all(|r| r.id != *id)).collect();
            self.emit(StoreEvent::Changed { rows, deleted, profiles: batch.profiles, operators: batch.operators });
        }
        Ok(())
    }
}

/// Powiadomienie triggera (D1).
#[derive(Debug, serde::Deserialize)]
struct Notice {
    schema: String,
    #[serde(default)]
    table: String,
    #[serde(default)]
    op: String,
    client: String,
    #[serde(default)]
    ids: Vec<Uuid>,
    #[serde(default)]
    reload: bool,
}

/// Powiadomienia obsługiwane razem.
#[derive(Default)]
struct Batch {
    /// QSO zmienione przez kogokolwiek, także przez tę kopię programu.
    qsos: BTreeSet<Uuid>,
    /// QSO zmienione przez innych.
    foreign: BTreeSet<Uuid>,
    /// Zmiana profili albo operatorów przez kogokolwiek.
    lists: bool,
    profiles: bool,
    operators: bool,
    /// Kopię trzeba odświeżyć w całości.
    all: bool,
    /// Interfejs ma wczytać log od nowa.
    reload: Option<&'static str>,
}

impl Batch {
    fn is_empty(&self) -> bool {
        self.qsos.is_empty() && !self.lists
    }

    fn add(&mut self, n: Notice, inner: &Inner) {
        if n.schema != inner.config.schema {
            return;
        }
        let foreign = n.client != inner.server.client();
        if n.reload {
            self.all = true;
            if foreign {
                self.reload = Some("many records changed by another station");
            }
            return;
        }
        match n.table.as_str() {
            "qso" => {
                self.qsos.extend(&n.ids);
                if foreign {
                    self.foreign.extend(&n.ids);
                }
            }
            "qso_profile" => {
                self.lists = true;
                self.profiles |= foreign;
                // Dane stacji w wierszach QSO pochodzą z profilu.
                if foreign && n.op != "insert" {
                    self.reload = Some("QSO Profile changed by another station");
                }
            }
            _ => {
                self.lists = true;
                self.operators |= foreign;
            }
        }
    }
}

/// Przekazuje powiadomienia do końca połączenia. Osobno, bo przerwane czytanie z gniazda
/// mogłoby zgubić powiadomienie.
async fn forward(mut listener: PgListener, to: mpsc::UnboundedSender<Notice>) {
    while let Ok(Some(n)) = listener.try_recv().await {
        // Obce powiadomienie na tym kanale nie jest błędem logu.
        if let Ok(notice) = serde_json::from_str(n.payload()) {
            let _ = to.send(notice);
        }
    }
}

/// Zadanie w tle: online nasłuchuje zmian, offline próbuje wrócić.
async fn run(inner: Arc<Inner>, mut listener: Option<PgListener>, mut refresh: bool) {
    let mut wait = if inner.is_online() { FIRST_RETRY } else { Duration::ZERO };
    loop {
        if inner.is_online() {
            match listener.take() {
                Some(l) => {
                    inner.work(l, std::mem::take(&mut refresh)).await;
                    wait = FIRST_RETRY;
                }
                // Zerwany sam nasłuch: zmiany z tego czasu widać dopiero w całym logu.
                None => match inner.check(inner.server.listen().await) {
                    Ok(l) => {
                        (listener, refresh) = (Some(l), true);
                        inner.emit(StoreEvent::Reload("change notifications were interrupted"));
                    }
                    Err(Error::ConnectionLost(_)) => {}
                    Err(e) => {
                        inner.emit(StoreEvent::ReconnectFailed(Arc::new(e)));
                        inner.go_offline();
                    }
                },
            }
            continue;
        }
        let asked = tokio::select! {
            () = tokio::time::sleep(wait) => false,
            () = inner.kick.notified() => true,
        };
        wait = RETRY;
        match inner.come_back(asked).await {
            Ok(l) => listener = Some(l),
            Err(e) => inner.emit(StoreEvent::ReconnectFailed(Arc::new(e))),
        }
    }
}

/// Odczyt: online z serwera, a offline albo po utracie połączenia z kopii.
macro_rules! read {
    ($self:ident, $s:ident => $call:expr) => {{
        if $self.is_online() {
            let $s = &$self.inner.server;
            match $self.inner.check($call.await) {
                Err(Error::ConnectionLost(_)) => {}
                r => return r,
            }
        }
        let $s = &$self.inner.copy.store;
        $call.await
    }};
}

/// Zapis, który wymaga serwera (D5).
macro_rules! write {
    ($self:ident, $s:ident => $call:expr) => {{
        if !$self.is_online() {
            return Err(Error::Offline);
        }
        let $s = &$self.inner.server;
        $self.inner.check($call.await)
    }};
}

impl ProfileRepository for SharedStore {
    async fn insert_profile(&self, p: &QsoProfile) -> Result<()> {
        write!(self, s => s.insert_profile(p))
    }

    async fn get_profile(&self, id: Uuid) -> Result<Option<QsoProfile>> {
        read!(self, s => s.get_profile(id))
    }

    async fn list_profiles(&self) -> Result<Vec<QsoProfile>> {
        read!(self, s => s.list_profiles())
    }

    async fn update_profile(&self, p: &QsoProfile, mark_clublog: bool) -> Result<Option<u64>> {
        write!(self, s => s.update_profile(p, mark_clublog))
    }

    async fn set_profile_locked(&self, id: Uuid, locked: bool) -> Result<bool> {
        write!(self, s => s.set_profile_locked(id, locked))
    }

    async fn count_profile_qsos(&self, id: Uuid) -> Result<u64> {
        read!(self, s => s.count_profile_qsos(id))
    }

    async fn count_qsos_inheriting(&self, id: Uuid, columns: &[&'static str]) -> Result<u64> {
        read!(self, s => s.count_qsos_inheriting(id, columns))
    }

    async fn count_qsos_with_overrides(&self, id: Uuid) -> Result<u64> {
        read!(self, s => s.count_qsos_with_overrides(id))
    }

    async fn clear_overrides(&self, id: Uuid) -> Result<u64> {
        write!(self, s => s.clear_overrides(id))
    }

    async fn delete_profile_with_qsos(&self, id: Uuid) -> Result<u64> {
        write!(self, s => s.delete_profile_with_qsos(id))
    }

    async fn delete_profile_keep_qsos(&self, id: Uuid) -> Result<u64> {
        write!(self, s => s.delete_profile_keep_qsos(id))
    }
}

impl QsoRepository for SharedStore {
    async fn insert_qso(&self, q: &QsoRecord) -> Result<()> {
        self.save_new(q, false).await.map(|_| ())
    }

    async fn insert_qsos(&self, records: &[QsoRecord], progress: Option<&AtomicU64>) -> Result<u64> {
        write!(self, s => s.insert_qsos(records, progress))
    }

    async fn insert_import(&self, items: &[ImportItem], contests: &ContestNames, progress: Option<&AtomicU64>) -> Result<ImportWrite> {
        write!(self, s => s.insert_import(items, contests, progress))
    }

    async fn insert_qso_if_new(&self, q: &QsoRecord) -> Result<bool> {
        self.save_new(q, true).await
    }

    async fn adif_extra(&self, id: Uuid) -> Result<Option<String>> {
        if self.pending_state(id).await?.is_some() {
            return self.inner.copy.store.adif_extra(id).await;
        }
        read!(self, s => s.adif_extra(id))
    }

    async fn dup_keys(&self) -> Result<Vec<DupKey>> {
        read!(self, s => s.dup_keys())
    }

    async fn get_qso(&self, id: Uuid) -> Result<Option<Qso>> {
        if self.pending_state(id).await?.is_some() {
            return self.inner.copy.store.get_qso(id).await;
        }
        read!(self, s => s.get_qso(id))
    }

    async fn profile_qsos(&self, profile: Uuid) -> Result<Vec<Qso>> {
        read!(self, s => s.profile_qsos(profile))
    }

    async fn list_qsos(&self) -> Result<Vec<Qso>> {
        read!(self, s => s.list_qsos())
    }

    async fn update_qso(&self, id: Uuid, e: &QsoEdit, upload: &UploadStatus, card_sent: &CardSent, adif_extra: Option<Option<String>>) -> Result<bool> {
        let change = self.inner.copy.store.update_qso(id, e, upload, card_sent, adif_extra.clone());
        if let Some(done) = self.change_pending(id, change).await? {
            return Ok(done);
        }
        write!(self, s => s.update_qso(id, e, upload, card_sent, adif_extra))
    }

    async fn delete_qso(&self, id: Uuid) -> Result<bool> {
        if let Some(done) = self.change_pending(id, self.inner.copy.store.delete_qso(id)).await? {
            return Ok(done);
        }
        write!(self, s => s.delete_qso(id))
    }

    /// Online także odrzucone QSO, których nie ma na serwerze.
    async fn list_qso_rows(&self) -> Result<Vec<QsoRow>> {
        if self.is_online() {
            let pending = self.inner.copy.store.rows_of(&self.pending_list().await?).await?;
            match self.inner.check(self.inner.server.list_qso_rows().await) {
                Err(Error::ConnectionLost(_)) => {}
                Ok(mut rows) => {
                    let known: std::collections::HashSet<Uuid> = if pending.is_empty() { Default::default() } else { rows.iter().map(|r| r.id).collect() };
                    rows.extend(pending.into_iter().filter(|r| !known.contains(&r.id)));
                    return Ok(rows);
                }
                r => return r,
            }
        }
        self.inner.copy.store.list_qso_rows().await
    }

    async fn get_qso_row(&self, id: Uuid) -> Result<Option<QsoRow>> {
        if self.pending_state(id).await?.is_some() {
            return self.inner.copy.store.get_qso_row(id).await;
        }
        read!(self, s => s.get_qso_row(id))
    }

    async fn set_qso_override(&self, id: Uuid, column: &'static str, value: Option<Value>) -> Result<bool> {
        if let Some(done) = self.change_pending(id, self.inner.copy.store.set_qso_override(id, column, value.clone())).await? {
            return Ok(done);
        }
        write!(self, s => s.set_qso_override(id, column, value))
    }

    async fn qsos_without_dxcc(&self) -> Result<Vec<(Uuid, String)>> {
        write!(self, s => s.qsos_without_dxcc())
    }

    async fn fill_dxcc(&self, batch: &[(Uuid, DxccFields)]) -> Result<u64> {
        write!(self, s => s.fill_dxcc(batch))
    }

    async fn worked_summary(&self) -> Result<Vec<WorkedRow>> {
        read!(self, s => s.worked_summary())
    }

    async fn vucc_rows(&self) -> Result<Vec<VuccRow>> {
        read!(self, s => s.vucc_rows())
    }

    async fn qso_match_rows(&self, source: QslSource) -> Result<Vec<MatchRow>> {
        write!(self, s => s.qso_match_rows(source))
    }

    async fn set_confirmations(&self, source: QslSource, items: &[(Uuid, String)], details: &[DetailsUpdate], sync: Option<(&str, &str)>) -> Result<u64> {
        write!(self, s => s.set_confirmations(source, items, details, sync))
    }

    /// Offline niedostępne: serwis dostałby QSO, których nie ma jeszcze na serwerze.
    async fn pending_uploads(&self, service: UploadService) -> Result<Vec<Qso>> {
        write!(self, s => s.pending_uploads(service))
    }

    /// Serwis już przyjął te QSO, więc bez połączenia stan czeka na dysku.
    async fn mark_uploaded(&self, service: UploadService, ids: &[Uuid], date: &str) -> Result<u64> {
        if self.is_online() {
            match self.inner.check(self.inner.server.mark_uploaded(service, ids, date).await) {
                Err(Error::ConnectionLost(_)) => {}
                r => return r,
            }
        }
        self.inner.copy.remember_uploads(service, ids, date).await
    }

    async fn queued_cards(&self) -> Result<Vec<Qso>> {
        read!(self, s => s.queued_cards())
    }

    async fn mark_cards_sent(&self, ids: &[Uuid], date: &str) -> Result<u64> {
        write!(self, s => s.mark_cards_sent(ids, date))
    }

    async fn card_rows(&self, station: &str) -> Result<Vec<CardRow>> {
        write!(self, s => s.card_rows(station))
    }

    async fn queue_cards(&self, changes: &[CardChange]) -> Result<Vec<Uuid>> {
        write!(self, s => s.queue_cards(changes))
    }

    async fn order_cards(&self, ids: &[Uuid]) -> Result<Vec<Uuid>> {
        write!(self, s => s.order_cards(ids))
    }

    async fn last_download(&self, service: &str) -> Result<Option<String>> {
        write!(self, s => s.last_download(service))
    }
}

impl OperatorRepository for SharedStore {
    /// Offline operator trafia do kopii, a na serwer razem ze swoim pierwszym QSO.
    async fn add_operator(&self, call: &str) -> Result<()> {
        read!(self, s => s.add_operator(call))
    }

    async fn list_operators(&self) -> Result<Vec<String>> {
        read!(self, s => s.list_operators())
    }
}

impl LogRepository for SharedStore {
    /// Migawka dla innego komputera, więc nigdy ze starej kopii.
    async fn snapshot(&self) -> Result<LogSnapshot> {
        write!(self, s => s.snapshot())
    }

    async fn sync_import(&self, slave: &LogSnapshot, approved: &[ProfileQuestion]) -> Result<SyncOutcome> {
        write!(self, s => s.sync_import(slave, approved))
    }

    async fn receive_profiles(&self, sent: &[QsoProfile], approved: &[ProfileQuestion]) -> Result<ProfilesOutcome> {
        write!(self, s => s.receive_profiles(sent, approved))
    }

    async fn contest_qsos(&self, profile: Uuid) -> Result<Vec<crate::contest::ContestQso>> {
        read!(self, s => s.contest_qsos(profile))
    }

    /// Bez przejścia na kopię w połowie: plik miałby część QSO dwa razy.
    async fn export_rows(&self, ids: Option<&[Uuid]>, f: ExportRow<'_>) -> Result<()> {
        if !self.is_online() {
            return self.inner.copy.store.export_rows(ids, f).await;
        }
        let mut rejected = self.pending_list().await?;
        rejected.retain(|id| ids.is_none_or(|ids| ids.contains(id)));
        self.inner
            .check(
                self.inner
                    .server
                    .export_rows(ids, &mut |q, extra| {
                        rejected.retain(|id| *id != q.id);
                        f(q, extra)
                    })
                    .await,
            )?;
        self.inner.copy.store.export_rows(Some(&rejected), f).await
    }

    async fn qso_modes_for(&self, call: &str, band: &str, profile: Uuid) -> Result<Vec<String>> {
        read!(self, s => s.qso_modes_for(call, band, profile))
    }
}

/// Plik kopii logu w katalogu `dir`.
pub fn local_copy_path(dir: &Path, log_id: Uuid) -> PathBuf {
    copy_path(dir, log_id)
}
