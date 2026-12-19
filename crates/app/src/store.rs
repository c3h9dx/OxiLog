//! Zapis ustawień tej kopii programu w pliku RON (design.md D5).
//!
//! Plik `settings.ron` leży w katalogu danych programu (`<katalog danych>/hlog/`). Gdy go nie
//! ma, program raz importuje ustawienia z magazynu eframe wersji egui (`app.ron`), którego
//! nie zmienia.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::dock::Dock;
use crate::settings::{Layout, SETTINGS_KEY, Settings};

const FILE: &str = "settings.ron";

/// Katalog danych programu.
pub fn dir() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("hlog"))
}

/// Plik magazynu eframe wersji egui względem katalogu danych programu.
fn eframe_file(dir: &Path) -> PathBuf {
    if cfg!(windows) { dir.join("data").join("app.ron") } else { dir.join("app.ron") }
}

/// Ustawienia z katalogu: zapisane, zaimportowane z wersji egui albo domyślne. Uszkodzony
/// plik daje ustawienia domyślne, a nie błąd (program ma wystartować).
pub fn load_from(dir: &Path) -> Settings {
    let mut s: Settings = match fs::read_to_string(dir.join(FILE)) {
        Ok(text) => ron::from_str(&text).unwrap_or_default(),
        Err(_) => fs::read_to_string(eframe_file(dir)).ok().and_then(|t| import(&t)).unwrap_or_default(),
    };
    s.cluster.assign_ids();
    s
}

/// Ustawienia z magazynu eframe: wszystko poza układem podokien MDI, którego model się zmienił;
/// tryb jednookienkowy startuje z układem ramek domyślnym.
fn import(app_ron: &str) -> Option<Settings> {
    let map: HashMap<String, String> = ron::from_str(app_ron).ok()?;
    let mut s: Settings = ron::from_str(map.get(SETTINGS_KEY)?).ok()?;
    let dock = Dock::default();
    s.single_layout = Layout { open: dock.panes().into_iter().collect(), dock, ..Layout::default() };
    Some(s)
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

/// Czy plik ustawień już istnieje. Bez niego program zapisuje ustawienia zaraz po starcie, żeby
/// import z wersji egui odbył się tylko raz.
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
    use crate::geom::{Rect, pos2, vec2};
    use crate::i18n::Lang;
    use crate::settings::{WindowKind, WindowMode};

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("hlog-store-{name}-{}", std::process::id()));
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
    fn import_z_wersji_egui() {
        let d = tmp("import");
        let app = eframe_file(&d);
        fs::create_dir_all(app.parent().unwrap()).unwrap();
        // Magazyn eframe: mapa klucz → tekst RON; ustawienia z wersji 2 (podokna MDI).
        let settings = r#"(version:2,window_mode:Multi,lang:Some(pl),station_name:"RUN1",multi_op:true,last_log:Some("/x/log.hlog"),single_layout:(open:[Log],rects:{Log:(min:(x:1.0,y:2.0),max:(x:301.0,y:202.0))},main:None),multi_layout:(open:[Log,Map],rects:{Log:(min:(x:830.0,y:256.0),max:(x:1730.0,y:676.0))},main:None))"#;
        let original = format!("{{\n    \"egui\": \"()\",\n    \"hlog.settings\": {:?},\n}}", settings);
        fs::write(&app, &original).unwrap();

        let s = load_from(&d);
        assert_eq!(s.window_mode, WindowMode::Multi);
        assert_eq!(s.lang, Some(Lang::Pl));
        assert_eq!(s.station_name, "RUN1");
        assert!(s.multi_op);
        assert_eq!(s.last_log, Some(PathBuf::from("/x/log.hlog")));
        assert_eq!(s.multi_layout.rects[&WindowKind::Log], Rect::from_min_size(pos2(830.0, 256.0), vec2(900.0, 420.0)));
        assert!(s.single_layout.rects.is_empty(), "układ MDI nie jest przenoszony");
        assert_eq!(s.single_layout.dock, Dock::default());
        assert_eq!(fs::read_to_string(&app).unwrap(), original, "app.ron bez zmian");
        assert!(!d.join(FILE).exists(), "import niczego nie zapisuje");
        fs::remove_dir_all(d).unwrap();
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
