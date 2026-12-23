//! Okno Dyplomy (add-awards D6): lista dyplomów po lewej, szczegóły wybranego po prawej.
//! Podmoduł `ui`: korzysta z jego pomocniczych widżetów.

use iced::widget::{Space, button, checkbox, column, container, mouse_area, pick_list, row, rule, scrollable, text, text_input};
use iced::{Alignment, Fill, Length, Theme, mouse};

use super::{El, Pick, SIZE, label, pick, strong, weak};
use crate::app::{App, Message};
use crate::awards::{Award, AwardsState, ClosedAward, Group, Key, PoolEntry, RefAward, closed_rows, pool, pool_keys, ref_rows, sorted_entities, vucc_header, vucc_lines};
use crate::dxcc_state::Status;
use crate::listview::Subject;
use oxilog_core::vucc::VuccState;
use crate::style::{self, rounded};

const BAND_W: f32 = 46.0;
const TOTAL_W: f32 = 64.0;
const PREFIX_W: f32 = 70.0;
const NAME_W: f32 = 230.0;
const CONT_W: f32 = 50.0;
const ZONE_W: f32 = 70.0;
const REF_W: f32 = 120.0;
const QSOS_W: f32 = 50.0;
const FIRST_W: f32 = 100.0;
const CATEGORY_W: f32 = 100.0;
const COUNT_W: f32 = 60.0;
const NEXT_W: f32 = 170.0;

/// Stan widoku okna Dyplomy (nie trafia do ustawień).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AwardsView {
    pub award: Award,
    pub group: Group,
    pub hide_unworked: bool,
    /// Szukanie dyplomów z listą zamkniętą, w kolejności [`ClosedAward::ALL`].
    pub closed_search: [String; 4],
    /// Szukanie dyplomów referencyjnych, w kolejności [`RefAward::ALL`].
    pub ref_search: [String; 4],
    /// Kategoria VUCC, której lokatory widać: indeks w `oxilog_core::vucc::CATEGORIES`.
    pub vucc_category: usize,
}

/// Zdarzenia okna Dyplomy.
#[derive(Debug, Clone)]
pub enum AwardsMsg {
    Select(Award),
    Group(Group),
    HideUnworked(bool),
    Search(String),
    VuccCategory(usize),
}

impl AwardsView {
    pub fn update(&mut self, m: AwardsMsg) {
        match m {
            AwardsMsg::Select(a) => self.award = a,
            AwardsMsg::Group(g) => self.group = g,
            AwardsMsg::HideUnworked(on) => self.hide_unworked = on,
            AwardsMsg::Search(s) => match self.award {
                Award::Closed(a) => self.closed_search[a as usize] = s,
                Award::Ref(a) => self.ref_search[a as usize] = s,
                // Szczegóły VUCC nie mają pola szukania.
                Award::Vucc => {}
            },
            AwardsMsg::VuccCategory(c) => self.vucc_category = c,
        }
    }
}

fn group_key(g: Group) -> &'static str {
    match g {
        Group::Mix => "awards-mix",
        Group::Cw => "dxcc-group-cw",
        Group::Phone => "dxcc-group-phone",
        Group::Data => "dxcc-group-digital",
    }
}

fn cell_text(s: impl Into<String>, w: f32) -> El<'static> {
    container(text(s.into()).size(SIZE).font(iced::Font::MONOSPACE)).width(w).center_x(w).into()
}

fn head(s: impl Into<String>, w: f32) -> El<'static> {
    container(strong(s)).width(w).into()
}

fn head_c(s: impl Into<String>, w: f32) -> El<'static> {
    container(strong(s)).width(w).center_x(w).into()
}

fn left(s: impl Into<String>, w: f32) -> El<'static> {
    container(text(s.into()).size(SIZE)).width(w).clip(true).into()
}

const CELL_FONT: iced::Font = iced::Font { weight: iced::font::Weight::Bold, ..iced::Font::MONOSPACE };

/// Kolor symbolu: potwierdzone, zrobione, brak.
fn status_style(s: Option<Status>) -> fn(&Theme) -> text::Style {
    match s {
        Some(Status::Confirmed) => text::success,
        Some(Status::Worked) => text::warning,
        None => text::secondary,
    }
}

fn mark(sym: char, s: Option<Status>) -> El<'static> {
    text(sym.to_string()).size(SIZE).font(CELL_FONT).style(status_style(s)).into()
}

/// Komórka pasma każdego dyplomu (add-reference-awards D5): litery grup emisji C, D, P
/// w kolorach stanu; bez łączności „.”.
fn letters_cell(letters: Vec<(char, Status)>) -> El<'static> {
    let parts: Vec<El<'static>> =
        if letters.is_empty() { vec![mark('.', None)] } else { letters.into_iter().map(|(l, st)| mark(l, Some(st))).collect() };
    container(row(parts)).width(BAND_W).center_x(BAND_W).into()
}

/// Opis podmiotu: kliknięcie otwiera wszystkie jego łączności (add-award-contacts-window D9).
fn subject_cells<'a>(cells: Vec<El<'a>>, open: Option<Subject>) -> El<'a> {
    let cells = row(cells).align_y(Alignment::Center);
    match open {
        Some(subject) => mouse_area(cells).on_press(Message::AwardContacts(subject, None)).interaction(mouse::Interaction::Pointer).into(),
        None => cells.into(),
    }
}

/// Komórka pasma z literami: dwuklik otwiera łączności podmiotu na tym paśmie.
fn band_cell(letters: Vec<(char, Status)>, band: &str, subject: &Subject) -> El<'static> {
    let open = (!letters.is_empty()).then(|| Message::AwardContacts(subject.clone(), Some(band.to_owned())));
    let cell = letters_cell(letters);
    match open {
        Some(open) => mouse_area(cell).on_double_click(open).interaction(mouse::Interaction::Pointer).into(),
        None => cell,
    }
}

fn legend_item(m: El<'static>, key: &str) -> El<'static> {
    row![m, text(tr!(key)).size(SIZE)].spacing(4).into()
}

/// Lokator w kolorze stanu.
fn square_mark(grid: &str, confirmed: bool) -> El<'static> {
    let status = if confirmed { Status::Confirmed } else { Status::Worked };
    text(grid.to_owned()).size(SIZE).font(CELL_FONT).style(status_style(Some(status))).into()
}

/// Legenda VUCC: tylko kolory lokatorów, bo VUCC nie dzieli się na emisje (add-vucc-award D8).
fn vucc_legend() -> El<'static> {
    row![
        legend_item(square_mark("JO90", true), "awards-legend-confirmed"),
        legend_item(square_mark("JO90", false), "awards-legend-worked"),
    ]
    .spacing(16)
    .into()
}

/// Wspólna legenda oznaczeń pod podsumowaniem (D5).
fn legend() -> El<'static> {
    row![
        legend_item(mark('C', None), "awards-legend-cw"),
        legend_item(mark('D', None), "awards-legend-data"),
        legend_item(mark('P', None), "awards-legend-phone"),
        legend_item(mark('C', Some(Status::Confirmed)), "awards-legend-confirmed"),
        legend_item(mark('C', Some(Status::Worked)), "awards-legend-worked"),
        legend_item(mark('.', None), "awards-legend-none"),
    ]
    .spacing(16)
    .into()
}

fn search_field(value: &str) -> El<'_> {
    text_input(&tr!("awards-search"), value)
        .on_input(|s| Message::Awards(AwardsMsg::Search(s)))
        .width(200)
        .size(SIZE)
        .padding(4)
        .style(style::field)
        .into()
}

/// Wiersz z tłem co drugi raz, jak w tabeli logu i w Clusterze.
fn shaded<'a>(content: impl Into<El<'a>>, on: bool) -> El<'a> {
    container(content)
        .width(Fill)
        .padding([1, 0])
        .style(move |t: &Theme| container::Style {
            background: on.then(|| t.extended_palette().background.weak.color.into()),
            ..Default::default()
        })
        .into()
}

/// Tabela z przewijanym ciałem i stałym podsumowaniem pod nim.
fn table<'a>(header: El<'a>, rows: Vec<El<'a>>, summary: Vec<El<'a>>) -> El<'a> {
    let body = scrollable(column(rows).padding(iced::Padding::ZERO.right(12))).width(Fill).height(Fill);
    let summary = column(summary).padding(iced::Padding::ZERO.right(12));
    column![header, rule::horizontal(1), body, rule::horizontal(1), summary, legend()].spacing(4).into()
}

/// Nagłówki i szerokości kolumn opisu dyplomu z listą zamkniętą (D4).
fn desc_columns(a: ClosedAward) -> Vec<(String, f32)> {
    match a {
        ClosedAward::Dxcc => vec![(tr!("awards-col-prefix"), PREFIX_W), (tr!("awards-col-country"), NAME_W), (tr!("awards-col-cont"), CONT_W)],
        ClosedAward::Waz => vec![(tr!("awards-col-zone"), ZONE_W)],
        ClosedAward::Wac => vec![(tr!("awards-col-code"), CONT_W), (tr!("awards-col-continent"), NAME_W)],
        ClosedAward::Was => vec![(tr!("awards-col-code"), CONT_W), (tr!("awards-col-state"), NAME_W)],
    }
}

/// Liczniki nagłówka z wierszem „Potwierdzenia:” pod nimi (D5).
fn header_lines<'a>(counts: String, a: Award, extra: impl IntoIterator<Item = String>) -> El<'a> {
    let mut lines = vec![label(counts), weak(tr!(a.confirmations()))];
    lines.extend(extra.into_iter().map(weak));
    column(lines).spacing(2).into()
}

impl App {
    /// Nazwa dyplomu i podmiotu w filtrze okna Łączności dyplomu.
    pub(crate) fn subject_text(&self, subject: &Subject) -> String {
        match subject {
            Subject::Closed(award, key) => {
                let name = match (award, key) {
                    (ClosedAward::Dxcc, Key::Num(dxcc)) => {
                        let list = self.dxcc_list();
                        let prefix = list.and_then(|l| l.entity(*dxcc)).map_or_else(|| dxcc.to_string(), |e| e.prefix.to_uppercase());
                        list.and_then(|l| l.name(*dxcc)).map_or_else(|| prefix.clone(), |name| format!("{prefix} {name}"))
                    }
                    _ => pool(*award, &[]).into_iter().find(|e| e.key == *key).map(|e| e.cols.join(" ")).unwrap_or_default(),
                };
                format!("{}: {name}", award.name())
            }
            Subject::Ref(award, reference) => format!("{}: {reference}", award.name()),
            Subject::Vucc { square, satellite: true } => format!("VUCC Satellite: {square}"),
            Subject::Vucc { square, satellite: false } => format!("VUCC: {square}"),
        }
    }

    pub(super) fn awards_window(&self) -> El<'_> {
        let Some(log) = &self.core.log else { return label(tr!("awards-no-log")) };
        let (state, vucc) = (log.shown_awards(), log.shown_vucc());
        let entities = self.dxcc_list().map(|c| sorted_entities(c.entities())).unwrap_or_default();
        let pools = ClosedAward::ALL.map(|a| pool(a, &entities));
        let v = &self.awards_view;

        let items: Vec<El<'_>> = Award::ALL
            .into_iter()
            .map(|a| {
                let count = match a {
                    // Lista zamknięta: zrobione / wszystkie; otwarta: tylko zrobione.
                    Award::Closed(c) => {
                        let p = &pools[c as usize];
                        format!("{} / {}", state.closed(c).count(None, Group::Mix, false, &pool_keys(p)), p.len())
                    }
                    Award::Vucc => vucc.map_or_else(|_| "–".to_owned(), |v| v.worked_total().to_string()),
                    Award::Ref(r) => state.refs(r).entries().len().to_string(),
                };
                let content = row![text(a.name()).size(SIZE).width(Fill), text(count).size(SIZE)].spacing(8);
                let base = if a == v.award { button::primary } else { button::secondary };
                button(content).width(Fill).padding([4, 10]).on_press(Message::Awards(AwardsMsg::Select(a))).style(rounded(base)).into()
            })
            .collect();
        let mut calls = vec![pick(tr!("filter-all"), None)];
        calls.extend(log.my_calls().map(|c| pick(c.clone(), Some(c.clone()))));
        let call = calls.iter().find(|p| p.value.as_ref() == log.my_call()).cloned();
        let calls = pick_list(calls, call, |p: Pick<Option<String>>| Message::AwardsMyCall(p.value)).width(Fill).style(style::pick).text_size(SIZE);
        let calls = column![label(tr!("awards-my-call")), calls].spacing(2);
        let list = column![calls, column(items).spacing(4)].spacing(8).width(180);

        let details = match v.award {
            Award::Closed(a) => self.closed_details(state, a, &pools[a as usize]),
            Award::Vucc => match vucc {
                Ok(vucc) => vucc_details(vucc, v.vucc_category),
                Err(e) => super::error(tr!("awards-vucc-failed", error = e)),
            },
            Award::Ref(a) => ref_details(state, a, &v.ref_search[a as usize]),
        };
        row![list, rule::vertical(1), details].spacing(8).into()
    }

    /// Szczegóły dyplomu z listą zamkniętą (D4): pełna pula z macierzą pasm, filtry,
    /// podsumowanie i legenda.
    fn closed_details<'a>(&'a self, state: &'a AwardsState, a: ClosedAward, pool: &[PoolEntry]) -> El<'a> {
        let v = &self.awards_view;
        if pool.is_empty() {
            return label(tr!("awards-no-cty"));
        }
        let list = state.closed(a);
        let keys = pool_keys(pool);
        let bands = state.closed_columns(a);
        let worked = list.count(None, Group::Mix, false, &keys);
        let confirmed = list.count(None, Group::Mix, true, &keys);
        let groups: Vec<El<'_>> = Group::ALL
            .into_iter()
            .map(|g| {
                let base = if g == v.group { button::primary } else { button::secondary };
                button(text(tr!(group_key(g))).size(SIZE)).padding([4, 10]).on_press(Message::Awards(AwardsMsg::Group(g))).style(rounded(base)).into()
            })
            .collect();
        let extra = (a == ClosedAward::Was).then(|| tr!("awards-was-no-state", count = list.no_state()));
        let counts = tr!("awards-dxcc-counts", worked = worked, confirmed = confirmed, total = pool.len());
        let top = row![
            header_lines(counts, Award::Closed(a), extra),
            Space::new().width(Fill),
            row(groups).spacing(4),
            checkbox(v.hide_unworked)
                .label(tr!("awards-hide-unworked"))
                .on_toggle(|on| Message::Awards(AwardsMsg::HideUnworked(on)))
                .style(style::check)
                .size(14)
                .text_size(SIZE),
            search_field(&v.closed_search[a as usize]),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        let desc = desc_columns(a);
        let desc_w: f32 = desc.iter().map(|(_, w)| w).sum();
        let mut header: Vec<El<'_>> = desc.iter().map(|(h, w)| head(h.clone(), *w)).collect();
        header.extend(bands.iter().map(|b| head_c(b.clone(), BAND_W)));
        header.push(head_c(tr!("awards-col-total"), TOTAL_W));

        let rows: Vec<El<'_>> = closed_rows(list, pool, &bands, v.group, v.hide_unworked, &v.closed_search[a as usize])
            .into_iter()
            .enumerate()
            .map(|(n, r)| {
                let subject = Subject::Closed(a, r.key);
                let names = r.cols.into_iter().zip(&desc).map(|(c, (_, w))| left(c, *w)).collect();
                let mut cells = vec![subject_cells(names, list.worked(r.key).then(|| subject.clone()))];
                cells.extend(r.cells.into_iter().zip(&bands).map(|(letters, b)| band_cell(letters, b, &subject)));
                shaded(row(cells).align_y(Alignment::Center), n % 2 == 1)
            })
            .collect();

        // Stałe podsumowanie: liczby różnych podmiotów, niezależne od filtrów (D4).
        let mut summary = Vec::new();
        // Pary wkd/cfd tej samej grupy mają wspólne tło, cieniowana co druga para.
        for (n, g) in Group::SUMMARY.into_iter().enumerate() {
            for (confirmed, suffix) in [(false, "wkd"), (true, "cfd")] {
                let mut cells = vec![left(format!("{} {suffix}", g.summary_label()), desc_w)];
                cells.extend(bands.iter().map(|b| cell_text(list.count(Some(b), g, confirmed, &keys).to_string(), BAND_W)));
                cells.push(cell_text(list.count(None, g, confirmed, &keys).to_string(), TOTAL_W));
                summary.push(shaded(row(cells), n % 2 == 0));
            }
        }
        column![top, table(row(header).into(), rows, summary)].spacing(8).width(Fill).into()
    }
}

/// Szczegóły VUCC (add-vucc-award D8, D11): kategorie z progami oraz mapa i lista lokatorów
/// wybranej kategorii.
fn vucc_details(state: &VuccState, selected: usize) -> El<'_> {
    let [counts, preliminary, incomplete] = vucc_header(state);
    let top = header_lines(counts, Award::Vucc, [preliminary, incomplete]);

    let header = row![
        head(tr!("awards-vucc-col-category"), CATEGORY_W),
        head_c("WKD", COUNT_W),
        head_c("CFD", COUNT_W),
        head_c(tr!("awards-vucc-col-goal"), COUNT_W),
        head_c(tr!("awards-vucc-col-next"), NEXT_W),
    ];
    let lines = vucc_lines(state);
    let name = lines[selected].name;
    let categories = lines.into_iter().enumerate().map(|(i, l)| -> El<'_> {
        let cells = row![
            left(l.name, CATEGORY_W),
            cell_text(l.worked.to_string(), COUNT_W),
            cell_text(l.confirmed.to_string(), COUNT_W),
            cell_text(l.goal.to_string(), COUNT_W),
            cell_text(l.next.to_string(), NEXT_W),
        ];
        let base = if i == selected { button::primary } else { button::text };
        button(cells).padding([2, 0]).on_press(Message::Awards(AwardsMsg::VuccCategory(i))).style(rounded(base)).into()
    });
    let table = column![header, rule::horizontal(1), scrollable(column(categories)).height(Fill)].spacing(4).width(Length::Shrink);

    let squares = state.squares(selected);
    let list: El<'_> = if squares.is_empty() {
        weak(tr!("awards-vucc-empty", category = name))
    } else {
        let marks: Vec<El<'_>> = squares
            .iter()
            .map(|(grid, confirmed)| {
                mouse_area(square_mark(grid, *confirmed))
                    .on_double_click(crate::gridmap::open_square(grid, selected))
                    .interaction(mouse::Interaction::Pointer)
                    .into()
            })
            .collect();
        let marks = scrollable(row(marks).spacing(12).width(Fill).wrap()).width(Fill).height(Length::FillPortion(1));
        let map = container(crate::gridmap::grid_map(selected, squares)).height(Length::FillPortion(3));
        column![map, marks].spacing(6).into()
    };
    let list = column![strong(tr!("awards-vucc-squares", category = name)), rule::horizontal(1), list].spacing(4).width(Fill);
    column![top, row![table, rule::vertical(1), list].spacing(8).height(Fill), rule::horizontal(1), vucc_legend()].spacing(8).width(Fill).into()
}

/// Szczegóły dyplomu referencyjnego (add-reference-awards D3).
fn ref_details<'a>(state: &'a AwardsState, a: RefAward, search: &'a str) -> El<'a> {
    let bands = state.ref_columns(a);
    let list = state.refs(a);
    let (refs, groups) = state.ref_totals(a);
    let g = |i: usize| groups.get(i).copied().unwrap_or(0);
    let top = row![
        header_lines(tr!(a.counts_key(), refs = refs, groups = g(0), regions = g(1)), Award::Ref(a), None),
        Space::new().width(Fill),
        search_field(search),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let mut header = vec![head(tr!("awards-col-ref"), REF_W), head_c(tr!("awards-col-qsos"), QSOS_W), head_c(tr!("awards-col-first"), FIRST_W)];
    header.extend(bands.iter().map(|b| head_c(b.clone(), BAND_W)));
    header.push(head_c(tr!("awards-col-total"), TOTAL_W));

    let found = ref_rows(state, a, search);
    let rows: Vec<El<'_>> = if found.is_empty() {
        vec![weak(tr!("awards-ref-empty", award = a.name()))]
    } else {
        found
            .into_iter()
            .enumerate()
            .map(|(n, (r, s))| {
                let subject = Subject::Ref(a, r.to_owned());
                let about = vec![left(r, REF_W), cell_text(s.qsos.to_string(), QSOS_W), cell_text(s.first_date(), FIRST_W)];
                let mut cells = vec![subject_cells(about, Some(subject.clone()))];
                cells.extend(bands.iter().map(|b| band_cell(s.cell(b), b, &subject)));
                shaded(row(cells).align_y(Alignment::Center), n % 2 == 1)
            })
            .collect()
    };

    let summary: Vec<El<'_>> = Group::SUMMARY
        .into_iter()
        .enumerate()
        .map(|(n, g)| {
            let mut cells = vec![left(format!("{} wkd", g.summary_label()), REF_W + QSOS_W + FIRST_W)];
            cells.extend(bands.iter().map(|b| cell_text(list.count(Some(b), g).to_string(), BAND_W)));
            cells.push(cell_text(list.count(None, g).to_string(), TOTAL_W));
            shaded(row(cells), n % 2 == 0)
        })
        .collect();
    column![top, table(row(header).into(), rows, summary)].spacing(8).width(Length::Fill).into()
}
