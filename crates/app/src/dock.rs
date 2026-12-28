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

/// Część wysokości okna dla New QSO w układzie domyślnym.
const NEW_QSO_RATIO: f32 = 0.25;
/// To samo w trybie Contest: mieszczą się też Zapisz, Spot i F1–F8, także pod paskiem menu
/// w oknie głównym (Windows, Linux).
const CONTEST_NEW_QSO_RATIO: f32 = 0.35;

impl Default for Dock {
    /// Układ domyślny: New QSO na górze, pod nim Log po lewej, a po prawej Mapa nad Last QSO.
    fn default() -> Self {
        let right = split(Axis::Horizontal, 0.6, Node::Pane(WindowKind::Map), Node::Pane(WindowKind::LastQso));
        let bottom = split(Axis::Vertical, 0.6, Node::Pane(WindowKind::Log), right);
        let root = split(Axis::Horizontal, NEW_QSO_RATIO, Node::Pane(WindowKind::NewQso), bottom);
        Self { root: Some(root), closed: BTreeMap::new() }
    }
}

/// Minimum jednej ramki, na które trzeba znaleźć miejsce ([`Dock::fit`]).
#[derive(Clone, Copy)]
pub struct Fit {
    pub kind: WindowKind,
    pub min: Vec2,
    /// Minimum pozostałych ramek w obu osiach.
    pub frame_min: f32,
    pub spacing: f32,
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

    fn contains(&self, kind: WindowKind) -> bool {
        match self {
            Node::Pane(k) => *k == kind,
            Node::Split { a, b, .. } => a.contains(kind) || b.contains(kind),
        }
    }

    /// Najmniejszy obszar poddrzewa przy dowolnych proporcjach.
    fn min_size(&self, fit: &Fit) -> Vec2 {
        match self {
            Node::Pane(k) if *k == fit.kind => vec2(fit.min.x.max(fit.frame_min), fit.min.y.max(fit.frame_min)),
            Node::Pane(_) => vec2(fit.frame_min, fit.frame_min),
            Node::Split { axis, a, b, .. } => {
                let (ma, mb) = (a.min_size(fit), b.min_size(fit));
                match axis {
                    Axis::Vertical => vec2(ma.x + fit.spacing + mb.x, ma.y.max(mb.y)),
                    Axis::Horizontal => vec2(ma.x.max(mb.x), ma.y + fit.spacing + mb.y),
                }
            }
        }
    }

    /// Powiększa część z ramką `fit.kind` w każdym podziale na drodze do niej.
    fn fit(&mut self, fit: &Fit, area: Vec2) {
        let Node::Split { axis, ratio, a, b } = self else { return };
        let in_a = a.contains(fit.kind);
        if !in_a && !b.contains(fit.kind) {
            return;
        }
        let along = |v: Vec2| if *axis == Axis::Vertical { v.x } else { v.y };
        let (length, min_a, min_b) = (along(area), along(a.min_size(fit)), along(b.min_size(fit)));
        // Obecny podział, z zaokrągleniem i minimum ramek jak w `pane_grid`; w części
        // z szukaną ramką `pane_grid` pilnuje tylko `frame_min`.
        let plain = Fit { min: vec2(0.0, 0.0), ..*fit };
        let (low, high) = (along(a.min_size(&plain)), length - along(b.min_size(&plain)) - fit.spacing);
        let mut first = (length * *ratio - fit.spacing / 2.0).round().max(low).min(high);
        let free = length - fit.spacing;
        // Pełne piksele, żeby zaokrąglenie w `pane_grid` nie odebrało ramce miejsca.
        let wanted = if in_a { min_a.ceil().min(free - min_b).max(first) } else { (free - min_b).floor().max(min_a).min(first) };
        if wanted != first {
            first = wanted;
            *ratio = (first + fit.spacing / 2.0) / length;
        }
        let part = if in_a { first } else { free - first };
        let area = if *axis == Axis::Vertical { vec2(part, area.y) } else { vec2(area.x, part) };
        if in_a { a.fit(fit, area) } else { b.fit(fit, area) }
    }

    /// Przenosi proporcje do drzewa `pane_grid` o tym samym kształcie.
    fn ratios(&self, grid: &pane_grid::Node, out: &mut Vec<(pane_grid::Split, f32)>) {
        if let (Node::Split { ratio, a, b, .. }, pane_grid::Node::Split { id, a: ga, b: gb, .. }) = (self, grid) {
            out.push((*id, *ratio));
            a.ratios(ga, out);
            b.ratios(gb, out);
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
    /// Pierwszy układ trybu Contest z układu Standard: wyższe New QSO, o ile użytkownik nie
    /// zmienił jego domyślnej wysokości.
    pub fn for_contest(mut self) -> Self {
        if let Some(Node::Split { axis: Axis::Horizontal, ratio, a, .. }) = &mut self.root
            && **a == Node::Pane(WindowKind::NewQso)
            && *ratio == NEW_QSO_RATIO
        {
            *ratio = CONTEST_NEW_QSO_RATIO;
        }
        self
    }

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

    /// Przesuwa granice tak, żeby ramka `fit.kind` miała w obszarze `area` swoje minimum, a gdy się
    /// nie da, tyle miejsca, ile zostawia minimum pozostałych (keep-main-window-size D1).
    pub fn fit(&mut self, fit: &Fit, area: Vec2) {
        if let Some(root) = &mut self.root {
            root.fit(fit, area);
        }
    }

    /// Ustawia proporcje drzewa w stanie `pane_grid` z tymi samymi podziałami.
    pub fn apply_ratios(&self, state: &mut pane_grid::State<WindowKind>) {
        let mut ratios = Vec::new();
        if let Some(root) = self.root.as_ref().filter(|_| !state.is_empty()) {
            root.ratios(state.layout(), &mut ratios);
        }
        for (split, ratio) in ratios {
            state.resize(split, ratio);
        }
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
    fn pierwszy_uklad_contest() {
        let top = |d: &Dock| match &d.root {
            Some(Node::Split { ratio, .. }) => *ratio,
            _ => panic!(),
        };
        let contest = Dock::default().for_contest();
        assert_eq!((top(&contest), contest.panes()), (0.35, Dock::default().panes()));
        let own = Dock { root: Some(split(Axis::Horizontal, 0.3, Node::Pane(NewQso), Node::Pane(Log))), ..Dock::default() };
        assert_eq!(own.clone().for_contest(), own, "wysokość ustawiona przez użytkownika");
        let other = Dock { root: Some(split(Axis::Horizontal, 0.25, Node::Pane(Log), Node::Pane(NewQso))), ..Dock::default() };
        assert_eq!(other.clone().for_contest(), other, "inne ułożenie ramek");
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

    const FIT: Fit = Fit { kind: Map, min: vec2(314.0, 194.0), frame_min: 120.0, spacing: 6.0 };

    /// Rozmiary ramek narysowane przez `pane_grid`.
    fn sizes(d: &Dock, area: Vec2) -> BTreeMap<WindowKind, Vec2> {
        let state = pane_grid::State::with_configuration(d.configuration().unwrap());
        let regions = state.layout().pane_regions(FIT.spacing, FIT.frame_min, iced::Size::new(area.x, area.y));
        regions.into_iter().map(|(p, r)| (*state.get(p).unwrap(), vec2(r.width, r.height))).collect()
    }

    /// Dopasowany układ; sprawdza też minimum pozostałych ramek i to, że powtórzenie niczego nie zmienia.
    fn fitted(root: Node, area: Vec2) -> (Dock, BTreeMap<WindowKind, Vec2>) {
        let mut d = Dock { root: Some(root), closed: BTreeMap::new() };
        d.fit(&FIT, area);
        let once = d.clone();
        d.fit(&FIT, area);
        assert_eq!(d, once, "powtórzenie");
        let sizes = sizes(&d, area);
        assert!(sizes.values().all(|s| s.x >= 120.0 && s.y >= 120.0), "{sizes:?}");
        (d, sizes)
    }

    fn pair(axis: Axis, a: Node, b: Node) -> Node {
        split(axis, 0.5, a, b)
    }

    #[test]
    fn miejsce_dla_mapy_kosztem_sasiada() {
        // Obie strony podziału, obie osie i ułamkowy rozmiar okna.
        for (axis, area) in [(Axis::Vertical, vec2(485.3, 600.0)), (Axis::Horizontal, vec2(600.0, 345.7))] {
            for map_first in [true, false] {
                let (m, l) = (Node::Pane(Map), Node::Pane(Log));
                let root = if map_first { pair(axis, m, l) } else { pair(axis, l, m) };
                let map = fitted(root, area).1[&Map];
                let (got, min) = if axis == Axis::Vertical { (map.x, 314.0) } else { (map.y, 194.0) };
                assert!((min..min + 1.5).contains(&got), "{axis:?} {map_first}: tylko brakujące miejsce, {got}");
            }
        }
    }

    #[test]
    fn wystarczajace_miejsce_i_uklad_bez_mapy() {
        let area = vec2(988.0, 650.0);
        let enough = pair(Axis::Vertical, Node::Pane(Log), pair(Axis::Horizontal, Node::Pane(LastQso), Node::Pane(Map)));
        assert_eq!(fitted(enough.clone(), area).0.root, Some(enough));
        let without = split(Axis::Vertical, 0.13, Node::Pane(Log), Node::Pane(LastQso));
        assert_eq!(fitted(without.clone(), area).0.root, Some(without));
        let mut empty = Dock { root: None, closed: BTreeMap::new() };
        empty.fit(&FIT, area);
        assert_eq!(empty.root, None);
    }

    #[test]
    fn brak_miejsca_dla_mapy() {
        let left = pair(Axis::Vertical, Node::Pane(NewQso), Node::Pane(Log));
        let right = pair(Axis::Vertical, Node::Pane(LastQso), Node::Pane(Map));
        let (d, sizes) = fitted(pair(Axis::Vertical, left, right), vec2(508.0, 400.0));
        assert_eq!(d.panes(), [NewQso, Log, LastQso, Map]);
        assert_eq!(sizes[&Map].x, 508.0 - 3.0 * 126.0);
        // Obszar mniejszy niż minimum wszystkich ramek: proporcje zostają.
        let root = pair(Axis::Vertical, Node::Pane(Log), Node::Pane(Map));
        let mut d = Dock { root: Some(root.clone()), closed: BTreeMap::new() };
        d.fit(&FIT, vec2(200.0, 100.0));
        assert_eq!(d.root, Some(root));
    }

    #[test]
    fn mapa_w_zagniezdzonych_podzialach() {
        // Poza drogą do Mapy podział się nie zmienia.
        let side = split(Axis::Horizontal, 0.37, Node::Pane(Log), Node::Pane(LastQso));
        let column = pair(Axis::Horizontal, Node::Pane(NewQso), pair(Axis::Vertical, Node::Pane(Map), Node::Pane(Cluster)));
        let (d, sizes) = fitted(split(Axis::Vertical, 0.6, side.clone(), column), vec2(700.0, 340.0));
        let Some(Node::Split { a, .. }) = &d.root else { panic!() };
        assert_eq!(**a, side);
        assert!(sizes[&Map].x >= 314.0 && sizes[&Map].y >= 194.0, "{sizes:?}");
    }

    #[test]
    fn proporcje_w_stanie_pane_grid() {
        let mut d = Dock { root: Some(pair(Axis::Vertical, Node::Pane(Log), Node::Pane(Map))), closed: BTreeMap::new() };
        let mut state = pane_grid::State::with_configuration(d.configuration().unwrap());
        let panes: Vec<_> = state.iter().map(|(p, k)| (*p, *k)).collect();
        d.fit(&FIT, vec2(485.0, 600.0));
        d.apply_ratios(&mut state);
        let mut back = Dock { root: None, ..Dock::default() };
        back.set_from_grid(&state);
        assert_eq!(back.root, d.root);
        assert_eq!(state.iter().map(|(p, k)| (*p, *k)).collect::<Vec<_>>(), panes, "te same ramki");
    }
}
