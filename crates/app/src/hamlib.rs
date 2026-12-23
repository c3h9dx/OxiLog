//! Biblioteka Hamlib ładowana w czasie działania (zmiana `add-hamlib-direct`, design.md D1, D2).
//!
//! Wąska warstwa FFI: tylko wywołania funkcji i pierwsze pole `struct rig_caps` (numer modelu).
//! Program buduje się i działa bez Hamlib; brak biblioteki wyłącza tylko połączenie bezpośrednie.
//!
//! Spike (zadanie 1.1, `spikes/hamlib-dummy/main.c`) na Hamlib 4.7.2 z MacPorts, nagłówki
//! `hamlib/rig.h` i `riglist.h`:
//! - `BUILTINFUNC` = 0, więc `rig_set_freq` i `rig_get_freq` mają trzy argumenty (bez nazwy
//!   funkcji wywołującej); `rig_get_mode(rig, vfo, *rmode_t, *pbwidth_t)`,
//!   `rig_set_mode(rig, vfo, rmode_t, pbwidth_t)`;
//! - typy: `freq_t` = `double`, `rmode_t` = `uint64_t`, `pbwidth_t` = `long`, `vfo_t` =
//!   `unsigned int`, `rig_model_t` = `uint32_t`, `hamlib_token_t` = `long`, `setting_t` =
//!   `uint64_t`, `value_t` = unia 16 bajtów (`int`, `float`, wskaźnik, `{int, wskaźnik}`);
//! - stałe: `RIG_VFO_CURR` = `0x2000_0000` (bit 29), `HAMLIB_CACHE_ALL` = 0,
//!   `RIG_PASSBAND_NOCHANGE` = -1 (szerokość bez zmiany), `RIG_CAPS_MFG_NAME_CPTR` = 1,
//!   `RIG_CAPS_MODEL_NAME_CPTR` = 2, `RIG_LEVEL_KEYSPD` = `1 << 14`, `RIG_DEBUG_NONE` = 0,
//!   `RIG_CONF_END` = 0 (`rig_token_lookup` bez takiego parametru);
//! - `rig_list_foreach(int (*)(const struct rig_caps *, void *), void *)`: wywołanie zwrotne
//!   zwraca 1, żeby iść dalej; `struct rig_caps` zaczyna się od `rig_model_t rig_model`;
//! - `hamlib_version` to tablica `const char[]` („Hamlib 4.7.2”); 312 modeli po
//!   `rig_load_all_backends`; model 1 to „Hamlib Dummy”;
//! - model Dummy: `rig_set_conf(rig_pathname)`, `rig_open`, `rig_set_cache_timeout_ms(rig,
//!   HAMLIB_CACHE_ALL, 0)`, ustawienie i odczyt 14 025 000 Hz i CW zwracają `RIG_OK` (0).
//!
//! Funkcje zwracają 0 (`RIG_OK`) albo kod błędu `-RIG_E*`; każdy kod różny od 0 traktujemy
//! jak błąd.

use std::ffi::{CStr, CString, OsString, c_char, c_int, c_long, c_uint, c_void};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

/// Najstarsza obsługiwana wersja (D1).
pub const MIN_VERSION: (u32, u32) = (4, 5);

const RIG_DEBUG_NONE: c_int = 0;
const RIG_VFO_CURR: c_uint = 1 << 29;
const HAMLIB_CACHE_ALL: c_int = 0;
const RIG_PASSBAND_NOCHANGE: c_long = -1;
const RIG_CAPS_MFG_NAME_CPTR: c_int = 1;
const RIG_CAPS_MODEL_NAME_CPTR: c_int = 2;
const RIG_LEVEL_KEYSPD: u64 = 1 << 14;
const RIG_CONF_END: c_long = 0;

/// `value_t` z `rig.h`; pola poza `i` są tylko dla rozmiaru i wyrównania unii.
#[repr(C)]
#[allow(dead_code)]
#[derive(Clone, Copy)]
union Value {
    i: c_int,
    f: f32,
    s: *const c_char,
    b: Blob,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[allow(dead_code)]
struct Blob {
    l: c_int,
    d: *mut u8,
}

type Handle = *mut c_void;
type ListCb = extern "C" fn(*const c_void, *mut c_void) -> c_int;

/// Funkcje biblioteki (D2); `_lib` trzyma bibliotekę załadowaną, póki są wskaźniki.
pub struct Lib {
    _lib: libloading::Library,
    pub version: String,
    pub path: PathBuf,
    list_foreach: unsafe extern "C" fn(ListCb, *mut c_void) -> c_int,
    caps_cptr: unsafe extern "C" fn(u32, c_int) -> *const c_char,
    init: unsafe extern "C" fn(u32) -> Handle,
    token_lookup: unsafe extern "C" fn(Handle, *const c_char) -> c_long,
    set_conf: unsafe extern "C" fn(Handle, c_long, *const c_char) -> c_int,
    open: unsafe extern "C" fn(Handle) -> c_int,
    set_cache_timeout_ms: unsafe extern "C" fn(Handle, c_int, c_int) -> c_int,
    get_freq: unsafe extern "C" fn(Handle, c_uint, *mut f64) -> c_int,
    set_freq: unsafe extern "C" fn(Handle, c_uint, f64) -> c_int,
    get_mode: unsafe extern "C" fn(Handle, c_uint, *mut u64, *mut c_long) -> c_int,
    set_mode: unsafe extern "C" fn(Handle, c_uint, u64, c_long) -> c_int,
    strrmode: unsafe extern "C" fn(u64) -> *const c_char,
    parse_mode: unsafe extern "C" fn(*const c_char) -> u64,
    send_morse: unsafe extern "C" fn(Handle, c_uint, *const c_char) -> c_int,
    stop_morse: unsafe extern "C" fn(Handle, c_uint) -> c_int,
    set_level: unsafe extern "C" fn(Handle, c_uint, u64, Value) -> c_int,
    close: unsafe extern "C" fn(Handle) -> c_int,
    cleanup: unsafe extern "C" fn(Handle) -> c_int,
}

/// Powód niedostępności połączenia bezpośredniego (D1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unavailable {
    /// Żadna ze ścieżek nie dała biblioteki.
    Missing,
    /// Wersja starsza niż [`MIN_VERSION`].
    TooOld(String),
    /// Biblioteka bez potrzebnej funkcji.
    Symbol(String),
}

impl Unavailable {
    /// Opis dla karty Radio i Dziennika (przetłumaczony).
    pub fn describe(&self) -> String {
        let min = format!("{}.{}", MIN_VERSION.0, MIN_VERSION.1);
        match self {
            Self::Missing => tr!("hamlib-missing"),
            Self::TooOld(v) => tr!("hamlib-too-old", version = v.clone(), min = min),
            Self::Symbol(name) => tr!("hamlib-symbol", name = name.clone()),
        }
    }
}

/// Model radia z listy Hamlib.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    pub number: u32,
    pub mfg: String,
    pub name: String,
}

impl Model {
    /// „producent nazwa (numer)” (D5).
    pub fn label(&self) -> String {
        format!("{} {} ({})", self.mfg, self.name, self.number)
    }
}

/// System, dla którego liczona jest kolejność ścieżek (testy sprawdzają każdy).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Os {
    Mac,
    Windows,
    Linux,
}

pub(crate) const OS: Os = if cfg!(target_os = "macos") {
    Os::Mac
} else if cfg!(windows) {
    Os::Windows
} else {
    Os::Linux
};

/// Ścieżki do sprawdzenia według D1 (add-hamlib-direct) i D3 (add-hamlib-platforms): najpierw
/// biblioteka dołączona do programu, potem systemowa. Zmienna `OXILOG_HAMLIB` wskazuje jedyną
/// ścieżkę: pozwala sprawdzić program bez biblioteki (`OXILOG_HAMLIB=/nie/ma`) na komputerze z Hamlib.
fn candidates(env: Option<OsString>, exe: Option<&Path>) -> Vec<PathBuf> {
    candidates_for(OS, env, exe)
}

fn candidates_for(os: Os, env: Option<OsString>, exe: Option<&Path>) -> Vec<PathBuf> {
    if let Some(path) = env.filter(|p| !p.is_empty()) {
        return vec![PathBuf::from(path)];
    }
    let dir = exe.and_then(Path::parent);
    let mut out = Vec::new();
    match os {
        Os::Mac => {
            out.extend(dir.map(|d| d.join("../Frameworks/libhamlib.4.dylib")));
            for dir in ["/opt/homebrew/lib", "/opt/local/lib", "/usr/local/lib"] {
                out.push(Path::new(dir).join("libhamlib.4.dylib"));
            }
        }
        Os::Windows => {
            out.extend(dir.map(|d| d.join("libhamlib-4.dll")));
            out.push("libhamlib-4.dll".into());
        }
        Os::Linux => {
            // AppImage: program w `usr/bin`, biblioteka w `usr/lib`.
            out.extend(dir.map(|d| d.join("../lib/libhamlib.so.4")));
            out.push("libhamlib.so.4".into());
        }
    }
    out
}

/// „Hamlib 4.7.2” → (4, 7).
fn parse_version(text: &str) -> Option<(u32, u32)> {
    let digits = text.trim_start_matches(|c: char| !c.is_ascii_digit());
    let mut parts = digits.split(|c: char| !c.is_ascii_digit());
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

/// Otwarcie biblioteki. Na Windows pełna ścieżka idzie z `LOAD_WITH_ALTERED_SEARCH_PATH`:
/// DLL, których wymaga Hamlib (`libusb-1.0.dll`, `libwinpthread-1.dll`), system szuka wtedy
/// w jej katalogu, a nie tylko w katalogu programu (np. `OXILOG_HAMLIB` w testach). Sama
/// nazwa idzie zwykłą ścieżką wyszukiwania (dla niej ta flaga nie jest określona).
fn open(path: &Path) -> Result<libloading::Library, libloading::Error> {
    #[cfg(windows)]
    if path.is_absolute() {
        const LOAD_WITH_ALTERED_SEARCH_PATH: u32 = 0x8;
        // SAFETY: jak niżej.
        return unsafe { libloading::os::windows::Library::load_with_flags(path, LOAD_WITH_ALTERED_SEARCH_PATH) }.map(Into::into);
    }
    // SAFETY: inicjalizacja Hamlib nie ma efektów ubocznych poza rejestracją sterowników.
    unsafe { libloading::Library::new(path) }
}

fn load_from(paths: &[PathBuf]) -> Result<Lib, Unavailable> {
    let (lib, path) = paths
        .iter()
        .find_map(|p| open(p).ok().map(|l| (l, p.clone())))
        .ok_or(Unavailable::Missing)?;
    macro_rules! sym {
        ($name:literal) => {
            // SAFETY: typ zgodny z deklaracją w `rig.h` (spike 1.1).
            *unsafe { lib.get($name) }.map_err(|_| {
                Unavailable::Symbol(String::from_utf8_lossy(&$name[..$name.len() - 1]).into_owned())
            })?
        };
    }
    let version_ptr: *const c_char = sym!(b"hamlib_version\0");
    // SAFETY: `hamlib_version` to stała tablica zakończona zerem.
    let version = unsafe { CStr::from_ptr(version_ptr) }.to_string_lossy().into_owned();
    if parse_version(&version).is_none_or(|v| v < MIN_VERSION) {
        return Err(Unavailable::TooOld(version.trim_start_matches("Hamlib ").to_owned()));
    }
    let set_debug: unsafe extern "C" fn(c_int) = sym!(b"rig_set_debug\0");
    let load_all: unsafe extern "C" fn() -> c_int = sym!(b"rig_load_all_backends\0");
    let out = Lib {
        version,
        path,
        list_foreach: sym!(b"rig_list_foreach\0"),
        caps_cptr: sym!(b"rig_get_caps_cptr\0"),
        init: sym!(b"rig_init\0"),
        token_lookup: sym!(b"rig_token_lookup\0"),
        set_conf: sym!(b"rig_set_conf\0"),
        open: sym!(b"rig_open\0"),
        set_cache_timeout_ms: sym!(b"rig_set_cache_timeout_ms\0"),
        get_freq: sym!(b"rig_get_freq\0"),
        set_freq: sym!(b"rig_set_freq\0"),
        get_mode: sym!(b"rig_get_mode\0"),
        set_mode: sym!(b"rig_set_mode\0"),
        strrmode: sym!(b"rig_strrmode\0"),
        parse_mode: sym!(b"rig_parse_mode\0"),
        send_morse: sym!(b"rig_send_morse\0"),
        stop_morse: sym!(b"rig_stop_morse\0"),
        set_level: sym!(b"rig_set_level\0"),
        close: sym!(b"rig_close\0"),
        cleanup: sym!(b"rig_cleanup\0"),
        _lib: lib,
    };
    // Komunikaty samej Hamlib na stderr tylko na żądanie (diagnostyka połączenia):
    // `OXILOG_HAMLIB_DEBUG=5` to poziom TRACE, domyślnie bez komunikatów.
    let level = std::env::var("OXILOG_HAMLIB_DEBUG").ok().and_then(|v| v.trim().parse::<c_int>().ok()).map_or(RIG_DEBUG_NONE, |l| l.clamp(0, 5));
    // SAFETY: funkcje bez argumentów wskaźnikowych.
    unsafe {
        set_debug(level);
        load_all();
    }
    Ok(out)
}

/// Biblioteka załadowana przy pierwszym użyciu (D1); wynik zapamiętany do końca programu.
pub fn library() -> Result<Arc<Lib>, Unavailable> {
    static LIB: OnceLock<Result<Arc<Lib>, Unavailable>> = OnceLock::new();
    LIB.get_or_init(|| {
        let exe = std::env::current_exe().ok();
        let result = load_from(&candidates(std::env::var_os("OXILOG_HAMLIB"), exe.as_deref())).map(Arc::new);
        if let Ok(lib) = &result {
            crate::applog::info("rig", format!("Hamlib library loaded: {} ({})", lib.version, lib.path.display()));
        }
        result
    })
    .clone()
}

extern "C" fn collect_model(caps: *const c_void, data: *mut c_void) -> c_int {
    // SAFETY: `caps` wskazuje `struct rig_caps`, którego pierwsze pole to `rig_model_t` (D2);
    // `data` to `Vec<u32>` z `Lib::models`.
    unsafe {
        let numbers = &mut *data.cast::<Vec<u32>>();
        numbers.push(*caps.cast::<u32>());
    }
    1
}

fn c_text(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    // SAFETY: Hamlib zwraca stałe teksty zakończone zerem.
    unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned()
}

impl Lib {
    /// Wszystkie modele, posortowane po producencie i nazwie.
    pub fn models(&self) -> Vec<Model> {
        let mut numbers: Vec<u32> = Vec::new();
        // SAFETY: wywołanie zwrotne tylko dopisuje do wektora przekazanego w `data`.
        unsafe { (self.list_foreach)(collect_model, (&raw mut numbers).cast()) };
        let mut out: Vec<Model> = numbers
            .into_iter()
            .map(|number| Model {
                number,
                // SAFETY: numer z listy Hamlib.
                mfg: c_text(unsafe { (self.caps_cptr)(number, RIG_CAPS_MFG_NAME_CPTR) }),
                name: c_text(unsafe { (self.caps_cptr)(number, RIG_CAPS_MODEL_NAME_CPTR) }),
            })
            .collect();
        out.sort_by_key(|m| (m.mfg.to_lowercase(), m.name.to_lowercase(), m.number));
        out
    }
}

/// Lista modeli z biblioteki, odczytana raz (karta Radio).
pub fn models() -> Result<&'static [Model], Unavailable> {
    static MODELS: OnceLock<Vec<Model>> = OnceLock::new();
    let lib = library()?;
    Ok(MODELS.get_or_init(|| lib.models()).as_slice())
}

/// Opis radia do Dziennika: `Hamlib <producent> <model> (<numer>) <urządzenie>`.
pub fn describe_rig(model: Option<u32>, device: &str) -> String {
    let name = match model {
        Some(n) => models().ok().and_then(|m| m.iter().find(|m| m.number == n)).map_or_else(|| format!("model {n}"), Model::label),
        None => "no model".to_owned(),
    };
    let device = device.trim();
    if device.is_empty() { format!("Hamlib {name}") } else { format!("Hamlib {name} {device}") }
}

/// Porty szeregowe do podpowiedzi na karcie Radio (add-hamlib-direct D5, add-hamlib-platforms
/// D4): `/dev/cu.*` na macOS, `/dev/ttyUSB*`, `/dev/ttyACM*` i `/dev/serial/by-id/*` na Linuksie,
/// `COM<n>` na Windows.
pub fn serial_ports() -> Vec<String> {
    #[cfg(windows)]
    {
        com_ports(dos_devices())
    }
    #[cfg(not(windows))]
    {
        dev_ports(Path::new("/dev"), OS)
    }
}

/// Porty w katalogu urządzeń `dev` (w testach katalog tymczasowy).
#[cfg_attr(windows, allow(dead_code))]
fn dev_ports(dev: &Path, os: Os) -> Vec<String> {
    let names = |dir: &Path| -> Vec<String> {
        std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).collect()
    };
    let prefixes: &[&str] = if os == Os::Mac { &["cu."] } else { &["ttyUSB", "ttyACM"] };
    let mut out: Vec<String> =
        names(dev).into_iter().filter(|n| prefixes.iter().any(|p| n.starts_with(p))).map(|n| dev.join(n).display().to_string()).collect();
    out.sort();
    if os == Os::Linux {
        // Stałe nazwy: nie zmieniają się po ponownym podłączeniu, w przeciwieństwie do `ttyUSB0`.
        let by_id = dev.join("serial/by-id");
        let mut stable: Vec<String> = names(&by_id).into_iter().map(|n| by_id.join(n).display().to_string()).collect();
        stable.sort();
        out.extend(stable);
    }
    out
}

/// Nazwy `COM<n>` z listy urządzeń DOS, posortowane numerycznie (`COM3` przed `COM10`).
#[cfg_attr(not(windows), allow(dead_code))]
fn com_ports(devices: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<(u32, String)> = devices
        .into_iter()
        .filter_map(|d| {
            let n = d.strip_prefix("COM")?.parse().ok()?;
            Some((n, d))
        })
        .collect();
    out.sort();
    out.dedup();
    out.into_iter().map(|(_, d)| d).collect()
}

/// Wszystkie nazwy urządzeń DOS (`QueryDosDeviceW` z pustą nazwą).
#[cfg(windows)]
fn dos_devices() -> Vec<String> {
    use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, GetLastError};
    use windows_sys::Win32::Storage::FileSystem::QueryDosDeviceW;
    let mut buf = vec![0u16; 64 * 1024];
    loop {
        // SAFETY: bufor ma `buf.len()` elementów; pusta nazwa zwraca listę wszystkich urządzeń.
        let n = unsafe { QueryDosDeviceW(std::ptr::null(), buf.as_mut_ptr(), buf.len() as u32) } as usize;
        if n > 0 {
            return buf[..n].split(|&c| c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy).collect();
        }
        // SAFETY: odczyt kodu błędu bieżącego wątku.
        if unsafe { GetLastError() } != ERROR_INSUFFICIENT_BUFFER || buf.len() >= 16 * 1024 * 1024 {
            return Vec::new();
        }
        buf.resize(buf.len() * 4, 0);
    }
}

/// Przykład w polu „Port albo adres” dla systemu, na którym działa program.
pub fn port_example() -> &'static str {
    match OS {
        Os::Mac => "/dev/cu.usbserial-0001",
        Os::Windows => "COM3",
        Os::Linux => "/dev/ttyUSB0",
    }
}

/// Modele pasujące do wyszukiwania, według tej samej zasady co `combo_box`: każdy fragment
/// zapytania w producencie, nazwie albo numerze, bez wielkości liter i znaków innych niż litery
/// i cyfry („icom 7300”, „ic-7300”, „IC7300”; improve-cluster-and-radio-settings D3).
pub fn filter_models<'a>(models: &'a [Model], query: &str) -> Vec<&'a Model> {
    let query = query.to_lowercase();
    let words: Vec<&str> = query.split(|c: char| !c.is_ascii_alphanumeric()).collect();
    models
        .iter()
        .filter(|m| {
            let mut text = m.label();
            text.retain(|c| c.is_ascii_alphanumeric());
            text.make_ascii_lowercase();
            words.iter().all(|w| text.contains(w))
        })
        .collect()
}

/// Kod błędu Hamlib (`-RIG_E*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RigError(pub c_int);

fn check(code: c_int) -> Result<(), RigError> {
    if code == 0 { Ok(()) } else { Err(RigError(code)) }
}

/// Otwarte radio. Uchwyt nie przechodzi między wątkami (D3): `Rig` nie jest `Send`.
pub struct Rig {
    lib: Arc<Lib>,
    handle: Handle,
    /// Po udanym `rig_open`: `Drop` woła `rig_close` przed `rig_cleanup`.
    opened: bool,
}

impl Rig {
    /// `rig_init`, `rig_pathname` (port szeregowy albo `host:port`), `serial_speed`,
    /// `poll_interval` 0, `rig_open` i pamięć podręczna wyłączona (D2, D4).
    pub fn open(lib: Arc<Lib>, model: u32, device: &str, speed: Option<u32>) -> Result<Rig, RigError> {
        // SAFETY: numer modelu sprawdza Hamlib; NULL dla nieznanego.
        let handle = unsafe { (lib.init)(model) };
        if handle.is_null() {
            return Err(RigError(-1));
        }
        // Od tej chwili `Drop` sprząta uchwyt.
        let mut rig = Rig { lib, handle, opened: false };
        let device = device.trim();
        if !device.is_empty() {
            rig.conf("rig_pathname", device)?;
        }
        if let Some(speed) = speed {
            rig.conf("serial_speed", &speed.to_string())?;
        }
        // Hamlib 4.6+ przy `rig_open` uruchamia własny wątek odpytujący radio co `poll_interval`
        // (domyślnie 1000 ms), który ustawia czas pamięci podręcznej na tę wartość i odpowiada
        // z niej: odczyt widzi zmianę dopiero po sekundzie (pomiar na K4 po sieci). Rytm odczytu
        // ma OxiLog, więc wątek wyłączamy; starsza wersja bez tego parametru: bez zmiany.
        let _ = rig.conf("poll_interval", "0");
        // SAFETY: uchwyt z `rig_init`.
        check(unsafe { (rig.lib.open)(rig.handle) })?;
        rig.opened = true;
        // SAFETY: uchwyt otwartego radia.
        check(unsafe { (rig.lib.set_cache_timeout_ms)(rig.handle, HAMLIB_CACHE_ALL, 0) })?;
        Ok(rig)
    }

    fn conf(&mut self, name: &str, value: &str) -> Result<(), RigError> {
        let (name, value) = (CString::new(name).map_err(|_| RigError(-1))?, CString::new(value).map_err(|_| RigError(-1))?);
        // SAFETY: teksty zakończone zerem żyją do końca wywołania.
        let token = unsafe { (self.lib.token_lookup)(self.handle, name.as_ptr()) };
        if token == RIG_CONF_END {
            return Err(RigError(-1));
        }
        check(unsafe { (self.lib.set_conf)(self.handle, token, value.as_ptr()) })
    }

    /// Częstotliwość w Hz i nazwa emisji jak w `rigctld` (`rig_strrmode`).
    pub fn state(&self) -> Result<(i64, String), RigError> {
        let (mut freq, mut mode, mut width) = (0f64, 0u64, 0 as c_long);
        // SAFETY: wskaźniki na zmienne lokalne.
        unsafe {
            check((self.lib.get_freq)(self.handle, RIG_VFO_CURR, &raw mut freq))?;
            check((self.lib.get_mode)(self.handle, RIG_VFO_CURR, &raw mut mode, &raw mut width))?;
        }
        Ok((freq.round() as i64, c_text(unsafe { (self.lib.strrmode)(mode) })))
    }

    pub fn set_freq(&self, freq_hz: i64) -> Result<(), RigError> {
        // SAFETY: uchwyt otwartego radia.
        check(unsafe { (self.lib.set_freq)(self.handle, RIG_VFO_CURR, freq_hz as f64) })
    }

    /// Emisja w nazwach Hamlib; szerokość bez zmiany.
    pub fn set_mode(&self, mode: &str) -> Result<(), RigError> {
        let name = CString::new(mode).map_err(|_| RigError(-1))?;
        // SAFETY: tekst zakończony zerem.
        let mode = unsafe { (self.lib.parse_mode)(name.as_ptr()) };
        if mode == 0 {
            return Err(RigError(-1));
        }
        check(unsafe { (self.lib.set_mode)(self.handle, RIG_VFO_CURR, mode, RIG_PASSBAND_NOCHANGE) })
    }

    pub fn send_morse(&self, text: &str) -> Result<(), RigError> {
        let text = CString::new(text).map_err(|_| RigError(-1))?;
        // SAFETY: tekst zakończony zerem.
        check(unsafe { (self.lib.send_morse)(self.handle, RIG_VFO_CURR, text.as_ptr()) })
    }

    pub fn stop_morse(&self) -> Result<(), RigError> {
        // SAFETY: uchwyt otwartego radia.
        check(unsafe { (self.lib.stop_morse)(self.handle, RIG_VFO_CURR) })
    }

    pub fn key_speed(&self, wpm: u8) -> Result<(), RigError> {
        let value = Value { i: c_int::from(wpm) };
        // SAFETY: `KEYSPD` przyjmuje `value_t.i` (WPM).
        check(unsafe { (self.lib.set_level)(self.handle, RIG_VFO_CURR, RIG_LEVEL_KEYSPD, value) })
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        // SAFETY: uchwyt z `rig_init`; po `rig_cleanup` już nieużywany.
        unsafe {
            if self.opened {
                (self.lib.close)(self.handle);
            }
            (self.lib.cleanup)(self.handle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(number: u32, mfg: &str, name: &str) -> Model {
        Model { number, mfg: mfg.into(), name: name.into() }
    }

    #[test]
    fn brak_biblioteki() {
        let paths = candidates(Some("/nie/ma/libhamlib.dylib".into()), None);
        assert_eq!(paths, [PathBuf::from("/nie/ma/libhamlib.dylib")], "zmienna to jedyna ścieżka");
        let err = load_from(&paths).err().expect("brak biblioteki");
        assert_eq!(err, Unavailable::Missing);
        assert_eq!(err.describe(), tr!("hamlib-missing"));
    }

    #[test]
    fn kolejnosc_sciezek() {
        let paths = |os, exe: &str| candidates_for(os, None, Some(Path::new(exe)));
        assert_eq!(
            paths(Os::Mac, "/Applications/OxiLog.app/Contents/MacOS/oxilog"),
            [
                "/Applications/OxiLog.app/Contents/MacOS/../Frameworks/libhamlib.4.dylib",
                "/opt/homebrew/lib/libhamlib.4.dylib",
                "/opt/local/lib/libhamlib.4.dylib",
                "/usr/local/lib/libhamlib.4.dylib"
            ]
            .map(PathBuf::from)
        );
        assert_eq!(
            paths(Os::Windows, "C:/Program Files/OxiLog/oxilog.exe"),
            ["C:/Program Files/OxiLog/libhamlib-4.dll", "libhamlib-4.dll"].map(PathBuf::from)
        );
        assert_eq!(
            paths(Os::Linux, "/tmp/.mount_OxiLog/usr/bin/oxilog"),
            ["/tmp/.mount_OxiLog/usr/bin/../lib/libhamlib.so.4", "libhamlib.so.4"].map(PathBuf::from)
        );
        for os in [Os::Mac, Os::Windows, Os::Linux] {
            assert_eq!(candidates_for(os, Some("/x/lib".into()), Some(Path::new("/a/b"))), [PathBuf::from("/x/lib")], "{os:?}: jedyna ścieżka");
            assert_eq!(candidates_for(os, Some("".into()), Some(Path::new("/a/b"))), paths(os, "/a/b"), "{os:?}: pusta zmienna jak brak");
        }
        assert_eq!(candidates(None, None), candidates_for(OS, None, None));
    }

    /// Porty COM posortowane numerycznie, bez innych urządzeń DOS.
    #[test]
    fn porty_com() {
        let devices = ["COM1", "C:", "COM10", "GLOBALROOT", "COM3", "COMPORT", "NUL", "COM3"].map(String::from);
        assert_eq!(com_ports(devices), ["COM1", "COM3", "COM10"]);
    }

    /// Porty z katalogu urządzeń: `ttyUSB` i stałe nazwy z `serial/by-id` na Linuksie, bez `ttyS`.
    #[test]
    fn porty_w_dev() {
        let dev = std::env::temp_dir().join(format!("oxilog-dev-{}", std::process::id()));
        std::fs::create_dir_all(dev.join("serial/by-id")).unwrap();
        for f in ["ttyUSB0", "ttyS0", "ttyACM1", "cu.usbserial-1", "tty.usbserial-1", "serial/by-id/usb-Silicon_Labs_CP2102-if00-port0"] {
            std::fs::write(dev.join(f), "").unwrap();
        }
        // Porównanie jako `PathBuf`: test działa też na Windows, gdzie `join` wstawia `\`.
        let ports = |os| dev_ports(&dev, os).into_iter().map(PathBuf::from).collect::<Vec<_>>();
        assert_eq!(
            ports(Os::Linux),
            ["ttyACM1", "ttyUSB0", "serial/by-id/usb-Silicon_Labs_CP2102-if00-port0"].map(|f| dev.join(f))
        );
        assert_eq!(ports(Os::Mac), [dev.join("cu.usbserial-1")]);
        let _ = std::fs::remove_dir_all(&dev);
    }

    #[test]
    fn wersja() {
        assert_eq!(parse_version("Hamlib 4.7.2"), Some((4, 7)));
        assert_eq!(parse_version("Hamlib 4.6~git"), Some((4, 6)));
        assert!(parse_version("Hamlib 4.3.1").unwrap() < MIN_VERSION);
        assert!(parse_version("Hamlib 5.0").unwrap() >= MIN_VERSION);
        assert_eq!(parse_version("Hamlib"), None);
    }

    #[test]
    fn filtr_modeli() {
        let models = [
            model(1, "Hamlib", "Dummy"),
            model(3073, "Icom", "IC-7300"),
            model(3085, "Icom", "IC-7610"),
            model(2014, "Kenwood", "TS-2000"),
        ];
        let names = |q: &str| filter_models(&models, q).into_iter().map(|m| m.name.as_str()).collect::<Vec<_>>();
        assert_eq!(names("7300"), ["IC-7300"]);
        assert_eq!(names("icom"), ["IC-7300", "IC-7610"]);
        assert_eq!(names("ICOM 76"), ["IC-7610"]);
        assert_eq!(names("2014"), ["TS-2000"], "po numerze");
        for q in ["icom 7300", "ic-7300", "IC7300"] {
            assert_eq!(names(q), ["IC-7300"], "{q}");
        }
        assert_eq!(names("").len(), 4);
        assert!(names("yaesu").is_empty());
        assert_eq!(models[1].label(), "Icom IC-7300 (3073)");
    }

    /// Prawdziwa biblioteka, gdy jest w systemie (MacPorts, Homebrew albo `OXILOG_HAMLIB`).
    #[test]
    fn prawdziwa_biblioteka() {
        let Ok(lib) = library() else {
            eprintln!("pominięte: brak biblioteki Hamlib w systemie");
            return;
        };
        let models = lib.models();
        assert!(models.iter().any(|m| m.number == 1 && m.name == "Dummy"), "model 1 Dummy");
        assert!(filter_models(&models, "7300").iter().any(|m| m.name == "IC-7300"));
        assert_eq!(describe_rig(Some(1), " /dev/null "), "Hamlib Hamlib Dummy (1) /dev/null");
        assert_eq!(describe_rig(Some(1), ""), "Hamlib Hamlib Dummy (1)");
    }
}
