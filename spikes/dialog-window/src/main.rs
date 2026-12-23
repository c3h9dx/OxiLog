//! Okno systemowe dopasowane do treści okna dialogowego (add-dialog-window 1.1).
//! `cargo run -- auto` sam przechodzi przez etapy i wypisuje czasy; bez argumentu działają przyciski.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use iced::widget::{Space, button, column, container, row, scrollable, sensor, text, text_editor};
use iced::{Element, Event, Fill, Point, Size, Subscription, Task, event, window};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Stage {
    Choose,
    Running,
    Done,
    Problems,
}

#[derive(Debug, Clone)]
enum Message {
    Show(Option<Stage>),
    Measured(Stage, Size),
    PickStay,
    PickClose { parent: bool },
    Picked(Option<String>),
    Editor(text_editor::Action),
    Event(window::Id, Event),
    None,
}

struct App {
    main: window::Id,
    main_pos: Point,
    dialog: Option<window::Id>,
    stage: Option<Stage>,
    /// Ostatnie zmierzone wysokości.
    known: HashMap<Stage, f32>,
    content: text_editor::Content,
    start: Instant,
}

const WIDTH: f32 = 480.0;
const PROBLEMS: Size = Size::new(760.0, 560.0);

impl App {
    fn new() -> (Self, Task<Message>) {
        let (main, open) = window::open(window::Settings { size: Size::new(880.0, 230.0), exit_on_close_request: false, ..Default::default() });
        let app = Self {
            main,
            main_pos: Point::ORIGIN,
            dialog: None,
            stage: None,
            known: HashMap::new(),
            content: text_editor::Content::with_text(&"<CALL:6>DL1ABC <MODE:2>CW <EOR>\n".repeat(100)),
            start: Instant::now(),
        };
        let mut tasks = vec![open.discard()];
        if std::env::args().any(|a| a == "auto") {
            use Stage::*;
            for (i, s) in [Some(Choose), Some(Running), Some(Done), Some(Problems), Some(Done), None, Some(Choose), None].into_iter().enumerate() {
                let at = Duration::from_millis(2000 + 1500 * i as u64);
                tasks.push(Task::perform(tokio::time::sleep(at), move |()| Message::Show(s)));
            }
        }
        (app, Task::batch(tasks))
    }

    fn log(&self, s: impl std::fmt::Display) {
        println!("{:>8.1} ms  {s}", self.start.elapsed().as_secs_f64() * 1000.0);
    }

    fn size(&self, s: Stage) -> Size {
        if s == Stage::Problems { PROBLEMS } else { Size::new(WIDTH, self.known.get(&s).copied().unwrap_or(200.0)) }
    }

    fn show(&mut self, stage: Option<Stage>) -> Task<Message> {
        self.log(format!("--- {stage:?}"));
        self.stage = stage;
        match (stage, self.dialog) {
            (None, Some(id)) => {
                self.dialog = None;
                window::close(id)
            }
            (None, None) => Task::none(),
            (Some(s), Some(id)) => Task::batch([window::set_resizable(id, s == Stage::Problems), window::resize(id, self.size(s))]),
            (Some(s), None) => {
                let size = self.size(s);
                let (id, open) = window::open(window::Settings {
                    size,
                    position: window::Position::Specific(Point::new(self.main_pos.x + (880.0 - size.width) / 2.0, self.main_pos.y)),
                    resizable: s == Stage::Problems,
                    minimizable: false,
                    exit_on_close_request: false,
                    ..Default::default()
                });
                self.dialog = Some(id);
                open.discard()
            }
        }
    }

    fn pick(&self, parent: Option<window::Id>) -> Task<Message> {
        let done = |h: Option<rfd::FileHandle>| Message::Picked(h.map(|h| h.path().display().to_string()));
        match parent {
            Some(id) => window::run(id, |w| rfd::AsyncFileDialog::new().set_parent(&w).pick_file()).then(move |f| Task::perform(f, done)),
            None => Task::perform(rfd::AsyncFileDialog::new().pick_file(), done),
        }
    }

    fn update(&mut self, m: Message) -> Task<Message> {
        match m {
            Message::Show(s) => return self.show(s),
            Message::Measured(s, size) => {
                self.log(format!("pomiar {s:?}: {size:?}"));
                if self.stage == Some(s) && self.known.insert(s, size.height) != Some(size.height) {
                    if let Some(id) = self.dialog {
                        return window::resize(id, self.size(s));
                    }
                }
            }
            Message::PickStay => return self.pick(self.dialog),
            Message::PickClose { parent } => {
                let pick = self.pick(parent.then_some(self.main));
                return Task::batch([self.show(None), pick]);
            }
            Message::Picked(p) => self.log(format!("wybrano {p:?}")),
            Message::Editor(a) if !a.is_edit() => self.content.perform(a),
            Message::Event(id, Event::Window(e)) => {
                let who = if id == self.main { "główne" } else { "dialog" };
                if !matches!(e, window::Event::RedrawRequested(_)) {
                    self.log(format!("{who}: {e:?}"));
                }
                match e {
                    window::Event::Moved(p) if id == self.main => self.main_pos = p,
                    window::Event::Opened { position: Some(p), .. } if id == self.main => self.main_pos = p,
                    window::Event::CloseRequested if id == self.main => return iced::exit(),
                    window::Event::CloseRequested => return self.show(None),
                    _ => {}
                }
            }
            _ => {}
        }
        Task::none()
    }

    fn view(&self, id: window::Id) -> Element<'_, Message> {
        let go = |t: &'static str, m: Message| button(text(t)).on_press(m);
        if id == self.main {
            return container(row![go("Otwórz", Message::Show(Some(Stage::Choose))), text(format!("dialog: {:?}", self.stage))].spacing(8)).padding(16).into();
        }
        let Some(stage) = self.stage else { return Space::new().into() };
        let next = row![
            go("Wybór", Message::Show(Some(Stage::Choose))),
            go("Postęp", Message::Show(Some(Stage::Running))),
            go("Koniec", Message::Show(Some(Stage::Done))),
            go("Problemy", Message::Show(Some(Stage::Problems))),
        ]
        .spacing(8);
        if stage == Stage::Problems {
            let field = text_editor(&self.content).height(Fill).on_action(Message::Editor);
            return container(column![field, next].spacing(8)).padding(16).into();
        }
        let lines = match stage {
            Stage::Choose => 8,
            Stage::Running => 1,
            _ => 5,
        };
        let mut body = column![].spacing(8);
        for i in 0..lines {
            body = body.push(text(format!("{stage:?}, wiersz {i}")));
        }
        body = body.push(next).push(
            row![
                go("Plik, zostaje", Message::PickStay),
                go("Plik, zamyka", Message::PickClose { parent: false }),
                go("Plik, zamyka+rodzic", Message::PickClose { parent: true }),
            ]
            .spacing(8),
        );
        let body = container(body).padding(16).width(Fill);
        // Klucz: nowy etap to nowy pomiar.
        let measured = sensor(body).key(stage as u8).on_show(move |s| Message::Measured(stage, s)).on_resize(move |s| Message::Measured(stage, s));
        scrollable(measured).width(Fill).height(Fill).into()
    }
}

fn main() -> iced::Result {
    iced::daemon(App::new, App::update, App::view)
        .title(|a: &App, id| if id == a.main { "New QSO".to_owned() } else { format!("Dialog {:?}", a.stage) })
        .subscription(|_| -> Subscription<Message> {
            event::listen_with(|e, _, id| if matches!(e, Event::Window(_)) { Some(Message::Event(id, e)) } else { Some(Message::None).filter(|_| false) })
        })
        .run()
}
