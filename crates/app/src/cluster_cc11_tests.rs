//! Format CC11, polecenia po zalogowaniu i dymki okna Cluster (add-cluster-cc11): scenariusze
//! `dx-cluster` i `app-log`; serwer zastępuje kanał poleceń zadania.

use std::sync::Arc;

use iced::{Point, Rectangle, mouse};
use oxilog_core::dxcc::CtyList;
use oxilog_core::geo::grid_center;
use oxilog_core::spot::{Spot, SpotFormat, SpotSource, parse_line};
use tokio::sync::mpsc::UnboundedReceiver;

use super::cluster_menu_tests::Window;
use super::cluster_status_tests::texts;
use super::column_menu_tests::{boot, send};
use super::integration::app_in_test_contest_with;
use super::settings_tabs_tests::{look, open_settings, settings_window};
use super::*;
use crate::applog::Level;
use crate::cluster::{ClusterCommand, ClusterEvent, ClusterServer, ClusterStatus, LOGIN_COMMANDS};
use crate::i18n::set_lang;

const TABLE: Size = Size::new(900.0, 400.0);

/// Program z serwerami 1 i 2; pierwszy ma niepowtarzalną nazwę, po której widać jego wpisy.
pub(super) async fn app_with_servers() -> (App, PathBuf, String) {
    set_lang(Lang::Pl);
    let (mut app, path, _) = boot(WindowMode::Multi).await;
    let name = format!("Węzeł {}", Uuid::now_v7().simple());
    app.clusters.clear();
    app.settings.cluster.servers = [(1, name.as_str()), (2, "GB7DJK")]
        .map(|(id, name)| ClusterServer { id, name: name.into(), host: "dx.example.org".into(), login: "SP9ABC".into(), ..Default::default() })
        .into();
    (app, path, name)
}

pub(super) fn done(app: App, path: PathBuf) {
    drop(app);
    let _ = std::fs::remove_file(path);
}

pub(super) fn event(app: &mut App, id: u32, ev: ClusterEvent) {
    send(app, Message::Cluster(id, ev));
}

/// Nowe połączenie, w którym serwer przyjął znak i odpowiedział.
pub(super) fn connect(app: &mut App, id: u32) -> UnboundedReceiver<ClusterCommand> {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    if !app.clusters.contains_key(&id) {
        send(app, Message::ClusterToggle(id, true));
    }
    event(app, id, ClusterEvent::Ready(tx));
    reconnect(app, id);
    rx
}

pub(super) fn reconnect(app: &mut App, id: u32) {
    event(app, id, ClusterEvent::Status(ClusterStatus::Connected));
    event(app, id, ClusterEvent::LoggedIn);
    event(app, id, ClusterEvent::AcceptsCommands);
}

/// Linia serwera przetworzona tak jak w zadaniu połączenia.
fn receive(app: &mut App, id: u32, line: &str) {
    let (spots, format) = parse_line(line, unix_now()).map_or((vec![], None), |(s, f)| (vec![s], Some(f)));
    event(app, id, ClusterEvent::Received { lines: vec![line.into()], spots, format });
}

pub(super) fn sent(rx: &mut UnboundedReceiver<ClusterCommand>) -> Vec<String> {
    std::iter::from_fn(|| rx.try_recv().ok())
        .map(|c| match c {
            ClusterCommand::Send(text) => text,
            other => panic!("{other:?}"),
        })
        .collect()
}

pub(super) fn journal(name: &str, part: &str) -> Vec<(Level, String)> {
    crate::applog::with(|l| l.shown(Level::Debug).filter(|e| e.text.contains(name) && e.text.contains(part)).map(|e| (e.level, e.text.clone())).collect())
}

/// Data i godzina spotów sprzed dwóch minut: do CC11, do zwykłego tekstu i do dymka.
struct When {
    cc11: String,
    hour: String,
    shown: String,
}

fn when() -> When {
    let t = oxilog_core::time::format_utc(unix_now() - 120);
    let month = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][t[5..7].parse::<usize>().unwrap() - 1];
    let hour = format!("{}{}Z", &t[11..13], &t[14..16]);
    When { cc11: format!("{}-{month}-{}^{hour}", &t[8..10], &t[..4]), hour, shown: format!("{} {} UTC (2 min)", &t[..10], &t[11..16]) }
}

pub(super) fn cty() -> Option<Arc<CtyList>> {
    Some(Arc::new(CtyList::parse(include_str!("../../core/testdata/cty.csv")).unwrap()))
}

pub(super) fn set_cty(app: &mut App, list: Option<Arc<CtyList>>) {
    app.cty = list.clone();
    app.big_cty = list;
}

/// Dymek spotu ze znakiem `call` dla stacji z KN09.
pub(super) fn hint(app: &App, call: &str) -> Vec<String> {
    let spot = app.spots.spots().iter().find(|s| s.dx_call == call).unwrap();
    app.spot_hint(spot, grid_center("KN09"), unix_now())
}

// ---- Polecenia po zalogowaniu -----------------------------------------------------------------

/// „Dwa polecenia”, „Ponowne połączenie”, „Puste pole”, „Zmiana pola przy połączeniu” i wpisy INFO.
#[tokio::test]
async fn polecenia_po_zalogowaniu() {
    let (mut app, path, name) = app_with_servers().await;
    app.settings.cluster.servers[0].login_commands = r"sh/dx 5\nsh/wwv".into();
    let mut rx = connect(&mut app, 1);
    let all = ["set/ve7cc", "sh/dx 5", "sh/wwv"];
    assert_eq!(sent(&mut rx), all);
    let console: Vec<&str> = app.console.shown().collect();
    assert!(console.ends_with(&["> set/ve7cc", "> sh/dx 5", "> sh/wwv"]), "{console:?}");
    let entry = (Level::Info, format!("Sent 2 login commands to cluster {name} (dx.example.org:7300)"));
    assert_eq!(journal(&name, "login command"), std::slice::from_ref(&entry));
    assert_eq!(journal(&name, "Requested"), [(Level::Info, format!("Requested CC11 spots from cluster {name} (dx.example.org:7300)"))]);
    assert!(journal(&name, "sh/").is_empty(), "bez treści poleceń");

    event(&mut app, 1, ClusterEvent::Status(ClusterStatus::Disconnected));
    reconnect(&mut app, 1);
    assert_eq!(sent(&mut rx), all, "po ponownym połączeniu");

    // Zmiana pola nie zrywa połączenia i działa od następnego.
    send(&mut app, Message::ClusterEdit(1));
    for (text, expected) in [("sh/dx 9", vec!["set/ve7cc", "sh/dx 9"]), ("", vec!["set/ve7cc"])] {
        send(&mut app, Message::ClusterField(ServerField::Commands, text.into()));
        assert_eq!(app.clusters[&1].status, ClusterStatus::Connected);
        assert!(app.clusters[&1].logged_in && sent(&mut rx).is_empty());
        event(&mut app, 1, ClusterEvent::Status(ClusterStatus::Disconnected));
        reconnect(&mut app, 1);
        assert_eq!(sent(&mut rx), expected);
    }
    let one = (Level::Info, entry.1.replace("2 login commands", "1 login command"));
    assert_eq!(journal(&name, "login command"), [entry.clone(), entry, one], "puste pole bez wpisu");
    done(app, path);
}

/// Pole z domyślną wartością jest na karcie Cluster, z objaśnieniem zapisu.
#[tokio::test]
async fn pole_polecen_na_karcie() {
    let (mut app, path, _) = app_with_servers().await;
    open_settings(&mut app, SettingsTab::Cluster);
    let size = settings_window(&app).1;
    for lang in [Lang::En, Lang::Pl] {
        set_lang(lang);
        let (found, _) = look(&app, size, None, None).await;
        found.text(&tr!("settings-cluster-commands"));
        assert!(found.texts.iter().any(|(_, t)| t.contains(r"\n")), "{lang:?}");
    }
    assert_eq!(app.settings.cluster.servers[0].login_commands, LOGIN_COMMANDS);
    done(app, path);
}

// ---- Format w dymku serwera -------------------------------------------------------------------

/// Scenariusze „Format spotów w dymku serwera” i „Rozpoznany format”.
#[tokio::test]
async fn format_w_dymku_serwera() {
    let (mut app, path, name) = app_with_servers().await;
    let places = texts(&app).await;
    assert_eq!(app.server_hint(1), None, "wyłączony");
    let _rx = connect(&mut app, 1);
    let _other = connect(&mut app, 2);
    let t = when();
    let cc11 = |call: &str| format!("CC11^14025.0^{call}^{}^CW^SP5ABC^230^269", t.cc11);
    let target = "Spoty z New QSO trafią do tego serwera. Inny serwer wskazuje się prawym przyciskiem myszy na jego nazwie.";
    let first = |app: &App| app.server_hint(1).unwrap();
    assert_eq!(first(&app), format!("Format spotów: jeszcze nieznany\n{target}"));
    assert_eq!(app.server_hint(2).unwrap(), "Format spotów: jeszcze nieznany");

    crate::applog::set_debug(true);
    receive(&mut app, 1, &format!("DX de SP5ABC:    14025.0  DL1ABC       CW up 1    {}", t.hour));
    assert_eq!(first(&app), format!("Format spotów: zwykły tekst\n{target}"));
    for call in ["DL2ABC", "DL3ABC", "DL4ABC"] {
        receive(&mut app, 1, &cc11(call));
    }
    receive(&mut app, 1, "Hello");
    crate::applog::set_debug(false);
    assert_eq!(first(&app), format!("Format spotów: CC11\n{target}"));
    assert_eq!(app.spots.spots().len(), 4, "oba formaty w jednym połączeniu");
    let entry = |format: &str| (Level::Debug, format!("Spot format of cluster {name} (dx.example.org:7300): {format}"));
    assert_eq!(journal(&name, "Spot format"), [entry("plain text"), entry("CC11")]);
    set_lang(Lang::En);
    assert!(first(&app).starts_with("Spot format: CC11\nSpots from New QSO"));
    set_lang(Lang::Pl);

    // Uszkodzona linia jest tylko w konsoli.
    receive(&mut app, 1, "CC11^14062.0^OK1ABC/P");
    assert_eq!((app.console.shown().last(), app.spots.spots().len()), (Some("CC11^14062.0^OK1ABC/P"), 4));

    assert_eq!(texts(&app).await, places, "nazwy się nie przesuwają");
    event(&mut app, 1, ClusterEvent::Status(ClusterStatus::Disconnected));
    assert_eq!(app.server_hint(1), None);
    event(&mut app, 1, ClusterEvent::Status(ClusterStatus::Connected));
    assert!(first(&app).starts_with("Format spotów: jeszcze nieznany"), "nowe połączenie");
    done(app, path);
}

// ---- Dymek spotu ------------------------------------------------------------------------------

/// „Spot w zwykłym tekście”, „Zwykły tekst bez lokatora” i „Lokator zgłaszającego w zwykłym tekście”.
#[tokio::test]
async fn dymek_zwyklego_tekstu() {
    let (mut app, path, name) = app_with_servers().await;
    set_cty(&mut app, cty());
    let _rx = connect(&mut app, 1);
    let t = when();
    receive(&mut app, 1, &format!("DX de IU1IMC:    14335.0  IU1PZX/P     SSB 59                         {}", t.hour));
    let lines = hint(&app, "IU1PZX/P");
    let route = lines[3].clone();
    assert!(route.starts_with("≈ ") && route.contains('°') && route.ends_with(" km"), "{route}");
    assert_eq!(lines[..6], [
        "IU1PZX/P   14335,0 kHz   20M   SSB".to_owned(),
        t.shown.clone(),
        "DX: Italy, EU, CQ 15, ITU 28".into(),
        route,
        "Zgłaszający: IU1IMC, Italy, EU, CQ 15, ITU 28".into(),
        format!("Serwer: {name}"),
    ]);

    // Bez własnej pozycji nie ma kierunku.
    let spot = app.spots.spots()[0].clone();
    assert!(!app.spot_hint(&spot, None, unix_now()).iter().any(|l| l.contains("km")));

    receive(&mut app, 1, &format!("DX de SP9XYZ:    14025.0  DL1ABC       tnx                            {} JO90", t.hour));
    let lines = hint(&app, "DL1ABC");
    assert!(lines[0].ends_with("CW (z częstotliwości)"), "{lines:?}");
    assert!(lines.iter().any(|l| l.starts_with("Zgłaszający: SP9XYZ, Poland, EU") && l.ends_with(", JO90")), "{lines:?}");
    done(app, path);
}

/// „Lokator w CC11” i „Brak listy krajów”, po polsku i angielsku.
#[tokio::test]
async fn dymek_cc11() {
    let (mut app, path, name) = app_with_servers().await;
    let _rx = connect(&mut app, 1);
    let t = when();
    let line = |call: &str, grid: &str| format!("CC11^14062.0^{call}^{}^CW SOTA OK/KR-001 POTA OK-0012^SP9ABC^503^269^W1NODE^28^15^29^16^^MA^Czech Republic^Polska^{grid}^KN09", t.cc11);
    let route = |from: &str, to: &str| {
        let (az, km) = oxilog_core::geo::bearing_distance(grid_center(from).unwrap(), grid_center(to).unwrap());
        format!("{az:.0}°  {km:.0} km")
    };
    set_cty(&mut app, None);
    receive(&mut app, 1, &line("OK1ABC/P", "JN89"));
    receive(&mut app, 1, &line("OK2ABC", "jn89"));
    receive(&mut app, 1, &line("OK3ABC", ""));
    assert_eq!(hint(&app, "OK1ABC/P")[..8], [
        "OK1ABC/P   14062,0 kHz   20M   CW".to_owned(),
        t.shown.clone(),
        "SOTA: OK/KR-001".into(),
        "DX: Czech Republic, CQ 15, ITU 28, JN89".into(),
        route("KN09", "JN89"),
        "Zgłaszający: SP9ABC, Polska, CQ 16, ITU 29, MA, KN09".into(),
        format!("Serwer: {name}"),
        "Węzeł: W1NODE".into(),
    ]);
    let approx = hint(&app, "OK2ABC");
    assert_eq!((approx[3].as_str(), approx[4].as_str()), ("DX: Czech Republic, CQ 15, ITU 28, ≈ JN89", format!("≈ {}", route("KN09", "JN89")).as_str()));
    assert!(!hint(&app, "OK3ABC").iter().any(|l| l.contains("km")), "bez lokatora i listy krajów");

    set_cty(&mut app, cty());
    let lines = hint(&app, "OK1ABC/P");
    assert!(lines[5].starts_with("Zgłaszający: SP9ABC, Poland, EU, CQ 15, ITU 28, MA"), "lista programu ma pierwszeństwo: {lines:?}");
    set_lang(Lang::En);
    let lines = hint(&app, "OK1ABC/P");
    assert!(lines[0].contains("14,062.0 kHz") && lines[5].starts_with("Spotter: ") && lines[6].starts_with("Server: ") && lines[7] == "Node: W1NODE", "{lines:?}");
    set_lang(Lang::Pl);
    done(app, path);
}

/// Dekod WSJT-X i zgłaszający, który jest usługą, a nie znakiem.
#[tokio::test]
async fn dymek_wsjtx_i_uslugi() {
    let (mut app, path, _) = app_with_servers().await;
    set_cty(&mut app, cty());
    let line = format!("DX de SOTAWATCH:  14074.0  JA1ABC  FT8  {}", when().hour);
    let (spot, _) = parse_line(&line, unix_now()).unwrap();
    app.spots.add(Spot { comment: "-12 dB CQ JA1ABC PM95".into(), sources: vec![SpotSource::Wsjtx], ..spot }, unix_now());
    let lines = hint(&app, "JA1ABC");
    assert_eq!(lines[0], "JA1ABC   14074,0 kHz   20M   FT8");
    assert!(!lines.iter().any(|l| l.contains("dB")), "bez komentarza: {lines:?}");
    assert!(lines.contains(&"Zgłaszający: SOTAWATCH".to_owned()) && lines.contains(&"Serwer: WSJT-X".to_owned()), "{lines:?}");
    done(app, path);
}

/// „Nowy kraj” i „Najpierw zwykły tekst, potem CC11”: oznaczenie SOTA powstaje od nowa.
#[tokio::test]
async fn oznaczenia_i_laczenie_danych() {
    let (mut app, path, name) = app_with_servers().await;
    super::integration::until(&mut app, |app| app.core.log.as_ref().is_some_and(|l| l.dxcc.is_loaded())).await;
    set_cty(&mut app, cty());
    let _rx = (connect(&mut app, 1), connect(&mut app, 2));
    let t = when();
    receive(&mut app, 1, &format!("DX de SP9ABC:    14062.0  JA1ABC/P     QRP portable up 5 SOTA JA/NN-0 {}", t.hour));
    let id = app.spots.spots()[0].id;
    assert_eq!(app.spot_marks[&id].sota, None);
    let lines = hint(&app, "JA1ABC/P");
    assert!(lines.ends_with(&["Nowy kraj".into(), "Nowe pasmo dla tego kraju".into(), "Nowa emisja dla tego kraju na tym paśmie".into()]), "{lines:?}");

    receive(&mut app, 2, &format!("CC11^14062.0^JA1ABC/P^{}^QRP portable up 5 SOTA JA/NN-001^SP9ABC-2^339^269^W1NODE^45^25^28^15^^^Japan^Poland^PM95^KN09", t.cc11));
    let [spot] = app.spots.spots() else { panic!("jeden wiersz") };
    assert_eq!((spot.id, spot.sota_ref.as_deref()), (id, Some("JA/NN-001")));
    assert_eq!(app.spot_marks[&id].sota, Some(crate::dxcc_state::Mark::New));
    let lines = hint(&app, "JA1ABC/P");
    assert_eq!((spot.comment.as_str(), lines[2].as_str()), ("QRP portable up 5 SOTA JA/NN-001", "SOTA: JA/NN-001"));
    assert!(lines[3].ends_with(", PM95") && lines.contains(&format!("Serwer: {name}, GB7DJK")), "{lines:?}");
    assert_eq!(lines.last().unwrap(), "Nowy szczyt SOTA");
    done(app, path);
}

/// Tryb Contest: punkty, mnożnik i duplikat, tak jak kolory wiersza.
#[tokio::test]
async fn oznaczenia_w_zawodach() {
    let (mut app, path, catalog) = app_in_test_contest_with("cq-ww-cw", &[]).await;
    set_lang(Lang::Pl);
    set_cty(&mut app, cty());
    assert!(crate::map::positions(&app).0.is_some(), "własna pozycja z profilu");
    let (spot, _) = parse_line(&format!("DX de SP9ABC: 14025.0 JA1ABC CW {}", when().hour), unix_now()).unwrap();
    app.spots.add(spot.clone(), unix_now());
    let look = app.spot_look(&spot);
    let names = ["Da punkty", "Nowy mnożnik", "Duplikat"];
    let shown: Vec<bool> = names.iter().map(|n| hint(&app, "JA1ABC").iter().any(|l| l == n)).collect();
    assert_eq!(shown, [look.marks.row.is_some(), look.multiplier, look.dupe]);
    assert!(look.marks.row.is_some() && look.multiplier, "{look:?}");
    drop(app);
    let _ = (std::fs::remove_file(path), std::fs::remove_dir_all(catalog));
}

/// „Nowy spot pod nieruchomym kursorem”, „Menu podręczne”, klik, dwuklik
/// i przewijanie przy otwartym dymku.
#[tokio::test]
async fn dymek_nad_wierszem() {
    let (mut app, path, _) = app_with_servers().await;
    // Menu tabeli działa tylko przy otwartym oknie Cluster.
    app.ws.open(WindowKind::Cluster);
    let _task = app.after_update();
    let _rx = connect(&mut app, 1);
    let t = when();
    let line = |call: &str, comment: &str| format!("CC11^14025.0^{call}^{}^{comment}^SP5ABC^230^269", t.cc11);
    for n in 0..40 {
        receive(&mut app, 1, &line(&format!("DL{n}ABC"), "CW").replace("14025.0", &format!("{}.0", 14_000 + n * 3)));
    }
    let mut window = Window::table(TABLE).await;
    // Pierwszy wiersz, pod nagłówkiem.
    let at = Point::new(200.0, crate::table::ROW_H * 1.5);
    let moved = mouse::Event::CursorMoved { position: at };
    window.mouse(&app, moved, at);
    assert!(window.hint_place(&app).is_none(), "dopiero po chwili");
    tokio::time::sleep(crate::ui::spot_hint::DELAY + Duration::from_millis(50)).await;
    window.mouse(&app, moved, at);
    let short = window.hint_place(&app).expect("dymek");
    let inside = |r: Rectangle| r.x >= 0.0 && r.y >= 0.0 && r.x + r.width <= TABLE.width && r.y + r.height <= TABLE.height;
    assert!(inside(short) && short.height > 60.0, "{short:?}");

    // Nowy spot zajmuje pierwszy wiersz, a kursor stoi.
    let time = unix_now();
    let (spot, _) = parse_line(&format!("{}^W1NODE^28^15^28^15^^^Czech Republic^Poland^JN89^KN09", line("OK9NEW", "CW")), time).unwrap();
    event(&mut app, 1, ClusterEvent::Received { lines: vec![], spots: vec![Spot { time, ..spot }], format: Some(SpotFormat::Cc11) });
    assert_eq!(app.cluster_spots()[0].dx_call, "OK9NEW");
    let new = window.hint_place(&app).expect("dymek nowego spotu");
    assert!(inside(new) && new.height > short.height, "{short:?} {new:?}");

    // Przewijanie i klikanie działa przez dymek.
    let wheel = |y: f32| mouse::Event::WheelScrolled { delta: mouse::ScrollDelta::Pixels { x: 0.0, y } };
    assert!(window.mouse(&app, wheel(-100.0), at).iter().any(|m| matches!(m, Message::Scrolled(TableId::Spots, y) if *y > 0.0)));
    window.mouse(&app, wheel(1000.0), at);
    let first = app.cluster_spots()[0].id;
    assert!(window.hint_place(&app).is_some());
    let clicks = [window.press(&mut app, mouse::Button::Left, at), window.press(&mut app, mouse::Button::Left, at)].concat();
    assert!(clicks.iter().any(|m| matches!(m, Message::SpotClick(id) if *id == first)), "{clicks:?}");
    assert!(clicks.iter().any(|m| matches!(m, Message::SpotOpen(id) if *id == first)), "{clicks:?}");

    // Prawy przycisk otwiera menu, a dymek znika.
    assert!(window.hint_place(&app).is_some());
    window.press(&mut app, mouse::Button::Right, at);
    assert!(app.cluster_menu.is_some());
    assert!(window.hint_place(&app).is_none_or(|r| r.width <= 10.0 && r.height <= 10.0), "pusty dymek");
    done(app, path);
}
