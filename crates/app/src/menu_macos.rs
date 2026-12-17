//! Natywny pasek menu macOS (muda) na górze ekranu.

use eframe::egui;
use std::sync::{Arc, mpsc};

use muda::accelerator::{Accelerator, Code, Modifiers};
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

use crate::app::MenuCommand;

/// Instaluje menu aplikacji. Polecenia trafiają kanałem do UI, które jest wybudzane.
/// Zwrócone menu musi żyć tak długo jak aplikacja.
pub fn install(tx: mpsc::Sender<MenuCommand>, ctx: egui::Context) -> Option<Menu> {
    let menu = Menu::new();
    let app = Submenu::with_items(
        "hamlog",
        true,
        &[
            &PredefinedMenuItem::about(Some("O programie hamlog"), None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(Some("Ukryj hamlog")),
            &PredefinedMenuItem::hide_others(Some("Ukryj pozostałe")),
            &PredefinedMenuItem::show_all(Some("Pokaż wszystkie")),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::quit(Some("Zakończ hamlog")),
        ],
    )
    .ok()?;
    let change_operator =
        MenuItem::new("Zmień operatora…", true, Some(Accelerator::new(Modifiers::META, Code::KeyO)));
    let operator = Submenu::with_items("Operator", true, &[&change_operator]).ok()?;
    menu.append_items(&[&app, &operator]).ok()?;
    menu.init_for_nsapp();

    let id = change_operator.id().clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        if event.id == id && tx.send(MenuCommand::ChangeOperator).is_ok() {
            ctx.request_repaint();
        }
    })));
    Some(menu)
}
