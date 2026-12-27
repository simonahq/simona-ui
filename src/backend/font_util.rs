//! Lightweight text rendering helpers with alignment, clipping, and description layouts.

use crate::style::{
    colors::{active_theme, apply_alpha},
    metrics::UiMetrics,
};
use imgui::Ui;

pub struct FontUtil;

impl FontUtil {
    #[inline]
    pub fn text(ui: &Ui, pos: [f32; 2], color: [f32; 4], text: &str) {
        let dl = ui.get_window_draw_list();
        dl.add_text([pos[0].round(), pos[1].round()], apply_alpha(color), text);
    }

    #[inline]
    pub fn text_centered(ui: &Ui, min: [f32; 2], max: [f32; 2], color: [f32; 4], text: &str) {
        let sz = ui.calc_text_size(text);
        let x = min[0] + ((max[0] - min[0]) - sz[0]) * 0.5;
        let y = min[1] + ((max[1] - min[1]) - sz[1]) * 0.5;
        Self::text(ui, [x, y], color, text);
    }

    #[inline]
    pub fn text_right(ui: &Ui, right_x: f32, y: f32, color: [f32; 4], text: &str) {
        let sz = ui.calc_text_size(text);
        Self::text(ui, [right_x - sz[0], y], color, text);
    }

    /// Draws `text` clipped cleanly to `max_width` so it never bleeds into neighboring controls.
    #[inline]
    pub fn text_clipped(ui: &Ui, pos: [f32; 2], max_width: f32, color: [f32; 4], text: &str) {
        let line_h = ui.text_line_height();
        let dl = ui.get_window_draw_list();
        dl.with_clip_rect_intersect(
            [pos[0], pos[1] - 2.0],
            [pos[0] + max_width.max(1.0), pos[1] + line_h + 4.0],
            || {
                dl.add_text([pos[0].round(), pos[1].round()], apply_alpha(color), text);
            },
        );
    }

    /// Draws a stacked title + muted description block and returns total height consumed.
    pub fn title_and_description(
        ui: &Ui,
        pos: [f32; 2],
        title: &str,
        description: Option<&str>,
    ) -> f32 {
        let theme = active_theme();
        let line_h = ui.text_line_height();
        let gap = (UiMetrics::default().half_padding() * 0.5).round();
        Self::text(ui, pos, theme.on_surface, title);
        if let Some(desc) = description {
            Self::text(
                ui,
                [pos[0], pos[1] + line_h + gap],
                theme.on_surface_variant,
                desc,
            );
            line_h * 2.0 + gap
        } else {
            line_h
        }
    }
}

/// Formats `prefix` followed by decimal `id` into `buf` without heap allocations.
/// Truncates to `prefix` (or `""` if `prefix` does not fit) when `buf` is too small.
pub fn format_id_u64<'a>(buf: &'a mut [u8], prefix: &str, id: u64) -> &'a str {
    let p = prefix.as_bytes();
    if p.len() > buf.len() {
        return "";
    }
    buf[..p.len()].copy_from_slice(p);
    let mut len = p.len();

    let mut digits = [0u8; 20];
    let mut n = id;
    let mut d = digits.len();
    if n == 0 {
        d -= 1;
        digits[d] = b'0';
    } else {
        while n > 0 {
            d -= 1;
            digits[d] = b'0' + (n % 10) as u8;
            n /= 10;
        }
    }
    let digit_bytes = &digits[d..];
    if len + digit_bytes.len() <= buf.len() {
        buf[len..len + digit_bytes.len()].copy_from_slice(digit_bytes);
        len += digit_bytes.len();
    }
    std::str::from_utf8(&buf[..len]).unwrap_or("")
}

/// Formats `value` with one decimal place (`"{value:.1}"`) into `buf` without heap allocations.
pub fn format_f32_1(buf: &mut [u8], value: f32) -> &str {
    use std::io::Write;
    let mut cur = std::io::Cursor::new(&mut *buf);
    let _ = write!(cur, "{value:.1}");
    let len = cur.position() as usize;
    std::str::from_utf8(&buf[..len]).unwrap_or("0.0")
}

#[cfg(test)]
mod tests {
    use super::{format_f32_1, format_id_u64};

    #[test]
    fn format_id_u64_covers_bounds() {
        let mut buf = [0u8; 40];
        assert_eq!(format_id_u64(&mut buf, "##bind_shell_", 0), "##bind_shell_0");
        assert_eq!(format_id_u64(&mut buf, "##hud_", 42), "##hud_42");
        assert_eq!(
            format_id_u64(&mut buf, "##id_", u64::MAX),
            "##id_18446744073709551615"
        );
        let mut small = [0u8; 6];
        assert_eq!(format_id_u64(&mut small, "##hud_", 999), "##hud_");
        let mut tiny = [0u8; 2];
        assert_eq!(format_id_u64(&mut tiny, "##hud_", 1), "");
    }

    #[test]
    fn format_f32_1_formats_decimals() {
        let mut buf = [0u8; 24];
        assert_eq!(format_f32_1(&mut buf, 0.0), "0.0");
        assert_eq!(format_f32_1(&mut buf, 59.9), "59.9");
        assert_eq!(format_f32_1(&mut buf, -12.34), "-12.3");
        assert_eq!(format_f32_1(&mut buf, 280.0), "280.0");
    }
}
