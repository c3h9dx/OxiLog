//! Szukanie zainstalowanego TQSL (add-lotw-sync D1).

use std::path::{Path, PathBuf};

/// Sposób użycia TQSL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// Biblioteka tqsllib ładowana do procesu (macOS, Linux).
    Library,
    /// Program `tqsl` uruchamiany z wiersza poleceń (Windows: tqsllib2.dll jest 32-bitowa).
    Cli,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Os {
    Mac,
    Linux,
    Windows,
}

impl Os {
    pub(crate) fn current() -> Os {
        if cfg!(windows) {
            Os::Windows
        } else if cfg!(target_os = "macos") {
            Os::Mac
        } else {
            Os::Linux
        }
    }
}

/// Wejście szukania poza samym systemem, żeby dało się je testować.
#[derive(Clone, Debug, Default)]
pub(crate) struct Env {
    /// `OXILOG_TQSLLIB`: jedyna ścieżka biblioteki.
    pub lib: Option<PathBuf>,
    /// `OXILOG_TQSL`: jedyna ścieżka programu `tqsl` (także poza Windows, do testów).
    pub cli: Option<PathBuf>,
    pub home: Option<PathBuf>,
    /// `%ProgramFiles(x86)%` i `%ProgramFiles%`.
    pub program_files: Vec<PathBuf>,
}

impl Env {
    pub(crate) fn current() -> Env {
        let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
        Env {
            lib: var("OXILOG_TQSLLIB"),
            cli: var("OXILOG_TQSL"),
            home: dirs::home_dir(),
            program_files: ["ProgramFiles(x86)", "ProgramFiles"].iter().filter_map(|n| var(n)).collect(),
        }
    }
}

const MAC_APP_LIB: &str = "tqsl.app/Contents/MacOS/libtqsllib.dylib";
const LINUX_LIB: &str = "libtqsllib.so";

/// Ścieżki do sprawdzenia, w kolejności. `dir` to katalog wskazany w ustawieniach LoTW.
pub(crate) fn candidates(os: Os, dir: Option<&Path>, env: &Env) -> Vec<(Method, PathBuf)> {
    if let Some(cli) = &env.cli {
        return vec![(Method::Cli, cli.clone())];
    }
    if let Some(lib) = &env.lib {
        return vec![(Method::Library, lib.clone())];
    }
    let lib = |p: PathBuf| (Method::Library, p);
    match (os, dir) {
        (Os::Windows, Some(d)) => vec![(Method::Cli, d.join("tqsl.exe"))],
        (Os::Windows, None) => env.program_files.iter().map(|p| (Method::Cli, p.join("TrustedQSL").join("tqsl.exe"))).collect(),
        (Os::Mac, Some(d)) => vec![
            lib(d.join(MAC_APP_LIB)),
            lib(d.join("Contents/MacOS/libtqsllib.dylib")),
            lib(d.join("libtqsllib.dylib")),
        ],
        (Os::Mac, None) => {
            let mut out = vec![lib(Path::new("/Applications/TrustedQSL").join(MAC_APP_LIB))];
            if let Some(h) = &env.home {
                out.push(lib(h.join("Applications/TrustedQSL").join(MAC_APP_LIB)));
            }
            out.push(lib(Path::new("/Applications").join(MAC_APP_LIB)));
            out
        }
        (Os::Linux, Some(d)) => vec![lib(d.join(LINUX_LIB)), lib(d.join("lib/trustedqsl").join(LINUX_LIB))],
        (Os::Linux, None) => vec![
            lib(Path::new("/usr/lib/trustedqsl").join(LINUX_LIB)),
            lib(Path::new("/usr/lib64/trustedqsl").join(LINUX_LIB)),
            lib(Path::new("/usr/local/lib").join(LINUX_LIB)),
            // Sama nazwa: szuka ld.so (np. katalog z LD_LIBRARY_PATH).
            lib(PathBuf::from(LINUX_LIB)),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ścieżki z `/` niezależnie od systemu: na Windows `join` dokleja `\`.
    fn paths(v: Vec<(Method, PathBuf)>) -> Vec<String> {
        v.into_iter().map(|(m, p)| format!("{m:?} {}", p.display()).replace('\\', "/")).collect()
    }

    #[test]
    fn typowe_miejsca() {
        let env = Env { home: Some("/Users/op".into()), program_files: vec!["C:/PF86".into(), "C:/PF".into()], ..Env::default() };
        assert_eq!(
            paths(candidates(Os::Mac, None, &env)),
            [
                "Library /Applications/TrustedQSL/tqsl.app/Contents/MacOS/libtqsllib.dylib",
                "Library /Users/op/Applications/TrustedQSL/tqsl.app/Contents/MacOS/libtqsllib.dylib",
                "Library /Applications/tqsl.app/Contents/MacOS/libtqsllib.dylib",
            ]
        );
        assert_eq!(paths(candidates(Os::Linux, None, &env))[0], "Library /usr/lib/trustedqsl/libtqsllib.so");
        assert_eq!(paths(candidates(Os::Linux, None, &env)).last().unwrap(), "Library libtqsllib.so");
        assert_eq!(paths(candidates(Os::Windows, None, &env)), ["Cli C:/PF86/TrustedQSL/tqsl.exe", "Cli C:/PF/TrustedQSL/tqsl.exe"]);
    }

    #[test]
    fn katalog_z_ustawien() {
        let env = Env::default();
        let d = Path::new("/opt/tq");
        assert_eq!(paths(candidates(Os::Windows, Some(Path::new("D:/Radio/TrustedQSL")), &env)), ["Cli D:/Radio/TrustedQSL/tqsl.exe"]);
        assert_eq!(paths(candidates(Os::Mac, Some(d), &env))[1], "Library /opt/tq/Contents/MacOS/libtqsllib.dylib");
        assert_eq!(paths(candidates(Os::Linux, Some(d), &env)), ["Library /opt/tq/libtqsllib.so", "Library /opt/tq/lib/trustedqsl/libtqsllib.so"]);
    }

    #[test]
    fn zmienne_srodowiska_sa_jedyna_sciezka() {
        let env = Env { lib: Some("/x/lib.so".into()), ..Env::default() };
        assert_eq!(paths(candidates(Os::Mac, Some(Path::new("/d")), &env)), ["Library /x/lib.so"]);
        let env = Env { cli: Some("/x/fake-tqsl".into()), lib: Some("/x/lib.so".into()), ..Env::default() };
        assert_eq!(paths(candidates(Os::Linux, None, &env)), ["Cli /x/fake-tqsl"]);
    }
}
