//! Import i eksport ADIF w aplikacji (add-adif-exchange D5): stan okien, raport i zakres eksportu.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use oxilog_core::{ImportProfile, LogLocation};
use oxilog_core::adif::{Adif, Duplicate, DuplicateOf, ImportSummary, Problem, Reject};
use uuid::Uuid;

use crate::i18n::field_label;
use crate::problems::Problems;
use crate::state::OpenLog;

/// Etap okna importu.
pub enum ImportStage {
    /// Odczyt pliku w tle.
    Reading,
    /// Plik odczytany: wybór Profilu QSO i przycisk Importuj.
    Ready(Arc<Adif>),
    /// Zapis w tle; licznik zapisanych QSO. Rekordy są potrzebne do problematycznych wpisów.
    Running { adif: Arc<Adif>, progress: Arc<AtomicU64> },
    /// Podsumowanie i problematyczne wpisy.
    Done { lines: Vec<String>, problems: Problems },
    /// Błąd odczytu albo importu; log bez zmian. Problematyczne wpisy są tylko po odmowie Auto
    /// z powodu braku znaku stacji (show-records-without-station-call D2).
    Failed { error: String, problems: Problems },
}

/// Okno „Import ADIF”.
pub struct AdifImport {
    pub file: String,
    /// Auto albo wskazany Profil QSO całego pliku (enforce-qso-profile-fields).
    pub profile: ImportProfile,
    pub stage: ImportStage,
}

impl AdifImport {
    /// Okno importu z trybem Auto, dostępnym także w logu bez profili.
    pub fn new(path: &Path) -> Self {
        let file = path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned());
        Self { file, profile: ImportProfile::Auto, stage: ImportStage::Reading }
    }

    /// Okno pracuje w tle i nie da się go zamknąć.
    pub fn busy(&self) -> bool {
        matches!(self.stage, ImportStage::Reading | ImportStage::Running { .. })
    }
}

/// Zakres eksportu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExportScope {
    #[default]
    All,
    /// QSO widoczne w oknie Log po bieżących filtrach.
    Visible,
}

/// Okno „Eksport ADIF”.
#[derive(Default)]
pub struct AdifExport {
    pub scope: ExportScope,
    /// Zapis w tle: liczba QSO do zapisania i licznik zapisanych.
    pub running: Option<(usize, Arc<AtomicU64>)>,
}

/// Postęp w procentach.
pub fn percent(total: usize, progress: &AtomicU64) -> f32 {
    if total == 0 { 0.0 } else { (progress.load(Ordering::Relaxed) as f32 / total as f32 * 100.0).min(100.0) }
}

/// Powód odrzucenia rekordu.
pub fn reject_reason(r: &Reject) -> String {
    match r {
        Reject::NoCall => tr!("adif-reject-no-call"),
        Reject::NoTime => tr!("adif-reject-no-time"),
        Reject::NoBandOrFreq => tr!("adif-reject-no-band"),
        Reject::UnknownBand => tr!("adif-reject-unknown-band"),
        Reject::BandMismatch { band, freq_hz } => tr!("adif-reject-band-mismatch", band = band.as_str(), freq = oxilog_core::adif::format_mhz(*freq_hz)),
        Reject::NoMode => tr!("adif-reject-no-mode"),
        Reject::Invalid(field) => tr!("adif-reject-invalid", field = field_label(field)),
    }
}

/// Komentarz pominiętego duplikatu (exact-adif-duplicates D4); czas bez sekund, gdy nie ma ich
/// w pliku.
fn duplicate_line(d: &Duplicate) -> String {
    let time = |utc: &str, len: usize| utc.get(..len).unwrap_or(utc).replace('T', " ");
    let mut qso = vec![d.call.clone()];
    qso.extend(d.band.clone());
    qso.extend([d.mode.clone(), time(&d.qso_time, if d.has_seconds { 19 } else { 16 })]);
    let qso = qso.join(" ");
    match &d.of {
        DuplicateOf::Log { qso_time } => tr!("adif-report-duplicate-log", number = d.record, qso = qso, time = time(qso_time, 19)),
        DuplicateOf::Record(first) => tr!("adif-report-duplicate-record", number = d.record, qso = qso, first = *first),
    }
}

/// Rekord `number` (od 1) z pliku z komentarzem.
fn problem(adif: &Adif, number: usize, comment: String) -> Problem {
    Problem { comment, record: adif.records.get(number - 1).cloned().unwrap_or_default() }
}

/// Rekordy bez znaku stacji, przez które Auto odrzuca cały plik; pusto przy innym błędzie
/// (show-records-without-station-call D2, D3).
pub fn failed_problems(error: &oxilog_core::Error, adif: &Adif) -> Vec<Problem> {
    let oxilog_core::Error::MissingStationCall { records } = error else { return Vec::new() };
    let comment = |n: usize| tr!("adif-report-rejected-line", number = n, reason = tr!("adif-reject-no-station-call"));
    records.iter().map(|&n| problem(adif, n, comment(n))).collect()
}

/// Problematyczne wpisy importu: rekordy odrzucone, a po nich duplikaty
/// (add-import-problems-window D4).
pub fn problems(r: &ImportSummary, adif: &Adif) -> Vec<Problem> {
    let rejected = r.rejected.iter().map(|(n, why)| problem(adif, *n, tr!("adif-report-rejected-line", number = *n, reason = reject_reason(why))));
    let duplicates = r.duplicates.iter().map(|d| problem(adif, d.record, duplicate_line(d)));
    rejected.chain(duplicates).collect()
}

/// Wiersze raportu importu.
pub fn report_lines(r: &ImportSummary) -> Vec<String> {
    let mut lines = vec![
        tr!("adif-report-records", count = r.records),
        tr!("adif-report-imported", count = r.imported),
        tr!("adif-report-duplicates", count = r.duplicates.len()),
        tr!("adif-report-rejected", count = r.rejected.len()),
    ];
    if r.profiles_created > 0 {
        lines.push(tr!("adif-report-profiles-created", count = r.profiles_created));
    }
    if !r.warnings.is_empty() {
        lines.push(tr!("adif-report-overrides", count = r.warnings.len()));
    }
    if r.extra_fields.is_empty() {
        lines.push(tr!("adif-report-no-extra"));
    } else {
        lines.push(tr!("adif-report-extra"));
        lines.extend(r.extra_fields.iter().map(|(name, n)| format!("  {name}: {n}")));
    }
    lines
}

/// Wpisy Dziennika po udanym imporcie (po zatwierdzeniu transakcji): WARN dla każdej
/// zapisanej różnicy od wskazanego profilu, zbiorcze wpisy o pasmach i podsumowanie INFO z trybem. Pojedyncze duplikaty
/// są tylko w oknie problematycznych wpisów (exact-adif-duplicates D5).
pub fn log_import(r: &ImportSummary) {
    for warning in &r.warnings {
        crate::applog::warn("adif", warning.clone());
    }
    if r.bands_corrected > 0 {
        crate::applog::info("adif", format!("ADIF import: {} band value(s) without unit corrected", r.bands_corrected));
    }
    let count = |of: fn(&Reject) -> bool| r.rejected.iter().filter(|(_, why)| of(why)).count();
    let (unknown, mismatch) = (count(|r| *r == Reject::UnknownBand), count(|r| matches!(r, Reject::BandMismatch { .. })));
    if unknown + mismatch > 0 {
        crate::applog::warn("adif", format!("ADIF import: records rejected: unknown band={unknown}, band and frequency mismatch={mismatch}"));
    }
    let mode = if r.auto { "auto" } else { "profile" };
    crate::applog::info(
        "adif",
        format!("ADIF import completed: mode={mode}, imported={}, duplicates={}, profiles_created={}", r.imported, r.duplicates.len(), r.profiles_created),
    );
}

/// Identyfikatory QSO widocznych w oknie Log, od najstarszego (kolejność pliku).
pub fn visible_ids(log: &OpenLog) -> Vec<Uuid> {
    let mut rows: Vec<_> = log.view.iter().filter_map(|&i| log.rows.get(i)).map(|r| (r.qso_time.as_str(), r.id)).collect();
    rows.sort_unstable();
    rows.into_iter().map(|(_, id)| id).collect()
}

/// Domyślna nazwa pliku eksportu: `<nazwa logu>-RRRR-MM-DD.adi`.
/// Przyrostek (np. `-sota`) i rozszerzenie podaje rodzaj eksportu.
pub fn default_file_name(log: &LogLocation, today_utc: &str, suffix: &str, ext: &str) -> String {
    let stem = log.stem().unwrap_or_else(|| "log".to_owned());
    format!("{stem}{suffix}-{}.{ext}", today_utc.get(..10).unwrap_or_default())
}

/// Odczyt i rozbiór pliku (w tle).
pub fn read(path: PathBuf) -> Result<Arc<Adif>, String> {
    let data = std::fs::read(&path).map_err(|e| tr!("error-read-file", path = path.display().to_string(), detail = e.to_string()))?;
    oxilog_core::adif::parse(&data).map(Arc::new).map_err(|_| tr!("adif-not-adif"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domyslna_nazwa_pliku() {
        assert_eq!(default_file_name(&LogLocation::File("/x/Moj log.oxilog".into()), "2026-12-19T10:00:00Z", "", "adi"), "Moj log-2026-12-19.adi");
        assert_eq!(default_file_name(&LogLocation::Memory, "2026-12-19T10:00:00Z", "", "adi"), "log-2026-12-19.adi");
        let postgres = LogLocation::Postgres { host: "db.local".into(), port: 5432, database: "sp9abc/dom".into(), user: "op1".into() };
        assert_eq!(default_file_name(&postgres, "2026-12-19T10:00:00Z", "", "adi"), "sp9abc_dom-2026-12-19.adi");
    }

    /// Plik o `n` rekordach ze znakami `R1`, `R2`…
    fn file(n: usize) -> Adif {
        let record = |i| vec![oxilog_core::adif::Field { name: "CALL".into(), value: format!("R{i}") }];
        Adif { header: vec![], records: (1..=n).map(record).collect() }
    }

    fn duplicate(record: usize, has_seconds: bool, of: DuplicateOf) -> Duplicate {
        let (call, band, mode) = ("DL1ABC".into(), Some("20M".into()), "CW".into());
        Duplicate { record, call, band, mode, qso_time: "2026-12-20T18:30:00Z".into(), has_seconds, of }
    }

    /// add-import-problems-window 2.1, „Liczby bez listy wpisów” i pola dodatkowe.
    #[test]
    fn raport_z_liczbami_i_polami_dodatkowymi() {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let duplicates = (3..=50).map(|n| duplicate(n, true, DuplicateOf::Record(1))).collect();
        let mut r = ImportSummary { records: 52, imported: 2, duplicates, ..Default::default() };
        r.rejected = vec![(51, Reject::NoMode), (52, Reject::NoCall)];
        r.extra_fields.insert("NOTES".into(), 2);
        let expected =
            ["Rekordy w pliku: 52", "Zaimportowane QSO: 2", "Duplikaty (pominięte): 48", "Rekordy odrzucone: 2", "Pola zachowane w QSO jako dodatkowe:", "  NOTES: 2"];
        assert_eq!(report_lines(&r), expected);
    }

    /// constrain-adif-columns 2.2: obie przyczyny dotyczące pasma, w obu językach.
    #[test]
    fn przyczyny_odrzucenia_pasma() {
        use crate::i18n::{Lang, set_lang};
        let mismatch = |band: &str| Reject::BandMismatch { band: band.into(), freq_hz: 7_074_000 };
        let r = ImportSummary { records: 3, rejected: vec![(1, mismatch("20M")), (2, mismatch("20")), (3, Reject::UnknownBand)], ..Default::default() };
        for (lang, expected) in [
            (Lang::En, ["record 1: band 20M does not match the frequency 7.074 MHz", "record 2: band 20 does not match the frequency 7.074 MHz", "record 3: unknown band"]),
            (Lang::Pl, ["rekord 1: pasmo 20M nie zgadza się z częstotliwością 7.074 MHz", "rekord 2: pasmo 20 nie zgadza się z częstotliwością 7.074 MHz", "rekord 3: nieznane pasmo"]),
        ] {
            set_lang(lang);
            assert!(problems(&r, &file(3)).iter().map(|p| p.comment.as_str()).eq(expected));
        }
    }

    /// „Rekord odrzucony”, „Duplikat QSO z logu” i „Duplikat w pliku”, w obu językach; odrzucone
    /// przed duplikatami („Odrzucony rekord za duplikatami”).
    #[test]
    fn problematyczne_wpisy_importu() {
        use crate::i18n::{Lang, set_lang};
        let log = DuplicateOf::Log { qso_time: "2026-12-20T18:30:42Z".into() };
        let duplicates = vec![duplicate(2, false, log), duplicate(3, true, DuplicateOf::Record(1))];
        let r = ImportSummary { records: 17, imported: 14, duplicates, rejected: vec![(17, Reject::NoMode)], ..Default::default() };
        for (lang, expected) in [
            (Lang::En, ["record 17: no mode", "record 2: DL1ABC 20M CW 2026-12-20 18:30 – duplicate of the QSO in the log at 2026-12-20 18:30:42", "record 3: DL1ABC 20M CW 2026-12-20 18:30:00 – duplicate of record 1"]),
            (Lang::Pl, ["rekord 17: brak emisji", "rekord 2: DL1ABC 20M CW 2026-12-20 18:30 – duplikat QSO z logu z 2026-12-20 18:30:42", "rekord 3: DL1ABC 20M CW 2026-12-20 18:30:00 – duplikat rekordu 1"]),
        ] {
            set_lang(lang);
            let found = problems(&r, &file(17));
            assert!(found.iter().map(|p| p.comment.as_str()).eq(expected), "{found:?}");
            assert!(found.iter().map(|p| p.record[0].value.as_str()).eq(["R17", "R2", "R3"]), "{found:?}");
        }
    }
}
