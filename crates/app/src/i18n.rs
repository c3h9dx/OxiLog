//! Tłumaczenia interfejsu (Fluent), design.md D5 zmiany `add-workspace`.
//!
//! Pliki `.ftl` są wbudowane w program. Gdy w wybranym języku brakuje klucza,
//! używana jest wersja angielska; gdy brakuje go także tam, pokazujemy sam klucz,
//! nigdy pusty tekst.

use std::cell::RefCell;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
pub use fluent_bundle::FluentValue;
use oxilog_core::{Backend, Error, Invalid};
use serde::{Deserialize, Serialize};
use unic_langid::LanguageIdentifier;


/// Tekst interfejsu: `tr!("klucz")` albo `tr!("klucz", name = wartość, ...)`.
macro_rules! tr {
    ($key:expr) => {
        $crate::i18n::tr($key)
    };
    ($key:expr, $($name:ident = $val:expr),+ $(,)?) => {
        $crate::i18n::tr_args($key, &[$((stringify!($name), $crate::i18n::FluentValue::from($val))),+])
    };
}

const EN_FTL: &str = include_str!("../locales/en.ftl");
const PL_FTL: &str = include_str!("../locales/pl.ftl");

/// Język interfejsu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Lang {
    #[serde(rename = "pl")]
    Pl,
    #[serde(rename = "en")]
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::Pl, Lang::En];

    pub fn code(self) -> &'static str {
        match self {
            Lang::Pl => "pl",
            Lang::En => "en",
        }
    }

    /// Nazwa języka w nim samym (do listy wyboru w Ustawieniach).
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::Pl => "Polski",
            Lang::En => "English",
        }
    }

    fn source(self) -> &'static str {
        match self {
            Lang::Pl => PL_FTL,
            Lang::En => EN_FTL,
        }
    }

    /// Język z kodu BCP 47 (`pl-PL`, `en_US`), jeśli program go obsługuje.
    pub fn from_locale(locale: &str) -> Option<Lang> {
        let primary = locale.split(['-', '_']).next()?.to_ascii_lowercase();
        Lang::ALL.into_iter().find(|l| l.code() == primary)
    }

    /// Język systemu, a gdy program go nie obsługuje: angielski.
    pub fn system() -> Lang {
        sys_locale::get_locales()
            .find_map(|l| Lang::from_locale(&l))
            .unwrap_or(Lang::En)
    }
}

type Bundle = FluentBundle<FluentResource>;

fn bundle(lang_code: &str, source: &str) -> Bundle {
    let id: LanguageIdentifier = lang_code.parse().expect("poprawny kod języka");
    let resource = FluentResource::try_new(source.to_owned()).unwrap_or_else(|(res, errors)| {
        debug_assert!(errors.is_empty(), "błędy w pliku {lang_code}.ftl: {errors:?}");
        res
    });
    let mut bundle = FluentBundle::new(vec![id]);
    // Bez znaków izolujących Unicode wokół argumentów (egui je rysuje).
    bundle.set_use_isolating(false);
    bundle
        .add_resource(resource)
        .expect("klucze w pliku tłumaczeń bez powtórzeń");
    bundle
}

/// Teksty w wybranym języku z zastępowaniem brakujących wersją angielską.
pub struct Localizer {
    lang: Lang,
    primary: Option<Bundle>,
    fallback: Bundle,
}

impl Localizer {
    pub fn new(lang: Lang) -> Self {
        Self::from_sources(lang, lang.source(), EN_FTL)
    }

    /// `primary` jest pomijany dla angielskiego (sam jest zastępstwem).
    fn from_sources(lang: Lang, primary: &str, fallback: &str) -> Self {
        Self {
            lang,
            primary: (lang != Lang::En).then(|| bundle(lang.code(), primary)),
            fallback: bundle(Lang::En.code(), fallback),
        }
    }

    pub fn lang(&self) -> Lang {
        self.lang
    }

    pub fn format(&self, key: &str, args: Option<&FluentArgs>) -> String {
        for bundle in self.primary.iter().chain(std::iter::once(&self.fallback)) {
            if let Some(pattern) = bundle.get_message(key).and_then(|m| m.value()) {
                let mut errors = Vec::new();
                let text = bundle.format_pattern(pattern, args, &mut errors);
                debug_assert!(errors.is_empty(), "błąd tłumaczenia {key}: {errors:?}");
                return text.into_owned();
            }
        }
        key.to_owned()
    }
}

thread_local! {
    static CURRENT: RefCell<Localizer> = RefCell::new(Localizer::new(Lang::En));
}

/// Zmienia język interfejsu (działa od następnej klatki).
pub fn set_lang(lang: Lang) {
    CURRENT.with(|c| {
        if c.borrow().lang() != lang {
            *c.borrow_mut() = Localizer::new(lang);
        }
    });
}

pub fn lang() -> Lang {
    CURRENT.with(|c| c.borrow().lang())
}

/// Tekst interfejsu dla klucza.
pub fn tr(key: &str) -> String {
    CURRENT.with(|c| c.borrow().format(key, None))
}

/// Tekst interfejsu z argumentami, np. `tr_args("qso-count", &[("count", 5.into())])`.
pub fn tr_args(key: &str, args: &[(&str, FluentValue<'_>)]) -> String {
    let mut fluent_args = FluentArgs::new();
    for (name, value) in args {
        fluent_args.set(*name, value.clone());
    }
    CURRENT.with(|c| c.borrow().format(key, Some(&fluent_args)))
}

/// Nazwa pola w interfejsie: kolumna pola stacji albo identyfikator z `oxilog_core::field`.
pub fn field_label(column: &str) -> String {
    tr(&format!("field-{column}"))
}

pub fn backend_label(backend: Backend) -> String {
    match backend {
        Backend::Sqlite => tr("backend-sqlite"),
        Backend::Postgres => tr("backend-postgres"),
    }
}

/// Komunikat błędu rdzenia dla użytkownika.
pub fn core_error(err: &Error) -> String {
    match err {
        Error::SchemaTooNew { found, known } => tr!("error-schema-too-new", found = *found, known = *known),
        Error::NotALog => tr("error-not-a-log"),
        Error::LogExists(p) => tr!("error-log-exists", path = p.display().to_string()),
        Error::LogNotFound(p) => tr!("error-log-not-found", path = p.display().to_string()),
        Error::Validation { field, kind } => {
            let key = match kind {
                Invalid::Required => "error-required",
                Invalid::NotPositive => "error-not-positive",
                Invalid::Negative => "error-negative",
                Invalid::ProtectedByProfile => "error-protected-by-profile",
                Invalid::NotAGrid => "error-not-a-grid",
                Invalid::NotAGridList => "error-not-a-grid-list",
                Invalid::GridNotInList => "error-grid-not-in-list",
                Invalid::OutsideBand => "error-outside-band",
                Invalid::OutsideTxBand => "error-outside-tx-band",
                Invalid::UnknownBand => "error-unknown-band",
                Invalid::NotAUtcTime => "error-not-a-utc-time",
                Invalid::InFuture => "error-in-future",
                Invalid::OutOfRange => "error-out-of-range",
                Invalid::NotADate => "error-not-a-date",
                Invalid::NotAReference => {
                    let example = crate::state::RefKind::ALL.into_iter().find(|k| k.column() == *field).map_or("", |k| k.example());
                    return tr!("error-not-a-reference", field = field_label(field), example = example);
                }
            };
            tr!(key, field = field_label(field))
        }
        Error::UnknownField(c) => tr!("error-unknown-field", field = c.as_str()),
        Error::WrongType(c) => tr!("error-wrong-type", field = field_label(c)),
        Error::NotAdif => tr("error-not-adif"),
        Error::NotCardRequests => tr("error-not-card-requests"),
        Error::NoRequestStation => tr("error-no-request-station"),
        Error::MissingStationCall { records } => {
            tr!("error-missing-station-call", count = records.len(), first = records.first().copied().unwrap_or_default())
        }
        Error::ProfileNotFound => tr("error-profile-not-found"),
        Error::QsoNotFound => tr("error-qso-not-found"),
        Error::ProfileLocked => tr("error-profile-locked"),
        Error::NeedsConfirmation { affected } => tr!("error-needs-confirmation", count = *affected),
        Error::NoActiveProfile => tr("error-no-active-profile"),
        Error::OperatorNotChosen => tr("error-operator-not-chosen"),
        Error::OperatorRequired => tr("error-operator-required"),
        Error::NoLogOpen => tr("error-no-log-open"),
        Error::LogChanged => tr("error-log-changed"),
        Error::Corrupt(d) => tr!("error-corrupt", detail = d.as_str()),
        Error::SyncInvalidData(d) => tr!("error-sync-invalid-data", detail = d.as_str()),
        Error::SyncProfilesDiffer(p) => {
            tr!("error-sync-profiles-differ", names = p.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", "))
        }
        Error::ConnectionLost(d) => tr!("error-connection-lost", detail = d.as_str()),
        Error::Offline => tr("error-offline"),
        Error::QsoUncertain => tr("error-qso-uncertain"),
        Error::OtherLog => tr("error-other-log"),
        Error::LocalCopy => tr("error-local-copy"),
        Error::LoginRejected(d) => tr!("error-login-rejected", detail = d.as_str()),
        Error::NoDatabase(d) => tr!("error-no-database", detail = d.as_str()),
        Error::Tls(d) => tr!("error-tls", detail = d.as_str()),
        Error::NoPermission(d) => tr!("error-no-permission", detail = d.as_str()),
        Error::DatabaseBusy => tr("error-database-busy"),
        Error::LogInDatabase => tr("error-log-in-database"),
        Error::EmptyDatabase => tr("error-empty-database"),
        Error::ForeignDatabase => tr("error-foreign-database"),
        Error::Io(e) => tr!("error-io", detail = e.to_string()),
        Error::Db(e) => tr!("error-db", detail = e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(l: &Localizer, n: i64) -> String {
        let mut args = FluentArgs::new();
        args.set("count", n);
        l.format("qso-count", Some(&args))
    }


    fn keys(src: &str) -> std::collections::BTreeSet<String> {
        let res = FluentResource::try_new(src.to_owned()).expect("poprawny plik .ftl");
        res.entries()
            .filter_map(|e| match e {
                fluent_syntax::ast::Entry::Message(m) => Some(m.id.name.to_owned()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn oba_jezyki_maja_te_same_klucze() {
        let (en, pl) = (keys(EN_FTL), keys(PL_FTL));
        assert_eq!(en.symmetric_difference(&pl).collect::<Vec<_>>(), Vec::<&String>::new());
    }

    /// Każdy klucz (poza nazwami pól, składanymi w `field_label`) występuje w kodzie jako napis.
    #[test]
    fn brak_nieuzywanych_kluczy() {
        // Klucze nieużywane już przed zmianą `rework-map-window`; zostają do osobnego przeglądu.
        const KNOWN_UNUSED: [&str; 9] = [
            "map-name", "panel-entry", "panel-filters", "panel-menu",
            "panel-qso-list", "panel-start", "panel-status", "panel-workspace", "profiles-active-radio",
        ];
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut code = String::new();
        for entry in std::fs::read_dir(dir).expect("katalog src") {
            let src = std::fs::read_to_string(entry.expect("plik").path()).expect("plik źródłowy");
            // Bez testów, żeby napisy w testach (także lista wyżej) nie liczyły się jako użycie.
            code.push_str(src.split("#[cfg(test)]").next().unwrap_or_default());
        }
        let unused: Vec<String> = keys(EN_FTL)
            .into_iter()
            .filter(|k| !k.starts_with("field-") && !KNOWN_UNUSED.contains(&k.as_str()))
            .filter(|k| !code.contains(&format!("\"{k}\"")))
            .collect();
        assert_eq!(unused, Vec::<String>::new());
    }

    #[test]
    fn kazde_pole_ma_nazwe() {
        let en = keys(EN_FTL);
        let core = [
            oxilog_core::field::PROFILE_NAME,
            oxilog_core::field::CALL,
            oxilog_core::field::FREQ,
            oxilog_core::field::BAND_OR_FREQ,
            oxilog_core::field::MODE,
            oxilog_core::field::TX_PWR,
            oxilog_core::field::DXCC,
            "cnty",
            oxilog_core::field::CONT,
            oxilog_core::field::CQZ,
            oxilog_core::field::ITUZ,
            oxilog_core::field::LOTW_QSLRDATE,
            oxilog_core::field::EQSL_QSLRDATE,
            oxilog_core::field::QSLRDATE,
            oxilog_core::field::PROP_MODE,
            oxilog_core::field::SAT_NAME,
        ];
        for column in oxilog_core::station_fields::STATION_FIELDS.iter().map(|f| f.column).chain(core) {
            assert!(en.contains(&format!("field-{column}")), "brak nazwy pola {column}");
        }
        // trim-station-fields 3.1: pola usunięte z obsługi nie mają nazw.
        for column in ["my_lat", "my_lon", "my_altitude", "my_rig", "my_antenna"] {
            assert!(!en.contains(&format!("field-{column}")), "zbędna nazwa pola {column}");
        }
    }

    /// trim-station-fields 3.1: `MY_SIG` i `MY_SIG_INFO` w obu językach.
    #[test]
    fn nazwy_innego_programu() {
        for (lang, sig, info) in [
            (Lang::Pl, "Inny program lub wydarzenie", "Referencja programu lub wydarzenia"),
            (Lang::En, "Other program or event", "Program or event reference"),
        ] {
            set_lang(lang);
            assert_eq!((field_label("my_sig").as_str(), field_label("my_sig_info").as_str()), (sig, info));
        }
    }

    /// Każdy kod propagacji ADIF ma opis w obu językach (add-vucc-award 2.1).
    #[test]
    fn kazda_propagacja_ma_opis() {
        assert_eq!(crate::ui::PROP_KEYS.map(|(code, _)| code), oxilog_core::band::PROP_MODES);
        let (en, pl) = (keys(EN_FTL), keys(PL_FTL));
        assert!(crate::ui::PROP_KEYS.iter().all(|(_, k)| en.contains(*k) && pl.contains(*k)));
    }

    #[test]
    fn komunikat_bledu_walidacji() {
        let err = Error::Validation { field: oxilog_core::field::CALL, kind: Invalid::Required };
        set_lang(Lang::En);
        assert_eq!(core_error(&err), "Field “Call”: the field is required.");
        set_lang(Lang::Pl);
        assert_eq!(core_error(&err), "Pole „Znak”: pole jest wymagane.");
    }

    #[test]
    fn klucz_w_obu_jezykach() {
        let pl = Localizer::new(Lang::Pl);
        let en = Localizer::new(Lang::En);
        assert_eq!(count(&pl, 1), "1 łączność");
        assert_eq!(count(&en, 1), "1 QSO");
    }

    #[test]
    fn brakujacy_klucz_po_angielsku() {
        let l = Localizer::from_sources(Lang::Pl, "a = Polski A\n", "a = English A\nb = English B\n");
        assert_eq!(l.format("a", None), "Polski A");
        assert_eq!(l.format("b", None), "English B");
        // Brak w obu: klucz zamiast pustego tekstu.
        assert_eq!(l.format("c", None), "c");
    }

    #[test]
    fn polskie_formy_liczby() {
        let pl = Localizer::new(Lang::Pl);
        assert_eq!(count(&pl, 1), "1 łączność");
        assert_eq!(count(&pl, 2), "2 łączności");
        assert_eq!(count(&pl, 5), "5 łączności");
        assert_eq!(count(&pl, 22), "22 łączności");
        let en = Localizer::new(Lang::En);
        assert_eq!(count(&en, 5), "5 QSOs");
    }

    #[test]
    fn about_version_in_both_languages() {
        let version = env!("CARGO_PKG_VERSION");
        for (lang, label) in [(Lang::Pl, "Wersja"), (Lang::En, "Version")] {
            set_lang(lang);
            assert_eq!(tr!("about-version", version = version), format!("{label} {version}"));
        }
    }

    #[test]
    fn pomocnik_tr_z_argumentami() {
        set_lang(Lang::Pl);
        assert_eq!(tr_args("qso-count", &[("count", 2.into())]), "2 łączności");
        set_lang(Lang::En);
        assert_eq!(tr_args("qso-count", &[("count", 2.into())]), "2 QSOs");
        assert_eq!(tr("nie-ma-takiego-klucza"), "nie-ma-takiego-klucza");
    }

    #[test]
    fn jezyk_z_kodu_systemu() {
        assert_eq!(Lang::from_locale("pl-PL"), Some(Lang::Pl));
        assert_eq!(Lang::from_locale("en_US"), Some(Lang::En));
        assert_eq!(Lang::from_locale("de-DE"), None);
    }
}
