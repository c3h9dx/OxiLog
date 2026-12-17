//! Błędy rdzenia. Komunikaty są gotowe do pokazania użytkownikowi.

use std::path::PathBuf;

/// Wynik operacji rdzenia.
pub type Result<T> = std::result::Result<T, Error>;

/// Błąd operacji rdzenia.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Schemat logu jest nowszy niż ten, który zna program (design.md, D8).
    #[error(
        "Log ma nowszą wersję schematu ({found}) niż obsługiwana przez program ({known}). \
         Zaktualizuj program, żeby pracować na tym logu."
    )]
    SchemaTooNew { found: i64, known: i64 },

    /// Plik bazy nie jest logiem tego programu.
    #[error("Plik nie jest logiem tego programu.")]
    NotALog,

    #[error("Plik {0} już istnieje. Wybierz inną nazwę nowego logu.")]
    LogExists(PathBuf),

    #[error("Nie znaleziono pliku logu {0}.")]
    LogNotFound(PathBuf),

    /// Brak wymaganego albo niepoprawne pole; `field` to nazwa pola w interfejsie.
    #[error("Pole „{field}”: {message}")]
    Validation { field: &'static str, message: &'static str },

    #[error("Nieznane pole stacji: {0}")]
    UnknownField(String),

    #[error("Niepoprawny typ wartości pola „{0}”.")]
    WrongType(&'static str),

    #[error("Nie znaleziono Profilu QSO.")]
    ProfileNotFound,

    #[error("Nie znaleziono QSO.")]
    QsoNotFound,

    #[error("Profil QSO jest zablokowany. Zdejmij blokadę, żeby go zmienić albo usunąć.")]
    ProfileLocked,

    /// Operacja zmieni `affected` QSO i wymaga potwierdzenia użytkownika.
    /// Ponów ją z [`crate::Confirm::Yes`] i tą samą liczbą.
    #[error("Zmiana dotyczy {affected} QSO i wymaga potwierdzenia.")]
    NeedsConfirmation { affected: u64 },

    #[error("Wybierz aktywny Profil QSO przed zapisem QSO.")]
    NoActiveProfile,

    #[error("Wybierz operatora przed zapisem QSO.")]
    OperatorNotChosen,

    #[error("Przy włączonej opcji multi-op operator jest wymagany.")]
    OperatorRequired,

    #[error("Żaden log nie jest otwarty.")]
    NoLogOpen,

    #[error("Uszkodzone dane w logu: {0}")]
    Corrupt(String),

    /// Błąd bazy danych.
    #[error("Błąd bazy danych: {0}")]
    Db(#[from] sqlx::Error),
}
