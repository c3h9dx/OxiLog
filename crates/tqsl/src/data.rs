//! Lokalizacje stacji i certyfikaty z plików katalogu danych TQSL (add-lotw-sync D7).
//!
//! Te same pliki czyta tqsllib, więc OxiLog widzi to samo co TQSL. Odczyt nie potrzebuje
//! biblioteki, dlatego działa tak samo na każdym systemie (także na Windows, gdzie podpisuje
//! program `tqsl.exe`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use x509_parser::prelude::*;

use crate::Date;

/// OID znaku w podmiocie certyfikatu LoTW.
const OID_CALL: &str = "1.3.6.1.4.1.12348.1.1";
const OID_QSO_FROM: &str = "1.3.6.1.4.1.12348.1.2";
const OID_QSO_TO: &str = "1.3.6.1.4.1.12348.1.3";
const OID_DXCC: &str = "1.3.6.1.4.1.12348.1.4";

/// Lokalizacja stacji TQSL. Puste pola (tekst pusty, `None`, DXCC 0) to pola nieustawione.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Location {
    pub name: String,
    pub call: String,
    /// Lokator z `GRIDSQUARE`; pusty, gdy lokalizacja go nie ma.
    pub grid: String,
    pub dxcc: u32,
    /// Strefy z `CQZ` i `ITUZ`; `0` w pliku to brak (jak w TQSL).
    pub cqz: Option<u32>,
    pub ituz: Option<u32>,
    pub iota: String,
    /// Stan (prowincja, obwód, prefektura, kunta) z pola właściwego dla DXCC lokalizacji.
    pub state: String,
    /// Powiat (USA) albo miasto, gun, ku (Japonia).
    pub county: String,
}

/// Pola stanu i powiatu lokalizacji według DXCC, tak jak sprawdza je TQSL
/// (`tqslconvert.cpp`): `(pole stanu, pole powiatu)`.
pub fn state_fields(dxcc: u32) -> Option<(&'static str, Option<&'static str>)> {
    Some(match dxcc {
        6 | 110 | 291 => ("US_STATE", Some("US_COUNTY")),
        1 => ("CA_PROVINCE", None),
        15 | 54 | 61 | 125 | 151 => ("RU_OBLAST", None),
        318 => ("CN_PROVINCE", None),
        150 => ("AU_STATE", None),
        339 => ("JA_PREFECTURE", Some("JA_CITY_GUN_KU")),
        5 | 224 => ("FI_KUNTA", None),
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certificate {
    pub call: String,
    pub dxcc: u32,
    /// Okres dat QSO, które certyfikat może podpisać.
    pub qso_from: Date,
    pub qso_to: Date,
    /// Okres ważności samego certyfikatu.
    pub valid_from: Date,
    pub valid_to: Date,
    /// W `keys` jest plik klucza prywatnego dla tego znaku.
    pub has_key: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum DataError {
    #[error("cannot read {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("invalid station locations in {path}: {message}")]
    Locations { path: PathBuf, message: String },
    #[error("invalid certificate in {path}: {message}")]
    Certificate { path: PathBuf, message: String },
}

/// Katalog danych TQSL: `TQSLDIR`, a bez niej `%APPDATA%\TrustedQSL` na Windows i `~/.tqsl`
/// gdzie indziej (tak jak w tqsllib).
pub fn data_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("TQSLDIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("TrustedQSL"))
    } else {
        dirs::home_dir().map(|h| h.join(".tqsl"))
    }
}

/// Lokalizacje stacji z `station_data`. Brak pliku to brak lokalizacji.
pub fn read_locations(dir: &Path) -> Result<Vec<Location>, DataError> {
    let path = dir.join("station_data");
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => return Err(DataError::Io { path, source }),
    };
    parse_locations(&text).map_err(|message| DataError::Locations { path, message })
}

fn parse_locations(text: &str) -> Result<Vec<Location>, String> {
    let doc = roxmltree::Document::parse(text).map_err(|e| e.to_string())?;
    let root = doc.root_element();
    if root.tag_name().name() != "StationDataFile" {
        return Err(format!("unexpected root element <{}>", root.tag_name().name()));
    }
    let field = |node: roxmltree::Node, name: &str| {
        node.children()
            .find(|c| c.is_element() && c.tag_name().name() == name)
            .and_then(|c| c.text())
            .map(|t| t.trim().to_string())
            .unwrap_or_default()
    };
    let mut out = Vec::new();
    for node in root.children().filter(|n| n.is_element() && n.tag_name().name() == "StationData") {
        let Some(name) = node.attribute("name") else { continue };
        let dxcc = field(node, "DXCC").parse().unwrap_or(0);
        let zone = |name: &str| field(node, name).parse().ok().filter(|z| *z != 0);
        let (state, county) = match state_fields(dxcc) {
            Some((s, c)) => (field(node, s), c.map(|c| field(node, c)).unwrap_or_default()),
            None => (String::new(), String::new()),
        };
        out.push(Location {
            name: name.to_string(),
            call: field(node, "CALL").to_uppercase(),
            grid: field(node, "GRIDSQUARE"),
            dxcc,
            cqz: zone("CQZ"),
            ituz: zone("ITUZ"),
            iota: field(node, "IOTA").to_uppercase(),
            state,
            county,
        });
    }
    Ok(out)
}

/// Certyfikaty z `certs/user`. Brak pliku to brak certyfikatów.
pub fn read_certificates(dir: &Path) -> Result<Vec<Certificate>, DataError> {
    let path = dir.join("certs").join("user");
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => return Err(DataError::Io { path, source }),
    };
    let mut out = Vec::new();
    for pem in Pem::iter_from_buffer(&bytes) {
        let pem = pem.map_err(|e| DataError::Certificate { path: path.clone(), message: e.to_string() })?;
        if pem.label != "CERTIFICATE" {
            continue;
        }
        let mut cert = parse_certificate(&pem.contents)
            .map_err(|message| DataError::Certificate { path: path.clone(), message })?;
        cert.has_key = dir.join("keys").join(key_file_name(&cert.call)).is_file();
        out.push(cert);
    }
    Ok(out)
}

fn parse_certificate(der: &[u8]) -> Result<Certificate, String> {
    let (_, x) = X509Certificate::from_der(der).map_err(|e| e.to_string())?;
    let call = x
        .subject()
        .iter_attributes()
        .find(|a| a.attr_type().to_id_string() == OID_CALL)
        .and_then(|a| a.as_str().ok())
        .map(|c| c.trim().to_uppercase())
        .ok_or_else(|| "no LoTW callsign in subject".to_string())?;
    let ext = |oid: &str| {
        x.extensions()
            .iter()
            .find(|e| e.oid.to_id_string() == oid)
            .and_then(|e| std::str::from_utf8(e.value).ok())
            .map(str::trim)
    };
    let qso = |oid: &str| {
        ext(oid).and_then(Date::parse_iso).ok_or_else(|| format!("{call}: missing or invalid QSO date {oid}"))
    };
    let validity = x.validity();
    let date = |t: &ASN1Time| {
        let d = t.to_datetime();
        Date { year: d.year() as u16, month: u8::from(d.month()), day: d.day() }
    };
    Ok(Certificate {
        dxcc: ext(OID_DXCC).and_then(|d| d.parse().ok()).unwrap_or(0),
        qso_from: qso(OID_QSO_FROM)?,
        qso_to: qso(OID_QSO_TO)?,
        valid_from: date(&validity.not_before),
        valid_to: date(&validity.not_after),
        has_key: false,
        call,
    })
}

/// Nazwa pliku klucza w `keys`: znaki inne niż litery i cyfry zastąpione `_` (jak
/// `tqsl_clean_call` w tqsllib).
pub fn key_file_name(call: &str) -> String {
    call.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}

/// Certyfikat do podpisu dla lokalizacji: ten sam znak i DXCC, ważny w dniu `today`, z kluczem
/// prywatnym. Przy kilku pasujących wybiera ten, który najpóźniej wygasa.
pub fn certificate_for<'a>(certs: &'a [Certificate], location: &Location, today: Date) -> Option<&'a Certificate> {
    certificates_for(certs, location, today).max_by_key(|c| c.valid_to)
}

/// Wszystkie certyfikaty znaku i DXCC lokalizacji z kluczem prywatnym, ważne `today` (D7).
pub fn certificates_for<'a>(certs: &'a [Certificate], location: &Location, today: Date) -> impl Iterator<Item = &'a Certificate> + use<'a> {
    let (call, dxcc) = (location.call.clone(), location.dxcc);
    certs
        .iter()
        .filter(move |c| c.call.eq_ignore_ascii_case(&call))
        .filter(move |c| dxcc == 0 || c.dxcc == 0 || c.dxcc == dxcc)
        .filter(move |c| c.has_key && c.valid_from <= today && today <= c.valid_to)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/tqsldir")
    }

    #[test]
    fn lokalizacje_z_pliku() {
        let locs = read_locations(&sample()).unwrap();
        assert_eq!(locs.len(), 4);
        assert_eq!(
            locs[1],
            Location {
                name: "Działka".into(),
                call: "SP9ABC/P".into(),
                grid: "KO00cd".into(),
                dxcc: 269,
                cqz: Some(15),
                ituz: Some(28),
                ..Location::default()
            }
        );
        assert_eq!((locs[2].grid.as_str(), locs[2].cqz, locs[2].ituz), ("KO10aa", None, None));
        assert_eq!(locs[3].iota, "EU-024");
    }

    /// Stan i powiat z pól właściwych dla DXCC (jak w TQSL); strefa `0` to brak.
    #[test]
    fn stan_powiat_i_strefa_zero() {
        let xml = r#"<StationDataFile>
            <StationData name="USA"><CALL>w1aw</CALL><DXCC>291</DXCC><US_STATE>CT</US_STATE><US_COUNTY>Hartford</US_COUNTY><CQZ>0</CQZ><iota>na-001</iota></StationData>
            <StationData name="Japonia"><CALL>JA1AA</CALL><DXCC>339</DXCC><JA_PREFECTURE>13</JA_PREFECTURE><JA_CITY_GUN_KU>1301</JA_CITY_GUN_KU></StationData>
            <StationData name="Polska"><CALL>SP9ABC</CALL><DXCC>269</DXCC><US_STATE>CT</US_STATE></StationData>
        </StationDataFile>"#;
        let locs = parse_locations(xml).unwrap();
        assert_eq!((locs[0].call.as_str(), locs[0].state.as_str(), locs[0].county.as_str(), locs[0].cqz), ("W1AW", "CT", "Hartford", None));
        assert_eq!(locs[0].iota, "", "nazwy pól TQSL wielkimi literami");
        assert_eq!((locs[1].state.as_str(), locs[1].county.as_str()), ("13", "1301"));
        assert_eq!(locs[2].state, "", "pole stanu tylko w podmiotach, dla których sprawdza je TQSL");
    }

    #[test]
    fn brak_plikow_to_puste_listy() {
        let dir = tempfile::tempdir().unwrap();
        assert!(read_locations(dir.path()).unwrap().is_empty());
        assert!(read_certificates(dir.path()).unwrap().is_empty());
    }

    #[test]
    fn bledny_xml() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("station_data"), "<StationDataFile><StationData").unwrap();
        assert!(matches!(read_locations(dir.path()), Err(DataError::Locations { .. })));
        fs::write(dir.path().join("station_data"), "<Inny/>").unwrap();
        assert!(matches!(read_locations(dir.path()), Err(DataError::Locations { .. })));
    }

    #[test]
    fn certyfikaty_z_pliku() {
        let certs = read_certificates(&sample()).unwrap();
        assert_eq!(certs.len(), 3);
        let d = |s| Date::parse_iso(s).unwrap();
        assert_eq!(certs[0].call, "SP9ABC");
        assert_eq!((certs[0].qso_from, certs[0].qso_to), (d("2015-01-01"), d("2019-12-31")));
        assert_eq!((certs[0].valid_from, certs[0].valid_to), (d("2015-01-01"), d("2020-12-31")));
        assert_eq!(certs[1].dxcc, 269);
        assert!(certs[1].has_key);
        assert_eq!(certs[2].call, "SP9ABC/P");
        assert!(!certs[2].has_key, "SP9ABC/P nie ma pliku klucza");
    }

    #[test]
    fn wybor_certyfikatu_dla_lokalizacji() {
        let certs = read_certificates(&sample()).unwrap();
        let locs = read_locations(&sample()).unwrap();
        let today = Date::parse_iso("2026-12-21").unwrap();
        let dom = certificate_for(&certs, &locs[0], today).expect("aktualny certyfikat SP9ABC");
        assert_eq!(dom.valid_to, Date::parse_iso("2035-12-31").unwrap());
        assert!(certificate_for(&certs, &locs[1], today).is_none(), "SP9ABC/P bez klucza");
        assert!(certificate_for(&certs, &locs[2], today).is_none(), "SP9ZZZ bez certyfikatu");
        let old_day = Date::parse_iso("2018-05-05").unwrap();
        let old = certificate_for(&certs, &locs[0], old_day).expect("w 2018 ważny był stary");
        assert_eq!(old.qso_to, Date::parse_iso("2019-12-31").unwrap());
    }

    #[test]
    fn nazwa_pliku_klucza() {
        assert_eq!(key_file_name("JW/SQ8KFH"), "JW_SQ8KFH");
        assert_eq!(key_file_name("SP9ABC"), "SP9ABC");
    }
}
