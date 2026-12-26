//! Layout-independent physical keyboard input handler and shortcut resolver for ImGui.
//!
//! Operates strictly on typed [`PhysicalKey`] codes and [`Modifiers`] rather than locale-dependent
//! characters or string key names, ensuring shortcuts (`Ctrl+C/V/X/A/Z/Y/S/O/W/F/N`) work
//! consistently across keyboard layouts (EN/RU/CapsLock) without leaking stray characters.

mod handler;
mod keycode;
#[cfg(feature = "winit")]
mod winit;

pub use handler::{
    InputHandler, KeyHandleResult, KeyInputEvent, should_suppress_text,
    should_suppress_text_with_mods,
};
pub use keycode::PhysicalKey;
#[cfg(feature = "winit")]
pub use winit::WinitInputOutcome;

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
