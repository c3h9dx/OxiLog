//! Import i eksport ADIF w aplikacji (add-adif-exchange D5): stan okien, raport i zakres eksportu.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use oxilog_core::ImportProfile;
use oxilog_core::adif::{Adif, Duplicate, DuplicateOf, ImportSummary, Reject};
use uuid::Uuid;

use crate::i18n::field_label;
use crate::state::OpenLog;

/// Najwięcej rekordów odrzuconych i, osobno, duplikatów wypisanych w raporcie (reszta jako
/// „i N więcej”).
const RECORDS_SHOWN: usize = 500;

/// Etap okna importu.
pub enum ImportStage {
    /// Odczyt pliku w tle.
    Reading,
    /// Plik odczytany: wybór Profilu QSO i przycisk Importuj.
    Ready(Arc<Adif>),
    /// Zapis w tle; licznik zapisanych QSO.
    Running { total: usize, progress: Arc<AtomicU64> },
    /// Raport.
    Done(Vec<String>),
    /// Błąd odczytu albo importu; log bez zmian.
    Failed(String),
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

/// Powód odrzucenia rekordu w raporcie.
pub fn reject_reason(r: Reject) -> String {
    match r {
        Reject::NoCall => tr!("adif-reject-no-call"),
        Reject::NoTime => tr!("adif-reject-no-time"),
        Reject::NoBandOrFreq => tr!("adif-reject-no-band"),
        Reject::NoMode => tr!("adif-reject-no-mode"),
        Reject::Invalid(field) => tr!("adif-reject-invalid", field = field_label(field)),
    }
}

/// Pominięty duplikat w raporcie (exact-adif-duplicates D4); czas bez sekund, gdy nie ma ich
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

/// Dopisuje wcięte wiersze rekordów, najwyżej [`RECORDS_SHOWN`], i liczbę pozostałych.
fn push_records<T>(lines: &mut Vec<String>, records: &[T], line: impl Fn(&T) -> String) {
    lines.extend(records.iter().take(RECORDS_SHOWN).map(|r| format!("  {}", line(r))));
    if records.len() > RECORDS_SHOWN {
        lines.push(tr!("report-qsl-more", count = records.len() - RECORDS_SHOWN));
    }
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
    push_records(&mut lines, &r.rejected, |(n, why)| tr!("adif-report-rejected-line", number = *n, reason = reject_reason(*why)));
    push_records(&mut lines, &r.duplicates, duplicate_line);
    if r.extra_fields.is_empty() {
        lines.push(tr!("adif-report-no-extra"));
    } else {
        lines.push(tr!("adif-report-extra"));
        lines.extend(r.extra_fields.iter().map(|(name, n)| format!("  {name}: {n}")));
    }
    lines
}

/// Wpisy Dziennika po udanym imporcie (po zatwierdzeniu transakcji): WARN dla każdej
/// zapisanej różnicy od wskazanego profilu i podsumowanie INFO z trybem. Pojedyncze duplikaty
/// są tylko w raporcie (exact-adif-duplicates D5).
pub fn log_import(r: &ImportSummary) {
    for warning in &r.warnings {
        crate::applog::warn("adif", warning.clone());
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
pub fn default_file_name(log_path: Option<&Path>, today_utc: &str, suffix: &str, ext: &str) -> String {
    let stem = log_path.and_then(Path::file_stem).map_or_else(|| "log".to_owned(), |s| s.to_string_lossy().into_owned());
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
        assert_eq!(default_file_name(Some(Path::new("/x/Moj log.oxilog")), "2026-12-19T10:00:00Z", "", "adi"), "Moj log-2026-12-19.adi");
        assert_eq!(default_file_name(None, "2026-12-19T10:00:00Z", "", "adi"), "log-2026-12-19.adi");
    }

    #[test]
    fn raport_z_odrzuconymi_i_polami_dodatkowymi() {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let mut r = ImportSummary { records: 3, imported: 2, ..Default::default() };
        r.rejected.push((2, Reject::NoMode));
        r.extra_fields.insert("COMMENT".into(), 2);
        let lines = report_lines(&r);
        assert!(lines.iter().any(|l| l.contains('2') && l.contains("brak emisji")), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("COMMENT: 2")), "{lines:?}");
    }

    fn duplicate(record: usize, has_seconds: bool, of: DuplicateOf) -> Duplicate {
        let (call, band, mode) = ("DL1ABC".into(), Some("20M".into()), "CW".into());
        Duplicate { record, call, band, mode, qso_time: "2026-12-20T18:30:00Z".into(), has_seconds, of }
    }

    /// exact-adif-duplicates 2.2: „Duplikat QSO z logu” i „Duplikat w pliku”, w obu językach.
    #[test]
    fn raport_z_duplikatami() {
        use crate::i18n::{Lang, set_lang};
        let log = DuplicateOf::Log { qso_time: "2026-12-20T18:30:42Z".into() };
        let duplicates = vec![duplicate(2, false, log), duplicate(3, true, DuplicateOf::Record(1))];
        let r = ImportSummary { records: 3, imported: 1, duplicates, ..Default::default() };
        for (lang, expected) in [
            (Lang::En, ["  record 2: DL1ABC 20M CW 2026-12-20 18:30 – duplicate of the QSO in the log at 2026-12-20 18:30:42", "  record 3: DL1ABC 20M CW 2026-12-20 18:30:00 – duplicate of record 1"]),
            (Lang::Pl, ["  rekord 2: DL1ABC 20M CW 2026-12-20 18:30 – duplikat QSO z logu z 2026-12-20 18:30:42", "  rekord 3: DL1ABC 20M CW 2026-12-20 18:30:00 – duplikat rekordu 1"]),
        ] {
            set_lang(lang);
            let lines = report_lines(&r);
            assert!(lines.iter().filter(|l| l.starts_with("  ")).eq(expected.iter()), "{lines:?}");
        }
    }

    /// „Duża liczba duplikatów”: pierwsze 500 i liczba pozostałych.
    #[test]
    fn raport_z_wieloma_duplikatami() {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let duplicates = (1..=1200).map(|n| duplicate(n, true, DuplicateOf::Record(1))).collect();
        let lines = report_lines(&ImportSummary { records: 1200, duplicates, ..Default::default() });
        assert!(lines.contains(&tr!("adif-report-duplicates", count = 1200)), "{:?}", &lines[..5]);
        let shown: Vec<_> = lines.iter().filter(|l| l.starts_with("  rekord ")).collect();
        assert_eq!(shown.len(), 500);
        assert!(shown[499].starts_with("  rekord 500:"));
        assert!(lines.contains(&"… i 700 więcej".to_owned()));
    }
}
