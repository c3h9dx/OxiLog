//! Zapis ustawień tej kopii programu w pliku RON (design.md D5).
//!
//! Plik `settings.ron` leży w katalogu danych programu (`<katalog danych>/oxilog/`). Gdy go nie
//! ma, program startuje z ustawieniami domyślnymi. Ustawień HLog ani magazynu eframe wersji egui
//! nie importuje (rename-project-to-oxilog).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::settings::Settings;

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
    let mut s: Settings = fs::read_to_string(dir.join(FILE)).ok().and_then(|text| ron::from_str(&text).ok()).unwrap_or_default();
    s.cluster.assign_ids();
    s
}

/// Zapis atomowy: plik tymczasowy i zmiana nazwy, więc przerwany zapis nie psuje ustawień.
pub fn save_to(dir: &Path, s: &Settings) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let text = ron::ser::to_string_pretty(s, ron::ser::PrettyConfig::default()).map_err(io::Error::other)?;
    let tmp = dir.join(format!("{FILE}.tmp"));
    fs::write(&tmp, text)?;
    fs::rename(tmp, dir.join(FILE))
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
    fn stare_ustawienia_bez_pobierania_danych() {
        let d = tmp("bez-online");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(FILE), r#"(version:3,station_name:"RUN1")"#).unwrap();
        let mut s = load_from(&d);
        assert!(s.online_data, "brak pola w starym pliku: pobieranie włączone");
        assert_eq!(s.station_name, "RUN1");
        s.online_data = false;
        save_to(&d, &s).unwrap();
        assert!(fs::read_to_string(d.join(FILE)).unwrap().contains("online_data: false"));
        assert!(!load_from(&d).online_data);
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
