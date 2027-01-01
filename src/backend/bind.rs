use crate::backend::animation::AnimValue;
use crate::wrapper::windows::shell::WindowShell;
use imgui::{Key, MouseButton, Ui};
use std::borrow::Cow;
use std::sync::RwLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindMode {
    Toggle,
    Hold,
}

impl BindMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Toggle => "Toggle",
            Self::Hold => "Hold",
        }
    }
}

/// Button animation state for `BindWindow`.
#[derive(Debug, Clone, Copy)]
pub struct BindAnims {
    pub key_hover: AnimValue,
    pub key_sel: AnimValue,
    pub clear_hover: AnimValue,
    pub clear_sel: AnimValue,
    pub toggle_hover: AnimValue,
    pub toggle_sel: AnimValue,
    pub hold_hover: AnimValue,
    pub hold_sel: AnimValue,
}

impl Default for BindAnims {
    fn default() -> Self {
        Self {
            key_hover: AnimValue::fast(0.0),
            key_sel: AnimValue::smooth(0.0),
            clear_hover: AnimValue::fast(0.0),
            clear_sel: AnimValue::smooth(0.0),
            toggle_hover: AnimValue::fast(0.0),
            toggle_sel: AnimValue::smooth(1.0),
            hold_hover: AnimValue::fast(0.0),
            hold_sel: AnimValue::smooth(0.0),
        }
    }
}

/// Keybind state and its popup `WindowShell`.
#[derive(Debug, Clone, Copy)]
pub struct BindState {
    pub key: Option<Key>,
    pub mode: BindMode,
    pub listening: bool,
    pub skip_first_listen_frame: bool,
    pub active: bool,
    pub anims: BindAnims,
    pub popup_shell: WindowShell,
    pub popup_pos: [f32; 2],
    pub popup_active: bool,
}

/// Configurable policy for which physical keys may be captured by a bind window.
///
/// By default every physical key (keyboard, modifiers, mouse buttons) is bindable
/// except reserved keys (`Key::None`, `Key::Escape`, mouse wheel axes). Hosts can
/// narrow this to an explicit whitelist or exclude individual keys (for example a
/// menu toggle key) without recompiling.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BindFilter {
    /// When set, only keys in this list are accepted.
    pub whitelist: Option<Vec<Key>>,
    /// Keys excluded even when present in the whitelist.
    pub excluded: Vec<Key>,
}

impl BindFilter {
    /// Returns `true` if `key` is a physical key and passes the filter.
    pub fn accepts(&self, key: Key) -> bool {
        is_physical_key(key)
            && !self.excluded.contains(&key)
            && self
                .whitelist
                .as_ref()
                .is_none_or(|list| list.contains(&key))
    }
}

static BIND_FILTER: RwLock<BindFilter> = RwLock::new(BindFilter {
    whitelist: None,
    excluded: Vec::new(),
});

/// Returns `true` for physical keys that ImGui can report as binary presses.
fn is_physical_key(key: Key) -> bool {
    let code = key as u32;
    key != Key::Escape
        && ((code >= Key::Tab as u32 && code <= Key::MouseX2 as u32)
            || (code >= Key::LeftCtrl as u32 && code <= Key::RightAlt as u32))
}

/// Returns a snapshot of the active global bind filter.
pub fn bind_filter() -> BindFilter {
    BIND_FILTER
        .read()
        .map_or_else(|_| BindFilter::default(), |guard| guard.clone())
}

/// Restricts binding to `keys` only; pass an empty slice to reject every key.
pub fn set_bind_whitelist(keys: &[Key]) {
    if let Ok(mut filter) = BIND_FILTER.write() {
        filter.whitelist = Some(keys.to_vec());
    }
}

/// Removes the whitelist, allowing every physical key except excluded ones.
pub fn clear_bind_whitelist() {
    if let Ok(mut filter) = BIND_FILTER.write() {
        filter.whitelist = None;
    }
}

/// Excludes a key from being captured (e.g. the key that toggles the menu).
pub fn exclude_bind_key(key: Key) {
    if let Ok(mut filter) = BIND_FILTER.write()
        && !filter.excluded.contains(&key)
    {
        filter.excluded.push(key);
    }
}

/// Removes a key from the exclusion list.
pub fn allow_bind_key(key: Key) {
    if let Ok(mut filter) = BIND_FILTER.write() {
        filter.excluded.retain(|&k| k != key);
    }
}

/// Returns `true` when `key` is eligible for binding under the active filter.
pub fn is_bindable_key(key: Key) -> bool {
    BIND_FILTER
        .read()
        .is_ok_and(|filter| filter.accepts(key))
}

/// Maps a mouse `Key` alias to its `MouseButton` index, where applicable.
fn mouse_button_for_key(key: Key) -> Option<MouseButton> {
    match key {
        Key::MouseLeft => Some(MouseButton::Left),
        Key::MouseRight => Some(MouseButton::Right),
        Key::MouseMiddle => Some(MouseButton::Middle),
        Key::MouseX1 => Some(MouseButton::Extra1),
        Key::MouseX2 => Some(MouseButton::Extra2),
        _ => None,
    }
}

/// Reports a fresh key/button press, preferring mouse click state for mouse binds.
fn key_pressed(ui: &Ui, key: Key) -> bool {
    if let Some(button) = mouse_button_for_key(key) {
        return ui.is_mouse_clicked(button);
    }
    ui.is_key_pressed_no_repeat(key)
}

/// Reports whether a key/button is currently held.
fn key_down(ui: &Ui, key: Key) -> bool {
    if let Some(button) = mouse_button_for_key(key) {
        return ui.is_mouse_down(button);
    }
    ui.is_key_down(key)
}

fn key_short_label(key: Key) -> Option<&'static str> {
    match key {
        Key::MouseLeft => Some("LMB"),
        Key::MouseRight => Some("RMB"),
        Key::MouseMiddle => Some("MMB"),
        Key::MouseX1 => Some("M4"),
        Key::MouseX2 => Some("M5"),
        Key::LeftShift => Some("LShift"),
        Key::RightShift => Some("RShift"),
        Key::LeftCtrl => Some("LCtrl"),
        Key::RightCtrl => Some("RCtrl"),
        Key::LeftAlt => Some("LAlt"),
        Key::RightAlt => Some("RAlt"),
        _ => None,
    }
}

impl PartialEq for BindState {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
            && self.mode == other.mode
            && self.listening == other.listening
            && self.active == other.active
    }
}

impl Default for BindState {
    fn default() -> Self {
        Self {
            key: None,
            mode: BindMode::Toggle,
            listening: false,
            skip_first_listen_frame: false,
            active: false,
            anims: BindAnims::default(),
            popup_shell: WindowShell::new_closed(),
            popup_pos: [0.0, 0.0],
            popup_active: false,
        }
    }
}

impl BindState {
    pub fn new(key: Option<Key>, mode: BindMode) -> Self {
        let mut anims = BindAnims::default();
        anims
            .toggle_sel
            .snap(if mode == BindMode::Toggle { 1.0 } else { 0.0 });
        anims
            .hold_sel
            .snap(if mode == BindMode::Hold { 1.0 } else { 0.0 });
        Self {
            key,
            mode,
            listening: false,
            skip_first_listen_frame: false,
            active: false,
            anims,
            popup_shell: WindowShell::new_closed(),
            popup_pos: [0.0, 0.0],
            popup_active: false,
        }
    }

    pub fn start_listening(&mut self) {
        self.listening = true;
        self.skip_first_listen_frame = true;
    }

    pub fn clear(&mut self) {
        self.key = None;
        self.listening = false;
        self.skip_first_listen_frame = false;
        self.active = false;
    }

    /// Polls input from `imgui::Ui`. Returns `true` only when `self.active` changes;
    /// assigning or clearing a key while `listening` does not toggle `active`.
    pub fn poll(&mut self, ui: &Ui) -> bool {
        if self.listening {
            if self.skip_first_listen_frame {
                self.skip_first_listen_frame = false;
                return false;
            }
            if ui.is_key_pressed(Key::Escape) {
                self.key = None;
                self.listening = false;
                return false;
            }
            for k in Key::VARIANTS {
                if !is_bindable_key(k) {
                    continue;
                }
                // Only accept a fresh press. `is_key_pressed` also fires on typematic
                // repeats, which would bind whichever key happened to be held/repeating.
                if key_pressed(ui, k) {
                    self.key = Some(k);
                    self.listening = false;
                    return false;
                }
            }
            return false;
        }

        if ui.io().want_text_input {
            return false;
        }

        let Some(k) = self.key else {
            return false;
        };

        let prev = self.active;
        match self.mode {
            BindMode::Toggle => {
                if key_pressed(ui, k) {
                    self.active = !self.active;
                }
            }
            BindMode::Hold => {
                self.active = key_down(ui, k);
            }
        }
        self.active != prev
    }

    pub fn label(&self) -> Cow<'static, str> {
        if self.listening {
            return Cow::Borrowed("[...]");
        }
        match self.key {
            Some(k) => {
                if let Some(short) = key_short_label(k) {
                    Cow::Owned(format!("[{short}]"))
                } else {
                    Cow::Owned(format!("[{k:?}]"))
                }
            }
            None => Cow::Borrowed("[None]"),
        }
    }

    /// Zero-allocation stack formatter for the bound key label.
    pub fn format_label<'a>(&self, buf: &'a mut [u8; 32]) -> &'a str {
        if self.listening {
            return "[...]";
        }
        match self.key {
            Some(k) => {
                use std::io::Write;
                let mut cursor = std::io::Cursor::new(&mut buf[..]);
                if let Some(short) = key_short_label(k) {
                    let _ = write!(cursor, "[{short}]");
                } else {
                    let _ = write!(cursor, "[{k:?}]");
                }
                let len = cursor.position() as usize;
                std::str::from_utf8(&buf[..len]).unwrap_or("[?]")
            }
            None => "[None]",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_bind_is_inactive_and_unbound() {
        let b = BindState::default();
        assert_eq!(b.key, None);
        assert_eq!(b.mode, BindMode::Toggle);
        assert!(!b.listening);
        assert!(!b.active);
        assert_eq!(b.label().as_ref(), "[None]");
    }

    #[test]
    fn listening_and_clear_work() {
        let mut b = BindState::new(Some(Key::F), BindMode::Hold);
        assert_eq!(b.label().as_ref(), "[F]");
        b.start_listening();
        assert!(b.skip_first_listen_frame);
        assert_eq!(b.label().as_ref(), "[...]");
        b.clear();
        assert_eq!(b.key, None);
        assert!(!b.listening);
        assert!(!b.skip_first_listen_frame);
    }

    #[test]
    fn mouse_and_modifier_keys_are_bindable_and_formatted() {
        assert!(is_bindable_key(Key::MouseLeft));
        assert!(is_bindable_key(Key::MouseRight));
        assert!(is_bindable_key(Key::MouseMiddle));
        assert!(is_bindable_key(Key::MouseX1));
        assert!(is_bindable_key(Key::MouseX2));
        assert!(is_bindable_key(Key::LeftShift));
        assert!(is_bindable_key(Key::LeftAlt));
        assert!(!is_bindable_key(Key::Escape));
        assert!(!is_bindable_key(Key::MouseWheelX));
        assert!(is_bindable_key(Key::A));
        assert!(!BindFilter::default().accepts(Key::Escape));

        let mut buf = [0u8; 32];
        for (key, expected) in [
            (Key::MouseLeft, "[LMB]"),
            (Key::MouseRight, "[RMB]"),
            (Key::MouseX1, "[M4]"),
            (Key::LeftShift, "[LShift]"),
        ] {
            let b = BindState::new(Some(key), BindMode::Hold);
            assert_eq!(b.label().as_ref(), expected);
            assert_eq!(b.format_label(&mut buf), expected);
        }
    }

    #[test]
    fn filter_whitelist_and_exclusions() {
        clear_bind_whitelist();
        allow_bind_key(Key::MouseX1);
        assert!(is_bindable_key(Key::MouseX1));
        assert!(is_bindable_key(Key::Q));

        exclude_bind_key(Key::MouseX1);
        assert!(!is_bindable_key(Key::MouseX1));
        allow_bind_key(Key::MouseX1);
        assert!(is_bindable_key(Key::MouseX1));

        set_bind_whitelist(&[Key::MouseX1, Key::MouseX2, Key::F]);
        assert!(is_bindable_key(Key::MouseX1));
        assert!(is_bindable_key(Key::F));
        assert!(!is_bindable_key(Key::Q));

        exclude_bind_key(Key::F);
        assert!(!is_bindable_key(Key::F));
        clear_bind_whitelist();
        allow_bind_key(Key::F);
        assert!(is_bindable_key(Key::Q));
    }
}
