//! Operacje tqsllib potrzebne do podpisu, za wspólnym interfejsem prawdziwej biblioteki
//! ([`crate::ffi::TqslLib`]) i atrapy do testów ([`crate::fake::FakeEngine`]).

use std::path::Path;

/// Błąd tqsllib: kod `tQSL_Error`, opis z `tqsl_getErrorString` i wiersz pliku ADIF.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibError {
    pub code: i32,
    pub message: String,
    pub line: Option<u32>,
}

/// Wynik jednego kroku konwersji (`tqsl_getConverterGABBI`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// Rekord GABBI: nagłówek (`tCERT`, `tSTATION`) albo podpisane QSO (`tCONTACT`).
    Record { gabbi: String, line: Option<u32> },
    /// QSO już wysłane (baza duplikatów).
    Duplicate { line: Option<u32> },
    /// Trzeba rozpocząć podpis certyfikatem konwertera (`TQSL_SIGNINIT_ERROR`).
    NeedSigning,
    /// Koniec pliku.
    End,
    Error(LibError),
}

pub trait Engine: Send {
    fn version(&self) -> String;
    /// Otwiera lokalizację, wybiera certyfikaty jej znaku i rozpoczyna konwersję pliku ADIF.
    fn begin(&mut self, location: &str, adif: &Path) -> Result<(), LibError>;
    fn next(&mut self) -> Step;
    fn begin_signing(&mut self, password: Option<&str>) -> Result<(), LibError>;
    /// Zapisuje podpisane QSO w bazie duplikatów.
    fn commit(&mut self) -> Result<(), LibError>;
    /// Wycofuje podpisane QSO z bazy duplikatów.
    fn rollback(&mut self) -> Result<(), LibError>;
    /// Kończy konwersję i zwalnia lokalizację i certyfikaty.
    fn end(&mut self);
}
