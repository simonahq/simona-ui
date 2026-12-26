//! Zero-dependency system clipboard backend for `imgui::Context`.

use imgui::ClipboardBackend;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[cfg(any(target_os = "linux", target_os = "windows"))]
const CLIPBOARD_TIMEOUT: Duration = Duration::from_millis(150);

/// Lightweight clipboard backend backed by OS utilities (`wl-copy`/`wl-paste`, `xclip`/`xsel`,
/// Windows `clip`/PowerShell) with an in-memory fallback when no system tool is installed.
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

#[cfg(any(target_os = "linux", target_os = "windows"))]
enum PasteOutcome {
    Text(String),
    /// The clipboard tool is installed and ran, but clipboard is empty or non-text.
    Empty,
    /// The clipboard tool could not be spawned (not installed).
    Unavailable,
}

impl ClipboardBackend for SystemClipboard {
    fn get(&mut self) -> Option<String> {
        #[cfg(target_os = "linux")]
        {
            let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
            let mut saw_tool = false;
            let candidates: &[(&str, &[&str])] = if wayland {
                &[
                    ("wl-paste", &["--no-newline", "--type", "text/plain;charset=utf-8"]),
                    ("wl-paste", &["--no-newline", "--type", "text/plain"]),
                    ("wl-paste", &["--no-newline"]),
                    ("xclip", &["-o", "-selection", "clipboard"]),
                    ("xsel", &["--clipboard", "--output"]),
                ]
            } else {
                &[
                    ("xclip", &["-o", "-selection", "clipboard"]),
                    ("xsel", &["--clipboard", "--output"]),
                ]
            };

            for &(prog, args) in candidates {
                match run_paste(prog, args) {
                    PasteOutcome::Text(raw) => {
                        let clean = sanitize_clipboard(raw);
                        self.fallback = clean.clone();
                        return Some(clean);
                    }
                    PasteOutcome::Empty => {
                        saw_tool = true;
                    }
                    PasteOutcome::Unavailable => {}
                }
            }
            if saw_tool {
                self.fallback.clear();
                return None;
            }
        }
        #[cfg(target_os = "windows")]
        {
            match run_paste("powershell", &["-NoProfile", "-Command", "Get-Clipboard"]) {
                PasteOutcome::Text(text) => {
                    let trimmed = text
                        .strip_suffix("\r\n")
                        .or_else(|| text.strip_suffix('\n'))
                        .unwrap_or(&text)
                        .to_owned();
                    let clean = sanitize_clipboard(trimmed);
                    self.fallback = clean.clone();
                    return Some(clean);
                }
                PasteOutcome::Empty => {
                    self.fallback.clear();
                    return None;
                }
                PasteOutcome::Unavailable => {}
            }
        }
        if self.fallback.is_empty() {
            None
        } else {
            Some(self.fallback.clone())
        }
    }

    fn set(&mut self, value: &str) {
        let clean = sanitize_clipboard(value.to_owned());
        self.fallback.clear();
        self.fallback.push_str(&clean);

        #[cfg(target_os = "linux")]
        {
            let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
            let _ = (wayland
                && run_copy("wl-copy", &["--type", "text/plain;charset=utf-8"], &clean))
                || run_copy("xclip", &["-i", "-selection", "clipboard"], &clean)
                || run_copy("xsel", &["--clipboard", "--input"], &clean);
        }
        #[cfg(target_os = "windows")]
        {
            let _ = run_copy("clip", &[], &clean);
        }
    }
}

fn sanitize_clipboard(text: String) -> String {
    if text.contains('\0') {
        text.replace('\0', "")
    } else {
        text
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn run_paste(program: &str, args: &[&str]) -> PasteOutcome {
    let mut child = match Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => return PasteOutcome::Unavailable,
    };

    let deadline = Instant::now() + CLIPBOARD_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return PasteOutcome::Empty;
                }
                let mut buf = Vec::new();
                if let Some(mut out) = child.stdout.take() {
                    let _ = std::io::Read::read_to_end(&mut out, &mut buf);
                }
                return match String::from_utf8(buf) {
                    Ok(s) if !s.is_empty() => PasteOutcome::Text(s),
                    _ => PasteOutcome::Empty,
                };
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return PasteOutcome::Empty;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            Err(_) => return PasteOutcome::Empty,
        }
    }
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
    let deadline = Instant::now() + CLIPBOARD_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return false;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            Err(_) => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_embedded_nul_bytes() {
        assert_eq!(sanitize_clipboard("ab\0cd".to_owned()), "abcd");
        assert_eq!(sanitize_clipboard("plain".to_owned()), "plain");
    }
}
