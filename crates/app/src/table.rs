//! Tabela QSO okien Log i Last QSO. iced nie ma tabeli z wirtualizacją, więc rysujemy
//! tylko wiersze widoczne w przewijanym obszarze, a resztę zastępują puste odstępy.

use iced::font::Weight;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{Space, button, column, container, mouse_area, row, rule, scrollable, text, tooltip};
use iced::{Color, Element, Fill, Font, Length, Theme};

use crate::app::{App, Message, TableId};
use crate::fields::format_khz;
use crate::i18n::field_label;
use crate::listview::SortColumn;

pub const ROW_H: f32 = 24.0;
/// Kolor oznaczający pole nadpisane w QSO (jak w wersji egui).
pub const OVERRIDDEN: Color = Color::from_rgb8(230, 140, 20);
const WIDTHS: [f32; 12] = [175.0, 90.0, 80.0, 60.0, 60.0, 64.0, 64.0, 80.0, 90.0, 100.0, 80.0, 130.0];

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
    let k = available / total;
    let mut out: Vec<f32> = base.iter().map(|w| (w * k).floor()).collect();
    let used: f32 = out.iter().sum();
    if let Some(last) = out.last_mut() {
        *last += available - used;
    }
    out
}

pub fn bold() -> Font {
    Font { weight: Weight::Bold, ..UI_FONT }
}

fn columns() -> [(String, SortColumn); 12] {
    [
        (tr!("col-time-utc"), SortColumn::Time),
        (field_label(hlog_core::field::CALL), SortColumn::Call),
        (tr!("col-khz"), SortColumn::Freq),
        (field_label("band"), SortColumn::Band),
        (field_label(hlog_core::field::MODE), SortColumn::Mode),
        (tr!("col-rst-sent"), SortColumn::RstSent),
        (tr!("col-rst-rcvd"), SortColumn::RstRcvd),
        (tr!("col-grid"), SortColumn::Grid),
        (tr!("col-operator"), SortColumn::Operator),
        (field_label("station_call"), SortColumn::StationCall),
        (tr!("col-my-grid"), SortColumn::MyGrid),
        (tr!("col-profile"), SortColumn::Profile),
    ]
}

fn cell<'a>(content: impl Into<Element<'a, Message>>, width: f32) -> Element<'a, Message> {
    container(content).width(width).height(ROW_H).padding([3, 4]).clip(true).into()
}

pub fn table(app: &App, which: TableId) -> Element<'_, Message> {
    let Some(log) = &app.core.log else { return Space::new().into() };
    let idx: &[usize] = match which {
        TableId::Log => &log.view,
        TableId::Last => &log.last.1,
        TableId::Spots => return Space::new().into(),
    };
    let sortable = which == TableId::Log;
    let contest = log.contest_profile.is_some();
    let mut columns = columns().into_iter().zip(WIDTHS).collect::<Vec<_>>();
    if contest {
        columns.extend([
            ((tr!("contest-stx"), SortColumn::Stx), 85.0),
            ((tr!("contest-srx"), SortColumn::Srx), 85.0),
            ((tr!("entry-exchange-sent"), SortColumn::StxText), 130.0),
            ((tr!("entry-exchange-received"), SortColumn::SrxText), 130.0),
        ]);
    }
    let total: f32 = columns.iter().map(|(_, width)| width).sum();

    let header = row(columns.iter().cloned().map(|((name, col), w)| {
        if !sortable {
            return cell(text(name).font(bold()).size(13), w);
        }
        let label = if log.sort.column == col {
            format!("{name} {}", if log.sort.ascending { "▲" } else { "▼" })
        } else {
            name
        };
        let b = button(text(label).font(bold()).size(13)).padding(0).style(button::text).on_press(Message::SortBy(col));
        cell(tooltip(b, container(text(tr!("col-sort-hint")).size(12)).padding(4).style(container::rounded_box), tooltip::Position::Bottom), w)
    }));

    let scroll = app.scroll[which as usize];
    let first = ((scroll.offset / ROW_H).floor().max(0.0) as usize).min(idx.len());
    let count = ((scroll.height / ROW_H).ceil() as usize + 2).min(idx.len() - first);
    let none = tr!("value-none");
    let mut body = column![Space::new().height(first as f32 * ROW_H)];
    for (n, &i) in idx[first..first + count].iter().enumerate() {
        let q = &log.rows[i];
        let opt = |v: &Option<String>| text(v.clone().unwrap_or_default()).size(13);
        let station = |v: &Option<String>, column: &str| {
            let t = opt(v);
            if q.is_overridden(column) { t.color(OVERRIDDEN) } else { t }
        };
        let mut cells = vec![
            text(q.qso_time.clone()).size(13),
            text(q.call.clone()).size(13).font(bold()),
            text(format_khz(q.freq_hz)).size(13),
            opt(&q.band),
            text(q.mode.clone()).size(13),
            opt(&q.rst_sent),
            opt(&q.rst_rcvd),
            opt(&q.grid),
            opt(&q.operator),
            station(&q.station_call, "station_call"),
            station(&q.my_grid, "my_grid"),
            text(q.profile_name.clone().unwrap_or_else(|| none.clone())).size(13),
        ];
        if contest {
            cells.extend([
                text(q.stx.map(|n| n.to_string()).unwrap_or_default()).size(13),
                text(q.srx.map(|n| n.to_string()).unwrap_or_default()).size(13),
                opt(&q.stx_string), opt(&q.srx_string),
            ]);
        }
        let selected = log.selected == Some(q.id);
        let odd = (first + n) % 2 == 1;
        let line = container(row(cells.into_iter().zip(columns.iter().map(|(_, width)| *width)).map(|(c, w)| cell(c, w)))).style(move |t: &Theme| {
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
        .width(total)
        .height(Fill)
        .on_scroll(move |vp| Message::Scrolled(which, vp.absolute_offset().y, vp.bounds().height));
    scrollable(column![header, rule::horizontal(1), rows].width(Length::Fixed(total)).height(Fill))
        .direction(Direction::Horizontal(Scrollbar::default()))
        .width(Fill)
        .height(Fill)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn szerokosci_kolumn() {
        let base = [10.0, 20.0, 30.0];
        assert_eq!(fit_widths(&base, 40.0), base.to_vec(), "węższe niż suma");
        assert_eq!(fit_widths(&base, 60.0), base.to_vec(), "równe sumie");
        assert_eq!(fit_widths(&base, 120.0), vec![20.0, 40.0, 60.0], "dwa razy szersze");
        let spots = [52.0, 110.0, 76.0, 52.0, 56.0, 96.0, 260.0, 96.0];
        for base in [&spots[..], &WIDTHS[..]] {
            for available in [1200.0, 1333.3, 1999.0, 2500.5] {
                let w = fit_widths(base, available);
                assert_eq!(w.len(), base.len());
                assert!((w.iter().sum::<f32>() - available).abs() < 0.01, "suma dla {available}");
                assert!(w.iter().zip(base).all(|(a, b)| a >= b), "żadna kolumna nie maleje");
            }
        }
    }
}
