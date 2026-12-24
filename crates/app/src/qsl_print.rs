//! Okno „Drukuj karty QSL” (add-qsl-label-printing D1, D5, D6, D8): wybór kart z kolejki, wydruk
//! i oznaczanie kart jako wysłanych. Widok jest w `qsl_print_view.rs`.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use iced::Task;
use oxilog_core::Request;
use oxilog_core::model::CardVia;
use uuid::Uuid;

use crate::app::{App, Message};
use crate::applog::Level;
use crate::qsl_labels::{Group, Key, Label, LabelFormat, LabelSettings, Qr, SheetError, labels};
use crate::settings::WindowKind;
use crate::state::Kind;

/// Źródło wpisów w Dzienniku.
pub const SOURCE: &str = "qsl";
/// Tyle program czeka na odpowiedź polecenia otwierającego PDF. Niektóre podglądy nie kończą go
/// aż do zamknięcia, więc brak odpowiedzi oznacza powodzenie.
const OPEN_WAIT: Duration = Duration::from_secs(3);

/// Karty pokazywane na liście.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ViaFilter {
    #[default]
    All,
    Only(Option<CardVia>),
}

/// Pole liczbowe okna.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
    Width,
    Height,
    Cols,
    Rows,
    Left,
    Top,
    StepX,
    StepY,
    OffsetX,
    OffsetY,
}

impl Field {
    /// Pola własnego formatu, w kolejności w oknie.
    pub const SHEET: [Field; 8] =
        [Field::Width, Field::Height, Field::Cols, Field::Rows, Field::Left, Field::Top, Field::StepX, Field::StepY];
    pub const OFFSET: [Field; 2] = [Field::OffsetX, Field::OffsetY];

    pub fn label(self) -> String {
        tr!(match self {
            Field::Width => "qsl-print-width",
            Field::Height => "qsl-print-height",
            Field::Cols => "qsl-print-cols",
            Field::Rows => "qsl-print-rows",
            Field::Left => "qsl-print-left",
            Field::Top => "qsl-print-top",
            Field::StepX => "qsl-print-step-x",
            Field::StepY => "qsl-print-step-y",
            Field::OffsetX => "qsl-print-offset-x",
            Field::OffsetY => "qsl-print-offset-y",
        })
    }

    fn get(self, s: &LabelSettings) -> String {
        let c = &s.custom;
        match self {
            Field::Width => c.width.to_string(),
            Field::Height => c.height.to_string(),
            Field::Cols => c.cols.to_string(),
            Field::Rows => c.rows.to_string(),
            Field::Left => c.left.to_string(),
            Field::Top => c.top.to_string(),
            Field::StepX => c.step_x.to_string(),
            Field::StepY => c.step_y.to_string(),
            Field::OffsetX => s.offset_x.to_string(),
            Field::OffsetY => s.offset_y.to_string(),
        }
    }

    /// Wpisuje wartość do ustawień; `false`, gdy tekst nie jest liczbą.
    fn set(self, s: &mut LabelSettings, text: &str) -> bool {
        let c = &mut s.custom;
        let slot = match self {
            Field::Cols | Field::Rows => {
                let Ok(n) = text.trim().parse() else { return false };
                *(if self == Field::Cols { &mut c.cols } else { &mut c.rows }) = n;
                return true;
            }
            Field::Width => &mut c.width,
            Field::Height => &mut c.height,
            Field::Left => &mut c.left,
            Field::Top => &mut c.top,
            Field::StepX => &mut c.step_x,
            Field::StepY => &mut c.step_y,
            Field::OffsetX => &mut s.offset_x,
            Field::OffsetY => &mut s.offset_y,
        };
        let Some(v) = text.trim().replace(',', ".").parse::<f32>().ok().filter(|v| v.is_finite()) else { return false };
        *slot = v;
        true
    }
}

/// Wydruk w toku albo czekający na odpowiedź o oznaczeniu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    number: u64,
    /// Strona próbna: bez kart i bez pytania.
    test: bool,
    /// Karty z wydruku.
    pub ids: Vec<Uuid>,
    labels: usize,
    /// Naklejki, na których nie zmieścił się kod QR.
    without_code: usize,
    pages: usize,
}

/// Otwiera plik w domyślnym programie systemu.
pub type Opener = Arc<dyn Fn(&Path) -> Result<(), String> + Send + Sync>;

/// Ostatni krok druku (D5).
#[derive(Clone)]
pub enum Printer {
    /// Systemowe okno drukowania.
    #[cfg(target_os = "macos")]
    Panel,
    /// PDF w domyślnym podglądzie.
    #[cfg_attr(all(target_os = "macos", not(test)), allow(dead_code))]
    Viewer(Opener),
}

impl Default for Printer {
    #[cfg(target_os = "macos")]
    fn default() -> Self {
        Printer::Panel
    }

    #[cfg(not(target_os = "macos"))]
    fn default() -> Self {
        Printer::Viewer(Arc::new(open_pdf))
    }
}

/// Polecenie systemu kończy się błędem, gdy nie ma programu do PDF.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn open_pdf(path: &Path) -> Result<(), String> {
    let mut child = crate::ui::browser_command(path).spawn().map_err(|e| e.to_string())?;
    let (tx, rx) = std::sync::mpsc::channel();
    // Osobny wątek czeka do końca, także po upływie `OPEN_WAIT`.
    std::thread::spawn(move || drop(tx.send(child.wait())));
    match rx.recv_timeout(OPEN_WAIT) {
        Ok(Ok(status)) if !status.success() => Err(format!("no application could open the PDF ({status})")),
        Ok(Err(e)) => Err(e.to_string()),
        _ => Ok(()),
    }
}

/// Plik PDF tej kopii programu: jedna losowa nazwa, nadpisywana przy każdym druku i usuwana przy
/// zamknięciu, bo plik zawiera dane łączności.
#[derive(Default)]
pub struct PdfFile(Option<PathBuf>);

impl PdfFile {
    pub(crate) fn path(&self) -> Option<&Path> {
        self.0.as_deref()
    }

    fn write(&mut self, data: &[u8]) -> std::io::Result<PathBuf> {
        let path = self.0.get_or_insert_with(|| std::env::temp_dir().join(format!("oxilog-qsl-{}.pdf", Uuid::now_v7())));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        // Katalog tymczasowy Linuksa jest wspólny dla użytkowników.
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        options.open(&*path)?.write_all(data)?;
        Ok(path.clone())
    }

    pub(crate) fn remove(&mut self) {
        if let Some(path) = self.0.take() {
            // Podgląd na Windows może trzymać plik; wtedy zostaje w katalogu tymczasowym.
            let _ = std::fs::remove_file(path);
        }
    }
}

#[derive(Debug, Clone)]
pub enum Action {
    Via(ViaFilter),
    /// Włącza albo wyłącza grupę z druku.
    Group(Key, bool),
    /// Pozycja listy w podglądzie i numer jej naklejki, od 0.
    Select(Key, usize),
    /// Kod QR na naklejkach.
    Code(bool),
    Format(LabelFormat),
    Field(Field, String),
    /// Pierwsza wolna naklejka, od 0.
    Start(usize),
    Print,
    TestPage,
    /// Wynik druku o tym numerze: `true` po wydruku, `false` po rezygnacji.
    Done(u64, Result<bool, String>),
    Mark,
    Keep,
}

/// Stan okna. Wybór kart i miejsce na arkuszu trwają do zamknięcia okna.
#[derive(Default)]
pub struct QslPrint {
    pub via: ViaFilter,
    excluded: BTreeSet<Key>,
    /// Pozycja w podglądzie i numer jej naklejki; bez niej pierwsza pozycja listy.
    selected: Option<(Key, usize)>,
    start: usize,
    /// Teksty pól, których nie da się przyjąć.
    rejected: BTreeMap<Field, String>,
    /// Teksty pól wpisane od otwarcia okna, żeby pole nie zmieniało zapisu w czasie pisania.
    typed: BTreeMap<Field, String>,
    printing: Option<Job>,
    /// Wydruk, o którego oznaczenie program pyta.
    pub ask: Option<Job>,
    pub marking: bool,
    pub error: Option<String>,
    /// Numer ostatniego druku: wynik wcześniejszego nie zmienia okna.
    number: u64,
    pub printer: Printer,
    pub file: PdfFile,
}

impl QslPrint {
    /// Stan nowo otwartego okna.
    pub(crate) fn reset(&mut self) {
        let Self { printer, file, number, .. } = std::mem::take(self);
        *self = Self { printer, file, number, ..Self::default() };
    }

    pub fn shows(&self, g: &Group) -> bool {
        match self.via {
            ViaFilter::All => true,
            ViaFilter::Only(via) => g.key.via() == via,
        }
    }

    pub fn is_on(&self, g: &Group) -> bool {
        !self.excluded.contains(&g.key)
    }

    pub fn busy(&self) -> bool {
        self.printing.is_some() || self.marking
    }

    pub fn text(&self, field: Field, s: &LabelSettings) -> String {
        self.rejected.get(&field).or_else(|| self.typed.get(&field)).cloned().unwrap_or_else(|| field.get(s))
    }

    pub fn is_rejected(&self, field: Field) -> bool {
        self.rejected.contains_key(&field)
    }

    fn bad_number(&self, fields: &[Field]) -> Option<String> {
        fields.iter().find(|f| self.is_rejected(**f)).map(|f| tr!("qsl-print-bad-number", field = f.label()))
    }

    /// Co jest nie tak z wymiarami arkusza.
    fn sheet_problem(&self, s: &LabelSettings) -> Option<String> {
        if s.format == LabelFormat::Custom && let Some(e) = self.bad_number(&Field::SHEET) {
            return Some(e);
        }
        let e = s.sheet().check().err()?;
        Some(tr!(match e {
            SheetError::TooSmall => "qsl-print-too-small",
            SheetError::Width => "qsl-print-too-wide",
            SheetError::Height => "qsl-print-too-high",
            SheetError::Overlap => "qsl-print-overlap",
        }))
    }

    /// Dlaczego na wybranym arkuszu nie da się drukować.
    pub fn problem(&self, s: &LabelSettings) -> Option<String> {
        self.sheet_problem(s).or_else(|| self.bad_number(&Field::OFFSET)).or_else(|| (!s.offset_ok()).then(|| tr!("qsl-print-bad-offset")))
    }

    /// Pierwsza wolna naklejka; po zmianie formatu na mniejszy znowu pierwsza.
    pub fn start(&self, s: &LabelSettings) -> usize {
        if self.start < s.sheet().count() { self.start } else { 0 }
    }

    /// Otwarcie zapisanego pliku i wiadomość z wynikiem.
    pub(crate) fn opening(&self, opener: Opener) -> impl Future<Output = Message> + Send + use<> {
        let (number, path) = (self.number, self.file.path().map(Path::to_owned));
        async move {
            let opened = tokio::task::spawn_blocking(move || opener(&path.ok_or("no file")?)).await;
            let result = opened.unwrap_or_else(|e| Err(e.to_string())).map(|()| true);
            Message::QslPrint(Action::Done(number, result))
        }
    }
}

/// Naklejki, które mimo włączonego kodu QR mają same teksty.
pub fn without_code(labels: &[Label]) -> usize {
    labels.iter().filter(|l| l.qr == Qr::TooBig).count()
}

fn journal((level, text): (Level, String)) {
    crate::applog::add(level, SOURCE, text);
}

/// Wpis o wyniku druku (D8), bez ścieżki pliku i bez znaków.
fn entry(job: &Job, sent: &str, result: &Result<bool, String>) -> (Level, String) {
    let Job { number: _, test, ids, labels, without_code: _, pages } = job;
    match result {
        Ok(true) if *test => (Level::Debug, format!("QSL labels: test page: {sent}")),
        Ok(true) => (Level::Info, format!("QSL labels: {sent}: labels={labels}, qsos={}, pages={pages}", ids.len())),
        Ok(false) => (Level::Debug, "QSL labels: printing cancelled".into()),
        Err(e) => (Level::Error, format!("QSL labels: printing failed: {e}")),
    }
}

impl App {
    /// Grupy kart zaznaczone do druku, w kolejności druku.
    pub(crate) fn chosen_cards(&self) -> Vec<&Group> {
        let groups = self.core.log.as_ref().and_then(|l| l.cards.as_deref()).unwrap_or_default();
        groups.iter().filter(|g| self.qsl.shows(g) && self.qsl.is_on(g)).collect()
    }

    /// Pozycja listy pokazana w podglądzie: zaznaczona, a gdy nie ma jej na liście, pierwsza.
    pub(crate) fn selected_card(&self) -> Option<&Group> {
        let groups = self.core.log.as_ref().and_then(|l| l.cards.as_deref()).unwrap_or_default();
        let mut shown = groups.iter().filter(|g| self.qsl.shows(g));
        let selected = self.qsl.selected.as_ref().and_then(|(key, _)| shown.clone().find(|g| g.key == *key));
        selected.or_else(|| shown.next())
    }

    /// Naklejka w podglądzie, jej numer od 0 i liczba naklejek pozycji.
    pub(crate) fn preview(&self) -> Option<(Label<'_>, usize, usize)> {
        let s = &self.settings.labels;
        if self.qsl.sheet_problem(s).is_some() {
            return None;
        }
        let group = self.selected_card()?;
        let mut labels = labels([group], s);
        let count = labels.len();
        let at = self.qsl.selected.as_ref().filter(|(key, _)| *key == group.key).map_or(0, |(_, at)| *at);
        // Po zmianie arkusza albo kodu QR naklejek może być mniej.
        let at = at.min(count.checked_sub(1)?);
        Some((labels.swap_remove(at), at, count))
    }

    pub(crate) fn qsl_print_action(&mut self, action: Action) -> Task<Message> {
        match action {
            Action::Via(via) => self.qsl.via = via,
            Action::Group(key, on) => {
                if on {
                    self.qsl.excluded.remove(&key);
                } else {
                    self.qsl.excluded.insert(key);
                }
            }
            Action::Select(key, at) => self.qsl.selected = Some((key, at)),
            Action::Code(on) => self.settings.labels.qr = on,
            Action::Format(format) => self.settings.labels.format = format,
            Action::Field(field, text) => {
                if field.set(&mut self.settings.labels, &text) {
                    self.qsl.rejected.remove(&field);
                    self.qsl.typed.insert(field, text);
                } else {
                    self.qsl.rejected.insert(field, text);
                }
            }
            Action::Start(n) => self.qsl.start = n,
            Action::Print => return self.print_labels(false),
            Action::TestPage => return self.print_labels(true),
            Action::Done(number, result) => self.printed(number, result),
            Action::Mark => {
                if let Some(job) = self.qsl.ask.as_ref().filter(|_| !self.qsl.busy()) {
                    let request = Request::MarkCardsSent { ids: job.ids.clone(), date: oxilog_core::time::today_adif() };
                    self.qsl.marking = true;
                    self.qsl.error = None;
                    self.core.send(request, Kind::CardsMarked);
                }
            }
            Action::Keep => self.qsl.ask = None,
        }
        Task::none()
    }

    fn print_labels(&mut self, test: bool) -> Task<Message> {
        let Some(window) = self.os_window(WindowKind::QslPrint) else { return Task::none() };
        let s = &self.settings.labels;
        if self.qsl.busy() || self.qsl.problem(s).is_some() {
            return Task::none();
        }
        let (sheet, offset, start) = (s.sheet(), (s.offset_x, s.offset_y), self.qsl.start(s));
        let number = self.qsl.number + 1;
        let (job, pdf) = if test {
            (Job { number, test, ids: Vec::new(), labels: 0, without_code: 0, pages: 1 }, crate::qsl_pdf::test_page(&sheet, offset))
        } else {
            let labels = labels(self.chosen_cards(), s);
            if labels.is_empty() {
                return Task::none();
            }
            let ids = labels.iter().flat_map(|l| l.contacts).map(|c| c.id).collect();
            let job = Job { number, test, ids, labels: labels.len(), without_code: without_code(&labels), pages: sheet.pages(start, labels.len()) };
            (job, crate::qsl_pdf::labels(&sheet, offset, start, &labels))
        };
        self.qsl.number = number;
        self.qsl.printing = Some(job);
        self.qsl.ask = None;
        self.qsl.error = None;
        let pdf = match pdf {
            Ok(pdf) => pdf,
            Err(e) => {
                self.printed(number, Err(e));
                return Task::none();
            }
        };
        match self.qsl.printer.clone() {
            #[cfg(target_os = "macos")]
            Printer::Panel => {
                let (tx, rx) = iced::futures::channel::oneshot::channel();
                let mut rx = Some(rx);
                let done = move |result| Message::QslPrint(Action::Done(number, result));
                iced::window::run(window, move |w| {
                    crate::qsl_panel_macos::show(w, &pdf, move |outcome| {
                        let _ = tx.send(outcome);
                    })
                })
                .then(move |shown| match (shown, rx.take()) {
                    // Okno zamknięte bez odpowiedzi liczy się jak rezygnacja.
                    (Ok(()), Some(rx)) => Task::perform(rx, move |r| done(r.unwrap_or(Ok(false)))),
                    (Err(e), _) => Task::done(done(Err(e))),
                    (Ok(()), None) => Task::none(),
                })
            }
            Printer::Viewer(opener) => {
                let _ = window;
                match self.qsl.file.write(&pdf) {
                    Ok(_) => Task::perform(self.qsl.opening(opener), |m| m),
                    Err(e) => {
                        self.printed(number, Err(e.to_string()));
                        Task::none()
                    }
                }
            }
        }
    }

    fn printed(&mut self, number: u64, result: Result<bool, String>) {
        let Some(job) = self.qsl.printing.take_if(|job| job.number == number) else { return };
        let sent = match self.qsl.printer {
            #[cfg(target_os = "macos")]
            Printer::Panel => "sent to printer",
            Printer::Viewer(_) => "PDF opened",
        };
        journal(entry(&job, sent, &result));
        if result == Ok(true) && job.without_code > 0 {
            journal((Level::Warn, format!("QSL labels: QR code does not fit: labels={}", job.without_code)));
        }
        match result {
            Ok(true) if !job.test => self.qsl.ask = Some(job),
            Ok(_) => {}
            Err(e) => self.qsl.error = Some(tr!("qsl-print-failed", error = e)),
        }
    }

    /// Wynik oznaczenia kart: liczba QSO albo błąd dla Dziennika i dla okna.
    pub(crate) fn cards_marked(&mut self, result: Result<u64, (String, String)>) {
        self.qsl.marking = false;
        match result {
            Ok(n) => {
                journal((Level::Info, format!("QSL labels: marked as sent: qsos={n}")));
                self.qsl.ask = None;
            }
            Err((log, shown)) => {
                journal((Level::Error, format!("QSL labels: marking as sent failed: {log}")));
                self.qsl.error = Some(tr!("qsl-print-mark-failed", error = shown));
            }
        }
    }

    /// Po każdej zmianie stanu: karty wczytane od nowa po zmianie QSO, a zamknięte okno albo inny
    /// log kończy wybór i pytanie o oznaczenie.
    pub(crate) fn sync_qsl_print(&mut self, opened: bool) {
        let shown = self.ws.is_open(WindowKind::QslPrint) && self.core.log.is_some();
        if !shown || opened {
            self.qsl.reset();
        }
        if let Some(log) = self.core.log.as_mut().filter(|log| shown && log.cards_stale) {
            log.cards_stale = false;
            let id = log.info.log_id;
            self.core.send(Request::QueuedCards, Kind::QueuedCards(id));
        }
        // Grupa, która zniknęła z kolejki, wraca do niej zaznaczona.
        if let Some(groups) = self.core.log.as_ref().and_then(|l| l.cards.as_ref())
            && !self.qsl.excluded.is_empty()
        {
            self.qsl.excluded.retain(|key| groups.iter().any(|g| g.key == *key));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wszystkie rodzaje wpisów o druku.
    #[test]
    fn wpisy_o_druku() {
        let job = |test| Job { number: 1, test, ids: vec![Uuid::nil(); 24], labels: 18, without_code: 0, pages: 1 };
        let failed = Err("exit status: 3".to_owned());
        for (test, sent, result, expected) in [
            (false, "sent to printer", Ok(true), (Level::Info, "QSL labels: sent to printer: labels=18, qsos=24, pages=1")),
            (false, "PDF opened", Ok(true), (Level::Info, "QSL labels: PDF opened: labels=18, qsos=24, pages=1")),
            (true, "PDF opened", Ok(true), (Level::Debug, "QSL labels: test page: PDF opened")),
            (false, "sent to printer", Ok(false), (Level::Debug, "QSL labels: printing cancelled")),
            (true, "PDF opened", failed, (Level::Error, "QSL labels: printing failed: exit status: 3")),
        ] {
            let (level, text) = entry(&job(test), sent, &result);
            assert_eq!((level, text.as_str()), expected);
        }
    }

    /// Prawdziwe polecenie systemu z plikiem, którego nie ma: błąd zamiast „otwarto”.
    #[cfg(target_os = "macos")]
    #[test]
    fn nieudane_otwarcie_pliku() {
        assert!(open_pdf(Path::new("/nie/ma/takiego/pliku.pdf")).is_err());
    }
}
