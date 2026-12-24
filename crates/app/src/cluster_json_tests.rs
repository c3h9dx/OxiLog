//! Wybór formatu spotów i format JSON (add-cluster-json): scenariusze `dx-cluster` i `app-log`.

use iced::Point;
use oxilog_core::cluster_json::JsonReader;
use oxilog_core::spot::SpotFormat;

use super::cluster_cc11_tests::{app_with_servers, connect, cty, done, event, hint, journal, reconnect, sent, set_cty};
use super::column_menu_tests::send;
use super::settings_tabs_tests::{click_at, look, open_settings, settings_window};
use super::*;
use crate::applog::Level;
use crate::cluster::{ClusterEvent, ClusterStatus, FormatChoice};
use crate::i18n::set_lang;

/// Rekord spotu sprzed dwóch minut; `head` to pola od częstotliwości do prędkości CW, `rest` od
/// programów do pewności, `path` od propagacji do Club Log.
fn record(kind: &str, call: &str, head: &str, rest: &str, path: &str) -> String {
    let nanos = (unix_now() - 120) * 1_000_000_000;
    format!(r#"["{kind}",7,"{nanos}",{head},{rest},["{call}",291,"United States","NA",5,8,"CT","FN31",true,"FN",2],["K1ABC",291,"Stany","NA",5,8,"MA","FN42",false,"FN",2],false,{path}]"#)
}

fn skimmer(call: &str) -> String {
    record("s", call, r#"14025.00,null,"20m","CW","source_explicit",18,"CQ",["24 WPM"]"#, r#"[],"RBN",null,false,false,null,null"#, "null,null,null,null")
}

/// Linia serwera przetworzona tak jak w zadaniu połączenia.
fn receive(app: &mut App, id: u32, line: &str) {
    let r = JsonReader::default().read(line).unwrap();
    let format = r.spot.is_some().then_some(SpotFormat::Json);
    event(app, id, ClusterEvent::Received { lines: r.lines, spots: r.spot.into_iter().collect(), format });
}

/// „Domyślny format”, „JSON”, „DX”, „Zmiana przy połączeniu” i wpisy INFO.
#[tokio::test]
async fn polecenie_formatu() {
    let (mut app, path, name) = app_with_servers().await;
    let mut rx = connect(&mut app, 1);
    assert_eq!(sent(&mut rx), ["set/ve7cc", "sh/dx 5"]);
    send(&mut app, Message::ClusterEdit(1));
    for (format, first) in [(FormatChoice::Json, Some("SET JSON ON VERSION 1")), (FormatChoice::Dx, None)] {
        send(&mut app, Message::ClusterFormat(format));
        assert_eq!(app.clusters[&1].status, ClusterStatus::Connected);
        assert!(app.clusters[&1].logged_in && sent(&mut rx).is_empty(), "działa od następnego połączenia");
        event(&mut app, 1, ClusterEvent::Status(ClusterStatus::Disconnected));
        reconnect(&mut app, 1);
        assert_eq!(sent(&mut rx), first.into_iter().chain(["sh/dx 5"]).collect::<Vec<_>>());
    }
    let console: Vec<&str> = app.console.shown().collect();
    assert!(console.contains(&"> SET JSON ON VERSION 1"), "{console:?}");
    let asked = |f: &str| (Level::Info, format!("Requested {f} spots from cluster {name} (dx.example.org:7300)"));
    assert_eq!(journal(&name, "Requested"), [asked("CC11"), asked("JSON")], "DX bez wpisu");

    // DX i puste pole: serwer dostaje tylko znak.
    send(&mut app, Message::ClusterField(ServerField::Commands, String::new()));
    let before = journal(&name, "login command").len();
    event(&mut app, 1, ClusterEvent::Status(ClusterStatus::Disconnected));
    reconnect(&mut app, 1);
    assert!(sent(&mut rx).is_empty());
    assert_eq!((journal(&name, "login command").len(), journal(&name, "Requested").len()), (before, 2));
    done(app, path);
}

/// Trzy przyciski na karcie; kliknięcie zmienia format wybranego serwera.
#[tokio::test]
async fn wybor_na_karcie() {
    let (mut app, path, _) = app_with_servers().await;
    open_settings(&mut app, SettingsTab::Cluster);
    let size = settings_window(&app).1;
    for lang in [Lang::En, Lang::Pl] {
        set_lang(lang);
        let (found, _) = look(&app, size, None, None).await;
        found.text(&tr!("settings-cluster-format"));
    }
    assert_eq!(app.settings.cluster.servers[0].spot_format, FormatChoice::Cc11);
    // Kliknięcia wzdłuż wiersza: przyciski stoją w kolejności DX, CC11, JSON.
    let label = look(&app, size, None, None).await.0.text(&tr!("settings-cluster-format"));
    let mut clicked = Vec::new();
    for x in (0..40).map(|n| label.x + label.width + n as f32 * 8.0).take_while(|x| *x < size.width) {
        for m in click_at(&app, size, Point::new(x, label.center_y())).await {
            if let Message::ClusterFormat(format) = m {
                clicked.push(format);
                send(&mut app, m);
                assert_eq!(app.settings.cluster.servers[0].spot_format, format);
            }
        }
    }
    clicked.dedup();
    assert_eq!(clicked, FormatChoice::ALL);
    assert_eq!(app.settings.cluster.servers[1].spot_format, FormatChoice::Cc11, "drugi serwer bez zmian");
    done(app, path);
}

/// „Spoty JSON”, „Rozpoznany format” i konsola bez surowych rekordów.
#[tokio::test]
async fn format_json() {
    let (mut app, path, name) = app_with_servers().await;
    let _rx = connect(&mut app, 1);
    crate::applog::set_debug(true);
    for call in ["W1AW", "W2AW", "W3AW"] {
        receive(&mut app, 1, &skimmer(call));
    }
    receive(&mut app, 1, r#"["text","Spot refused: bad frequency"]"#);
    receive(&mut app, 1, r#"["keepalive"]"#);
    crate::applog::set_debug(false);
    assert!(app.server_hint(1).unwrap().starts_with("Format spotów: JSON\n"));
    assert_eq!(journal(&name, "Spot format"), [(Level::Debug, format!("Spot format of cluster {name} (dx.example.org:7300): JSON"))]);
    let console: Vec<&str> = app.console.shown().collect();
    let [.., spot, reply] = console.as_slice() else { panic!("{console:?}") };
    assert!(spot.starts_with("DX de K1ABC:  14025.0  W3AW  CW 18 dB 24 WPM CQ  "), "{spot}");
    assert_eq!(*reply, "Spot refused: bad frequency");
    set_lang(Lang::En);
    assert!(app.server_hint(1).unwrap().starts_with("Spot format: JSON"));
    set_lang(Lang::Pl);
    done(app, path);
}

/// „Spot z automatu”, „Spot człowieka z oceną”, „Spot z sh/dx” i „Pochodzenie emisji”.
#[tokio::test]
async fn dymek_json() {
    let (mut app, path, _) = app_with_servers().await;
    set_cty(&mut app, None);
    let _rx = connect(&mut app, 1);
    receive(&mut app, 1, &skimmer("W1AW"));
    let lines = hint(&app, "W1AW");
    assert_eq!(lines[0], "W1AW   14025,0 kHz   20M   CW (podana przez źródło)");
    assert_eq!(lines[2..5], ["Zgłoszenie: automat (RBN)", "Raport: 18 dB, 24 WPM", "DX: United States, NA, CQ 5, ITU 8, CT, ≈ FN31"]);
    assert!(lines.iter().any(|l| l == "Zgłaszający: K1ABC, Stany, NA, CQ 5, ITU 8, MA, FN42"), "{lines:?}");

    let human = r#"["POTA"],"MANUAL",null,true,true,"V",87"#;
    receive(&mut app, 1, &record("s", "W2AW", r#"14116.19,14116.125,"20m","USB","recent_evidence",59,"tnx",[]"#, human, r#""HIGH",">",45,"band_mode""#));
    let lines = hint(&app, "W2AW");
    assert_eq!(lines[0], "W2AW   14116,2 kHz   20M   SSB (z niedawnych spotów)");
    assert_eq!(lines[2..9], [
        "Zgłoszenie: człowiek (MANUAL), radiolatarnia",
        "Raport: 59",
        "Pewność znaku: dobrze potwierdzony (87%)",
        "Propagacja: dobra",
        "Programy: POTA",
        "Częstotliwość zmierzona: 14116,125 kHz",
        "Club Log: 45. miejsce na liście poszukiwanych na tym paśmie i w tej emisji",
    ]);
    set_lang(Lang::En);
    let lines = hint(&app, "W2AW");
    assert!(lines[0].ends_with("SSB (from recent spots)"));
    assert_eq!(lines[2..9], [
        "Reported by: human (MANUAL), beacon",
        "Report: 59",
        "Call confidence: strongly confirmed (87%)",
        "Propagation: good",
        "Programmes: POTA",
        "Measured frequency: 14116.125 kHz",
        "Club Log: no. 45 on the most wanted list for this band and mode",
    ]);
    set_lang(Lang::Pl);

    // Wiersz sh/dx nie ma pochodzenia emisji ani propagacji.
    receive(&mut app, 1, &record("h", "W3AW", r#"14025.00,null,"20m","CW",null,18,"CQ",[]"#, r#"[],"RBN",null,false,false,null,null"#, "null,null,3,\"world\""));
    let lines = hint(&app, "W3AW");
    assert!(lines[0].ends_with("   CW") && !lines.iter().any(|l| l.starts_with("Propagacja")), "{lines:?}");
    assert!(lines.contains(&"Club Log: 3. miejsce na liście poszukiwanych".to_owned()), "{lines:?}");

    // Emisja zgadnięta przez serwer.
    receive(&mut app, 1, &record("s", "W4AW", r#"14205.00,null,"20m","USB","regional_voice_default",null,"",[]"#, r#"[],"PEER",null,true,false,null,null"#, r#""INSUFFICIENT",null,null,null"#));
    let lines = hint(&app, "W4AW");
    assert!(lines[0].ends_with("SSB (z częstotliwości)") && !lines.iter().any(|l| l.starts_with("Propagacja")), "{lines:?}");

    // Kraj z listy programu ma pierwszeństwo.
    set_cty(&mut app, cty());
    assert!(hint(&app, "W4AW").iter().any(|l| l.starts_with("Zgłaszający: K1ABC, United States, NA, ")));
    done(app, path);
}

/// Każda litera pewności i klasa propagacji ma opis w obu językach.
#[tokio::test]
async fn opisy_ocen() {
    let (mut app, path, _) = app_with_servers().await;
    let _rx = connect(&mut app, 1);
    let grades = [("?", "HIGH"), ("S", "MEDIUM"), ("P", "LOW"), ("V", "UNLIKELY"), ("C", "CLOSED"), ("B", "HIGH")];
    for (n, (conf, class)) in grades.iter().enumerate() {
        let rest = format!(r#"[],"RBN",null,false,false,"{conf}",null"#);
        receive(&mut app, 1, &record("s", &format!("W{n}AW"), r#"14025.00,null,"20m","CW",null,1,"",[]"#, &rest, &format!(r#""{class}",null,null,null"#)));
    }
    let shown = |app: &App| -> Vec<String> { (0..6).map(|n| hint(app, &format!("W{n}AW"))[4..6].join("; ")).collect() };
    assert_eq!(shown(&app), [
        "Pewność znaku: słabo potwierdzony; Propagacja: dobra",
        "Pewność znaku: częściowo potwierdzony; Propagacja: średnia",
        "Pewność znaku: potwierdzony; Propagacja: słaba",
        "Pewność znaku: dobrze potwierdzony; Propagacja: mało prawdopodobna",
        "Pewność znaku: poprawiony przez serwer; Propagacja: zamknięta",
        "Pewność znaku: poprawka serwera odrzucona; Propagacja: dobra",
    ]);
    set_lang(Lang::En);
    assert_eq!(shown(&app), [
        "Call confidence: little support; Propagation: good",
        "Call confidence: some support; Propagation: fair",
        "Call confidence: confirmed; Propagation: weak",
        "Call confidence: strongly confirmed; Propagation: unlikely",
        "Call confidence: corrected by the server; Propagation: closed",
        "Call confidence: server correction rejected; Propagation: good",
    ]);
    set_lang(Lang::Pl);
    done(app, path);
}
