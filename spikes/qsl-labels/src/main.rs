//! Spike: arkusz naklejek QSL jako PDF w skali 1:1. Dane są przykładowe.
//! Opcje: `cargo run -- --help`.

use std::path::{Path as FsPath, PathBuf};
use std::process::Command;

use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::metadata::Metadata;
use krilla::page::PageSettings;
use krilla::paint::{Fill, Stroke};
use krilla::surface::Surface;
use krilla::text::{Font, TextDirection};
use krilla::Document;

#[cfg(target_os = "macos")]
mod panel;

const HELP: &str = "\
Arkusz naklejek QSL (Avery L7160, A4, 3 x 7). Tworzy PDF i otwiera go w podglądzie systemu.

  --start N      pierwsza wolna naklejka, 1-21, wierszami od lewej (domyślnie 1)
  --dx MM        przesunięcie wydruku w prawo, ujemne w lewo
  --dy MM        przesunięcie wydruku w dół, ujemne w górę
  --max N        najwięcej łączności na naklejce, 1-5 (domyślnie 4)
  --ramki        obrysy wszystkich naklejek, do próby na zwykłym papierze
  --plik ŚCIEŻKA plik wynikowy (domyślnie naklejki.pdf)
  --okno         systemowe okno drukowania z podglądem, w skali 100% (na razie macOS)
  --drukuj       wyślij od razu na domyślną drukarkę, bez skalowania (macOS, Linux)
  --nie-otwieraj tylko zapisz plik";

/// Milimetry na punkty PDF.
fn mm(v: f32) -> f32 {
    v * 72.0 / 25.4
}

/// Układ arkusza w milimetrach.
struct Sheet {
    page: (f32, f32),
    label: (f32, f32),
    cols: usize,
    rows: usize,
    /// Lewy górny róg pierwszej naklejki.
    origin: (f32, f32),
    /// Odległość między początkami sąsiednich naklejek.
    pitch: (f32, f32),
}

/// Rozmiar i liczba naklejek według producenta. Marginesy i odstęp wyliczone z symetrii
/// arkusza i przybliżonych wartości z pakietu LaTeX `labels`: do sprawdzenia na wydruku.
const L7160: Sheet = Sheet { page: (210.0, 297.0), label: (63.5, 38.1), cols: 3, rows: 7, origin: (7.25, 15.15), pitch: (66.0, 38.1) };

impl Sheet {
    fn count(&self) -> usize {
        self.cols * self.rows
    }

    /// Lewy górny róg naklejki `n` (od 0), w milimetrach.
    fn at(&self, n: usize) -> (f32, f32) {
        ((n % self.cols) as f32 * self.pitch.0 + self.origin.0, (n / self.cols) as f32 * self.pitch.1 + self.origin.1)
    }
}

/// Droga wysłania (`QSL_SENT_VIA`); kolejność wyznacza kolejność na arkuszu.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Via {
    Bureau,
    Direct,
}

#[derive(Clone)]
struct Qso {
    call: &'static str,
    manager: Option<&'static str>,
    via: Via,
    station: &'static str,
    grid: &'static str,
    date: &'static str,
    utc: &'static str,
    band: &'static str,
    mode: &'static str,
    rst: &'static str,
    /// Karta od korespondenta już jest: „TNX” zamiast „PSE”.
    received: bool,
}

impl Qso {
    /// Do kogo trafia karta.
    fn recipient(&self) -> &'static str {
        self.manager.unwrap_or(self.call)
    }

    fn key(&self) -> (Via, &'static str, &'static str, &'static str, &'static str) {
        (self.via, self.recipient(), self.call, self.station, self.grid)
    }
}

fn sample() -> Vec<Qso> {
    let base = Qso {
        call: "", manager: None, via: Via::Bureau, station: "SP9XYZ", grid: "JO90", date: "2026-12-01", utc: "12:34", band: "20M", mode: "CW", rst: "599", received: false,
    };
    let mut out = vec![
        Qso { call: "DL1ABC", ..base.clone() },
        Qso { call: "DL1ABC", date: "2026-12-05", utc: "18:02", band: "40M", mode: "SSB", rst: "59", received: true, ..base.clone() },
        // Długi znak, manager i najdłuższe wartości kolumn.
        Qso { call: "VP2E/SP9WMW/QRP", manager: Some("SP9ZZZ/M"), band: "1.25CM", mode: "OLIVIA", rst: "-12", ..base.clone() },
        Qso { call: "5X7W", manager: Some("DL9XYZ"), via: Via::Direct, mode: "FT8", rst: "-08", band: "10M", ..base.clone() },
        // Łączność w terenie: inny znak stacji i lokator, więc osobna naklejka.
        Qso { call: "DL1ABC", station: "SP9XYZ/P", grid: "KN09AB", utc: "09:15", band: "2M", mode: "FM", rst: "59", ..base.clone() },
    ];
    // Siedem łączności z jedną stacją: więcej niż mieści naklejka.
    for (i, band) in ["160M", "80M", "40M", "20M", "15M", "10M", "6M"].into_iter().enumerate() {
        let utc = ["01:10", "02:20", "03:30", "04:40", "05:50", "06:05", "07:15"][i];
        out.push(Qso { call: "OK1XYZ", band, utc, date: "2026-12-12", ..base.clone() });
    }
    for call in ["G4ABC", "F5ABC", "I2ABC", "EA8ABC", "JA1ABC", "K1ABC", "SM5ABC", "OH2ABC", "UA9ABC", "VK2ABC", "ZL1ABC", "PY2ABC", "LU1ABC", "ZS6ABC"] {
        out.push(Qso { call, ..base.clone() });
    }
    out
}

/// Łączności jednej naklejki: ten sam odbiorca, znak, stacja, lokator i droga, najwyżej `max`.
fn labels(mut qsos: Vec<Qso>, max: usize) -> Vec<Vec<Qso>> {
    qsos.sort_by(|a, b| a.key().cmp(&b.key()).then((a.date, a.utc).cmp(&(b.date, b.utc))));
    qsos.chunk_by(|a, b| a.key() == b.key()).flat_map(|g| g.chunks(max)).map(<[Qso]>::to_vec).collect()
}

/// Czcionka do rysowania i do mierzenia tekstu.
struct Face {
    font: Font,
    metrics: ttf_parser::Face<'static>,
}

impl Face {
    fn new(data: &'static [u8]) -> Self {
        Self { font: Font::new(data.to_vec().into(), 0).expect("czcionka"), metrics: ttf_parser::Face::parse(data, 0).expect("czcionka") }
    }

    fn width(&self, text: &str, size: f32) -> f32 {
        let units: u32 = text.chars().filter_map(|c| self.metrics.glyph_index(c)).filter_map(|g| self.metrics.glyph_hor_advance(g)).map(u32::from).sum();
        units as f32 * size / f32::from(self.metrics.units_per_em())
    }

    /// Rysuje tekst od `x`, zmniejszony tak, żeby zmieścił się w `max` punktach.
    fn draw(&self, s: &mut Surface, text: &str, x: f32, baseline: f32, size: f32, max: f32) {
        let size = size * (max / self.width(text, size)).min(1.0);
        s.draw_text(Point::from_xy(x, baseline), self.font.clone(), size, text, false, TextDirection::LeftToRight);
    }

    fn draw_right(&self, s: &mut Surface, text: &str, right: f32, baseline: f32, size: f32) {
        self.draw(s, text, right - self.width(text, size), baseline, size, f32::MAX);
    }
}

struct Faces {
    bold: Face,
    sans: Face,
    mono: Face,
}

fn rect(s: &mut Surface, x: f32, y: f32, w: f32, h: f32, gray: u8, width: f32) {
    let mut path = PathBuilder::new();
    path.push_rect(Rect::from_xywh(x, y, w, h).expect("prostokąt"));
    s.set_fill(None);
    s.set_stroke(Some(Stroke { paint: rgb::Color::new(gray, gray, gray).into(), width, ..Default::default() }));
    s.draw_path(&path.finish().expect("ścieżka"));
    s.set_stroke(None);
    s.set_fill(Some(Fill::default()));
}

/// Odstęp tekstu od brzegu naklejki.
const PAD: f32 = 3.0;

/// Treść naklejki; `x`, `y`, `w`, `h` to jej prostokąt w punktach.
fn draw_label(s: &mut Surface, f: &Faces, qsos: &[Qso], (x, y, w, h): (f32, f32, f32, f32)) {
    let q = &qsos[0];
    let (left, right) = (x + mm(PAD), x + w - mm(PAD));
    let inner = right - left;

    let top = y + mm(PAD) + 9.0;
    let to = f.sans.width("To ", 7.0);
    let via = q.manager.map(|m| format!("via {m}"));
    let via_width = via.as_ref().map_or(0.0, |v| f.bold.width(v, 8.0) + 6.0);
    f.sans.draw(s, "To ", left, top, 7.0, inner);
    f.bold.draw(s, q.call, left + to, top, 12.0, inner - to - via_width);
    if let Some(v) = &via {
        f.bold.draw_right(s, v, right, top, 8.0);
    }

    // Początki kolumn jako część szerokości: data, UTC, pasmo, emisja, raport.
    let cols = [0.0, 0.33, 0.52, 0.70, 0.89].map(|c| left + c * inner);
    let limit = |i: usize| cols.get(i + 1).map_or(right, |next| next - 2.0) - cols[i];
    let mut line = top + 11.0;
    for (i, name) in ["Date", "UTC", "Band", "Mode", "RST"].into_iter().enumerate() {
        f.sans.draw(s, name, cols[i], line, 6.0, limit(i));
    }
    for q in qsos {
        line += 9.2;
        for (i, v) in [q.date, q.utc, q.band, q.mode, q.rst].into_iter().enumerate() {
            f.mono.draw(s, v, cols[i], line, 7.5, limit(i));
        }
    }

    let bottom = y + h - mm(PAD);
    let qsl = if qsos.iter().all(|q| q.received) { "TNX QSL" } else { "PSE QSL" };
    f.bold.draw(s, &format!("de {}", q.station), left, bottom, 8.0, inner * 0.45);
    f.sans.draw(s, q.grid, left + inner * 0.48, bottom, 7.0, inner * 0.2);
    f.bold.draw_right(s, qsl, right, bottom, 7.0);
}

struct Options {
    start: usize,
    dx: f32,
    dy: f32,
    max: usize,
    frames: bool,
    file: PathBuf,
    print: bool,
    panel: bool,
    open: bool,
}

fn options() -> Result<Options, String> {
    let mut o = Options { start: 1, dx: 0.0, dy: 0.0, max: 4, frames: false, file: "naklejki.pdf".into(), print: false, panel: false, open: true };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a}: brak wartości"));
        let number = |v: String| v.replace(',', ".").parse::<f32>().ok().filter(|n| n.abs() <= 20.0).ok_or(format!("{v}: oczekiwano milimetrów od -20 do 20"));
        let count = |v: String, max: usize| v.parse::<usize>().ok().filter(|n| (1..=max).contains(n)).ok_or(format!("{v}: oczekiwano liczby 1-{max}"));
        match a.as_str() {
            "--start" => o.start = count(value()?, L7160.count())?,
            "--dx" => o.dx = number(value()?)?,
            "--dy" => o.dy = number(value()?)?,
            "--max" => o.max = count(value()?, 5)?,
            "--ramki" => o.frames = true,
            "--plik" => o.file = value()?.into(),
            "--okno" => o.panel = true,
            "--drukuj" => o.print = true,
            "--nie-otwieraj" => o.open = false,
            "--help" | "-h" => {
                println!("{HELP}");
                std::process::exit(0);
            }
            _ => return Err(format!("nieznana opcja {a}\n\n{HELP}")),
        }
    }
    Ok(o)
}

fn pdf(o: &Options, labels: &[Vec<Qso>]) -> (Vec<u8>, usize) {
    let sheet = &L7160;
    let faces = Faces {
        bold: Face::new(include_bytes!("../fonts/DejaVuSans-Bold.ttf")),
        sans: Face::new(include_bytes!("../fonts/DejaVuSans.ttf")),
        mono: Face::new(include_bytes!("../fonts/DejaVuSansMono.ttf")),
    };
    let mut doc = Document::new();
    doc.set_metadata(Metadata::new().title("OxiLog: naklejki QSL".into()));
    // Zajęte miejsca napoczętego arkusza zostają puste.
    let slots: Vec<Option<&Vec<Qso>>> = std::iter::repeat_n(None, o.start - 1).chain(labels.iter().map(Some)).collect();
    let pages = slots.chunks(sheet.count());
    let count = pages.len();
    for page_slots in pages {
        let mut page = doc.start_page_with(PageSettings::from_wh(mm(sheet.page.0), mm(sheet.page.1)).expect("strona"));
        let mut s = page.surface();
        for n in 0..sheet.count() {
            let (x, y) = sheet.at(n);
            let place = (mm(x + o.dx), mm(y + o.dy), mm(sheet.label.0), mm(sheet.label.1));
            if o.frames {
                rect(&mut s, place.0, place.1, place.2, place.3, 150, 0.3);
            }
            if let Some(Some(label)) = page_slots.get(n) {
                draw_label(&mut s, &faces, label, place);
            }
        }
        s.finish();
        page.finish();
    }
    (doc.finish().expect("PDF"), count)
}

/// Domyślny podgląd PDF systemu.
fn open(file: &FsPath) -> std::io::Result<()> {
    let mut cmd = if cfg!(target_os = "macos") {
        Command::new("open")
    } else if cfg!(windows) {
        let mut c = Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        Command::new("xdg-open")
    };
    cmd.arg(file).spawn().map(drop)
}

/// Druk przez CUPS bez skalowania. Windows nie ma odpowiednika w systemie.
fn print(file: &FsPath) -> Result<(), String> {
    if cfg!(windows) {
        return Err("na Windows drukuj z podglądu PDF, w skali 100%".into());
    }
    let status = Command::new("lp").args(["-o", "media=A4", "-o", "print-scaling=none"]).arg(file).status().map_err(|e| format!("lp: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("lp: {status}")) }
}

#[cfg(target_os = "macos")]
fn print_panel(data: &[u8]) -> Result<(), String> {
    let printed = panel::print(data, (mm(L7160.page.0), mm(L7160.page.1)))?;
    println!("{}", if printed { "Wysłano do druku." } else { "Nie wydrukowano." });
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn print_panel(_: &[u8]) -> Result<(), String> {
    Err("--okno działa na razie tylko na macOS".into())
}

fn run() -> Result<(), String> {
    let o = options()?;
    let labels = labels(sample(), o.max);
    let (data, pages) = pdf(&o, &labels);
    std::fs::write(&o.file, &data).map_err(|e| format!("{}: {e}", o.file.display()))?;
    let file = o.file.canonicalize().map_err(|e| e.to_string())?;
    println!("{}: naklejek {}, stron {pages}", file.display(), labels.len());
    if o.panel {
        print_panel(&data)?;
    } else if o.print {
        print(&file)?;
    } else if o.open {
        println!("Drukuj z podglądu w skali 100% (rzeczywisty rozmiar), na papierze A4.");
        open(&file).map_err(|e| format!("podgląd: {e}"))?;
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
