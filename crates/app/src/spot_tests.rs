//! Wysyłanie spotów z New QSO (add-cluster-spotting): scenariusze `dx-cluster`, `qso-entry`
//! i `app-log` na prawdziwym widoku i prawdziwym logu; serwer zastępuje kanał poleceń zadania.

use iced::{Point, Theme, mouse};
use tokio::sync::mpsc::UnboundedReceiver;

use super::cluster_menu_tests::{Window, cluster_window, esc};
use super::cluster_status_tests::{BAR, count, image, renderer, texts};
use super::column_menu_tests::{boot, send};
use super::integration::{app_in_test_contest_with, operator_key, until};
use super::main_dialogs_tests::{click_all, finish, first_frame, multi};
use super::settings_tabs_tests::{click, open_settings};
use super::spot_app::{SPOT_COMMENT_ID, SpotDialog, SpotField};
use super::*;
use crate::applog::Level;
use crate::cluster::{ClusterCommand, ClusterEvent, ClusterServer, ClusterSettings, ClusterStatus};

const NONE: keyboard::Modifiers = keyboard::Modifiers::empty();
const MODES: [WindowMode; 2] = [WindowMode::Single, WindowMode::Multi];
const HERE: &str = "Wysyłaj spoty tutaj";
type Commands = UnboundedReceiver<ClusterCommand>;

fn server(id: u32, name: &str) -> ClusterServer {
    ClusterServer { id, name: name.into(), host: format!("dx{id}.example.org"), login: format!("SP{id}ABC"), ..Default::default() }
}

fn cluster(app: &mut App, id: u32, ev: ClusterEvent) {
    send(app, Message::Cluster(id, ev));
}

/// Połączenie bez znaku logowania.
fn connect(app: &mut App, id: u32) -> Commands {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    if !app.clusters.contains_key(&id) {
        send(app, Message::ClusterToggle(id, true));
    }
    cluster(app, id, ClusterEvent::Ready(tx));
    cluster(app, id, ClusterEvent::Status(ClusterStatus::Connected));
    rx
}

fn login(app: &mut App, id: u32) -> Commands {
    let rx = connect(app, id);
    cluster(app, id, ClusterEvent::LoggedIn);
    rx
}

fn lose(app: &mut App, id: u32) {
    cluster(app, id, ClusterEvent::Status(ClusterStatus::Disconnected));
}

/// Program z serwerami SOTA (bez spotów), GB7DJK i Trzeci; żaden nie jest połączony.
async fn app_with(mode: WindowMode) -> (App, PathBuf) {
    let (mut app, path) = match mode {
        WindowMode::Multi => multi().await,
        WindowMode::Single => {
            let (app, path, _) = boot(mode).await;
            (app, path)
        }
    };
    prepare(&mut app);
    (app, path)
}

fn prepare(app: &mut App) {
    app.clusters.clear();
    app.settings.cluster.servers = vec![ClusterServer { no_spots: true, ..server(1, "Klaster SOTA") }, server(2, "GB7DJK"), server(3, "Trzeci")];
}

fn log_count(app: &App) -> usize {
    app.core.log.as_ref().unwrap().rows.len()
}

fn target(app: &App) -> Option<&str> {
    app.spot_server().map(|s| s.name.as_str())
}

fn entry(app: &mut App, fields: &[(EntryField, &str)]) {
    for (field, value) in fields {
        send(app, Message::Entry(*field, (*value).into()));
    }
}

fn dialog(app: &App) -> Option<&SpotDialog> {
    app.core.log.as_ref().unwrap().spot.as_ref()
}

/// Znak, częstotliwość i komentarz otwartego okna.
fn data(app: &App) -> (&str, &str, &str) {
    let d = dialog(app).expect("okno Spot");
    (&d.call, &d.freq, &d.comment)
}

fn open(app: &mut App) {
    send(app, Message::Cmd(Command::SendSpot));
}

fn close(app: &mut App) {
    send(app, Message::SpotClose);
}

fn key(app: &mut App, named: Named, captured: bool) {
    let id = app.dialog_host();
    send(app, Message::Event(id, operator_key(named, NONE), captured));
}

/// Rozmiar okna, w którym jest okno dialogowe.
fn host_size(app: &App) -> Size {
    match app.ws.mode() {
        WindowMode::Multi => app.dialog_size(MainDialog::Spot),
        WindowMode::Single => Size::new(1000.0, 700.0),
    }
}

async fn send_active(app: &App) -> bool {
    let sent = click_all(app, app.dialog_host(), host_size(app)).await;
    sent.iter().any(|(_, m)| matches!(m, Message::SpotSend))
}

/// Teksty okna, w którym jest okno dialogowe.
async fn dialog_texts(app: &App) -> Vec<String> {
    let mut window = Window::sized(host_size(app)).await;
    window.found_in(app, app.dialog_host()).texts().map(str::to_owned).collect()
}

fn spot_command(rx: &mut Commands) -> (u64, String) {
    match rx.try_recv() {
        Ok(ClusterCommand::Spot { attempt, line }) => (attempt, line),
        other => panic!("{other:?}"),
    }
}

/// Wpisy Dziennika z podanym znakiem: poziom i treść.
fn journal(call: &str) -> Vec<(Level, String)> {
    crate::applog::with(|l| l.shown(Level::Debug).filter(|e| e.source == "app" && e.text.contains(call)).map(|e| (e.level, e.text.clone())).collect())
}

/// Znak, którego nie używa żaden inny test: Dziennik jest wspólny.
fn unique_call() -> String {
    format!("SP9{}/P", &Uuid::now_v7().simple().to_string()[24..]).to_uppercase()
}

fn status(app: &App) -> &str {
    app.core.status.as_ref().map(|(text, _)| text.as_str()).unwrap_or_default()
}

/// „Nowa instalacja”, zapis i odczyt, ustawienia bez nowych pól, dodany serwer.
#[test]
fn ustawienia_serwera_do_spotow() {
    let mut c = ClusterSettings::default();
    assert_eq!(c.servers.iter().map(|s| s.no_spots).collect::<Vec<_>>(), [true, false]);
    let added = c.add("Nowy".into());
    assert!(!c.server(added).unwrap().no_spots && c.spot_server.is_none());
    c.spot_server = Some(added);
    let read: ClusterSettings = ron::from_str(&ron::to_string(&c).unwrap()).unwrap();
    assert_eq!(read, c);
    let old: ClusterSettings = ron::from_str(r#"(servers:[(id:1,name:"SOTA",host:"cluster.sota.org.uk",port:7300,login:"",connect_on_start:true)],show_wsjtx:true)"#).unwrap();
    assert_eq!((old.servers[0].no_spots, old.servers[0].connect_on_start, old.spot_server), (false, true, None));
}

/// „Pierwszy z listy”, „Połączenie przed zalogowaniem”, „Powrót wskazanego serwera” i usunięcie.
#[tokio::test]
async fn wybor_serwera() {
    let (mut app, path) = app_with(WindowMode::Multi).await;
    let _sota = login(&mut app, 1);
    assert_eq!(target(&app), None, "zakaz");
    let _gb = connect(&mut app, 2);
    assert_eq!(target(&app), None, "znak jeszcze niewysłany");
    cluster(&mut app, 2, ClusterEvent::LoggedIn);
    let _third = login(&mut app, 3);
    assert_eq!(target(&app), Some("GB7DJK"));

    send(&mut app, Message::ClusterSpotServer(3));
    assert_eq!(target(&app), Some("Trzeci"));
    lose(&mut app, 3);
    assert_eq!(target(&app), Some("GB7DJK"));
    let _third = connect(&mut app, 3);
    assert_eq!(target(&app), Some("GB7DJK"), "przed znakiem logowania");
    cluster(&mut app, 3, ClusterEvent::LoggedIn);
    assert_eq!(target(&app), Some("Trzeci"));
    send(&mut app, Message::ClusterToggle(3, false));
    assert_eq!((target(&app), app.settings.cluster.spot_server), (Some("GB7DJK"), Some(3)), "wybór zostaje");

    // Nowy serwer dostaje numer usuniętego, ale nie jego wybór.
    send(&mut app, Message::ClusterEdit(3));
    send(&mut app, Message::ClusterRemove);
    assert_eq!(app.settings.cluster.spot_server, None);
    assert_eq!(app.settings.cluster.add("Nowy".into()), 3);
    app.settings.cluster.server_mut(3).unwrap().login = "SP3ABC".into();
    let _new = login(&mut app, 3);
    assert_eq!(target(&app), Some("GB7DJK"));
    finish(app, path);
}

/// „Włączenie dla aktywnego serwera” na prawdziwej karcie, w obu trybach okien.
#[tokio::test]
async fn opcja_nie_wysylaj_spotow() {
    for mode in MODES {
        let (mut app, path) = app_with(mode).await;
        let _gb = login(&mut app, 2);
        open_settings(&mut app, SettingsTab::Cluster);
        send(&mut app, Message::ClusterEdit(2));
        click(&mut app, "Nie wysyłaj spotów").await;
        assert!(app.settings.cluster.server(2).unwrap().no_spots, "{mode:?}");
        assert_eq!(target(&app), None);
        assert_eq!((app.clusters[&2].status, app.clusters[&2].logged_in), (ClusterStatus::Connected, true));
        let time = oxilog_core::time::format_utc(unix_now())[11..16].replace(':', "");
        let line = format!("DX de SP9XYZ:  14062.0  OK1ABC  CW  {time}Z");
        let spots = vec![oxilog_core::spot::parse_line(&line, unix_now()).unwrap().0];
        let before = app.spots.spots().len();
        cluster(&mut app, 2, ClusterEvent::Received { lines: vec![line], spots, format: None });
        assert_eq!(app.spots.spots().len(), before + 1, "dalej odbiera");
        click(&mut app, "Nie wysyłaj spotów").await;
        assert_eq!(target(&app), Some("GB7DJK"));
        finish(app, path);
    }
}

/// „Przejście na drugi serwer”: pogrubienie na obrazie paska, stałe położenie nazw i dymek.
#[tokio::test]
async fn oznaczenie_serwera() {
    let (mut app, path) = app_with(WindowMode::Multi).await;
    let _gb = login(&mut app, 2);
    let _third = login(&mut app, 3);
    let before = texts(&app).await;
    let mut renderer = renderer().await;
    let mut ink = async |app: &App| {
        let labels = texts(app).await;
        let picture = image(&mut renderer, app.cluster_servers(), &Theme::Light, BAR);
        // Sama nazwa, bez pola wyboru.
        [1, 2].map(|n| {
            let mut area = labels[n].0;
            area.x += 22.0;
            area.width -= 22.0;
            count(&picture, area, Theme::Light.palette().text)
        })
    };
    let first = ink(&app).await;
    send(&mut app, Message::ClusterToggle(2, false));
    let second = ink(&app).await;
    assert_eq!(texts(&app).await, before, "położenie nazw");
    assert!(first[0] > second[0] * 11 / 10 && second[1] > first[1] * 11 / 10, "{first:?} {second:?}");
    lose(&mut app, 3);
    assert_eq!(ink(&app).await, [second[0], first[1]], "bez serwera nic nie jest pogrubione");
    assert_eq!(texts(&app).await, before);
    finish(app, path);
}

/// „Wskazanie drugiego serwera”, „Serwer z zakazem”, kliknięcie obok i jedno menu naraz.
#[tokio::test]
async fn menu_serwera() {
    for mode in MODES {
        let (mut app, path) = app_with(mode).await;
        app.ws.open(WindowKind::Cluster);
        let _task = app.after_update();
        let _sota = login(&mut app, 1);
        let _gb = login(&mut app, 2);
        let _third = login(&mut app, 3);
        let mut window = Window::cluster().await;
        let connected: Vec<u32> = app.clusters.keys().copied().collect();

        // Dymek ma każdy połączony serwer, ale pogrubienie wyjaśnia tylko przy serwerze do spotów.
        for (id, name, target) in [(2, "GB7DJK", true), (3, "Trzeci", false)] {
            let at = window.found(&app).place(name).unwrap().center();
            assert!(window.hint(&app, at), "{mode:?} {name}");
            assert_eq!(app.server_hint(id).unwrap().contains(&tr!("cluster-spot-target")), target, "{mode:?} {name}");
        }

        let at = window.found(&app).place("Trzeci").unwrap().center();
        let sent = window.press(&mut app, mouse::Button::Right, at);
        assert!(matches!(sent[..], [Message::ServerMenu(Some((3, _)))]), "{mode:?}: {sent:?}");
        assert_eq!(app.clusters.keys().copied().collect::<Vec<_>>(), connected, "nie łączy ani nie rozłącza");
        let item = window.found(&app).place(HERE).unwrap();
        assert!((item.x - at.x).abs() < 20.0 && (item.y - at.y).abs() < 20.0, "{mode:?}: {item:?}, {at:?}");
        window.press(&mut app, mouse::Button::Left, item.center());
        assert_eq!((app.server_menu, target(&app)), (None, Some("Trzeci")), "{mode:?}");

        let sota = window.found(&app).place("Klaster SOTA").unwrap().center();
        window.press(&mut app, mouse::Button::Right, sota);
        let item = window.found(&app).place(HERE).unwrap().center();
        let sent = window.press(&mut app, mouse::Button::Left, item);
        assert!(sent.is_empty() && app.settings.cluster.spot_server == Some(3), "{mode:?}: {sent:?}");

        // Kliknięcie obok tylko zamyka menu.
        let sent = window.press(&mut app, mouse::Button::Left, Point::new(at.x, at.y + 60.0));
        assert!(matches!(sent[..], [Message::ServerMenu(None)]), "{mode:?}: {sent:?}");
        assert_eq!(app.clusters.keys().copied().collect::<Vec<_>>(), connected);

        let place = Some(Point::new(50.0, 50.0));
        send(&mut app, Message::ServerMenu(Some((2, Point::ORIGIN))));
        send(&mut app, Message::ClusterMenu(place));
        assert_eq!((app.server_menu, app.cluster_menu), (None, place));
        send(&mut app, Message::ServerMenu(Some((2, Point::ORIGIN))));
        assert!(app.server_menu.is_some() && app.cluster_menu.is_none());
        finish(app, path);
    }
}

/// Menu na przewiniętym pasku otwiera się przy kursorze.
#[tokio::test]
async fn menu_na_przewinietym_pasku() {
    let (mut app, path) = app_with(WindowMode::Multi).await;
    app.settings.cluster.servers = (1..=12).map(|n| server(n, &format!("Serwer {n:02}"))).collect();
    app.ws.open(WindowKind::Cluster);
    let _task = app.after_update();
    let size = Size::new(700.0, 400.0);
    let mut window = Window::sized(size).await;
    let bar = window.found(&app).place("Serwer 01").unwrap().center();
    let wheel = mouse::Event::WheelScrolled { delta: mouse::ScrollDelta::Pixels { x: -10_000.0, y: 0.0 } };
    window.mouse(&app, wheel, bar);
    let at = Point::new(300.0, bar.y);
    let sent = window.press(&mut app, mouse::Button::Right, at);
    let [Message::ServerMenu(Some((id, _)))] = sent[..] else { panic!("{sent:?}") };
    assert!(id > 6, "pasek jest przewinięty: {id}");
    let item = window.found(&app).place(HERE).unwrap();
    assert!((item.x - at.x).abs() < 20.0 && (item.y - at.y).abs() < 20.0, "{item:?}, {at:?}");
    finish(app, path);
}

/// „Esc przy otwartym menu”; zamknięcie okna, logu, zmiana trybu i usunięcie serwera też je zamykają.
#[tokio::test]
async fn zamykanie_menu_serwera() {
    for mode in MODES {
        let (mut app, path) = app_with(mode).await;
        entry(&mut app, &[(EntryField::Call, "DL1ABC")]);
        app.entry_active = true;
        let open = |app: &mut App| {
            app.ws.open(WindowKind::Cluster);
            let _task = app.after_update();
            send(app, Message::ServerMenu(Some((3, Point::new(20.0, 10.0)))));
            assert!(app.server_menu.is_some(), "{mode:?}");
        };
        open(&mut app);
        let _task = app.on_event(cluster_window(&app), esc(), true);
        assert_eq!((app.server_menu, app.core.log.as_ref().unwrap().entry.call.as_str()), (None, "DL1ABC"), "{mode:?}");

        open(&mut app);
        send(&mut app, Message::Cmd(Command::ToggleWindow(WindowKind::Cluster)));
        assert_eq!(app.server_menu, None, "{mode:?}: okno zamknięte");
        open(&mut app);
        send(&mut app, Message::Cmd(Command::ToggleMode));
        assert_eq!(app.server_menu, None, "{mode:?}: tryb okien");
        send(&mut app, Message::Cmd(Command::ToggleMode));
        open(&mut app);
        send(&mut app, Message::ClusterEdit(3));
        send(&mut app, Message::ClusterRemove);
        assert_eq!(app.server_menu, None, "{mode:?}: serwer usunięty");
        send(&mut app, Message::ServerMenu(Some((2, Point::ORIGIN))));
        let _task = app.run(Command::CloseLog);
        until(&mut app, |app| app.core.log.is_none()).await;
        assert_eq!(app.server_menu, None, "{mode:?}: log zamknięty");
        finish(app, path);
    }
}

/// „Wysłanie po podglądzie”, „Emisja i dwie referencje”, „Spot w konsoli serwera” i „Wysłany spot”.
#[tokio::test]
async fn wyslanie_spotu() {
    for mode in MODES {
        let (mut app, path) = app_with(mode).await;
        let mut gb = login(&mut app, 2);
        let call = unique_call();
        entry(&mut app, &[
            (EntryField::Call, &call.to_lowercase()), (EntryField::Freq, "14062"), (EntryField::Mode, "SSB"), (EntryField::Comment, "spotkany w Krakowie"),
            (EntryField::Ref(crate::state::RefKind::Sota), "SP/BZ-001"), (EntryField::Ref(crate::state::RefKind::Pota), "PL-0001"),
        ]);
        let rows = log_count(&app);
        let call_field = app.core.log.as_ref().unwrap().entry.call.clone();
        open(&mut app);
        assert_eq!(data(&app), (call.as_str(), "14062,0", "SSB SOTA SP/BZ-001 POTA PL-0001"), "{mode:?}");
        assert_eq!((log_count(&app), &app.core.log.as_ref().unwrap().entry.call), (rows, &call_field), "wpis bez zmian");
        if mode == WindowMode::Multi {
            first_frame(&mut app).await;
        }
        let shown = dialog_texts(&app).await;
        assert!(shown.contains(&"Serwer: GB7DJK, zgłaszający: SP2ABC".to_owned()), "{mode:?}: {shown:?}");
        assert!(send_active(&app).await, "{mode:?}");

        key(&mut app, Named::Enter, false);
        let (attempt, line) = spot_command(&mut gb);
        assert_eq!(line, format!("dx 14062.0 {call} SSB SOTA SP/BZ-001 POTA PL-0001"));
        assert!(dialog(&app).is_some() && !send_active(&app).await, "{mode:?}: czeka na wynik");
        send(&mut app, Message::SpotSend);
        assert!(gb.try_recv().is_err(), "drugi Enter nie wysyła drugi raz");
        assert!(journal(&call).is_empty());
        cluster(&mut app, 2, ClusterEvent::SpotSent(attempt));
        assert!(dialog(&app).is_none() && !app.main_blocked(), "{mode:?}");
        let text = format!("Wysłano spot {call} na 14\u{a0}062,0 kHz do serwera GB7DJK.");
        assert_eq!(status(&app), text);
        assert_eq!(journal(&call), [(Level::Info, text)]);
        // „Odmowa serwera”.
        cluster(&mut app, 2, ClusterEvent::Received { lines: vec!["Sorry, this is a duplicate spot".into()], spots: vec![], format: None });
        app.console.select(2);
        let console: Vec<&str> = app.console.shown().collect();
        assert_eq!(console[console.len() - 2..], [format!("> {line}").as_str(), "Sorry, this is a duplicate spot"]);
        finish(app, path);
    }
}

/// „Rezygnacja”, „Anuluj” i „Zmiana częstotliwości radia”.
#[tokio::test]
async fn rezygnacja_i_kopia_danych() {
    for mode in MODES {
        let (mut app, path) = app_with(mode).await;
        let mut gb = login(&mut app, 2);
        entry(&mut app, &[(EntryField::Call, "OK1ABC/P"), (EntryField::Freq, "14062"), (EntryField::Mode, "CW")]);
        app.entry_active = true;
        for captured in [true, false] {
            open(&mut app);
            key(&mut app, Named::Escape, captured);
            assert!(dialog(&app).is_none(), "{mode:?} {captured}");
            assert_eq!(app.core.log.as_ref().unwrap().entry.call, "OK1ABC/P", "Esc nie czyści New QSO");
        }
        open(&mut app);
        let sent = click_all(&app, app.dialog_host(), host_size(&app)).await;
        assert!(sent.iter().any(|(_, m)| matches!(m, Message::SpotClose)), "Anuluj");

        let rig = crate::rig::RigState { freq_hz: 14_070_000, mode: "CW".into() };
        send(&mut app, Message::Rig(crate::rig::RigEvent::State(rig)));
        assert_eq!(app.core.log.as_ref().unwrap().entry.freq_khz, "14070");
        entry(&mut app, &[(EntryField::Call, "DL1ABC")]);
        assert_eq!(data(&app), ("OK1ABC/P", "14062,0", "CW"));
        assert!(gb.try_recv().is_err());
        finish(app, path);
    }
}

/// „Sprawdzenie spotu przed wysłaniem”: przyczyna w oknie, a „Wyślij” i Enter nic nie robią.
#[tokio::test]
async fn sprawdzenie_przed_wyslaniem() {
    let (mut app, path) = app_with(WindowMode::Multi).await;
    let mut gb = login(&mut app, 2);
    entry(&mut app, &[(EntryField::Call, "OK1ABC"), (EntryField::Freq, "14062"), (EntryField::Mode, "CW")]);
    open(&mut app);
    for (field, wrong, right, cause) in [
        (SpotField::Freq, "14500", "14062.5", "Częstotliwość:"),
        (SpotField::Comment, "głośno", "", "Komentarz:"),
        (SpotField::Call, "", "ok1abc/p", "Znak:"),
    ] {
        send(&mut app, Message::SpotEdit(field, wrong.into()));
        first_frame(&mut app).await;
        let shown = dialog_texts(&app).await;
        assert!(shown.iter().any(|t| t.starts_with(cause)), "{field:?}: {shown:?}");
        assert!(!send_active(&app).await, "{field:?}");
        key(&mut app, Named::Enter, false);
        send(&mut app, Message::SpotSend);
        assert!(gb.try_recv().is_err() && dialog(&app).unwrap().pending.is_none(), "{field:?}");
        send(&mut app, Message::SpotEdit(field, right.into()));
        assert!(send_active(&app).await, "{field:?}");
    }
    send(&mut app, Message::SpotSend);
    assert_eq!(spot_command(&mut gb).1, "dx 14062.5 OK1ABC/P");
    finish(app, path);
}

/// „Rozłączenie przy otwartym oknie”, „Ostatni serwer rozłączony” i „Połączenie przed zalogowaniem”.
#[tokio::test]
async fn zmiana_serwera_przy_otwartym_oknie() {
    let (mut app, path) = app_with(WindowMode::Multi).await;
    let mut gb = login(&mut app, 2);
    let mut third = login(&mut app, 3);
    entry(&mut app, &[(EntryField::Call, "OK1ABC"), (EntryField::Freq, "14062"), (EntryField::Mode, "CW")]);
    open(&mut app);
    lose(&mut app, 2);
    assert!(dialog_texts(&app).await.contains(&"Serwer: Trzeci, zgłaszający: SP3ABC".to_owned()));
    lose(&mut app, 3);
    let shown = dialog_texts(&app).await;
    assert!(shown.contains(&tr!("spot-no-server")), "{shown:?}");
    assert!(!send_active(&app).await);
    key(&mut app, Named::Enter, false);
    let mut third_again = connect(&mut app, 3);
    assert!(!send_active(&app).await, "znak jeszcze niewysłany");
    cluster(&mut app, 3, ClusterEvent::LoggedIn);
    assert!(send_active(&app).await);
    assert!(third_again.try_recv().is_err() && third.try_recv().is_err(), "nic nie wychodzi samo");
    send(&mut app, Message::SpotSend);
    assert_eq!(spot_command(&mut third_again).1, "dx 14062.0 OK1ABC CW");
    assert!(gb.try_recv().is_err());
    finish(app, path);
}

/// „Zerwane połączenie przy wysyłaniu” i „Niewysłany spot”; ponowienie idzie do innego serwera.
#[tokio::test]
async fn nieudane_wyslanie() {
    let (mut app, path) = app_with(WindowMode::Multi).await;
    let mut gb = login(&mut app, 2);
    let mut third = login(&mut app, 3);
    let call = unique_call();
    entry(&mut app, &[(EntryField::Call, &call), (EntryField::Freq, "14062"), (EntryField::Mode, "CW")]);
    open(&mut app);
    send(&mut app, Message::SpotSend);
    let (attempt, _) = spot_command(&mut gb);
    cluster(&mut app, 2, ClusterEvent::SpotFailed(attempt));
    lose(&mut app, 2);
    let text = format!("Nie udało się przekazać spotu {call} na 14\u{a0}062,0 kHz do serwera GB7DJK.");
    assert_eq!(data(&app), (call.as_str(), "14062,0", "CW"));
    assert!(dialog_texts(&app).await.contains(&text));
    assert_eq!(journal(&call), [(Level::Error, text.clone())]);
    assert!(third.try_recv().is_err(), "bez ponawiania");
    app.console.select(2);
    assert!(!app.console.shown().any(|l| l.contains(&call)), "niewysłanego polecenia nie ma w konsoli");

    send(&mut app, Message::SpotSend);
    let (again, _) = spot_command(&mut third);
    assert!(again != attempt && dialog(&app).unwrap().error.is_none());
    // Spóźniony wynik poprzedniej próby niczego nie zmienia.
    cluster(&mut app, 2, ClusterEvent::SpotSent(attempt));
    assert_eq!(dialog(&app).unwrap().pending, Some(again));
    cluster(&mut app, 3, ClusterEvent::SpotSent(again));
    assert!(dialog(&app).is_none());
    assert_eq!(journal(&call).iter().map(|(level, _)| *level).collect::<Vec<_>>(), [Level::Error, Level::Info]);
    finish(app, path);
}

/// Rozłączenie, zmiana celu i usunięcie serwera przy oczekującym spocie kończą próbę niepowodzeniem.
#[tokio::test]
async fn oczekujacy_spot_bez_polaczenia() {
    let (mut app, path) = app_with(WindowMode::Multi).await;
    send(&mut app, Message::ClusterEdit(2));
    for change in [Message::ClusterToggle(2, false), Message::ClusterField(ServerField::Host, "inny.example.org".into()), Message::ClusterRemove] {
        let mut gb = login(&mut app, 2);
        let call = unique_call();
        entry(&mut app, &[(EntryField::Call, &call), (EntryField::Freq, "14062"), (EntryField::Mode, "CW")]);
        open(&mut app);
        send(&mut app, Message::SpotSend);
        spot_command(&mut gb);
        send(&mut app, change.clone());
        let d = dialog(&app).unwrap();
        assert!(d.pending.is_none() && d.error.is_some(), "{change:?}");
        assert_eq!(journal(&call).iter().map(|(level, _)| *level).collect::<Vec<_>>(), [Level::Error], "{change:?}");
        close(&mut app);
    }
    finish(app, path);
}

/// Wynik po zamknięciu okna Esc: nowe okno się nie zmienia, a Dziennik ma wpis.
#[tokio::test]
async fn wynik_po_zamknieciu_okna() {
    let (mut app, path) = app_with(WindowMode::Multi).await;
    let mut gb = login(&mut app, 2);
    let (first, second) = (unique_call(), unique_call());
    entry(&mut app, &[(EntryField::Call, &first), (EntryField::Freq, "14062"), (EntryField::Mode, "CW")]);
    open(&mut app);
    send(&mut app, Message::SpotSend);
    let (attempt, _) = spot_command(&mut gb);
    key(&mut app, Named::Escape, false);
    entry(&mut app, &[(EntryField::Call, &second)]);
    open(&mut app);
    cluster(&mut app, 2, ClusterEvent::SpotSent(attempt));
    assert_eq!(data(&app).0, second);
    assert_eq!(journal(&first).len(), 1);
    finish(app, path);
}

/// „Stacja bez QSO”, „Spot po zapisie QSO”, „Pierwszy spot po otwarciu logu” i „Split”. QSO
/// z WSJT-X i importu ADIF nie zmieniają podpowiedzi.
#[tokio::test]
async fn dane_z_new_qso() {
    let (mut app, path) = app_with(WindowMode::Multi).await;
    let profile = app.core.log.as_ref().unwrap().profiles[0].id;
    send(&mut app, Message::PickProfile(profile));
    until(&mut app, |app| app.core.log.as_ref().unwrap().session.active_profile() == Some(profile)).await;
    let _gb = login(&mut app, 2);
    entry(&mut app, &[(EntryField::Freq, "7030"), (EntryField::Mode, "CW")]);
    open(&mut app);
    assert_eq!(data(&app), ("", "7030,0", "CW"));
    assert!(!send_active(&app).await);
    close(&mut app);

    let sota = EntryField::Ref(crate::state::RefKind::Sota);
    entry(&mut app, &[(EntryField::Call, "OK1ABC/P"), (EntryField::Freq, "14062"), (sota, "OK/KR-001")]);
    let rows = log_count(&app);
    send(&mut app, Message::EntrySubmit);
    until(&mut app, |app| log_count(app) == rows + 1 && app.core.log.as_ref().unwrap().entry.call.is_empty()).await;
    let saved = ("OK1ABC/P", "14062,0", "CW SOTA OK/KR-001");
    // Nadajnik jest już gdzie indziej: spot dotyczy zapisanego QSO.
    entry(&mut app, &[(EntryField::Freq, "7030")]);
    open(&mut app);
    assert_eq!(data(&app), saved);
    close(&mut app);

    let adif = "<call:6>SP3WSJ<mode:3>FT8<qso_date:8>20261224<time_on:6>120000<band:3>20m<freq:9>14.075250<station_callsign:6>SP9ABC<EOR>";
    send(&mut app, Message::Wsjtx(crate::wsjtx::WsjtxEvent::LoggedAdif { adif: format!("<adif_ver:5>3.1.0<EOH>{adif}") }));
    until(&mut app, |app| log_count(app) == rows + 2).await;
    send(&mut app, Message::AdifImportFile(Some("test.adi".into())));
    let file = oxilog_core::adif::parse(adif.replace("SP3WSJ", "SP4IMP").as_bytes()).unwrap();
    send(&mut app, Message::AdifParsed(Ok(Arc::new(file))));
    send(&mut app, Message::AdifImportStart);
    until(&mut app, |app| log_count(app) == rows + 3).await;
    send(&mut app, Message::AdifImportClose);
    open(&mut app);
    assert_eq!(data(&app), saved);
    close(&mut app);

    entry(&mut app, &[(EntryField::Call, "3Y0J"), (EntryField::Freq, "14030")]);
    open(&mut app);
    assert_eq!(data(&app), ("3Y0J", "14030,0", "CW"), "wpisany znak przed ostatnim QSO");
    close(&mut app);
    entry(&mut app, &[(EntryField::FreqRx, "14025")]);
    open(&mut app);
    assert_eq!(data(&app).1, "14025,0", "split z wpisu");
    close(&mut app);
    send(&mut app, Message::EntrySubmit);
    until(&mut app, |app| log_count(app) == rows + 4 && app.core.log.as_ref().unwrap().entry.call.is_empty()).await;
    entry(&mut app, &[(EntryField::FreqRx, "")]);
    open(&mut app);
    assert_eq!((data(&app).0, data(&app).1), ("3Y0J", "14025,0"), "split z zapisanego QSO");
    finish(app, path);
}

/// „Skrót z pola znaku”: skrót, kursor w komentarzu i ponowne polecenie bez zmiany danych.
#[tokio::test]
async fn polecenie_spot() {
    use iced::advanced::widget::operation::Focusable;
    for mode in MODES {
        let (mut app, path) = app_with(mode).await;
        let _gb = login(&mut app, 2);
        entry(&mut app, &[(EntryField::Call, "DL1ABC"), (EntryField::Freq, "14062")]);
        shortcut(&mut app);
        assert_eq!(data(&app).0, "DL1ABC");
        assert_eq!(app.core.log.as_ref().unwrap().entry.call, "DL1ABC");
        if mode == WindowMode::Multi {
            // Pole istnieje dopiero w otwartym oknie.
            assert!(dialog(&app).unwrap().focus);
            let (id, size) = (app.dialog_host(), app.dialog_size(MainDialog::Spot));
            send(&mut app, Message::Event(id, Event::Window(window::Event::Opened { position: None, size }), false));
        }
        assert!(!dialog(&app).unwrap().focus, "{mode:?}: kursor ustawiony");
        // Identyfikator z polecenia fokusu jest w widoku okna.
        struct Has(bool);
        impl iced::advanced::widget::Operation for Has {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation)) {
                operate(self);
            }
            fn focusable(&mut self, id: Option<&iced::widget::Id>, _: iced::Rectangle, _: &mut dyn Focusable) {
                self.0 |= id == Some(&iced::widget::Id::new(SPOT_COMMENT_ID));
            }
        }
        let mut has = Has(false);
        let host = app.dialog_host();
        super::cluster_radio_tabs_tests::Ui::new(host_size(&app)).await.operate(app.view(host), &mut has);
        assert!(has.0, "{mode:?}: pole komentarza");

        send(&mut app, Message::SpotEdit(SpotField::Comment, "moje".into()));
        entry(&mut app, &[(EntryField::Call, "SP5XYZ")]);
        open(&mut app);
        assert_eq!((data(&app).0, data(&app).2), ("DL1ABC", "moje"), "dane bez zmian");
        finish(app, path);
    }
}

/// Ctrl+P w oknie głównym; na macOS skrót obsługuje menu systemowe i przychodzi polecenie.
fn shortcut(app: &mut App) {
    if cfg!(target_os = "macos") {
        return open(app);
    }
    let Event::Keyboard(keyboard::Event::KeyPressed { physical_key, location, .. }) = operator_key(Named::Enter, NONE) else { unreachable!() };
    let key = keyboard::Key::Character("p".into());
    let event = keyboard::Event::KeyPressed { modified_key: key.clone(), key, physical_key, location, modifiers: keyboard::Modifiers::COMMAND, text: None, repeat: false };
    send(app, Message::Event(app.main_id, Event::Keyboard(event), true));
}

/// Czy kliknięcie w `at` okna głównego wybiera Spot.
fn sends_spot(window: &mut Window, app: &App, at: Point) -> bool {
    window.clicked_in(app, app.main_id, mouse::Button::Left, at).iter().any(|m| matches!(m, Message::Cmd(Command::SendSpot)))
}

/// „Brak połączenia”: komunikat na pasku i nieaktywny przycisk z dymkiem; menu Log ze skrótem.
#[tokio::test]
async fn polecenie_bez_serwera() {
    let (mut app, path) = app_with(WindowMode::Multi).await;
    // Pasek menu w oknie, jak na Windows i Linuksie, zabiera miejsce formularzowi.
    app.menu_bar = true;
    let size = app.main_size;
    let _sota = login(&mut app, 1);
    shortcut(&mut app);
    assert!(dialog(&app).is_none() && app.dialog_window.is_none());
    assert_eq!(status(&app), tr!("spot-no-server"));
    let mut window = Window::sized(size).await;
    let place = window.found_in(&app, app.main_id).place("Spot").unwrap().center();
    assert!(window.hint_in(&app, app.main_id, place));
    // Jedno kliknięcie w przycisk: siatka kliknięć trafia w pasek przewijania i przesuwa formularz.
    assert!(!sends_spot(&mut window, &app, place));

    let _gb = login(&mut app, 2);
    let place = window.found_in(&app, app.main_id).place("Spot").unwrap().center();
    assert!(sends_spot(&mut window, &app, place), "przycisk widoczny w domyślnym oknie");
    let item = |app: &App| {
        let entries = crate::menubar::entries(app, "menu-log");
        let e = entries.into_iter().find(|e| e.command == Command::SendSpot).unwrap();
        (e.label, e.shortcut, e.enabled)
    };
    assert_eq!(item(&app), ("Wyślij spot…".into(), Some("Ctrl+P".into()), true));
    let _task = app.run(Command::CloseLog);
    until(&mut app, |app| app.core.log.is_none()).await;
    assert!(!item(&app).2);
    open(&mut app);
    assert!(app.top_main_dialog().is_none(), "bez logu nic");
    finish(app, path);
}

/// Polecenie przy innym oknie dialogowym nic nie zmienia.
#[tokio::test]
async fn polecenie_przy_innym_oknie_dialogowym() {
    for mode in MODES {
        let (mut app, path) = app_with(mode).await;
        send(&mut app, Message::Cmd(Command::LogInfo));
        let before = status(&app).to_owned();
        open(&mut app);
        assert_eq!((app.top_main_dialog(), status(&app)), (Some(MainDialog::LogInfo), before.as_str()), "{mode:?}: bez serwera");
        let _gb = login(&mut app, 2);
        open(&mut app);
        assert!(dialog(&app).is_none() && app.top_main_dialog() == Some(MainDialog::LogInfo), "{mode:?}");
        if mode == WindowMode::Single {
            send(&mut app, Message::LogInfoClose);
            open_settings(&mut app, SettingsTab::General);
            open(&mut app);
            assert!(dialog(&app).is_none(), "Ustawienia są oknem dialogowym");
        }
        finish(app, path);
    }
}

/// „Tryb Contest” i „Wiersze formularza”: Run, S&P, Zapisz i Spot w jednym wierszu nad F1–F8.
/// Częstotliwość odbioru z układu Standard nie trafia do spotu.
#[tokio::test]
async fn uklad_contest() {
    let (mut app, path, catalog) = app_in_test_contest_with("cq-ww-cw", &[(EntryField::FreqRx, "14030")]).await;
    prepare(&mut app);
    // Pasek menu w oknie, jak na Windows i Linuksie; domyślny rozmiar okna.
    app.menu_bar = true;
    let mut gb = login(&mut app, 2);
    let (rig, mut rig_commands) = tokio::sync::mpsc::unbounded_channel();
    app.rig_cmd = Some(rig);
    entry(&mut app, &[(EntryField::Call, "DL1ABC")]);
    let size = app.main_size;
    let mut window = Window::sized(size).await;
    let found = window.found_in(&app, app.main_id);
    let row = ["Zapisz (Enter)", "Spot"].map(|t| found.place(t).unwrap_or_else(|| panic!("brak {t}")));
    assert!((row[0].center_y() - row[1].center_y()).abs() < 1.0 && row[0].x < row[1].x);
    let f1 = found.texts().position(|t| t.starts_with("F1")).unwrap();
    assert_eq!(found.texts().nth(f1 - 1), Some("Spot"), "F1–F8 zaraz po Spot");

    // F1–F8 też mieszczą się w ramce: prawy przycisk otwiera edycję komunikatu.
    let f8 = found.texts().find(|t| t.starts_with("F8")).and_then(|t| found.place(t)).unwrap().center();
    let macros = window.clicked_in(&app, app.main_id, mouse::Button::Right, f8);
    assert!(macros.iter().any(|m| matches!(m, Message::OpenCwMacro(_, 7))), "F8 widoczne: {macros:?}");

    let at = row[1].center();
    let id = app.main_id;
    let sent = window.press_in(&mut app, id, mouse::Button::Left, at);
    assert!(sent.iter().any(|m| matches!(m, Message::Cmd(Command::SendSpot))), "{sent:?}");
    assert_eq!((data(&app).0, data(&app).1), ("DL1ABC", "14025,0"));
    assert!(gb.try_recv().is_err() && rig_commands.try_recv().is_err(), "bez spotu i bez CW");
    let _ = std::fs::remove_dir_all(catalog);
    finish(app, path);
}
