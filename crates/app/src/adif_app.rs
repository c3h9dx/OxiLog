//! Import i eksport ADIF w aplikacji (add-adif-exchange D5): stan okien, raport i zakres eksportu.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use oxilog_core::ImportProfile;
use oxilog_core::adif::{Adif, ImportSummary, Reject};
use uuid::Uuid;

use crate::i18n::field_label;
use crate::state::OpenLog;

/// Najwięcej rekordów odrzuconych wypisanych w raporcie (reszta jako „i N więcej”).
const REJECTED_SHOWN: usize = 500;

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

/// Wiersze raportu importu.
pub fn report_lines(r: &ImportSummary) -> Vec<String> {
    let mut lines = vec![
        tr!("adif-report-records", count = r.records),
        tr!("adif-report-imported", count = r.imported),
        tr!("adif-report-duplicates", count = r.duplicates),
        tr!("adif-report-rejected", count = r.rejected.len()),
    ];
    if r.profiles_created > 0 {
        lines.push(tr!("adif-report-profiles-created", count = r.profiles_created));
    }
    if !r.warnings.is_empty() {
        lines.push(tr!("adif-report-overrides", count = r.warnings.len()));
    }
    lines.extend(r.rejected.iter().take(REJECTED_SHOWN).map(|(n, why)| format!("  {}", tr!("adif-report-rejected-line", number = *n, reason = reject_reason(*why)))));
    if r.rejected.len() > REJECTED_SHOWN {
        lines.push(tr!("report-qsl-more", count = r.rejected.len() - REJECTED_SHOWN));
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
/// zapisanej różnicy od wskazanego profilu i podsumowanie INFO z trybem.
pub fn log_import(r: &ImportSummary) {
    for warning in &r.warnings {
        crate::applog::warn("adif", warning.clone());
    }
    let mode = if r.auto { "auto" } else { "profile" };
    crate::applog::info(
        "adif",
        format!("ADIF import completed: mode={mode}, imported={}, profiles_created={}", r.imported, r.profiles_created),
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
}
