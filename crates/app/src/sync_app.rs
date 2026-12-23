//! Synchronizacja logów w aplikacji (add-log-sync-network, grupa 4): udostępnianie otwartego
//! logu, okno „Logi w sieci”, pobranie logu i wysyłka profili.

use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;

use iced::{Subscription, Task};
use oxilog_core::adif::Problem;
use oxilog_core::station_fields::STATION_FIELDS;
use oxilog_core::sync::{self, FieldDiff, JournalEntry, JournalLevel, LogSnapshot, ProfileDiff, ProfileQuestion, ProfilesOutcome, SyncOutcome, SyncReport};
use oxilog_core::{Error, QsoProfile, Request};
use uuid::Uuid;

use super::{App, Message};
use crate::applog::Level;
use crate::state::Kind;
use crate::sync_api::{self as api, Info};
use crate::sync_client::{self as client, BrowseEvent, FoundLog, Sent, SyncError};
use crate::sync_server::{self as server, Answer, Reply, ShareEvent, ShareRequest, Target};

/// Źródło wpisów Dziennika.
pub(crate) const SOURCE: &str = "sync";

#[derive(Debug, Clone)]
pub enum Action {
    Share(u64, ShareEvent),
    /// Okno z adresem udostępnionego logu.
    ShareWindow(bool),
    Browse(u64, BrowseEvent),
    Address(String),
    Connect,
    Connected(u64, Result<Info, SyncError>),
    Select(String),
    Download,
    Downloaded(u64, Result<Arc<LogSnapshot>, SyncError>),
    ChooseProfiles,
    PickProfile(Uuid, bool),
    SendProfiles,
    Sent(u64, Result<Sent, SyncError>),
    Approve,
    /// Krok wstecz albo zamknięcie okna „Logi w sieci” (×, Esc).
    Back,
}

/// Polecenie rdzenia, którego wynik wraca do synchronizacji.
#[derive(Debug, Clone)]
pub enum Job {
    /// Log dla drugiego komputera.
    Snapshot { from: IpAddr, reply: Reply },
    /// Profile od drugiego komputera.
    Receive { from: IpAddr, reply: Reply },
    /// Import pobranego logu.
    Import(u64),
}

/// Udostępnianie otwartego logu.
#[derive(Debug)]
pub(crate) struct Share {
    /// Numer włączenia: rozróżnia zdarzenia poprzedniego serwera.
    id: u64,
    pub target: Target,
    /// Port i adresy; puste do uruchomienia serwera.
    pub running: Option<(u16, Vec<Ipv4Addr>)>,
    pub discovery_error: Option<String>,
}

/// Co zostało wysłane i czeka na zgodę albo wynik.
#[derive(Debug, Clone)]
pub(crate) enum Pending {
    Import { log_id: Uuid, slave: Arc<LogSnapshot> },
    Send { profiles: Vec<QsoProfile> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Busy {
    Connecting,
    Downloading,
    Importing,
    Sending,
}

#[derive(Debug)]
pub(crate) enum Stage {
    List,
    Busy(Busy),
    /// Wybór profili do wysłania.
    Profiles(BTreeSet<Uuid>),
    Approval(Vec<ProfileQuestion>),
    /// Wynik albo błąd (`true`).
    Result(Vec<String>, bool),
}

/// Okno „Logi w sieci”.
#[derive(Debug)]
pub(crate) struct LogsWindow {
    id: u64,
    found: Vec<FoundLog>,
    /// Log z adresu wpisanego ręcznie.
    manual: Option<FoundLog>,
    pub discovery_error: Option<String>,
    pub address: String,
    pub address_error: Option<String>,
    selected: Option<String>,
    pub stage: Stage,
    /// Adres logu, z którym trwa działanie.
    peer: String,
    pending: Option<Pending>,
    /// Numer działania: wynik przerwanego jest pomijany.
    job: u64,
    /// Zadanie sieciowe, przerywane razem z oknem albo krokiem.
    transfer: Option<iced::task::Handle>,
}

impl LogsWindow {
    /// Logi do pokazania: z wykrywania i z wpisanego adresu.
    pub fn logs(&self) -> Vec<&FoundLog> {
        let manual = self.manual.iter().filter(|m| self.found.iter().all(|f| f.address != m.address));
        self.found.iter().chain(manual).collect()
    }

    /// Wybrany log, jeśli nadal jest na liście.
    pub fn selected(&self) -> Option<&FoundLog> {
        self.logs().into_iter().find(|l| Some(&l.address) == self.selected.as_ref() && l.incompatible.is_none())
    }

    pub fn sending(&self) -> bool {
        matches!(self.pending, Some(Pending::Send { .. }))
    }

    /// Działania, których nie da się przerwać: zapis mógł już nastąpić.
    pub fn locked(&self) -> bool {
        matches!(self.stage, Stage::Busy(Busy::Importing | Busy::Sending))
    }

    fn show(&mut self, stage: Stage) {
        self.stage = stage;
        self.transfer = None;
    }
}

/// Stan synchronizacji.
#[derive(Debug)]
pub(crate) struct State {
    /// Losowa część identyfikatora tej kopii programu (D2).
    copy: String,
    counter: u64,
    pub share: Option<Share>,
    pub share_window: bool,
    pub logs: Option<LogsWindow>,
}

impl Default for State {
    fn default() -> Self {
        Self { copy: crate::mdns::random_id(), counter: 0, share: None, share_window: false, logs: None }
    }
}

impl State {
    fn next(&mut self) -> u64 {
        self.counter += 1;
        self.counter
    }
}

fn log(level: Level, text: impl std::fmt::Display) {
    crate::applog::add(level, SOURCE, format!("Log sync: {text}"));
}

/// Wpisy ułożone przez rdzeń (add-log-sync-import).
fn journal(entries: Vec<JournalEntry>) {
    for JournalEntry { level, text } in entries {
        let level = match level {
            JournalLevel::Debug => Level::Debug,
            JournalLevel::Info => Level::Info,
            JournalLevel::Warn => Level::Warn,
            JournalLevel::Error => Level::Error,
        };
        crate::applog::add(level, SOURCE, text);
    }
}

/// Nazwa stanowiska z Ustawień, a gdy jest pusta: nazwa komputera (D2).
fn station(setting: &str, host: &str) -> String {
    let name = if setting.trim().is_empty() { host.strip_suffix(".local").unwrap_or(host) } else { setting };
    name.trim().to_owned()
}

/// Wiersz różnicy: pole i obie wartości.
pub(crate) fn difference(d: &FieldDiff) -> String {
    let value = |v: &Option<String>| v.clone().unwrap_or_else(|| tr!("value-none"));
    let field = STATION_FIELDS.iter().find(|f| f.adif == d.field).map_or_else(|| d.field.clone(), |f| crate::i18n::field_label(f.column));
    tr!("sync-difference", field = field, master = value(&d.master), slave = value(&d.slave))
}

fn different_profiles(profiles: &[ProfileDiff]) -> Vec<String> {
    let mut lines = vec![tr!("sync-differ")];
    for p in profiles {
        lines.push(tr!("sync-differ-profile", name = p.name.as_str()));
        lines.extend(p.differences.iter().map(|d| format!("  {}", difference(d))));
    }
    lines.push(tr!("sync-differ-hint"));
    lines
}

/// Wiersze raportu z pobrania logu.
fn report_lines(r: &SyncReport) -> Vec<String> {
    let mut lines = vec![tr!("sync-report-new", count = r.new), tr!("sync-report-already", count = r.already_imported)];
    if r.profiles_created > 0 {
        lines.push(tr!("sync-report-profiles", count = r.profiles_created));
    }
    lines.push(tr!("sync-report-double", count = r.double_logged.len()));
    lines.push(tr!("sync-report-mismatched", count = r.mismatched.len()));
    lines
}

/// Problematyczne wpisy z danymi ze slave: niezgodne, a po nich podwójnie zalogowane
/// (add-import-problems-window D4).
fn problems(r: &SyncReport) -> Vec<Problem> {
    let time = |t: &str| t.get(..16).unwrap_or(t).replace('T', " ");
    let mismatched = r.mismatched.iter().map(|m| {
        let differences = m.differences.iter().map(difference).collect::<Vec<_>>().join("; ");
        let comment = tr!("sync-report-mismatched-item", call = m.call.as_str(), time = time(&m.qso_time), differences = differences);
        Problem { comment, record: m.record.clone() }
    });
    let double = r.double_logged.iter().map(|d| {
        let (mode, band) = (d.mode.as_str(), d.band.as_deref().unwrap_or_default());
        let comment =
            tr!("sync-report-double-item", call = d.call.as_str(), band = band, mode = mode, time = time(&d.qso_time), master = time(&d.master_time));
        Problem { comment, record: d.record.clone() }
    });
    mismatched.chain(double).collect()
}

impl App {
    pub(super) fn sync_subscriptions(&self, subs: &mut Vec<Subscription<Message>>) {
        if let Some(s) = &self.sync.share {
            // Wyłączenie zamyka port i wycofuje ogłoszenie (D6).
            subs.push(Subscription::run_with((s.id, s.target.clone()), share_events).map(|(id, e)| Message::Sync(Action::Share(id, e))));
        }
        if let Some(w) = &self.sync.logs {
            subs.push(Subscription::run_with((w.id, self.sync.copy.clone()), browse_events).map(|(id, e)| Message::Sync(Action::Browse(id, e))));
        }
    }

    /// Synchronizacja → Udostępnij log: włącza albo wyłącza.
    pub(super) fn toggle_share(&mut self) {
        if self.sync.share.is_some() {
            self.stop_sharing();
            return;
        }
        let Some(log) = &self.core.log else { return };
        let station = station(&self.settings.station_name, &gethostname::gethostname().to_string_lossy());
        let target = Target {
            log_id: log.info.log_id,
            instance: crate::mdns::instance(&station, &self.sync.copy),
            station,
            log: log.info.path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        };
        let id = self.sync.next();
        self.sync.share = Some(Share { id, target, running: None, discovery_error: None });
        self.sync.share_window = true;
        self.raise_dialog = true;
    }

    pub(super) fn stop_sharing(&mut self) {
        self.sync.share_window = false;
        if self.sync.share.take().is_some_and(|s| s.running.is_some()) {
            log(Level::Info, "sharing stopped");
        }
    }

    /// Log zamknięty albo zmieniony: koniec udostępniania i działań na poprzednim logu.
    pub(super) fn sync_log_closed(&mut self) {
        self.stop_sharing();
        self.sync.logs = None;
    }

    /// Synchronizacja → Logi w sieci…
    pub(super) fn open_network_logs(&mut self) {
        self.raise_dialog = true;
        if self.sync.logs.is_some() || self.core.log.is_none() {
            return;
        }
        let id = self.sync.next();
        self.sync.logs = Some(LogsWindow {
            id,
            found: Vec::new(),
            manual: None,
            discovery_error: None,
            address: self.settings.sync_address.clone(),
            address_error: None,
            selected: None,
            stage: Stage::List,
            peer: String::new(),
            pending: None,
            job: 0,
            transfer: None,
        });
    }

    pub(super) fn sync_action(&mut self, action: Action) -> Task<Message> {
        match action {
            Action::Share(id, event) => {
                self.share_event(id, event);
                return Task::none();
            }
            Action::ShareWindow(open) => {
                self.sync.share_window = open && self.sync.share.is_some();
                return Task::none();
            }
            _ => {}
        }
        let next = self.sync.next();
        let Some(w) = &mut self.sync.logs else { return Task::none() };
        match action {
            Action::Share(..) | Action::ShareWindow(_) => {}
            Action::Browse(id, event) if id == w.id => match event {
                BrowseEvent::Logs(logs) => w.found = logs,
                BrowseEvent::Failed(e) => {
                    log(Level::Warn, format_args!("discovery unavailable: {e}"));
                    w.discovery_error = Some(e);
                }
            },
            Action::Browse(..) => {}
            Action::Address(text) => {
                w.address = text;
                w.address_error = None;
            }
            Action::Select(address) => w.selected = Some(address),
            Action::Connect if matches!(w.stage, Stage::List) => {
                let Some(address) = client::parse_address(&w.address) else {
                    w.address_error = Some(tr!("sync-address-invalid"));
                    return Task::none();
                };
                w.address_error = None;
                return w.start(next, Busy::Connecting, address.clone(), client::info(address), Action::Connected);
            }
            Action::Connected(job, result) if job == w.job && matches!(w.stage, Stage::Busy(Busy::Connecting)) => {
                w.show(Stage::List);
                let address = w.peer.clone();
                match result {
                    // Własny log rozpoznany po identyfikatorze kopii (D2).
                    Ok(info) if info.copy.ends_with(&format!("-{}", self.sync.copy)) => w.address_error = Some(tr!("sync-own-log")),
                    Ok(info) => {
                        w.manual = Some(FoundLog::new(address.clone(), info));
                        w.selected = Some(address.clone());
                        self.settings.sync_address = address;
                    }
                    Err(e) => {
                        log(Level::Error, format_args!("connecting to {address} failed: {e}"));
                        w.address_error = Some(e.message());
                    }
                }
            }
            Action::Connected(..) => {}
            Action::Download if matches!(w.stage, Stage::List) => {
                let (Some(address), Some(open)) = (w.selected().map(|l| l.address.clone()), &self.core.log) else { return Task::none() };
                // Dane trafią tylko do logu otwartego w tej chwili (D7).
                w.pending = Some(Pending::Import { log_id: open.info.log_id, slave: Arc::default() });
                let download = client::snapshot(address.clone());
                return w.start(next, Busy::Downloading, address, async { download.await.map(Arc::new) }, Action::Downloaded);
            }
            Action::Downloaded(job, result) if job == w.job && matches!(w.stage, Stage::Busy(Busy::Downloading)) => match result {
                Ok(data) => {
                    self.settings.sync_address = w.peer.clone();
                    if let Some(Pending::Import { slave, .. }) = &mut w.pending {
                        *slave = data;
                    }
                    self.sync_import(Vec::new());
                }
                Err(e) => {
                    log(Level::Error, format_args!("downloading the log from {} failed: {e}", w.peer));
                    w.failed(&e);
                }
            },
            Action::Downloaded(..) => {}
            Action::ChooseProfiles if matches!(w.stage, Stage::List) => {
                if let Some(address) = w.selected().map(|l| l.address.clone()) {
                    w.peer = address;
                    w.show(Stage::Profiles(BTreeSet::new()));
                }
            }
            Action::PickProfile(id, on) => {
                if let Stage::Profiles(picked) = &mut w.stage {
                    if on { picked.insert(id) } else { picked.remove(&id) };
                }
            }
            Action::SendProfiles => {
                let (Stage::Profiles(picked), Some(open)) = (&w.stage, &self.core.log) else { return Task::none() };
                let profiles: Vec<QsoProfile> = open.profiles.iter().filter(|p| picked.contains(&p.id)).cloned().collect();
                if profiles.is_empty() {
                    return Task::none();
                }
                return w.send(next, profiles, Vec::new());
            }
            Action::Sent(job, result) if job == w.job && matches!(w.stage, Stage::Busy(Busy::Sending)) => self.profiles_sent(result),
            Action::Sent(..) => {}
            Action::Approve => {
                let Stage::Approval(questions) = &w.stage else { return Task::none() };
                let approved = questions.clone();
                match w.pending.clone() {
                    Some(Pending::Import { .. }) => self.sync_import(approved),
                    Some(Pending::Send { profiles }) => return w.send(next, profiles, approved),
                    None => {}
                }
            }
            Action::Back => {
                if w.locked() {
                    return Task::none();
                }
                if matches!(w.stage, Stage::List) {
                    self.sync.logs = None;
                } else {
                    // Zamknięte okno zgody oznacza anulowanie, a przerwane działanie nie ma wyniku.
                    w.job = 0;
                    w.pending = None;
                    w.show(Stage::List);
                }
            }
            Action::Connect | Action::Download | Action::ChooseProfiles => {}
        }
        Task::none()
    }

    fn sync_import(&mut self, approved: Vec<ProfileQuestion>) {
        let job = self.sync.next();
        let Some(w) = &mut self.sync.logs else { return };
        let Some(Pending::Import { log_id, slave }) = &w.pending else { return };
        let request = Request::SyncImport { log_id: *log_id, slave: slave.clone(), approved };
        w.job = job;
        w.show(Stage::Busy(Busy::Importing));
        self.core.send(request, Kind::Sync(Job::Import(job)));
    }

    fn profiles_sent(&mut self, result: Result<Sent, SyncError>) {
        let Some(w) = &mut self.sync.logs else { return };
        if result.is_ok() {
            self.settings.sync_address = w.peer.clone();
        }
        match result {
            Ok(Sent::Done { created, already_present }) => {
                log(Level::Info, format_args!("profiles sent to {}: created={created}, already_present={already_present}", w.peer));
                w.pending = None;
                w.show(Stage::Result(vec![tr!("sync-sent-created", count = created), tr!("sync-sent-present", count = already_present)], false));
            }
            Ok(Sent::NeedsApproval(questions)) => w.show(Stage::Approval(questions)),
            Ok(Sent::Differ(profiles)) => {
                let lines = different_profiles(&profiles);
                journal(vec![sync::profiles_failed(&Error::SyncProfilesDiffer(profiles))]);
                w.show(Stage::Result(lines, true));
            }
            Err(e) => {
                log(Level::Error, format_args!("sending profiles to {} failed: {e}", w.peer));
                w.failed(&e);
            }
        }
    }

    // ---- Udostępniony log -------------------------------------------------

    fn share_event(&mut self, id: u64, event: ShareEvent) {
        let Some(share) = self.sync.share.as_mut().filter(|s| s.id == id) else {
            // Zdarzenie zakończonego już udostępniania; porzucony kanał odpowiada „log zamknięty”.
            return;
        };
        match event {
            ShareEvent::Started { port, addrs } => {
                log(Level::Info, format_args!("sharing started: port={port}"));
                share.running = Some((port, addrs));
            }
            ShareEvent::Failed(e) => {
                self.stop_sharing();
                self.core.error(tr!("sync-share-failed", error = e));
            }
            ShareEvent::DiscoveryFailed(e) => {
                log(Level::Warn, format_args!("discovery unavailable: {e}"));
                share.discovery_error = Some(e);
            }
            ShareEvent::Request { from, request, reply } => match request {
                ShareRequest::Info => {
                    let Target { log_id, instance, station, log } = share.target.clone();
                    let qsos = self.core.log.as_ref().map_or(0, |l| l.rows.len()) as u64;
                    reply.send(Answer::Info(Info { copy: instance, station, log, log_id, version: api::VERSION.into(), qsos }));
                }
                ShareRequest::Snapshot => self.core.send(Request::SyncSnapshot, Kind::Sync(Job::Snapshot { from, reply })),
                ShareRequest::Profiles { profiles, approved } => {
                    let request = Request::ReceiveProfiles { log_id: share.target.log_id, profiles, approved };
                    self.core.send(request, Kind::Sync(Job::Receive { from, reply }));
                }
            },
        }
    }

    /// Wynik polecenia rdzenia wysłanego przez synchronizację.
    pub(super) fn sync_reply(&mut self, job: Job, result: Result<oxilog_core::Reply, Error>) {
        match (job, result) {
            (Job::Snapshot { from, reply }, Ok(oxilog_core::Reply::SyncSnapshot { log_id, snapshot })) => {
                // Log mógł się zmienić, zanim rdzeń wykonał odczyt.
                if self.sync.share.as_ref().is_none_or(|s| s.target.log_id != log_id) {
                    reply.send(Answer::LogClosed);
                    return;
                }
                let (qsos, profiles) = (snapshot.qsos.len(), snapshot.profiles.len());
                if reply.send(Answer::Snapshot(snapshot)) {
                    log(Level::Info, format_args!("log sent to {from}: qsos={qsos}, profiles={profiles}"));
                }
            }
            (Job::Snapshot { from, reply }, Err(e)) => {
                log(Level::Error, format_args!("sending the log to {from} failed: {e}"));
                reply.send(refusal(e));
            }
            (Job::Receive { from, reply }, Ok(oxilog_core::Reply::ProfilesReceived(outcome))) => {
                let entries = outcome.journal();
                match outcome {
                    ProfilesOutcome::Done { created, already_present } => {
                        log(Level::Info, format_args!("accepted profiles from {from}"));
                        if created > 0 {
                            self.core.sync_changed(false, true);
                        }
                        reply.send(Answer::Profiles { created, already_present });
                    }
                    ProfilesOutcome::NeedsApproval(questions) => _ = reply.send(Answer::NeedsApproval(questions)),
                }
                journal(entries);
            }
            (Job::Receive { from, reply }, Err(e)) => {
                log(Level::Info, format_args!("refused profiles from {from}"));
                journal(vec![sync::profiles_failed(&e)]);
                reply.send(refusal(e));
            }
            (Job::Import(job), Ok(oxilog_core::Reply::SyncImported(outcome))) => {
                journal(outcome.journal());
                if let SyncOutcome::Done(r) = &outcome {
                    self.core.sync_changed(r.new > 0, r.profiles_created > 0);
                }
                let Some(w) = self.sync.logs.as_mut().filter(|w| w.job == job) else { return };
                match outcome {
                    SyncOutcome::NeedsApproval(questions) => w.show(Stage::Approval(questions)),
                    SyncOutcome::Done(r) => {
                        self.sync.logs = None;
                        if let Some(log) = &mut self.core.log {
                            log.show_report(tr!("sync-report-title"), report_lines(&r), problems(&r));
                        }
                    }
                }
            }
            (Job::Import(job), Err(e)) => {
                journal(vec![sync::import_failed(&e)]);
                if let Some(w) = self.sync.logs.as_mut().filter(|w| w.job == job) {
                    w.show(Stage::Result(vec![crate::i18n::core_error(&e)], true));
                }
            }
            (job, Ok(_)) => log(Level::Error, format_args!("unexpected reply for {job:?}")),
        }
    }
}

impl LogsWindow {
    /// Rozpoczyna działanie w sieci; wynik wraca z numerem `job`.
    fn start<T: Send + 'static>(
        &mut self,
        job: u64,
        busy: Busy,
        peer: String,
        work: impl Future<Output = Result<T, SyncError>> + Send + 'static,
        done: fn(u64, Result<T, SyncError>) -> Action,
    ) -> Task<Message> {
        let (task, handle) = Task::perform(work, move |r| Message::Sync(done(job, r))).abortable();
        self.job = job;
        self.peer = peer;
        self.show(Stage::Busy(busy));
        self.transfer = Some(handle.abort_on_drop());
        task
    }

    fn send(&mut self, job: u64, profiles: Vec<QsoProfile>, approved: Vec<ProfileQuestion>) -> Task<Message> {
        let address = self.peer.clone();
        self.pending = Some(Pending::Send { profiles: profiles.clone() });
        self.start(job, Busy::Sending, address.clone(), client::send_profiles(address, profiles, approved), Action::Sent)
    }

    fn failed(&mut self, e: &SyncError) {
        // Log z wpisanego adresu, z którym nie ma połączenia, znika z listy.
        if matches!(e, SyncError::Connection(_) | SyncError::LogClosed) && self.manual.as_ref().is_some_and(|m| m.address == self.peer) {
            self.manual = None;
        }
        self.show(Stage::Result(vec![e.message()], true));
    }
}

/// Odpowiedź na żądanie, którego rdzeń nie wykonał.
fn refusal(e: Error) -> Answer {
    match e {
        Error::LogChanged | Error::NoLogOpen => Answer::LogClosed,
        Error::SyncProfilesDiffer(p) => Answer::Differ(p),
        Error::SyncInvalidData(e) => Answer::Invalid(e),
        e => Answer::Failed(e.to_string()),
    }
}

fn share_events((id, target): &(u64, Target)) -> impl iced::futures::Stream<Item = (u64, ShareEvent)> + use<> {
    use iced::futures::StreamExt;
    let id = *id;
    server::events(target).map(move |e| (id, e))
}

fn browse_events((id, copy): &(u64, String)) -> impl iced::futures::Stream<Item = (u64, BrowseEvent)> + use<> {
    use iced::futures::StreamExt;
    let id = *id;
    client::browse(copy).map(move |e| (id, e))
}

#[cfg(test)]
#[path = "sync_app_tests.rs"]
mod tests;
