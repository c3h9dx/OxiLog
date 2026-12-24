//! Arkusz naklejek QSL jako PDF w rzeczywistych wymiarach (add-qsl-label-printing D3).
//! Teksty są po angielsku, bo trafiają do korespondenta, a czcionka jest wbudowana, więc układ
//! nie zależy od komputera.

use std::sync::LazyLock;

use krilla::Document;
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::metadata::Metadata;
use krilla::page::PageSettings;
use krilla::paint::{Fill, Stroke};
use krilla::surface::Surface;
use krilla::text::{Font, TextDirection};

use crate::qsl_labels::{CONTACTS_MAX, Code, Label, PAGE, QR_CONTACTS_MAX, QR_QUIET, Qr, Sheet, mm};

/// Odstęp tekstu od brzegu naklejki w milimetrach.
const PAD: f32 = 3.0;
/// Odległości linii tekstu w punktach: znak, potwierdzenie, nagłówek tabeli, wiersz tabeli i stopka.
/// Na niskiej naklejce maleją razem z czcionkami.
const CALL_LINE: f32 = 9.0;
const NOTE_LINE: f32 = 8.0;
const HEAD_LINE: f32 = 9.0;
const ROW_LINE: f32 = 9.2;
const FOOT_LINE: f32 = 9.5;
const NOTE_SIZE: f32 = 6.5;
/// Najmniejszy odstęp między tekstami w jednej linii.
const GAP: f32 = 4.0;
/// Początki kolumn jako część szerokości: data, UTC, pasmo, emisja, raport.
const COLUMNS: [f32; 5] = [0.0, 0.33, 0.52, 0.70, 0.89];

/// Łączności na naklejce o wysokości `height` milimetrów.
pub fn capacity(height: f32) -> usize {
    let free = mm(height) - 2.0 * mm(PAD) - CALL_LINE - HEAD_LINE - FOOT_LINE;
    ((free / ROW_LINE) as usize).clamp(1, CONTACTS_MAX)
}

/// Tabela naklejki z kodem QR: największa czcionka, odstęp wierszy względem niej, odstęp kolumn
/// w znakach i granice szerokości kolumn w znakach (add-qsl-label-qr-code D4).
const QR_TABLE: f32 = 7.5;
const QR_ROW: f32 = 1.2;
const QR_COLUMN_GAP: f32 = 0.6;
const QR_COLUMN_MIN: usize = 3;
const QR_COLUMN_MAX: [usize; 5] = [10, 5, 4, 5, 3];
/// Linie poza tabelą: znak, manager, „PSE QSL” i znak stacji.
const QR_LINE: f32 = 9.0;

/// Łączności na naklejce z kodem QR o wysokości `height` milimetrów; miejsce liczone z managerem.
pub fn qr_capacity(height: f32) -> usize {
    let free = mm(height) - 2.0 * mm(PAD) - 4.0 * QR_LINE;
    ((free / (QR_TABLE * QR_ROW)) as usize).saturating_sub(1).clamp(1, QR_CONTACTS_MAX)
}

/// Pliki czcionek; te same wczytuje iced do podglądu.
pub const BOLD: &[u8] = include_bytes!("../assets/fonts/DejaVuSans-Bold.ttf");
pub const SANS: &[u8] = include_bytes!("../assets/fonts/DejaVuSans.ttf");
pub const MONO: &[u8] = include_bytes!("../assets/fonts/DejaVuSansMono.ttf");

/// Czcionka do rysowania i do mierzenia tekstu.
pub struct Face {
    font: Font,
    /// Ta sama czcionka w oknie.
    pub ui: iced::Font,
    metrics: ttf_parser::Face<'static>,
}

impl Face {
    fn new(data: &'static [u8], ui: iced::Font) -> Self {
        Self { ui, font: Font::new(data.to_vec().into(), 0).expect("wbudowana czcionka"), metrics: ttf_parser::Face::parse(data, 0).expect("wbudowana czcionka") }
    }

    /// Wysokość nad linią bazową i cała wysokość linii, względem rozmiaru czcionki.
    pub fn line(&self) -> (f32, f32) {
        let em = f32::from(self.metrics.units_per_em());
        let up = f32::from(self.metrics.ascender()) / em;
        (up, up - f32::from(self.metrics.descender()) / em)
    }

    fn width(&self, text: &str, size: f32) -> f32 {
        // Znak spoza czcionki jest rysowany jako glif 0.
        let glyph = |c| self.metrics.glyph_index(c).unwrap_or(ttf_parser::GlyphId(0));
        let units: u32 = text.chars().filter_map(|c| self.metrics.glyph_hor_advance(glyph(c))).map(u32::from).sum();
        units as f32 * size / f32::from(self.metrics.units_per_em())
    }
}

struct Faces {
    bold: Face,
    sans: Face,
    mono: Face,
}

static FACES: LazyLock<Faces> = LazyLock::new(|| Faces {
    bold: Face::new(BOLD, iced::Font { weight: iced::font::Weight::Bold, ..iced::Font::with_name("DejaVu Sans") }),
    sans: Face::new(SANS, iced::Font::with_name("DejaVu Sans")),
    mono: Face::new(MONO, iced::Font::with_name("DejaVu Sans Mono")),
});

/// Tekst na swoim miejscu, w punktach od lewego górnego rogu naklejki.
pub struct Item {
    pub face: &'static Face,
    pub text: String,
    pub x: f32,
    pub baseline: f32,
    pub size: f32,
}

impl Item {
    /// Tekst od `x`, zmniejszony tak, żeby zmieścił się w `max` punktach.
    fn new(face: &'static Face, text: impl Into<String>, x: f32, baseline: f32, size: f32, max: f32) -> Self {
        let text = text.into();
        let size = size * (max / face.width(&text, size).max(0.1)).min(1.0);
        Self { face, text, x, baseline, size }
    }

    fn width(&self) -> f32 {
        self.face.width(&self.text, self.size)
    }

    /// Dosuwa koniec tekstu do `right`.
    fn right(mut self, right: f32) -> Self {
        self.x = right - self.width();
        self
    }
}

/// Naklejka do narysowania w PDF i w oknie, w punktach od jej lewego górnego rogu.
pub struct Drawing {
    pub texts: Vec<Item>,
    /// Ciemne prostokąty kodu QR: `x`, `y`, szerokość i wysokość.
    pub code: Vec<[f32; 4]>,
}

/// Układ naklejki o szerokości `w` i wysokości `h` punktów.
pub fn layout(label: &Label, w: f32, h: f32) -> Drawing {
    match &label.qr {
        Qr::Code(code) => {
            let (left, code) = modules(code, w, h);
            // Pół punktu zapasu na zaokrąglenia przed białym marginesem kodu.
            Drawing { texts: texts_beside(label, left - 0.5, h), code }
        }
        Qr::Off | Qr::TooBig => Drawing { texts: texts(label, w, h), code: Vec::new() },
    }
}

/// Lewy brzeg kodu z białym marginesem i jego ciemne prostokąty: po prawej, w środku wysokości.
fn modules(Code { text, module }: &Code, w: f32, h: f32) -> (f32, Vec<[f32; 4]>) {
    let code = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::L).expect("rozmiar sprawdzony przy podziale");
    let (width, module) = (code.width(), mm(*module));
    let side = (width + 2 * QR_QUIET) as f32 * module;
    let (left, top) = (w - side, (h - side) / 2.0);
    let at = |n: usize| (n + QR_QUIET) as f32 * module;
    let mut out = Vec::new();
    for (row, cells) in code.to_colors().chunks(width).enumerate() {
        let mut col = 0;
        // Ciemne moduły obok siebie to jeden prostokąt, bez szpar przy wygładzaniu.
        for run in cells.chunk_by(|a, b| a == b) {
            if run[0] == qrcode::Color::Dark {
                out.push([left + at(col), top + at(row), run.len() as f32 * module, module]);
            }
            col += run.len();
        }
    }
    (left, out)
}

/// Teksty naklejki z kodem QR, od brzegu do `right` (add-qsl-label-qr-code D4).
fn texts_beside(label: &Label, right: f32, h: f32) -> Vec<Item> {
    let Faces { bold, sans, mono } = &*FACES;
    let key = label.key;
    let left = mm(PAD);
    let inner = right - left;

    // Czcionka tabeli z szerokości, a na niskiej naklejce także z wysokości, razem z resztą tekstów.
    let rows: Vec<[&str; 5]> = label.contacts.iter().map(|c| [&c.date, &c.utc, &c.band, &c.mode, &c.rst].map(String::as_str)).collect();
    let chars: [usize; 5] = std::array::from_fn(|i| rows.iter().map(|r| r[i].chars().count()).max().unwrap_or(0).clamp(QR_COLUMN_MIN, QR_COLUMN_MAX[i]));
    let em = mono.width("0", 1.0);
    let by_width = (inner / ((chars.iter().sum::<usize>() as f32 + 4.0 * QR_COLUMN_GAP) * em)).min(QR_TABLE);
    let lines = QR_LINE * if key.manager.is_empty() { 3.0 } else { 4.0 } + NOTE_LINE;
    let table = (rows.len() + 1) as f32 * QR_ROW;
    let free = h - 2.0 * mm(PAD);
    let even = (free / (lines + table * QR_TABLE)).min(1.0);
    let (scale, size) = if QR_TABLE * even <= by_width { (even, QR_TABLE * even) } else { (((free - table * by_width) / lines).min(1.0), by_width) };

    let mut out = Vec::new();
    let mut line = left + QR_LINE * scale;
    let to = Item::new(sans, "To", left, line, 7.0 * scale, inner);
    let call = left + to.width() + 2.5;
    out.push(to);
    out.push(Item::new(bold, &key.call, call, line, 12.0 * scale, right - call));
    if !key.manager.is_empty() {
        line += QR_LINE * scale;
        out.push(Item::new(bold, format!("via {}", key.manager), left, line, 8.0 * scale, inner));
    }
    line += NOTE_LINE * scale;
    out.push(Item::new(sans, confirming(label), left, line, NOTE_SIZE * scale, inner));
    for (n, cells) in std::iter::once(["Date", "UTC", "Band", "Mode", "RST"]).chain(rows).enumerate() {
        line += size * QR_ROW;
        let mut x = left;
        for (v, chars) in cells.into_iter().zip(chars) {
            out.push(Item::new(if n == 0 { sans } else { mono }, v, x, line, size, chars as f32 * em * size));
            x += (chars as f32 + QR_COLUMN_GAP) * em * size;
        }
    }

    let bottom = h - mm(PAD);
    out.push(Item::new(bold, thanks(label), left, bottom - QR_LINE * scale, 7.0 * scale, inner));
    let station = Item::new(bold, format!("de {}", key.station), left, bottom, 8.0 * scale, inner * 0.7);
    let grid = left + station.width() + GAP;
    out.push(station);
    out.push(Item::new(sans, &key.grid, grid, bottom, 7.0 * scale, right - grid));
    out
}

/// Potwierdzenie łączności dwustronnej: dyplomy uznają tylko takie, a ARRL zaleca podać to na karcie.
fn confirming(label: &Label) -> &'static str {
    if label.contacts.len() == 1 { "Confirming our 2-way QSO" } else { "Confirming our 2-way QSOs" }
}

/// Podziękowanie, gdy ze wszystkich łączności naklejki jest już karta, a inaczej prośba o nią.
fn thanks(label: &Label) -> &'static str {
    if label.contacts.iter().all(|c| c.received) { "TNX QSL" } else { "PSE QSL" }
}

/// Teksty naklejki bez kodu QR.
fn texts(label: &Label, w: f32, h: f32) -> Vec<Item> {
    let Faces { bold, sans, mono } = &*FACES;
    let key = label.key;
    let (left, right) = (mm(PAD), w - mm(PAD));
    let inner = right - left;
    let mut out = Vec::new();
    let lines = CALL_LINE + NOTE_LINE + HEAD_LINE + label.contacts.len() as f32 * ROW_LINE + FOOT_LINE;
    let scale = ((h - 2.0 * mm(PAD)) / lines).min(1.0);

    // Znak dostaje miejsce, które zostawi manager, ale nie mniej niż połowę linii.
    let top = mm(PAD) + CALL_LINE * scale;
    let mut free = inner;
    if !key.manager.is_empty() {
        let via = Item::new(bold, format!("via {}", key.manager), left, top, 8.0 * scale, inner / 2.0 - GAP).right(right);
        free = via.x - GAP - left;
        out.push(via);
    }
    let to = Item::new(sans, "To", left, top, 7.0 * scale, free);
    let call = left + to.width() + 2.5;
    out.push(to);
    out.push(Item::new(bold, &key.call, call, top, 12.0 * scale, left + free - call));

    let cols = COLUMNS.map(|c| left + c * inner);
    let limit = |i: usize| cols.get(i + 1).map_or(right, |next| next - 2.0) - cols[i];
    let note = top + NOTE_LINE * scale;
    out.push(Item::new(sans, confirming(label), left, note, NOTE_SIZE * scale, inner));
    let mut line = note + HEAD_LINE * scale;
    for (i, name) in ["Date", "UTC", "Band", "Mode", "RST"].into_iter().enumerate() {
        out.push(Item::new(sans, name, cols[i], line, 6.0 * scale, limit(i)));
    }
    for c in label.contacts {
        line += ROW_LINE * scale;
        for (i, v) in [&c.date, &c.utc, &c.band, &c.mode, &c.rst].into_iter().enumerate() {
            out.push(Item::new(mono, v, cols[i], line, 7.5 * scale, limit(i)));
        }
    }

    let bottom = h - mm(PAD);
    let qsl = Item::new(bold, thanks(label), left, bottom, 7.0 * scale, inner / 2.0).right(right);
    let free = qsl.x - left - 2.0 * GAP;
    let station = Item::new(bold, format!("de {}", key.station), left, bottom, 8.0 * scale, free * 0.65);
    let grid = left + station.width() + GAP;
    out.push(Item::new(sans, &key.grid, grid, bottom, 7.0 * scale, qsl.x - GAP - grid));
    out.push(station);
    out.push(qsl);
    out
}

fn outline(s: &mut Surface, x: f32, y: f32, w: f32, h: f32) -> Result<(), String> {
    let mut path = PathBuilder::new();
    path.push_rect(Rect::from_xywh(x, y, w, h).ok_or("invalid label size")?);
    s.set_fill(None);
    s.set_stroke(Some(Stroke { paint: rgb::Color::new(110, 110, 110).into(), width: 0.4, ..Default::default() }));
    s.draw_path(&path.finish().ok_or("invalid label size")?);
    s.set_stroke(None);
    s.set_fill(Some(Fill::default()));
    Ok(())
}

/// Strony z zawartością miejsc, w kolejności; `draw` rysuje miejsce o rogu `x`, `y` w punktach.
fn document<T>(sheet: &Sheet, (dx, dy): (f32, f32), slots: &[T], draw: impl Fn(&mut Surface, &T, f32, f32) -> Result<(), String>) -> Result<Vec<u8>, String> {
    let mut doc = Document::new();
    doc.set_metadata(Metadata::new().title("OxiLog QSL labels".into()));
    let settings = PageSettings::from_wh(mm(PAGE.0), mm(PAGE.1)).ok_or("invalid page size")?;
    for slots in slots.chunks(sheet.count()) {
        let mut page = doc.start_page_with(settings.clone());
        let mut surface = page.surface();
        for (n, slot) in slots.iter().enumerate() {
            let (x, y) = sheet.at(n);
            draw(&mut surface, slot, mm(x + dx), mm(y + dy))?;
        }
        surface.finish();
        page.finish();
    }
    doc.finish().map_err(|e| format!("{e:?}"))
}

/// Arkusze z naklejkami od wolnego miejsca `start` (od 0); wcześniejsze miejsca są puste.
pub fn labels(sheet: &Sheet, offset: (f32, f32), start: usize, labels: &[Label]) -> Result<Vec<u8>, String> {
    let slots: Vec<Option<&Label>> = std::iter::repeat_n(None, start).chain(labels.iter().map(Some)).collect();
    document(sheet, offset, &slots, |s, label, x, y| {
        let Some(label) = label else { return Ok(()) };
        let Drawing { texts, code } = layout(label, mm(sheet.width), mm(sheet.height));
        if !code.is_empty() {
            let mut path = PathBuilder::new();
            for [left, top, w, h] in code {
                path.push_rect(Rect::from_xywh(x + left, y + top, w, h).ok_or("invalid QR code size")?);
            }
            s.set_fill(Some(Fill::default()));
            s.draw_path(&path.finish().ok_or("invalid QR code size")?);
        }
        for i in texts {
            s.draw_text(Point::from_xy(x + i.x, y + i.baseline), i.face.font.clone(), i.size, &i.text, false, TextDirection::LeftToRight);
        }
        Ok(())
    })
}

/// Strona próbna: same obrysy naklejek.
pub fn test_page(sheet: &Sheet, offset: (f32, f32)) -> Result<Vec<u8>, String> {
    document(sheet, offset, &vec![(); sheet.count()], |s, (), x, y| outline(s, x, y, mm(sheet.width), mm(sheet.height)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::qsl_labels::tests::{at, card};
    use crate::qsl_labels::{L7160, LabelFormat, LabelSettings, groups, labels as split};
    use oxilog_core::Qso;
    use oxilog_core::model::CardVia;

    const NARROW: Sheet = Sheet { width: 40.0, height: 20.0, cols: 1, rows: 1, left: 0.0, top: 0.0, step_x: 40.0, step_y: 20.0 };

    fn items(cards: &[Qso], sheet: &Sheet) -> Vec<Item> {
        let groups = groups(cards);
        let labels = split(&groups, &settings(sheet, false));
        assert_eq!(labels.len(), 1);
        let Drawing { texts, code } = layout(&labels[0], mm(sheet.width), mm(sheet.height));
        assert!(code.is_empty());
        check(&texts, sheet);
        texts
    }

    fn settings(sheet: &Sheet, qr: bool) -> LabelSettings {
        LabelSettings { format: LabelFormat::Custom, custom: *sheet, qr, ..Default::default() }
    }

    /// Kod odczytany z obrazu naklejki w rozdzielczości drukarki laserowej (600 dpi).
    fn scan(d: &Drawing, sheet: &Sheet) -> String {
        let px = |v: f32| (v * 600.0 / 72.0).round() as usize;
        let (w, h) = (px(mm(sheet.width)), px(mm(sheet.height)));
        let mut pixels = vec![255u8; w * h];
        for [x, y, width, height] in &d.code {
            for row in px(*y)..px(y + height) {
                pixels[row * w + px(*x)..row * w + px(x + width)].fill(0);
            }
        }
        let mut image = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| pixels[y * w + x]);
        let grids = image.detect_grids();
        assert_eq!(grids.len(), 1);
        grids[0].decode().unwrap().1
    }

    /// „Pełna naklejka”: kod z danymi tej naklejki, a teksty poza kodem i jego białym marginesem.
    #[test]
    fn naklejka_z_kodem_qr() {
        let wide = Sheet { width: 99.1, height: 33.9, ..L7160 };
        for (sheet, count) in [(L7160, 3), (wide, 3), (NARROW, 1), (Sheet { width: 99.1, ..NARROW }, 1), (Sheet { height: 30.0, ..L7160 }, 2)] {
            for (call, manager, station, mode) in [("DL1ABC", None, "SP9XYZ", "CW"), ("DL1ABC", Some("DL9XYZ"), "SP9XYZ", "FT8"), ("VP2E/SP9WMW", Some("SP9ZZZ/M"), "SP9XYZ/P", "OLIVIA 16/500")] {
                let cards: Vec<Qso> = (0..count)
                    .map(|m| {
                        let mut q = at(card(call, &format!("2026-12-01T10:0{m}"), None, manager), station, "KN09AB");
                        (q.band, q.mode, q.rst_sent) = (Some("20m".into()), mode.into(), Some("599".into()));
                        q
                    })
                    .collect();
                let groups = groups(&cards);
                let labels = split(&groups, &settings(&sheet, true));
                // Na najmniejszej naklejce kod długich znaków może się nie zmieścić.
                if sheet.width == NARROW.width && labels[0].qr == Qr::TooBig {
                    assert_eq!(call, "VP2E/SP9WMW");
                    continue;
                }
                let at = format!("{} × {} mm, {call}, {manager:?}", sheet.width, sheet.height);
                assert_eq!(labels[0].contacts.len(), count, "{at}");
                let Qr::Code(code) = &labels[0].qr else { panic!("bez kodu: {at}") };
                assert!(code.module >= 0.35, "{at}");
                let (w, h) = (mm(sheet.width), mm(sheet.height));
                let drawing = layout(&labels[0], w, h);
                assert_eq!(scan(&drawing, &sheet), code.text, "{at}");
                check(&drawing.texts, &sheet);
                let note = if count == 1 { "Confirming our 2-way QSO" } else { "Confirming our 2-way QSOs" };
                assert!(texts(&drawing.texts).contains(&note), "{at}");
                let quiet = QR_QUIET as f32 * mm(code.module);
                let edge = |f: fn(&[f32; 4]) -> f32| drawing.code.iter().map(f).fold(f32::MAX, f32::min);
                let (left, top) = (edge(|r| r[0]) - quiet, edge(|r| r[1]) - quiet);
                let (right, bottom) = (-edge(|r| -r[0] - r[2]) + quiet, -edge(|r| -r[1] - r[3]) + quiet);
                assert!(top >= -0.01 && bottom <= h + 0.01 && right <= w + 0.01, "{at}: {top} {bottom} {right}");
                assert!(drawing.texts.iter().all(|i| i.text.is_empty() || i.x + i.width() <= left), "{at}");
            }
        }
    }

    /// Czcionka tabeli z 3 łącznościami i managerem na L7160 po uwadze z próby na papierze.
    #[test]
    fn czcionka_tabeli_z_kodem() {
        let cards: Vec<Qso> = (0..3).map(|m| card("DL1ABC", &format!("2026-12-01T10:0{m}"), None, Some("DL9XYZ"))).collect();
        let groups = groups(&cards);
        let labels = split(&groups, &settings(&L7160, true));
        let drawing = layout(&labels[0], mm(L7160.width), mm(L7160.height));
        let size = drawing.texts.iter().find(|i| i.text == "2026-12-01").unwrap().size;
        assert!(size >= 6.2, "{size}");
    }

    /// Żaden tekst nie wychodzi poza naklejkę ani nie nachodzi na inny.
    fn check(items: &[Item], sheet: &Sheet) {
        let boxes: Vec<(f32, f32, f32, f32, &str)> = items
            .iter()
            .filter(|i| !i.text.is_empty())
            .map(|i| {
                assert!(i.size > 0.0, "{}", i.text);
                (i.x, i.x + i.width(), i.baseline - 0.73 * i.size, i.baseline + 0.24 * i.size, i.text.as_str())
            })
            .collect();
        for (n, a) in boxes.iter().enumerate() {
            assert!(a.0 >= 0.0 && a.1 <= mm(sheet.width) && a.2 >= 0.0 && a.3 <= mm(sheet.height), "poza naklejką: {a:?}");
            for b in &boxes[n + 1..] {
                assert!(a.1 <= b.0 || b.1 <= a.0 || a.3 <= b.2 || b.3 <= a.2, "nachodzą: {a:?} {b:?}");
            }
        }
    }

    fn texts(items: &[Item]) -> Vec<&str> {
        items.iter().map(|i| i.text.as_str()).collect()
    }

    /// „Karta przez managera”.
    #[test]
    fn karta_przez_managera() {
        let mut q = card("5X7W", "2026-12-01T12:34", Some(CardVia::Direct), Some("DL9XYZ"));
        (q.band, q.mode, q.rst_sent) = (Some("10m".into()), "FT8".into(), Some("-08".into()));
        let items = items(&[q], &L7160);
        for text in ["5X7W", "via DL9XYZ", "2026-12-01", "12:34", "10M", "FT8", "-08", "de SP9XYZ", "JO90", "PSE QSL", "Confirming our 2-way QSO"] {
            assert!(texts(&items).contains(&text), "{text}: {:?}", texts(&items));
        }
        let row: Vec<f32> = items.iter().filter(|i| ["2026-12-01", "12:34", "10M", "FT8", "-08"].contains(&i.text.as_str())).map(|i| i.baseline).collect();
        assert!(row.len() == 5 && row.iter().all(|y| *y == row[0]), "jeden wiersz");
    }

    /// „Długie znaki”: w całości w jednej linii, także na najmniejszej naklejce.
    #[test]
    fn dlugie_znaki() {
        let mut q = at(card("VP2E/SP9WMW/QRP", "2026-12-01T12:34", None, Some("SP9ZZZ/M")), "VP2E/SP9XYZ/QRP", "KN09AB12");
        (q.band, q.mode, q.rst_sent) = (Some("1.25cm".into()), "OLIVIA 16/500".into(), Some("599 001".into()));
        for sheet in [L7160, NARROW] {
            let items = items(std::slice::from_ref(&q), &sheet);
            let find = |t: &str| items.iter().find(|i| i.text == t).unwrap();
            assert_eq!(find("VP2E/SP9WMW/QRP").baseline, find("via SP9ZZZ/M").baseline);
        }
        q.card_sent.manager = Some("Hans Długonazwiskowy, Musterstrasse 123, 12345 Berlin, Deutschland".into());
        items(&[q], &NARROW);
    }

    /// „Część kart otrzymana”; „TNX” dopiero, gdy są wszystkie.
    #[test]
    fn prosba_o_karte() {
        let mut cards = [card("DL1ABC", "2026-12-01T10:00", None, None), card("DL1ABC", "2026-12-02T10:00", None, None)];
        cards[0].qsl.card.rcvd = oxilog_core::model::QslRcvd::Yes;
        let some = items(&cards, &L7160);
        assert!(texts(&some).contains(&"PSE QSL") && texts(&some).contains(&"Confirming our 2-way QSOs"));
        cards[1].qsl.card.rcvd = oxilog_core::model::QslRcvd::Yes;
        let all = items(&cards, &L7160);
        assert!(texts(&all).contains(&"TNX QSL") && !texts(&all).contains(&"PSE QSL"));
    }

    /// Pojemność według wysokości: pełna naklejka nadal mieści wszystkie teksty.
    #[test]
    fn pelna_naklejka() {
        for (height, count) in [(20.0, 1), (24.0, 2), (30.0, 4), (33.9, 5), (38.1, 5), (100.0, 5)] {
            let sheet = Sheet { height, ..L7160 };
            assert_eq!(sheet.capacity(), count, "{height} mm");
            let cards: Vec<Qso> = (0..count).map(|m| card("OK1XYZ", &format!("2026-12-01T10:0{m}"), None, Some("OK2ABC"))).collect();
            items(&cards, &sheet);
        }
    }

    /// Strona A4 i „Druk od piątej naklejki”: 4 puste miejsca i 17 naklejek, a potem 3.
    #[test]
    fn strony_pdf() {
        let cards: Vec<Qso> = (0..20).map(|n| card(&format!("DL{n}ABC"), "2026-12-01T10:00", None, None)).collect();
        let groups = groups(&cards);
        let all = split(&groups, &settings(&L7160, false));
        let pdf = String::from_utf8_lossy(&labels(&L7160, (0.0, 0.0), 4, &all).unwrap()).into_owned();
        assert_eq!(pdf.matches("/MediaBox").count(), 2);
        assert_eq!(pdf.matches("/MediaBox[0 0 595.2756 841.8898]").count(), 2, "A4 w punktach");

        let places = std::cell::RefCell::new(Vec::new());
        let slots: Vec<Option<usize>> = std::iter::repeat_n(None, 4).chain((0..20).map(Some)).collect();
        document(&L7160, (1.0, -0.5), &slots, |_, slot, x, y| {
            places.borrow_mut().push((*slot, x, y));
            Ok(())
        })
        .unwrap();
        let places = places.into_inner();
        // „Korekta przesunięcia”: 1 mm w prawo i 0,5 mm w górę.
        assert_eq!(places[0], (None, mm(8.25), mm(14.65)));
        assert_eq!(places[4], (Some(0), mm(7.25 + 66.0 + 1.0), mm(15.15 + 38.1 - 0.5)));
        assert_eq!(places[21], (Some(17), mm(8.25), mm(14.65)), "drugi arkusz od pierwszej naklejki");
        assert_eq!(places.len(), 24);
    }

    #[test]
    fn strona_probna_bez_tekstu() {
        let pdf = String::from_utf8_lossy(&test_page(&L7160, (0.0, 0.0)).unwrap()).into_owned();
        assert_eq!((pdf.matches("/MediaBox").count(), pdf.matches("/Font").count()), (1, 0));
    }

    /// Pliki do obejrzenia: `OXILOG_PDF_DIR=… cargo test -p oxilog-app pliki_pdf -- --ignored`.
    #[test]
    #[ignore = "zapisuje pliki do obejrzenia"]
    fn pliki_pdf() {
        let dir = std::path::PathBuf::from(std::env::var_os("OXILOG_PDF_DIR").expect("OXILOG_PDF_DIR"));
        let mut cards: Vec<Qso> = (0..7).map(|m| card("OK1XYZ", &format!("2026-12-01T10:0{m}"), Some(CardVia::Bureau), None)).collect();
        cards.push(at(card("VP2E/SP9WMW/QRP", "2026-12-01T12:34", Some(CardVia::Bureau), Some("SP9ZZZ/M")), "SP9XYZ/P", "KN09AB"));
        cards.push(card("5X7W", "2026-12-01T12:34", Some(CardVia::Direct), Some("DL9XYZ")));
        let groups = groups(&cards);
        std::fs::write(dir.join("naklejki.pdf"), labels(&L7160, (0.0, 0.0), 4, &split(&groups, &settings(&L7160, false))).unwrap()).unwrap();
        std::fs::write(dir.join("naklejki-qr.pdf"), labels(&L7160, (0.0, 0.0), 4, &split(&groups, &settings(&L7160, true))).unwrap()).unwrap();
        let (wide, small) = (Sheet { width: 99.1, height: 33.9, cols: 2, step_x: 100.0, left: 4.0, ..L7160 }, Sheet { width: 40.0, height: 20.0, ..L7160 });
        for (name, sheet) in [("szerokie", wide), ("male", small)] {
            std::fs::write(dir.join(format!("naklejki-qr-{name}.pdf")), labels(&sheet, (0.0, 0.0), 0, &split(&groups, &settings(&sheet, true))).unwrap()).unwrap();
        }
        std::fs::write(dir.join("proba.pdf"), test_page(&L7160, (0.0, 0.0)).unwrap()).unwrap();
    }
}
