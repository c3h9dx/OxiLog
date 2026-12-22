//! Okno DX-pedition (add-dxpedition-window D6): tabela ekspedycji z ADXO, tło trwających i
//! zielone tło tych, których znak jest w spotach. Podmoduł `ui`: korzysta z jego pomocniczych widżetów.

use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{column, container, responsive, row, rule, scrollable, text};
use iced::{Fill, Length, Theme};

use super::{El, weak};
use crate::app::App;
use crate::dxpedition::{DAYS_AHEAD, Row};
use crate::style;
use crate::table::{ROW_H, SCROLLBAR_W, bold, fit_widths};

/// Podmiot, znak i daty.
const WIDTHS: [f32; 3] = [150.0, 170.0, 170.0];

/// Tekst zamiast tabeli, gdy nie ma czego pokazać.
fn empty_text(has_list: bool, internet: bool) -> String {
    match (has_list, internet) {
        (true, _) => tr!("dxpedition-empty", days = DAYS_AHEAD),
        (false, true) => tr!("dxpedition-no-data"),
        (false, false) => tr!("dxpedition-no-data-offline"),
    }
}

/// Znaki wiersza; ekspedycja ze spotem ma przed nimi symbol, więc nie wyróżnia jej sam kolor.
fn calls_text(row: &Row) -> String {
    let calls = row.expedition.calls.join(", ");
    if row.spotted { format!("● {calls}") } else { calls }
}

fn cell(content: El<'static>, width: f32) -> El<'static> {
    container(content).width(width).height(ROW_H).padding([3, 4]).clip(true).into()
}

fn line(r: &Row, widths: [f32; WIDTHS.len()]) -> El<'static> {
    let (active, spotted) = (r.active, r.spotted);
    let mut calls = text(calls_text(r)).size(13);
    if spotted {
        calls = calls.font(bold());
    }
    let cells: [El<'static>; WIDTHS.len()] =
        [text(r.expedition.entity.clone()).size(13).into(), calls.into(), text(r.dates()).size(13).into()];
    container(row(cells.into_iter().zip(widths).map(|(c, w)| cell(c, w))))
        .style(move |t: &Theme| {
            let mark = style::expedition_row(t, active, spotted);
            container::Style { background: mark.map(|p| p.color.into()), text_color: mark.map(|p| p.text), ..Default::default() }
        })
        .into()
}

impl App {
    /// Wiersze okna w chwili `now`; spoty bez filtrów Clustera (D5).
    pub(crate) fn dxpedition_rows(&self, now: i64) -> Vec<Row<'_>> {
        let list = self.dxpeditions.as_deref().unwrap_or_default();
        crate::dxpedition::rows(list, now, self.spots.spots().iter().map(|s| s.dx_call.as_str()))
    }

    pub(super) fn dxpedition_window(&self) -> El<'_> {
        responsive(move |size| self.dxpedition_table(size.width)).into()
    }

    fn dxpedition_table(&self, available: f32) -> El<'_> {
        let rows = self.dxpedition_rows(crate::online::now());
        if rows.is_empty() {
            return container(weak(empty_text(self.dxpeditions.is_some(), self.settings.internet))).padding(6).height(Fill).into();
        }
        let widths = fit_widths(&WIDTHS, available - SCROLLBAR_W);
        let total = widths.iter().sum::<f32>() + SCROLLBAR_W;
        let names = [tr!("dxpedition-col-entity"), tr!("dxpedition-col-call"), tr!("dxpedition-col-dates")];
        let header = row(names.into_iter().zip(widths).map(|(n, w)| cell(text(n).font(bold()).size(13).into(), w)));
        let body = scrollable(column(rows.iter().map(|r| line(r, widths)))).width(total).height(Fill);
        scrollable(column![header, rule::horizontal(1), body].width(Length::Fixed(total)).height(Fill))
            .direction(Direction::Horizontal(Scrollbar::default()))
            .width(Fill)
            .height(Fill)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dxpedition::Expedition;

    #[test]
    fn komunikat_zamiast_tabeli() {
        crate::i18n::set_lang(crate::i18n::Lang::Pl);
        assert!(empty_text(false, false).contains("łączenie z internetem jest wyłączone"));
        assert!(!empty_text(false, true).contains("wyłączone"));
        for internet in [true, false] {
            assert_eq!(empty_text(true, internet).replace(['\u{2068}', '\u{2069}'], ""), "Brak ekspedycji w najbliższych 60 dniach.");
        }
    }

    #[test]
    fn tekst_znakow() {
        let expedition =
            Expedition { entity: "Uganda".into(), calls: vec!["5X7W".into(), "5X1Q".into()], start: "2026-11-08".into(), end: "2026-12-29".into() };
        let mut row = Row { expedition: &expedition, active: true, spotted: false };
        assert_eq!(calls_text(&row), "5X7W, 5X1Q");
        row.spotted = true;
        assert_eq!(calls_text(&row), "● 5X7W, 5X1Q");
        let unknown = Expedition { calls: vec![], ..expedition.clone() };
        assert_eq!(calls_text(&Row { expedition: &unknown, active: true, spotted: false }), "");
    }
}
