//! Układ ramek trybu jednookienkowego (design.md D2): drzewo podziałów z oknami w liściach.
//!
//! Ten moduł nie rysuje niczego. Pamięta ułożenie i proporcje ramek, miejsce zamkniętych
//! ramek (żeby wróciły tam, gdzie były) i przekłada drzewo na `pane_grid` iced i z powrotem.

use std::collections::BTreeMap;

use iced::widget::pane_grid;
use serde::{Deserialize, Serialize};

use crate::geom::{Vec2, vec2};
use crate::settings::WindowKind;

/// Kierunek linii podziału, jak w `pane_grid`: przy poziomej `a` jest nad `b`,
/// przy pionowej `a` jest na lewo od `b`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Axis {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Node {
    Pane(WindowKind),
    Split { axis: Axis, ratio: f32, a: Box<Node>, b: Box<Node> },
}

/// Miejsce zamkniętej ramki: obok której ramki była, wzdłuż jakiej osi, po której stronie
/// i w jakiej proporcji.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub neighbor: WindowKind,
    pub axis: Axis,
    /// Zamknięta ramka była pierwsza (`a`: nad sąsiadem albo na lewo od niego).
    pub first: bool,
    pub ratio: f32,
}

/// Układ ramek zapisywany w ustawieniach.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dock {
    pub root: Option<Node>,
    pub closed: BTreeMap<WindowKind, Spot>,
}

impl Default for Dock {
    /// Układ domyślny: New QSO na górze, pod nim Log po lewej, a po prawej Mapa nad Last QSO.
    fn default() -> Self {
        let right = split(Axis::Horizontal, 0.6, Node::Pane(WindowKind::Map), Node::Pane(WindowKind::LastQso));
        let bottom = split(Axis::Vertical, 0.6, Node::Pane(WindowKind::Log), right);
        let root = split(Axis::Horizontal, 0.25, Node::Pane(WindowKind::NewQso), bottom);
        Self { root: Some(root), closed: BTreeMap::new() }
    }
}

fn split(axis: Axis, ratio: f32, a: Node, b: Node) -> Node {
    Node::Split { axis, ratio, a: Box::new(a), b: Box::new(b) }
}

impl Node {
    fn panes(&self, out: &mut Vec<WindowKind>) {
        match self {
            Node::Pane(k) => out.push(*k),
            Node::Split { a, b, .. } => {
                a.panes(out);
                b.panes(out);
            }
        }
    }

    /// Ramka tego poddrzewa przylegająca do jego krawędzi w osi `axis`: końcowej (prawej albo
    /// dolnej), gdy `end`, inaczej początkowej. Przy podziale w drugiej osi wybór pada na pierwszą część.
    fn edge_pane(&self, axis: Axis, end: bool) -> WindowKind {
        match self {
            Node::Pane(k) => *k,
            Node::Split { axis: own, a, b, .. } if *own == axis && end => b.edge_pane(axis, end),
            Node::Split { a, .. } => a.edge_pane(axis, end),
        }
    }

    /// Najmniejszy obszar poddrzewa przy obecnych proporcjach, w którym każda ramka ma
    /// co najmniej `min_of(ramka)`; podział jak w `pane_grid`: część `a` ma `ratio · L − spacing/2`.
    fn min_area(&self, min_of: &impl Fn(WindowKind) -> Vec2, spacing: f32) -> Vec2 {
        match self {
            Node::Pane(k) => min_of(*k),
            Node::Split { axis, ratio, a, b } => {
                let (ma, mb) = (a.min_area(min_of, spacing), b.min_area(min_of, spacing));
                let r = ratio.clamp(0.01, 0.99);
                let need = |la: f32, lb: f32| {
                    let part = |l: f32, share: f32| if l > 0.0 { (l + spacing / 2.0) / share } else { 0.0 };
                    part(la, r).max(part(lb, 1.0 - r))
                };
                match axis {
                    Axis::Vertical => vec2(need(ma.x, mb.x), ma.y.max(mb.y)),
                    Axis::Horizontal => vec2(ma.x.max(mb.x), need(ma.y, mb.y)),
                }
            }
        }
    }

    /// Usuwa ramkę; rodzeństwo zajmuje miejsce rodzica. Zwraca miejsce usuniętej ramki.
    /// `None` w wyniku oznacza, że cały węzeł zniknął (był tą ramką).
    fn remove(self, kind: WindowKind, spot: &mut Option<Spot>) -> Option<Node> {
        match self {
            Node::Pane(k) if k == kind => None,
            Node::Pane(_) => Some(self),
            Node::Split { axis, ratio, a, b } => {
                if *a == Node::Pane(kind) {
                    *spot = Some(Spot { neighbor: b.edge_pane(axis, false), axis, first: true, ratio });
                    return Some(*b);
                }
                if *b == Node::Pane(kind) {
                    *spot = Some(Spot { neighbor: a.edge_pane(axis, true), axis, first: false, ratio });
                    return Some(*a);
                }
                let a = a.remove(kind, spot)?;
                let b = b.remove(kind, spot)?;
                Some(split(axis, ratio, a, b))
            }
        }
    }

    /// Dzieli ramkę `target` i wstawia obok niej `kind` według `spot`. Zwraca, czy się udało.
    fn insert_at(&mut self, target: WindowKind, kind: WindowKind, spot: &Spot) -> bool {
        match self {
            Node::Pane(k) if *k == target => {
                let (a, b) = if spot.first { (Node::Pane(kind), Node::Pane(target)) } else { (Node::Pane(target), Node::Pane(kind)) };
                *self = split(spot.axis, spot.ratio, a, b);
                true
            }
            Node::Pane(_) => false,
            Node::Split { a, b, .. } => a.insert_at(target, kind, spot) || b.insert_at(target, kind, spot),
        }
    }
}

impl Dock {
    /// Ramki w kolejności drzewa.
    pub fn panes(&self) -> Vec<WindowKind> {
        let mut out = Vec::new();
        if let Some(root) = &self.root {
            root.panes(&mut out);
        }
        out
    }

    pub fn contains(&self, kind: WindowKind) -> bool {
        self.panes().contains(&kind)
    }

    /// Zamyka ramkę i zapamiętuje jej miejsce.
    pub fn close(&mut self, kind: WindowKind) {
        let Some(root) = self.root.take() else { return };
        let mut spot = None;
        self.root = root.remove(kind, &mut spot);
        if let Some(spot) = spot {
            self.closed.insert(kind, spot);
        }
    }

    /// Otwiera ramkę: obok dawnego sąsiada, jeśli nadal jest, a w przeciwnym razie przy
    /// krawędzi okna (Mapa przy prawej, pozostałe przy dolnej).
    pub fn open(&mut self, kind: WindowKind) {
        if self.contains(kind) {
            return;
        }
        let spot = self.closed.remove(&kind);
        let Some(root) = &mut self.root else {
            self.root = Some(Node::Pane(kind));
            return;
        };
        if let Some(spot) = spot
            && root.insert_at(spot.neighbor, kind, &spot)
        {
            return;
        }
        let old = self.root.take().expect("drzewo niepuste");
        self.root = Some(match kind {
            WindowKind::Map => split(Axis::Vertical, 0.65, old, Node::Pane(kind)),
            // Skala częstotliwości potrzebuje wąskiej, wysokiej kolumny z boku (add-band-map).
            WindowKind::BandMap => split(Axis::Vertical, 0.8, old, Node::Pane(kind)),
            // Tabela pasm: kolumna z boku, jak Band Map (add-dxcc).
            WindowKind::Dxcc | WindowKind::Dxpeditions | WindowKind::Contest => split(Axis::Vertical, 0.75, old, Node::Pane(kind)),
            _ => split(Axis::Horizontal, 0.7, old, Node::Pane(kind)),
        });
    }

    /// Zostawia w drzewie tylko podane ramki i dodaje brakujące (np. po imporcie albo
    /// gdy lista otwartych okien zmieniła się w trybie wielookienkowym).
    pub fn sync(&mut self, open: &[WindowKind]) {
        for k in self.panes() {
            if !open.contains(&k) {
                self.close(k);
            }
        }
        for k in open {
            self.open(*k);
        }
    }

    /// Najmniejszy obszar ramek przy obecnych proporcjach podziałów, w którym każda ramka ma
    /// co najmniej `min_of(ramka)` (rework-map-window D4); zero bez ramek.
    pub fn min_area(&self, min_of: impl Fn(WindowKind) -> Vec2, spacing: f32) -> Vec2 {
        self.root.as_ref().map_or(vec2(0.0, 0.0), |n| n.min_area(&min_of, spacing))
    }

    /// Konfiguracja dla `pane_grid::State::with_configuration`.
    pub fn configuration(&self) -> Option<pane_grid::Configuration<WindowKind>> {
        fn conv(n: &Node) -> pane_grid::Configuration<WindowKind> {
            match n {
                Node::Pane(k) => pane_grid::Configuration::Pane(*k),
                Node::Split { axis, ratio, a, b } => pane_grid::Configuration::Split {
                    axis: match axis {
                        Axis::Horizontal => pane_grid::Axis::Horizontal,
                        Axis::Vertical => pane_grid::Axis::Vertical,
                    },
                    ratio: *ratio,
                    a: Box::new(conv(a)),
                    b: Box::new(conv(b)),
                },
            }
        }
        self.root.as_ref().map(conv)
    }

    /// Drzewo odczytane ze stanu `pane_grid` po przeciągnięciu albo zmianie proporcji.
    pub fn set_from_grid(&mut self, state: &pane_grid::State<WindowKind>) {
        fn conv(n: &pane_grid::Node, state: &pane_grid::State<WindowKind>) -> Option<Node> {
            match n {
                pane_grid::Node::Pane(p) => state.get(*p).map(|k| Node::Pane(*k)),
                pane_grid::Node::Split { axis, ratio, a, b, .. } => {
                    let axis = match axis {
                        pane_grid::Axis::Horizontal => Axis::Horizontal,
                        pane_grid::Axis::Vertical => Axis::Vertical,
                    };
                    Some(split(axis, *ratio, conv(a, state)?, conv(b, state)?))
                }
            }
        }
        self.root = if state.is_empty() { None } else { conv(state.layout(), state) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use WindowKind::*;

    #[test]
    fn uklad_domyslny() {
        let d = Dock::default();
        assert_eq!(d.panes(), [NewQso, Log, Map, LastQso]);
        let Some(Node::Split { axis: Axis::Horizontal, ratio, b, .. }) = &d.root else { panic!() };
        assert_eq!(*ratio, 0.25, "New QSO na 25% wysokości");
        let Node::Split { axis: Axis::Vertical, ratio, b: right, .. } = b.as_ref() else { panic!() };
        assert_eq!(*ratio, 0.6, "Log na 60% szerokości");
        assert!(matches!(right.as_ref(), Node::Split { axis: Axis::Horizontal, ratio, .. } if *ratio == 0.6));
    }

    #[test]
    fn zamknieta_mapa_wraca_na_prawo_od_logu() {
        // Mapa po prawej stronie Logu (scenariusz „Mapa wraca na swoje miejsce”).
        let mut d = Dock { root: Some(split(Axis::Vertical, 0.7, Node::Pane(Log), Node::Pane(Map))), ..Dock::default() };
        d.close(Map);
        assert_eq!(d.root, Some(Node::Pane(Log)));
        d.open(Map);
        assert_eq!(d.root, Some(split(Axis::Vertical, 0.7, Node::Pane(Log), Node::Pane(Map))));
        assert!(d.closed.is_empty());
    }

    #[test]
    fn ramka_bez_sasiada_trafia_do_krawedzi_okna() {
        let mut d = Dock::default();
        d.close(Map); // sąsiad: Last QSO
        d.close(LastQso);
        d.open(Map);
        // Last QSO zamknięte, więc Mapa idzie do prawej krawędzi całego okna.
        let Some(Node::Split { axis: Axis::Vertical, b, .. }) = &d.root else { panic!("{:?}", d.root) };
        assert_eq!(**b, Node::Pane(Map));
        d.open(LastQso);
        // Sąsiadem Last QSO była Mapa, która znowu jest otwarta: wraca pod nią.
        assert!(d.contains(LastQso));
        assert_eq!(d.panes().len(), 4);
    }

    #[test]
    fn nowa_ramka_bez_zapamietanego_miejsca_idzie_na_dol() {
        let mut d = Dock { root: Some(Node::Pane(NewQso)), closed: BTreeMap::new() };
        d.open(Log);
        assert_eq!(d.root, Some(split(Axis::Horizontal, 0.7, Node::Pane(NewQso), Node::Pane(Log))));
    }

    #[test]
    fn pierwsza_ramka_w_pustym_drzewie_wypelnia_calosc() {
        let mut d = Dock::default();
        for k in [NewQso, Log, Map, LastQso] {
            d.close(k);
        }
        assert_eq!(d.root, None);
        d.open(Log);
        assert_eq!(d.root, Some(Node::Pane(Log)));
    }

    #[test]
    fn sync_z_lista_otwartych_okien() {
        let mut d = Dock::default();
        d.sync(&[NewQso, Log]);
        assert_eq!(d.panes(), [NewQso, Log]);
        d.sync(&[NewQso, Log, Map]);
        assert_eq!(d.panes().len(), 3);
    }

    #[test]
    fn zapis_i_odczyt_ron_zachowuje_drzewo() {
        let mut d = Dock::default();
        d.close(LastQso);
        let back: Dock = ron::from_str(&ron::to_string(&d).unwrap()).unwrap();
        assert_eq!(back, d);
    }

    #[test]
    fn przejscie_przez_pane_grid_zachowuje_drzewo() {
        let d = Dock::default();
        let state = pane_grid::State::with_configuration(d.configuration().unwrap());
        let mut back = Dock { root: None, ..Dock::default() };
        back.set_from_grid(&state);
        assert_eq!(back.root, d.root);
    }

    #[test]
    fn sasiadem_jest_ramka_przylegajaca() {
        // Mapa | Log | Last QSO: po zamknięciu Last QSO wraca na prawo od Logu, nie od Mapy.
        let row = split(Axis::Vertical, 0.6, split(Axis::Vertical, 0.5, Node::Pane(Map), Node::Pane(Log)), Node::Pane(LastQso));
        let mut d = Dock { root: Some(row), ..Dock::default() };
        d.close(LastQso);
        assert_eq!(d.closed[&LastQso].neighbor, Log);
        d.open(LastQso);
        let panes = d.panes();
        assert_eq!(panes, vec![Map, Log, LastQso]);
    }

    #[test]
    fn minimalny_obszar_ramek() {
        let map_only = |k| if k == Map { vec2(314.0, 194.0) } else { vec2(0.0, 0.0) };
        let close = |a: Vec2, x: f32, y: f32| (a.x - x).abs() < 0.01 && (a.y - y).abs() < 0.01;
        // Domyślny układ: Mapa w prawej kolumnie (40%) nad Last QSO (60%), całość pod New QSO (75%).
        let m = Dock::default().min_area(map_only, 6.0);
        let h_right = (194.0 + 3.0) / 0.6;
        assert!(close(m, (314.0 + 3.0) / 0.4, (h_right + 3.0) / 0.75), "{m:?}");
        // Mapa po lewej w podziale pionowym 50/50.
        let d = Dock { root: Some(split(Axis::Vertical, 0.5, Node::Pane(Map), Node::Pane(Log))), closed: BTreeMap::new() };
        assert!(close(d.min_area(map_only, 6.0), 634.0, 194.0));
        // Mapa na dole w podziale poziomym 70/30.
        let d = Dock { root: Some(split(Axis::Horizontal, 0.7, Node::Pane(Log), Node::Pane(Map))), closed: BTreeMap::new() };
        assert!(close(d.min_area(map_only, 6.0), 314.0, 197.0 / 0.3));
        // Mapa sama i układ bez Mapy.
        let d = Dock { root: Some(Node::Pane(Map)), closed: BTreeMap::new() };
        assert!(close(d.min_area(map_only, 6.0), 314.0, 194.0));
        let d = Dock { root: Some(split(Axis::Vertical, 0.5, Node::Pane(Log), Node::Pane(LastQso))), closed: BTreeMap::new() };
        assert!(close(d.min_area(map_only, 6.0), 0.0, 0.0));
        assert!(close(Dock { root: None, closed: BTreeMap::new() }.min_area(map_only, 6.0), 0.0, 0.0));
    }
}
