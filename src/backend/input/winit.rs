//! `winit` + `imgui-winit-support` keyboard and event-loop integration (`feature = "winit"`).

use super::{InputHandler, KeyHandleResult, KeyInputEvent, Modifiers, PhysicalKey};
use imgui::Io;
use imgui_winit_support::WinitPlatform;
use winit::event::{ElementState, Event, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey as WinitPhysicalKey};
use winit::window::Window;

/// Outcome returned by [`InputHandler::handle_winit_event`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WinitInputOutcome {
    /// Result of keyboard processing if the event was a `WindowEvent::KeyboardInput`.
    pub key: Option<KeyHandleResult>,
    /// New physical inner size `(width, height)` when `WindowEvent::Resized` fires.
    pub resized: Option<(u32, u32)>,
    /// `true` when `WindowEvent::CloseRequested` fired.
    pub close_requested: bool,
}

impl PhysicalKey {
    /// Converts a `winit::keyboard::KeyCode` into a layout-independent [`PhysicalKey`].
    #[inline]
    pub const fn from_winit_keycode(code: KeyCode) -> Option<Self> {
        match code {
            KeyCode::KeyA => Some(Self::A),
            KeyCode::KeyB => Some(Self::B),
            KeyCode::KeyC => Some(Self::C),
            KeyCode::KeyD => Some(Self::D),
            KeyCode::KeyE => Some(Self::E),
            KeyCode::KeyF => Some(Self::F),
            KeyCode::KeyG => Some(Self::G),
            KeyCode::KeyH => Some(Self::H),
            KeyCode::KeyI => Some(Self::I),
            KeyCode::KeyJ => Some(Self::J),
            KeyCode::KeyK => Some(Self::K),
            KeyCode::KeyL => Some(Self::L),
            KeyCode::KeyM => Some(Self::M),
            KeyCode::KeyN => Some(Self::N),
            KeyCode::KeyO => Some(Self::O),
            KeyCode::KeyP => Some(Self::P),
            KeyCode::KeyQ => Some(Self::Q),
            KeyCode::KeyR => Some(Self::R),
            KeyCode::KeyS => Some(Self::S),
            KeyCode::KeyT => Some(Self::T),
            KeyCode::KeyU => Some(Self::U),
            KeyCode::KeyV => Some(Self::V),
            KeyCode::KeyW => Some(Self::W),
            KeyCode::KeyX => Some(Self::X),
            KeyCode::KeyY => Some(Self::Y),
            KeyCode::KeyZ => Some(Self::Z),
            KeyCode::Digit0 => Some(Self::Digit0),
            KeyCode::Digit1 => Some(Self::Digit1),
            KeyCode::Digit2 => Some(Self::Digit2),
            KeyCode::Digit3 => Some(Self::Digit3),
            KeyCode::Digit4 => Some(Self::Digit4),
            KeyCode::Digit5 => Some(Self::Digit5),
            KeyCode::Digit6 => Some(Self::Digit6),
            KeyCode::Digit7 => Some(Self::Digit7),
            KeyCode::Digit8 => Some(Self::Digit8),
            KeyCode::Digit9 => Some(Self::Digit9),
            KeyCode::Enter | KeyCode::NumpadEnter => Some(Self::Enter),
            KeyCode::Escape => Some(Self::Escape),
            KeyCode::Backspace => Some(Self::Backspace),
            KeyCode::Tab => Some(Self::Tab),
            KeyCode::Space => Some(Self::Space),
            KeyCode::Delete => Some(Self::Delete),
            KeyCode::Insert => Some(Self::Insert),
            KeyCode::Home => Some(Self::Home),
            KeyCode::End => Some(Self::End),
            KeyCode::PageUp => Some(Self::PageUp),
            KeyCode::PageDown => Some(Self::PageDown),
            KeyCode::ArrowLeft => Some(Self::Left),
            KeyCode::ArrowRight => Some(Self::Right),
            KeyCode::ArrowUp => Some(Self::Up),
            KeyCode::ArrowDown => Some(Self::Down),
            KeyCode::F1 => Some(Self::F1),
            KeyCode::F2 => Some(Self::F2),
            KeyCode::F3 => Some(Self::F3),
            KeyCode::F4 => Some(Self::F4),
            KeyCode::F5 => Some(Self::F5),
            KeyCode::F6 => Some(Self::F6),
            KeyCode::F7 => Some(Self::F7),
            KeyCode::F8 => Some(Self::F8),
            KeyCode::F9 => Some(Self::F9),
            KeyCode::F10 => Some(Self::F10),
            KeyCode::F11 => Some(Self::F11),
            KeyCode::F12 => Some(Self::F12),
            KeyCode::ControlLeft => Some(Self::LeftCtrl),
            KeyCode::ControlRight => Some(Self::RightCtrl),
            KeyCode::ShiftLeft => Some(Self::LeftShift),
            KeyCode::ShiftRight => Some(Self::RightShift),
            KeyCode::AltLeft => Some(Self::LeftAlt),
            KeyCode::AltRight => Some(Self::RightAlt),
            KeyCode::SuperLeft => Some(Self::LeftSuper),
            KeyCode::SuperRight => Some(Self::RightSuper),
            _ => None,
        }
    }
}

impl InputHandler {
    /// Routes a `winit` [`Event`] cleanly between `InputHandler` and [`WinitPlatform`]:
    /// - `ModifiersChanged`: updates internal modifiers and forwards to `platform`.
    /// - `Focused(false)`: releases all tracked keys/modifiers and forwards to `platform`.
    /// - `KeyboardInput`: maps physical keycodes directly into `io` without duplicating events.
    /// - `Resized` / `CloseRequested`: reports via [`WinitInputOutcome`] and forwards to `platform`.
    /// - All other events (mouse, scroll, cursor, DPI): forwarded to `platform`.
    pub fn handle_winit_event<T>(
        &mut self,
        io: &mut Io,
        window: &Window,
        platform: &mut WinitPlatform,
        event: &Event<T>,
    ) -> WinitInputOutcome {
        let mut outcome = WinitInputOutcome::default();
        match event {
            Event::WindowEvent {
                event: WindowEvent::ModifiersChanged(new_mods),
                ..
            } => {
                let st = new_mods.state();
                self.set_modifiers(
                    io,
                    Modifiers {
                        ctrl: st.control_key(),
                        shift: st.shift_key(),
                        alt: st.alt_key(),
                        super_key: st.super_key(),
                    },
                );
                platform.handle_event(io, window, event);
            }
            Event::WindowEvent {
                event: WindowEvent::Focused(false),
                ..
            } => {
                self.reset(io);
                platform.handle_event(io, window, event);
            }
            Event::WindowEvent {
                event: WindowEvent::KeyboardInput { event: key_ev, .. },
                ..
            } => {
                let key = match key_ev.physical_key {
                    WinitPhysicalKey::Code(code) => PhysicalKey::from_winit_keycode(code),
                    WinitPhysicalKey::Unidentified(_) => None,
                };
                outcome.key = Some(self.handle_key_event(
                    io,
                    KeyInputEvent {
                        key,
                        pressed: key_ev.state == ElementState::Pressed,
                        repeat: key_ev.repeat,
                        modifiers: self.modifiers(),
                        text: key_ev.text.as_deref(),
                    },
                ));
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                if new_size.width > 0 && new_size.height > 0 {
                    outcome.resized = Some((new_size.width, new_size.height));
                }
                platform.handle_event(io, window, event);
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                outcome.close_requested = true;
                platform.handle_event(io, window, event);
            }
            _ => {
                platform.handle_event(io, window, event);
            }
        }
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_winit_keycodes_to_physical_keys() {
        assert_eq!(PhysicalKey::from_winit_keycode(KeyCode::KeyV), Some(PhysicalKey::V));
        assert_eq!(PhysicalKey::from_winit_keycode(KeyCode::KeyC), Some(PhysicalKey::C));
        assert_eq!(
            PhysicalKey::from_winit_keycode(KeyCode::NumpadEnter),
            Some(PhysicalKey::Enter)
        );
        assert_eq!(
            PhysicalKey::from_winit_keycode(KeyCode::ControlLeft),
            Some(PhysicalKey::LeftCtrl)
        );
    }
}
