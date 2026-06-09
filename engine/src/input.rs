//! Terminal input collection.

use std::{io, time::Duration};

use crossterm::event::{self, Event, KeyCode as CrosstermKeyCode};

/// Input events exposed by the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputEvent {
    /// A keyboard event.
    Key(KeyEvent),
    /// A terminal resize event.
    Resize { width: u16, height: u16 },
}

/// Keyboard input without gameplay meaning attached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyEvent {
    /// The key that was pressed.
    pub code: KeyCode,
    /// Modifier keys active for this event.
    pub modifiers: KeyModifiers,
}

/// Engine-owned keyboard key representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyCode {
    Backspace,
    Enter,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Tab,
    BackTab,
    Delete,
    Insert,
    F(u8),
    Char(char),
    Esc,
    Null,
}

/// Keyboard modifier state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyModifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
}

/// Collects all currently available terminal input events without blocking.
pub fn poll_events() -> io::Result<Vec<InputEvent>> {
    let mut input_events = Vec::new();

    while poll_available()? {
        if let Some(input_event) = to_input_event(event::read()?) {
            input_events.push(input_event);
        }
    }

    Ok(input_events)
}

fn poll_available() -> io::Result<bool> {
    match event::poll(Duration::ZERO) {
        Ok(available) => Ok(available),
        Err(error) if input_reader_is_unavailable(&error) => Ok(false),
        Err(error) => Err(error),
    }
}

fn input_reader_is_unavailable(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::Other
        && error
            .to_string()
            .contains("Failed to initialize input reader")
}

fn to_input_event(event: Event) -> Option<InputEvent> {
    match event {
        Event::Key(key_event) => Some(InputEvent::Key(KeyEvent {
            code: to_key_code(key_event.code),
            modifiers: KeyModifiers {
                shift: key_event.modifiers.contains(event::KeyModifiers::SHIFT),
                control: key_event.modifiers.contains(event::KeyModifiers::CONTROL),
                alt: key_event.modifiers.contains(event::KeyModifiers::ALT),
            },
        })),
        Event::Resize(width, height) => Some(InputEvent::Resize { width, height }),
        Event::FocusGained | Event::FocusLost | Event::Mouse(_) | Event::Paste(_) => None,
    }
}

fn to_key_code(code: CrosstermKeyCode) -> KeyCode {
    match code {
        CrosstermKeyCode::Backspace => KeyCode::Backspace,
        CrosstermKeyCode::Enter => KeyCode::Enter,
        CrosstermKeyCode::Left => KeyCode::Left,
        CrosstermKeyCode::Right => KeyCode::Right,
        CrosstermKeyCode::Up => KeyCode::Up,
        CrosstermKeyCode::Down => KeyCode::Down,
        CrosstermKeyCode::Home => KeyCode::Home,
        CrosstermKeyCode::End => KeyCode::End,
        CrosstermKeyCode::PageUp => KeyCode::PageUp,
        CrosstermKeyCode::PageDown => KeyCode::PageDown,
        CrosstermKeyCode::Tab => KeyCode::Tab,
        CrosstermKeyCode::BackTab => KeyCode::BackTab,
        CrosstermKeyCode::Delete => KeyCode::Delete,
        CrosstermKeyCode::Insert => KeyCode::Insert,
        CrosstermKeyCode::F(number) => KeyCode::F(number),
        CrosstermKeyCode::Char(character) => KeyCode::Char(character),
        CrosstermKeyCode::Esc => KeyCode::Esc,
        CrosstermKeyCode::Null => KeyCode::Null,
        CrosstermKeyCode::CapsLock
        | CrosstermKeyCode::ScrollLock
        | CrosstermKeyCode::NumLock
        | CrosstermKeyCode::PrintScreen
        | CrosstermKeyCode::Pause
        | CrosstermKeyCode::Menu
        | CrosstermKeyCode::KeypadBegin
        | CrosstermKeyCode::Media(_)
        | CrosstermKeyCode::Modifier(_) => KeyCode::Null,
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{
        Event, KeyCode as CrosstermKeyCode, KeyEvent as CrosstermKeyEvent,
        KeyModifiers as CrosstermKeyModifiers,
    };

    use super::{InputEvent, KeyCode, KeyEvent, KeyModifiers};

    #[test]
    fn converts_keyboard_events_without_gameplay_mapping() {
        let event = Event::Key(CrosstermKeyEvent::new(
            CrosstermKeyCode::Char('w'),
            CrosstermKeyModifiers::CONTROL | CrosstermKeyModifiers::SHIFT,
        ));

        assert_eq!(
            super::to_input_event(event),
            Some(InputEvent::Key(KeyEvent {
                code: KeyCode::Char('w'),
                modifiers: KeyModifiers {
                    shift: true,
                    control: true,
                    alt: false,
                },
            }))
        );
    }

    #[test]
    fn converts_resize_events() {
        assert_eq!(
            super::to_input_event(Event::Resize(100, 40)),
            Some(InputEvent::Resize {
                width: 100,
                height: 40,
            })
        );
    }

    #[test]
    fn ignores_non_phase_three_events() {
        assert_eq!(super::to_input_event(Event::FocusGained), None);
    }
}
