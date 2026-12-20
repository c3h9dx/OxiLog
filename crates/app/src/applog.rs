//! Dziennik programu (zmiana `add-app-log`, design.md D1–D3, D5): wpisy bieżącej sesji
//! w pamięci, każdy wypisany też na standardowe wyjście błędów. Dziennik nie jest
//! zapisywany w żadnym pliku. Wpisy DEBUG powstają tylko po włączeniu argumentem `--debug`.
//!
//! Dziennik jest globalny, bo wpisy powstają także w zadaniach tokio (radio, WSJT-X).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

impl Level {
    pub const ALL: [Level; 4] = [Level::Debug, Level::Info, Level::Warn, Level::Error];

    /// Progi filtra okna Dziennik: DEBUG tylko po `--debug`, bo bez niego takie wpisy
    /// nie powstają (hide-debug-level-without-debug).
    pub fn thresholds(debug: bool) -> &'static [Level] {
        if debug { &Level::ALL } else { &Level::ALL[1..] }
    }

    /// Domyślny próg okna Dziennik: najniższy dostępny.
    pub fn default_threshold(debug: bool) -> Level {
        Level::thresholds(debug)[0]
    }

    pub fn name(self) -> &'static str {
        match self {
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        }
    }
}

impl std::fmt::Display for Level {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Czas UTC w sekundach od 1970-01-01.
    pub time: i64,
    pub level: Level,
    /// Źródło wpisu, np. `app`, `rig`, `wsjtx`.
    pub source: &'static str,
    pub text: String,
}

impl Entry {
    /// Linia na konsolę: `2026-12-19T12:34:56Z WARN  wsjtx: treść`.
    pub fn line(&self) -> String {
        format!("{} {:<5} {}: {}", oxilog_core::time::format_utc(self.time), self.level.name(), self.source, self.text)
    }
}

/// Wpisy sesji z limitem; najstarsze wypadają (D2).
#[derive(Debug, Default)]
pub struct AppLog {
    entries: VecDeque<Entry>,
    debug: bool,
}

impl AppLog {
    pub const MAX: usize = 5000;

    /// Dodaje wpis; `false`, gdy to DEBUG przy wyłączonym DEBUG (wpis nie powstaje).
    pub fn push(&mut self, entry: Entry) -> bool {
        if entry.level == Level::Debug && !self.debug {
            return false;
        }
        if self.entries.len() == Self::MAX {
            self.entries.pop_front();
        }
        self.entries.push_back(entry);
        true
    }

    /// Wpisy na poziomie `min` i wyższych, od najstarszego.
    pub fn shown(&self, min: Level) -> impl DoubleEndedIterator<Item = &Entry> + '_ {
        self.entries.iter().filter(move |e| e.level >= min)
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn debug(&self) -> bool {
        self.debug
    }

    pub fn set_debug(&mut self, on: bool) {
        self.debug = on;
    }
}

fn global() -> MutexGuard<'static, AppLog> {
    static LOG: OnceLock<Mutex<AppLog>> = OnceLock::new();
    LOG.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

static WAKE_SET: AtomicBool = AtomicBool::new(false);
static WAKE: OnceLock<fn()> = OnceLock::new();

/// Funkcja wybudzająca pętlę interfejsu po wpisie z innego wątku (okno Dziennik się odświeża).
pub fn set_waker(wake: fn()) {
    if WAKE.set(wake).is_ok() {
        WAKE_SET.store(true, Ordering::Release);
    }
}

/// Włącza wpisy DEBUG (argument `--debug`).
pub fn set_debug(on: bool) {
    global().set_debug(on);
}

pub fn debug_enabled() -> bool {
    global().debug()
}

/// Dodaje wpis do dziennika i wypisuje go na stderr.
pub fn add(level: Level, source: &'static str, text: impl Into<String>) {
    let entry = Entry { time: crate::app::unix_now(), level, source, text: text.into() };
    let line = entry.line();
    if !global().push(entry) {
        return;
    }
    eprintln!("{line}");
    if WAKE_SET.load(Ordering::Acquire)
        && let Some(wake) = WAKE.get()
    {
        wake();
    }
}

pub fn debug(source: &'static str, text: impl Into<String>) {
    // Bez `--debug` tekst nie jest nawet składany przez wywołującego, jeśli sprawdzi `debug_enabled`.
    add(Level::Debug, source, text);
}

pub fn info(source: &'static str, text: impl Into<String>) {
    add(Level::Info, source, text);
}

pub fn warn(source: &'static str, text: impl Into<String>) {
    add(Level::Warn, source, text);
}

pub fn error(source: &'static str, text: impl Into<String>) {
    add(Level::Error, source, text);
}

/// Dostęp do wpisów (widok okna, testy).
pub fn with<R>(f: impl FnOnce(&AppLog) -> R) -> R {
    f(&global())
}

/// Nieoczekiwany błąd (panika wątku) jako wpis ERROR w Dzienniku, potem domyślna obsługa
/// (ślad stosu na stderr). Tekst stały, bez tłumaczeń: hak działa w dowolnym wątku.
pub fn install_panic_hook() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        error("panic", panic_text(info));
        default(info);
    }));
}

fn panic_text(info: &std::panic::PanicHookInfo<'_>) -> String {
    let payload = info.payload();
    let msg = payload.downcast_ref::<&str>().copied().or_else(|| payload.downcast_ref::<String>().map(String::as_str)).unwrap_or("(no message)");
    let place = info.location().map_or_else(|| "unknown location".to_owned(), |l| format!("{}:{}", l.file(), l.line()));
    format!("Unexpected error in thread {}: {msg} at {place}", std::thread::current().name().unwrap_or("?"))
}

/// Argumenty wywołania programu (D5).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Args {
    /// Pierwszy argument bez `--`: log do otwarcia.
    pub path: Option<std::path::PathBuf>,
    pub debug: bool,
    /// Nieznane argumenty z `--` (pomijane, z wpisem WARN).
    pub unknown: Vec<String>,
}

/// `--debug` w dowolnym miejscu, pierwszy argument bez `--` to ścieżka logu.
pub fn parse_args(args: impl IntoIterator<Item = std::ffi::OsString>) -> Args {
    let mut out = Args::default();
    for a in args {
        match a.to_str() {
            Some("--debug") => out.debug = true,
            Some(s) if s.starts_with("--") => out.unknown.push(s.to_owned()),
            _ if out.path.is_none() => out.path = Some(a.into()),
            // Kolejne ścieżki (np. kilka plików z Findera) są pomijane jak dotąd.
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(level: Level, text: &str) -> Entry {
        Entry { time: 1_766_147_696, level, source: "test", text: text.into() }
    }

    /// Ostatni argument wywołania zaczynającego się w `src` (tuż za `(`), bez nawiasów i
    /// przecinków wewnątrz zagnieżdżeń i napisów.
    fn last_argument(src: &str) -> &str {
        let (mut depth, mut start, mut prev, mut in_str, mut escaped) = (0usize, 0usize, 0usize, false, false);
        for (i, c) in src.char_indices() {
            if in_str {
                match c {
                    _ if escaped => escaped = false,
                    '\\' => escaped = true,
                    '"' => in_str = false,
                    _ => {}
                }
                continue;
            }
            match c {
                '"' => in_str = true,
                '(' | '[' | '{' => depth += 1,
                // Przecinek na końcu listy: ostatni jest argument przed nim.
                ')' | ']' | '}' if depth == 0 => {
                    let last = src[start..i].trim();
                    return if last.is_empty() { src[prev..start - 1].trim() } else { last };
                }
                ')' | ']' | '}' => depth -= 1,
                ',' if depth == 0 => (prev, start) = (start, i + 1),
                _ => {}
            }
        }
        src[start..].trim()
    }

    /// english-app-log 1.2 (design D4): wpis Dziennika nie bierze tekstu prosto z tłumaczeń.
    /// Wspólny komunikat z paskiem stanu przechodzi przez zmienną, więc nie jest zgłaszany.
    #[test]
    fn wpisy_bez_tlumaczen() {
        const CALLS: [&str; 6] = ["applog::debug(", "applog::info(", "applog::warn(", "applog::error(", "applog::add(", "LogEntry::new("];
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = Vec::new();
        for entry in std::fs::read_dir(dir).expect("katalog src") {
            let path = entry.expect("plik").path();
            let src = std::fs::read_to_string(&path).expect("plik źródłowy");
            let code = src.split("#[cfg(test)]").next().unwrap_or_default();
            for call in CALLS {
                for (at, _) in code.match_indices(call) {
                    let arg = last_argument(&code[at + call.len()..]);
                    if arg.starts_with("tr!(") || arg.starts_with("crate::tr!(") {
                        let line = code[..at].lines().count();
                        found.push(format!("{}:{line}", path.file_name().unwrap().to_string_lossy()));
                    }
                }
            }
        }
        found.sort();
        assert_eq!(found, Vec::<String>::new(), "wpisy z tekstem z tłumaczeń");
    }

    #[test]
    fn ostatni_argument_wywolania() {
        assert_eq!(last_argument(r#""app", tr!("a", x = f(1, 2)));"#), r#"tr!("a", x = f(1, 2))"#);
        assert_eq!(last_argument(r#"Level::Info, format!("a, (b"));"#), r#"format!("a, (b")"#);
        assert_eq!(last_argument("\n  Level::Warn,\n  tr!(\"k\"),\n)"), r#"tr!("k")"#);
    }

    #[test]
    fn progi_filtra_zalezne_od_debug() {
        assert_eq!(Level::thresholds(false), &[Level::Info, Level::Warn, Level::Error], "bez --debug bez DEBUG");
        assert_eq!(Level::thresholds(true), &Level::ALL);
        for debug in [false, true] {
            assert!(Level::thresholds(debug).contains(&Level::default_threshold(debug)), "domyślny próg na liście");
        }
        assert_eq!(Level::default_threshold(false), Level::Info);
        assert_eq!(Level::default_threshold(true), Level::Debug);
    }

    #[test]
    fn panika_watku_w_dzienniku() {
        install_panic_hook();
        let msg = format!("test paniki {}", std::process::id());
        let m = msg.clone();
        let r = std::thread::Builder::new().name("tlo-testowe".into()).spawn(move || panic!("{m}")).unwrap().join();
        assert!(r.is_err());
        let found = with(|l| {
            l.shown(Level::Error)
                .any(|e| e.source == "panic" && e.text.contains(&msg) && e.text.contains("tlo-testowe") && e.text.contains("applog.rs:"))
        });
        assert!(found, "wpis ERROR z opisem, wątkiem i miejscem błędu");
    }

    #[test]
    fn kolejnosc_limit_i_prog() {
        let mut log = AppLog::default();
        for i in 0..AppLog::MAX + 10 {
            let level = [Level::Info, Level::Warn, Level::Error][i % 3];
            assert!(log.push(entry(level, &format!("wpis {i}"))));
        }
        assert_eq!(log.len(), AppLog::MAX);
        assert_eq!(log.shown(Level::Debug).next().unwrap().text, "wpis 10", "najstarsze wypadły");
        assert_eq!(log.shown(Level::Debug).last().unwrap().text, format!("wpis {}", AppLog::MAX + 9));
        assert!(log.shown(Level::Warn).all(|e| e.level >= Level::Warn));
        assert_eq!(log.shown(Level::Error).count(), log.shown(Level::Debug).filter(|e| e.level == Level::Error).count());
    }

    #[test]
    fn debug_tylko_po_wlaczeniu() {
        let mut log = AppLog::default();
        assert!(!log.push(entry(Level::Debug, "odczyt radia")));
        assert_eq!(log.len(), 0);
        log.set_debug(true);
        assert!(log.push(entry(Level::Debug, "odczyt radia")));
        assert_eq!(log.shown(Level::Debug).count(), 1);
        assert_eq!(log.shown(Level::Info).count(), 0, "próg INFO ukrywa DEBUG");
    }

    #[test]
    fn linia_konsoli() {
        let e = Entry { time: 1_766_147_696, level: Level::Warn, source: "wsjtx", text: "QSO z JA1ABC".into() };
        assert_eq!(e.line(), "2025-12-19T12:34:56Z WARN  wsjtx: QSO z JA1ABC");
        assert!(Entry { level: Level::Error, ..e }.line().contains(" ERROR wsjtx: "));
    }

    #[test]
    fn argumenty() {
        let args = |v: &[&str]| parse_args(v.iter().map(std::ffi::OsString::from));
        assert_eq!(args(&[]), Args::default());
        assert_eq!(args(&["--debug"]), Args { debug: true, ..Default::default() }, "--debug bez ścieżki nie jest plikiem");
        let a = args(&["log.oxilog", "--debug"]);
        assert_eq!((a.path.as_deref(), a.debug), (Some(std::path::Path::new("log.oxilog")), true));
        let a = args(&["--debug", "log.oxilog", "inny.oxilog"]);
        assert_eq!(a.path.as_deref(), Some(std::path::Path::new("log.oxilog")));
        let a = args(&["--verbose", "log.oxilog"]);
        assert_eq!((a.unknown, a.debug, a.path.is_some()), (vec!["--verbose".to_owned()], false, true));
    }
}
