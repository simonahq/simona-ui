use crate::backend::animation::AnimValue;
use crate::wrapper::windows::shell::WindowShell;
use imgui::{Key, Ui};
use std::borrow::Cow;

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
    pub active: bool,
    pub anims: BindAnims,
    pub popup_shell: WindowShell,
    pub popup_pos: [f32; 2],
    pub popup_active: bool,
}

/// Physical keyboard keys eligible for binding (excludes mouse/gamepad/modifier aliases).
fn is_bindable_key(key: Key) -> bool {
    let code = key as u32;
    code >= Key::Tab as u32
        && code <= Key::KeypadEqual as u32
        && key != Key::Escape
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
        anims.toggle_sel.snap(if mode == BindMode::Toggle { 1.0 } else { 0.0 });
        anims.hold_sel.snap(if mode == BindMode::Hold { 1.0 } else { 0.0 });
        Self {
            key,
            mode,
            listening: false,
            active: false,
            anims,
            popup_shell: WindowShell::new_closed(),
            popup_pos: [0.0, 0.0],
            popup_active: false,
        }
    }

    pub fn start_listening(&mut self) {
        self.listening = true;
    }

    pub fn clear(&mut self) {
        self.key = None;
        self.listening = false;
        self.active = false;
    }

    /// Polls input from `imgui::Ui`. Returns `true` only when `self.active` changes;
    /// assigning or clearing a key while `listening` does not toggle `active`.
    pub fn poll(&mut self, ui: &Ui) -> bool {
        if self.listening {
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
                if ui.is_key_pressed_no_repeat(k) {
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
                if ui.is_key_pressed_no_repeat(k) {
                    self.active = !self.active;
                }
            }
            BindMode::Hold => {
                self.active = ui.is_key_down(k);
            }
        }
        self.active != prev
    }

    pub fn label(&self) -> Cow<'static, str> {
        if self.listening {
            return Cow::Borrowed("[...]");
        }
        match self.key {
            Some(k) => Cow::Owned(format!("[{k:?}]")),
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
                let _ = write!(cursor, "[{k:?}]");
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
        assert_eq!(b.label().as_ref(), "[...]");
        b.clear();
        assert_eq!(b.key, None);
        assert!(!b.listening);
    }
}
