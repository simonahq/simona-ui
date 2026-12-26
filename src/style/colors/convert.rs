/// Converts an sRGB hex color (`0xRRGGBB`) and alpha into normalized `[0.0..1.0]` RGBA.
/// `imgui-glium-renderer` performs sRGB-to-linear conversion in its shader.
pub const fn hex(rgb: u32, alpha: f32) -> [f32; 4] {
    [
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
        alpha,
    ]
}

/// Packs normalized RGB `[0.0..1.0]` into `0xRRGGBB`.
pub fn rgb_to_u32(rgba: [f32; 4]) -> u32 {
    let r = (rgba[0].clamp(0.0, 1.0) * 255.0).round() as u32;
    let g = (rgba[1].clamp(0.0, 1.0) * 255.0).round() as u32;
    let b = (rgba[2].clamp(0.0, 1.0) * 255.0).round() as u32;
    (r << 16) | (g << 8) | b
}

/// Converts normalized RGB `[0.0..1.0]` into `(hue, sat, val)` with `hue` in `[0.0..1.0)`.
pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let r = r.clamp(0.0, 1.0);
    let g = g.clamp(0.0, 1.0);
    let b = b.clamp(0.0, 1.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta <= 1e-6 {
        0.0
    } else if (max - r).abs() <= 1e-6 {
        ((g - b) / delta).rem_euclid(6.0) / 6.0
    } else if (max - g).abs() <= 1e-6 {
        (((b - r) / delta) + 2.0) / 6.0
    } else {
        (((r - g) / delta) + 4.0) / 6.0
    };
    let sat = if max <= 1e-6 { 0.0 } else { delta / max };
    (hue.rem_euclid(1.0), sat.clamp(0.0, 1.0), max.clamp(0.0, 1.0))
}

/// Converts HSV (`hue: 0..1`, `sat: 0..1`, `val: 0..1`) into normalized RGB `[0.0..1.0]`.
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h6 = h.rem_euclid(1.0) * 6.0;
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - (h6 % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h6 < 1.0 {
        (c, x, 0.0)
    } else if h6 < 2.0 {
        (x, c, 0.0)
    } else if h6 < 3.0 {
        (0.0, c, x)
    } else if h6 < 4.0 {
        (0.0, x, c)
    } else if h6 < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    [r + m, g + m, b + m]
}

/// Parses a 6-digit ASCII hex RGB string (`"RRGGBB"` or `"#RRGGBB"`) into `0xRRGGBB`.
pub fn parse_hex_rgb(raw: &str) -> Option<u32> {
    let trimmed = raw.trim().trim_start_matches('#');
    if trimmed.len() == 6 && trimmed.is_ascii() && trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        u32::from_str_radix(trimmed, 16).ok()
    } else {
        None
    }
}

/// Converts HSV (`hue_deg: 0..360`, `sat: 0..1`, `val: 0..1`) into `0xRRGGBB`.
pub fn hsv_to_rgb_u32(hue_deg: f32, sat: f32, val: f32) -> u32 {
    let [r, g, b] = hsv_to_rgb(hue_deg.rem_euclid(360.0) / 360.0, sat, val);
    rgb_to_u32([r, g, b, 1.0])
}

/// Converts `0xRRGGBB` into `(hue_deg: 0..360, sat: 0..1, val: 0..1)`.
pub fn rgb_u32_to_hsv(rgb: u32) -> (f32, f32, f32) {
    let c = hex(rgb, 1.0);
    let (h, s, v) = rgb_to_hsv(c[0], c[1], c[2]);
    ((h * 360.0).rem_euclid(360.0), s, v)
}

fn relative_luminance(c: [f32; 4]) -> f32 {
    fn channel(v: f32) -> f32 {
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(c[0]) + 0.7152 * channel(c[1]) + 0.0722 * channel(c[2])
}

pub fn contrast_ratio(a: [f32; 4], b: [f32; 4]) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::colors::ACCENT_PRESETS;

    #[test]
    fn hsv_round_trip_preserves_color() {
        for preset in ACCENT_PRESETS {
            let (h, s, v) = rgb_u32_to_hsv(preset.rgb);
            let back = hsv_to_rgb_u32(h, s, v);
            let r_diff = (((preset.rgb >> 16) & 0xFF) as i32 - ((back >> 16) & 0xFF) as i32).abs();
            let g_diff = (((preset.rgb >> 8) & 0xFF) as i32 - ((back >> 8) & 0xFF) as i32).abs();
            let b_diff = ((preset.rgb & 0xFF) as i32 - (back & 0xFF) as i32).abs();
            assert!(
                r_diff <= 1 && g_diff <= 1 && b_diff <= 1,
                "round-trip mismatch for {}: 0x{:06X} -> 0x{:06X}",
                preset.name,
                preset.rgb,
                back
            );
        }
    }

    #[test]
    fn parse_hex_rgb_accepts_valid_and_rejects_invalid() {
        assert_eq!(parse_hex_rgb("#34B37A"), Some(0x34B37A));
        assert_eq!(parse_hex_rgb("  34b37a "), Some(0x34B37A));
        assert_eq!(parse_hex_rgb("+12345"), None);
        assert_eq!(parse_hex_rgb("12345"), None);
        assert_eq!(parse_hex_rgb("1234567"), None);
        assert_eq!(parse_hex_rgb("ééé"), None);
    }
}
