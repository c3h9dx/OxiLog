//! Stan okien programu niezależny od trybu wyświetlania (design.md D1, D3 zmiany `add-workspace`).
//!
//! Ten moduł nie rysuje niczego: pamięta, które okna są otwarte, i prostokąty okien
//! osobno dla każdego trybu. Rysowaniem zajmuje się `host`.

use std::collections::{BTreeMap, BTreeSet};

use eframe::egui::{Rect, Vec2, pos2};

use crate::settings::{Layout, Settings, WindowKind, WindowMode};

impl WindowKind {
    /// Okna dostępne z menu okien, w kolejności menu.
    pub const MENU: [WindowKind; 4] = [WindowKind::NewQso, WindowKind::Log, WindowKind::LastQso, WindowKind::Map];

    /// Klucz tłumaczenia tytułu okna.
    pub fn title_key(self) -> &'static str {
        match self {
            WindowKind::NewQso => "window-new-qso",
            WindowKind::Log => "window-log",
            WindowKind::LastQso => "window-last-qso",
            WindowKind::Map => "window-map",
            WindowKind::Settings => "settings-title",
            WindowKind::EditQso => "window-edit-qso",
        }
    }

    /// Okno pokazuje dane logu, więc bez otwartego logu nie jest rysowane.
    pub fn needs_log(self) -> bool {
        !matches!(self, WindowKind::Settings)
    }

    /// Rozmiar okna, gdy nie ma zapisanego prostokąta.
    pub fn default_size(self) -> Vec2 {
        match self {
            WindowKind::NewQso => Vec2::new(760.0, 150.0),
            WindowKind::Log => Vec2::new(900.0, 420.0),
            WindowKind::LastQso => Vec2::new(700.0, 200.0),
            WindowKind::Map => Vec2::new(720.0, 440.0),
            WindowKind::Settings => Vec2::new(520.0, 560.0),
            WindowKind::EditQso => Vec2::new(480.0, 520.0),
        }
    }
}

impl WindowMode {
    /// Domyślny rozmiar okna głównego: cały pulpit roboczy albo małe okno New QSO (D3).
    pub fn default_main_size(self) -> Vec2 {
        match self {
            WindowMode::Single => Vec2::new(1280.0, 800.0),
            WindowMode::Multi => Vec2::new(880.0, 230.0),
        }
    }
}

/// Okna programu i ich układ w obu trybach.
#[derive(Debug, Clone, PartialEq)]
pub struct Workspace {
    mode: WindowMode,
    open: BTreeSet<WindowKind>,
    single: Layout,
    multi: Layout,
    /// Prostokąty do odtworzenia w bieżącym trybie, zamrożone przy starcie i przełączeniu,
    /// żeby nie przesuwać okna, które użytkownik właśnie przeciąga.
    restore: BTreeMap<WindowKind, Rect>,
    /// Okno główne czeka na ustawienie położenia i rozmiaru dla bieżącego trybu.
    main_pending: bool,
}

impl Workspace {
    pub fn from_settings(s: &Settings) -> Self {
        let mut ws = Self {
            mode: s.window_mode,
            open: s.layout(s.window_mode).open.clone(),
            single: s.single_layout.clone(),
            multi: s.multi_layout.clone(),
            restore: BTreeMap::new(),
            main_pending: true,
        };
        if ws.open.is_empty() && ws.layout().rects.is_empty() {
            // Pierwsze uruchomienie: okna robocze otwarte.
            ws.open.extend([WindowKind::NewQso, WindowKind::Log]);
        }
        ws.restore = ws.layout().rects.clone();
        ws
    }

    /// Zapisuje układ okien w ustawieniach.
    pub fn save_into(&self, s: &mut Settings) {
        let mut ws = self.clone();
        ws.layout_mut().open = self.open.clone();
        s.window_mode = ws.mode;
        s.single_layout = ws.single;
        s.multi_layout = ws.multi;
    }

    pub fn mode(&self) -> WindowMode {
        self.mode
    }

    fn layout(&self) -> &Layout {
        match self.mode {
            WindowMode::Single => &self.single,
            WindowMode::Multi => &self.multi,
        }
    }

    fn layout_mut(&mut self) -> &mut Layout {
        match self.mode {
            WindowMode::Single => &mut self.single,
            WindowMode::Multi => &mut self.multi,
        }
    }

    pub fn is_open(&self, kind: WindowKind) -> bool {
        self.open.contains(&kind)
    }

    pub fn open(&mut self, kind: WindowKind) {
        if self.open.insert(kind) {
            self.refresh_restore(kind);
        }
    }

    /// Ponownie otwarte okno wraca tam, gdzie było ostatnio, a nie do położenia ze startu.
    fn refresh_restore(&mut self, kind: WindowKind) {
        if let Some(rect) = self.layout().rects.get(&kind).copied() {
            self.restore.insert(kind, rect);
        }
    }

    pub fn close(&mut self, kind: WindowKind) {
        self.open.remove(&kind);
    }

    pub fn toggle(&mut self, kind: WindowKind) {
        if !self.open.remove(&kind) {
            self.open(kind);
        }
    }

    /// Otwarte okna, w stałej kolejności.
    pub fn open_windows(&self) -> impl Iterator<Item = WindowKind> + '_ {
        self.open.iter().copied()
    }

    /// Prostokąt do odtworzenia przy pokazaniu okna w bieżącym trybie.
    pub fn restore_rect(&self, kind: WindowKind) -> Option<Rect> {
        self.restore.get(&kind).copied()
    }

    /// Zapamiętuje bieżący prostokąt okna w układzie bieżącego trybu.
    pub fn set_rect(&mut self, kind: WindowKind, rect: Rect) {
        self.layout_mut().rects.insert(kind, rect);
    }

    pub fn set_main_rect(&mut self, rect: Rect) {
        self.layout_mut().main = Some(rect);
    }

    /// Prostokąt okna głównego do ustawienia, jeśli czeka (raz po starcie i po przełączeniu trybu).
    pub fn take_main_restore(&mut self) -> Option<Option<Rect>> {
        std::mem::take(&mut self.main_pending).then(|| self.layout().main)
    }

    /// Okno główne czeka na ustawienie prostokąta dla bieżącego trybu.
    pub fn main_pending(&self) -> bool {
        self.main_pending
    }

    /// Przełącza tryb: otwarte okna i ich zawartość zostają, prostokąty pochodzą z nowego trybu.
    pub fn switch(&mut self, mode: WindowMode) {
        if mode == self.mode {
            return;
        }
        self.layout_mut().open = self.open.clone();
        self.mode = mode;
        self.layout_mut().open = self.open.clone();
        self.restore = self.layout().rects.clone();
        self.main_pending = true;
    }
}

/// Przesuwa (a w razie potrzeby zmniejsza) prostokąt tak, żeby mieścił się w obszarze,
/// np. po odłączeniu monitora (D3).
pub fn clamp_rect(rect: Rect, area: Rect) -> Rect {
    let size = rect.size().min(area.size());
    let min_x = rect.min.x.clamp(area.min.x, area.max.x - size.x);
    let min_y = rect.min.y.clamp(area.min.y, area.max.y - size.y);
    Rect::from_min_size(pos2(min_x, min_y), size)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(pos2(x, y), Vec2::new(w, h))
    }

    #[test]
    fn otwieranie_i_zamykanie_okien() {
        let mut ws = Workspace::from_settings(&Settings::default());
        assert!(ws.is_open(WindowKind::NewQso) && ws.is_open(WindowKind::Log), "pierwsze uruchomienie");
        ws.close(WindowKind::Log);
        assert!(!ws.is_open(WindowKind::Log));
        ws.toggle(WindowKind::LastQso);
        ws.toggle(WindowKind::Log);
        assert_eq!(ws.open_windows().collect::<Vec<_>>(), [WindowKind::NewQso, WindowKind::Log, WindowKind::LastQso]);
        ws.toggle(WindowKind::LastQso);
        assert!(!ws.is_open(WindowKind::LastQso));
    }

    #[test]
    fn przelaczenie_trybu_zachowuje_otwarte_okna_i_rozdziela_prostokaty() {
        let mut ws = Workspace::from_settings(&Settings::default());
        assert_eq!(ws.take_main_restore(), Some(None), "start: okno główne do ustawienia");
        assert_eq!(ws.take_main_restore(), None);
        ws.open(WindowKind::LastQso);
        ws.set_rect(WindowKind::Log, r(10.0, 10.0, 400.0, 300.0));
        ws.set_main_rect(r(0.0, 0.0, 1200.0, 800.0));

        ws.switch(WindowMode::Multi);
        assert_eq!(ws.mode(), WindowMode::Multi);
        assert!(ws.is_open(WindowKind::Log) && ws.is_open(WindowKind::LastQso), "okna zostają otwarte");
        assert_eq!(ws.restore_rect(WindowKind::Log), None, "tryb wielookienkowy ma własne prostokąty");
        assert_eq!(ws.take_main_restore(), Some(None));
        ws.set_rect(WindowKind::Log, r(900.0, 100.0, 500.0, 300.0));

        ws.switch(WindowMode::Single);
        assert_eq!(ws.restore_rect(WindowKind::Log), Some(r(10.0, 10.0, 400.0, 300.0)));
        assert_eq!(ws.take_main_restore(), Some(Some(r(0.0, 0.0, 1200.0, 800.0))));
    }

    #[test]
    fn ponownie_otwarte_okno_wraca_na_ostatnie_miejsce() {
        let mut ws = Workspace::from_settings(&Settings::default());
        ws.set_rect(WindowKind::Log, r(1.0, 2.0, 300.0, 200.0));
        ws.close(WindowKind::Log);
        ws.toggle(WindowKind::Log);
        assert_eq!(ws.restore_rect(WindowKind::Log), Some(r(1.0, 2.0, 300.0, 200.0)));
    }

    #[test]
    fn zapis_i_odczyt_ukladu_z_ustawien() {
        let mut ws = Workspace::from_settings(&Settings::default());
        ws.close(WindowKind::NewQso);
        ws.set_rect(WindowKind::Log, r(5.0, 6.0, 300.0, 200.0));
        ws.switch(WindowMode::Multi);
        ws.set_rect(WindowKind::Log, r(50.0, 60.0, 300.0, 200.0));
        let mut s = Settings::default();
        ws.save_into(&mut s);
        assert_eq!(s.window_mode, WindowMode::Multi);
        assert_eq!(s.multi_layout.open, BTreeSet::from([WindowKind::Log]));
        assert_eq!(s.single_layout.rects[&WindowKind::Log], r(5.0, 6.0, 300.0, 200.0));

        let back = Workspace::from_settings(&s);
        assert_eq!(back.mode(), WindowMode::Multi);
        assert!(!back.is_open(WindowKind::NewQso));
        assert_eq!(back.restore_rect(WindowKind::Log), Some(r(50.0, 60.0, 300.0, 200.0)));
    }

    #[test]
    fn przyciecie_prostokata_do_ekranu() {
        let screen = r(0.0, 0.0, 1920.0, 1080.0);
        // Mieści się: bez zmian.
        assert_eq!(clamp_rect(r(100.0, 100.0, 400.0, 300.0), screen), r(100.0, 100.0, 400.0, 300.0));
        // Na odłączonym monitorze po prawej: wraca do krawędzi.
        assert_eq!(clamp_rect(r(2500.0, 200.0, 400.0, 300.0), screen), r(1520.0, 200.0, 400.0, 300.0));
        // Powyżej i na lewo od ekranu.
        assert_eq!(clamp_rect(r(-300.0, -50.0, 400.0, 300.0), screen), r(0.0, 0.0, 400.0, 300.0));
        // Większy niż ekran: zmniejszony do ekranu.
        assert_eq!(clamp_rect(r(10.0, 10.0, 3000.0, 2000.0), screen), screen);
    }
}
