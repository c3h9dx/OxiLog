//! Zapis ustawień tej kopii programu w pliku RON (design.md D5).
//!
//! Plik `settings.ron` leży w katalogu danych programu (`<katalog danych>/oxilog/`). Gdy go nie
//! ma, program startuje z ustawieniami domyślnymi. Ustawień HLog ani magazynu eframe wersji egui
//! nie importuje (rename-project-to-oxilog).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::secret::{Secret, with_key_dir};
use crate::settings::Settings;

/// Hasła i klucze API w ustawieniach, z nazwą serwisu (do wpisu WARN o nieodszyfrowanej wartości).
pub trait SecretFields {
    fn secrets(&self) -> Vec<(&'static str, &Secret)>;
}

impl SecretFields for Settings {
    fn secrets(&self) -> Vec<(&'static str, &Secret)> {
        // Kolejne serwisy z hasłami dopisują się tutaj (add-online-services D3).
        let mut out: Vec<(&'static str, &Secret)> =
            crate::services::ServiceId::ALL.iter().filter_map(|id| id.login(self).map(|l| (id.name(), &l.password))).collect();
        out.push(("Club Log", &self.services.clublog.token));
        out
    }
}

/// Odczyt pliku ustawień z kluczem kopii programu; brak albo uszkodzony plik daje wartości
/// domyślne. Wartość, której nie da się odszyfrować, daje wpis WARN z nazwą serwisu.
fn read<T: DeserializeOwned + Default + SecretFields>(dir: &Path) -> T {
    let s: T = with_key_dir(dir, || fs::read_to_string(dir.join(FILE)).ok().and_then(|text| ron::from_str(&text).ok())).unwrap_or_default();
    for (service, secret) in s.secrets() {
        if secret.is_unavailable() {
            crate::applog::warn(
                "app",
                format!("{service}: the saved password cannot be decrypted (no installation key or a key from another installation). Enter the password again"),
            );
        }
    }
    s
}

/// Zapis atomowy z kluczem kopii programu: plik tymczasowy i zmiana nazwy.
fn write<T: Serialize>(dir: &Path, s: &T) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let text = with_key_dir(dir, || ron::ser::to_string_pretty(s, ron::ser::PrettyConfig::default())).map_err(io::Error::other)?;
    let tmp = dir.join(format!("{FILE}.tmp"));
    fs::write(&tmp, text)?;
    fs::rename(tmp, dir.join(FILE))
}

const FILE: &str = "settings.ron";
/// Nazwa katalogu danych programu w katalogu danych systemu.
const DIR: &str = "oxilog";

/// Katalog danych programu.
pub fn dir() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join(DIR))
}

/// Ustawienia z katalogu: zapisane albo domyślne. Uszkodzony plik daje ustawienia domyślne,
/// a nie błąd (program ma wystartować).
pub fn load_from(dir: &Path) -> Settings {
    let mut s: Settings = read(dir);
    s.cluster.assign_ids();
    s
}

/// Zapis atomowy: plik tymczasowy i zmiana nazwy, więc przerwany zapis nie psuje ustawień.
pub fn save_to(dir: &Path, s: &Settings) -> io::Result<()> {
    write(dir, s)
}

pub fn load() -> Settings {
    dir().map(|d| load_from(&d)).unwrap_or_default()
}

/// Czy plik ustawień już istnieje. Bez niego program zapisuje ustawienia domyślne zaraz po
/// starcie.
pub fn exists() -> bool {
    dir().is_some_and(|d| d.join(FILE).is_file())
}

pub fn save(s: &Settings) -> io::Result<()> {
    match dir() {
        Some(d) => save_to(&d, s),
        None => Err(io::Error::other("brak katalogu danych programu")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::settings::WindowKind;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("oxilog-store-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    /// Ustawienia testowe z kontem serwisu (add-online-services 5.2, 5.3).
    #[derive(Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(default)]
    struct WithAccount {
        station_name: String,
        login: String,
        password: Secret,
    }

    impl SecretFields for WithAccount {
        fn secrets(&self) -> Vec<(&'static str, &Secret)> {
            vec![("Serwis testowy", &self.password)]
        }
    }

    fn with_account(password: &str) -> WithAccount {
        WithAccount { station_name: "RUN1".into(), login: "sp9abc".into(), password: Secret::new(password) }
    }

    /// add-clublog-upload 1.1: konto Club Log w pliku ustawień: tylko zaszyfrowany token, bez
    /// znaku logu; brak sekcji daje wyłączony Club Log.
    #[test]
    fn konto_club_log_w_ustawieniach() {
        use crate::settings::ClubLogSettings;
        let d = tmp("clublog");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(FILE), "()").unwrap();
        let mut s = load_from(&d);
        assert_eq!(s.services.clublog, ClubLogSettings::default());
        s.services.clublog = ClubLogSettings { enabled: true, token: Secret::new("cl_token-123") };
        save_to(&d, &s).unwrap();
        let text = fs::read_to_string(d.join(FILE)).unwrap();
        assert!(!text.contains("cl_token-123"), "{text}");
        assert!(!text.contains("callsign"), "{text}");
        assert_eq!(text.matches("enc:v1:").count(), 1, "{text}");
        assert_eq!(load_from(&d).services.clublog, s.services.clublog);
        let _ = fs::remove_dir_all(&d);
    }

    /// add-eqsl-sync 1.1: konto eQSL w pliku ustawień: login i QTH Nickname jawne, hasło
    /// zaszyfrowane; brak sekcji daje wyłączony eQSL.
    #[test]
    fn konto_eqsl_w_ustawieniach() {
        use crate::settings::{EqslSettings, ServiceLogin};
        let d = tmp("eqsl");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(FILE), "()").unwrap();
        let mut s = load_from(&d);
        assert_eq!(s.services.eqsl, EqslSettings::default());
        s.services.eqsl = EqslSettings {
            login: ServiceLogin { enabled: true, login: "sp9abc".into(), password: Secret::new("eqsl-tajne") },
            qth_nickname: "Dom".into(),
        };
        save_to(&d, &s).unwrap();
        let text = fs::read_to_string(d.join(FILE)).unwrap();
        assert!(!text.contains("eqsl-tajne"), "{text}");
        assert!(text.contains("qth_nickname: \"Dom\""), "{text}");
        assert_eq!(load_from(&d).services.eqsl, s.services.eqsl);
        let _ = fs::remove_dir_all(&d);
    }

    /// add-lotw-sync 3.1: konto LoTW w pliku ustawień: hasło konta i hasło klucza zaszyfrowane,
    /// lokalizacja i katalog TQSL jawne i zapamiętane po ponownym uruchomieniu.
    #[test]
    fn konto_lotw_w_ustawieniach() {
        use crate::settings::{LotwSettings, ServiceLogin};
        let d = tmp("lotw");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(FILE), "()").unwrap();
        let mut s = load_from(&d);
        assert_eq!(s.services.lotw, LotwSettings::default());
        s.services.lotw = LotwSettings {
            login: ServiceLogin { enabled: true, login: "sp9abc".into(), password: Secret::new("lotw-tajne") },
            key_password: Secret::new("klucz-tajne"),
            tqsl_dir: Some("D:/Radio/TrustedQSL".into()),
        };
        save_to(&d, &s).unwrap();
        let text = fs::read_to_string(d.join(FILE)).unwrap();
        assert!(!text.contains("lotw-tajne") && !text.contains("klucz-tajne"), "{text}");
        assert!(text.contains("D:/Radio/TrustedQSL"), "{text}");
        assert_eq!(load_from(&d).services.lotw, s.services.lotw);
        let _ = fs::remove_dir_all(&d);
    }

    /// add-callbook-lookup 2.1: konta callbooków w ustawieniach programu: login jawny, hasło
    /// zaszyfrowane, a brak sekcji `services` w pliku daje wyłączone serwisy.
    #[test]
    fn konta_callbookow_w_ustawieniach() {
        use crate::settings::ServiceLogin;
        use crate::services::ServiceId;
        let d = tmp("callbook");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(FILE), "(multi_op:true)").unwrap();
        let s = load_from(&d);
        assert!(s.multi_op);
        assert_eq!(s.services, Default::default());
        assert!(ServiceId::ALL.iter().filter(|id| id.is_callbook()).all(|id| !id.account(&s).config.enabled));

        let mut s = s;
        s.services.hamqth = ServiceLogin { enabled: true, login: "sp9abc".into(), password: Secret::new("tajne123") };
        save_to(&d, &s).unwrap();
        let text = fs::read_to_string(d.join(FILE)).unwrap();
        assert!(!text.contains("tajne123"), "{text}");
        assert!(text.contains("login: \"sp9abc\""), "{text}");
        let loaded = load_from(&d);
        assert_eq!(loaded.services.hamqth, s.services.hamqth);
        let cfg = ServiceId::HamQth.account(&loaded).config;
        assert!(cfg.enabled && cfg.has_credentials);
        let qrz = ServiceId::Qrz.account(&loaded).config;
        assert!(!qrz.enabled && !qrz.has_credentials);
        let _ = fs::remove_dir_all(&d);
    }

    /// Scenariusze „Podgląd pliku ustawień” i „Hasło w pliku ustawień”: login jawny, hasło
    /// zaszyfrowane, ponowny odczyt daje to samo hasło.
    #[test]
    fn haslo_zaszyfrowane_w_pliku_ustawien() {
        let d = tmp("haslo");
        write(&d, &with_account("tajne123")).unwrap();
        let text = fs::read_to_string(d.join(FILE)).unwrap();
        assert!(!text.contains("tajne123"), "{text}");
        assert!(text.contains("login: \"sp9abc\""), "{text}");
        assert!(text.contains("password: \"enc:v1:"), "{text}");
        assert!(d.join(crate::secret::KEY_FILE).is_file());
        assert_eq!(read::<WithAccount>(&d), with_account("tajne123"));
        fs::remove_dir_all(d).unwrap();
    }

    /// Scenariusze „Plik ustawień na innym komputerze” i „Nie da się odszyfrować hasła”:
    /// hasło niewpisane, reszta ustawień działa, WARN z nazwą serwisu bez jawnej wartości,
    /// a zapis zostawia zaszyfrowany tekst.
    #[test]
    fn plik_ustawien_bez_klucza() {
        use crate::applog::Level;
        let d = tmp("bez-klucza");
        write(&d, &with_account("tajne123")).unwrap();
        let encrypted = fs::read_to_string(d.join(FILE)).unwrap();
        let other = tmp("inny-komputer");
        fs::create_dir_all(&other).unwrap();
        fs::copy(d.join(FILE), other.join(FILE)).unwrap();
        let warn = || crate::applog::with(|l| l.shown(Level::Debug).filter(|e| e.level == Level::Warn && e.text.contains("Serwis testowy")).count());
        let before = warn();
        let s: WithAccount = read(&other);
        assert!(s.password.is_unavailable() && s.password.expose().is_none());
        assert_eq!((s.station_name.as_str(), s.login.as_str()), ("RUN1", "sp9abc"));
        assert!(warn() > before);
        write(&other, &s).unwrap();
        assert_eq!(fs::read_to_string(other.join(FILE)).unwrap(), encrypted, "zaszyfrowany tekst bez zmian");
        assert!(!other.join(crate::secret::KEY_FILE).exists());
        // Klucz z innej instalacji: tak samo.
        write(&other, &with_account("inne")).unwrap();
        fs::copy(d.join(FILE), other.join(FILE)).unwrap();
        assert!(read::<WithAccount>(&other).password.is_unavailable());
        assert!(crate::applog::with(|l| l.shown(Level::Debug).all(|e| !e.text.contains("tajne123"))), "żaden wpis bez hasła");
        for dir in [d, other] {
            fs::remove_dir_all(dir).unwrap();
        }
    }

    /// 5.3: utworzenie klucza kopii programu daje wpis INFO.
    #[test]
    fn wpis_o_utworzeniu_klucza() {
        use crate::applog::Level;
        let d = tmp("nowy-klucz");
        let path = d.join(crate::secret::KEY_FILE).display().to_string();
        let created = || crate::applog::with(|l| l.shown(Level::Debug).filter(|e| e.level == Level::Info && e.text.contains(&path)).count());
        write(&d, &with_account("")).unwrap();
        assert_eq!(created(), 0, "pusty sekret nie tworzy klucza");
        write(&d, &with_account("tajne123")).unwrap();
        write(&d, &with_account("tajne456")).unwrap();
        assert_eq!(created(), 1, "jeden wpis, klucz tworzony raz");
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn zapis_i_odczyt() {
        let d = tmp("zapis");
        let mut s = Settings::default().upgraded(Lang::Pl);
        s.station_name = "RUN1".into();
        s.last_profiles.insert(uuid::Uuid::now_v7(), uuid::Uuid::now_v7());
        s.single_layout.dock.close(WindowKind::Map);
        save_to(&d, &s).unwrap();
        assert_eq!(load_from(&d), s);
        assert!(!d.join("settings.ron.tmp").exists());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn pierwszy_start_obok_ustawien_hlog() {
        // Katalog danych systemu z ustawieniami HLog (ostatni log) i magazynem eframe, bez OxiLog.
        let root = tmp("obok-hlog");
        let hlog = root.join("hlog");
        fs::create_dir_all(&hlog).unwrap();
        fs::write(hlog.join(FILE), r#"(version:3,station_name:"RUN1",last_log:Some("/x/log.hlog"))"#).unwrap();
        fs::write(hlog.join("app.ron"), r#"{"hlog.settings": "(station_name:\"RUN1\")"}"#).unwrap();
        let d = root.join(DIR);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("app.ron"), r#"{"hlog.settings": "(station_name:\"RUN1\")"}"#).unwrap();

        let s = load_from(&d);
        assert_eq!(s, Settings::default(), "bez importu ustawień HLog i eframe");
        assert_eq!(s.last_log, None, "bez ostatniego logu HLog");
        assert!(!d.join(FILE).exists(), "odczyt niczego nie zapisuje");

        // Zapis ustawień OxiLog i ponowny odczyt; ustawienia HLog bez zmian.
        let mut s = s;
        s.station_name = "RUN2".into();
        save_to(&d, &s).unwrap();
        assert_eq!(load_from(&d).station_name, "RUN2");
        assert!(fs::read_to_string(hlog.join(FILE)).unwrap().contains("RUN1"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn katalog_danych_oxilog() {
        assert_eq!(DIR, "oxilog");
        if let Some(d) = dir() {
            assert_eq!(d.file_name().unwrap(), "oxilog");
        }
    }

    #[test]
    fn stare_ustawienia_bez_radia() {
        // Plik sprzed add-rig-control: bez pola `rig`, pozostałe pola wczytane.
        let d = tmp("bez-radia");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(FILE), r#"(version:3,window_mode:Single,lang:Some(pl),station_name:"RUN1",multi_op:false,last_log:None)"#).unwrap();
        let s = load_from(&d);
        assert_eq!(s.station_name, "RUN1");
        assert_eq!(s.rig, crate::rig::RigSettings::default());
        assert!(!s.rig.enabled, "sterowanie radiem domyślnie wyłączone");
        assert_eq!((s.rig.host.as_str(), s.rig.port, s.rig.poll_ms), ("localhost", 4532, 500));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn stare_ustawienia_bez_clustera() {
        // Plik sprzed add-dx-cluster: bez pola `cluster`, pozostałe pola wczytane.
        let d = tmp("bez-clustera");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(FILE), r#"(version:3,station_name:"RUN1",rig:(enabled:true,host:"localhost",port:4532,poll_ms:500))"#).unwrap();
        let s = load_from(&d);
        assert!(s.rig.enabled);
        assert_eq!(s.cluster, crate::cluster::ClusterSettings::default());
        assert!(s.cluster.servers.iter().all(|s| !s.connect_on_start), "bez łączenia przy starcie");
        assert_eq!(s.cluster.server(1).map(|s| s.name.as_str()), Some("SOTA"));
        fs::remove_dir_all(&d).unwrap();
        // Zapis z pierwszej wersji karty Cluster: serwery bez numerów, pole `active`.
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(FILE), r#"(cluster:(servers:[(name:"A",host:"a.example",port:7300,login:""),(name:"B",host:"b.example",port:23,login:"SP9ABC")],active:Some(1),connect_on_start:true))"#).unwrap();
        let s = load_from(&d);
        assert_eq!(s.cluster.servers.iter().map(|s| (s.id, s.name.as_str())).collect::<Vec<_>>(), [(1, "A"), (2, "B")]);
        assert_eq!(s.cluster.server(2).map(|s| (s.port, s.login.as_str())), Some((23, "SP9ABC")));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn stare_ustawienia_bez_band_map() {
        let d = tmp("bez-band-map");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(FILE), r#"(version:3,station_name:"RUN1")"#).unwrap();
        assert_eq!(load_from(&d).band_map, crate::bandmap::BandMapSettings::default());
        // Zapisana rozpiętość wraca po ponownym uruchomieniu.
        let mut s = load_from(&d);
        s.band_map.zoom("20M", 350_000, true);
        save_to(&d, &s).unwrap();
        assert_eq!(load_from(&d).band_map.span("20M", 350_000), 20_000);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn stare_ustawienia_bez_laczenia_z_internetem() {
        let d = tmp("bez-online");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(FILE), r#"(version:3,station_name:"RUN1")"#).unwrap();
        let mut s = load_from(&d);
        assert!(s.internet, "brak pola w pliku: łączenie z internetem włączone");
        assert_eq!(s.station_name, "RUN1");
        s.internet = false;
        save_to(&d, &s).unwrap();
        assert!(fs::read_to_string(d.join(FILE)).unwrap().contains("internet: false"));
        assert!(!load_from(&d).internet);
        fs::remove_dir_all(d).unwrap();
    }

    /// add-online-services D4: dawne pole `online_data` nie psuje odczytu i nie jest przenoszone.
    #[test]
    fn dawne_pole_online_data_pomijane() {
        let d = tmp("dawne-online");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(FILE), r#"(version:3,station_name:"RUN1",online_data:false,multi_op:true)"#).unwrap();
        let s = load_from(&d);
        assert_eq!((s.station_name.as_str(), s.multi_op, s.internet), ("RUN1", true, true));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn stare_ustawienia_bez_zapamietanych_profili() {
        let d = tmp("bez-profili");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(FILE), "(lang:Some(en))").unwrap();
        let s = load_from(&d);
        assert_eq!(s.lang, Some(Lang::En));
        assert!(s.last_profiles.is_empty());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn brak_plikow_daje_ustawienia_domyslne() {
        assert_eq!(load_from(&tmp("brak")), Settings::default());
    }

    #[test]
    fn uszkodzony_plik_daje_ustawienia_domyslne() {
        let d = tmp("uszkodzony");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(FILE), "(version: 3, window_mode: ").unwrap();
        assert_eq!(load_from(&d), Settings::default());
        fs::remove_dir_all(d).unwrap();
    }
}
