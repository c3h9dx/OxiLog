//! Ikona programu wbudowana w plik wykonywalny (add-app-icon, D2 i D3).
//! Źródłem jest `assets/icon.icns`; pliki pochodne odtwarza `assets/make-icons.sh`.

use std::sync::OnceLock;

use iced::window;

/// Ikona okien: PNG 256×256 RGBA.
const WINDOW_PNG: &[u8] = include_bytes!("../../../assets/icon-256.png");

/// Ikona okien, liczona raz; `None` (z wpisem WARN) gdy danych nie da się odczytać.
pub fn window_icon() -> Option<window::Icon> {
    static ICON: OnceLock<Option<window::Icon>> = OnceLock::new();
    ICON.get_or_init(|| icon_or_log(WINDOW_PNG)).clone()
}

fn icon_or_log(data: &[u8]) -> Option<window::Icon> {
    match decode(data).and_then(|(rgba, w, h)| window::icon::from_rgba(rgba, w, h).map_err(|e| e.to_string())) {
        Ok(icon) => Some(icon),
        Err(e) => {
            crate::applog::warn("app", format!("Cannot load the program icon: {e}"));
            None
        }
    }
}

/// PNG do pikseli RGBA 8 bit (ikona ma kanał alfa).
fn decode(data: &[u8]) -> Result<(Vec<u8>, u32, u32), String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(data));
    decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("zbyt duży obraz")?];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    if info.color_type != png::ColorType::Rgba {
        return Err(format!("{:?}", info.color_type));
    }
    buf.truncate(info.buffer_size());
    Ok((buf, info.width, info.height))
}

/// Ikona Docka także bez pakietu `.app` (np. `cargo run`); wywołać w wątku głównym.
#[cfg(target_os = "macos")]
pub fn set_dock_icon() {
    use objc2::MainThreadMarker;
    use objc2::AllocAnyThread;
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;
    const ICNS: &[u8] = include_bytes!("../../../assets/icon.icns");
    let Some(mtm) = MainThreadMarker::new() else { return };
    let data = NSData::with_bytes(ICNS);
    match NSImage::initWithData(NSImage::alloc(), &data) {
        Some(image) => unsafe { NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&image)) },
        None => crate::applog::warn("app", "Cannot load the program icon: icon.icns"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::applog::Level;

    #[test]
    fn ikona_okien_256_z_alfa() {
        let (rgba, w, h) = decode(WINDOW_PNG).unwrap();
        assert_eq!((w, h, rgba.len()), (256, 256, 256 * 256 * 4));
        assert!(rgba.chunks(4).any(|p| p[3] == 0), "przezroczyste tło");
        assert!(window_icon().is_some());
    }

    #[test]
    fn uszkodzona_ikona_bez_ikony_z_wpisem() {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        let mut bad = WINDOW_PNG[..200].to_vec();
        bad.extend_from_slice(format!("uszkodzone {}", std::process::id()).as_bytes());
        assert!(icon_or_log(&bad).is_none());
        assert!(icon_or_log(b"nie png").is_none());
        let n = crate::applog::with(|l| l.shown(Level::Warn).filter(|e| e.source == "app" && e.text.starts_with("Cannot load the program icon: ")).count());
        assert!(n >= 2);
    }

    #[test]
    fn plik_ico_z_czterema_rozmiarami() {
        let ico: &[u8] = include_bytes!("../../../assets/icon.ico");
        let u16le = |i: usize| u16::from_le_bytes([ico[i], ico[i + 1]]);
        let u32le = |i: usize| u32::from_le_bytes(ico[i..i + 4].try_into().unwrap());
        assert_eq!((u16le(0), u16le(2), u16le(4)), (0, 1, 4), "nagłówek ICO, 4 obrazy");
        let mut sizes = Vec::new();
        for k in 0..4 {
            let e = 6 + 16 * k;
            let (len, off) = (u32le(e + 8) as usize, u32le(e + 12) as usize);
            let (rgba, w, h) = decode(&ico[off..off + len]).unwrap();
            assert_eq!(w, h);
            assert_eq!(u32::from(ico[e]).max(if w == 256 { 0 } else { 1 }), w % 256, "wpis {k}: szerokość w katalogu");
            assert_eq!(rgba.len() as u32, w * h * 4);
            sizes.push(w);
        }
        assert_eq!(sizes, [16, 32, 48, 256]);
    }
}
