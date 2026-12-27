//! Built-in animated toast notification manager rendered on the foreground overlay.

use crate::backend::animation::AnimValue;
use crate::style::{
    colors::{active_theme, apply_alpha, push_render_alpha},
    icons::{self, IconKind},
    metrics::UiMetrics,
    shadow::{ShadowStyle, draw_shadow_on},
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

impl ToastLevel {
    #[inline]
    pub const fn default_icon(self) -> IconKind {
        match self {
            Self::Info => IconKind::Bell,
            Self::Success => IconKind::CheckCircle,
            Self::Warn | Self::Error => IconKind::AlertTriangle,
        }
    }
}

struct ToastEntry {
    title: String,
    body: Option<String>,
    level: ToastLevel,
    icon: Option<IconKind>,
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
    /// When `true`, draws a subtle tonal pill behind each toast's icon (`false` by default).
    pub icon_badge: bool,
}

impl NotificationManager {
    pub fn new() -> Self {
        Self {
            entries: VecDeque::new(),
            max_visible: 4,
            icon_badge: false,
        }
    }

    pub const fn with_icon_badge(mut self, enabled: bool) -> Self {
        self.icon_badge = enabled;
        self
    }

    /// Pushes a toast with the default icon for `level`.
    pub fn push(
        &mut self,
        level: ToastLevel,
        title: impl Into<String>,
        body: Option<String>,
        duration_secs: f32,
    ) {
        self.push_with_icon(level, Some(level.default_icon()), title, body, duration_secs);
    }

    /// Pushes a toast with an explicit icon (`Some(IconKind)` or `None` for text-only).
    pub fn push_with_icon(
        &mut self,
        level: ToastLevel,
        icon: Option<IconKind>,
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
            icon,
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
        let toast_w = (312.0 * scale).min((display[0] - m.padding() * 2.0).max(196.0 * scale));
        let pad_x = (m.padding() * 1.45).round();
        let pad_y = (m.padding() * 1.1).round();
        let margin = (m.padding() * 1.6).round();
        let gap = (m.padding() * 0.95).round();
        let line_h = ui.text_line_height();
        let icon_sz = (line_h * 1.1).round();
        let slot_sz = if self.icon_badge {
            (icon_sz + m.padding() * 0.95).round()
        } else {
            icon_sz
        };
        let icon_gap = (m.padding() * 1.1).round();
        let body_gap = (m.half_padding() * 0.7).round();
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
            let text_block_h = if has_body {
                line_h * 2.0 + body_gap
            } else {
                line_h
            };
            let content_h = if entry.icon.is_some() {
                text_block_h.max(slot_sz)
            } else {
                text_block_h
            };
            let card_h = (pad_y * 2.0 + content_h).round();

            let slide_offset = (1.0 - s) * 18.0 * scale;
            let x0 = (display[0] - margin - toast_w + slide_offset).round();
            let y0 = (cursor_bottom - card_h).round();
            let x1 = x0 + toast_w;
            let y1 = y0 + card_h;
            cursor_bottom = y0 - gap;

            let accent_col = match entry.level {
                ToastLevel::Info => theme.primary,
                ToastLevel::Success => theme.ok,
                ToastLevel::Warn => theme.warn,
                ToastLevel::Error => theme.danger,
            };

            let _guard = push_render_alpha(a);
            let dl = ui.get_foreground_draw_list();
            draw_shadow_on(&dl, ui, [x0, y0], [x1, y1], rounding, ShadowStyle::popup());
            dl.add_rect([x0, y0], [x1, y1], apply_alpha(theme.surface_container))
                .filled(true)
                .rounding(rounding)
                .build();
            dl.add_rect([x0, y0], [x1, y1], apply_alpha(theme.outline_variant))
                .rounding(rounding)
                .thickness(1.0 * scale)
                .build();

            // Progress bar cleanly inset from rounded corners along the bottom edge.
            let rem = (1.0 - (entry.elapsed / entry.duration).clamp(0.0, 1.0)).max(0.0);
            if rem > 0.005 {
                let bar_inset = (rounding + 2.0).max(8.0 * scale);
                let bar_w = (toast_w - bar_inset * 2.0).max(1.0);
                let bar_h = (2.5 * scale).max(2.0);
                dl.add_rect(
                    [x0 + bar_inset, y1 - bar_h - 1.0],
                    [x0 + bar_inset + bar_w * rem, y1 - 1.0],
                    apply_alpha(accent_col),
                )
                .filled(true)
                .rounding(bar_h * 0.5)
                .build();
            }

            let mut text_x = x0 + pad_x;
            if let Some(kind) = entry.icon {
                let bx = x0 + pad_x;
                let by = (y0 + (card_h - slot_sz) * 0.5).round();
                if self.icon_badge {
                    let badge_bg = [accent_col[0], accent_col[1], accent_col[2], 0.16];
                    dl.add_rect(
                        [bx, by],
                        [bx + slot_sz, by + slot_sz],
                        apply_alpha(badge_bg),
                    )
                    .filled(true)
                    .rounding((rounding * 0.85).max(4.0 * scale))
                    .build();
                }
                let ix = bx + (slot_sz - icon_sz) * 0.5;
                let iy = by + (slot_sz - icon_sz) * 0.5;
                icons::draw_icon_on(&dl, kind, [ix, iy], icon_sz, accent_col);
                text_x = bx + slot_sz + icon_gap;
            }

            let text_y = (y0 + (card_h - text_block_h) * 0.5).round();
            dl.add_text([text_x.round(), text_y], apply_alpha(theme.text_primary), &entry.title);
            if let Some(body) = entry.body.as_deref().filter(|b| !b.is_empty()) {
                dl.add_text(
                    [text_x.round(), (text_y + line_h + body_gap).round()],
                    apply_alpha(theme.text_muted),
                    body,
                );
            }
        }

        self.entries
            .retain(|e| !(e.elapsed >= e.duration && e.alpha.value() <= 0.02));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notification_manager_caps_visible_entries_and_preserves_custom_icon() {
        let mut mgr = NotificationManager::new();
        for i in 0..8 {
            mgr.info(format!("toast {i}"));
        }
        assert_eq!(mgr.entries.len(), 4);

        mgr.push_with_icon(
            ToastLevel::Success,
            Some(IconKind::Plug),
            "Connected",
            Some("Device ready".into()),
            3.0,
        );
        assert_eq!(mgr.entries.back().and_then(|e| e.icon), Some(IconKind::Plug));
    }
}
