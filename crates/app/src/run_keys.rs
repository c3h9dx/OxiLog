//! Skróty Alt+Q (powrót do Run) i Alt+U (Run ↔ S&P) w trybie Contest
//! (add-contest-bandmap-jump D7). Muszą być zabrane przed polem tekstowym, bo ono wstawia
//! każdy znak, który niesie naciśnięcie, także z Altem. Na Windows i Linuksie robi to widżet
//! wokół zawartości okna, na macOS monitor zdarzeń AppKit, który wyprzedza też metodę
//! wprowadzania (martwe klawisze).

use crate::state::Command;

/// Polecenie dla litery naciśniętej z samym Altem. Z Ctrl to AltGr na Windows, a z Shift inny
/// skrót.
fn command(letter: char, alt_only: bool) -> Option<Command> {
    match letter.to_ascii_lowercase() {
        _ if !alt_only => None,
        'q' => Some(Command::ReturnToRun),
        'u' => Some(Command::ToggleRun),
        _ => None,
    }
}

#[cfg(target_os = "macos")]
pub use mac::{install, set_active};

#[cfg(target_os = "macos")]
mod mac {
    use std::ptr::NonNull;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;

    use block2::RcBlock;
    use objc2_app_kit::{NSEvent, NSEventMask, NSEventModifierFlags};

    use super::Command;

    static ACTIVE: AtomicBool = AtomicBool::new(false);

    /// Czy skróty mają teraz działać; poza tym Option wpisuje znaki jak zwykle.
    pub fn set_active(active: bool) {
        ACTIVE.store(active, Ordering::Relaxed);
    }

    /// Instaluje monitor naciśnięć na cały czas pracy programu. Polecenia idą tym samym
    /// kanałem co polecenia menu.
    pub fn install(tx: mpsc::Sender<Command>, wake: impl Fn() + 'static) {
        let handler = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
            // SAFETY: AppKit przekazuje zdarzenie ważne przez cały czas wywołania.
            let e = unsafe { event.as_ref() };
            let Some(cmd) = ACTIVE.load(Ordering::Relaxed).then(|| shortcut(e)).flatten() else {
                return event.as_ptr();
            };
            if !e.isARepeat() && tx.send(cmd).is_ok() {
                wake();
            }
            std::ptr::null_mut()
        });
        // SAFETY: blok zwraca otrzymane zdarzenie albo null.
        let monitor = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &handler) };
        if monitor.is_none() {
            crate::applog::warn("app", "Cannot install the Option+Q and Option+U shortcuts");
        }
    }

    fn shortcut(e: &NSEvent) -> Option<Command> {
        let letter = letter(e.charactersIgnoringModifiers()?.to_string().chars().next(), e.keyCode())?;
        super::command(letter, alt_only(e.modifierFlags()))
    }

    pub(super) fn alt_only(flags: NSEventModifierFlags) -> bool {
        let used = NSEventModifierFlags::Option | NSEventModifierFlags::Control | NSEventModifierFlags::Command | NSEventModifierFlags::Shift;
        flags & used == NSEventModifierFlags::Option
    }

    /// Litera bez modyfikatorów, a w układzie niełacińskim według położenia klawisza.
    pub(super) fn letter(c: Option<char>, key_code: u16) -> Option<char> {
        match (c, key_code) {
            (Some(c), _) if c.is_ascii() => Some(c),
            (_, 12) => Some('q'),
            (_, 32) => Some('u'),
            _ => None,
        }
    }
}

pub use widget::{RunKeys, Take};

mod widget {
    use iced::advanced::widget::{Operation, Tree, tree};
    use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer};
    use iced::{Element, Event, Length, Rectangle, Size, Vector, keyboard};

    use super::Command;
    use crate::app::Message;

    /// Klawisze zabierane przed zawartością okna.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Take {
        Nothing,
        /// Alt+Q i Alt+U; na macOS zabiera je monitor zdarzeń.
        #[cfg_attr(all(target_os = "macos", not(test)), allow(dead_code))]
        Shortcuts,
        /// Każde naciśnięcie: okno jest zablokowane przez okno dialogowe (add-dialog-window D5).
        All,
    }

    impl Take {
        pub fn when(self, active: bool) -> Self {
            if active { self } else { Self::Nothing }
        }
    }

    /// Zawartość okna, przed którą są zabierane klawisze `take`.
    pub struct RunKeys<'a, Theme, Renderer> {
        content: Element<'a, Message, Theme, Renderer>,
        take: Take,
    }

    impl<'a, Theme, Renderer> RunKeys<'a, Theme, Renderer> {
        pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>, take: Take) -> Self {
            Self { content: content.into(), take }
        }
    }

    /// Polecenie i czy to powtórzenie przytrzymanego klawisza.
    pub(super) fn shortcut(event: &Event) -> Option<(Command, bool)> {
        let Event::Keyboard(keyboard::Event::KeyPressed { key, physical_key, modifiers, repeat, .. }) = event else { return None };
        super::command(key.to_latin(*physical_key)?, *modifiers == keyboard::Modifiers::ALT).map(|cmd| (cmd, *repeat))
    }

    impl<Theme, Renderer: renderer::Renderer> Widget<Message, Theme, Renderer> for RunKeys<'_, Theme, Renderer> {
        fn tag(&self) -> tree::Tag {
            self.content.as_widget().tag()
        }

        fn state(&self) -> tree::State {
            self.content.as_widget().state()
        }

        fn children(&self) -> Vec<Tree> {
            self.content.as_widget().children()
        }

        fn diff(&self, tree: &mut Tree) {
            self.content.as_widget().diff(tree);
        }

        fn size(&self) -> Size<Length> {
            self.content.as_widget().size()
        }

        fn size_hint(&self) -> Size<Length> {
            self.content.as_widget().size_hint()
        }

        fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
            self.content.as_widget_mut().layout(tree, renderer, limits)
        }

        fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
            self.content.as_widget_mut().operate(tree, layout, renderer, operation);
        }

        fn update(
            &mut self,
            tree: &mut Tree,
            event: &Event,
            layout: Layout<'_>,
            cursor: mouse::Cursor,
            renderer: &Renderer,
            clipboard: &mut dyn Clipboard,
            shell: &mut Shell<'_, Message>,
            viewport: &Rectangle,
        ) {
            // Puszczenie klawisza i zmiana modyfikatorów przechodzą, żeby pola znały ich stan.
            if self.take == Take::All
                && matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }) | Event::InputMethod(_))
            {
                return;
            }
            if self.take == Take::Shortcuts
                && let Some((cmd, repeat)) = shortcut(event)
            {
                if !repeat {
                    shell.publish(Message::Cmd(cmd));
                }
                shell.capture_event();
                return;
            }
            self.content.as_widget_mut().update(tree, event, layout, cursor, renderer, clipboard, shell, viewport);
        }

        fn mouse_interaction(
            &self,
            tree: &Tree,
            layout: Layout<'_>,
            cursor: mouse::Cursor,
            viewport: &Rectangle,
            renderer: &Renderer,
        ) -> mouse::Interaction {
            self.content.as_widget().mouse_interaction(tree, layout, cursor, viewport, renderer)
        }

        fn draw(
            &self,
            tree: &Tree,
            renderer: &mut Renderer,
            theme: &Theme,
            style: &renderer::Style,
            layout: Layout<'_>,
            cursor: mouse::Cursor,
            viewport: &Rectangle,
        ) {
            self.content.as_widget().draw(tree, renderer, theme, style, layout, cursor, viewport);
        }

        fn overlay<'b>(
            &'b mut self,
            tree: &'b mut Tree,
            layout: Layout<'b>,
            renderer: &Renderer,
            viewport: &Rectangle,
            translation: Vector,
        ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
            self.content.as_widget_mut().overlay(tree, layout, renderer, viewport, translation)
        }
    }

    impl<'a, Theme: 'a, Renderer: renderer::Renderer + 'a> From<RunKeys<'a, Theme, Renderer>> for Element<'a, Message, Theme, Renderer> {
        fn from(keys: RunKeys<'a, Theme, Renderer>) -> Self {
            Element::new(keys)
        }
    }
}

#[cfg(test)]
mod tests {
    use iced::advanced::widget::{Tree, operation};
    use iced::advanced::{Layout, Shell, clipboard, layout, mouse};
    use iced::keyboard::{self, Modifiers, key};
    use iced::{Element, Event, Rectangle, Size, Theme};

    use super::*;
    use crate::app::Message;

    fn press(letter: &str, code: key::Code, modifiers: Modifiers) -> Event {
        let key = keyboard::Key::Character(letter.into());
        Event::Keyboard(keyboard::Event::KeyPressed {
            modified_key: key.clone(),
            key,
            physical_key: key::Physical::Code(code),
            location: keyboard::Location::Standard,
            modifiers,
            text: Some(letter.into()),
            repeat: false,
        })
    }

    #[test]
    fn rozpoznanie_skrotow_alt() {
        use key::Code::{KeyA, KeyQ, KeyU};
        let cmd = |letter, code, modifiers| widget::shortcut(&press(letter, code, modifiers)).map(|(cmd, _)| cmd);
        assert_eq!(cmd("q", KeyQ, Modifiers::ALT), Some(Command::ReturnToRun));
        assert_eq!(cmd("u", KeyU, Modifiers::ALT), Some(Command::ToggleRun));
        assert_eq!(cmd("U", KeyU, Modifiers::ALT), Some(Command::ToggleRun), "Caps Lock");
        assert_eq!(cmd("й", KeyQ, Modifiers::ALT), Some(Command::ReturnToRun), "układ niełaciński");
        assert_eq!(cmd("a", KeyA, Modifiers::ALT), None);
        for modifiers in [Modifiers::empty(), Modifiers::SHIFT, Modifiers::CTRL, Modifiers::ALT | Modifiers::CTRL, Modifiers::ALT | Modifiers::SHIFT] {
            assert_eq!(cmd("q", KeyQ, modifiers), None, "{modifiers:?}");
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn rozpoznanie_skrotow_option() {
        use objc2_app_kit::NSEventModifierFlags as Flags;
        assert!(mac::alt_only(Flags::Option) && mac::alt_only(Flags::Option | Flags::CapsLock));
        for flags in [Flags::empty(), Flags::Option | Flags::Control, Flags::Option | Flags::Shift, Flags::Option | Flags::Command] {
            assert!(!mac::alt_only(flags), "{flags:?}");
        }
        assert_eq!(mac::letter(Some('q'), 0), Some('q'));
        assert_eq!(mac::letter(Some('г'), 32), Some('u'));
        assert_eq!(mac::letter(None, 12), Some('q'), "martwy klawisz");
        assert_eq!(mac::letter(Some('ф'), 0), None);
    }

    /// Komunikaty z naciśnięcia, gdy kursor jest w polu tekstowym.
    fn typed(active: bool, event: &Event) -> Vec<Message> {
        let field = iced::widget::text_input("", "DL1ABC").id("pole").on_input(Message::OpNew);
        let mut root: Element<'_, Message, Theme, ()> = RunKeys::new(field, Take::Shortcuts.when(active)).into();
        let mut tree = Tree::new(&root);
        let node = root.as_widget_mut().layout(&mut tree, &(), &layout::Limits::new(Size::ZERO, Size::new(200.0, 40.0)));
        let layout = Layout::new(&node);
        root.as_widget_mut().operate(&mut tree, layout, &(), &mut operation::focusable::focus::<()>("pole".into()));
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        root.as_widget_mut().update(&mut tree, event, layout, mouse::Cursor::Unavailable, &(), &mut clipboard::Null, &mut shell, &Rectangle::with_size(Size::new(200.0, 40.0)));
        assert!(shell.is_event_captured());
        messages
    }

    #[test]
    fn skrot_nie_wpisuje_znaku_do_pola() {
        let alt_u = press("u", key::Code::KeyU, Modifiers::ALT);
        assert!(matches!(typed(true, &alt_u)[..], [Message::Cmd(Command::ToggleRun)]));
        assert!(matches!(typed(false, &alt_u)[..], [Message::OpNew(_)]), "nieaktywny skrót nie zmienia pisania");
        assert!(matches!(typed(true, &press("u", key::Code::KeyU, Modifiers::empty()))[..], [Message::OpNew(_)]));
    }
}
