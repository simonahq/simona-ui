//! Layout-independent physical key mapping and input sanitization helpers for ImGui backends.

use imgui::{Io, Key};

/// Maps a standard physical key name (e.g. `"KeyA"`..`"KeyZ"`, `"Digit0"`..`"Digit9"`,
/// matching `winit::keyboard::KeyCode` debug names or Win32 virtual key names)
/// to an [`imgui::Key`] so shortcuts (`Ctrl+C/V/X/A/Z/Y/S/O`) work regardless of keyboard layout
/// (Cyrillic, CapsLock, etc.).
pub fn physical_key_to_imgui(name: &str) -> Option<Key> {
    match name {
        "KeyA" => Some(Key::A),
        "KeyB" => Some(Key::B),
        "KeyC" => Some(Key::C),
        "KeyD" => Some(Key::D),
        "KeyE" => Some(Key::E),
        "KeyF" => Some(Key::F),
        "KeyG" => Some(Key::G),
        "KeyH" => Some(Key::H),
        "KeyI" => Some(Key::I),
        "KeyJ" => Some(Key::J),
        "KeyK" => Some(Key::K),
        "KeyL" => Some(Key::L),
        "KeyM" => Some(Key::M),
        "KeyN" => Some(Key::N),
        "KeyO" => Some(Key::O),
        "KeyP" => Some(Key::P),
        "KeyQ" => Some(Key::Q),
        "KeyR" => Some(Key::R),
        "KeyS" => Some(Key::S),
        "KeyT" => Some(Key::T),
        "KeyU" => Some(Key::U),
        "KeyV" => Some(Key::V),
        "KeyW" => Some(Key::W),
        "KeyX" => Some(Key::X),
        "KeyY" => Some(Key::Y),
        "KeyZ" => Some(Key::Z),
        "Digit0" => Some(Key::Alpha0),
        "Digit1" => Some(Key::Alpha1),
        "Digit2" => Some(Key::Alpha2),
        "Digit3" => Some(Key::Alpha3),
        "Digit4" => Some(Key::Alpha4),
        "Digit5" => Some(Key::Alpha5),
        "Digit6" => Some(Key::Alpha6),
        "Digit7" => Some(Key::Alpha7),
        "Digit8" => Some(Key::Alpha8),
        "Digit9" => Some(Key::Alpha9),
        _ => None,
    }
}

/// Feeds a layout-independent physical key press/release into `io` so ImGui shortcuts
/// (`Ctrl+C`, `Ctrl+V`, `Ctrl+X`, `Ctrl+A`, `Ctrl+Z`, `Ctrl+Y`) always fire on any layout.
#[inline]
pub fn feed_physical_key(io: &mut Io, physical_code_name: &str, pressed: bool) {
    if let Some(key) = physical_key_to_imgui(physical_code_name) {
        io.add_key_event(key, pressed);
    }
}

/// Returns `true` if `text` should be suppressed before forwarding to `imgui-winit-support`
/// (e.g. key-release events or ASCII control characters emitted while `Ctrl` is held).
#[inline]
pub fn should_suppress_text(is_released: bool, text: Option<&str>) -> bool {
    should_suppress_text_with_mods(is_released, false, text)
}

/// Returns `true` if `text` should be suppressed before forwarding to `imgui-winit-support`,
/// also suppressing printable characters while `Ctrl` or `Super` is held so shortcuts like
/// `Ctrl+V` / `Ctrl+C` / `Ctrl+A` never inject stray letters on Wayland/X11.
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
    fn maps_clipboard_and_navigation_physical_keys() {
        assert_eq!(physical_key_to_imgui("KeyV"), Some(Key::V));
        assert_eq!(physical_key_to_imgui("KeyC"), Some(Key::C));
        assert_eq!(physical_key_to_imgui("KeyX"), Some(Key::X));
        assert_eq!(physical_key_to_imgui("KeyA"), Some(Key::A));
        assert_eq!(physical_key_to_imgui("KeyZ"), Some(Key::Z));
        assert_eq!(physical_key_to_imgui("Unknown"), None);
    }

    #[test]
    fn suppresses_release_and_control_text() {
        assert!(should_suppress_text(true, Some("a")));
        assert!(should_suppress_text(false, Some("\u{16}")));
        assert!(should_suppress_text_with_mods(false, true, Some("v")));
        assert!(should_suppress_text_with_mods(false, true, Some("м")));
        assert!(!should_suppress_text(false, Some("é")));
        assert!(!should_suppress_text(false, Some("a")));
    }
}
