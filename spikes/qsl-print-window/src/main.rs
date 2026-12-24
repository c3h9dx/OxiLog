//! Spike: okno drukowania podpięte do okna iced. Licznik rośnie co 100 ms; dziennik na stdout
//! pokazuje, czy rośnie też przy otwartym oknie drukowania i czy wynik dociera do programu.
//!
//! `cargo run -- PLIK.pdf [--auto]`: z `--auto` próba sama zamyka okno drukowania rezygnacją.
//! Zgody nie da się tak sprawdzić: `endSheet` ze zgodą drukuje na domyślnej drukarce, nawet gdy
//! `NSPrintInfo` ma zapis do pliku.

#[cfg(target_os = "macos")]
mod panel;

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() -> iced::Result {
    app::run()
}

#[cfg(target_os = "macos")]
mod app {
    use std::time::{Duration, Instant};

    use iced::widget::{button, column, text};
    use iced::{Element, Subscription, Task, window};

    use crate::panel;

    #[derive(Debug, Clone)]
    enum Message {
        Opened,
        Tick,
        Print,
        Shown(Result<(), String>),
        Done(bool),
    }

    struct App {
        id: window::Id,
        start: Instant,
        ticks: u32,
        pdf: Vec<u8>,
        /// Samoczynna rezygnacja.
        auto: bool,
        open_since: Option<(Instant, u32)>,
        closing: bool,
        last: String,
    }

    pub fn run() -> iced::Result {
        iced::daemon(boot, update, view).subscription(|_: &App| ticks()).title("Druk").run()
    }

    fn ticks() -> Subscription<Message> {
        iced::time::every(Duration::from_millis(100)).map(|_| Message::Tick)
    }

    fn boot() -> (App, Task<Message>) {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let pdf = std::fs::read(&args[0]).expect("PDF");
        let auto = args.get(1).is_some_and(|a| a == "--auto");
        let (id, open) = window::open(window::Settings { size: iced::Size::new(900.0, 700.0), ..Default::default() });
        let app = App { id, start: Instant::now(), ticks: 0, pdf, auto, open_since: None, closing: false, last: "-".into() };
        (app, open.map(|_| Message::Opened))
    }

    fn update(app: &mut App, message: Message) -> Task<Message> {
        if !matches!(message, Message::Tick) {
            println!("{:>6} ms, licznik {}: {message:?}", app.start.elapsed().as_millis(), app.ticks);
        }
        match message {
            Message::Opened if app.auto => return Task::done(Message::Print),
            Message::Opened => {}
            Message::Tick => {
                app.ticks += 1;
                if app.auto
                    && !app.closing
                    && app.open_since.is_some_and(|(t, _)| t.elapsed() > Duration::from_secs(5))
                {
                    app.closing = true;
                    println!("       zamykam okno drukowania");
                    return window::run(app.id, panel::cancel).discard();
                }
            }
            Message::Print => {
                app.open_since = Some((Instant::now(), app.ticks));
                app.closing = false;
                let pdf = app.pdf.clone();
                // Wynik przychodzi po zamknięciu okna, więc osobnym kanałem.
                let (tx, rx) = iced::futures::channel::oneshot::channel();
                let show = window::run(app.id, move |w| {
                    let t = Instant::now();
                    let shown = panel::show(w, &pdf, move |ok| {
                        let _ = tx.send(ok);
                    });
                    println!("       pokazanie okna trwało {} ms", t.elapsed().as_millis());
                    shown
                });
                return Task::batch([show.map(Message::Shown), Task::perform(rx, |r| Message::Done(r.unwrap_or(false)))]);
            }
            Message::Shown(_) => {}
            Message::Done(ok) => {
                if let Some((since, ticks)) = app.open_since.take() {
                    println!("       okno otwarte {} ms, licznik wzrósł o {}", since.elapsed().as_millis(), app.ticks - ticks);
                }
                app.last = if ok { "wydrukowano" } else { "rezygnacja" }.into();
                if app.auto {
                    return iced::exit();
                }
            }
        }
        Task::none()
    }

    fn view(app: &App, _: window::Id) -> Element<'_, Message> {
        column![text(format!("Licznik: {}", app.ticks)).size(40), text(format!("Wynik: {}", app.last)), button("Drukuj…").on_press(Message::Print)]
            .spacing(20)
            .padding(30)
            .into()
    }
}
