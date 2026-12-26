//! Built-in animated toast notification manager rendered on the foreground overlay.

use crate::backend::animation::AnimValue;
use crate::style::{
    colors::{active_theme, apply_alpha, push_render_alpha},
    metrics::UiMetrics,
};
use imgui::Ui;
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastLevel {
    Info,
    Success,
    Warn,
    Error,
}

struct ToastEntry {
    title: String,
    body: Option<String>,
    level: ToastLevel,
    elapsed: f32,
    duration: f32,
    slide: AnimValue,
    alpha: AnimValue,
}

/// Manages stacked, animated toast notifications in the bottom-right corner of the viewport.
#[derive(Default)]
pub struct NotificationManager {
    entries: VecDeque<ToastEntry>,
    max_visible: usize,
}

impl NotificationManager {
    pub fn new() -> Self {
        Self {
            entries: VecDeque::new(),
            max_visible: 4,
        }
    }

    pub fn push(
        &mut self,
        level: ToastLevel,
        title: impl Into<String>,
        body: Option<String>,
        duration_secs: f32,
    ) {
        if self.max_visible == 0 {
            self.max_visible = 4;
        }
        while self.entries.len() >= self.max_visible {
            self.entries.pop_front();
        }
        let mut slide = AnimValue::smooth(0.0);
        slide.set_target(1.0);
        let mut alpha = AnimValue::smooth(0.0);
        alpha.set_target(1.0);
        self.entries.push_back(ToastEntry {
            title: title.into(),
            body,
            level,
            elapsed: 0.0,
            duration: duration_secs.max(1.2),
            slide,
            alpha,
        });
    }

    pub fn info(&mut self, title: impl Into<String>) {
        self.push(ToastLevel::Info, title, None, 3.0);
    }

    pub fn success(&mut self, title: impl Into<String>) {
        self.push(ToastLevel::Success, title, None, 3.0);
    }

    pub fn warn(&mut self, title: impl Into<String>) {
        self.push(ToastLevel::Warn, title, None, 4.0);
    }

    pub fn error(&mut self, title: impl Into<String>) {
        self.push(ToastLevel::Error, title, None, 4.5);
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Advances toast timers/animations and draws active toasts on the foreground draw list.
    pub fn draw(&mut self, ui: &Ui) {
        if self.entries.is_empty() {
            return;
        }
        let dt = ui.io().delta_time.clamp(0.0, 0.05);
        let m = UiMetrics::default();
        let scale = m.scale;
        let theme = active_theme();
        let display = ui.io().display_size;
        let toast_w = (300.0 * scale).min((display[0] - 24.0 * scale).max(180.0));
        let pad_x = (14.0 * scale).round();
        let pad_y = (10.0 * scale).round();
        let margin = (16.0 * scale).round();
        let gap = (8.0 * scale).round();
        let icon_sz = (15.0 * scale).round();
        let line_h = ui.text_line_height();
        let rounding = (theme.radius * scale).round();

        let mut cursor_bottom = display[1] - margin;
        for entry in self.entries.iter_mut().rev() {
            entry.elapsed += dt;
            let exiting = entry.elapsed >= entry.duration;
            entry.alpha.set_target(if exiting { 0.0 } else { 1.0 });
            entry.slide.set_target(if exiting { 0.0 } else { 1.0 });
            let a = entry.alpha.update(dt).clamp(0.0, 1.0);
            let s = entry.slide.update(dt).clamp(0.0, 1.0);
            if a <= 0.01 && exiting {
                continue;
            }

            let has_body = entry.body.as_deref().is_some_and(|b| !b.is_empty());
            let card_h = if has_body {
                pad_y * 2.0 + line_h * 2.0 + 4.0 * scale
            } else {
                pad_y * 2.0 + line_h
            };

            let slide_offset = (1.0 - s) * 18.0 * scale;
            let x0 = (display[0] - margin - toast_w + slide_offset).round();
            let y0 = (cursor_bottom - card_h).round();
            let x1 = x0 + toast_w;
            let y1 = y0 + card_h;
            cursor_bottom = y0 - gap;

            let accent_col = match entry.level {
                ToastLevel::Info => theme.accent,
                ToastLevel::Success => theme.ok,
                ToastLevel::Warn => theme.warn,
                ToastLevel::Error => theme.danger,
            };

            let _guard = push_render_alpha(a);
            {
                let dl = ui.get_foreground_draw_list();
                dl.add_rect([x0, y0], [x1, y1], apply_alpha(theme.surface_container_high))
                    .filled(true)
                    .rounding(rounding)
                    .build();
                dl.add_rect([x0, y0], [x1, y1], apply_alpha(theme.outline))
                    .rounding(rounding)
                    .thickness(1.0)
                    .build();

                // Progress bar cleanly inset from rounded corners along the bottom edge.
                let rem = (1.0 - (entry.elapsed / entry.duration).clamp(0.0, 1.0)).max(0.0);
                if rem > 0.005 {
                    let bar_inset = (rounding + 2.0).max(8.0 * scale);
                    let bar_w = (toast_w - bar_inset * 2.0).max(1.0);
                    let bar_h = (2.0 * scale).max(2.0);
                    dl.add_rect(
                        [x0 + bar_inset, y1 - bar_h - 1.0],
                        [x0 + bar_inset + bar_w * rem, y1 - 1.0],
                        apply_alpha(accent_col),
                    )
                    .filled(true)
                    .rounding(bar_h * 0.5)
                    .build();
                }

                let text_x = x0 + pad_x + icon_sz + 10.0 * scale;
                dl.add_text([text_x, y0 + pad_y], apply_alpha(theme.on_surface), &entry.title);
                if let Some(body) = entry.body.as_deref().filter(|b| !b.is_empty()) {
                    dl.add_text(
                        [text_x, y0 + pad_y + line_h + 2.0 * scale],
                        apply_alpha(theme.on_surface_variant),
                        body,
                    );
                }
            }
            let dl = ui.get_foreground_draw_list();
            dl.add_circle(
                [x0 + pad_x + icon_sz * 0.5, y0 + pad_y + line_h * 0.5],
                (4.0 * scale).max(3.5),
                apply_alpha(accent_col),
            )
            .filled(true)
            .build();
        }

        self.entries
            .retain(|e| !(e.elapsed >= e.duration && e.alpha.value() <= 0.02));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notification_manager_caps_visible_entries() {
        let mut mgr = NotificationManager::new();
        for i in 0..8 {
            mgr.info(format!("toast {i}"));
        }
        assert_eq!(mgr.entries.len(), 4);
    }
}
