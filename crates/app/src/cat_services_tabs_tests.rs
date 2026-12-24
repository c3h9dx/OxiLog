//! Karta CAT i tabela lokalizacji TQSL (simplify-cat-and-services-settings), na prawdziwym widoku
//! okna Ustawień.

use iced::Rectangle;

use super::column_menu_tests::{boot, send};
use super::integration::log_count;
use super::cluster_radio_tabs_tests::Ui;
use super::settings_tabs_tests::{done, look, open_settings, settings_window};
use super::*;
use crate::applog::Level::{Info, Warn};
use crate::i18n::set_lang;
use crate::lotw::LotwLocation;
use crate::lotw::tests::{fake_env, sample_data};
use crate::rig::{RigConnection, RigEvent, RigState};

const MODES: [WindowMode; 2] = [WindowMode::Single, WindowMode::Multi];

async fn texts(app: &App) -> Vec<String> {
    look(app, settings_window(app).1, None, None).await.0.texts.into_iter().map(|(_, t)| t).collect()
}

// ---- Karta CAT ------------------------------------------------------------------------------

/// Kliknięcie pozycji listy „Sposób sterowania”: 0 to Brak, 1 rigctld, 2 Bezpośrednio. Przyciski
/// wyboru nie zgłaszają swojego tekstu, więc położenie wynika z nagłówka nad nimi.
async fn choose(app: &mut App, n: u8) {
    let size = settings_window(app).1;
    let heading = look(app, size, None, None).await.0.text(&tr!("settings-rig-connection"));
    let at = Point::new(heading.x + 40.0, heading.center_y() + (heading.height + 6.0) * f32::from(n + 1));
    Ui::new(size).await.click(app, at);
}

/// „Włączenie sterowania”, „Wyłączenie sterowania” i „Powrót do poprzedniego sposobu”.
#[tokio::test]
async fn sposob_sterowania() {
    for mode in MODES {
        let (mut app, path, _) = boot(mode).await;
        let host = format!("rig-{}", Uuid::now_v7().simple());
        app.settings.rig.host = host.clone();
        open_settings(&mut app, SettingsTab::Radio);
        let hidden = [tr!("settings-rig-host"), tr!("settings-rig-model"), tr!("settings-rig-poll")];
        assert!(texts(&app).await.iter().all(|t| !hidden.contains(t)), "Brak: bez parametrów");
        assert!(!app.rig_active());

        choose(&mut app, 1).await;
        assert!(app.rig_active());
        assert_eq!(log_count(Info, "rig", &[&format!("Radio control enabled (rigctld {host}:4532)")]), 1);
        let shown = texts(&app).await;
        assert!(shown.contains(&hidden[0]) && shown.contains(&hidden[2]) && !shown.contains(&hidden[1]));
        send(&mut app, Message::Rig(RigEvent::State(RigState { freq_hz: 14_025_000, mode: "CW".into() })));
        assert!(app.rig_state.is_some());

        let before = log_count(Info, "rig", &["Radio control disabled"]);
        choose(&mut app, 0).await;
        assert!(!app.settings.rig.enabled && !app.rig_active() && app.rig_state.is_none());
        assert!(log_count(Info, "rig", &["Radio control disabled"]) > before);
        assert!(texts(&app).await.iter().all(|t| !hidden.contains(t)));

        choose(&mut app, 1).await;
        assert!(app.rig_active() && app.settings.rig.host == host);
        done(app, path);
    }
}

/// Zapisany plik z wyłączonym sterowaniem i połączeniem bezpośrednim to nadal „Brak”.
#[test]
fn wylaczone_sterowanie_w_pliku() {
    let s: Settings = ron::from_str("(rig: (enabled: false, connection: Direct, model: Some(1)))").unwrap();
    let app = App::boot_with(s.upgraded(Lang::Pl), None).0;
    assert!(!app.rig_active());
    assert_eq!((app.settings.rig.connection, app.settings.rig.model), (RigConnection::Direct, Some(1)));
}

/// „Pierwszy wybór sposobu”, a bez biblioteki (`OXILOG_HAMLIB=/nie/ma`) „Program bez Hamlib”.
#[tokio::test]
async fn polaczenie_bezposrednie_bez_modelu() {
    for mode in MODES {
        let (mut app, path, _) = boot(mode).await;
        let device = format!("/dev/rig-{}", Uuid::now_v7().simple());
        app.settings.rig.device = device.clone();
        open_settings(&mut app, SettingsTab::Radio);
        if let Err(why) = crate::hamlib::library() {
            assert!(texts(&app).await.contains(&why.describe()));
            send(&mut app, Message::RigControl(Some(RigConnection::Direct)));
            assert!(!app.settings.rig.enabled, "bez biblioteki niedostępne");
            choose(&mut app, 1).await;
            assert!(app.rig_active());
            done(app, path);
            continue;
        }
        // Radio połączone innym sposobem: po zmianie program nie trzyma jego stanu.
        send(&mut app, Message::RigControl(Some(RigConnection::Rigctld)));
        let state = RigState { freq_hz: 14_025_000, mode: "CW".into() };
        send(&mut app, Message::Rig(RigEvent::State(state.clone())));
        choose(&mut app, 2).await;
        assert!(app.settings.rig.enabled && !app.rig_active(), "czeka na model");
        send(&mut app, Message::Rig(RigEvent::State(state)));
        send(&mut app, Message::Rig(RigEvent::Disconnected));
        assert!(app.rig_state.is_none(), "spóźnione zdarzenia poprzedniego zadania");
        assert!(texts(&app).await.contains(&tr!("settings-rig-model-choose")));
        assert_eq!(log_count(Warn, "rig", &[&device]), 0);

        send(&mut app, Message::RigModel(1));
        assert!(app.rig_active());
        assert!(!texts(&app).await.contains(&tr!("settings-rig-model-choose")));
        done(app, path);
    }
}

// ---- Tabela lokalizacji TQSL ----------------------------------------------------------------

/// Karta Serwisy z lokalizacjami z danych testowych, zmienionymi przez `edit`.
async fn services_app(mode: WindowMode, edit: impl Fn(&mut Vec<LotwLocation>)) -> (App, PathBuf) {
    let (mut app, path, _) = boot(mode).await;
    open_settings(&mut app, SettingsTab::Services);
    let mut probe = crate::lotw::probe(&fake_env(None, sample_data()), None);
    edit(&mut probe.locations);
    app.tqsl = Some(Arc::new(probe));
    (app, path)
}

/// Komórki nagłówka i wierszy tabeli, z położeniem.
async fn table(app: &App) -> Vec<Vec<(Rectangle, String)>> {
    let found = look(app, settings_window(app).1, None, None).await.0.texts;
    let from = found.iter().position(|(_, t)| *t == tr!("settings-lotw-locations")).unwrap() + 1;
    let to = found.iter().position(|(_, t)| *t == tr!("settings-lotw-locations-note")).unwrap();
    let mut rows: Vec<Vec<(Rectangle, String)>> = Vec::new();
    for cell in &found[from..to] {
        match rows.last_mut() {
            Some(row) if row[0].0.y == cell.0.y => row.push(cell.clone()),
            _ => rows.push(vec![cell.clone()]),
        }
    }
    rows
}

fn words(row: &[(Rectangle, String)]) -> Vec<&str> {
    row.iter().map(|(_, t)| t.as_str()).collect()
}

/// „Dwie lokalizacje w tabeli”.
#[tokio::test]
async fn dwie_lokalizacje_w_tabeli() {
    for mode in MODES {
        let (app, path) = services_app(mode, |l| {
            l.truncate(2);
            let second = &mut l[1];
            second.certificates.clear();
            (second.location.cqz, second.location.ituz) = (None, None);
            second.location.iota.clear();
        })
        .await;
        let rows = table(&app).await;
        assert_eq!(rows.len(), 3);
        assert_eq!(words(&rows[0]), ["Nazwa", "Znak", "Lokator", "DXCC", "CQ", "ITU", "IOTA", "Certyfikat"]);
        assert_eq!(words(&rows[1]), ["Dom", "SP9ABC", "KN09ab", "269", "15", "28", "—", "ważny"]);
        let second = words(&rows[2]);
        assert_eq!((second[0], second[1], &second[3..]), ("Działka", "SP9ABC/P", &["269", "—", "—", "—", "brak"][..]));
        done(app, path);
    }
}

/// „Lokalizacja ze stanem” i „Długa nazwa”: wszystkie kolumny mieszczą się w obu językach.
#[tokio::test]
async fn stan_i_dluga_nazwa_w_tabeli() {
    for mode in MODES {
        let (app, path) = services_app(mode, |l| {
            l.truncate(2);
            l[1].location.name = "Bardzo długa nazwa lokalizacji stacji w stanie Connecticut".into();
            l[1].location.call = "W1AW".into();
            l[1].location.dxcc = 291;
            l[1].location.state = "CT".into();
            l[1].certificates.clear();
        })
        .await;
        let size = settings_window(&app).1;
        for lang in [Lang::En, Lang::Pl] {
            set_lang(lang);
            let rows = table(&app).await;
            assert_eq!(rows.len(), 3);
            assert!(rows.iter().all(|r| r.len() == 9), "{rows:?}");
            assert_eq!((words(&rows[1])[7], words(&rows[2])[7]), ("—", "CT"));
            let name = &rows[2][0];
            assert!(name.1.ends_with('…') && name.0.height == rows[1][0].0.height, "{name:?}");
            assert_eq!(rows[1][0].1, "Dom");
            for row in &rows {
                assert!(row.windows(2).all(|c| c[0].0.x + c[0].0.width <= c[1].0.x), "{row:?}");
                let last = row.last().unwrap().0;
                assert!(last.x + last.width <= size.width - 16.0, "{mode:?}");
                assert!(row[1..].iter().all(|(_, t)| !t.ends_with('…')), "{row:?}");
            }
        }
        done(app, path);
    }
}
