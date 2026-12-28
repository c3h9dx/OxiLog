//! Próba aktualizacji 0.1.0 → 0.1.1 (add-self-update D3, D6, D10).
//!
//! Wersja, adres `latest.json` i klucz publiczny są ustalane przy budowaniu (`SPIKE_VERSION`,
//! `SPIKE_URL`, `SPIKE_KEY`). Działaniem steruje `~/.oxilog-self-update-spike/config.txt`:
//! `auto` aktualizuje bez klikania, `lan=<adres:port>` sprawdza dostęp do sieci lokalnej,
//! `stay` zostawia nową wersję otwartą. Przebieg trafia do `log.txt` w tym samym katalogu.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use base64::Engine;
use cargo_packager_updater::{Config, Update, UpdaterBuilder};
use iced::widget::{button, column, text};
use iced::{Element, Subscription, Task, window};

const VERSION: &str = match option_env!("SPIKE_VERSION") {
    Some(v) => v,
    None => "0.1.0",
};
const URL: &str = match option_env!("SPIKE_URL") {
    Some(v) => v,
    None => "http://127.0.0.1:8765/latest.json",
};
const KEY: &str = match option_env!("SPIKE_KEY") {
    Some(v) => v,
    None => "",
};

/// Co zrobić po zakończeniu pętli iced (D6).
enum After {
    /// macOS i Linux: pliki już podmienione, zostaje uruchomienie nowej wersji.
    #[cfg_attr(windows, allow(dead_code))]
    Restart(PathBuf),
    /// Windows: instalator kończy proces, więc rusza dopiero teraz.
    #[cfg_attr(not(windows), allow(dead_code))]
    Install(Box<Update>, Vec<u8>),
}

/// Aktualizacja czeka na dostęp do sieci lokalnej, żeby zgoda była dana starej wersji.
static LAN_REACHED: AtomicBool = AtomicBool::new(false);
static AFTER: Mutex<Option<After>> = Mutex::new(None);

fn dir() -> PathBuf {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap();
    PathBuf::from(home).join(".oxilog-self-update-spike")
}

fn log(line: impl std::fmt::Display) {
    let _ = std::fs::create_dir_all(dir());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir().join("log.txt")) {
        let _ = writeln!(f, "[{VERSION} pid {}] {line}", std::process::id());
    }
}

fn config(key: &str) -> Option<String> {
    let text = std::fs::read_to_string(dir().join("config.txt")).ok()?;
    text.lines().find_map(|l| {
        let (k, v) = l.split_once('=').unwrap_or((l, ""));
        (k.trim() == key).then(|| v.trim().to_owned())
    })
}

/// Nazwa pliku z podpisanego komentarza (D3). Wołane po `download()`, które sprawdza podpis.
fn signed_name(signature: &str) -> Option<String> {
    let bytes = base64::engine::general_purpose::STANDARD.decode(signature).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let comment = text.lines().find_map(|l| l.strip_prefix("trusted comment: "))?;
    comment.split('\t').find_map(|f| f.strip_prefix("file:")).map(str::to_owned)
}

fn expected_name(version: &str) -> String {
    let system = if cfg!(windows) {
        "windows-x64-setup.exe"
    } else if cfg!(target_os = "macos") {
        "macos-arm64.app.tar.gz"
    } else {
        "linux-x64.AppImage"
    };
    format!("Spike-{version}-{system}")
}

fn check() -> Result<Option<Update>, String> {
    let config = Config { endpoints: vec![URL.parse().unwrap()], pubkey: KEY.into(), ..Default::default() };
    UpdaterBuilder::new(VERSION.parse().unwrap(), config)
        .timeout(Duration::from_secs(15))
        .header("User-Agent", format!("OxiLog/{VERSION}"))
        .and_then(|b| b.build())
        .and_then(|u| u.check())
        .map_err(|e| e.to_string())
}

/// Pobranie, kontrola i (poza Windows) podmiana plików przy otwartym programie.
fn update(mut update: Update) -> Result<(), String> {
    update.timeout = Some(Duration::from_secs(15 * 60));
    let bytes = update.download().map_err(|e| format!("download: {e}"))?;
    let name = signed_name(&update.signature);
    log(format!("downloaded {} bytes, signed name {name:?}, target {}", bytes.len(), update.extract_path.display()));
    if name.as_deref() != Some(expected_name(&update.version).as_str()) {
        return Err(format!("signed name does not match version {}", update.version));
    }
    let after = if cfg!(windows) {
        After::Install(Box::new(update), bytes)
    } else {
        let path = update.extract_path.clone();
        update.install(bytes).map_err(|e| format!("install: {e}"))?;
        log("files replaced");
        After::Restart(path)
    };
    *AFTER.lock().unwrap() = Some(after);
    Ok(())
}

/// Nowa wersja bez zmiennych środowiska dodanych przez stary AppImage.
fn restart(path: PathBuf) {
    let mut command = if cfg!(target_os = "macos") {
        let mut c = Command::new("open");
        c.arg("-n").arg(&path);
        c
    } else {
        Command::new(&path)
    };
    if let Some(appdir) = std::env::var_os("APPDIR") {
        let appdir = appdir.to_string_lossy().into_owned();
        for (key, value) in std::env::vars_os() {
            let value = value.to_string_lossy().into_owned();
            if !value.contains(&appdir) {
                continue;
            }
            // Listy ścieżek: zostają tylko wpisy spoza zamontowanego AppImage.
            let rest: Vec<&str> = value.split(':').filter(|p| !p.is_empty() && !p.starts_with(&appdir)).collect();
            if rest.is_empty() { command.env_remove(&key) } else { command.env(&key, rest.join(":")) };
        }
        for key in ["APPIMAGE", "APPDIR", "ARGV0", "OWD"] {
            command.env_remove(key);
        }
    }
    match command.spawn() {
        Ok(child) => log(format!("restart started, pid {}", child.id())),
        Err(e) => log(format!("restart failed: {e}")),
    }
}

/// Dostęp do sieci lokalnej: bez zgody macOS zwraca „No route to host” (add-self-update 1.4).
fn lan(address: String) {
    std::thread::spawn(move || {
        for attempt in 1.. {
            let result = std::net::TcpStream::connect_timeout(&address.parse().unwrap(), Duration::from_secs(3));
            // Odrzucone połączenie też oznacza, że pakiet dotarł do urządzenia.
            let reached = match &result {
                Ok(_) => true,
                Err(e) => e.kind() == std::io::ErrorKind::ConnectionRefused,
            };
            log(format!("lan attempt {attempt}: reached={reached} {:?}", result.err()));
            if reached {
                LAN_REACHED.store(true, Ordering::Relaxed);
                break;
            }
            std::thread::sleep(Duration::from_secs(5));
        }
    });
}

#[derive(Debug, Clone)]
enum Message {
    Start,
    Checked(Result<Option<Update>, String>),
    Updated(Result<(), String>),
    Tick,
    Quit,
}

struct App {
    status: String,
    #[cfg(target_os = "macos")]
    menu: Option<mac::Menu>,
}

impl App {
    fn boot() -> (Self, Task<Message>) {
        let start = if config("auto").is_some() {
            Task::perform(
                async {
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    while config("lan").is_some() && !LAN_REACHED.load(Ordering::Relaxed) {
                        tokio::time::sleep(Duration::from_secs(1)).await;
                    }
                },
                |()| Message::Start,
            )
        } else {
            Task::none()
        };
        let app = Self {
            status: "gotowy".into(),
            #[cfg(target_os = "macos")]
            menu: None,
        };
        (app, start)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Start => {
                self.status = "sprawdzanie".into();
                Task::perform(blocking(check), Message::Checked)
            }
            Message::Checked(Ok(Some(found))) => {
                log(format!("found version {}, notes {:?}", found.version, found.body));
                self.status = format!("pobieranie {}", found.version);
                Task::perform(blocking(move || update(found)), Message::Updated)
            }
            Message::Checked(Ok(None)) => {
                log("up to date");
                self.status = "aktualny".into();
                if config("auto").is_some() && config("stay").is_none() { self.close() } else { Task::none() }
            }
            Message::Updated(Ok(())) => self.close(),
            Message::Checked(Err(e)) | Message::Updated(Err(e)) => {
                log(format!("error: {e}"));
                self.status = e;
                Task::none()
            }
            Message::Tick => {
                #[cfg(target_os = "macos")]
                {
                    let menu = self.menu.get_or_insert_with(mac::Menu::new);
                    if menu.quit_chosen() {
                        log("quit from menu");
                        return iced::exit();
                    }
                }
                Task::none()
            }
            Message::Quit => iced::exit(),
        }
    }

    /// Zwykłe zakończenie; na macOS skrótem Cmd+Q przez menu, jak w OxiLogu.
    fn close(&mut self) -> Task<Message> {
        #[cfg(target_os = "macos")]
        {
            let used = mac::press_cmd_q();
            log(format!("Cmd+Q handled by menu: {used}"));
            Task::none()
        }
        #[cfg(not(target_os = "macos"))]
        Task::done(Message::Quit)
    }

    fn view(&self, _: window::Id) -> Element<'_, Message> {
        column![
            text(format!("Próba aktualizacji {VERSION}")),
            text(&self.status),
            button("Sprawdź i zaktualizuj").on_press(Message::Start),
            button("Zakończ").on_press(Message::Quit),
        ]
        .spacing(12)
        .padding(24)
        .into()
    }
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.unwrap()
}

fn main() -> iced::Result {
    let env: Vec<_> = ["APPIMAGE", "APPDIR", "ARGV0", "OWD", "LD_LIBRARY_PATH"].map(|k| (k, std::env::var(k).ok())).into();
    log(format!("start {} env {env:?}", std::env::current_exe().unwrap().display()));
    if let Some(address) = config("lan") {
        lan(address);
    }
    let result = iced::daemon(
        || {
            let (_, open) = window::open(window::Settings { size: iced::Size::new(420.0, 220.0), ..Default::default() });
            let (app, start) = App::boot();
            (app, Task::batch([open.discard(), start]))
        },
        App::update,
        App::view,
    )
    .subscription(|_| Subscription::batch([
        iced::time::every(Duration::from_millis(200)).map(|_| Message::Tick),
        window::close_requests().map(|_| Message::Quit),
    ]))
    .run();
    log(format!("event loop returned, ok={}", result.is_ok()));
    match AFTER.lock().unwrap().take() {
        Some(After::Restart(path)) => restart(path),
        Some(After::Install(update, bytes)) => {
            log("starting installer");
            if let Err(e) = update.install(bytes) {
                log(format!("install failed: {e}"));
            }
        }
        None => log("end"),
    }
    result
}

#[cfg(target_os = "macos")]
mod mac {
    use muda::accelerator::{Accelerator, Code, Modifiers};
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSEvent, NSEventModifierFlags, NSEventType};
    use objc2_foundation::{NSPoint, NSString};

    /// Menu z własną pozycją Zakończ, jak w `crates/app/src/menu_macos.rs`.
    pub struct Menu {
        _menu: muda::Menu,
        quit: muda::MenuItem,
    }

    impl Menu {
        pub fn new() -> Self {
            let quit = muda::MenuItem::new("Zakończ", true, Some(Accelerator::new(Modifiers::META, Code::KeyQ)));
            let sub = muda::Submenu::with_items("Spike", true, &[&quit]).unwrap();
            let menu = muda::Menu::with_items(&[&sub]).unwrap();
            menu.init_for_nsapp();
            Self { _menu: menu, quit }
        }

        pub fn quit_chosen(&self) -> bool {
            muda::MenuEvent::receiver().try_iter().any(|e| e.id == *self.quit.id())
        }
    }

    pub fn press_cmd_q() -> bool {
        let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
        let q = NSString::from_str("q");
        let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
            NSEventType::KeyDown, NSPoint::new(0.0, 0.0), NSEventModifierFlags::Command, 0.0, 0, None, &q, &q, false, 12,
        );
        match (app.mainMenu(), event) {
            (Some(menu), Some(event)) => menu.performKeyEquivalent(&event),
            _ => false,
        }
    }
}
