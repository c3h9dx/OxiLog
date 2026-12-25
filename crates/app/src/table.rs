//! Tabela QSO okien Log i Last QSO. iced nie ma tabeli z wirtualizacją, więc rysujemy
//! tylko wiersze widoczne w przewijanym obszarze, a resztę zastępują puste odstępy.

use iced::font::Weight;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{Space, button, column, container, mouse_area, responsive, row, rule, scrollable, text, tooltip};
use iced::{Color, Element, Fill, Font, Size, Theme};
use oxilog_core::QsoRow;
use oxilog_core::model::{Confirmation, QslRcvd, SentView, UploadService};
use oxilog_core::station_fields::STATION_FIELDS;
use oxilog_core::store::PendingState;

use crate::app::{App, Message, TableId};
use crate::column_menu::{ColumnMenu, RightClickArea};
use crate::column_resize::ResizeHandles;
use crate::fields::{format_khz, format_value};
use crate::i18n::field_label;
use crate::listview::{Column, QsoTable};

pub const ROW_H: f32 = 24.0;
/// Kolor oznaczający pole nadpisane w QSO (jak w wersji egui).
pub const OVERRIDDEN: Color = Color::from_rgb8(230, 140, 20);
pub const HEADER_RULE_H: f32 = 1.0;
const HORIZONTAL_SCROLLBAR_H: f32 = 10.0;

/// Krój interfejsu: systemowy bezszeryfowy macOS. Bez nazwy rodziny pogrubienie trafiało
/// w inny krój niż zwykły tekst.
pub const UI_FONT: Font = Font::with_name("Helvetica Neue");

/// Szerokość pionowego paska przewijania odejmowana od dostępnej szerokości tabeli, żeby
/// ostatnia kolumna nie wchodziła pod pasek.
pub const SCROLLBAR_W: f32 = 12.0;

/// Szerokości kolumn dla dostępnej szerokości: podstawowe, gdy się nie mieszczą (wtedy tabela
/// przewija się w poziomie), a w szerszym obszarze powiększone proporcjonalnie tak, że suma
/// jest dokładnie równa `available` (reszta z zaokrągleń w ostatniej kolumnie).
/// Wspólne dla tabeli QSO i tabeli spotów (`improve-cluster-window`, D1).
pub fn fit_widths(base: &[f32], available: f32) -> Vec<f32> {
    let total: f32 = base.iter().sum();
    if available <= total || total <= 0.0 {
        return base.to_vec();
    }
    let scale = available / total;
    let mut widths: Vec<f32> = base.iter().map(|width| (width * scale).floor()).collect();
    if let Some((last, preceding)) = widths.split_last_mut() {
        *last = available - preceding.iter().sum::<f32>();
    }
    widths
}

/// Miejsce na paski przewijania tabeli z nagłówkiem (truncate-cluster-columns D4).
pub struct Bars {
    /// Szerokość pionowego paska; zero, gdy wiersze mieszczą się na wysokość.
    pub gutter: f32,
    /// Szerokość dla kolumn.
    pub available: f32,
    /// Wysokość widocznego obszaru wierszy.
    pub viewport_height: f32,
}

/// Paski potrzebne przy rozmiarze tabeli `size`, kolumnach szerokich na `needed` i `rows` wierszach.
/// Pasek poziomy zabiera wysokość, więc może wymusić pionowy.
pub fn bars(size: Size, needed: f32, rows: usize) -> Bars {
    let body_height = (size.height - ROW_H - HEADER_RULE_H).max(0.0);
    let low_height = (body_height - HORIZONTAL_SCROLLBAR_H).max(0.0);
    let rows_height = rows as f32 * ROW_H;
    let needs_vertical = rows_height > body_height || (size.width < needed && rows_height > low_height);
    let gutter = if needs_vertical { SCROLLBAR_W } else { 0.0 };
    let available = (size.width - gutter).max(0.0);
    Bars { gutter, available, viewport_height: if available < needed { low_height } else { body_height } }
}

/// Pionowy pasek wierszy tabeli, w miejscu odjętym przez [`bars`].
pub fn vertical_bar() -> Direction {
    Direction::Vertical(Scrollbar::new().width(SCROLLBAR_W).scroller_width(SCROLLBAR_W).spacing(0))
}

/// Poziomy pasek całej tabeli.
pub fn horizontal_bar() -> Direction {
    Direction::Horizontal(Scrollbar::new().width(HORIZONTAL_SCROLLBAR_H).spacing(0))
}

/// Szerokości kolumn, z których część jest stała: te się nie zmieniają, a miejsce, które
/// zostaje, dzielą pozostałe (resize-qso-table-columns D2).
fn column_widths(base: &[f32], fixed: &[Option<f32>], available: f32) -> Vec<f32> {
    let free: Vec<f32> = base.iter().zip(fixed).filter(|(_, f)| f.is_none()).map(|(&b, _)| b).collect();
    let mut free = fit_widths(&free, available - fixed.iter().flatten().sum::<f32>()).into_iter();
    fixed.iter().map(|f| f.or_else(|| free.next()).unwrap_or_default()).collect()
}

/// Szerokość `width` dobrana do kroju interfejsu, a na Linuksie większa: systemowy zamiennik
/// (np. DejaVu Sans) jest tam o kilkanaście procent szerszy.
pub fn font_width(width: f32) -> f32 {
    if cfg!(target_os = "linux") { (width * 1.15).round() } else { width }
}

/// Podstawowa szerokość kolumny.
fn base_width(column: Column) -> f32 {
    font_width(match column {
        Column::Time => 175.0,
        Column::Call | Column::Operator => 90.0,
        Column::Freq | Column::Grid => 80.0,
        Column::Power => 90.0,
        Column::Band | Column::Mode => 64.0,
        Column::PropMode | Column::Cont => 60.0,
        Column::RstSent | Column::RstRcvd => 64.0,
        Column::Sfi | Column::KIndex | Column::AIndex | Column::CqZone | Column::ItuZone => 50.0,
        Column::Dxcc | Column::State => 60.0,
        Column::BandRx | Column::FreqRx | Column::SatName | Column::Name | Column::Sota | Column::Pota | Column::Wwff | Column::Iota => 100.0,
        Column::Qth => 120.0,
        Column::VuccGrids | Column::Cnty => 140.0,
        Column::Comment => 200.0,
        Column::LotwRcvd => 92.0,
        Column::EqslRcvd | Column::CardRcvd => 90.0,
        Column::Sent(_) => 160.0,
        Column::Station(i) => match STATION_FIELDS[i].column {
            "my_grid" => 90.0,
            "my_cq_zone" | "my_itu_zone" => 90.0,
            "my_vucc_grids" => 140.0,
            "contest_id" | "my_city" | "my_state" | "my_cnty" | "my_sig" => 120.0,
            "my_sig_info" => 124.0,
            _ => 100.0,
        },
        Column::Profile | Column::Stx | Column::Srx => 130.0,
        Column::StxText | Column::SrxText => 150.0,
    })
}

pub fn bold() -> Font {
    Font { weight: Weight::Bold, ..UI_FONT }
}

/// Pełna nazwa kolumny w menu, jednoznaczna bez nagłówka grupy.
pub fn column_label(column: Column) -> String {
    match column {
        Column::LotwRcvd => tr!("col-lotw-rcvd-full"),
        Column::EqslRcvd => tr!("col-eqsl-rcvd-full"),
        Column::CardRcvd => tr!("col-card-rcvd-full"),
        Column::RstSent => tr!("col-rst-sent-full"),
        Column::RstRcvd => tr!("col-rst-rcvd-full"),
        Column::State => tr!("col-state-full"),
        Column::Dxcc => tr!("col-dxcc-full"),
        Column::Cont => tr!("col-cont-full"),
        Column::CqZone => tr!("col-cq-zone-full"),
        Column::ItuZone => tr!("col-itu-zone-full"),
        Column::Operator => tr!("col-operator"),
        // `field-my_city` („QTH”) i podobne są zrozumiałe tylko w edytorze profilu.
        Column::Station(i) => field_label(&format!("table-{}", STATION_FIELDS[i].column)),
        Column::Profile => tr!("col-profile"),
        Column::Stx => tr!("contest-stx"),
        Column::Srx => tr!("contest-srx"),
        Column::StxText => tr!("entry-exchange-sent"),
        Column::SrxText => tr!("entry-exchange-received"),
        column => field_label(column.name()),
    }
}

/// Nazwa kolumny w nagłówku tabeli, zwykle krótsza niż w menu.
fn column_header(column: Column) -> String {
    match column {
        Column::Freq => tr!("col-khz"),
        Column::RstSent => tr!("col-rst-sent"),
        Column::RstRcvd => tr!("col-rst-rcvd"),
        Column::BandRx => tr!("col-band-rx"),
        Column::FreqRx => tr!("col-khz-rx"),
        Column::PropMode => tr!("col-prop"),
        Column::Sfi => tr!("col-sfi"),
        Column::KIndex => tr!("col-k"),
        Column::AIndex => tr!("col-a"),
        Column::Grid => tr!("col-grid"),
        Column::Name => tr!("col-name"),
        Column::Qth => tr!("col-qth"),
        Column::VuccGrids => tr!("col-vucc-grids"),
        Column::State => tr!("col-state"),
        Column::Cnty => tr!("col-cnty"),
        Column::Dxcc => tr!("col-dxcc"),
        Column::Cont => tr!("col-cont"),
        Column::CqZone => tr!("col-cq-zone"),
        Column::ItuZone => tr!("col-itu-zone"),
        Column::Sota => tr!("col-sota"),
        Column::Pota => tr!("col-pota"),
        Column::Wwff => tr!("col-wwff"),
        Column::Iota => tr!("col-iota"),
        Column::LotwRcvd => tr!("col-lotw-rcvd"),
        Column::EqslRcvd => tr!("col-eqsl-rcvd"),
        Column::CardRcvd => tr!("col-card-rcvd"),
        Column::Sent(UploadService::Lotw) => tr!("col-lotw-sent"),
        Column::Sent(UploadService::Eqsl) => tr!("col-eqsl-sent"),
        Column::Sent(UploadService::ClubLog) => tr!("col-clublog-sent"),
        Column::Station(i) => field_label(&format!("header-{}", STATION_FIELDS[i].column)),
        Column::Time | Column::Call | Column::Band | Column::Mode | Column::SatName | Column::Power | Column::Comment
        | Column::Operator | Column::Profile | Column::Stx | Column::Srx | Column::StxText | Column::SrxText => column_label(column),
    }
}

/// Tekst komórki; pusta wartość daje pusty tekst.
fn cell_text(q: &QsoRow, column: Column) -> String {
    fn opt(v: &Option<String>) -> String {
        v.clone().unwrap_or_default()
    }
    fn num(v: Option<impl ToString>) -> String {
        v.map(|v| v.to_string()).unwrap_or_default()
    }
    let date = |d: &Option<String>| d.as_deref().map(crate::state::adif_date_to_form);
    let rcvd = |c: &Confirmation| if c.received() { date(&c.date).unwrap_or_else(|| tr!("col-received")) } else { String::new() };
    match column {
        Column::Time => q.qso_time.clone(),
        Column::Call => q.call.clone(),
        Column::Freq => format_khz(q.freq_hz),
        Column::Band => opt(&q.band),
        Column::Mode => q.mode.clone(),
        Column::RstSent => opt(&q.rst_sent),
        Column::RstRcvd => opt(&q.rst_rcvd),
        Column::BandRx => opt(&q.prop.band_rx),
        Column::FreqRx => format_khz(q.prop.freq_rx),
        Column::PropMode => opt(&q.prop.prop_mode),
        Column::SatName => opt(&q.prop.sat_name),
        Column::Power => num(q.tx_pwr),
        Column::Sfi => num(q.solar.sfi),
        Column::KIndex => num(q.solar.k_index),
        Column::AIndex => num(q.solar.a_index),
        Column::Grid => opt(&q.grid),
        Column::Name => opt(&q.name),
        Column::Qth => opt(&q.qth),
        Column::VuccGrids => opt(&q.prop.vucc_grids),
        Column::State => opt(&q.state),
        Column::Cnty => opt(&q.cnty),
        Column::Dxcc => num(q.dxcc.dxcc),
        Column::Cont => opt(&q.dxcc.cont),
        Column::CqZone => num(q.dxcc.cqz),
        Column::ItuZone => num(q.dxcc.ituz),
        Column::Sota => opt(&q.refs.sota_ref),
        Column::Pota => opt(&q.refs.pota_ref),
        Column::Wwff => opt(&q.refs.wwff_ref),
        Column::Iota => opt(&q.refs.iota),
        Column::Comment => opt(&q.comment),
        Column::LotwRcvd => rcvd(&q.qsl.lotw),
        Column::EqslRcvd => rcvd(&q.qsl.eqsl),
        Column::CardRcvd if q.qsl.card.rcvd == QslRcvd::Requested => crate::ui::card_rcvd_label(QslRcvd::Requested),
        Column::CardRcvd => rcvd(&q.qsl.card),
        Column::Sent(service) => {
            let sent = q.upload.get(service);
            let view = sent.view(service);
            let label = crate::ui::sent_label(view);
            match date(&sent.date).filter(|_| view == SentView::Sent) {
                Some(date) => format!("{label} {date}"),
                None => label,
            }
        }
        Column::Operator => opt(&q.operator),
        Column::Station(i) => format_value(q.station.get(STATION_FIELDS[i].column)),
        Column::Profile => opt(&q.profile_name),
        Column::Stx => num(q.stx),
        Column::Srx => num(q.srx),
        Column::StxText => opt(&q.stx_string),
        Column::SrxText => opt(&q.srx_string),
    }
}

/// Czy komórka pokazuje pole stacji nadpisane w QSO.
fn is_overridden(q: &QsoRow, column: Column) -> bool {
    matches!(column, Column::Station(i) if q.is_overridden(STATION_FIELDS[i].column))
}

/// Znak i opis QSO, którego nie ma jeszcze na serwerze (add-postgres-sync D8).
pub(crate) fn buffer_mark(state: PendingState) -> (&'static str, String) {
    match state {
        PendingState::Waiting => ("⏳", tr!("buffer-waiting")),
        PendingState::Uncertain => ("❓", tr!("buffer-uncertain")),
        PendingState::Rejected => ("⚠", tr!("buffer-rejected")),
    }
}

fn cell<'a>(content: impl Into<Element<'a, Message>>, width: f32) -> Element<'a, Message> {
    container(content).width(width).height(ROW_H).padding([3, 4]).clip(true).into()
}

pub fn table(app: &App, table: QsoTable) -> Element<'_, Message> {
    // Prawy przycisk łapiemy poza przewijaną częścią, żeby położenie kursora było położeniem
    // w oknie (add-qso-table-columns D4).
    RightClickArea::new(responsive(move |size| table_in(app, table, size)), move |click| {
        Message::ColumnMenu(Some(ColumnMenu { table, at: click.in_window }))
    })
    .header(ROW_H)
    .into()
}

fn table_in(app: &App, table: QsoTable, size: Size) -> Element<'_, Message> {
    let Some(log) = &app.core.log else { return Space::new().into() };
    let (idx, which, sort): (&[usize], _, _) = match table {
        QsoTable::Log => (&log.view, TableId::Log, Some(log.sort)),
        QsoTable::Last => (&log.last.1, TableId::Last, None),
        QsoTable::Award => (&log.award.view, TableId::Award, Some(log.award.sort)),
    };
    let contest = log.contest_profile.is_some();
    let columns = app.settings.visible_columns(table, contest);
    let base: Vec<f32> = columns.iter().map(|&c| base_width(c)).collect();
    let drag = app.column_drag.as_ref().filter(|d| d.table == table);
    let fixed: Vec<Option<f32>> =
        columns.iter().map(|&c| drag.and_then(|d| d.fixed(c)).or_else(|| app.settings.column_width(table, c))).collect();
    let needed: f32 = base.iter().zip(&fixed).map(|(b, f)| f.unwrap_or(*b)).sum();
    let needed = needed.max(drag.map_or(0.0, |d| d.content));
    let rows_height = idx.len() as f32 * ROW_H;
    let Bars { gutter, available, viewport_height } = bars(size, needed, idx.len());

    let widths = column_widths(&base, &fixed, available);
    // Same stałe kolumny mogą być węższe niż okno; wiersze i tak sięgają jego krawędzi.
    let total = needed.max(available);
    let scroll_width = total + gutter;

    let header = row(columns.iter().zip(&widths).map(|(&col, &w)| {
        let name = column_header(col);
        let Some(sort) = sort else {
            return cell(text(name).font(bold()).size(13).wrapping(text::Wrapping::None), w);
        };
        let label = if sort.column == col {
            format!("{name} {}", if sort.ascending { "▲" } else { "▼" })
        } else {
            name
        };
        let label = text(label).font(bold()).size(13).wrapping(text::Wrapping::None);
        let b = button(label).padding(0).style(button::text).on_press(Message::SortBy(table, col));
        cell(tooltip(b, container(text(tr!("col-sort-hint")).size(12)).padding(4).style(container::rounded_box), tooltip::Position::Bottom), w)
    }));
    let header = Element::new(ResizeHandles {
        header: header.into(),
        table,
        columns: columns.iter().copied().zip(widths.iter().copied()).collect(),
        content: if needed > available { needed } else { 0.0 },
        contest,
        dragging: drag.is_some(),
    });

    let offset = app.scroll[which as usize].min((rows_height - viewport_height).max(0.0));
    let first = ((offset / ROW_H).floor().max(0.0) as usize).min(idx.len());
    let count = ((viewport_height / ROW_H).ceil() as usize + 2).min(idx.len() - first);
    let mut body = column![Space::new().height(first as f32 * ROW_H)];
    if table == QsoTable::Last && log.last.0.is_empty() {
        // Zawija się w widocznej szerokości, także gdy tabela jest szersza.
        body = body.push(container(text(tr!("last-qso-empty")).size(13)).padding([6, 4]).width(size.width));
    }
    for (n, &i) in idx[first..first + count].iter().enumerate() {
        let q = &log.rows[i];
        let mark = log.buffer.get(&q.id).map(|p| buffer_mark(p.state));
        let cells = columns.iter().zip(&widths).enumerate().map(|(n, (&col, &w))| {
            let mut t = text(cell_text(q, col)).size(13).wrapping(text::Wrapping::None);
            if col == Column::Call {
                t = t.font(bold());
            }
            let t = if is_overridden(q, col) { t.color(OVERRIDDEN) } else { t };
            // Stan bufora w pierwszej kolumnie, bo każdą inną można ukryć.
            match mark.as_ref().filter(|_| n == 0) {
                Some((icon, hint)) => {
                    let hint = container(text(hint.clone()).size(12)).padding(4).style(container::rounded_box);
                    cell(row![tooltip(text(*icon).size(13), hint, tooltip::Position::Bottom), t].spacing(4), w)
                }
                None => cell(t, w),
            }
        });
        let selected = log.selected == Some(q.id);
        let odd = (first + n) % 2 == 1;
        let line = container(row(cells)).width(total).style(move |t: &Theme| {
            let p = t.extended_palette();
            let bg = if selected {
                Some(p.primary.weak.color)
            } else if odd {
                Some(p.background.weak.color)
            } else {
                None
            };
            container::Style {
                background: bg.map(Into::into),
                text_color: selected.then_some(p.primary.weak.text),
                ..container::Style::default()
            }
        });
        body = body.push(mouse_area(line).on_press(Message::RowClick(q.id)).on_double_click(Message::RowOpen(q.id)));
    }
    body = body.push(Space::new().height((idx.len() - first - count) as f32 * ROW_H));

    let rows = scrollable(body.width(total))
        .id(which.scroll_id())
        .direction(vertical_bar())
        .width(scroll_width)
        .height(Fill)
        .on_scroll(move |vp| Message::Scrolled(which, vp.absolute_offset().y));
    scrollable(column![header, rule::horizontal(HEADER_RULE_H), rows].width(scroll_width).height(Fill))
        .direction(horizontal_bar())
        .width(Fill)
        .height(Fill)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::listview::test_row;
    use crate::settings::Settings;
    use oxilog_core::StationValues;
    use oxilog_core::model::{Confirmations, SentState};

    /// Nagłówek każdej kolumny, ze strzałką sortowania, mieści się w podstawowej szerokości.
    #[test]
    fn naglowki_mieszcza_sie_w_kolumnach() {
        use iced::advanced::text::{Paragraph, Renderer, Shaping, Text};
        let mut clipped = Vec::new();
        for lang in [Lang::Pl, Lang::En] {
            crate::i18n::set_lang(lang);
            for column in Column::ALL {
                let label = format!("{} ▼", column_header(column));
                let text = <iced::Renderer as Renderer>::Paragraph::with_text(Text {
                    content: label.as_str(),
                    bounds: Size::INFINITE,
                    size: 13.into(),
                    line_height: Default::default(),
                    font: bold(),
                    align_x: Default::default(),
                    align_y: iced::alignment::Vertical::Top,
                    shaping: Shaping::Advanced,
                    wrapping: text::Wrapping::None,
                });
                // Komórka ma po 4 piksele odstępu z obu stron.
                let needed = text.min_width() + 8.0;
                if needed > base_width(column) {
                    clipped.push(format!("{label}: {needed:.0} > {}", base_width(column)));
                }
            }
        }
        assert!(clipped.is_empty(), "{clipped:#?}");
    }

    #[test]
    fn szerokosci_kolumn() {
        let base = [10.0, 20.0, 30.0];
        assert_eq!(fit_widths(&base, 40.0), base, "węższe niż suma");
        assert_eq!(fit_widths(&base, 60.0), base, "równe sumie");
        assert_eq!(fit_widths(&base, 120.0), [20.0, 40.0, 60.0], "dwa razy szersze");
        let spots = [52.0, 110.0, 76.0, 52.0, 56.0, 96.0, 260.0, 96.0];
        for available in [1200.0, 1333.3, 1999.0, 2500.5] {
            let widths = fit_widths(&spots, available);
            assert_eq!(widths.iter().sum::<f32>(), available, "suma dla {available}");
            assert!(widths.iter().zip(&spots).all(|(a, b)| a >= b), "żadna kolumna nie maleje");
        }
    }

    /// add-qso-table-columns 3.1: 58, 14, 6 i 1 kolumna.
    #[test]
    fn szerokosci_kolumn_qso() {
        let settings = Settings::default().upgraded(Lang::Pl);
        let log = settings.visible_columns(QsoTable::Log, false);
        let last = settings.visible_columns(QsoTable::Last, false);
        assert_eq!((log.len(), last.len()), (14, 6));
        let widths = |columns: &[Column]| columns.iter().map(|&c| base_width(c)).collect::<Vec<_>>();
        assert_eq!(widths(&log), [175.0, 90.0, 80.0, 64.0, 64.0, 64.0, 64.0, 80.0, 100.0, 120.0, 90.0, 100.0, 90.0, 130.0].map(font_width));
        for columns in [&Column::ALL[..], &log, &last, &[Column::Call]] {
            let base = widths(columns);
            let total: f32 = base.iter().sum();
            assert_eq!(fit_widths(&base, total * 0.5), base, "węższe niż suma");
            assert_eq!(fit_widths(&base, total), base, "równe sumie");
            for scale in [1.01, 1.3, 2.7] {
                let available = total * scale;
                let widths = fit_widths(&base, available);
                assert!((widths.iter().sum::<f32>() - available).abs() < 0.01, "{} kolumn, {available}", base.len());
                assert!(widths.iter().zip(&base).all(|(a, b)| *a >= b.floor()), "żadna kolumna nie maleje");
            }
        }
    }

    /// resize-qso-table-columns 1.3: podział miejsca przy kolumnach stałych.
    #[test]
    fn szerokosci_ze_stalymi() {
        let base = [100.0, 200.0, 100.0];
        for available in [100.0, 400.0, 1000.0] {
            assert_eq!(column_widths(&base, &[None; 3], available), fit_widths(&base, available), "bez stałych");
        }
        let some = [None, Some(300.0), None];
        assert_eq!(column_widths(&base, &some, 900.0), [300.0, 300.0, 300.0]);
        assert_eq!(column_widths(&base, &some, 450.0), [100.0, 300.0, 100.0], "węższe niż suma");
        let all = [Some(50.0), Some(60.0), Some(70.0)];
        for available in [100.0, 1000.0] {
            assert_eq!(column_widths(&base, &all, available), [50.0, 60.0, 70.0]);
        }
    }

    fn station(name: &str) -> Column {
        Column::ALL.into_iter().find(|c| c.name() == name).unwrap()
    }

    /// „QTH stacji i korespondenta” i „Nadpisane QTH stacji”.
    #[test]
    fn qth_stacji_i_korespondenta() {
        let mut q = test_row("DL1ABC", "2026-05-01T10:00:00Z", "CW");
        q.qth = Some("Berlin".into());
        q.station = std::sync::Arc::new(StationValues::new().with("my_city", "Kraków").unwrap());
        let city = station("my_city");
        assert_eq!((cell_text(&q, Column::Qth).as_str(), cell_text(&q, city).as_str()), ("Berlin", "Kraków"));
        assert!(!is_overridden(&q, city));
        q.overridden = 1 << STATION_FIELDS.iter().position(|f| f.column == "my_city").unwrap();
        assert!(is_overridden(&q, city) && !is_overridden(&q, Column::Qth) && !is_overridden(&q, station("my_grid")));
    }

    /// „Potwierdzenie i wysłanie LoTW”, potwierdzenie bez daty i puste wartości.
    #[test]
    fn potwierdzenia_i_wyslania() {
        crate::i18n::set_lang(Lang::Pl);
        let mut q = test_row("DL1ABC", "2026-05-01T10:00:00Z", "CW");
        let sent = Column::Sent(UploadService::Lotw);
        assert_eq!((cell_text(&q, sent).as_str(), cell_text(&q, Column::LotwRcvd).as_str()), ("do wysłania", ""));
        q.upload.lotw = SentState { code: Some('Y'), date: Some("20260501".into()) };
        q.qsl.lotw = Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: Some("20260503".into()) };
        assert_eq!((cell_text(&q, sent).as_str(), cell_text(&q, Column::LotwRcvd).as_str()), ("wysłane 2026-05-01", "2026-05-03"));
        q.upload.lotw.date = None;
        q.qsl.lotw.date = None;
        assert_eq!((cell_text(&q, sent).as_str(), cell_text(&q, Column::LotwRcvd).as_str()), ("wysłane", "otrzymane"));
        // „Zamówiona karta”: tylko w kolumnie karty; pomijana jest pusta.
        for (state, card) in [(QslRcvd::Requested, "zamówiona"), (QslRcvd::Ignored, ""), (QslRcvd::No, "")] {
            q.qsl = Confirmations::default();
            (q.qsl.card.rcvd, q.qsl.lotw.rcvd) = (state, state);
            assert_eq!((cell_text(&q, Column::CardRcvd).as_str(), cell_text(&q, Column::LotwRcvd).as_str()), (card, ""), "{state:?}");
        }
        q.upload.clublog = SentState { code: Some('M'), date: Some("20260501".into()) };
        assert_eq!(cell_text(&q, Column::Sent(UploadService::ClubLog)), "zmienione po wysłaniu", "data tylko przy „wysłane”");
        // Pusta wartość to pusta komórka; stan wysłania jest zawsze znany.
        let empty = test_row("", "", "");
        assert!(Column::ALL.into_iter().filter(|c| !matches!(c, Column::Sent(_))).all(|c| cell_text(&empty, c).is_empty()));
        q.srx = Some(15);
        assert_eq!(cell_text(&q, Column::Srx), "15");
    }

    /// add-qso-table-columns 3.2: jednoznaczne nazwy w menu i w nagłówku, w obu językach.
    #[test]
    fn nazwy_kolumn_jednoznaczne() {
        for lang in [Lang::En, Lang::Pl] {
            crate::i18n::set_lang(lang);
            for name in [column_label, column_header] {
                let names: std::collections::BTreeSet<String> = Column::ALL.into_iter().map(name).collect();
                assert_eq!(names.len(), Column::ALL.len(), "{lang:?}: {names:?}");
                assert!(names.iter().all(|n| !n.starts_with("field-") && !n.starts_with("col-")), "{lang:?}: brak tłumaczenia");
            }
        }
    }
}
