//! Aktualizacja programu na żądanie (add-self-update): opis wydania, kontrola paczki, podmiana
//! i ponowne uruchomienie. Bez interfejsu; stany okna są w `update_app`.
//!
//! Funkcje sieciowe blokują wątek i nigdy nie są wołane same z siebie: sprawdzenie zaczyna
//! wyłącznie polecenie operatora.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::Engine;
use cargo_packager_updater::{Config, Error, Update, UpdaterBuilder};

use crate::hamlib::{OS, Os};

/// Źródło wpisów Dziennika.
pub const SOURCE: &str = "update";
/// Strona najnowszego wydania dla kopii, które nie aktualizują się same (D7).
pub const RELEASE_PAGE: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest");
/// Opis najnowszego opublikowanego wydania (D4); GitHub pomija szkice i wersje testowe.
const MANIFEST: &str = match option_env!("OXILOG_UPDATE_URL") {
    Some(url) => url,
    None => concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest/download/latest.json"),
};
/// Klucz publiczny projektu (D2). Pusty plik: program nie przyjmie żadnej paczki.
const KEY: &str = match option_env!("OXILOG_UPDATE_KEY") {
    Some(key) => key,
    None => include_str!("../update-key.pub"),
};
const CHECK_TIMEOUT: Duration = Duration::from_secs(15);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// Skąd program bierze aktualizacje i jaką wersję ma teraz.
#[derive(Debug, Clone)]
pub struct Source {
    pub manifest: String,
    pub key: String,
    pub version: String,
    /// Plik programu; `None` to działający proces.
    pub exe: Option<PathBuf>,
}

impl Default for Source {
    fn default() -> Self {
        Self { manifest: MANIFEST.into(), key: KEY.trim().into(), version: env!("CARGO_PKG_VERSION").into(), exe: None }
    }
}

/// Przyczyna niepowodzenia. `Display` daje angielski tekst do Dziennika.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UpdateError {
    /// Wyłączone „Łącz się z internetem”.
    #[error("internet connections are disabled")]
    Offline,
    #[error("no published release found")]
    NoRelease,
    #[error("the release has no package for this system")]
    NoPackage,
    #[error("invalid package signature: {0}")]
    Signature(String),
    #[error("the signed package is {}, not {expected}", found.as_deref().unwrap_or("unnamed"))]
    WrongPackage { found: Option<String>, expected: String },
    #[error("{0}")]
    Other(String),
}

impl From<Error> for UpdateError {
    fn from(e: Error) -> Self {
        match e {
            Error::ReleaseNotFound => Self::NoRelease,
            Error::TargetNotFound(_) | Error::UnsupportedArch | Error::UnsupportedOs => Self::NoPackage,
            Error::Minisign(_) | Error::Base64(_) | Error::SignatureUtf8(_) => Self::Signature(e.to_string()),
            _ => Self::Other(with_causes(&e)),
        }
    }
}

/// Błąd razem z przyczynami: sam błąd klienta HTTP nie mówi, dlaczego zapytanie się nie udało.
fn with_causes(e: &dyn std::error::Error) -> String {
    let mut text = e.to_string();
    let mut next = e.source();
    while let Some(cause) = next {
        let cause_text = cause.to_string();
        if !text.contains(&cause_text) {
            text = format!("{text}: {cause_text}");
        }
        next = cause.source();
    }
    text
}

/// Wynik sprawdzenia: opublikowana wersja i aktualizacja, gdy jest nowsza od uruchomionej.
#[derive(Debug, Clone)]
pub struct Checked {
    pub latest: String,
    pub update: Option<Box<Update>>,
}

/// Pyta o najnowsze wydanie. Zapytanie zawiera tylko adres i `OxiLog/<wersja>`.
pub fn check(source: &Source) -> Result<Checked, UpdateError> {
    crate::applog::debug(SOURCE, format!("Update manifest: {}", source.manifest));
    let config = Config {
        endpoints: vec![source.manifest.parse().map_err(|e| UpdateError::Other(format!("{e}")))?],
        pubkey: source.key.clone(),
        ..Default::default()
    };
    let latest = Arc::new(Mutex::new(String::new()));
    let seen = latest.clone();
    let mut builder = UpdaterBuilder::new(source.version.parse().map_err(|e| UpdateError::Other(format!("{e}")))?, config)
        .timeout(CHECK_TIMEOUT)
        // Bez `/NS` instalator NSIS przy każdej aktualizacji tworzy skrót na pulpicie (D8).
        .installer_args(["/NS"])
        .header("User-Agent", format!("OxiLog/{}", source.version))?
        .version_comparator(move |current, release| {
            *seen.lock().unwrap() = release.version.to_string();
            release.version.cmp_precedence(&current).is_gt()
        });
    if let Some(exe) = &source.exe {
        builder = builder.executable_path(exe);
    }
    let update = builder.build()?.check()?;
    let latest = latest.lock().unwrap().clone();
    Ok(Checked { latest, update: update.map(Box::new) })
}

/// Pobiera paczkę i sprawdza podpis, a potem wersję i system z podpisanej nazwy (D3).
/// `progress` dostaje liczbę pobranych bajtów i rozmiar paczki, gdy serwer go podał.
pub fn download(update: &Update, progress: impl Fn(u64, Option<u64>)) -> Result<Vec<u8>, UpdateError> {
    let mut update = update.clone();
    update.timeout = Some(DOWNLOAD_TIMEOUT);
    let done = std::cell::Cell::new(0u64);
    let bytes = update.download_extended(
        |n, total| {
            done.set(done.get() + n as u64);
            progress(done.get(), total);
        },
        || (),
    )?;
    let found = signed_name(&update.signature);
    let expected = package_name(&update.version);
    crate::applog::debug(SOURCE, format!("Downloaded {} bytes, signed name: {}", bytes.len(), found.as_deref().unwrap_or("none")));
    if found.as_ref() != Some(&expected) {
        return Err(UpdateError::WrongPackage { found, expected });
    }
    Ok(bytes)
}

/// Nazwa paczki `version` dla tego systemu, taka jak w wydaniu (D3).
pub(crate) fn package_name(version: &str) -> String {
    let system = match OS {
        Os::Mac => "macos-arm64.app.tar.gz",
        Os::Linux => "linux-x64.AppImage",
        Os::Windows => "windows-x64-setup.exe",
    };
    format!("OxiLog-{version}-{system}")
}

/// Nazwa pliku z zaufanego komentarza podpisu. Komentarz obejmuje podpis, który sprawdziło
/// `Update::download`, więc nie da się go zmienić bez klucza prywatnego.
fn signed_name(signature: &str) -> Option<String> {
    let bytes = base64::engine::general_purpose::STANDARD.decode(signature).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let comment = text.lines().find_map(|l| l.strip_prefix("trusted comment: "))?;
    comment.split('\t').find_map(|field| field.strip_prefix("file:")).map(str::to_owned)
}

/// Czy ta kopia programu może się sama podmienić (D7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Copy {
    Updatable,
    /// macOS uruchomił program z tymczasowego położenia tylko do odczytu.
    Translocated,
    /// `.zip` na Windows albo program z katalogu budowania.
    Unpackaged,
}

impl Copy {
    pub fn current() -> Self {
        let exe = std::env::current_exe().unwrap_or_default();
        Self::detect(OS, &exe, std::env::var_os("APPIMAGE").as_deref(), Path::is_file)
    }

    fn detect(os: Os, exe: &Path, appimage: Option<&OsStr>, is_file: impl Fn(&Path) -> bool) -> Self {
        let packaged = match os {
            Os::Mac if exe.components().any(|c| c.as_os_str() == "AppTranslocation") => return Self::Translocated,
            Os::Mac => {
                let mut dirs = exe.ancestors().skip(1);
                dirs.next().is_some_and(|d| d.ends_with("Contents/MacOS")) && dirs.nth(1).is_some_and(|d| d.extension() == Some(OsStr::new("app")))
            }
            Os::Linux => appimage.is_some_and(|p| is_file(Path::new(p))),
            Os::Windows => exe.parent().is_some_and(|d| is_file(&d.join("uninstall.exe"))),
        };
        if packaged { Self::Updatable } else { Self::Unpackaged }
    }
}

/// Co zostaje do zrobienia po zakończeniu pętli interfejsu (D6).
#[derive(Debug)]
pub enum AfterExit {
    /// macOS i Linux: pliki są już podmienione.
    Restart(PathBuf),
    /// Windows: instalator kończy proces, więc rusza dopiero po zamknięciu logu.
    Install(Box<Update>, Arc<Vec<u8>>),
}

static AFTER_EXIT: Mutex<Option<AfterExit>> = Mutex::new(None);

pub fn after_exit(action: AfterExit) {
    *AFTER_EXIT.lock().unwrap() = Some(action);
}

#[cfg(test)]
pub fn take_after_exit() -> Option<AfterExit> {
    AFTER_EXIT.lock().unwrap().take()
}

/// Kończy aktualizację, gdy okna i log są już zamknięte. Bez aktualizacji nic nie robi.
pub fn finish() {
    match AFTER_EXIT.lock().unwrap().take() {
        Some(AfterExit::Restart(path)) => {
            if let Err(e) = restart_command(OS, &path, std::env::vars_os()).spawn() {
                crate::applog::error(SOURCE, format!("Starting {} failed: {e}", path.display()));
            }
        }
        Some(AfterExit::Install(update, bytes)) => {
            if let Err(e) = update.install(Arc::unwrap_or_clone(bytes)) {
                crate::applog::error(SOURCE, format!("Installing update {} failed: {}", update.version, UpdateError::from(e)));
            }
        }
        None => {}
    }
}

/// Uruchomienie nowej wersji. AppImage dostaje własny katalog i środowisko bez zmiennych
/// starego AppImage, bo jego punkt montowania zaraz znika.
fn restart_command(os: Os, path: &Path, env: impl Iterator<Item = (OsString, OsString)>) -> Command {
    if os == Os::Mac {
        let mut command = Command::new("open");
        command.arg("-n").arg(path);
        return command;
    }
    let mut command = Command::new(path);
    if let Some(dir) = path.parent() {
        command.current_dir(dir);
    }
    let env: Vec<_> = env.collect();
    let mount = env.iter().find(|(k, _)| k == "APPDIR").map(|(_, v)| v.to_string_lossy().into_owned());
    for (key, value) in &env {
        if ["APPIMAGE", "APPDIR", "ARGV0", "OWD"].iter().any(|k| key == k) {
            command.env_remove(key);
            continue;
        }
        let value = value.to_string_lossy();
        let Some(mount) = mount.as_deref().filter(|m| !m.is_empty() && value.contains(*m)) else { continue };
        // Listy ścieżek: zostają wpisy spoza zamontowanego AppImage.
        let rest: Vec<&str> = value.split(':').filter(|p| !p.is_empty() && !p.starts_with(mount)).collect();
        if rest.is_empty() { command.env_remove(key) } else { command.env(key, rest.join(":")) };
    }
    command
}

#[cfg(test)]
pub(crate) mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    use minisign::KeyPair;

    use super::*;

    pub(crate) fn encode(text: String) -> String {
        base64::engine::general_purpose::STANDARD.encode(text)
    }

    /// Podpis paczki taki jak z `cargo packager signer sign`.
    fn sign(key: &KeyPair, bytes: &[u8], name: &str) -> String {
        let comment = format!("timestamp:1\tfile:{name}");
        encode(minisign::sign(None, &key.sk, bytes, Some(&comment), None).unwrap().to_string())
    }

    fn public(key: &KeyPair) -> String {
        encode(key.pk.to_box().unwrap().to_string())
    }

    fn target() -> String {
        cargo_packager_updater::target().unwrap()
    }

    fn format() -> &'static str {
        match OS {
            Os::Mac => "app",
            Os::Linux => "appimage",
            Os::Windows => "nsis",
        }
    }

    /// Serwer dający kolejne odpowiedzi: (status, treść). Zwraca adres i odebrane zapytania.
    fn serve(responses: Vec<(u16, Vec<u8>)>) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let seen = requests.clone();
        std::thread::spawn(move || {
            for (status, body) in responses {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = String::new();
                for line in BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok).take_while(|l| !l.is_empty()) {
                    request.push_str(&line);
                    request.push('\n');
                }
                seen.lock().unwrap().push(request);
                write!(stream, "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
                stream.write_all(&body).unwrap();
            }
        });
        (address, requests)
    }

    fn manifest(version: &str, target: &str, url: &str, signature: &str) -> Vec<u8> {
        serde_json::json!({
            "version": version,
            "notes": "### Dodano\n\n- nowość",
            "platforms": { target: { "url": url, "signature": signature, "format": format() } },
        })
        .to_string()
        .into_bytes()
    }

    fn source(address: &str, key: String) -> Source {
        Source { manifest: format!("{address}/latest.json"), key, version: "0.1.0".into(), exe: None }
    }

    pub(crate) fn check_manifest(body: Vec<u8>) -> Result<Checked, UpdateError> {
        check(&source(&serve(vec![(200, body)]).0, String::new()))
    }

    /// Aktualizacja z opisu wydania, bez sieci; dla testów okna.
    pub(crate) fn found(version: &str) -> Checked {
        // Klient blokujący nie może działać w wątku tokio, w którym są testy okna.
        let body = manifest(version, &target(), "http://127.0.0.1:9/x", "AA==");
        std::thread::spawn(move || check_manifest(body).unwrap()).join().unwrap()
    }

    #[test]
    fn nowsza_rowna_i_starsza_wersja() {
        for (latest, newer) in [("0.2.0", true), ("0.1.1-beta.1", true), ("0.10.0", true), ("0.1.0", false), ("0.1.0+2", false), ("0.1.0-rc.1", false), ("0.0.9", false)] {
            let checked = check_manifest(manifest(latest, &target(), "http://127.0.0.1:9/x", "AA==")).unwrap();
            assert_eq!(checked.latest, latest);
            assert_eq!(checked.update.is_some(), newer, "{latest}");
        }
        let update = found("0.2.0").update.unwrap();
        assert_eq!((update.version.as_str(), update.body.as_deref()), ("0.2.0", Some("### Dodano\n\n- nowość")));
    }

    #[test]
    fn brak_wydania_i_bledny_opis() {
        let missing = check(&source(&serve(vec![(404, b"Not Found".to_vec())]).0, String::new()));
        assert_eq!(missing.unwrap_err(), UpdateError::NoRelease);
        assert!(matches!(check_manifest(b"<html>".to_vec()), Err(UpdateError::Other(_))));
        let other = check_manifest(manifest("0.2.0", "plan9-mips", "http://127.0.0.1:9/x", "AA=="));
        assert_eq!(other.unwrap_err(), UpdateError::NoPackage);
        // Nikt nie słucha: przyczyna jest w tekście błędu.
        let closed = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let Err(UpdateError::Other(text)) = check(&source(&format!("http://{closed}"), String::new())) else { panic!("brak błędu sieci") };
        assert!(text.contains("refused") || text.contains("os error"), "{text}");
    }

    /// Zapytanie ma tylko adres, wersję programu i stałe nagłówki klienta HTTP.
    #[test]
    fn zapytanie_bez_danych_uzytkownika() {
        let (address, requests) = serve(vec![(200, manifest("0.1.0", &target(), "http://127.0.0.1:9/x", "AA=="))]);
        check(&source(&address, String::new())).unwrap();
        let requests = requests.lock().unwrap();
        let mut lines = requests[0].lines();
        assert_eq!(lines.next(), Some("GET /latest.json HTTP/1.1"));
        let headers: Vec<(String, &str)> = lines.map(|l| l.split_once(": ").unwrap()).map(|(k, v)| (k.to_lowercase(), v)).collect();
        assert!(headers.contains(&("user-agent".into(), "OxiLog/0.1.0")), "{headers:?}");
        assert!(headers.iter().all(|(k, _)| ["user-agent", "accept", "host", "accept-encoding"].contains(&k.as_str())), "{headers:?}");
    }

    type Steps = Vec<(u64, Option<u64>)>;

    /// Pobranie paczki `sent` podpisanej `key` jako `name`, zapowiedzianej jako wersja 0.3.0.
    fn fetch(key: &KeyPair, trusted: &KeyPair, signed: &[u8], sent: &[u8], name: &str) -> (Result<Vec<u8>, UpdateError>, Steps) {
        let (package, _) = serve(vec![(200, sent.to_vec())]);
        let body = manifest("0.3.0", &target(), &format!("{package}/paczka"), &sign(key, signed, name));
        let update = check(&source(&serve(vec![(200, body)]).0, public(trusted))).unwrap().update.unwrap();
        let steps = std::cell::RefCell::new(Vec::new());
        let result = download(&update, |done, total| steps.borrow_mut().push((done, total)));
        (result, steps.into_inner())
    }

    #[test]
    fn kontrola_paczki() {
        let key = KeyPair::generate_unencrypted_keypair().unwrap();
        let other = KeyPair::generate_unencrypted_keypair().unwrap();
        let bytes = vec![7u8; 100_000];
        let good = package_name("0.3.0");

        let (result, steps) = fetch(&key, &key, &bytes, &bytes, &good);
        assert_eq!(result.unwrap(), bytes);
        assert_eq!(steps.last(), Some(&(100_000, Some(100_000))));

        let mut changed = bytes.clone();
        changed[5] = 8;
        assert!(matches!(fetch(&key, &key, &bytes, &changed, &good).0, Err(UpdateError::Signature(_))), "zmieniona treść");
        assert!(matches!(fetch(&other, &key, &bytes, &bytes, &good).0, Err(UpdateError::Signature(_))), "inny klucz");
        // Prawdziwy podpis, ale starsza wersja albo inny system.
        for name in [package_name("0.2.0"), "OxiLog-0.3.0-plan9.tar.gz".to_owned()] {
            let expected = UpdateError::WrongPackage { found: Some(name.clone()), expected: good.clone() };
            assert_eq!(fetch(&key, &key, &bytes, &bytes, &name).0.unwrap_err(), expected);
        }
    }

    /// Zmiana nazwy w komentarzu bez klucza prywatnego unieważnia podpis.
    #[test]
    fn podrobiony_komentarz() {
        let key = KeyPair::generate_unencrypted_keypair().unwrap();
        let bytes = b"paczka".to_vec();
        let signature = sign(&key, &bytes, &package_name("0.2.0"));
        let text = String::from_utf8(base64::engine::general_purpose::STANDARD.decode(signature).unwrap()).unwrap();
        let forged = encode(text.replace(&package_name("0.2.0"), &package_name("0.3.0")));
        assert_eq!(signed_name(&forged), Some(package_name("0.3.0")));
        let (package, _) = serve(vec![(200, bytes)]);
        let body = manifest("0.3.0", &target(), &package, &forged);
        let update = check(&source(&serve(vec![(200, body)]).0, public(&key))).unwrap().update.unwrap();
        assert!(matches!(download(&update, |_, _| ()), Err(UpdateError::Signature(_))));
    }

    #[test]
    fn sposob_instalacji() {
        let detect = |os, exe: &str, appimage: Option<&str>, files: &[&str]| {
            Copy::detect(os, Path::new(exe), appimage.map(OsStr::new), |p| files.iter().any(|f| Path::new(f) == p))
        };
        assert_eq!(detect(Os::Mac, "/Applications/OxiLog.app/Contents/MacOS/oxilog", None, &[]), Copy::Updatable);
        assert_eq!(detect(Os::Mac, "/Users/a/oxilog/target/release/oxilog", None, &[]), Copy::Unpackaged);
        let moved = "/private/var/folders/x/T/AppTranslocation/1-2/d/OxiLog.app/Contents/MacOS/oxilog";
        assert_eq!(detect(Os::Mac, moved, None, &[]), Copy::Translocated);

        let mounted = "/tmp/.mount_OxiLog/usr/bin/oxilog";
        assert_eq!(detect(Os::Linux, mounted, Some("/home/a/OxiLog.AppImage"), &["/home/a/OxiLog.AppImage"]), Copy::Updatable);
        assert_eq!(detect(Os::Linux, mounted, Some("/home/a/OxiLog.AppImage"), &[]), Copy::Unpackaged, "plik AppImage zniknął");
        assert_eq!(detect(Os::Linux, "/home/a/oxilog/target/release/oxilog", None, &[]), Copy::Unpackaged);

        // Ścieżki z `/`, żeby test działał na każdym systemie.
        let exe = "C:/Users/a/AppData/Local/OxiLog/oxilog.exe";
        assert_eq!(detect(Os::Windows, exe, None, &["C:/Users/a/AppData/Local/OxiLog/uninstall.exe"]), Copy::Updatable);
        assert_eq!(detect(Os::Windows, "C:/Pobrane/oxilog/oxilog.exe", None, &[]), Copy::Unpackaged, "z archiwum .zip");
        assert_eq!(Copy::current(), Copy::Unpackaged, "program testowy z katalogu budowania");
    }

    #[test]
    fn uruchomienie_nowej_wersji() {
        let mac = restart_command(Os::Mac, Path::new("/Applications/OxiLog.app"), std::iter::empty());
        assert_eq!(mac.get_program(), "open");
        assert_eq!(mac.get_args().collect::<Vec<_>>(), ["-n", "/Applications/OxiLog.app"]);

        let env = [
            ("APPIMAGE", "/home/a/OxiLog.AppImage"),
            ("APPDIR", "/tmp/.mount_1"),
            ("ARGV0", "OxiLog.AppImage"),
            ("OWD", "/home/a"),
            ("LD_LIBRARY_PATH", "/tmp/.mount_1/usr/lib:/opt/lib"),
            ("PYTHONHOME", "/tmp/.mount_1/usr"),
            ("HOME", "/home/a"),
        ];
        let linux = restart_command(Os::Linux, Path::new("/home/a/OxiLog.AppImage"), env.iter().map(|(k, v)| (k.into(), v.into())));
        assert_eq!(linux.get_program(), "/home/a/OxiLog.AppImage");
        assert_eq!(linux.get_current_dir(), Some(Path::new("/home/a")));
        let changed: std::collections::BTreeMap<_, _> = linux.get_envs().collect();
        for key in ["APPIMAGE", "APPDIR", "ARGV0", "OWD", "PYTHONHOME"] {
            assert_eq!(changed[OsStr::new(key)], None, "{key} usunięta");
        }
        assert_eq!(changed[OsStr::new("LD_LIBRARY_PATH")], Some(OsStr::new("/opt/lib")));
        assert!(!changed.contains_key(OsStr::new("HOME")), "pozostałe bez zmian");
    }
}
