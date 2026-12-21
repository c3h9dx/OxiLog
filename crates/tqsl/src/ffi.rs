//! tqsllib zainstalowanego TQSL ładowana w czasie działania (macOS, Linux; add-lotw-sync D1).
//!
//! Wszystkie wywołania idą z jednego wątku roboczego (`worker`), bo tqsllib trzyma stan
//! globalny (`tQSL_Error`, wybrany katalog, baza duplikatów) i nie jest bezpieczna wątkowo.

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::Path;
use std::ptr;

use libloading::Library;

use crate::engine::{Engine, LibError, Step};

type Handle = *mut c_void;

#[repr(C)]
#[derive(Default)]
struct TqslDate {
    year: c_int,
    month: c_int,
    day: c_int,
}

/// Kody `tQSL_Error` używane przez OxiLog (`tqslerrno.h`).
pub mod code {
    pub const SIGNINIT: i32 = 23;
    pub const PASSWORD: i32 = 24;
    pub const OPERATOR_ABORT: i32 = 19;
    pub const NAME_NOT_FOUND: i32 = 27;
    pub const CERT_DATE_MISMATCH: i32 = 29;
    pub const CERT_NOT_FOUND: i32 = 33;
    pub const DUPLICATE_QSO: i32 = 37;
    pub const LOCATION_NOT_FOUND: i32 = 39;
    pub const CERT_MISMATCH: i32 = 45;
    pub const LOCATION_MISMATCH: i32 = 46;
    pub const NEW_UPLOAD_DB: i32 = 47;
}

/// `TQSL_LOC_REPORT`: pola `MY_…` niezgodne z lokalizacją są błędem, a nie zmianą lokalizacji.
const LOC_REPORT: c_int = 1;

type PwCallback = unsafe extern "C" fn(*mut c_char, c_int, *mut c_void) -> c_int;

macro_rules! api {
    ($($name:ident: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        #[allow(non_snake_case)]
        struct Api { $($name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)* }
        impl Api {
            unsafe fn load(lib: &Library) -> Result<Api, String> {
                Ok(Api { $($name: unsafe {
                    *lib.get(concat!(stringify!($name), "\0").as_bytes())
                        .map_err(|e| format!("{}: {e}", stringify!($name)))?
                },)* })
            }
        }
    };
}

api! {
    tqsl_init: fn() -> c_int;
    tqsl_getErrorString: fn() -> *const c_char;
    tqsl_getVersion: fn(*mut c_int, *mut c_int, *mut c_int) -> c_int;
    tqsl_getStationLocation: fn(*mut Handle, *const c_char) -> c_int;
    tqsl_endStationLocationCapture: fn(*mut Handle) -> c_int;
    tqsl_getLocationCallSign: fn(Handle, *mut c_char, c_int) -> c_int;
    tqsl_getLocationDXCCEntity: fn(Handle, *mut c_int) -> c_int;
    tqsl_selectCertificates: fn(*mut *mut Handle, *mut c_int, *const c_char, c_int, *const TqslDate, *const c_void, c_int) -> c_int;
    tqsl_freeCertificateList: fn(*mut Handle, c_int);
    tqsl_beginADIFConverter: fn(*mut Handle, *const c_char, *mut Handle, c_int, Handle) -> c_int;
    tqsl_setConverterAllowDuplicates: fn(Handle, c_int) -> c_int;
    tqsl_setConverterAppName: fn(Handle, *const c_char) -> c_int;
    tqsl_setConverterQTHDetails: fn(Handle, c_int) -> c_int;
    tqsl_getConverterGABBI: fn(Handle) -> *const c_char;
    tqsl_getConverterLine: fn(Handle, *mut c_int) -> c_int;
    tqsl_getConverterCert: fn(Handle, *mut Handle) -> c_int;
    tqsl_beginSigning: fn(Handle, *mut c_char, Option<PwCallback>, *mut c_void) -> c_int;
    tqsl_converterCommit: fn(Handle) -> c_int;
    tqsl_converterRollBack: fn(Handle) -> c_int;
    tqsl_endConverter: fn(*mut Handle) -> c_int;
}

/// Załadowana tqsllib z otwartą (albo nie) konwersją jednego pliku ADIF.
pub struct TqslLib {
    api: Api,
    error: *mut c_int,
    loc: Handle,
    certs: *mut Handle,
    ncerts: c_int,
    conv: Handle,
    /// Hasło klucza na czas `begin_signing`; wskaźnik trafia do wywołania zwrotnego.
    password: Option<CString>,
    version: String,
    _lib: Library,
}

// Obiekt żyje i jest używany wyłącznie w wątku roboczym, do którego się go przenosi.
unsafe impl Send for TqslLib {}

impl TqslLib {
    /// Ładuje bibliotekę, wywołuje `tqsl_init` i odczytuje wersję.
    pub fn open(path: &Path) -> Result<TqslLib, String> {
        // SAFETY: biblioteka z zainstalowanego TQSL; ładowanie uruchamia jej inicjalizatory.
        let lib = unsafe { Library::new(path) }.map_err(|e| e.to_string())?;
        let api = unsafe { Api::load(&lib) }?;
        let error = unsafe { lib.get::<*mut c_int>(b"tQSL_Error\0") }.map_err(|e| format!("tQSL_Error: {e}"))?;
        let error = *error;
        let mut lib = TqslLib {
            api,
            error,
            loc: ptr::null_mut(),
            certs: ptr::null_mut(),
            ncerts: 0,
            conv: ptr::null_mut(),
            password: None,
            version: String::new(),
            _lib: lib,
        };
        if unsafe { (lib.api.tqsl_init)() } != 0 {
            return Err(lib.last_error(None).message);
        }
        let (mut a, mut b, mut c) = (0, 0, 0);
        unsafe { (lib.api.tqsl_getVersion)(&mut a, &mut b, &mut c) };
        // tqsllib 2.5 nie wypełnia trzeciej części (Ubuntu 22.04: „2.5.0” przy TQSL 2.5.9).
        lib.version = if c > 0 { format!("{a}.{b}.{c}") } else { format!("{a}.{b}") };
        Ok(lib)
    }

    /// Kod i opis ostatniego błędu. Kod trzeba odczytać przed `tqsl_getErrorString`, która go
    /// zeruje (spike, `docs/lotw-tqsllib.md`).
    fn last_error(&self, line: Option<u32>) -> LibError {
        let code = unsafe { *self.error };
        self.error_with(code, line)
    }

    /// Błąd o kodzie odczytanym wcześniej: inne wywołania tqsllib (np. `tqsl_getConverterLine`)
    /// mogą zerować `tQSL_Error`.
    fn error_with(&self, code: i32, line: Option<u32>) -> LibError {
        let text = unsafe { (self.api.tqsl_getErrorString)() };
        let message = if text.is_null() {
            format!("tqsllib error {code}")
        } else {
            unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned()
        };
        LibError { code, message, line }
    }

    fn line(&self) -> Option<u32> {
        let mut line = 0;
        (unsafe { (self.api.tqsl_getConverterLine)(self.conv, &mut line) } == 0 && line > 0).then_some(line as u32)
    }
}

/// Wywołanie zwrotne hasła klucza: kopiuje hasło z `user` albo, gdy go nie ma, przerywa
/// (tqsllib nie pyta wtedy o nie interaktywnie).
unsafe extern "C" fn password_cb(buf: *mut c_char, size: c_int, user: *mut c_void) -> c_int {
    if user.is_null() || buf.is_null() || size <= 0 {
        return 1;
    }
    let pw = unsafe { CStr::from_ptr(user as *const c_char) }.to_bytes();
    if pw.len() + 1 > size as usize {
        return 1;
    }
    unsafe {
        ptr::copy_nonoverlapping(pw.as_ptr() as *const c_char, buf, pw.len());
        *buf.add(pw.len()) = 0;
    }
    0
}

impl Engine for TqslLib {
    fn version(&self) -> String {
        self.version.clone()
    }

    fn begin(&mut self, location: &str, adif: &Path) -> Result<(), LibError> {
        self.end();
        let name = CString::new(location).map_err(|_| arg_error("location name contains NUL"))?;
        let file = CString::new(adif.to_string_lossy().as_bytes()).map_err(|_| arg_error("path contains NUL"))?;
        unsafe {
            if (self.api.tqsl_getStationLocation)(&mut self.loc, name.as_ptr()) != 0 {
                self.loc = ptr::null_mut();
                return Err(self.last_error(None));
            }
            let mut call = [0 as c_char; 64];
            let mut dxcc = 0;
            if (self.api.tqsl_getLocationCallSign)(self.loc, call.as_mut_ptr(), call.len() as c_int) != 0
                || (self.api.tqsl_getLocationDXCCEntity)(self.loc, &mut dxcc) != 0
            {
                return Err(self.last_error(None));
            }
            if (self.api.tqsl_selectCertificates)(&mut self.certs, &mut self.ncerts, call.as_ptr(), dxcc, ptr::null(), ptr::null(), 0) != 0 {
                self.certs = ptr::null_mut();
                self.ncerts = 0;
                return Err(self.last_error(None));
            }
            if self.ncerts < 1 {
                let call = CStr::from_ptr(call.as_ptr()).to_string_lossy();
                return Err(LibError { code: code::CERT_NOT_FOUND, message: format!("no certificate for {call}"), line: None });
            }
            if (self.api.tqsl_beginADIFConverter)(&mut self.conv, file.as_ptr(), self.certs, self.ncerts, self.loc) != 0 {
                self.conv = ptr::null_mut();
                return Err(self.last_error(None));
            }
            (self.api.tqsl_setConverterAllowDuplicates)(self.conv, 0);
            (self.api.tqsl_setConverterAppName)(self.conv, c"OxiLog".as_ptr());
            // Bez tego konwerter działa w trybie „aktualizuj” i po polach `MY_…` z QSO zmienia
            // dane lokalizacji zamiast zgłosić niezgodność (add-lotw-sync D2).
            (self.api.tqsl_setConverterQTHDetails)(self.conv, LOC_REPORT);
        }
        Ok(())
    }

    fn next(&mut self) -> Step {
        let gabbi = unsafe { (self.api.tqsl_getConverterGABBI)(self.conv) };
        if !gabbi.is_null() {
            let text = unsafe { CStr::from_ptr(gabbi) }.to_string_lossy().into_owned();
            return Step::Record { gabbi: text, line: self.line() };
        }
        let err = unsafe { *self.error };
        match err {
            0 => Step::End,
            code::SIGNINIT => Step::NeedSigning,
            code::DUPLICATE_QSO => Step::Duplicate { line: self.line() },
            _ => {
                // Opis przed numerem wiersza: oba wywołania mogą zmienić `tQSL_Error`.
                let mut e = self.error_with(err, None);
                e.line = self.line();
                Step::Error(e)
            }
        }
    }

    fn begin_signing(&mut self, password: Option<&str>) -> Result<(), LibError> {
        self.password = match password.filter(|p| !p.is_empty()) {
            Some(p) => Some(CString::new(p).map_err(|_| arg_error("password contains NUL"))?),
            None => None,
        };
        let user = self.password.as_ref().map_or(ptr::null_mut(), |p| p.as_ptr() as *mut c_void);
        let mut cert: Handle = ptr::null_mut();
        let failed = unsafe {
            (self.api.tqsl_getConverterCert)(self.conv, &mut cert) != 0
                || (self.api.tqsl_beginSigning)(cert, ptr::null_mut(), Some(password_cb), user) != 0
        };
        let result = if failed { Err(self.last_error(None)) } else { Ok(()) };
        self.password = None;
        result
    }

    fn commit(&mut self) -> Result<(), LibError> {
        if self.conv.is_null() || unsafe { (self.api.tqsl_converterCommit)(self.conv) } == 0 {
            Ok(())
        } else {
            Err(self.last_error(None))
        }
    }

    fn rollback(&mut self) -> Result<(), LibError> {
        if self.conv.is_null() || unsafe { (self.api.tqsl_converterRollBack)(self.conv) } == 0 {
            Ok(())
        } else {
            Err(self.last_error(None))
        }
    }

    fn end(&mut self) {
        unsafe {
            if !self.conv.is_null() {
                (self.api.tqsl_endConverter)(&mut self.conv);
                self.conv = ptr::null_mut();
            }
            if !self.certs.is_null() {
                (self.api.tqsl_freeCertificateList)(self.certs, self.ncerts);
                self.certs = ptr::null_mut();
                self.ncerts = 0;
            }
            if !self.loc.is_null() {
                (self.api.tqsl_endStationLocationCapture)(&mut self.loc);
                self.loc = ptr::null_mut();
            }
        }
    }
}

impl Drop for TqslLib {
    fn drop(&mut self) {
        let _ = self.rollback();
        self.end();
    }
}

fn arg_error(message: &str) -> LibError {
    LibError { code: 18, message: message.to_string(), line: None }
}
