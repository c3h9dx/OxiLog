//! Stan okien programu niezależny od trybu wyświetlania (design.md D1, D3 zmiany `add-workspace`).
//!
//! Ten moduł nie rysuje niczego: pamięta, które okna są otwarte, układ ramek trybu
//! jednookienkowego i prostokąty okien systemowych trybu wielookienkowego.

use std::collections::{BTreeMap, BTreeSet};

use crate::dock::Dock;
use crate::geom::{Rect, Vec2, pos2, vec2};

use crate::settings::{Layout, Settings, WindowKind, WindowMode, WorkMode};

impl WindowKind {
    /// Okna dostępne z menu okien, w kolejności menu.
    pub const MENU: [WindowKind; 9] = [
        WindowKind::NewQso,
        WindowKind::Log,
        WindowKind::LastQso,
        WindowKind::Map,
        WindowKind::Cluster,
        WindowKind::BandMap,
        WindowKind::Dxcc,
        WindowKind::Dxpeditions,
        WindowKind::Contest,
    ];


    /// Klucz tłumaczenia tytułu okna.
    pub fn title_key(self) -> &'static str {
        match self {
            WindowKind::NewQso => "window-new-qso",
            WindowKind::Log => "window-log",
            WindowKind::LastQso => "window-last-qso",
            WindowKind::Map => "window-map",
            WindowKind::Cluster => "window-cluster",
            WindowKind::BandMap => "window-band-map",
            WindowKind::Dxcc => "window-dxcc",
            WindowKind::Dxpeditions => "window-dxpeditions",
            WindowKind::Contest => "window-contest",
            WindowKind::Settings => "settings-title",
            WindowKind::EditQso => "window-edit-qso",
            WindowKind::AppLog => "window-app-log",
            WindowKind::Awards => "window-awards",
            WindowKind::AwardContacts => "window-award-contacts",
            WindowKind::About => "menu-about",
            WindowKind::Help => "window-help",
            WindowKind::Changelog => "window-changelog",
            WindowKind::QslPrint => "window-qsl-print",
            WindowKind::Update => "window-update",
        }
    }

    /// Okno robocze, w trybie jednookienkowym ramka (pozostałe są oknami dialogowymi).
    pub fn is_frame(self) -> bool {
        Self::MENU.contains(&self)
    }

    /// Okno pokazuje dane logu, więc bez otwartego logu nie jest rysowane.
    pub fn needs_log(self) -> bool {
        !matches!(self, WindowKind::Settings | WindowKind::AppLog | WindowKind::About | WindowKind::Help | WindowKind::Changelog | WindowKind::Update)
    }

    /// Okno należy do układu trybu pracy (work-mode-layouts D4); Ustawienia, Edycja QSO
    /// i okna zawsze osobne zachowują stan przy zmianie trybu pracy.
    pub fn in_work_layout(self) -> bool {
        !matches!(self, WindowKind::Settings | WindowKind::EditQso) && !self.own_window()
    }

    /// Okno zawsze osobne, także w trybie jednookienkowym (Dziennik, add-app-log D6;
    /// Dyplomy, add-awards D6; Pomoc i Lista zmian, add-help-documents D2; Drukuj karty QSL,
    /// add-qsl-label-printing D1).
    pub fn own_window(self) -> bool {
        matches!(self, WindowKind::AppLog | WindowKind::Awards | WindowKind::AwardContacts | WindowKind::About | WindowKind::Help | WindowKind::Changelog | WindowKind::QslPrint | WindowKind::Update)
    }

    /// Rozmiar okna, gdy nie ma zapisanego prostokąta.
    pub fn default_size(self) -> Vec2 {
        match self {
            WindowKind::NewQso => vec2(760.0, 150.0),
            WindowKind::Log | WindowKind::AwardContacts => vec2(900.0, 420.0),
            WindowKind::LastQso => vec2(700.0, 200.0),
            WindowKind::Map => vec2(720.0, 440.0),
            WindowKind::Cluster => vec2(820.0, 400.0),
            WindowKind::BandMap => vec2(260.0, 560.0),
            WindowKind::Dxcc => vec2(340.0, 520.0),
            WindowKind::Dxpeditions => vec2(520.0, 420.0),
            WindowKind::Contest => vec2(420.0, 480.0),
            WindowKind::Settings => vec2(620.0, 560.0),
            WindowKind::EditQso => vec2(480.0, 520.0),
            WindowKind::AppLog => vec2(720.0, 420.0),
            WindowKind::Awards => vec2(1240.0, 640.0),
            WindowKind::About => vec2(500.0, 400.0),
            WindowKind::QslPrint => vec2(1020.0, 760.0),
            WindowKind::Help | WindowKind::Changelog => vec2(760.0, 640.0),
            WindowKind::Update => vec2(560.0, 420.0),
        }
    }
}

impl WindowMode {
    /// Domyślny rozmiar okna głównego: cały pulpit roboczy albo małe okno New QSO (D3).
    pub fn default_main_size(self) -> Vec2 {
        match self {
            WindowMode::Single => vec2(1280.0, 800.0),
            WindowMode::Multi => vec2(880.0, 230.0),
        }
    }
}

/// Pierwszy układ ramek trybu Contest: kopia układu Standard z miejscem na formularz zawodów.
fn first_contest(standard: &Layout) -> Layout {
    Layout { dock: standard.dock.clone().for_contest(), ..standard.clone() }
}

/// Okna programu i ich układ w obu trybach.
#[derive(Debug, Clone, PartialEq)]
pub struct Workspace {
    mode: WindowMode,
    open: BTreeSet<WindowKind>,
    /// Układy bieżącego trybu pracy.
    single: Layout,
    multi: Layout,
    /// Tryb pracy, którego układy są w `single` i `multi` (work-mode-layouts D2).
    work: WorkMode,
    /// Układy drugiego trybu pracy; brak to układ jeszcze niezapisany.
    other_single: Option<Layout>,
    other_multi: Option<Layout>,
    /// Prostokąty do odtworzenia w bieżącym trybie, zamrożone przy starcie i przełączeniu,
    /// żeby nie przesuwać okna, które użytkownik właśnie przeciąga.
    restore: BTreeMap<WindowKind, Rect>,
    /// Okno główne czeka na ustawienie położenia i rozmiaru dla bieżącego trybu.
    main_pending: bool,
}

impl Workspace {
    pub fn from_settings(s: &Settings) -> Self {
        let (single, multi, other_single, other_multi) = match s.work_mode {
            WorkMode::Standard => {
                (s.single_layout.clone(), s.multi_layout.clone(), s.contest_single_layout.clone(), s.contest_multi_layout.clone())
            }
            // Brak układu Contest: kopia układu Standard (work-mode-layouts, „Pierwszy układ trybu Contest”).
            WorkMode::Contest => (
                s.contest_single_layout.clone().unwrap_or_else(|| first_contest(&s.single_layout)),
                s.contest_multi_layout.clone().unwrap_or_else(|| s.multi_layout.clone()),
                Some(s.single_layout.clone()),
                Some(s.multi_layout.clone()),
            ),
        };
        let open = match s.window_mode {
            WindowMode::Single => single.open.clone(),
            WindowMode::Multi => multi.open.clone(),
        };
        let mut ws = Self {
            mode: s.window_mode,
            open,
            single,
            multi,
            work: s.work_mode,
            other_single,
            other_multi,
            restore: BTreeMap::new(),
            main_pending: true,
        };
        if ws.open.is_empty() && s.single_layout == Layout::default() && s.multi_layout == Layout::default() {
            // Pierwsze uruchomienie: okna robocze z układu domyślnego otwarte.
            ws.open.extend(Dock::default().panes());
        }
        ws.restore = ws.layout().rects.clone();
        if ws.mode == WindowMode::Single {
            ws.sync_dock();
        }
        ws
    }

    /// Ramki: okna robocze otwarte w trybie jednookienkowym (Ustawienia i Edycja QSO są
    /// oknami dialogowymi, D3).
    fn frames(&self) -> Vec<WindowKind> {
        self.open.iter().copied().filter(|k| k.is_frame()).collect()
    }

    /// Dopasowuje drzewo ramek do listy otwartych okien.
    fn sync_dock(&mut self) {
        let frames = self.frames();
        self.single.dock.sync(&frames);
    }

    /// Układ ramek trybu jednookienkowego.
    pub fn dock(&self) -> &Dock {
        &self.single.dock
    }

    pub fn dock_mut(&mut self) -> &mut Dock {
        &mut self.single.dock
    }

    /// Zapisuje układ okien w ustawieniach.
    pub fn save_into(&self, s: &mut Settings) {
        let mut ws = self.clone();
        ws.layout_mut().open = self.open.clone();
        // Podmiot nie jest zapisywany, więc po starcie okno nie miałoby czego pokazać.
        let others = ws.other_single.iter_mut().chain(&mut ws.other_multi);
        for layout in others.chain([&mut ws.single, &mut ws.multi]) {
            layout.open.remove(&WindowKind::AwardContacts);
            // Program sprawdza aktualizacje tylko na polecenie, więc nie otwiera tego okna sam.
            layout.open.remove(&WindowKind::Update);
        }
        s.window_mode = ws.mode;
        match ws.work {
            WorkMode::Standard => {
                s.single_layout = ws.single;
                s.multi_layout = ws.multi;
                s.contest_single_layout = ws.other_single;
                s.contest_multi_layout = ws.other_multi;
            }
            WorkMode::Contest => {
                s.contest_single_layout = Some(ws.single);
                s.contest_multi_layout = Some(ws.multi);
                if let Some(l) = ws.other_single {
                    s.single_layout = l;
                }
                if let Some(l) = ws.other_multi {
                    s.multi_layout = l;
                }
            }
        }
    }

    pub fn work_mode(&self) -> WorkMode {
        self.work
    }

    /// Przełącza układy na tryb pracy `work` (work-mode-layouts D2, D4, D5): otwarte okna
    /// robocze, ramki i prostokąty pochodzą z układu tego trybu (brak układu: kopia
    /// bieżącego), a Ustawienia, Edycja QSO i Dziennik zachowują stan otwarcia.
    pub fn set_work_mode(&mut self, work: WorkMode) {
        if work == self.work {
            return;
        }
        let kept: Vec<WindowKind> = self.open.iter().copied().filter(|k| !k.in_work_layout()).collect();
        self.layout_mut().open = self.open.clone();
        let (single, multi) = (self.single.clone(), self.multi.clone());
        self.single = self.other_single.take().unwrap_or_else(|| if work == WorkMode::Contest { first_contest(&single) } else { single.clone() });
        self.multi = self.other_multi.take().unwrap_or_else(|| multi.clone());
        self.other_single = Some(single);
        self.other_multi = Some(multi);
        self.work = work;
        self.open = self.layout().open.iter().copied().filter(|k| k.in_work_layout()).chain(kept).collect();
        self.restore = self.layout().rects.clone();
        self.main_pending = true;
        if self.mode == WindowMode::Single {
            self.sync_dock();
        }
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
            if self.mode == WindowMode::Single && kind.is_frame() {
                self.single.dock.open(kind);
            }
        }
    }

    /// Ponownie otwarte okno wraca tam, gdzie było ostatnio, a nie do położenia ze startu.
    fn refresh_restore(&mut self, kind: WindowKind) {
        if let Some(rect) = self.layout().rects.get(&kind).copied() {
            self.restore.insert(kind, rect);
        }
    }

    pub fn close(&mut self, kind: WindowKind) {
        if self.open.remove(&kind) && self.mode == WindowMode::Single && kind.is_frame() {
            self.single.dock.close(kind);
        }
    }

    pub fn toggle(&mut self, kind: WindowKind) {
        if self.is_open(kind) {
            self.close(kind);
        } else {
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
        if mode == WindowMode::Single {
            self.sync_dock();
        }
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
        Rect::from_min_size(pos2(x, y), vec2(w, h))
    }

    #[test]
    fn otwieranie_i_zamykanie_okien() {
        let mut ws = Workspace::from_settings(&Settings::default());
        assert!(ws.is_open(WindowKind::NewQso) && ws.is_open(WindowKind::Log), "pierwsze uruchomienie");
        ws.close(WindowKind::LastQso);
        ws.close(WindowKind::Map);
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
        for k in [WindowKind::NewQso, WindowKind::LastQso, WindowKind::Map] {
            ws.close(k);
        }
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
    fn ramki_podazaja_za_otwartymi_oknami() {
        let mut ws = Workspace::from_settings(&Settings::default());
        assert_eq!(ws.dock().panes(), Dock::default().panes(), "pierwsze uruchomienie: układ domyślny");
        ws.close(WindowKind::Map);
        ws.open(WindowKind::Settings);
        assert!(!ws.dock().contains(WindowKind::Map));
        assert!(!ws.dock().contains(WindowKind::Settings), "Ustawienia nie są ramką");
        // W trybie wielookienkowym drzewo się nie zmienia, a po powrocie dopasowuje do okien.
        ws.switch(WindowMode::Multi);
        ws.open(WindowKind::Map);
        ws.close(WindowKind::LastQso);
        ws.switch(WindowMode::Single);
        assert!(ws.dock().contains(WindowKind::Map) && !ws.dock().contains(WindowKind::LastQso));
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

    #[test]
    fn przelaczenie_z_menu_zamyka_i_otwiera_ramke() {
        let mut ws = Workspace::from_settings(&Settings::default());
        assert!(ws.dock().contains(WindowKind::LastQso));
        ws.toggle(WindowKind::LastQso);
        assert!(!ws.is_open(WindowKind::LastQso));
        assert!(!ws.dock().contains(WindowKind::LastQso));
        ws.toggle(WindowKind::LastQso);
        assert!(ws.dock().contains(WindowKind::LastQso));
    }

    /// Okno DX-pedition: ramka z menu Okno po DXCC, odtwarzana z ustawień w obu trybach okien.
    #[test]
    fn okno_dxpedition_z_menu_i_z_ustawien() {
        let kind = WindowKind::Dxpeditions;
        let at = WindowKind::MENU.iter().position(|k| *k == kind).unwrap();
        assert_eq!(WindowKind::MENU[at - 1], WindowKind::Dxcc);
        assert!(kind.is_frame() && kind.needs_log() && kind.in_work_layout() && !kind.own_window());
        for mode in [WindowMode::Single, WindowMode::Multi] {
            let mut ws = Workspace::from_settings(&Settings { window_mode: mode, ..Settings::default() });
            assert!(!ws.is_open(kind), "zamknięte przy pierwszym uruchomieniu");
            ws.toggle(kind);
            assert!(ws.is_open(kind));
            ws.set_rect(kind, r(30.0, 40.0, 520.0, 420.0));
            let mut s = Settings::default();
            ws.save_into(&mut s);
            let s: Settings = ron::from_str(&ron::to_string(&s).unwrap()).unwrap();
            let mut back = Workspace::from_settings(&s);
            assert!(back.is_open(kind), "{mode:?}");
            assert_eq!(back.restore_rect(kind), Some(r(30.0, 40.0, 520.0, 420.0)));
            assert_eq!(back.dock().contains(kind), mode == WindowMode::Single);
            back.toggle(kind);
            assert!(!back.is_open(kind) && !back.dock().contains(kind));
        }
    }

    #[test]
    fn osobne_uklady_trybu_pracy() {
        for mode in [WindowMode::Single, WindowMode::Multi] {
            let mut s = Settings { window_mode: mode, ..Settings::default() };
            let mut ws = Workspace::from_settings(&s);
            ws.open(WindowKind::Map);
            ws.open(WindowKind::AppLog);
            ws.set_rect(WindowKind::Log, r(10.0, 10.0, 400.0, 300.0));
            ws.set_main_rect(r(0.0, 0.0, 1200.0, 800.0));
            let standard: Vec<_> = ws.open_windows().collect();
            let _ = ws.take_main_restore();

            // Pierwsze wejście w Contest: kopia układu Standard.
            ws.set_work_mode(WorkMode::Contest);
            assert_eq!(ws.work_mode(), WorkMode::Contest);
            assert_eq!(ws.open_windows().collect::<Vec<_>>(), standard, "{mode:?}");
            assert_eq!(ws.restore_rect(WindowKind::Log), Some(r(10.0, 10.0, 400.0, 300.0)));
            assert_eq!(ws.take_main_restore(), Some(Some(r(0.0, 0.0, 1200.0, 800.0))));
            // Zmiany w Contest nie dotykają układu Standard.
            ws.close(WindowKind::Map);
            ws.close(WindowKind::Log);
            ws.open(WindowKind::Contest);
            ws.open(WindowKind::BandMap);
            ws.set_rect(WindowKind::BandMap, r(1300.0, 0.0, 260.0, 560.0));
            ws.close(WindowKind::AppLog);

            ws.set_work_mode(WorkMode::Standard);
            assert!(ws.is_open(WindowKind::Map) && ws.is_open(WindowKind::Log), "{mode:?}");
            assert!(!ws.is_open(WindowKind::Contest) && !ws.is_open(WindowKind::BandMap));
            assert!(!ws.is_open(WindowKind::AppLog), "Dziennik zachowuje stan z chwili przełączenia");
            if mode == WindowMode::Single {
                assert!(ws.dock().contains(WindowKind::Map) && !ws.dock().contains(WindowKind::Contest));
            }
            ws.open(WindowKind::Settings);

            ws.set_work_mode(WorkMode::Contest);
            assert!(ws.is_open(WindowKind::Contest) && !ws.is_open(WindowKind::Map));
            assert!(ws.is_open(WindowKind::Settings), "Ustawienia zostają otwarte");
            assert_eq!(ws.restore_rect(WindowKind::BandMap), Some(r(1300.0, 0.0, 260.0, 560.0)));

            // Zapis i odczyt: cztery układy, start w trybie Contest.
            ws.save_into(&mut s);
            s.work_mode = WorkMode::Contest;
            let text = ron::to_string(&s).unwrap();
            let back: Settings = ron::from_str(&text).unwrap();
            assert!(back.layout(mode).open.contains(&WindowKind::Map), "układ Standard w starych polach");
            let ws = Workspace::from_settings(&back);
            assert!(ws.is_open(WindowKind::Contest) && !ws.is_open(WindowKind::Map));
            let mut std_back = back.clone();
            std_back.work_mode = WorkMode::Standard;
            let ws = Workspace::from_settings(&std_back);
            assert!(ws.is_open(WindowKind::Map) && !ws.is_open(WindowKind::Contest));
        }
        // Stary plik bez układów Contest.
        let old: Settings = ron::from_str("(work_mode: Contest)").unwrap();
        assert_eq!((old.contest_single_layout.clone(), old.contest_multi_layout.clone()), (None, None));
        let ws = Workspace::from_settings(&old);
        assert_eq!(ws.work_mode(), WorkMode::Contest);
        assert!(ws.is_open(WindowKind::Log), "kopia układu Standard (domyślnego)");
    }
}
