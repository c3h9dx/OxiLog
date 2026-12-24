//! Eksport SOTA CSV z menu Dyplomy (add-sota-csv-export): okno zakresu, komunikaty i wpisy
//! w Dzienniku ze źródłem `sota`.

use std::path::Path;

use oxilog_core::LogLocation;
use oxilog_core::sota::SotaExport;

use crate::adif_app::ExportScope;
use crate::applog::Level;

/// Źródło wpisów Dziennika.
pub const SOURCE: &str = "sota";

/// Okno „Eksport SOTA CSV”.
#[derive(Debug, Default)]
pub struct SotaDialog {
    pub scope: ExportScope,
    /// Zapis w tle.
    pub running: bool,
}

/// Domyślna nazwa pliku: `<log>-sota-RRRR-MM-DD.csv`.
pub fn file_name(log: &LogLocation, today_utc: &str) -> String {
    crate::adif_app::default_file_name(log, today_utc, "-sota", "csv")
}

/// Wpisy Dziennika i tekst paska stanu (z flagą ostrzeżenia) po zapisie pliku.
pub fn messages(path: &Path, r: &SotaExport) -> (Vec<(Level, String)>, (String, bool)) {
    let mut entries: Vec<(Level, String)> = r
        .skipped
        .iter()
        .map(|s| (Level::Warn, format!("SOTA export skipped QSO with {} {}: {}", s.call, s.time, s.skip.reason())))
        .collect();
    if r.written == 0 {
        let msg = tr!("sota-none");
        entries.push((Level::Info, msg.clone()));
        return (entries, (msg, false));
    }
    let done = tr!("sota-exported", count = r.written, skipped = r.skipped.len(), path = path.display().to_string());
    entries.push((Level::Info, done.clone()));
    let warnings: Vec<String> =
        r.multi_day.iter().map(|(summit, dates)| tr!("sota-multi-day", summit = summit.as_str(), dates = dates.join(", "))).collect();
    entries.extend(warnings.iter().map(|w| (Level::Warn, w.clone())));
    let warn = !warnings.is_empty();
    let status = std::iter::once(done).chain(warnings).collect::<Vec<_>>().join(" ");
    (entries, (status, warn))
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxilog_core::sota::{Skip, Skipped};

    #[test]
    fn domyslna_nazwa_pliku() {
        assert_eq!(file_name(&LogLocation::File("/x/Wyprawy.oxilog".into()), "2026-12-21T08:00:00Z"), "Wyprawy-sota-2026-12-21.csv");
        assert_eq!(file_name(&LogLocation::Memory, "2026-12-21T08:00:00Z"), "log-sota-2026-12-21.csv");
    }

    #[test]
    fn komunikaty_po_zapisie() {
        crate::i18n::set_lang(crate::i18n::Lang::En);
        let r = SotaExport {
            written: 41,
            skipped: vec![Skipped { call: "DL1ABC".into(), time: "2026-12-20T12:02:00Z".into(), skip: Skip::NoStationCall }],
            multi_day: vec![("SP/BZ-001".into(), vec!["20/12/26".into(), "21/12/26".into()])],
        };
        let (entries, (status, warn)) = messages(Path::new("/x/a.csv"), &r);
        assert_eq!(entries[0], (Level::Warn, "SOTA export skipped QSO with DL1ABC 2026-12-20T12:02:00Z: no station callsign".into()));
        assert_eq!(entries[1].0, Level::Info);
        assert!(entries[1].1.contains("41") && entries[1].1.contains('1'), "{}", entries[1].1);
        assert_eq!(entries[2].0, Level::Warn);
        assert!(entries[2].1.contains("SP/BZ-001") && entries[2].1.contains("20/12/26, 21/12/26"), "{}", entries[2].1);
        assert!(warn && status.starts_with(&entries[1].1) && status.ends_with(&entries[2].1));

        let (entries, (status, warn)) = messages(Path::new("/x/a.csv"), &SotaExport::default());
        assert_eq!(entries, vec![(Level::Info, status.clone())]);
        assert!(!warn);
    }
}
