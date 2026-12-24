//! Okno Band Map (zmiana `add-band-map`): pionowa skala częstotliwości bieżącego pasma
//! z moją częstotliwością pośrodku i spotami DX Cluster po prawej stronie.
//!
//! Geometria skali (D1) i rozkład podpisów (D2) to czyste funkcje z testami; płótno (D3)
//! rysuje skalę z podziałkami w pamięci podręcznej, a spoty i znacznik przy każdym rysowaniu.
//!
//! Kolor podpisu to oznaczenie nowości (add-dxcc D7). W trybie Contest czerwony oznacza stację,
//! która da punkty, a zielona ramka nowy mnożnik, tak jak czerwony znak i zielony wiersz
//! w oknie Cluster (add-band-segments D9). Duplikat jest szary i ma „✓” za znakiem
//! (add-contest-dupe-color D3).

use std::cell::Cell;
use std::collections::{BTreeMap, HashSet};

use iced::advanced::text::{self as atext, Paragraph as _};
use iced::widget::canvas::{self, Cache, Frame, Geometry, Path, Stroke};
use iced::widget::{Space, button, column, container, mouse_area, opaque, pick_list, pin, stack, text};
use iced::{Color, Element, Fill, Pixels, Point, Rectangle, Renderer, Size, Theme, alignment, mouse};
use serde::{Deserialize, Serialize};

use oxilog_core::band::{ModeGroup, mode_group};
use oxilog_core::spot::Spot;

use crate::app::{App, Message, unix_now};
use crate::ui::{Pick, SpotLook, pick};

/// Rozpiętość skali bez zapisanej wartości dla pasma.
pub const DEFAULT_SPAN: i64 = 25_000;
/// Najmniejsza rozpiętość skali (band-map, „Rozpiętość skali”).
pub const MIN_SPAN: i64 = 2_000;
/// Kroki podziałek w Hz, od najdrobniejszego (D1).
const STEPS: [i64; 9] = [100, 500, 1_000, 5_000, 10_000, 25_000, 50_000, 100_000, 250_000];
/// Najmniejszy odstęp opisanych podziałek w pikselach.
const TICK_GAP: f32 = 40.0;
/// Spot starszy niż tyle sekund jest rysowany bledziej.
const FADE_AFTER: i64 = 15 * 60;
const LABEL_H: f32 = 16.0;
const TEXT_SIZE: f32 = 12.0;

/// Wartości filtra emisji: wszystkie emisje i trzy grupy, w kolejności na liście
/// (simplify-bandmap-mode-filter D1, D3).
pub const FILTERS: [&str; 4] = ["", CW, DIGITAL, PHONE];
pub const CW: &str = "CW";
pub const DIGITAL: &str = "DIGITAL";
pub const PHONE: &str = "PHONE";

/// Ustawienia Band Map: rozpiętość skali zapamiętana dla każdego pasma osobno (D1) i filtr
/// emisji wspólny dla pasm; do odczytu służy [`crate::settings::Settings::band_map_filter`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BandMapSettings {
    pub span_by_band: BTreeMap<String, i64>,
    pub mode_filter: String,
}

impl BandMapSettings {
    /// Rozpiętość dla pasma, ograniczona do 2 kHz…szerokości pasma.
    pub fn span(&self, band: &str, width: i64) -> i64 {
        self.span_by_band.get(band).copied().unwrap_or(DEFAULT_SPAN).clamp(MIN_SPAN, width.max(MIN_SPAN))
    }

    /// Kółko myszy: przybliżenie (`zoom_in`) mnoży rozpiętość przez 0,8, oddalenie przez 1,25.
    pub fn zoom(&mut self, band: &str, width: i64, zoom_in: bool) {
        let span = self.span(band, width) as f64 * if zoom_in { 0.8 } else { 1.25 };
        let span = (span.round() as i64).clamp(MIN_SPAN, width.max(MIN_SPAN));
        self.span_by_band.insert(band.to_owned(), span);
    }
}

/// Widoczny zakres skali w Hz: dół i góra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Range {
    pub lo: i64,
    pub hi: i64,
}

/// Zakres skali: moja częstotliwość w środku, a przy granicy pasma zakres przesunięty tak,
/// żeby nie wychodził poza pasmo (D1).
pub fn scale_range(freq: i64, span: i64, band: (i64, i64)) -> Range {
    let width = band.1 - band.0;
    let span = span.clamp(1, width.max(1));
    let lo = (freq - span / 2).clamp(band.0, band.1 - span);
    Range { lo, hi: lo + span }
}

/// Krok podziałek: najdrobniejszy, przy którym opisy są co najmniej [`TICK_GAP`] px od siebie.
pub fn tick_step(span: i64, height: f32) -> i64 {
    let px_per_hz = height / span.max(1) as f32;
    STEPS.iter().copied().find(|s| *s as f32 * px_per_hz >= TICK_GAP).unwrap_or(STEPS[STEPS.len() - 1])
}

/// Położenie częstotliwości na osi (wyższe u góry), od 0 do `height`.
pub fn y_of(freq: i64, r: Range, height: f32) -> f32 {
    (r.hi - freq) as f32 / (r.hi - r.lo).max(1) as f32 * height
}

/// Częstotliwość z położenia na osi, zaokrąglona do 100 Hz (D4).
pub fn freq_at(y: f32, r: Range, height: f32) -> i64 {
    let f = r.hi as f64 - f64::from(y / height.max(1.0)) * (r.hi - r.lo) as f64;
    ((f / 100.0).round() as i64) * 100
}

/// Rozkład podpisów: górna krawędź podpisu dla każdego punktu (`None`: podpis pominięty,
/// bo się nie mieścił) i liczba pominiętych nad i pod moją częstotliwością.
#[derive(Debug, Clone, PartialEq)]
pub struct Labels {
    pub top: Vec<Option<f32>>,
    pub above: usize,
    pub below: usize,
}

/// Rozsuwa podpisy w pionie bez nakładania (D2): kolejność według położenia zostaje, podpisy
/// wychodzące poza okno przesuwają grupę z powrotem. Gdy wszystkie się nie mieszczą, zostają
/// najbliższe mojej częstotliwości (`center`).
pub fn layout_labels(ys: &[f32], label_h: f32, top: f32, bottom: f32, center: f32) -> Labels {
    let cap = ((bottom - top) / label_h).floor().max(0.0) as usize;
    let mut order: Vec<usize> = (0..ys.len()).collect();
    let (mut above, mut below) = (0, 0);
    if order.len() > cap {
        order.sort_by(|a, b| (ys[*a] - center).abs().total_cmp(&(ys[*b] - center).abs()));
        for &i in &order[cap..] {
            if ys[i] < center { above += 1 } else { below += 1 }
        }
        order.truncate(cap);
    }
    order.sort_by(|a, b| ys[*a].total_cmp(&ys[*b]).then(a.cmp(b)));
    let mut pos: Vec<f32> = Vec::with_capacity(order.len());
    for &i in &order {
        let want = (ys[i] - label_h / 2.0).max(top);
        pos.push(pos.last().map_or(want, |p| want.max(p + label_h)));
    }
    // Wyjście poza dół: grupa w górę, od końca.
    let mut limit = bottom;
    for p in pos.iter_mut().rev() {
        *p = p.min(limit - label_h);
        limit = *p;
    }
    let mut out = vec![None; ys.len()];
    for (k, &i) in order.iter().enumerate() {
        out[i] = Some(pos[k]);
    }
    Labels { top: out, above, below }
}

/// Moja częstotliwość: z połączonego radia, a bez radia z pola New QSO.
pub fn my_freq(app: &App) -> Option<i64> {
    if let Some(s) = &app.rig_state {
        return Some(s.freq_hz);
    }
    let log = app.core.log.as_ref()?;
    crate::fields::parse_khz(&log.entry.freq_khz).ok().flatten()
}

/// Pasmo częstotliwości z zakresem i rozpiętością skali. Zakres pochodzi z karty Pasma i emisje, a dla
/// pasm spoza niej z ADIF (add-band-segments D7).
pub fn band_of(app: &App, freq: i64) -> Option<(&'static str, (i64, i64), i64)> {
    let (band, lo, hi) = oxilog_core::band::band_range_for_freq(freq)?;
    let (lo, hi) = app.spots.plan().get(band).map_or((lo, hi), |s| (s.start, s.end));
    Some((band, (lo, hi), app.settings.band_map.span(band, hi - lo)))
}

/// Tekst częstotliwości w kHz do podziałek: z jedną cyfrą po przecinku, gdy krok jest drobny.
fn tick_text(hz: i64, step: i64, lang_pl: bool) -> String {
    let s = if step < 1000 { format!("{:.1}", hz as f64 / 1000.0) } else { (hz / 1000).to_string() };
    if lang_pl { s.replace('.', ",") } else { s }
}

/// Spoty Band Mapy ze wszystkich pasm (bandmap-latest-spot D1–D4): najnowszy dla każdego
/// pasma, znaku i emisji (`spots` są od najnowszych), bez wyczyszczonych. Wyczyszczone odpadają
/// dopiero po wyborze najnowszego, żeby w ich miejsce nie wszedł starszy spot tej samej
/// stacji (add-bandmap-clear-menu D2).
pub fn shown_spots<'a>(spots: &'a [Spot], hidden: &HashSet<u64>) -> impl Iterator<Item = &'a Spot> {
    let mut seen = HashSet::new();
    spots.iter().filter(move |s| seen.insert((s.band, s.dx_call.as_str(), s.mode))).filter(|s| !hidden.contains(&s.id))
}

/// Wartość filtra dla grupy, do której należy emisja.
pub fn filter_for(mode: &str) -> &'static str {
    match mode_group(mode) {
        Some(ModeGroup::Cw) => CW,
        Some(ModeGroup::Digital) => DIGITAL,
        Some(ModeGroup::Phone) => PHONE,
        None => "",
    }
}

/// Czy spot o emisji `mode` pasuje do filtra; spot bez emisji pasuje zawsze
/// (simplify-bandmap-mode-filter D2).
pub fn mode_fits(filter: &str, mode: Option<&str>) -> bool {
    filter.is_empty() || mode.is_none_or(|mode| filter_for(mode) == filter)
}

/// Spoty do narysowania: z pasma `band`, pasujące do filtra emisji i z widocznego zakresu. Zakres jest sprawdzany na końcu,
/// żeby najnowszy spot poza zakresem ukrywał starsze; to samo dotyczy spotu poza granicami
/// pasma, bo skala poza nie nie wychodzi (add-band-segments D6). Pozostałe nie są rysowane ani liczone
/// jako pominięte (add-band-map D2).
pub fn visible_spots<'a>(spots: &'a [Spot], hidden: &HashSet<u64>, filter: &str, band: &str, range: Range) -> Vec<&'a Spot> {
    shown_spots(spots, hidden).filter(|s| s.band == Some(band) && mode_fits(filter, s.mode) && (range.lo..=range.hi).contains(&s.freq_hz)).collect()
}

/// Odległość, w której wybrany spot nadal jest punktem wyjścia skoku: radio może zaokrąglić
/// częstotliwość, a dalej jest to już ręczne przestrojenie (add-contest-bandmap-jump D2).
const JUMP_NEAR: i64 = 100;

/// Następna stacja pasma `band` w górę albo w dół od częstotliwości `freq`: pasująca do filtra emisji, także
/// spoza widocznego zakresu, bez duplikatów i spotów poza granicami pasma (add-contest-bandmap-jump D1, D2). `selected` to
/// ostatnio wybrany spot; rozróżnia stacje na jednej częstotliwości.
pub fn next_station<'a>(
    spots: &'a [Spot],
    hidden: &HashSet<u64>,
    filter: &str,
    band: &str,
    (freq, selected): (i64, Option<&Spot>),
    up: bool,
    is_dupe: impl Fn(&Spot) -> bool,
) -> Option<&'a Spot> {
    fn key(s: &Spot) -> (i64, &str) {
        (s.freq_hz, s.dx_call.as_str())
    }
    let from = selected.filter(|s| (s.freq_hz - freq).abs() <= JUMP_NEAR).map(key);
    let stations = shown_spots(spots, hidden).filter(|s| s.band == Some(band) && mode_fits(filter, s.mode) && !s.outside && !is_dupe(s));
    if up {
        stations.filter(|s| from.map_or(s.freq_hz > freq, |from| key(s) > from)).min_by_key(|s| key(s))
    } else {
        stations.filter(|s| from.map_or(s.freq_hz < freq, |from| key(s) < from)).max_by_key(|s| key(s))
    }
}

/// Czy spot jest rysowany bledziej; takie spoty usuwa „Wyczyść starsze niż 15 min”
/// (add-bandmap-clear-menu D3).
fn is_old(s: &Spot, now: i64) -> bool {
    now - s.time > FADE_AFTER
}

/// Numery spotów pasma `band` do ukrycia przez „Wyczyść starsze niż 15 min”.
pub fn old_ids(spots: &[Spot], band: &str, now: i64) -> impl Iterator<Item = u64> {
    spots.iter().filter(move |s| s.band == Some(band) && is_old(s, now)).map(|s| s.id)
}

/// Czy „Wyczyść starsze niż 15 min” usunęłoby coś ze skali pasma `band`.
pub fn can_clear_old(spots: &[Spot], hidden: &HashSet<u64>, band: &str, now: i64) -> bool {
    shown_spots(spots, hidden).any(|s| s.band == Some(band) && is_old(s, now))
}

/// Podpis stacji. „✓” odróżnia duplikat od bladego starego spotu także wtedy, gdy kolor
/// podpisu jest inny niż szary (add-contest-dupe-color D3).
fn label_text(spot: &Spot, look: &SpotLook) -> String {
    if look.dupe { format!("{} ✓", spot.dx_call) } else { spot.dx_call.clone() }
}

/// Kolor podpisu i kolor ramki. Ramka mnożnika jest także przy spocie zaznaczonym i starym,
/// i nie blednie.
fn label_colors(theme: &Theme, look: &SpotLook, selected: bool, old: bool) -> (Color, Option<Color>) {
    let p = theme.extended_palette();
    let base = match look.marks.strongest() {
        _ if look.dupe => crate::style::dupe_text(theme),
        Some(mark) => crate::style::mark_colors(theme, mark).0,
        None => p.background.base.text,
    };
    let color = if selected { p.primary.base.color } else if old { Color { a: 0.4, ..base } } else { base };
    (color, look.multiplier.then(|| crate::style::multiplier_frame(theme)))
}

/// Ramka podpisu o szerokości tekstu `width`: niższa od podpisu, żeby ramki sąsiednich
/// podpisów się nie stykały.
fn label_frame(label_x: f32, top: f32, width: f32) -> Rectangle {
    Rectangle::new(Point::new(label_x - 3.5, top + 1.0), Size::new(width + 7.0, LABEL_H - 2.0))
}

/// Okno Band Map: płótno albo informacja, gdy częstotliwość jest nieznana lub poza pasmami.
pub fn band_map_window(app: &App) -> Element<'_, Message> {
    let Some(freq) = my_freq(app) else { return info(tr!("bandmap-no-freq")) };
    let Some((_, band, span)) = band_of(app, freq) else { return info(tr!("bandmap-no-band")) };
    let range = scale_range(freq, span, band);
    let lang_pl = crate::i18n::lang() == crate::i18n::Lang::Pl;
    let band_name = oxilog_core::band::band_for_freq(freq).unwrap_or_default();
    let current = visible_spots(app.spots.spots(), &app.bandmap_hidden, app.settings.band_map_filter(), band_name, range);
    let marks = current.iter().map(|s| app.spot_look(s)).collect();
    let scale = canvas::Canvas::new(BandMapCanvas {
        cache: &app.bandmap_cache,
        key: &app.bandmap_key,
        freq,
        range,
        spots: current,
        marks,
        now: unix_now(),
        lang_pl,
        selected: app.spot_selected,
    })
    .width(Fill)
    .height(Fill);
    column![mode_picker(app), with_menu(app, scale.into(), band_name)].into()
}

/// Lista emisji nad skalą. Jej otwarcie zamyka menu podręczne, bo warstwa łapiąca kliknięcia
/// leży tylko nad skalą (add-bandmap-mode-filter D4).
fn mode_picker(app: &App) -> Element<'_, Message> {
    let names = [tr!("bandmap-mode-all"), tr!("bandmap-mode-cw"), tr!("bandmap-mode-digi"), tr!("bandmap-mode-phone")];
    let modes: Vec<_> = names.into_iter().zip(FILTERS).map(|(name, filter)| pick(name, filter)).collect();
    let selected = modes.iter().find(|p| p.value == app.settings.band_map_filter()).cloned();
    let list = pick_list(modes, selected, |p: Pick<&str>| Message::BandMapMode(p.value.to_owned()))
        .on_open(Message::BandMapMenu(None))
        .style(crate::style::pick)
        .text_size(13)
        .padding([3, 6])
        .width(Fill);
    container(list).padding([2, 4]).into()
}

/// Szerokość menu podręcznego; w węższym oknie menu zwęża się do szerokości okna.
const MENU_W: f32 = 230.0;
const MENU_ROW_H: f32 = 26.0;
const MENU_PAD: f32 = 4.0;

/// Wysokość menu z `items` poleceniami i marginesem ramki.
pub const fn menu_height(items: usize) -> f32 {
    items as f32 * MENU_ROW_H + 2.0 * MENU_PAD
}

/// Wysokość menu Band Mapy.
const MENU_H: f32 = menu_height(2);

/// Miejsce otwartego menu podręcznego na skali Band Mapy albo nad tabelą spotów.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MenuPlace {
    pub x: f32,
    pub y: f32,
    pub width: f32,
}

/// Menu przy kursorze, a przy prawej i dolnej krawędzi przesunięte tak, żeby mieściło się
/// w obszarze `bounds` (add-bandmap-clear-menu D4).
pub fn menu_place(at: Point, bounds: Size, height: f32) -> MenuPlace {
    let width = MENU_W.min(bounds.width);
    MenuPlace { x: at.x.min(bounds.width - width).max(0.0), y: at.y.min(bounds.height - height).max(0.0), width }
}

/// Polecenie menu podręcznego; bez komunikatu nieaktywne.
pub fn menu_item<'a>(label: String, message: Option<Message>) -> Element<'a, Message> {
    button(text(label).size(13).wrapping(text::Wrapping::None))
        .width(Fill)
        .height(MENU_ROW_H)
        .padding([4, 10])
        .clip(true)
        .style(button::text)
        .on_press_maybe(message)
        .into()
}

/// Menu podręczne z poleceniami w miejscu `place`.
pub fn menu_at<'a>(place: MenuPlace, items: impl IntoIterator<Item = Element<'a, Message>>) -> Element<'a, Message> {
    let menu = container(column(items)).width(place.width).padding(MENU_PAD).style(crate::style::menu);
    pin(opaque(menu)).x(place.x).y(place.y).into()
}

/// Warstwa pod menu: zamyka je kliknięciem i zasłania treść przed myszą.
pub fn menu_catcher<'a>(close: Message) -> Element<'a, Message> {
    opaque(mouse_area(Space::new().width(Fill).height(Fill)).on_press(close.clone()).on_right_press(close))
}

/// Skala z menu podręcznym nad nią. Stos jest także przy zamkniętym menu, żeby otwarcie nie
/// przebudowywało płótna.
fn with_menu<'a>(app: &App, scale: Element<'a, Message>, band: &'static str) -> Element<'a, Message> {
    let Some(place) = app.bandmap_menu else { return stack![scale, Space::new()].into() };
    let (spots, hidden) = (app.spots.spots(), &app.bandmap_hidden);
    let old = can_clear_old(spots, hidden, band, unix_now()).then_some(Message::BandMapClearOld(band));
    let all = shown_spots(spots, hidden).next().is_some().then_some(Message::BandMapClearAll);
    let items = [menu_item(tr!("bandmap-clear-old", band = band), old), menu_item(tr!("bandmap-clear-all"), all)];
    stack![scale, menu_catcher(Message::BandMapMenu(None)), menu_at(place, items)].into()
}

fn info(s: String) -> Element<'static, Message> {
    container(text(s).size(13)).padding(8).center_x(Fill).into()
}

struct BandMapCanvas<'a> {
    cache: &'a Cache,
    /// Zakres i rozmiar, dla których skala jest w pamięci podręcznej.
    key: &'a Cell<Option<ScaleKey>>,
    freq: i64,
    range: Range,
    spots: Vec<&'a Spot>,
    /// Najmocniejsze oznaczenie nowości każdego spotu (add-dxcc D7): kolor podpisu.
    marks: Vec<SpotLook>,
    now: i64,
    lang_pl: bool,
    selected: Option<u64>,
}

/// Rozmieszczenie na płótnie: oś, spoty i ich podpisy (wspólne dla rysowania i kliknięć).
struct Scene {
    axis_x: f32,
    label_x: f32,
    /// (indeks spotu, y punktu na skali, górna krawędź podpisu)
    labels: Vec<(usize, f32, f32)>,
    above: usize,
    below: usize,
}

/// Margines skali u góry i u dołu (miejsce na liczbę pominiętych podpisów).
const PAD_Y: f32 = 18.0;

impl BandMapCanvas<'_> {
    fn inner_h(bounds: Size) -> f32 {
        (bounds.height - 2.0 * PAD_Y).max(1.0)
    }

    fn y(&self, freq: i64, bounds: Size) -> f32 {
        PAD_Y + y_of(freq, self.range, Self::inner_h(bounds))
    }

    /// Położenie znacznika: moja częstotliwość, a poza granicami pasma kraniec skali
    /// (add-band-segments D7).
    fn my_y(&self, bounds: Size) -> f32 {
        self.y(self.freq.clamp(self.range.lo, self.range.hi), bounds)
    }

    fn scene(&self, bounds: Size) -> Scene {
        // Lewa część zostaje wolna na stanowiska teamu (add-station-presence); opisy podziałek
        // przy osi, podpisy spotów po prawej.
        let axis_x = (bounds.width * 0.4).max(84.0);
        let label_x = axis_x + 34.0;
        let ys: Vec<f32> = self.spots.iter().map(|s| self.y(s.freq_hz, bounds)).collect();
        let center = self.my_y(bounds);
        let l = layout_labels(&ys, LABEL_H, PAD_Y, bounds.height - PAD_Y, center);
        let labels = l.top.iter().enumerate().filter_map(|(i, t)| t.map(|t| (i, ys[i], t))).collect();
        Scene { axis_x, label_x, labels, above: l.above, below: l.below }
    }
}

/// Szerokość tekstu w jednym wierszu.
pub(crate) fn text_width(s: &str, size: f32, bold: bool) -> f32 {
    <Renderer as atext::Renderer>::Paragraph::with_text(atext::Text {
        content: s,
        bounds: Size::INFINITE,
        size: Pixels(size),
        line_height: atext::LineHeight::default(),
        font: if bold { crate::table::bold() } else { crate::table::UI_FONT },
        align_x: atext::Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: atext::Shaping::default(),
        wrapping: atext::Wrapping::None,
    })
    .min_width()
}

fn put_text(f: &mut Frame, s: String, at: Point, color: Color, h: alignment::Horizontal, bold: bool) {
    f.fill_text(canvas::Text {
        content: s,
        position: at,
        color,
        size: Pixels(TEXT_SIZE),
        font: if bold { crate::table::bold() } else { crate::table::UI_FONT },
        align_x: h.into(),
        align_y: alignment::Vertical::Center,
        ..canvas::Text::default()
    });
}

/// Co wyznacza wygląd skali: zakres, moja częstotliwość, wymiary płótna i język.
pub type ScaleKey = (Range, i64, u32, u32, bool);

/// Ostatnie naciśnięcie przycisku myszy na płótnie: czas i miejsce.
#[derive(Default)]
pub struct Press(Option<(std::time::Instant, Point)>);

/// Drugie naciśnięcie w tym samym miejscu tuż po pierwszym (dwuklik z nawyku z okna Cluster)
/// nie może trafić w skalę przesuniętą przez pierwsze.
const REPEAT_WINDOW: std::time::Duration = std::time::Duration::from_millis(600);

impl Press {
    /// Czy naciśnięcie jest powtórzeniem poprzedniego; zapamiętuje je.
    fn repeated(&mut self, now: std::time::Instant, at: Point) -> bool {
        let repeated = self.0.is_some_and(|(t, p)| now.duration_since(t) < REPEAT_WINDOW && p.distance(at) < 6.0);
        self.0 = Some((now, at));
        repeated
    }
}

impl canvas::Program<Message> for BandMapCanvas<'_> {
    type State = Press;

    fn update(&self, press: &mut Press, event: &canvas::Event, bounds: Rectangle, cursor: mouse::Cursor) -> Option<canvas::Action<Message>> {
        let p = cursor.position_in(bounds)?;
        match event {
            canvas::Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let dy = match delta {
                    mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. } => *y,
                };
                (dy != 0.0).then(|| canvas::Action::publish(Message::BandMapZoom(dy > 0.0)).and_capture())
            }
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if press.repeated(std::time::Instant::now(), p) {
                    return Some(canvas::Action::capture());
                }
                let scene = self.scene(bounds.size());
                // Trafienie w podpis spotu: jak dwuklik w oknie Cluster (D4).
                let hit = scene.labels.iter().find(|(_, _, top)| p.x >= scene.label_x - 4.0 && p.y >= *top && p.y < top + LABEL_H);
                let msg = match hit {
                    Some((i, ..)) => Message::SpotOpen(self.spots[*i].id),
                    None => {
                        let y = (p.y - PAD_Y).clamp(0.0, Self::inner_h(bounds.size()));
                        Message::BandMapTune(freq_at(y, self.range, Self::inner_h(bounds.size())))
                    }
                };
                Some(canvas::Action::publish(msg).and_capture())
            }
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                Some(canvas::Action::publish(Message::BandMapMenu(Some(menu_place(p, bounds.size(), MENU_H)))).and_capture())
            }
            _ => None,
        }
    }

    fn draw(&self, _: &Press, renderer: &Renderer, theme: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let p = theme.extended_palette();
        let size = bounds.size();
        let scene = self.scene(size);
        let text_c = p.background.base.text;
        let weak = Color { a: 0.55, ..text_c };

        // Skala z podziałkami: w pamięci podręcznej, przerysowanie przy zmianie zakresu albo rozmiaru.
        let key = Some((self.range, self.freq, size.width as u32, size.height as u32, self.lang_pl));
        let my_y = self.my_y(size);
        if self.key.get() != key {
            self.cache.clear();
            self.key.set(key);
        }
        let scale = self.cache.draw(renderer, size, |f| {
            let axis = Path::line(Point::new(scene.axis_x, PAD_Y), Point::new(scene.axis_x, size.height - PAD_Y));
            f.stroke(&axis, Stroke::default().with_color(text_c).with_width(1.5));
            let step = tick_step(self.range.hi - self.range.lo, Self::inner_h(size));
            let minor = (step / 5).max(100);
            let mut t = (self.range.lo + minor - 1) / minor * minor;
            while t <= self.range.hi {
                let y = self.y(t, size);
                let major = t % step == 0;
                let len = if major { 10.0 } else { 4.0 };
                f.stroke(&Path::line(Point::new(scene.axis_x - len, y), Point::new(scene.axis_x, y)), Stroke::default().with_color(weak).with_width(1.0));
                // Opis podziałki przy mojej częstotliwości ustępuje jej opisowi.
                if major && (y - my_y).abs() >= LABEL_H {
                    put_text(f, tick_text(t, step, self.lang_pl), Point::new(scene.axis_x - 13.0, y), weak, alignment::Horizontal::Right, false);
                }
                t += minor;
            }
        });

        let mut f = Frame::new(renderer, size);
        // Spoty: punkt na osi, linia do podpisu, znak stacji; starsze bledsze.
        for &(i, y, top) in &scene.labels {
            let s = self.spots[i];
            let old = is_old(s, self.now);
            let selected = self.selected == Some(s.id);
            // Kolor podpisu według nowości, bez tła, żeby skala pozostała czytelna (D7).
            let (color, frame) = label_colors(theme, &self.marks[i], selected, old);
            let label = label_text(s, &self.marks[i]);
            let mid = top + LABEL_H / 2.0;
            f.stroke(
                &Path::new(|b| {
                    b.move_to(Point::new(scene.axis_x, y));
                    b.line_to(Point::new(scene.axis_x + 12.0, y));
                    b.line_to(Point::new(scene.label_x - 4.0, mid));
                }),
                Stroke::default().with_color(Color { a: color.a * 0.6, ..color }).with_width(1.0),
            );
            if let Some(frame) = frame {
                let r = label_frame(scene.label_x, top, text_width(&label, TEXT_SIZE, !old));
                f.stroke(&Path::rounded_rectangle(r.position(), r.size(), 3.0.into()), Stroke::default().with_color(frame).with_width(1.5));
            }
            put_text(&mut f, label, Point::new(scene.label_x, mid), color, alignment::Horizontal::Left, !old);
        }
        if scene.above > 0 {
            put_text(&mut f, format!("▲ +{}", scene.above), Point::new(scene.label_x, PAD_Y / 2.0), weak, alignment::Horizontal::Left, false);
        }
        if scene.below > 0 {
            put_text(&mut f, format!("▼ +{}", scene.below), Point::new(scene.label_x, size.height - PAD_Y / 2.0), weak, alignment::Horizontal::Left, false);
        }
        // Moja częstotliwość: kreska przez oś i opis w kolorze akcentu w miejscu opisu podziałki.
        let y = self.my_y(size);
        // Akcent motywu, nie czerwony: czerwień na skali oznacza nowość spotu (add-dxcc D7).
        let accent = p.primary.strong.color;
        f.stroke(&Path::line(Point::new(scene.axis_x - 10.0, y), Point::new(scene.axis_x + 12.0, y)), Stroke::default().with_color(accent).with_width(2.0));
        let khz = if self.lang_pl { format!("{:.1}", self.freq as f64 / 1000.0).replace('.', ",") } else { format!("{:.1}", self.freq as f64 / 1000.0) };
        put_text(&mut f, khz, Point::new(scene.axis_x - 13.0, y), accent, alignment::Horizontal::Right, true);
        vec![scale, f.into_geometry()]
    }

    fn mouse_interaction(&self, _: &Press, bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Interaction {
        if cursor.is_over(bounds) { mouse::Interaction::Pointer } else { mouse::Interaction::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dxcc_state::{Mark, SpotMarks};

    const BAND_20M: (i64, i64) = (14_000_000, 14_350_000);

    fn spot(call: &str, khz: f64, mode: Option<&'static str>, time: i64) -> Spot {
        let freq_hz = (khz * 1000.0).round() as i64;
        Spot {
            id: 0,
            time,
            dx_call: call.into(),
            freq_hz,
            band: oxilog_core::band::band_for_freq(freq_hz),
            mode,
            mode_source: Default::default(),
            outside: false,
            spotter: "SP9AAA".into(),
            comment: String::new(),
            sota_ref: None, info: Default::default(),
            sources: Vec::new(),
        }
    }

    fn shown(spots: &[Spot], range: Range) -> Vec<(String, i64)> {
        visible_spots(spots, &HashSet::new(), "", "20M", range).iter().map(|s| (s.dx_call.clone(), s.freq_hz)).collect()
    }

    #[test]
    fn jeden_podpis_na_stacje_i_emisje() {
        let all = Range { lo: 14_000_000, hi: 14_350_000 };
        // Od najnowszych, jak w `SpotList::spots()`.
        let moved = [spot("DL1ABC", 14_031.0, Some("CW"), 120), spot("OK1XYZ", 14_025.2, Some("CW"), 90), spot("DL1ABC", 14_025.0, Some("CW"), 60)];
        assert_eq!(shown(&moved, all), vec![("DL1ABC".into(), 14_031_000), ("OK1XYZ".into(), 14_025_200)], "zostaje nowszy");

        let modes = [spot("DL1ABC", 14_250.0, Some("SSB"), 120), spot("DL1ABC", 14_025.0, Some("CW"), 60)];
        assert_eq!(shown(&modes, all).len(), 2, "dwie emisje");

        let unknown = [spot("DL1ABC", 14_070.0, None, 120), spot("DL1ABC", 14_071.0, None, 60), spot("DL1ABC", 14_025.0, Some("CW"), 30)];
        assert_eq!(shown(&unknown, all), vec![("DL1ABC".into(), 14_070_000), ("DL1ABC".into(), 14_025_000)], "spoty bez emisji to jedna grupa");

        // Najnowszy spot poza widocznym zakresem ukrywa starszy w zakresie.
        let near = Range { lo: 14_015_000, hi: 14_035_000 };
        let away = [spot("DL1ABC", 14_070.0, Some("CW"), 120), spot("DL1ABC", 14_025.0, Some("CW"), 60)];
        assert!(shown(&away, near).is_empty());

        // Spot z innego pasma nie wpływa na bieżące.
        let other = [spot("DL1ABC", 7_025.0, Some("CW"), 120), spot("DL1ABC", 14_025.0, Some("CW"), 60)];
        assert_eq!(shown(&other, all), vec![("DL1ABC".into(), 14_025_000)]);
    }

    /// simplify-bandmap-mode-filter 1.1: każda emisja pasuje do swojej grupy i do żadnej innej.
    #[test]
    fn dopasowanie_do_filtra_emisji() {
        let fitting = |mode| FILTERS.into_iter().filter(|f| mode_fits(f, mode)).collect::<Vec<_>>();
        for (group, modes) in [
            (CW, &["CW"][..]),
            (DIGITAL, &["DIGI", "FT8", "RTTY", "PSK31", "JT9", "FST4W"]),
            (PHONE, &["SSB", "USB", "LSB", "AM", "FM", "DMR"]),
        ] {
            for mode in modes {
                assert_eq!(fitting(Some(mode)), ["", group], "{mode}");
            }
        }
        for mode in oxilog_core::band::MODES {
            assert_eq!(fitting(Some(mode)).len(), 2, "{mode}");
        }
        assert_eq!(fitting(None), FILTERS, "spot bez emisji");
    }

    /// add-bandmap-mode-filter 2.2: filtr na skali.
    #[test]
    fn filtr_emisji_na_skali() {
        let all = Range { lo: 14_000_000, hi: 14_350_000 };
        let spots = [
            spot("DL1ABC", 14_200.0, Some("FT8"), 120),
            spot("OK1XYZ", 14_080.0, Some("FT4"), 110),
            spot("G4ABC", 14_025.0, Some("CW"), 100),
            spot("JA1ABC", 14_074.0, None, 90),
            spot("DL1ABC", 14_074.0, Some("FT8"), 60),
        ];
        let calls = |filter: &str, range: Range| -> Vec<(&str, i64)> {
            visible_spots(&spots, &HashSet::new(), filter, "20M", range).iter().map(|s| (s.dx_call.as_str(), s.freq_hz / 1000)).collect()
        };
        assert_eq!(calls(DIGITAL, all), [("DL1ABC", 14_200), ("OK1XYZ", 14_080), ("JA1ABC", 14_074)]);
        assert_eq!(calls("CW", all), [("G4ABC", 14_025), ("JA1ABC", 14_074)]);
        assert_eq!(calls("", all).len(), 4);
        let near = Range { lo: 14_060_000, hi: 14_090_000 };
        assert_eq!(calls(DIGITAL, near), [("OK1XYZ", 14_080), ("JA1ABC", 14_074)], "starszy spot DL1ABC nie wraca");
    }

    /// add-contest-bandmap-jump 1.1: kolejność, zakres, filtr i punkt wyjścia skoku.
    #[test]
    fn nastepna_stacja() {
        let mut spots = [
            spot("DL1ABC", 14_027.0, Some("CW"), 100),
            spot("OK1XYZ", 14_027.0, Some("CW"), 100),
            spot("G4ABC", 14_031.0, None, 100),
            spot("SP1RTY", 14_040.0, Some("RTTY"), 100),
            spot("JA1ABC", 14_300.0, Some("SSB"), 100),
            spot("F5ABC", 7_010.0, Some("CW"), 100),
        ];
        for (id, s) in (1..).zip(&mut spots) {
            s.id = id;
            s.band = oxilog_core::band::band_for_freq(s.freq_hz);
        }
        let next = |hidden: &[u64], filter: &str, freq: i64, selected: Option<usize>, up: bool, dupe: &str| {
            let hidden = hidden.iter().copied().collect();
            next_station(&spots, &hidden, filter, "20M", (freq, selected.map(|i| &spots[i])), up, |s| s.dx_call == dupe).map(|s| s.dx_call.as_str())
        };
        // W górę i w dół, dwie stacje na jednej częstotliwości, koniec listy i inne pasmo.
        assert_eq!(next(&[], "", 14_025_000, None, true, ""), Some("DL1ABC"));
        assert_eq!(next(&[], "", 14_027_000, Some(0), true, ""), Some("OK1XYZ"));
        assert_eq!(next(&[], "", 14_027_000, Some(1), true, ""), Some("G4ABC"));
        assert_eq!(next(&[], "", 14_031_000, Some(2), false, ""), Some("OK1XYZ"));
        assert_eq!(next(&[], "", 14_027_000, Some(1), false, ""), Some("DL1ABC"));
        assert_eq!(next(&[], "", 14_027_000, Some(0), false, ""), None);
        assert_eq!(next(&[], "", 14_300_000, Some(4), true, ""), None);
        assert_eq!(next(&[], "", 14_027_000, None, true, ""), Some("G4ABC"), "bez wybranego spotu stacja na tej częstotliwości się nie liczy");
        // Filtr, spot bez emisji, stacja daleko poza skalą, wyczyszczona i duplikat.
        assert_eq!(next(&[], "CW", 14_027_000, Some(1), true, ""), Some("G4ABC"), "bez emisji");
        assert_eq!(next(&[], "CW", 14_031_000, Some(2), true, ""), None);
        assert_eq!(next(&[], PHONE, 14_031_000, Some(2), true, ""), Some("JA1ABC"));
        assert_eq!(next(&[1], "", 14_025_000, None, true, ""), Some("OK1XYZ"));
        assert_eq!(next(&[], "", 14_025_000, None, true, "DL1ABC"), Some("OK1XYZ"));
        // Radio zaokrągliło o 5 Hz w dół; ręczne przestrojenie o ponad 100 Hz.
        assert_eq!(next(&[], "", 14_026_995, Some(1), true, ""), Some("G4ABC"));
        assert_eq!(next(&[], "", 14_026_800, Some(1), true, ""), Some("DL1ABC"));
    }

    /// add-bandmap-clear-menu 1.1: wyczyszczona stacja wraca tylko z nowszym spotem.
    #[test]
    fn powrot_wyczyszczonej_stacji() {
        use oxilog_core::spot::{SpotList, SpotSource};
        let now = 1_000_000;
        let all = Range { lo: 14_000_000, hi: 14_350_000 };
        let from = |server: u32, s: Spot| Spot { sources: vec![SpotSource::Server(server)], ..s };
        let shown = |list: &SpotList, hidden: &HashSet<u64>| -> Vec<i64> {
            visible_spots(list.spots(), hidden, "", "20M", all).iter().map(|s| s.freq_hz).collect()
        };
        let mut list = SpotList::default();
        let cleared = from(1, spot("DL1ABC", 14_031.0, Some("CW"), now - 960));
        list.add(cleared.clone(), now);
        let hidden: HashSet<u64> = list.spots().iter().map(|s| s.id).collect();
        assert!(shown(&list, &hidden).is_empty());

        assert!(list.add(from(2, cleared), now), "ten sam spot z drugiego serwera");
        assert!(shown(&list, &hidden).is_empty());

        list.add(from(1, spot("DL1ABC", 14_025.0, Some("CW"), now - 1800)), now);
        assert_eq!(list.spots().len(), 2, "starszy spot z sh/dx jest na liście Clustera");
        assert!(shown(&list, &hidden).is_empty(), "ale nie na skali");

        list.add(from(1, spot("DL1ABC", 14_025.0, Some("CW"), now)), now);
        assert_eq!(shown(&list, &hidden), [14_025_000], "nowszy spot przywraca stację");
    }

    /// add-band-segments 4.3: najnowszy spot poza granicami pasma ukrywa starszy.
    #[test]
    fn stacja_za_granica_pasma() {
        use oxilog_core::segments::BandPlan;
        use oxilog_core::spot::SpotList;
        let now = 1_000_000;
        let mut list = SpotList::default();
        list.add(spot("K1ABC", 7_150.0, Some("SSB"), now - 60), now);
        list.add(spot("K1ABC", 7_225.0, Some("SSB"), now), now);
        list.add(spot("DL1ABC", 7_195.0, Some("SSB"), now), now);
        let scale = |list: &SpotList| -> Vec<String> {
            let s = list.plan().get("40M").unwrap();
            visible_spots(list.spots(), &HashSet::new(), "", "40M", Range { lo: s.start, hi: s.end }).iter().map(|s| s.dx_call.clone()).collect()
        };
        let next = |list: &SpotList, freq, up| next_station(list.spots(), &HashSet::new(), "", "40M", (freq, None), up, |_| false).map(|s| s.dx_call.clone());
        assert_eq!(scale(&list), ["DL1ABC"]);
        assert_eq!((next(&list, 7_196_000, true), next(&list, 7_225_000, false).as_deref()), (None, Some("DL1ABC")));
        list.set_plan(BandPlan::with([("40M", [7_000_000, 7_040_000, 7_060_000, 7_300_000].into())]));
        assert_eq!(scale(&list).len(), 2);
        assert_eq!(next(&list, 7_196_000, true).as_deref(), Some("K1ABC"));
    }

    /// add-band-segments 5.3: kolor i ramka podpisu.
    #[test]
    fn wyglad_podpisu() {
        for theme in [Theme::Light, Theme::Dark] {
            let look = |row, multiplier, selected, old| {
                label_colors(&theme, &SpotLook { marks: SpotMarks { row, ..SpotMarks::default() }, multiplier, dupe: false }, selected, old)
            };
            let red = crate::style::mark_colors(&theme, Mark::New).0;
            let plain = theme.extended_palette().background.base.text;
            let frame = look(None, true, false, false).1;
            assert!(frame.is_some());
            assert_eq!(look(Some(Mark::New), true, false, false), (red, frame));
            assert_eq!(look(Some(Mark::New), false, false, false), (red, None));
            assert_eq!(look(None, true, false, false), (plain, frame));
            assert_eq!(look(None, false, false, false), (plain, None));
            // Zaznaczony i stary: kolor podpisu inny, ramka ta sama.
            assert_eq!(look(Some(Mark::New), true, true, true), (theme.extended_palette().primary.base.color, frame));
            assert_eq!(look(Some(Mark::New), true, false, true), (Color { a: 0.4, ..red }, frame));
            // Duplikat: szary bez ramki, a „✓” także przy starym i zaznaczonym.
            let dupe = SpotLook { dupe: true, ..SpotLook::default() };
            let grey = crate::style::dupe_text(&theme);
            assert_eq!(label_colors(&theme, &dupe, false, false), (grey, None));
            assert_eq!(label_colors(&theme, &dupe, false, true), (Color { a: 0.4, ..grey }, None));
            assert_eq!(label_colors(&theme, &dupe, true, true), (theme.extended_palette().primary.base.color, None));
            let station = spot("DL2XYZ", 14_030.0, Some("CW"), 0);
            assert_eq!([dupe, SpotLook::default()].map(|l| label_text(&station, &l)), ["DL2XYZ ✓", "DL2XYZ"]);
        }
        // Dwa sąsiednie podpisy: między ramkami zostaje miejsce także po doliczeniu grubości linii.
        let (upper, lower) = (label_frame(100.0, 0.0, 50.0), label_frame(100.0, LABEL_H, 50.0));
        assert!(lower.y - (upper.y + upper.height) >= 1.5);
        assert!(upper.x < 100.0 && upper.x + upper.width > 150.0);
        assert!(text_width("DL1ABC", TEXT_SIZE, true) > text_width("DL1", TEXT_SIZE, true));
    }

    #[test]
    fn miejsce_menu() {
        let bounds = Size::new(400.0, 500.0);
        assert_eq!(menu_place(Point::new(50.0, 100.0), bounds, MENU_H), MenuPlace { x: 50.0, y: 100.0, width: MENU_W }, "przy kursorze");
        let corner = menu_place(Point::new(399.0, 499.0), bounds, MENU_H);
        assert_eq!((corner.x + corner.width, corner.y + MENU_H), (400.0, 500.0), "prawy dolny róg");
        let narrow = menu_place(Point::new(90.0, 100.0), Size::new(120.0, 500.0), MENU_H);
        assert_eq!(narrow, MenuPlace { x: 0.0, y: 100.0, width: 120.0 }, "okno węższe niż menu");
    }

    #[test]
    fn zakres_skali() {
        let r = scale_range(14_025_000, 20_000, BAND_20M);
        assert_eq!(r, Range { lo: 14_015_000, hi: 14_035_000 }, "moja częstotliwość w środku");
        assert!((y_of(14_025_000, r, 400.0) - 200.0).abs() < 0.01);
        // Przy dolnej granicy pasma skala się zatrzymuje, a znacznik odsuwa od środka.
        let r = scale_range(14_002_000, 20_000, BAND_20M);
        assert_eq!(r, Range { lo: 14_000_000, hi: 14_020_000 });
        assert!(y_of(14_002_000, r, 400.0) > 300.0, "znacznik pod środkiem");
        let r = scale_range(14_349_000, 20_000, BAND_20M);
        assert_eq!(r.hi, 14_350_000);
        // Rozpiętość większa niż pasmo: całe pasmo.
        assert_eq!(scale_range(14_100_000, 1_000_000, BAND_20M), Range { lo: 14_000_000, hi: 14_350_000 });
        // Wyższe częstotliwości u góry.
        assert!(y_of(14_030_000, r, 400.0) > y_of(14_340_000, r, 400.0));
    }

    #[test]
    fn kroki_podzialek() {
        assert_eq!(tick_step(2_000, 400.0), 500);
        assert_eq!(tick_step(50_000, 400.0), 5_000);
        assert_eq!(tick_step(350_000, 400.0), 50_000);
        assert_eq!(tick_step(2_000, 1600.0), 100, "wysokie okno: drobniejsze podziałki");
        assert_eq!(tick_text(14_025_500, 500, true), "14025,5");
        assert_eq!(tick_text(14_025_000, 5_000, true), "14025");
    }

    #[test]
    fn czestotliwosc_z_polozenia() {
        let r = Range { lo: 14_000_000, hi: 14_100_000 };
        // 14 031,23 kHz → 14 031,2 kHz.
        let y = y_of(14_031_230, r, 1000.0);
        assert_eq!(freq_at(y, r, 1000.0), 14_031_200);
        assert_eq!(freq_at(0.0, r, 1000.0), 14_100_000);
        assert_eq!(freq_at(1000.0, r, 1000.0), 14_000_000);
    }

    #[test]
    fn podpisy_bez_nakladania() {
        // Dwa spoty 200 Hz od siebie przy 20 kHz na 400 px: 4 px, podpisy 16 px.
        let r = Range { lo: 14_015_000, hi: 14_035_000 };
        let ys = [y_of(14_025_000, r, 400.0), y_of(14_025_200, r, 400.0)];
        let l = layout_labels(&ys, 16.0, 0.0, 400.0, 200.0);
        let (a, b) = (l.top[0].unwrap(), l.top[1].unwrap());
        assert!(a - b >= 16.0, "nie nachodzą: {a} {b}");
        assert!(b < a, "kolejność zachowana: wyższa częstotliwość wyżej");
        assert_eq!((l.above, l.below), (0, 0));
    }

    #[test]
    fn podpisy_przy_krawedzi() {
        let ys = [395.0, 396.0, 398.0, 2.0];
        let l = layout_labels(&ys, 16.0, 0.0, 400.0, 200.0);
        let tops: Vec<f32> = l.top.iter().map(|t| t.unwrap()).collect();
        assert!(tops.iter().all(|t| *t >= 0.0 && t + 16.0 <= 400.0), "wszystkie w oknie: {tops:?}");
        assert!(tops[0] < tops[1] && tops[1] < tops[2], "kolejność po przesunięciu grupy");
        assert_eq!(tops[3], 0.0);
    }

    #[test]
    fn przepelnienie() {
        // 10 spotów na 80 px mieści 5 podpisów: zostają najbliższe środka (y=40).
        let ys: Vec<f32> = (0..10).map(|i| i as f32 * 8.0).collect();
        let l = layout_labels(&ys, 16.0, 0.0, 80.0, 40.0);
        assert_eq!(l.top.iter().filter(|t| t.is_some()).count(), 5);
        assert!(l.top[5].is_some() && l.top[0].is_none() && l.top[9].is_none());
        assert_eq!(l.above + l.below, 5);
        assert_eq!((l.above, l.below), (3, 2));
    }

    #[test]
    fn powtorzone_nacisniecie() {
        let mut p = Press::default();
        let t = std::time::Instant::now();
        assert!(!p.repeated(t, Point::new(100.0, 200.0)));
        assert!(p.repeated(t + std::time::Duration::from_millis(150), Point::new(101.0, 201.0)), "dwuklik w to samo miejsce");
        assert!(!p.repeated(t + std::time::Duration::from_millis(900), Point::new(101.0, 201.0)), "kolejne kliknięcie po chwili");
        assert!(!p.repeated(t + std::time::Duration::from_millis(1000), Point::new(101.0, 260.0)), "inne miejsce");
    }

    #[test]
    fn rozpietosc_dla_pasma() {
        let mut s = BandMapSettings::default();
        assert_eq!(s.span("20M", 350_000), DEFAULT_SPAN);
        s.zoom("20M", 350_000, true);
        assert_eq!(s.span("20M", 350_000), 20_000);
        assert_eq!(s.span("40M", 300_000), DEFAULT_SPAN, "inne pasmo bez zmian");
        for _ in 0..30 {
            s.zoom("20M", 350_000, true);
        }
        assert_eq!(s.span("20M", 350_000), MIN_SPAN);
        for _ in 0..40 {
            s.zoom("30M", 50_000, false);
        }
        assert_eq!(s.span("30M", 50_000), 50_000, "najwyżej szerokość pasma");
    }
}
