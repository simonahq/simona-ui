//! Stateful keyboard input router, key deduplication, and text suppression helpers.

use super::keycode::{PHYSICAL_KEY_COUNT, PhysicalKey};
use super::{Modifiers, Shortcut};
use imgui::Io;

/// Normalized keyboard event delivered from a windowing backend (`winit`, Win32, etc.).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyInputEvent<'a> {
    pub key: Option<PhysicalKey>,
    pub pressed: bool,
    pub repeat: bool,
    pub modifiers: Modifiers,
    pub text: Option<&'a str>,
}

/// Outcome of [`InputHandler::handle_key_event`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyHandleResult {
    /// `true` if the physical key event was forwarded to `imgui::Io` (not deduplicated).
    pub key_forwarded: bool,
    /// `true` if printable text characters were forwarded to `imgui::Io`.
    pub text_forwarded: bool,
    /// Resolved physical shortcut if this press matched a standard command shortcut.
    pub shortcut: Option<Shortcut>,
}

/// Stateful keyboard input router that deduplicates physical key transitions, synchronizes
/// modifier flags, suppresses stray text on releases/shortcuts, and resolves [`Shortcut`]s.
#[derive(Debug, Clone)]
pub struct InputHandler {
    pressed: [bool; PHYSICAL_KEY_COUNT],
    modifiers: Modifiers,
}

impl Default for InputHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl InputHandler {
    pub const fn new() -> Self {
        Self {
            pressed: [false; PHYSICAL_KEY_COUNT],
            modifiers: Modifiers::NONE,
        }
    }

    #[inline]
    pub const fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    #[inline]
    pub const fn is_down(&self, key: PhysicalKey) -> bool {
        self.pressed[key as usize]
    }

    /// Updates modifier state and syncs `imgui::Io` modifier flags.
    pub fn set_modifiers(&mut self, io: &mut Io, mods: Modifiers) {
        self.modifiers = mods;
        io.key_ctrl = mods.ctrl;
        io.key_shift = mods.shift;
        io.key_alt = mods.alt;
        io.key_super = mods.super_key;
    }

    /// Processes a single normalized keyboard event without duplicating ImGui key transitions.
    pub fn handle_key_event(&mut self, io: &mut Io, event: KeyInputEvent<'_>) -> KeyHandleResult {
        let mut result = KeyHandleResult::default();

        if let Some(key) = event.key {
            let slot = &mut self.pressed[key as usize];
            if *slot != event.pressed {
                *slot = event.pressed;
                io.add_key_event(key.to_imgui_key(), event.pressed);
                result.key_forwarded = true;
            }
        }

        let mut mods = event.modifiers;
        if let Some(k) = event.key {
            match k {
                PhysicalKey::LeftCtrl | PhysicalKey::RightCtrl => {
                    mods.ctrl =
                        self.is_down(PhysicalKey::LeftCtrl) || self.is_down(PhysicalKey::RightCtrl);
                }
                PhysicalKey::LeftShift | PhysicalKey::RightShift => {
                    mods.shift = self.is_down(PhysicalKey::LeftShift)
                        || self.is_down(PhysicalKey::RightShift);
                }
                PhysicalKey::LeftAlt | PhysicalKey::RightAlt => {
                    mods.alt =
                        self.is_down(PhysicalKey::LeftAlt) || self.is_down(PhysicalKey::RightAlt);
                }
                PhysicalKey::LeftSuper | PhysicalKey::RightSuper => {
                    mods.super_key = self.is_down(PhysicalKey::LeftSuper)
                        || self.is_down(PhysicalKey::RightSuper);
                }
                _ => {}
            }
        }
        self.set_modifiers(io, mods);

        if let Some(key) = event.key
            && event.pressed
            && !event.repeat
        {
            result.shortcut = Shortcut::resolve(key, mods);
        }

        if !should_suppress_text_with_mods(!event.pressed, mods.command(), event.text)
            && let Some(text) = event.text
        {
            for ch in text.chars() {
                if !ch.is_control() {
                    io.add_input_character(ch);
                    result.text_forwarded = true;
                }
            }
        }

        result
    }

    /// Releases all tracked keys and clears modifiers (call on window focus loss).
    pub fn reset(&mut self, io: &mut Io) {
        for (&key, down) in PhysicalKey::ALL.iter().zip(self.pressed.iter_mut()) {
            if *down {
                *down = false;
                io.add_key_event(key.to_imgui_key(), false);
            }
        }
        self.set_modifiers(io, Modifiers::NONE);
    }
}

/// Returns `true` if `text` should be suppressed (key releases or ASCII control characters).
#[inline]
pub fn should_suppress_text(is_released: bool, text: Option<&str>) -> bool {
    should_suppress_text_with_mods(is_released, false, text)
}

/// Returns `true` if `text` should be suppressed, also blocking printable characters while
/// `Ctrl` or `Super` is held so shortcuts never inject stray letters on Wayland/X11.
#[inline]
pub fn should_suppress_text_with_mods(
    is_released: bool,
    ctrl_or_super: bool,
    text: Option<&str>,
) -> bool {
    if is_released || ctrl_or_super {
        return true;
    }
    text.is_none_or(|t| t.chars().all(char::is_control))
}

#[cfg(test)]
mod tests {
    use super::*;
    use imgui::Key;

    #[test]
    fn maps_physical_keys_and_scancodes() {
        assert_eq!(PhysicalKey::V.to_imgui_key(), Key::V);
        assert_eq!(PhysicalKey::from_win32_vk(0x56), Some(PhysicalKey::V));
        assert_eq!(PhysicalKey::from_evdev_scancode(47), Some(PhysicalKey::V));
        assert_eq!(PhysicalKey::from_evdev_scancode(46), Some(PhysicalKey::C));
        assert_eq!(PhysicalKey::from_win32_vk(0xFFFF), None);
    }

    #[test]
    fn resolves_layout_independent_shortcuts() {
        let ctrl = Modifiers {
            ctrl: true,
            ..Modifiers::NONE
        };
        let ctrl_shift = Modifiers {
            ctrl: true,
            shift: true,
            ..Modifiers::NONE
        };
        assert_eq!(Shortcut::resolve(PhysicalKey::C, ctrl), Some(Shortcut::Copy));
        assert_eq!(Shortcut::resolve(PhysicalKey::V, ctrl), Some(Shortcut::Paste));
        assert_eq!(Shortcut::resolve(PhysicalKey::X, ctrl), Some(Shortcut::Cut));
        assert_eq!(Shortcut::resolve(PhysicalKey::A, ctrl), Some(Shortcut::SelectAll));
        assert_eq!(Shortcut::resolve(PhysicalKey::Z, ctrl), Some(Shortcut::Undo));
        assert_eq!(Shortcut::resolve(PhysicalKey::Y, ctrl), Some(Shortcut::Redo));
        assert_eq!(Shortcut::resolve(PhysicalKey::Z, ctrl_shift), Some(Shortcut::Redo));
        assert_eq!(Shortcut::resolve(PhysicalKey::S, ctrl), Some(Shortcut::Save));
        assert_eq!(Shortcut::resolve(PhysicalKey::V, Modifiers::NONE), None);
    }

    #[test]
    fn handler_deduplicates_keys_and_suppresses_shortcut_text() {
        let _guard = crate::TEST_IMGUI_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ctx = imgui::Context::create();
        let io = ctx.io_mut();
        let mut handler = InputHandler::new();

        let ctrl = Modifiers {
            ctrl: true,
            ..Modifiers::NONE
        };

        let r1 = handler.handle_key_event(
            io,
            KeyInputEvent {
                key: Some(PhysicalKey::V),
                pressed: true,
                repeat: false,
                modifiers: ctrl,
                text: Some("v"),
            },
        );
        assert!(r1.key_forwarded);
        assert!(!r1.text_forwarded);
        assert_eq!(r1.shortcut, Some(Shortcut::Paste));
        assert!(handler.is_down(PhysicalKey::V));

        let r2 = handler.handle_key_event(
            io,
            KeyInputEvent {
                key: Some(PhysicalKey::V),
                pressed: true,
                repeat: true,
                modifiers: ctrl,
                text: Some("v"),
            },
        );
        assert!(!r2.key_forwarded);
        assert!(!r2.text_forwarded);
        assert_eq!(r2.shortcut, None);

        let r3 = handler.handle_key_event(
            io,
            KeyInputEvent {
                key: Some(PhysicalKey::A),
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
                text: Some("é"),
            },
        );
        assert!(r3.key_forwarded);
        assert!(r3.text_forwarded);
        assert_eq!(r3.shortcut, None);

        let r4 = handler.handle_key_event(
            io,
            KeyInputEvent {
                key: Some(PhysicalKey::A),
                pressed: false,
                repeat: false,
                modifiers: Modifiers::NONE,
                text: Some("é"),
            },
        );
        assert!(r4.key_forwarded);
        assert!(!r4.text_forwarded);
        assert!(!handler.is_down(PhysicalKey::A));

        let altgr = Modifiers {
            ctrl: true,
            alt: true,
            ..Modifiers::NONE
        };
        let r_altgr = handler.handle_key_event(
            io,
            KeyInputEvent {
                key: Some(PhysicalKey::Q),
                pressed: true,
                repeat: false,
                modifiers: altgr,
                text: Some("@"),
            },
        );
        assert!(r_altgr.text_forwarded);
        assert_eq!(r_altgr.shortcut, None);

        // Holding LeftCtrl + RightCtrl then releasing RightCtrl must keep ctrl active.
        handler.handle_key_event(
            io,
            KeyInputEvent {
                key: Some(PhysicalKey::LeftCtrl),
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
                text: None,
            },
        );
        handler.handle_key_event(
            io,
            KeyInputEvent {
                key: Some(PhysicalKey::RightCtrl),
                pressed: true,
                repeat: false,
                modifiers: handler.modifiers(),
                text: None,
            },
        );
        handler.handle_key_event(
            io,
            KeyInputEvent {
                key: Some(PhysicalKey::RightCtrl),
                pressed: false,
                repeat: false,
                modifiers: handler.modifiers(),
                text: None,
            },
        );
        assert!(handler.modifiers().ctrl);
        assert!(io.key_ctrl);

        handler.reset(io);
        assert!(!handler.is_down(PhysicalKey::V));
        assert!(handler.modifiers().is_empty());
    }

    #[test]
    fn suppresses_release_and_control_text() {
        assert!(should_suppress_text(true, Some("a")));
        assert!(should_suppress_text(false, Some("\u{16}")));
        assert!(should_suppress_text_with_mods(false, true, Some("v")));
        assert!(!should_suppress_text(false, Some("é")));
        assert!(!should_suppress_text(false, Some("a")));
    }
}
