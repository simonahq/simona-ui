//! Layout-independent physical keyboard input handler and shortcut resolver for ImGui.
//!
//! Operates strictly on typed [`PhysicalKey`] codes and [`Modifiers`] rather than locale-dependent
//! characters or string key names, ensuring shortcuts (`Ctrl+C/V/X/A/Z/Y/S/O/W/F/N`) work
//! consistently across keyboard layouts (EN/RU/CapsLock) without leaking stray characters.

use imgui::{Io, Key};

#[cfg(feature = "winit")]
#[path = "input_winit.rs"]
mod winit_bridge;
#[cfg(feature = "winit")]
pub use winit_bridge::WinitInputOutcome;

/// Layout-independent physical key codes mapped directly to [`imgui::Key`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PhysicalKey {
    A = 0,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    Enter,
    Escape,
    Backspace,
    Tab,
    Space,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    Left,
    Right,
    Up,
    Down,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    LeftCtrl,
    RightCtrl,
    LeftShift,
    RightShift,
    LeftAlt,
    RightAlt,
    LeftSuper,
    RightSuper,
}

const PHYSICAL_KEY_COUNT: usize = PhysicalKey::RightSuper as usize + 1;

impl PhysicalKey {
    /// Converts this physical key to the corresponding [`imgui::Key`].
    #[inline]
    pub const fn to_imgui_key(self) -> Key {
        match self {
            Self::A => Key::A,
            Self::B => Key::B,
            Self::C => Key::C,
            Self::D => Key::D,
            Self::E => Key::E,
            Self::F => Key::F,
            Self::G => Key::G,
            Self::H => Key::H,
            Self::I => Key::I,
            Self::J => Key::J,
            Self::K => Key::K,
            Self::L => Key::L,
            Self::M => Key::M,
            Self::N => Key::N,
            Self::O => Key::O,
            Self::P => Key::P,
            Self::Q => Key::Q,
            Self::R => Key::R,
            Self::S => Key::S,
            Self::T => Key::T,
            Self::U => Key::U,
            Self::V => Key::V,
            Self::W => Key::W,
            Self::X => Key::X,
            Self::Y => Key::Y,
            Self::Z => Key::Z,
            Self::Digit0 => Key::Alpha0,
            Self::Digit1 => Key::Alpha1,
            Self::Digit2 => Key::Alpha2,
            Self::Digit3 => Key::Alpha3,
            Self::Digit4 => Key::Alpha4,
            Self::Digit5 => Key::Alpha5,
            Self::Digit6 => Key::Alpha6,
            Self::Digit7 => Key::Alpha7,
            Self::Digit8 => Key::Alpha8,
            Self::Digit9 => Key::Alpha9,
            Self::Enter => Key::Enter,
            Self::Escape => Key::Escape,
            Self::Backspace => Key::Backspace,
            Self::Tab => Key::Tab,
            Self::Space => Key::Space,
            Self::Delete => Key::Delete,
            Self::Insert => Key::Insert,
            Self::Home => Key::Home,
            Self::End => Key::End,
            Self::PageUp => Key::PageUp,
            Self::PageDown => Key::PageDown,
            Self::Left => Key::LeftArrow,
            Self::Right => Key::RightArrow,
            Self::Up => Key::UpArrow,
            Self::Down => Key::DownArrow,
            Self::F1 => Key::F1,
            Self::F2 => Key::F2,
            Self::F3 => Key::F3,
            Self::F4 => Key::F4,
            Self::F5 => Key::F5,
            Self::F6 => Key::F6,
            Self::F7 => Key::F7,
            Self::F8 => Key::F8,
            Self::F9 => Key::F9,
            Self::F10 => Key::F10,
            Self::F11 => Key::F11,
            Self::F12 => Key::F12,
            Self::LeftCtrl => Key::LeftCtrl,
            Self::RightCtrl => Key::RightCtrl,
            Self::LeftShift => Key::LeftShift,
            Self::RightShift => Key::RightShift,
            Self::LeftAlt => Key::LeftAlt,
            Self::RightAlt => Key::RightAlt,
            Self::LeftSuper => Key::LeftSuper,
            Self::RightSuper => Key::RightSuper,
        }
    }

    /// Maps a Win32 virtual key code (`VK_*`) to a [`PhysicalKey`].
    #[inline]
    pub const fn from_win32_vk(vk: u32) -> Option<Self> {
        match vk {
            0x41 => Some(Self::A),
            0x42 => Some(Self::B),
            0x43 => Some(Self::C),
            0x44 => Some(Self::D),
            0x45 => Some(Self::E),
            0x46 => Some(Self::F),
            0x47 => Some(Self::G),
            0x48 => Some(Self::H),
            0x49 => Some(Self::I),
            0x4A => Some(Self::J),
            0x4B => Some(Self::K),
            0x4C => Some(Self::L),
            0x4D => Some(Self::M),
            0x4E => Some(Self::N),
            0x4F => Some(Self::O),
            0x50 => Some(Self::P),
            0x51 => Some(Self::Q),
            0x52 => Some(Self::R),
            0x53 => Some(Self::S),
            0x54 => Some(Self::T),
            0x55 => Some(Self::U),
            0x56 => Some(Self::V),
            0x57 => Some(Self::W),
            0x58 => Some(Self::X),
            0x59 => Some(Self::Y),
            0x5A => Some(Self::Z),
            0x30 => Some(Self::Digit0),
            0x31 => Some(Self::Digit1),
            0x32 => Some(Self::Digit2),
            0x33 => Some(Self::Digit3),
            0x34 => Some(Self::Digit4),
            0x35 => Some(Self::Digit5),
            0x36 => Some(Self::Digit6),
            0x37 => Some(Self::Digit7),
            0x38 => Some(Self::Digit8),
            0x39 => Some(Self::Digit9),
            0x0D => Some(Self::Enter),
            0x1B => Some(Self::Escape),
            0x08 => Some(Self::Backspace),
            0x09 => Some(Self::Tab),
            0x20 => Some(Self::Space),
            0x2E => Some(Self::Delete),
            0x2D => Some(Self::Insert),
            0x24 => Some(Self::Home),
            0x23 => Some(Self::End),
            0x21 => Some(Self::PageUp),
            0x22 => Some(Self::PageDown),
            0x25 => Some(Self::Left),
            0x27 => Some(Self::Right),
            0x26 => Some(Self::Up),
            0x28 => Some(Self::Down),
            0x70 => Some(Self::F1),
            0x71 => Some(Self::F2),
            0x72 => Some(Self::F3),
            0x73 => Some(Self::F4),
            0x74 => Some(Self::F5),
            0x75 => Some(Self::F6),
            0x76 => Some(Self::F7),
            0x77 => Some(Self::F8),
            0x78 => Some(Self::F9),
            0x79 => Some(Self::F10),
            0x7A => Some(Self::F11),
            0x7B => Some(Self::F12),
            0xA2 => Some(Self::LeftCtrl),
            0xA3 => Some(Self::RightCtrl),
            0xA0 => Some(Self::LeftShift),
            0xA1 => Some(Self::RightShift),
            0xA4 => Some(Self::LeftAlt),
            0xA5 => Some(Self::RightAlt),
            0x5B => Some(Self::LeftSuper),
            0x5C => Some(Self::RightSuper),
            _ => None,
        }
    }

    /// Maps a Linux `evdev` hardware scancode (`KEY_*`) to a [`PhysicalKey`].
    #[inline]
    pub const fn from_evdev_scancode(code: u32) -> Option<Self> {
        match code {
            30 => Some(Self::A),
            48 => Some(Self::B),
            46 => Some(Self::C),
            32 => Some(Self::D),
            18 => Some(Self::E),
            33 => Some(Self::F),
            34 => Some(Self::G),
            35 => Some(Self::H),
            23 => Some(Self::I),
            36 => Some(Self::J),
            37 => Some(Self::K),
            38 => Some(Self::L),
            50 => Some(Self::M),
            49 => Some(Self::N),
            24 => Some(Self::O),
            25 => Some(Self::P),
            16 => Some(Self::Q),
            19 => Some(Self::R),
            31 => Some(Self::S),
            20 => Some(Self::T),
            22 => Some(Self::U),
            47 => Some(Self::V),
            17 => Some(Self::W),
            45 => Some(Self::X),
            21 => Some(Self::Y),
            44 => Some(Self::Z),
            11 => Some(Self::Digit0),
            2 => Some(Self::Digit1),
            3 => Some(Self::Digit2),
            4 => Some(Self::Digit3),
            5 => Some(Self::Digit4),
            6 => Some(Self::Digit5),
            7 => Some(Self::Digit6),
            8 => Some(Self::Digit7),
            9 => Some(Self::Digit8),
            10 => Some(Self::Digit9),
            28 => Some(Self::Enter),
            1 => Some(Self::Escape),
            14 => Some(Self::Backspace),
            15 => Some(Self::Tab),
            57 => Some(Self::Space),
            111 => Some(Self::Delete),
            110 => Some(Self::Insert),
            102 => Some(Self::Home),
            107 => Some(Self::End),
            104 => Some(Self::PageUp),
            109 => Some(Self::PageDown),
            105 => Some(Self::Left),
            106 => Some(Self::Right),
            103 => Some(Self::Up),
            108 => Some(Self::Down),
            59 => Some(Self::F1),
            60 => Some(Self::F2),
            61 => Some(Self::F3),
            62 => Some(Self::F4),
            63 => Some(Self::F5),
            64 => Some(Self::F6),
            65 => Some(Self::F7),
            66 => Some(Self::F8),
            67 => Some(Self::F9),
            68 => Some(Self::F10),
            87 => Some(Self::F11),
            88 => Some(Self::F12),
            29 => Some(Self::LeftCtrl),
            97 => Some(Self::RightCtrl),
            42 => Some(Self::LeftShift),
            54 => Some(Self::RightShift),
            56 => Some(Self::LeftAlt),
            100 => Some(Self::RightAlt),
            125 => Some(Self::LeftSuper),
            126 => Some(Self::RightSuper),
            _ => None,
        }
    }
}

/// Active keyboard modifier flags.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub super_key: bool,
}

impl Modifiers {
    pub const NONE: Self = Self {
        ctrl: false,
        shift: false,
        alt: false,
        super_key: false,
    };

    /// Returns `true` when `Ctrl` (without `Alt`, to preserve Windows `AltGr`) or `Super` is active.
    #[inline]
    pub const fn command(self) -> bool {
        (self.ctrl && !self.alt) || self.super_key
    }

    #[inline]
    pub const fn is_empty(self) -> bool {
        !(self.ctrl || self.shift || self.alt || self.super_key)
    }
}

/// Standard editor/application keyboard shortcuts resolved from physical keys + modifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shortcut {
    Copy,
    Paste,
    Cut,
    SelectAll,
    Undo,
    Redo,
    Save,
    Open,
    CloseTab,
    Find,
    NewTab,
}

impl Shortcut {
    /// Resolves a layout-independent [`Shortcut`] from a physical key press and modifiers.
    #[inline]
    pub const fn resolve(key: PhysicalKey, mods: Modifiers) -> Option<Self> {
        if !mods.command() || mods.alt {
            return None;
        }
        match (key, mods.shift) {
            (PhysicalKey::C, false) => Some(Self::Copy),
            (PhysicalKey::V, false) => Some(Self::Paste),
            (PhysicalKey::X, false) => Some(Self::Cut),
            (PhysicalKey::A, false) => Some(Self::SelectAll),
            (PhysicalKey::Z, false) => Some(Self::Undo),
            (PhysicalKey::Z, true) | (PhysicalKey::Y, false) => Some(Self::Redo),
            (PhysicalKey::S, false) => Some(Self::Save),
            (PhysicalKey::O, false) => Some(Self::Open),
            (PhysicalKey::W, false) => Some(Self::CloseTab),
            (PhysicalKey::F, false) => Some(Self::Find),
            (PhysicalKey::N, false) => Some(Self::NewTab),
            _ => None,
        }
    }
}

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
        let mut mods = event.modifiers;
        if let Some(k) = event.key {
            match k {
                PhysicalKey::LeftCtrl | PhysicalKey::RightCtrl => mods.ctrl = event.pressed,
                PhysicalKey::LeftShift | PhysicalKey::RightShift => mods.shift = event.pressed,
                PhysicalKey::LeftAlt | PhysicalKey::RightAlt => mods.alt = event.pressed,
                PhysicalKey::LeftSuper | PhysicalKey::RightSuper => mods.super_key = event.pressed,
                _ => {}
            }
        }
        self.set_modifiers(io, mods);

        let mut result = KeyHandleResult::default();

        if let Some(key) = event.key {
            let slot = &mut self.pressed[key as usize];
            if *slot != event.pressed {
                *slot = event.pressed;
                io.add_key_event(key.to_imgui_key(), event.pressed);
                result.key_forwarded = true;
            }
            if event.pressed && !event.repeat {
                result.shortcut = Shortcut::resolve(key, mods);
            }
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
        for (idx, down) in self.pressed.iter_mut().enumerate() {
            if *down {
                *down = false;
                if let Some(key) = physical_key_from_index(idx) {
                    io.add_key_event(key.to_imgui_key(), false);
                }
            }
        }
        self.set_modifiers(io, Modifiers::NONE);
    }
}

const fn physical_key_from_index(idx: usize) -> Option<PhysicalKey> {
    match idx {
        0 => Some(PhysicalKey::A),
        1 => Some(PhysicalKey::B),
        2 => Some(PhysicalKey::C),
        3 => Some(PhysicalKey::D),
        4 => Some(PhysicalKey::E),
        5 => Some(PhysicalKey::F),
        6 => Some(PhysicalKey::G),
        7 => Some(PhysicalKey::H),
        8 => Some(PhysicalKey::I),
        9 => Some(PhysicalKey::J),
        10 => Some(PhysicalKey::K),
        11 => Some(PhysicalKey::L),
        12 => Some(PhysicalKey::M),
        13 => Some(PhysicalKey::N),
        14 => Some(PhysicalKey::O),
        15 => Some(PhysicalKey::P),
        16 => Some(PhysicalKey::Q),
        17 => Some(PhysicalKey::R),
        18 => Some(PhysicalKey::S),
        19 => Some(PhysicalKey::T),
        20 => Some(PhysicalKey::U),
        21 => Some(PhysicalKey::V),
        22 => Some(PhysicalKey::W),
        23 => Some(PhysicalKey::X),
        24 => Some(PhysicalKey::Y),
        25 => Some(PhysicalKey::Z),
        26 => Some(PhysicalKey::Digit0),
        27 => Some(PhysicalKey::Digit1),
        28 => Some(PhysicalKey::Digit2),
        29 => Some(PhysicalKey::Digit3),
        30 => Some(PhysicalKey::Digit4),
        31 => Some(PhysicalKey::Digit5),
        32 => Some(PhysicalKey::Digit6),
        33 => Some(PhysicalKey::Digit7),
        34 => Some(PhysicalKey::Digit8),
        35 => Some(PhysicalKey::Digit9),
        36 => Some(PhysicalKey::Enter),
        37 => Some(PhysicalKey::Escape),
        38 => Some(PhysicalKey::Backspace),
        39 => Some(PhysicalKey::Tab),
        40 => Some(PhysicalKey::Space),
        41 => Some(PhysicalKey::Delete),
        42 => Some(PhysicalKey::Insert),
        43 => Some(PhysicalKey::Home),
        44 => Some(PhysicalKey::End),
        45 => Some(PhysicalKey::PageUp),
        46 => Some(PhysicalKey::PageDown),
        47 => Some(PhysicalKey::Left),
        48 => Some(PhysicalKey::Right),
        49 => Some(PhysicalKey::Up),
        50 => Some(PhysicalKey::Down),
        51 => Some(PhysicalKey::F1),
        52 => Some(PhysicalKey::F2),
        53 => Some(PhysicalKey::F3),
        54 => Some(PhysicalKey::F4),
        55 => Some(PhysicalKey::F5),
        56 => Some(PhysicalKey::F6),
        57 => Some(PhysicalKey::F7),
        58 => Some(PhysicalKey::F8),
        59 => Some(PhysicalKey::F9),
        60 => Some(PhysicalKey::F10),
        61 => Some(PhysicalKey::F11),
        62 => Some(PhysicalKey::F12),
        63 => Some(PhysicalKey::LeftCtrl),
        64 => Some(PhysicalKey::RightCtrl),
        65 => Some(PhysicalKey::LeftShift),
        66 => Some(PhysicalKey::RightShift),
        67 => Some(PhysicalKey::LeftAlt),
        68 => Some(PhysicalKey::RightAlt),
        69 => Some(PhysicalKey::LeftSuper),
        70 => Some(PhysicalKey::RightSuper),
        _ => None,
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
    match text {
        Some(t) => t.chars().all(char::is_control),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let mut ctx = imgui::Context::create();
        let io = ctx.io_mut();
        let mut handler = InputHandler::new();

        let ctrl = Modifiers {
            ctrl: true,
            ..Modifiers::NONE
        };

        // First press forwards key + resolves Paste, suppresses stray text regardless of layout.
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

        // Duplicate press while already held does NOT re-emit key event to ImGui.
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

        // Plain printable character without Ctrl forwards text.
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

        // Release suppresses text and clears state.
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

        // Windows AltGr (Ctrl + Alt) must NOT suppress printable characters like '@' or '€'.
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

        // Focus-loss reset clears remaining pressed keys and modifiers.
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
