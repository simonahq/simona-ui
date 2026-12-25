//! Zero-dependency system clipboard backend for `imgui::Context`.

use imgui::ClipboardBackend;
use std::io::Write;
use std::process::{Command, Stdio};

/// Lightweight clipboard backend backed by OS utilities (`wl-copy`/`wl-paste`, `xclip`/`xsel`)
/// with an in-memory fallback when no system clipboard tool is available.
#[derive(Default)]
pub struct SystemClipboard {
    fallback: String,
}

impl SystemClipboard {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Registers `SystemClipboard` on the given `imgui::Context` so `Ctrl+C`/`V`/`X` work natively.
pub fn install(imgui: &mut imgui::Context) {
    imgui.set_clipboard_backend(SystemClipboard::new());
}

impl ClipboardBackend for SystemClipboard {
    fn get(&mut self) -> Option<String> {
        #[cfg(target_os = "linux")]
        {
            if let Some(text) = run_paste("wl-paste", &["--no-newline"])
                .or_else(|| run_paste("xclip", &["-o", "-selection", "clipboard"]))
                .or_else(|| run_paste("xsel", &["--clipboard", "--output"]))
            {
                self.fallback = text.clone();
                return Some(text);
            }
        }
        #[cfg(target_os = "windows")]
        {
            if let Some(text) = run_paste("powershell", &["-NoProfile", "-Command", "Get-Clipboard"]) {
                let trimmed = text.trim_end_matches(['\r', '\n']).to_owned();
                self.fallback = trimmed.clone();
                return Some(trimmed);
            }
        }
        if self.fallback.is_empty() {
            None
        } else {
            Some(self.fallback.clone())
        }
    }

    fn set(&mut self, value: &str) {
        self.fallback.clear();
        self.fallback.push_str(value);

        #[cfg(target_os = "linux")]
        {
            if run_copy("wl-copy", &[], value)
                || run_copy("xclip", &["-i", "-selection", "clipboard"], value)
                || run_copy("xsel", &["--clipboard", "--input"], value)
            {
                return;
            }
        }
        #[cfg(target_os = "windows")]
        {
            let _ = run_copy("clip", &[], value);
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn run_paste(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn run_copy(program: &str, args: &[&str], value: &str) -> bool {
    let Ok(mut child) = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(value.as_bytes());
    }
    child.wait().is_ok_and(|s| s.success())
}
