//! Spike: kod QR z danymi QSO na naklejce QSL. PDF w skali 1:1 ma pięć naklejek, z 1-5 QSO, albo
//! jedną naklejkę i sam kod. Format QSL_QR_Label ma naklejki z 1-3 QSO w dwóch rozmiarach modułu.
//! Opcje: `cargo run -- --help`.

use std::path::{Path as FsPath, PathBuf};
use std::process::Command;

use krilla::Document;
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::metadata::Metadata;
use krilla::page::PageSettings;
use krilla::paint::{Fill, Stroke};
use krilla::surface::Surface;
use krilla::text::{Font, TextDirection};
use qrcode::bits::Bits;
use qrcode::types::{QrError, QrResult};
use qrcode::{Color, EcLevel, QrCode, Version};

mod darc;
#[cfg(target_os = "macos")]
mod panel;

const HELP: &str = "\
Naklejki QSL z kodem QR z danymi QSO. Tworzy PDF (A4, skala 1:1) i otwiera go w podglądzie.
Bez --qso strona ma pięć naklejek: z 1, 2, 3, 4 i 5 łącznościami.

Dane QSO:
  --call ZNAK      korespondent (domyślnie DL1ABC)
  --station ZNAK   własna stacja (domyślnie SP9XYZ)
  --grid LOKATOR   własny lokator (domyślnie JO90)
  --via ZNAK       manager (domyślnie brak)
  --date RRRR-MM-DD  (domyślnie 2026-12-01)
  --utc GG:MM      (domyślnie 12:34)
  --band PASMO     (domyślnie 20M)
  --mode EMISJA    (domyślnie CW)
  --rst RAPORT     (domyślnie 599)
  --qso N          zamiast pięciu naklejek jedna z QSO powielonym N razy (1-50) i sam kod;
                   każde następne QSO jest o minutę później

Kod:
  --format adif|tekst|darc|qslqr  zawartość: rekordy ADIF (domyślnie), krótki tekst, binarny
                   format z propozycji DARC z 2014 roku (najwyżej 5 QSO, bez emisji i tonu)
                   albo tekst programu QSL_QR_Label; bez --qso ten ostatni daje naklejki
                   z 1, 2 i 3 QSO, każdą z modułem z --modul i 0,35 mm
  --ecc L|M|Q|H    korekcja błędów, od najsłabszej (domyślnie M, a dla qslqr L)
  --modul MM       bok najmniejszego kwadratu kodu, 0,1-2 (domyślnie 0,4);
                   na naklejce mniejszy, gdy kod się nie mieści

Naklejka i druk:
  --naklejka SZERxWYS  w milimetrach (domyślnie 63,5x38,1, czyli Avery L7160)
  --plik ŚCIEŻKA   plik wynikowy (domyślnie qr.pdf)
  --okno           systemowe okno drukowania z podglądem, w skali 100% (macOS)
  --nie-otwieraj   tylko zapisz plik";

const PAGE: (f32, f32) = (210.0, 297.0);
/// Biały margines kodu w modułach, według normy QR.
const QUIET: usize = 4;
/// Odstęp tekstu od brzegu naklejki w milimetrach.
const PAD: f32 = 3.0;
/// Najmniejsza czcionka tabeli w punktach. Łączności, które się nie mieszczą, są tylko w kodzie.
const SMALLEST: f32 = 4.0;

/// Milimetry na punkty PDF.
fn mm(v: f32) -> f32 {
    v * 72.0 / 25.4
}

#[derive(Clone, Copy, PartialEq)]
enum Format {
    Adif,
    Text,
    Darc,
    /// Tekst programu QSL_QR_Label, zgodny z kodami na kartach DARC.
    QslQr,
}

#[derive(Clone)]
struct Options {
    call: String,
    station: String,
    grid: String,
    via: String,
    date: String,
    utc: String,
    band: String,
    mode: String,
    rst: String,
    count: usize,
    /// Pięć naklejek, z 1-5 QSO, zamiast jednej z `count`.
    series: bool,
    format: Format,
    ecc: EcLevel,
    module: f32,
    label: (f32, f32),
    file: PathBuf,
    panel: bool,
    open: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            call: "DL1ABC".into(),
            station: "SP9XYZ".into(),
            grid: "JO90".into(),
            via: String::new(),
            date: "2026-12-01".into(),
            utc: "12:34".into(),
            band: "20M".into(),
            mode: "CW".into(),
            rst: "599".into(),
            count: 1,
            series: true,
            format: Format::Adif,
            ecc: EcLevel::M,
            module: 0.4,
            label: (63.5, 38.1),
            file: "qr.pdf".into(),
            panel: false,
            open: true,
        }
    }
}

/// Minuta doby z `GG:MM`.
fn minute(utc: &str) -> Option<usize> {
    let (h, m) = utc.split_once(':')?;
    if h.len() != 2 || m.len() != 2 {
        return None;
    }
    let (h, m) = (h.parse::<usize>().ok()?, m.parse::<usize>().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// Dni od 1970-01-01 z `RRRR-MM-DD`.
fn days(date: &str) -> Option<u32> {
    let shape = date.len() == 10 && date.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
    if !shape {
        return None;
    }
    let part = |r: std::ops::Range<usize>| date[r].parse::<u32>().ok();
    let (year, month, day) = (part(0..4)?, part(5..7)?, part(8..10)?);
    let leap = |y: u32| y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let months = [31, if leap(year) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(1970..2100).contains(&year) || !(1..=12).contains(&month) || !(1..=months[month as usize - 1]).contains(&day) {
        return None;
    }
    let years: u32 = (1970..year).map(|y| if leap(y) { 366 } else { 365 }).sum();
    Some(years + months[..month as usize - 1].iter().sum::<u32>() + day - 1)
}

fn options(args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut o = Options::default();
    let mut args = args;
    let mut ecc = None;
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a}: brak wartości"));
        let mut text = || {
            let v = value()?.trim().to_uppercase();
            if v.is_ascii() { Ok(v) } else { Err(format!("{a}: tylko znaki ASCII")) }
        };
        let number = |v: &str| v.trim().replace(',', ".").parse::<f32>().ok();
        match a.as_str() {
            "--call" => o.call = text()?,
            "--station" => o.station = text()?,
            "--grid" => o.grid = text()?,
            "--via" => o.via = text()?,
            "--date" => o.date = Some(text()?).filter(|d| days(d).is_some()).ok_or("--date: oczekiwano RRRR-MM-DD")?,
            "--utc" => o.utc = Some(text()?).filter(|t| minute(t).is_some()).ok_or("--utc: oczekiwano GG:MM")?,
            "--band" => o.band = text()?,
            "--mode" => o.mode = text()?,
            "--rst" => o.rst = text()?,
            "--qso" => {
                o.count = value()?.parse().ok().filter(|n| (1..=50).contains(n)).ok_or("--qso: oczekiwano liczby 1-50")?;
                o.series = false;
            }
            "--format" => {
                o.format = match value()?.as_str() {
                    "adif" => Format::Adif,
                    "tekst" => Format::Text,
                    "darc" => Format::Darc,
                    "qslqr" => Format::QslQr,
                    v => return Err(format!("--format: {v}: oczekiwano adif, tekst, darc albo qslqr")),
                }
            }
            "--ecc" => {
                ecc = Some(match text()?.as_str() {
                    "L" => EcLevel::L,
                    "M" => EcLevel::M,
                    "Q" => EcLevel::Q,
                    "H" => EcLevel::H,
                    v => return Err(format!("--ecc: {v}: oczekiwano L, M, Q albo H")),
                })
            }
            "--modul" => o.module = number(&value()?).filter(|v| (0.1..=2.0).contains(v)).ok_or("--modul: oczekiwano 0,1-2 mm")?,
            "--naklejka" => {
                let v = value()?;
                let size = v.split_once('x').and_then(|(w, h)| Some((number(w)?, number(h)?)));
                o.label = size.filter(|(w, h)| (40.0..=190.0).contains(w) && (20.0..=100.0).contains(h)).ok_or("--naklejka: oczekiwano od 40x20 do 190x100 mm")?;
            }
            "--plik" => o.file = value()?.into(),
            "--okno" => o.panel = true,
            "--nie-otwieraj" => o.open = false,
            "--help" | "-h" => {
                println!("{HELP}");
                std::process::exit(0);
            }
            _ => return Err(format!("nieznana opcja {a}\n\n{HELP}")),
        }
    }
    o.ecc = ecc.unwrap_or(if o.format == Format::QslQr { EcLevel::L } else { o.ecc });
    Ok(o)
}

/// Czasy powielonych łączności; po północy liczą się od początku tej samej doby.
fn times(o: &Options) -> Vec<String> {
    let first = minute(&o.utc).expect("sprawdzone w opcjach");
    (0..o.count).map(|n| (first + n) % (24 * 60)).map(|m| format!("{:02}:{:02}", m / 60, m % 60)).collect()
}

/// Zawartość kodu, z punktu widzenia nadawcy karty.
fn payload(o: &Options) -> Result<Vec<u8>, String> {
    if o.format == Format::Darc {
        let day = days(&o.date).expect("sprawdzone w opcjach") * 86_400;
        let times = times(o).iter().map(|t| day + minute(t).expect("czas") as u32 * 60).collect();
        return darc::encode(&darc::Card { station: &o.station, call: &o.call, via: &o.via, grid: &o.grid, band: &o.band, rst: &o.rst, times });
    }
    Ok(text(o).into_bytes())
}

/// Tekst w formacie QSL_QR_Label (add-qsl-label-qr-code D2).
fn qsl_qr(o: &Options) -> String {
    let via = if o.via.is_empty() { String::new() } else { format!(" Via: {}", o.via) };
    let date = format!("{}.{}.{}", &o.date[8..], &o.date[5..7], &o.date[2..4]);
    let band = o.band.to_lowercase();
    let mut out = format!("From: {}{via} To: {}", o.station, o.call);
    for t in times(o) {
        out += &format!("\nDate: {date} Time: {t} Band: {band} Mode: {} RST: {} QSL: PSE", o.mode, o.rst);
    }
    out
}

fn text(o: &Options) -> String {
    let date = o.date.replace('-', "");
    let times = times(o).into_iter().map(|t| t.replace(':', ""));
    match o.format {
        Format::QslQr => qsl_qr(o),
        // ADIF nie ma danych wspólnych dla rekordów, więc każdy powtarza znaki i lokator.
        Format::Adif => times
            .map(|t| {
                let fields = [
                    ("CALL", o.call.as_str()),
                    ("STATION_CALLSIGN", &o.station),
                    ("MY_GRIDSQUARE", &o.grid),
                    ("QSL_VIA", &o.via),
                    ("QSO_DATE", &date),
                    ("TIME_ON", &t),
                    ("BAND", &o.band),
                    ("MODE", &o.mode),
                    ("RST_SENT", &o.rst),
                ];
                let fields = fields.iter().filter(|(_, v)| !v.is_empty());
                fields.map(|(name, v)| format!("<{name}:{}>{v}", v.len())).collect::<String>() + "<EOR>"
            })
            .collect(),
        // Tylko znaki trybu alfanumerycznego QR, który zajmuje najmniej miejsca.
        Format::Text | Format::Darc => {
            let head = [&o.station, &o.grid, &o.call, &o.via].map(String::as_str).join(" ");
            let rows = times.map(|t| [":", &date, &t, &o.band, &o.mode, &o.rst].join(" "));
            head.trim_end().to_owned() + &rows.collect::<String>()
        }
    }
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

    /// Rysuje tekst od `x`, zmniejszony tak, żeby zmieścił się w `max` punktach; zwraca szerokość.
    fn draw(&self, s: &mut Surface, text: &str, x: f32, baseline: f32, size: f32, max: f32) -> f32 {
        let size = size * (max / self.width(text, size).max(0.1)).min(1.0);
        s.draw_text(Point::from_xy(x, baseline), self.font.clone(), size, text, false, TextDirection::LeftToRight);
        self.width(text, size)
    }
}

struct Faces {
    bold: Face,
    sans: Face,
    mono: Face,
}

fn frame(s: &mut Surface, x: f32, y: f32, w: f32, h: f32) {
    let mut path = PathBuilder::new();
    path.push_rect(Rect::from_xywh(x, y, w, h).expect("prostokąt"));
    s.set_fill(None);
    s.set_stroke(Some(Stroke { paint: rgb::Color::new(150, 150, 150).into(), width: 0.3, ..Default::default() }));
    s.draw_path(&path.finish().expect("ścieżka"));
    s.set_stroke(None);
    s.set_fill(Some(Fill::default()));
}

/// Bok kodu z marginesem, w modułach.
fn side(code: &QrCode) -> f32 {
    (code.width() + 2 * QUIET) as f32
}

/// Kod z marginesem od punktu `x`, `y`; `module` w punktach.
fn draw_code(s: &mut Surface, code: &QrCode, x: f32, y: f32, module: f32) {
    let mut path = PathBuilder::new();
    let quiet = QUIET as f32 * module;
    for (row, cells) in code.to_colors().chunks(code.width()).enumerate() {
        let mut col = 0;
        // Ciemne moduły obok siebie to jeden prostokąt, bez szpar przy wygładzaniu.
        for run in cells.chunk_by(|a, b| a == b) {
            if run[0] == Color::Dark {
                let (left, top) = (x + quiet + col as f32 * module, y + quiet + row as f32 * module);
                path.push_rect(Rect::from_xywh(left, top, run.len() as f32 * module, module).expect("moduł"));
            }
            col += run.len();
        }
    }
    s.draw_path(&path.finish().expect("kod"));
}

/// Moduł kodu na naklejce w milimetrach: kod ma najwyżej jej wysokość i 60% szerokości, a w formacie
/// QSL_QR_Label 45%.
fn label_module(o: &Options, code: &QrCode) -> f32 {
    let part = if o.format == Format::QslQr { 0.45 } else { 0.6 };
    o.module.min(o.label.1.min(o.label.0 * part) / side(code))
}

/// Naklejka: teksty po lewej, kod po prawej. Zwraca liczbę wypisanych łączności i czcionkę tabeli.
fn draw_label(s: &mut Surface, f: &Faces, o: &Options, code: &QrCode, x: f32, y: f32) -> (usize, f32) {
    let (w, h) = (mm(o.label.0), mm(o.label.1));
    let module = mm(label_module(o, code));
    let code_side = side(code) * module;
    draw_code(s, code, x + w - code_side, y + (h - code_side) / 2.0, module);

    let left = x + mm(PAD);
    let inner = w - mm(PAD) - code_side;
    let mut line = y + mm(PAD) + 9.0;
    let to = f.sans.draw(s, "To", left, line, 7.0, inner) + 2.5;
    f.bold.draw(s, &o.call, left + to, line, 12.0, inner - to);
    if !o.via.is_empty() {
        line += 9.0;
        f.bold.draw(s, &format!("via {}", o.via), left, line, 8.0, inner);
    }
    let bottom = y + h - mm(PAD);
    let station = f.bold.draw(s, &format!("de {}", o.station), left, bottom, 8.0, inner * 0.7) + 4.0;
    f.sans.draw(s, &o.grid, left + station, bottom, 7.0, inner - station);
    let qsl = bottom - 9.0;
    f.bold.draw(s, "PSE QSL", left, qsl, 7.0, inner);

    // Tabela: czcionka z szerokości, a gdy łączności jest dużo, także z wysokości.
    let rows: Vec<[String; 5]> = times(o).into_iter().map(|t| [o.date.clone(), t, o.band.clone(), o.mode.clone(), o.rst.clone()]).collect();
    let heads = ["Date", "UTC", "Band", "Mode", "RST"];
    // QSL_QR_Label: szerokość z danych i węższe odstępy, więc czcionka jest większa (D4); nagłówek
    // zmniejsza się do kolumny.
    let (chars, gap): ([usize; 5], f32) = if o.format == Format::QslQr {
        (std::array::from_fn(|i| rows[0][i].len().max(3)), 0.6)
    } else {
        (std::array::from_fn(|i| rows[0][i].len().max(heads[i].len())), 1.0)
    };
    let em = f.mono.width("0", 1.0);
    let by_width = inner / ((chars.iter().sum::<usize>() as f32 + 4.0 * gap) * em);
    let free = qsl - 7.0 - line;
    let size = by_width.min(7.5).min((free / (rows.len() + 1) as f32 / 1.2).max(SMALLEST));
    let step = size * 1.2;
    let fits = ((free / step) as usize).saturating_sub(1).min(rows.len());
    // Ostatni wiersz oddaje miejsce informacji o reszcie.
    let shown = if fits < rows.len() { fits.saturating_sub(1) } else { fits };
    let mut row = |cells: [&str; 5], face: &Face| {
        line += step;
        let mut at = left;
        for (v, n) in cells.into_iter().zip(chars) {
            face.draw(s, v, at, line, size, n as f32 * em * size);
            at += (n as f32 + gap) * em * size;
        }
    };
    row(heads, &f.sans);
    for r in &rows[..shown] {
        row(r.each_ref().map(String::as_str), &f.mono);
    }
    if shown < rows.len() {
        f.sans.draw(s, &format!("+ {} QSO in QR code", rows.len() - shown), left, line + step, size, inner);
    }
    (shown, size)
}

/// Naklejka do narysowania i jej kod.
struct Item {
    o: Options,
    data: Vec<u8>,
    code: QrCode,
}

/// Naklejki według opcji: pięć z 1-5 QSO, trzy pary QSL_QR_Label z dwoma modułami albo jedna.
fn items(o: &Options) -> Result<Vec<Item>, String> {
    let plan: Vec<(usize, f32)> = match (o.series, o.format) {
        (true, Format::QslQr) => (1..=3).flat_map(|n| [(n, o.module), (n, 0.35)]).collect(),
        (true, _) => (1..=5).map(|n| (n, o.module)).collect(),
        (false, _) => vec![(o.count, o.module)],
    };
    plan.into_iter()
        .map(|(count, module)| {
            let o = Options { count, module, ..o.clone() };
            let data = payload(&o)?;
            Ok(Item { code: encode(&data, &o)?, data, o })
        })
        .collect()
}

/// Opis kodu na naklejce.
fn describe(Item { o, data, code }: &Item) -> String {
    let (Version::Normal(version) | Version::Micro(version)) = code.version();
    let module = label_module(o, code);
    let reduced = if module < o.module { ", zmniejszony" } else { "" };
    format!("{} QSO: {} bajtów, wersja {version} ({w}×{w}), moduł {module:.2} mm, bok {:.1} mm{reduced}", o.count, data.len(), side(code) * module, w = code.width())
}

/// Plik PDF i dla każdej naklejki liczba wypisanych łączności oraz czcionka tabeli.
fn pdf(items: &[Item]) -> (Vec<u8>, Vec<(usize, f32)>) {
    let faces = Faces {
        bold: Face::new(include_bytes!("../fonts/DejaVuSans-Bold.ttf")),
        sans: Face::new(include_bytes!("../fonts/DejaVuSans.ttf")),
        mono: Face::new(include_bytes!("../fonts/DejaVuSansMono.ttf")),
    };
    // Pary z dwoma modułami są obok siebie, gdy naklejki mieszczą się w dwóch kolumnach.
    let first = &items[0].o;
    let cols = if first.series && first.format == Format::QslQr && first.label.0 <= 90.0 { 2 } else { 1 };
    let width = mm((PAGE.0 - 20.0) / cols as f32 - 5.0 * (cols - 1) as f32);
    // Podpis, naklejka i odstęp do następnej.
    let step = items[0].o.label.1 + 12.0;
    let per_page = (((PAGE.1 - 20.0) / step) as usize).max(1);
    let mut doc = Document::new();
    doc.set_metadata(Metadata::new().title("OxiLog: kod QR na naklejce QSL".into()));
    let mut tables = Vec::new();
    for chunk in items.chunks(per_page * cols) {
        let mut page = doc.start_page_with(PageSettings::from_wh(mm(PAGE.0), mm(PAGE.1)).expect("strona"));
        let mut s = page.surface();
        let mut y = mm(15.0);
        for (n, item) in chunk.iter().enumerate() {
            let left = mm(10.0 + (n % cols) as f32 * (PAGE.0 - 20.0) / cols as f32);
            faces.sans.draw(&mut s, &describe(item), left, y, 9.0, width);
            let top = y + mm(3.0);
            frame(&mut s, left, top, mm(item.o.label.0), mm(item.o.label.1));
            tables.push(draw_label(&mut s, &faces, &item.o, &item.code, left, top));
            if n % cols == cols - 1 {
                y += mm(step);
            }
        }
        if let [Item { o, code, .. }] = items {
            let left = mm(10.0);
            // Sam kod w module z opcji, zmniejszony tylko wtedy, gdy nie mieści się na stronie.
            let module = o.module.min((PAGE.0 - 20.0) / side(code)).min((PAGE.1 - 10.0 - y * 25.4 / 72.0) / side(code));
            faces.sans.draw(&mut s, &format!("Sam kod, moduł {module:.2} mm"), left, y, 9.0, width);
            draw_code(&mut s, code, left, y + mm(3.0), mm(module));
        }
        s.finish();
        page.finish();
    }
    (doc.finish().expect("PDF"), tables)
}

fn encode(data: &[u8], o: &Options) -> Result<QrCode, String> {
    let code = if o.format == Format::Darc { bytes_code(data, o.ecc) } else { QrCode::with_error_correction_level(data, o.ecc) };
    code.map_err(|e| format!("{} bajtów nie mieści się w kodzie QR ({e}); zmniejsz --qso albo wybierz --format tekst lub --ecc L", data.len()))
}

/// Najmniejszy kod z danymi tylko w trybie 8-bitowym, jak zaleca propozycja DARC.
fn bytes_code(data: &[u8], ecc: EcLevel) -> QrResult<QrCode> {
    let mut last = Err(QrError::DataTooLong);
    for version in 1..=40 {
        let mut bits = Bits::new(Version::Normal(version));
        last = bits.push_byte_data(data).and_then(|()| bits.push_terminator(ecc)).and_then(|()| QrCode::with_bits(bits, ecc));
        if last.is_ok() {
            break;
        }
    }
    last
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

#[cfg(target_os = "macos")]
fn print_panel(data: &[u8]) -> Result<(), String> {
    let printed = panel::print(data, (mm(PAGE.0), mm(PAGE.1)))?;
    println!("{}", if printed { "Wysłano do druku." } else { "Nie wydrukowano." });
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn print_panel(_: &[u8]) -> Result<(), String> {
    Err("--okno działa tylko na macOS".into())
}

fn run() -> Result<(), String> {
    let o = options(std::env::args().skip(1))?;
    let items = items(&o)?;
    let (data, tables) = pdf(&items);
    std::fs::write(&o.file, &data).map_err(|e| format!("{}: {e}", o.file.display()))?;
    let file = o.file.canonicalize().map_err(|e| e.to_string())?;
    let first = &items[0];
    println!("Zawartość kodu z {} QSO:", first.o.count);
    if o.format == Format::Darc {
        let hex: Vec<String> = first.data.iter().map(|b| format!("{b:02X}")).collect();
        println!("{}\n{}\n", hex.join(" "), darc::describe(&first.data).expect("własny zapis"));
        println!("Format DARC nie ma emisji ani tonu, a pasmo zapisuje jako częstotliwość (tu: dolna granica pasma).\n");
    } else {
        println!("{}\n", String::from_utf8_lossy(&first.data).replace("<EOR>", "<EOR>\n").trim_end());
    }
    for (item, (shown, size)) in items.iter().zip(tables) {
        println!("{}; tabela: {shown} QSO, czcionka {size:.1} pt", describe(item));
    }
    println!("Plik: {}", file.display());
    if o.panel {
        print_panel(&data)?;
    } else if o.open {
        println!("Drukuj w skali 100% (rzeczywisty rozmiar), na papierze A4.");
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

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &str) -> Result<Options, String> {
        options(args.split_whitespace().map(str::to_owned))
    }

    /// Obraz pierwszej strony (600 dpi, jak drukarka laserowa): szerokość, wysokość i piksele.
    fn page(items: &[Item], name: &str) -> (usize, usize, Vec<u8>) {
        let file = std::env::temp_dir().join(format!("oxilog-qr-{}-{name}.pdf", std::process::id()));
        std::fs::write(&file, pdf(items).0).unwrap();
        let out = Command::new("pdftoppm").args(["-gray", "-r", "600", "-l", "1"]).arg(&file).output().expect("pdftoppm (poppler)");
        std::fs::remove_file(&file).unwrap();
        // PGM: „P5”, szerokość, wysokość, 255 i piksele.
        let head = out.stdout.iter().enumerate().filter(|(_, b)| b.is_ascii_whitespace()).nth(3).unwrap().0;
        let dims: Vec<usize> = std::str::from_utf8(&out.stdout[..head]).unwrap().split_whitespace().skip(1).map(|v| v.parse().unwrap()).collect();
        (dims[0], dims[1], out.stdout[head + 1..].to_vec())
    }

    /// Kody odczytane z prostokąta strony o rogu `x`, `y` i wymiarach `w`, `h` w pikselach.
    fn codes((width, _, pixels): &(usize, usize, Vec<u8>), [x0, y0, w, h]: [usize; 4]) -> Vec<Vec<u8>> {
        let mut image = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| pixels[(y0 + y) * width + x0 + x]);
        let read = |g: &rqrr::Grid<_>| {
            let mut data = Vec::new();
            g.decode_to(&mut data).ok().map(|_| data)
        };
        let mut found: Vec<_> = image.detect_grids().iter().filter_map(read).collect();
        found.sort();
        found
    }

    fn scan(items: &[Item], name: &str) -> Vec<Vec<u8>> {
        let page = page(items, name);
        codes(&page, [0, 0, page.0, page.1])
    }

    #[test]
    fn kody_ze_strony_da_sie_odczytac() {
        for (n, args) in ["", "--format tekst", "--format darc", "--qso 5 --format darc --via DL9XYZ", "--qso 1 --call VP2E/SP9WMW/QRP --via SP9ZZZ/M --rst -12", "--qso 5 --naklejka 99,1x33,9 --ecc L"].into_iter().enumerate() {
            let items = items(&parse(args).unwrap()).unwrap();
            // Pięć naklejek albo jedna i sam kod.
            let mut expected: Vec<Vec<u8>> = items.iter().map(|i| i.data.clone()).collect();
            if let [one] = &expected[..] {
                expected.push(one.clone());
            }
            expected.sort();
            assert!(scan(&items, &n.to_string()) == expected, "{args}");
        }
    }

    /// Zapisany tekst jest dokładnie tym, co podaje specyfikacja, i tak samo odczytuje go skaner.
    #[test]
    fn format_qsl_qr_label() {
        assert_eq!(text(&parse("--format qslqr --qso 1").unwrap()), "From: SP9XYZ To: DL1ABC\nDate: 01.12.26 Time: 12:34 Band: 20m Mode: CW RST: 599 QSL: PSE");
        let two = "From: SP9XYZ Via: DL9XYZ To: DL1ABC\nDate: 01.12.26 Time: 12:34 Band: 20m Mode: CW RST: 599 QSL: PSE\nDate: 01.12.26 Time: 12:35 Band: 20m Mode: CW RST: 599 QSL: PSE";
        for (n, args) in ["", "--via DL9XYZ", "--call VP2E/SP9WMW/QRP --via SP9ZZZ/M --mode PSK31"].into_iter().enumerate() {
            let items = items(&parse(&format!("--format qslqr {args}")).unwrap()).unwrap();
            let plan: Vec<_> = items.iter().map(|i| (i.o.count, i.o.module)).collect();
            assert_eq!(plan, [(1, 0.4), (1, 0.35), (2, 0.4), (2, 0.35), (3, 0.4), (3, 0.35)]);
            assert!(items.iter().all(|i| i.o.ecc == EcLevel::L && label_module(&i.o, &i.code) >= 0.35), "{args}");
            if n == 1 {
                assert_eq!(text(&items[2].o), two);
            }
            // Każda naklejka osobno, jak pod telefonem: rqrr myli narożniki kodów obok siebie.
            let page = page(&items, &format!("qslqr{n}"));
            let px = |v: f32| (v / 25.4 * 600.0) as usize;
            for (at, i) in items.iter().enumerate() {
                let (x, y) = (10.0 + 95.0 * (at % 2) as f32, 18.0 + (i.o.label.1 + 12.0) * (at / 2) as f32);
                let found = codes(&page, [px(x), px(y), px(i.o.label.0), px(i.o.label.1)]);
                let found: Vec<_> = found.iter().map(|d| String::from_utf8_lossy(d)).collect();
                assert_eq!(found, [text(&i.o)], "{args}, naklejka {at}");
            }
        }
        assert!(parse("--format qslqr --ecc M").unwrap().ecc == EcLevel::M);
    }

    #[test]
    fn strona_ma_naklejki_z_1_do_5_qso() {
        let counts = |args: &str| items(&parse(args).unwrap()).unwrap().iter().map(|i| i.o.count).collect::<Vec<_>>();
        assert_eq!(counts(""), [1, 2, 3, 4, 5]);
        assert_eq!(counts("--qso 7"), [7]);
    }

    #[test]
    fn dni_od_1970() {
        assert_eq!([days("1970-01-01"), days("2000-03-01"), days("2026-12-01")], [Some(0), Some(11_017), Some(20_788)]);
        assert_eq!([days("2026-02-29"), days("2026-13-01"), days("1.12.2026")], [None; 3]);
    }

    #[test]
    fn powielone_qso() {
        let o = parse("--qso 3 --utc 23:59").unwrap();
        assert_eq!(times(&o), ["23:59", "00:00", "00:01"]);
        assert_eq!(text(&o).matches("<EOR>").count(), 3);
        assert!(text(&o).starts_with("<CALL:6>DL1ABC<STATION_CALLSIGN:6>SP9XYZ<MY_GRIDSQUARE:4>JO90<QSO_DATE:8>20261201<TIME_ON:4>2359<BAND:3>20M"));
        assert_eq!(text(&parse("--format tekst").unwrap()), "SP9XYZ JO90 DL1ABC: 20261201 1234 20M CW 599");
    }

    #[test]
    fn bledne_opcje() {
        for args in ["--qso 0", "--utc 24:00", "--date 1.12.2026", "--ecc X", "--naklejka 10x10", "--call", "--nic"] {
            assert!(parse(args).is_err(), "{args}");
        }
        assert!(items(&parse("--qso 6 --format darc").unwrap()).is_err());
        assert!(items(&parse("--qso 50").unwrap()).is_err_and(|e| e.contains("nie mieści się")));
    }
}
