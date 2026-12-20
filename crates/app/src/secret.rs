//! Hasła i klucze API w pliku ustawień (add-online-services D3).
//!
//! [`Secret`] trzyma jawną wartość tylko w pamięci. W pliku ustawień jest tekstem
//! `enc:v1:<base64(nonce ‖ szyfrogram)>` (ChaCha20-Poly1305, losowy nonce przy każdym zapisie).
//! Kluczem jest 32 losowe bajty tej kopii programu w pliku `secret.key` w katalogu danych,
//! tworzonym przy pierwszym zapisie niepustego sekretu, z uprawnieniami `0600` na Unixie.
//!
//! Zapis i odczyt `Secret` potrzebują klucza, który `store.rs` udostępnia na czas zapisu albo
//! odczytu ustawień przez [`with_key_dir`]. Poza tym kontekstem jawnej wartości nie da się
//! zapisać (błąd serializacji), więc nie trafi przypadkiem do innego pliku.

use std::cell::RefCell;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Nazwa pliku klucza kopii programu w katalogu danych.
pub const KEY_FILE: &str = "secret.key";
const PREFIX: &str = "enc:v1:";
const NONCE_LEN: usize = 12;

/// Hasło albo klucz API serwisu.
#[derive(Clone, Default, PartialEq, Eq)]
pub enum Secret {
    /// Nie wpisano.
    #[default]
    Empty,
    /// Wartość znana programowi.
    Plain(String),
    /// Zapisanej wartości nie da się odszyfrować (brak klucza albo klucz z innej instalacji).
    /// Program traktuje ją jak niewpisaną, ale przy zapisie ustawień zostawia zaszyfrowany
    /// tekst bez zmian, dopóki użytkownik nie wpisze nowej wartości.
    Unavailable { stored: String },
}

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        let value = value.into();
        if value.is_empty() { Secret::Empty } else { Secret::Plain(value) }
    }

    /// Jawna wartość do zapytania serwisu; `None`, gdy nie wpisano albo nie da się odszyfrować.
    pub fn expose(&self) -> Option<&str> {
        match self {
            Secret::Plain(v) => Some(v),
            _ => None,
        }
    }

    pub fn is_unavailable(&self) -> bool {
        matches!(self, Secret::Unavailable { .. })
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Secret::Empty => f.write_str("Secret(empty)"),
            Secret::Plain(_) => f.write_str("Secret(***)"),
            Secret::Unavailable { .. } => f.write_str("Secret(unavailable)"),
        }
    }
}

/// Klucz kopii programu w katalogu danych na czas jednego zapisu albo odczytu ustawień.
struct KeyContext {
    dir: PathBuf,
    /// Klucz odczytany albo utworzony; `None`, dopóki nie był potrzebny.
    key: Option<[u8; 32]>,
}

thread_local! {
    static CONTEXT: RefCell<Option<KeyContext>> = const { RefCell::new(None) };
}

/// Wykonuje `f` z kluczem kopii programu z katalogu `dir` (odczyt i zapis `Secret`).
pub fn with_key_dir<R>(dir: &Path, f: impl FnOnce() -> R) -> R {
    struct Reset(Option<KeyContext>);
    impl Drop for Reset {
        fn drop(&mut self) {
            CONTEXT.with(|c| *c.borrow_mut() = self.0.take());
        }
    }
    let previous = CONTEXT.with(|c| c.borrow_mut().replace(KeyContext { dir: dir.to_owned(), key: None }));
    let _reset = Reset(previous);
    f()
}

/// Odczyt klucza: dokładnie 32 bajty, inaczej brak klucza.
fn read_key(dir: &Path) -> Option<[u8; 32]> {
    fs::read(dir.join(KEY_FILE)).ok()?.try_into().ok()
}

/// Zapis atomowy nowego klucza; plik tymczasowy od początku ma uprawnienia tylko właściciela.
fn write_key(dir: &Path, key: &[u8; 32]) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{KEY_FILE}.tmp"));
    let _ = fs::remove_file(&tmp);
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp)?;
    file.write_all(key)?;
    file.sync_all()?;
    drop(file);
    fs::rename(tmp, dir.join(KEY_FILE))
}

/// Klucz z kontekstu: odczytany z pliku, a gdy `create`, utworzony przy braku pliku.
fn key(create: bool) -> Result<Option<[u8; 32]>, String> {
    CONTEXT.with(|c| {
        let mut c = c.borrow_mut();
        let Some(ctx) = c.as_mut() else { return Err("brak klucza kopii programu w kontekście zapisu".to_owned()) };
        if ctx.key.is_none() {
            ctx.key = read_key(&ctx.dir);
        }
        if ctx.key.is_none() && create {
            let mut key = [0u8; 32];
            getrandom::fill(&mut key).map_err(|e| e.to_string())?;
            write_key(&ctx.dir, &key).map_err(|e| e.to_string())?;
            crate::applog::info("app", format!("Created the key of this installation for encrypting passwords: {}", ctx.dir.join(KEY_FILE).display()));
            ctx.key = Some(key);
        }
        Ok(ctx.key)
    })
}

fn encrypt(key: &[u8; 32], plain: &str) -> Result<String, String> {
    let mut nonce = [0u8; NONCE_LEN];
    getrandom::fill(&mut nonce).map_err(|e| e.to_string())?;
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let mut out = nonce.to_vec();
    out.extend(cipher.encrypt(Nonce::from_slice(&nonce), plain.as_bytes()).map_err(|_| "szyfrowanie nie powiodło się".to_owned())?);
    Ok(format!("{PREFIX}{}", STANDARD.encode(out)))
}

/// Odszyfrowanie; `None` przy złym kluczu albo uszkodzonym tekście (AEAD wykrywa oba).
fn decrypt(key: &[u8; 32], stored: &str) -> Option<String> {
    let data = STANDARD.decode(stored.strip_prefix(PREFIX)?).ok()?;
    if data.len() < NONCE_LEN {
        return None;
    }
    let (nonce, ct) = data.split_at(NONCE_LEN);
    let plain = ChaCha20Poly1305::new(Key::from_slice(key)).decrypt(Nonce::from_slice(nonce), ct).ok()?;
    String::from_utf8(plain).ok()
}

impl Serialize for Secret {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Secret::Empty => s.serialize_str(""),
            Secret::Unavailable { stored } => s.serialize_str(stored),
            Secret::Plain(v) => {
                let key = key(true).map_err(serde::ser::Error::custom)?.expect("klucz utworzony");
                s.serialize_str(&encrypt(&key, v).map_err(serde::ser::Error::custom)?)
            }
        }
    }
}

impl<'de> Deserialize<'de> for Secret {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        if text.is_empty() {
            return Ok(Secret::Empty);
        }
        if !text.starts_with(PREFIX) {
            // Wartość wpisana ręcznie w pliku: przy następnym zapisie zostanie zaszyfrowana.
            return Ok(Secret::Plain(text));
        }
        let value = key(false).ok().flatten().and_then(|k| decrypt(&k, &text));
        Ok(match value {
            Some(v) => Secret::new(v),
            None => Secret::Unavailable { stored: text },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Account {
        login: String,
        password: Secret,
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("oxilog-secret-{name}-{}", uuid::Uuid::now_v7()));
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn save(dir: &Path, a: &Account) -> String {
        with_key_dir(dir, || ron::to_string(a)).unwrap()
    }

    fn load(dir: &Path, text: &str) -> Account {
        with_key_dir(dir, || ron::from_str(text)).unwrap()
    }

    fn account(password: &str) -> Account {
        Account { login: "sp9abc".into(), password: Secret::new(password) }
    }

    #[test]
    fn zapis_i_odczyt_z_kluczem() {
        let d = tmp("klucz");
        let text = save(&d, &account("tajne123"));
        assert!(!text.contains("tajne123"), "{text}");
        assert!(text.contains("login:\"sp9abc\"") && text.contains(PREFIX), "{text}");
        assert_eq!(load(&d, &text), account("tajne123"));
        assert_eq!(fs::read(d.join(KEY_FILE)).unwrap().len(), 32);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn odczyt_bez_klucza_i_z_obcym_kluczem() {
        let d = tmp("bez");
        let text = save(&d, &account("tajne123"));
        let other = tmp("obcy");
        save(&other, &account("inne"));
        let a = load(&other, &text);
        assert_eq!(a.password, Secret::Unavailable { stored: text.split('"').nth(3).unwrap().to_owned() });
        assert_eq!(a.password.expose(), None);
        assert_eq!(a.login, "sp9abc", "reszta wartości bez zmian");
        fs::remove_file(d.join(KEY_FILE)).unwrap();
        let a = load(&d, &text);
        assert!(a.password.is_unavailable());
        // Zapis ustawień zostawia zaszyfrowany tekst bez zmian i nie tworzy nowego klucza.
        assert_eq!(save(&d, &a), text);
        assert!(!d.join(KEY_FILE).exists());
        for dir in [d, other] {
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn losowy_nonce_przy_kazdym_zapisie() {
        let d = tmp("nonce");
        let (a, b) = (save(&d, &account("tajne123")), save(&d, &account("tajne123")));
        assert_ne!(a, b);
        assert_eq!(load(&d, &a), load(&d, &b));
        fs::remove_dir_all(d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn plik_klucza_tylko_dla_wlasciciela() {
        use std::os::unix::fs::PermissionsExt;
        let d = tmp("prawa");
        save(&d, &account("tajne123"));
        let mode = fs::metadata(d.join(KEY_FILE)).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn debug_bez_wartosci() {
        let shown = format!("{:?} {:?}", Secret::new("tajne123"), account("tajne123"));
        assert!(!shown.contains("tajne123"), "{shown}");
        assert!(shown.contains("Secret(***)"));
    }

    #[test]
    fn bez_kontekstu_jawnej_wartosci_nie_da_sie_zapisac() {
        assert!(ron::to_string(&account("tajne123")).is_err());
        assert!(ron::to_string(&account("")).unwrap().contains("password:\"\""));
    }

    #[test]
    fn pusty_sekret_nie_tworzy_klucza() {
        let d = tmp("pusty");
        assert_eq!(load(&d, &save(&d, &account(""))), account(""));
        assert!(!d.join(KEY_FILE).exists());
        fs::remove_dir_all(d).unwrap();
    }
}
