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
    /// QSO pominięte przez TQSL (duplikaty i odrzucone), odczytane z wyjścia (D6).
    pub skipped: Vec<SkippedQso>,
}

/// QSO pominięte przez TQSL. Kod wyjścia dotyczy całego pliku, więc stan każdego QSO pochodzi
/// z tekstu (spike 1.5, D6):
/// - stderr: dla każdego pominiętego rekordu wiersz przyczyny w języku systemu, a po nim pola
///   rekordu `NAZWA: wartość` (`CALL`, `BAND`, `MODE`, `QSO_DATE`, `TIME_ON`, …);
/// - plik `-t`: dla duplikatu stały wpis `Duplicate QSO dupekey=<znak stacji><pola QSO>`, gdzie
///   data ma postać `2024-01-15`, a czas `12:00:00Z`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkippedQso {
    /// Pola rekordu z stderr, nazwy wielkimi literami.
    pub fields: Vec<(String, String)>,
    /// Przyczyna z stderr (język systemu), bez numeru linii pliku.
    pub reason: String,
    /// Rekord jest w bazie duplikatów TQSL (wpis `Duplicate QSO` w pliku `-t`).
    pub duplicate: bool,
}

impl SkippedQso {
    pub fn field(&self, name: &str) -> Option<&str> {
        self.fields.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }
}

/// Czas ADIF `HHMM` albo `HHMMSS` jako `HHMMSS`.
pub fn adif_time(t: &str) -> String {
    format!("{t:0<6}")
}

/// Rekordy z stderr: blok zaczyna się od `CALL: `, a jego przyczyną jest poprzedni niepusty
/// wiersz, który nie jest polem.
fn parse_skipped(stderr: &str, dupekeys: &[String]) -> Vec<SkippedQso> {
    let field = |l: &str| -> Option<(String, String)> {
        let (name, value) = l.split_once(": ")?;
        (!name.is_empty() && name.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_'))
            .then(|| (name.to_owned(), value.trim().to_owned()))
    };
    let mut out: Vec<SkippedQso> = Vec::new();
    let mut reason = String::new();
    let mut open = false;
    for line in stderr.lines().map(str::trim) {
        match field(line) {
            Some((name, value)) if name == "CALL" => {
                out.push(SkippedQso { fields: vec![(name, value)], reason: strip_line_number(&reason), duplicate: false });
                open = true;
            }
            Some(f) if open => out.last_mut().expect("otwarty blok").fields.push(f),
            _ => {
                open = false;
                if !line.is_empty() {
                    reason = line.to_owned();
                }
            }
        }
    }
    for q in &mut out {
        q.duplicate = dupekeys.iter().any(|k| dupekey_matches(k, q));
    }
    out
}

/// „… w linii 3” / „… on line 3”: numer linii pliku tymczasowego jest dla użytkownika bez
/// znaczenia; obcinamy trzy ostatnie słowa, gdy ostatnie jest liczbą.
fn strip_line_number(reason: &str) -> String {
    let words: Vec<&str> = reason.split_whitespace().collect();
    match words.as_slice() {
        [rest @ .., _, n] if n.bytes().all(|b| b.is_ascii_digit()) && rest.len() > 1 => {
            let rest = &rest[..rest.len() - 1];
            rest.join(" ")
        }
        _ => reason.to_owned(),
    }
}

/// Klucz duplikatu zawiera znak korespondenta, pasmo, datę i czas QSO. Emisję TQSL zapisuje
/// po swojemu, więc jej nie porównujemy.
fn dupekey_matches(key: &str, q: &SkippedQso) -> bool {
    let (Some(call), Some(date), Some(time)) = (q.field("CALL"), q.field("QSO_DATE"), q.field("TIME_ON")) else {
        return false;
    };
    let key = key.to_ascii_uppercase();
    let time = adif_time(time);
    if date.len() != 8 || time.len() != 6 {
        return false;
    }
    let date = format!("{}-{}-{}", &date[..4], &date[4..6], &date[6..]);
    let time = format!("{}:{}:{}Z", &time[..2], &time[2..4], &time[4..6]);
    key.contains(&call.to_ascii_uppercase())
        && key.contains(&date)
        && key.contains(&time)
        && q.field("BAND").is_none_or(|b| key.contains(&b.to_ascii_uppercase()))
}

/// Klucze z wpisów `Duplicate QSO dupekey=` pliku `-t`.
fn parse_dupekeys(diag: &str) -> Vec<String> {
    diag.lines().filter_map(|l| l.split_once("Duplicate QSO dupekey=")).map(|(_, k)| k.trim().to_owned()).collect()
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
    let skipped = parse_skipped(&String::from_utf8_lossy(&out.stderr), &parse_dupekeys(&fs::read_to_string(diag).unwrap_or_default()));
    Ok(CliRun { command, code, outcome: CliOutcome::from_code(code), message: message(&out, diag, code), skipped })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wyjście TQSL 2.8.8 z Windows (spike 1.5): duplikat, QSO sprzed certyfikatu i inny lokator.
    #[test]
    fn pominiete_qso_z_wyjscia() {
        let stderr = "TQSL Version 2.8.8 [v2.8.8]\r\nPodpisywanie za pomocą znaku wywoławczego SQ8KFH, Jednostka DXCC POLAND\r\n\r\n\
            Wykryto wcześniej podpisane QSO w linii 3\r\nCALL: SP9XX\r\nBAND: 20M\r\nMODE: CW\r\nQSO_DATE: 20240115\r\nTIME_ON: 120000\r\n\r\n\
            Data QSO nie mieści się w zakresie dat określonym na Twoim certyfikacie znaku wywoławczego w linii 4\r\nCALL: SP9XX\r\nBAND: 20M\r\nMODE: CW\r\nQSO_DATE: 20100101\r\nTIME_ON: 120000\r\n\r\n\
            Siatka lokatora jest niezgodna z lokalizacją stacji in line 5\r\nCALL: SP9XY\r\nBAND: 20M\r\nMODE: CW\r\nQSO_DATE: 20240115\r\nTIME_ON: 1205\r\nMY_GRIDSQUARE: AA00\r\n\r\n\
            Brak QSO do przesłania\r\nFinal Status: No QSOs to upload(8)\r\n";
        let diag = "Tue Dec 22 00:13:41 2026 tqsl_signDataBlock\n\
            Tue Dec 22 00:13:41 2026 tqsl_getConverterGABBI: Duplicate QSO dupekey=SQ8KFH20MSP9XXCW2024-01-1512:00:00Z\n\
            Tue Dec 22 00:13:41 2026 check_tqsl_error: rval=1\n";
        let got = parse_skipped(stderr, &parse_dupekeys(diag));
        assert_eq!(got.len(), 3, "{got:?}");
        assert_eq!(got[0].reason, "Wykryto wcześniej podpisane QSO");
        assert!(got[0].duplicate);
        assert_eq!(got[0].field("BAND"), Some("20M"));
        assert_eq!(got[1].reason, "Data QSO nie mieści się w zakresie dat określonym na Twoim certyfikacie znaku wywoławczego");
        assert_eq!(got[2].reason, "Siatka lokatora jest niezgodna z lokalizacją stacji");
        assert!(!got[1].duplicate, "inna data niż w kluczu");
        assert!(!got[2].duplicate);
        assert_eq!(got[2].field("MY_GRIDSQUARE"), Some("AA00"));
        assert_eq!(adif_time(got[2].field("TIME_ON").unwrap()), "120500");
        assert!(parse_skipped("Final Status: Success(0)\n", &[]).is_empty());
    }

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
