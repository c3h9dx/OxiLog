//! Podpis QSO dla LoTW przez zainstalowany TQSL (add-lotw-sync, design D1–D3, D6, D7).
//!
//! OxiLog nie zawiera własnej kopii tqsllib. [`Tqsl::open`] szuka zainstalowanego TQSL:
//! - na macOS i Linuksie ładuje jego bibliotekę tqsllib i podpisuje w osobnym wątku roboczym
//!   ([`Tqsl::sign`], potem [`Tqsl::commit`] albo [`Tqsl::rollback`]);
//! - na Windows (tqsllib2.dll jest 32-bitowa) uruchamia program `tqsl.exe` ([`cli`]).
//!
//! Lokalizacje stacji i certyfikaty pochodzą z plików TQSL ([`data`]) na każdym systemie.
//! Cały `unsafe` jest w module `ffi`.

pub mod cli;
pub mod data;
mod date;
mod engine;
pub mod fake;
mod ffi;
mod find;
mod sign;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use std::thread;

pub use data::{Certificate, DataError, Location};
pub use date::Date;
pub use engine::{Engine, LibError, Step};
pub use ffi::code;
pub use find::Method;
pub use sign::{QsoResult, SignError, Signed, adif_file};

/// Nie znaleziono TQSL albo nie da się go użyć.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum OpenError {
    #[error("TQSL not found (searched: {})", .searched.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", "))]
    NotFound { searched: Vec<PathBuf> },
    #[error("cannot use TQSL {path}: {message}")]
    Unusable { path: PathBuf, message: String },
}

/// Zainstalowany TQSL gotowy do użycia. Klonowanie daje uchwyt do tego samego wątku roboczego.
#[derive(Clone)]
pub struct Tqsl {
    method: Method,
    path: PathBuf,
    version: String,
    worker: Option<Arc<Worker>>,
}

/// Biblioteki załadowane w tym procesie. tqsllib ładujemy raz i nigdy nie zwalniamy: jej
/// `tqsl_init` rejestruje własne OID w OpenSSL, a na Linuksie (systemowy OpenSSL) ponowne
/// załadowanie kończy się błędem „oid exists” (sprawdzone na Ubuntu 22.04).
fn loaded() -> &'static Mutex<HashMap<PathBuf, Tqsl>> {
    static LOADED: OnceLock<Mutex<HashMap<PathBuf, Tqsl>>> = OnceLock::new();
    LOADED.get_or_init(Default::default)
}

impl std::fmt::Debug for Tqsl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tqsl").field("method", &self.method).field("path", &self.path).field("version", &self.version).finish()
    }
}

impl Tqsl {
    /// Szuka TQSL we wskazanym katalogu (`dir`, z ustawień LoTW) albo w typowych miejscach.
    pub fn open(dir: Option<&Path>) -> Result<Tqsl, OpenError> {
        let candidates = find::candidates(find::Os::current(), dir, &find::Env::current());
        let mut searched = Vec::new();
        for (method, path) in candidates {
            let bare = path.parent().is_none_or(|p| p.as_os_str().is_empty());
            if !bare && !path.is_file() {
                searched.push(path);
                continue;
            }
            let result = match method {
                Method::Cli => cli::version(&path).map(|version| Tqsl { method, path: path.clone(), version, worker: None }),
                Method::Library => {
                    let mut loaded = loaded().lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(t) = loaded.get(&path) {
                        return Ok(t.clone());
                    }
                    let lib_path = path.clone();
                    let opened = Tqsl::spawn(path.clone(), move || ffi::TqslLib::open(&lib_path).map(|l| Box::new(l) as Box<dyn Engine>));
                    if let Ok(t) = &opened {
                        loaded.insert(path.clone(), t.clone());
                    }
                    opened
                }
            };
            match result {
                Ok(t) => return Ok(t),
                // Sama nazwa biblioteki, której ld.so nie znalazł: dalej „nie znaleziono”.
                Err(_) if bare => searched.push(path),
                Err(message) => return Err(OpenError::Unusable { path, message }),
            }
        }
        Err(OpenError::NotFound { searched })
    }

    /// TQSL jako program `tqsl` pod podaną ścieżką, bez sprawdzania wersji (testy z atrapą
    /// programu).
    pub fn with_cli(path: impl Into<PathBuf>, version: &str) -> Tqsl {
        Tqsl { method: Method::Cli, path: path.into(), version: version.to_owned(), worker: None }
    }

    /// TQSL z podanym silnikiem podpisu (atrapa w testach).
    pub fn with_engine(path: impl Into<PathBuf>, engine: Box<dyn Engine>) -> Tqsl {
        Tqsl::spawn(path.into(), move || Ok(engine)).expect("atrapa się otwiera")
    }

    fn spawn(path: PathBuf, open: impl FnOnce() -> Result<Box<dyn Engine>, String> + Send + 'static) -> Result<Tqsl, String> {
        let (tx, rx) = mpsc::channel::<Request>();
        let (ready_tx, ready_rx) = mpsc::channel();
        let handle = thread::Builder::new()
            .name("tqsllib".into())
            .spawn(move || {
                let mut engine = match open() {
                    Ok(e) => {
                        let _ = ready_tx.send(Ok(e.version()));
                        e
                    }
                    Err(message) => {
                        let _ = ready_tx.send(Err(message));
                        return;
                    }
                };
                worker_loop(engine.as_mut(), rx);
            })
            .map_err(|e| e.to_string())?;
        let version = ready_rx.recv().map_err(|_| "TQSL worker thread stopped".to_string())?;
        match version {
            Ok(version) => Ok(Tqsl { method: Method::Library, path, version, worker: Some(Arc::new(Worker { tx: Some(tx), handle: Some(handle) })) }),
            Err(message) => {
                let _ = handle.join();
                Err(message)
            }
        }
    }

    pub fn method(&self) -> Method {
        self.method
    }

    /// Ścieżka biblioteki albo programu `tqsl`.
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    /// Podpisuje rekordy ADIF (bez `<EOR>`) certyfikatem lokalizacji `location`. Po sukcesie
    /// QSO czekają w bazie duplikatów na [`Tqsl::commit`] albo [`Tqsl::rollback`]; kolejny
    /// podpis bez nich najpierw wycofuje poprzedni. Tylko przy [`Method::Library`].
    pub fn sign(&self, location: &str, key_password: Option<&str>, records: Vec<String>) -> Result<Signed, SignError> {
        let worker = self.worker.as_ref().ok_or(SignError::NotSupported)?;
        let (reply, rx) = mpsc::channel();
        worker.send(Request::Sign { location: location.to_string(), password: key_password.map(str::to_string), records, reply })?;
        rx.recv().map_err(|_| SignError::Worker)?
    }

    /// LoTW przyjął plik: zapisuje podpisane QSO w bazie duplikatów TQSL.
    pub fn commit(&self) -> Result<(), SignError> {
        self.finish(true)
    }

    /// LoTW odrzucił plik albo wysyłka się nie udała: wycofuje QSO z bazy duplikatów.
    pub fn rollback(&self) -> Result<(), SignError> {
        self.finish(false)
    }

    /// Podpis i wysyłka programem `tqsl` (Windows). Tylko przy [`Method::Cli`].
    pub fn upload_cli(&self, location: &str, key_password: Option<&str>, records: &[String]) -> Result<cli::CliRun, SignError> {
        if self.method != Method::Cli {
            return Err(SignError::NotSupported);
        }
        cli::upload(&self.path, location, key_password, records).map_err(SignError::File)
    }

    fn finish(&self, commit: bool) -> Result<(), SignError> {
        let worker = self.worker.as_ref().ok_or(SignError::NotSupported)?;
        let (reply, rx) = mpsc::channel();
        worker.send(Request::Finish { commit, reply })?;
        rx.recv().map_err(|_| SignError::Worker)?
    }
}

enum Request {
    Sign { location: String, password: Option<String>, records: Vec<String>, reply: mpsc::Sender<Result<Signed, SignError>> },
    Finish { commit: bool, reply: mpsc::Sender<Result<(), SignError>> },
}

struct Worker {
    tx: Option<mpsc::Sender<Request>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn send(&self, request: Request) -> Result<(), SignError> {
        self.tx.as_ref().ok_or(SignError::Worker)?.send(request).map_err(|_| SignError::Worker)
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        // Ostatni uchwyt (tylko atrapy; prawdziwa biblioteka zostaje w `loaded`). Zamknięcie
        // kanału kończy pętlę wątku, która wycofuje niezatwierdzony podpis.
        self.tx = None;
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn worker_loop(engine: &mut dyn Engine, rx: mpsc::Receiver<Request>) {
    let mut pending = false;
    for request in rx {
        match request {
            Request::Sign { location, password, records, reply } => {
                if pending {
                    let _ = engine.rollback();
                    engine.end();
                }
                let result = sign::sign(engine, &location, password.as_deref(), &records);
                pending = result.is_ok();
                let _ = reply.send(result);
            }
            Request::Finish { commit, reply } => {
                let result = if !pending {
                    Ok(())
                } else if commit {
                    engine.commit()
                } else {
                    engine.rollback()
                };
                engine.end();
                pending = false;
                let _ = reply.send(result.map_err(|e| SignError::Tqsl { code: e.code, message: e.message, qso: None }));
            }
        }
    }
    if pending {
        let _ = engine.rollback();
    }
    engine.end();
}

#[cfg(test)]
mod tests {
    use super::*;
    use fake::{FakeEngine, FakeEvent};

    fn rec(call: &str) -> String {
        format!("<CALL:{}>{call}<QSO_DATE:8>20240115<TIME_ON:4>1200<BAND:3>20M<MODE:2>CW", call.len())
    }

    #[test]
    fn watek_roboczy_podpis_i_commit() {
        let fake = FakeEngine::new([FakeEvent::Signed, FakeEvent::Duplicate]);
        let log = fake.log_handle();
        let tqsl = Tqsl::with_engine("/fake/libtqsllib", Box::new(fake));
        assert_eq!((tqsl.method(), tqsl.version()), (Method::Library, "2.8.8"));
        let signed = tqsl.sign("Dom", None, vec![rec("SP9A"), rec("SP9B")]).unwrap();
        assert_eq!(signed.results, [QsoResult::Signed, QsoResult::Duplicate]);
        tqsl.commit().unwrap();
        let entries = log.lock().unwrap().clone();
        assert_eq!(&entries[entries.len() - 2..], ["commit".to_string(), "end".to_string()]);
    }

    #[test]
    fn kolejny_podpis_bez_zatwierdzenia_wycofuje() {
        let fake = FakeEngine::new([FakeEvent::Signed]);
        let log = fake.log_handle();
        let tqsl = Tqsl::with_engine("/fake", Box::new(fake));
        tqsl.sign("Dom", None, vec![rec("SP9A")]).unwrap();
        tqsl.sign("Dom", None, vec![rec("SP9A")]).unwrap();
        tqsl.rollback().unwrap();
        let entries = log.lock().unwrap().clone();
        assert_eq!(entries.iter().filter(|e| *e == "rollback").count(), 2);
        assert!(!entries.contains(&"commit".to_string()));
    }

    #[test]
    fn zamkniecie_wycofuje_niezatwierdzony_podpis() {
        let fake = FakeEngine::new([FakeEvent::Signed]);
        let log = fake.log_handle();
        let tqsl = Tqsl::with_engine("/fake", Box::new(fake));
        tqsl.sign("Dom", None, vec![rec("SP9A")]).unwrap();
        drop(tqsl);
        let entries = log.lock().unwrap().clone();
        assert_eq!(&entries[entries.len() - 2..], ["rollback".to_string(), "end".to_string()]);
    }

    #[test]
    fn brak_tqsl_we_wskazanym_katalogu() {
        let dir = tempfile::tempdir().unwrap();
        // Zmienne OXILOG_TQSL* w środowisku testów zmieniłyby wynik.
        if std::env::var_os("OXILOG_TQSLLIB").is_some() || std::env::var_os("OXILOG_TQSL").is_some() {
            return;
        }
        match Tqsl::open(Some(dir.path())) {
            Err(OpenError::NotFound { searched }) => assert!(searched.iter().all(|p| p.starts_with(dir.path()))),
            other => panic!("oczekiwano NotFound, jest {other:?}"),
        }
    }

    #[test]
    fn plik_ktory_nie_jest_biblioteka() {
        if std::env::var_os("OXILOG_TQSLLIB").is_some() || std::env::var_os("OXILOG_TQSL").is_some() || cfg!(windows) {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let name = if cfg!(target_os = "macos") { "libtqsllib.dylib" } else { "libtqsllib.so" };
        std::fs::write(dir.path().join(name), "to nie jest biblioteka").unwrap();
        assert!(matches!(Tqsl::open(Some(dir.path())), Err(OpenError::Unusable { .. })));
    }

    #[test]
    fn cli_nie_podpisuje_przez_biblioteke() {
        let tqsl = Tqsl { method: Method::Cli, path: "tqsl.exe".into(), version: "2.8.8".into(), worker: None };
        assert_eq!(tqsl.sign("Dom", None, vec![]), Err(SignError::NotSupported));
        let lib = Tqsl::with_engine("/fake", Box::new(FakeEngine::new([])));
        assert_eq!(lib.upload_cli("Dom", None, &[]), Err(SignError::NotSupported));
    }
}
