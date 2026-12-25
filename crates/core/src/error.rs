//! Błędy rdzenia.
//!
//! Rdzeń nie zawiera tekstów dla użytkownika (design.md D5 zmiany `add-workspace`):
//! błąd niesie rodzaj i identyfikator pola, a komunikat składa aplikacja z tłumaczeń.
//! `Display` jest po angielsku i służy tylko do logów diagnostycznych.

use std::path::PathBuf;

/// Wynik operacji rdzenia.
pub type Result<T> = std::result::Result<T, Error>;

/// Rodzaj błędu walidacji pola.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalid {
    /// Pole jest wymagane, a jest puste.
    Required,
    /// Liczba musi być większa od zera.
    NotPositive,
    /// Liczba nie może być ujemna.
    Negative,
    /// Pole własnej stacji pochodzi z Profilu QSO powiązanego z łącznością i nie może być
    /// zmienione w pojedynczym QSO (enforce-qso-profile-fields).
    ProtectedByProfile,
    /// Wartość nie jest lokatorem Maidenhead o długości 2, 4, 6 albo 8 znaków.
    NotAGrid,
    /// Lista graniczna nie ma dwóch pól o wspólnej krawędzi ani czterech o wspólnym narożniku.
    NotAGridList,
    /// Lista graniczna nie zawiera pola lokatora tej samej stacji.
    GridNotInList,
    /// Częstotliwość odbioru leży w innym paśmie niż podane pasmo odbioru.
    OutsideBand,
    /// Częstotliwość nadawania leży w innym paśmie niż podane pasmo.
    OutsideTxBand,
    /// Tekst nie jest pasmem ADIF.
    UnknownBand,
    /// Czas nie jest poprawnym czasem UTC w formacie `YYYY-MM-DDTHH:MM:SSZ`.
    NotAUtcTime,
    /// Czas nowego QSO jest późniejszy niż bieżący (add-manual-qso-time D2).
    InFuture,
    /// Referencja programu dyplomowego (SOTA, POTA, WWFF, IOTA) w niepoprawnym formacie.
    NotAReference,
    /// Liczba albo kod spoza dozwolonego zakresu (numer DXCC, strefa, kontynent).
    OutOfRange,
    /// Data nie jest poprawną datą w formacie `YYYYMMDD`.
    NotADate,
}

/// Identyfikatory pól spoza listy pól stacji, używane w [`Error::Validation`].
/// Pola stacji mają za identyfikator nazwę kolumny (`station_call`, `my_grid`, …).
pub mod field {
    pub const STX: &str = "stx";
    pub const SRX: &str = "srx";
    pub const PROFILE_NAME: &str = "profile_name";
    pub const CALL: &str = "call";
    pub const FREQ: &str = "freq_hz";
    pub const BAND: &str = "band";
    pub const BAND_OR_FREQ: &str = "band_or_freq";
    pub const MODE: &str = "mode";
    /// Lokator korespondenta (kolumna `qso.grid`).
    pub const GRID: &str = "grid";
    /// Imię korespondenta (kolumna `qso.name`, ADIF `NAME`).
    pub const NAME: &str = "name";
    /// QTH korespondenta (kolumna `qso.qth`, ADIF `QTH`).
    pub const QTH: &str = "qth";
    /// Komentarz do QSO (kolumna `qso.comment`, ADIF `COMMENT`).
    pub const COMMENT: &str = "comment";
    /// Moc nadawania w watach (kolumna `qso.tx_pwr`, ADIF `TX_PWR`).
    pub const TX_PWR: &str = "tx_pwr";
    /// Propagacja, satelita, odbiór i lokatory graniczne (add-vucc-award D3).
    pub const PROP_MODE: &str = "prop_mode";
    pub const SAT_NAME: &str = "sat_name";
    pub const BAND_RX: &str = "band_rx";
    pub const FREQ_RX: &str = "freq_rx";
    pub const VUCC_GRIDS: &str = "vucc_grids";
    /// Referencje korespondenta (kolumny `qso.sota_ref`, `qso.pota_ref`, `qso.wwff_ref`, `qso.iota`).
    pub const SOTA_REF: &str = "sota_ref";
    pub const POTA_REF: &str = "pota_ref";
    pub const WWFF_REF: &str = "wwff_ref";
    pub const IOTA: &str = "iota";
    /// Czas QSO (kolumna `qso.qso_time`).
    pub const QSO_TIME: &str = "qso_time";
    /// Kraj DXCC i strefy korespondenta (add-dxcc D3).
    pub const DXCC: &str = "dxcc";
    pub const CONT: &str = "cont";
    pub const CQZ: &str = "cqz";
    pub const ITUZ: &str = "ituz";
    /// Daty otrzymania potwierdzeń.
    pub const LOTW_QSLRDATE: &str = "lotw_qslrdate";
    pub const EQSL_QSLRDATE: &str = "eqsl_qslrdate";
    pub const QSLRDATE: &str = "qslrdate";
    /// Data wysłania własnej karty QSL.
    pub const QSLSDATE: &str = "qslsdate";
    pub const LOTW_QSLSDATE: &str = "lotw_qslsdate";
    pub const EQSL_QSLSDATE: &str = "eqsl_qslsdate";
    pub const CLUBLOG_QSO_UPLOAD_DATE: &str = "clublog_qso_upload_date";
}

/// Błąd operacji rdzenia.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Schemat logu jest nowszy niż ten, który zna program (design.md, D8).
    #[error("log schema version {found} is newer than supported version {known}")]
    SchemaTooNew { found: i64, known: i64 },

    /// Plik bazy nie jest logiem tego programu.
    #[error("file is not a log of this program")]
    NotALog,

    #[error("file {0} already exists")]
    LogExists(PathBuf),

    #[error("log file {0} not found")]
    LogNotFound(PathBuf),

    /// Brak wymaganego albo niepoprawne pole; `field` to nazwa kolumny pola stacji
    /// albo identyfikator z [`field`].
    #[error("field {field}: {kind:?}")]
    Validation { field: &'static str, kind: Invalid },

    #[error("unknown station field: {0}")]
    UnknownField(String),

    /// Niepoprawny typ wartości pola stacji o podanej kolumnie.
    #[error("wrong value type for field {0}")]
    WrongType(&'static str),

    /// Plik do importu nie jest plikiem ADIF (add-dxcc D5).
    #[error("file is not an ADIF file")]
    NotAdif,

    /// Plik nie jest plikiem próśb o karty z Club Log (add-clublog-oqrs-bureau D1).
    #[error("file has no QSL card requests from Club Log")]
    NotCardRequests,

    /// Nagłówek pliku próśb nie podaje znaku stacji.
    #[error("QSL card request file does not name the station callsign")]
    NoRequestStation,

    #[error("QSO profile not found")]
    ProfileNotFound,

    /// Import Auto: rekordy (numery od 1, co najmniej jeden) bez STATION_CALLSIGN; cały plik jest odrzucany
    /// (enforce-qso-profile-fields).
    #[error("ADIF records without STATION_CALLSIGN: {records:?}")]
    MissingStationCall { records: Vec<usize> },

    #[error("QSO not found")]
    QsoNotFound,

    #[error("QSO profile is locked")]
    ProfileLocked,

    /// Operacja zmieni `affected` QSO i wymaga potwierdzenia użytkownika.
    /// Ponów ją z [`crate::Confirm::Yes`] i tą samą liczbą.
    #[error("change affects {affected} QSOs and needs confirmation")]
    NeedsConfirmation { affected: u64 },

    #[error("no active QSO profile")]
    NoActiveProfile,

    #[error("operator not chosen")]
    OperatorNotChosen,

    #[error("operator is required in multi-op mode")]
    OperatorRequired,

    #[error("no log is open")]
    NoLogOpen,

    /// Polecenie dotyczyło logu, który został w międzyczasie zamknięty albo zmieniony.
    #[error("the target log is no longer open")]
    LogChanged,

    #[error("corrupt log data: {0}")]
    Corrupt(String),

    /// Dane logu slave albo wysłane profile są niepoprawne lub niespójne (add-log-sync-import D2).
    #[error("invalid sync data: {0}")]
    SyncInvalidData(String),

    /// Profile o tych samych identyfikatorach mają na slave inne dane (add-log-sync-import D7).
    #[error("{} QSO profile(s) differ on the receiving log", .0.len())]
    SyncProfilesDiffer(Vec<crate::sync::ProfileDiff>),

    /// Błąd odczytu albo zapisu pliku (eksport ADIF).
    #[error("file error: {0}")]
    Io(#[from] std::io::Error),

    /// Brak połączenia z serwerem logu albo jego utrata (add-postgres-backend D6).
    #[error("no connection to the database: {0}")]
    ConnectionLost(String),

    /// Działanie wymaga serwera, a log PostgreSQL działa z lokalnej kopii (add-postgres-sync D5).
    #[error("not available offline")]
    Offline,

    /// QSO z bufora mogło już dotrzeć na serwer, więc nie można go zmienić przed powrotem
    /// połączenia.
    #[error("the QSO may have already reached the server")]
    QsoUncertain,

    /// Pod adresem otwartego logu jest teraz inny log.
    #[error("the database contains a different log")]
    OtherLog,

    /// Plik jest lokalną kopią logu PostgreSQL, a nie logiem.
    #[error("file is a local copy of a PostgreSQL log")]
    LocalCopy,

    #[error("the server rejected the user or password: {0}")]
    LoginRejected(String),

    #[error("database not found: {0}")]
    NoDatabase(String),

    /// Serwer nie szyfruje albo jego certyfikat jest niezaufany.
    #[error("encrypted connection failed: {0}")]
    Tls(String),

    #[error("no permission in the database: {0}")]
    NoPermission(String),

    /// Inna kopia programu blokuje tabelę dłużej, niż wynosi limit; nic nie zostało zapisane.
    #[error("the database is busy with another operation")]
    DatabaseBusy,

    #[error("the database already contains a log")]
    LogInDatabase,

    #[error("the database is empty")]
    EmptyDatabase,

    #[error("the database contains tables that are not an OxiLog log")]
    ForeignDatabase,

    /// Błąd bazy danych.
    #[error("database error: {0}")]
    Db(#[from] sqlx::Error),
}
