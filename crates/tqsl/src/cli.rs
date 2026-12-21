//! Program `tqsl` z wiersza poleceń (Windows, add-lotw-sync D6).
//!
//! TQSL sam podpisuje, prowadzi bazę duplikatów i wysyła plik do LoTW. OxiLog podaje plik ADIF
//! z oczekującymi QSO (już po sprawdzeniu dat i lokatora) i odczytuje kod wyjścia.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::sign::adif_file;

/// Uruchamia `tqsl` bez okna konsoli (Windows).
pub(crate) fn command(exe: &Path) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn text(out: &Output) -> String {
    let mut s = String::from_utf8_lossy(&out.stderr).into_owned();
    s.push('\n');
    s.push_str(&String::from_utf8_lossy(&out.stdout));
    s
}

/// Wersja z `tqsl -v`, który wypisuje `TQSL Version 2.8.8 [v2.8.8]` (spike 1.5).
pub fn version(exe: &Path) -> Result<String, String> {
    let out = command(exe).arg("-v").output().map_err(|e| e.to_string())?;
    parse_version(&text(&out)).ok_or_else(|| format!("unexpected output of {} -v", exe.display()))
}

fn parse_version(text: &str) -> Option<String> {
    let rest = text.lines().find_map(|l| l.trim().strip_prefix("TQSL Version "))?;
    let v = rest.split_whitespace().next()?;
    v.chars().next()?.is_ascii_digit().then(|| v.to_string())
}

/// Wynik uruchomienia `tqsl` według kodu wyjścia (`apps/tqslapp.h`, tabela w D6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CliOutcome {
    /// 0: plik wysłany.
    Uploaded,
    /// 9: część QSO pominięta; po sprawdzeniu dat i lokatora to tylko duplikaty.
    PartlySkipped,
    /// 8: brak QSO do wysłania (wszystkie już w bazie duplikatów TQSL).
    NothingToUpload,
    /// 14: QSO wysłane już wcześniej.
    AlreadyUploaded,
    /// 2: LoTW odrzucił plik.
    Rejected,
    /// 15: złe hasło klucza prywatnego.
    KeyPassword,
    /// 11: brak połączenia z LoTW.
    Network,
    /// Inny kod: błąd TQSL.
    Failed,
}

impl CliOutcome {
    pub fn from_code(code: Option<i32>) -> CliOutcome {
        match code {
            Some(0) => CliOutcome::Uploaded,
            Some(9) => CliOutcome::PartlySkipped,
            Some(8) => CliOutcome::NothingToUpload,
            Some(14) => CliOutcome::AlreadyUploaded,
            Some(2) => CliOutcome::Rejected,
            Some(15) => CliOutcome::KeyPassword,
            Some(11) => CliOutcome::Network,
            _ => CliOutcome::Failed,
        }
    }

    /// Wszystkie podane QSO są w LoTW (wysłane teraz albo wcześniej) i dostają stan „wysłane”.
    pub fn all_sent(self) -> bool {
        matches!(
            self,
            CliOutcome::Uploaded | CliOutcome::PartlySkipped | CliOutcome::NothingToUpload | CliOutcome::AlreadyUploaded
        )
    }
}

/// Opis kodu wyjścia `tqsl` (`apps/tqslapp.h`), gdy TQSL nic nie wypisał.
pub fn code_description(code: Option<i32>) -> &'static str {
    match code {
        Some(0) => "upload successful",
        Some(1) => "cancelled",
        Some(2) => "upload rejected by LoTW",
        Some(3) => "unexpected response from LoTW",
        Some(4) => "TQSL error",
        Some(5) => "TQSL library error",
        Some(6) => "cannot open input file",
        Some(7) => "cannot open output file",
        Some(8) => "no QSOs to upload",
        Some(9) => "some QSOs were suppressed",
        Some(10) => "command error (e.g. station location not found)",
        Some(11) => "connection to LoTW failed",
        Some(12) => "unknown error",
        Some(13) => "LoTW is busy",
        Some(14) => "QSOs already uploaded",
        Some(15) => "wrong private key password",
        Some(_) => "unknown exit code",
        None => "TQSL was terminated",
    }
}

/// Jedno uruchomienie `tqsl` z wysyłką.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CliRun {
    /// Polecenie do Dziennika, z hasłem zastąpionym przez `***`.
    pub command: String,
    /// Kod wyjścia; `None`, gdy proces zakończył sygnał.
    pub code: Option<i32>,
    pub outcome: CliOutcome,
    /// Komunikat TQSL: stderr, a gdy pusty, koniec pliku diagnostycznego `-t`, a gdy i tego nie
    /// ma, opis kodu.
    pub message: String,
}

/// Unikalna ścieżka pliku tymczasowego.
fn temp_file(ext: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("oxilog-tqsl-{}-{n}.{ext}", std::process::id()))
}

fn quote(arg: &str) -> String {
    if arg.is_empty() || arg.contains([' ', '"', '\t']) {
        format!("\"{}\"", arg.replace('"', "\\\""))
    } else {
        arg.to_string()
    }
}

/// Argumenty `tqsl` według D6.
fn args(location: &str, password: Option<&str>, diag: &Path, adif: &Path) -> Vec<String> {
    let mut a: Vec<String> = ["-x", "-d", "-u", "-a", "compliant", "-f", "report", "-l", location].map(str::to_string).into();
    if let Some(p) = password.filter(|p| !p.is_empty()) {
        a.push("-p".into());
        a.push(p.to_string());
    }
    a.push("-t".into());
    a.push(diag.display().to_string());
    a.push(adif.display().to_string());
    a
}

/// Polecenie do Dziennika: wartość po `-p` zastąpiona przez `***`.
fn command_line(exe: &Path, args: &[String]) -> String {
    let mut out = vec![quote(&exe.display().to_string())];
    let mut hide = false;
    for a in args {
        out.push(if hide { "***".to_string() } else { quote(a) });
        hide = a == "-p";
    }
    out.join(" ")
}

fn message(out: &Output, diag: &Path, code: Option<i32>) -> String {
    let lines = |s: &str| s.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect::<Vec<_>>();
    let stderr = lines(&String::from_utf8_lossy(&out.stderr));
    if !stderr.is_empty() {
        return stderr.join("; ");
    }
    let diag = lines(&fs::read_to_string(diag).unwrap_or_default());
    if !diag.is_empty() {
        return diag[diag.len().saturating_sub(5)..].join("; ");
    }
    code_description(code).to_string()
}

/// Podpisuje i wysyła `records` (rekordy ADIF bez `<EOR>`) programem `tqsl`.
/// `Err` tylko wtedy, gdy nie udało się zapisać pliku albo uruchomić programu.
pub fn upload(exe: &Path, location: &str, password: Option<&str>, records: &[String]) -> Result<CliRun, String> {
    struct Cleanup([PathBuf; 2]);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            for p in &self.0 {
                let _ = fs::remove_file(p);
            }
        }
    }
    let files = Cleanup([temp_file("adi"), temp_file("log")]);
    let [adif, diag] = &files.0;
    fs::write(adif, adif_file(records)).map_err(|e| format!("temporary ADIF file: {e}"))?;
    let args = args(location, password, diag, adif);
    let command = command_line(exe, &args);
    let out = self::command(exe).args(&args).output().map_err(|e| format!("cannot run {}: {e}", exe.display()))?;
    let code = out.status.code();
    Ok(CliRun { command, code, outcome: CliOutcome::from_code(code), message: message(&out, diag, code) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wersja_z_wyjscia() {
        assert_eq!(parse_version("TQSL Version 2.8.8 [v2.8.8]\n").as_deref(), Some("2.8.8"));
        assert_eq!(parse_version("x\n  TQSL Version 2.5.9\n").as_deref(), Some("2.5.9"));
        assert_eq!(parse_version("Usage: tqsl"), None);
    }

    #[test]
    fn polecenie_bez_hasla() {
        let a = args("Dom w lesie", Some("tajne haslo"), Path::new("/t/d.log"), Path::new("/t/q.adi"));
        assert!(a.contains(&"tajne haslo".to_string()), "TQSL dostaje hasło");
        let cmd = command_line(Path::new("C:/Program Files (x86)/TrustedQSL/tqsl.exe"), &a);
        assert_eq!(
            cmd,
            "\"C:/Program Files (x86)/TrustedQSL/tqsl.exe\" -x -d -u -a compliant -f report -l \"Dom w lesie\" -p *** -t /t/d.log /t/q.adi"
        );
        assert!(!cmd.contains("tajne"));
        let a = args("Dom", None, Path::new("d"), Path::new("q"));
        assert!(!a.contains(&"-p".to_string()));
    }

    #[test]
    fn kody_wyjscia() {
        for (code, outcome, sent) in [
            (0, CliOutcome::Uploaded, true),
            (9, CliOutcome::PartlySkipped, true),
            (8, CliOutcome::NothingToUpload, true),
            (14, CliOutcome::AlreadyUploaded, true),
            (2, CliOutcome::Rejected, false),
            (15, CliOutcome::KeyPassword, false),
            (11, CliOutcome::Network, false),
            (10, CliOutcome::Failed, false),
        ] {
            assert_eq!(CliOutcome::from_code(Some(code)), outcome);
            assert_eq!(outcome.all_sent(), sent, "kod {code}");
        }
        assert_eq!(CliOutcome::from_code(None), CliOutcome::Failed);
    }

    /// Atrapa `tqsl`: zapisuje argumenty i plik ADIF, wypisuje komunikat i kończy kodem z pliku.
    #[cfg(unix)]
    fn fake_tqsl(dir: &Path) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let exe = dir.join("tqsl");
        let script = r#"#!/bin/sh
d=$(dirname "$0")
printf '%s\n' "$@" > "$d/args"
for a; do last=$a; done
cp "$last" "$d/input.adi"
code=$(cat "$d/code")
if [ "$code" = 10 ]; then echo "trace: location not found" > "$(sed -n '/^-t$/{n;p;}' "$d/args")"; exit 10; fi
[ "$code" = 2 ] && echo "Upload rejected: File does not appear to be a TrustedQSL file" >&2
[ "$code" = 15 ] && echo "Final Status: Bad password (15)" >&2
exit "$code"
"#;
        fs::write(&exe, script).unwrap();
        fs::set_permissions(&exe, fs::Permissions::from_mode(0o755)).unwrap();
        exe
    }

    #[cfg(unix)]
    #[test]
    fn atrapa_tqsl() {
        let dir = tempfile::tempdir().unwrap();
        let exe = fake_tqsl(dir.path());
        let records = vec!["<CALL:4>SP9A<QSO_DATE:8>20240115".to_string(), "<CALL:4>SP9B<QSO_DATE:8>20240116".to_string()];
        for code in [0, 2, 8, 9, 11, 14, 15, 10] {
            fs::write(dir.path().join("code"), code.to_string()).unwrap();
            let run = upload(&exe, "Dom", Some("tajne"), &records).unwrap();
            assert_eq!(run.code, Some(code));
            assert_eq!(run.outcome, CliOutcome::from_code(Some(code)));
            assert!(!run.command.contains("tajne"), "{}", run.command);
            let args = fs::read_to_string(dir.path().join("args")).unwrap();
            assert!(args.lines().collect::<Vec<_>>().windows(2).any(|w| w == ["-p", "tajne"]));
            let input = fs::read_to_string(dir.path().join("input.adi")).unwrap();
            assert_eq!(input.matches("<EOR>").count(), 2);
            let expected = match code {
                2 => "Upload rejected: File does not appear to be a TrustedQSL file",
                15 => "Final Status: Bad password (15)",
                10 => "trace: location not found",
                _ => code_description(Some(code)),
            };
            assert_eq!(run.message, expected, "kod {code}");
        }
        assert_eq!(fs::read_dir(std::env::temp_dir()).unwrap().flatten().filter(|e| {
            e.file_name().to_string_lossy().starts_with(&format!("oxilog-tqsl-{}-", std::process::id()))
        }).count(), 0, "pliki tymczasowe usunięte");
    }
}
