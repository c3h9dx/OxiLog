//! Zasoby pliku wykonywalnego: ikona `oxilog.exe` na Windows (add-app-icon D4).

fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/icon.ico");
        if let Err(e) = res.compile() {
            panic!("zasoby Windows (ikona): {e}");
        }
    }
}
