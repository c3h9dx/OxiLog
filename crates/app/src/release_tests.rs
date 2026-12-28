//! Skrypty przygotowania wydania (add-self-update D4, D9). Wydanie powstaje na Linuksie, więc
//! testy działają na Linuksie i macOS.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FILES: [&str; 3] = ["Cargo.toml", "crates/app/packager-linux.toml", "crates/app/packager-windows.toml"];
const SUFFIXES: [&str; 3] = ["macos-arm64.app.tar.gz", "linux-x64.AppImage", "windows-x64-setup.exe"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Dir(PathBuf);

impl Dir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("oxilog-release-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.0.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn script(name: &str, args: &[&str]) -> Output {
    Command::new(root().join("scripts").join(name)).args(args).output().unwrap()
}

fn stderr(output: &Output) -> String {
    assert!(!output.status.success(), "skrypt powinien zakończyć się błędem");
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Wersja repozytorium jest wszędzie taka sama, a niezgodny plik jest nazwany w błędzie.
#[test]
fn wersja_z_tagu() {
    let current = format!("v{}", env!("CARGO_PKG_VERSION"));
    let output = script("check-version.sh", &[&current]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));

    for wrong in FILES {
        let dir = Dir::new();
        for file in FILES {
            let version = if file == wrong { "0.1.0" } else { "0.2.0" };
            // Wersje zależności nie mogą się liczyć.
            dir.write(file, &format!("[x]\nversion = \"{version}\"\n[y]\nversion = \"9.9.9\"\n"));
        }
        let errors = stderr(&script("check-version.sh", &["v0.2.0", dir.0.to_str().unwrap()]));
        assert_eq!(errors.lines().count(), 1, "{errors}");
        assert!(errors.contains(wrong) && errors.contains("0.1.0"), "{errors}");
    }
    assert!(stderr(&script("check-version.sh", &["0.2.0"])).contains("nie zaczyna się od v"));
}

const CHANGELOG: &str = "# Lista zmian\n\n## [Unreleased]\n\n- później\n\n## [0.2.0] - 2027-01-02\n\n### Dodano\n\n- \"Nowość\" i żółć\n\n## [0.1.0]\n\n- początek\n";

fn packages() -> Dir {
    let dir = Dir::new();
    dir.write("CHANGELOG.md", CHANGELOG);
    for suffix in SUFFIXES {
        dir.write(&format!("OxiLog-0.2.0-{suffix}"), "paczka");
        dir.write(&format!("OxiLog-0.2.0-{suffix}.sig"), "cG9kcGlz\n");
    }
    dir
}

fn manifest(dir: &Dir, version: &str) -> Output {
    script("release-manifest.py", &[version, dir.0.to_str().unwrap(), dir.0.join("CHANGELOG.md").to_str().unwrap()])
}

/// Program czyta opis przygotowany przez skrypt i znajduje w nim paczkę o oczekiwanej nazwie.
#[test]
fn opis_wydania() {
    let dir = packages();
    let output = manifest(&dir, "0.2.0");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let body = std::fs::read(dir.0.join("latest.json")).unwrap();
    let checked = crate::updates::tests::check_manifest(body).unwrap();
    let update = checked.update.unwrap();
    assert_eq!((checked.latest.as_str(), update.body.as_deref()), ("0.2.0", Some("### Dodano\n\n- \"Nowość\" i żółć")));
    assert_eq!(update.signature, "cG9kcGlz");
    let expected = format!("https://github.com/c3h9dx/OxiLog/releases/download/v0.2.0/{}", crate::updates::package_name("0.2.0"));
    assert_eq!(update.download_url.as_str(), expected);
}

#[test]
fn niepelne_wydanie() {
    let dir = packages();
    assert!(stderr(&manifest(&dir, "0.3.0")).contains("nie ma opisu wersji 0.3.0"));
    for suffix in SUFFIXES {
        for missing in [format!("OxiLog-0.2.0-{suffix}"), format!("OxiLog-0.2.0-{suffix}.sig")] {
            let dir = packages();
            std::fs::remove_file(dir.0.join(&missing)).unwrap();
            assert!(stderr(&manifest(&dir, "0.2.0")).contains(&missing));
            assert!(!dir.0.join("latest.json").exists());
        }
    }
}
