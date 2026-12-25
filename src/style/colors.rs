use imgui::{Style, StyleColor};
use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering};

static ACTIVE_ALPHA_BITS: AtomicU32 = AtomicU32::new(1.0f32.to_bits());

thread_local! {
    static ACTIVE_THEME: Cell<SimonaTheme> = const { Cell::new(SimonaTheme::matte_dark()) };
}

#[inline]
pub fn active_theme() -> SimonaTheme {
    ACTIVE_THEME.with(Cell::get)
}

#[inline]
pub fn current_alpha() -> f32 {
    f32::from_bits(ACTIVE_ALPHA_BITS.load(Ordering::Relaxed))
}

/// Multiplies a color's alpha channel by the active window fade alpha.
#[inline]
pub fn apply_alpha(mut c: [f32; 4]) -> [f32; 4] {
    c[3] *= current_alpha();
    c
}

/// RAII guard that multiplies the active DrawList alpha scope for nested custom rendering.
pub struct RenderAlphaGuard {
    prev_bits: u32,
}

impl Drop for RenderAlphaGuard {
    fn drop(&mut self) {
        ACTIVE_ALPHA_BITS.store(self.prev_bits, Ordering::Relaxed);
    }
}

pub fn push_render_alpha(alpha: f32) -> RenderAlphaGuard {
    let prev_bits = ACTIVE_ALPHA_BITS.load(Ordering::Relaxed);
    let next = (f32::from_bits(prev_bits) * alpha.clamp(0.0, 1.0)).to_bits();
    ACTIVE_ALPHA_BITS.store(next, Ordering::Relaxed);
    RenderAlphaGuard { prev_bits }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccentPreset {
    pub name: &'static str,
    pub rgb: u32,
}

pub const DEFAULT_ACCENT_RGB: u32 = 0x34B37A;

pub const ACCENT_PRESETS: [AccentPreset; 8] = [
    AccentPreset {
        name: "Emerald",
        rgb: 0x34B37A,
    },
    AccentPreset {
        name: "Caramel",
        rgb: 0xC68B59,
    },
    AccentPreset {
        name: "Alabaster",
        rgb: 0xE8E8E8,
    },
    AccentPreset {
        name: "Cobalt",
        rgb: 0x3B82F6,
    },
    AccentPreset {
        name: "Coral",
        rgb: 0xE05A6D,
    },
    AccentPreset {
        name: "Amber",
        rgb: 0xE5A93C,
    },
    AccentPreset {
        name: "Teal",
        rgb: 0x2FB5A8,
    },
    AccentPreset {
        name: "Violet",
        rgb: 0x8B6CE8,
    },
];

/// Monochrome dark surface palette with tonal container hierarchy, state layers,
/// and a single customizable accent color.
#[derive(Debug, Clone, Copy)]
pub struct SimonaTheme {
    // Neutral monochrome dark surface ramp.
    pub surface_dim: [f32; 4],
    pub surface: [f32; 4],
    pub surface_container_lowest: [f32; 4],
    pub surface_container_low: [f32; 4],
    pub surface_container: [f32; 4],
    pub surface_container_high: [f32; 4],
    pub surface_container_highest: [f32; 4],
    pub on_surface: [f32; 4],
    pub on_surface_variant: [f32; 4],
    pub outline: [f32; 4],
    pub outline_variant: [f32; 4],

    // Accent roles.
    pub primary: [f32; 4],
    pub on_primary: [f32; 4],
    pub primary_container: [f32; 4],
    pub on_primary_container: [f32; 4],
    pub secondary: [f32; 4],
    pub on_secondary: [f32; 4],
    pub secondary_container: [f32; 4],
    pub on_secondary_container: [f32; 4],
    pub tertiary: [f32; 4],
    pub on_tertiary: [f32; 4],
    pub tertiary_container: [f32; 4],

    // Neutral alpha state layers.
    pub hover: [f32; 4],
    pub focus: [f32; 4],
    pub pressed: [f32; 4],
    pub dragged: [f32; 4],
    pub selected: [f32; 4],
    pub disabled: [f32; 4],

    // Semantic feedback roles.
    pub ok: [f32; 4],
    pub warn: [f32; 4],
    pub danger: [f32; 4],

    // Compatibility aliases synced with core surface and accent roles.
    pub background: [f32; 4],
    pub surface_elevated: [f32; 4],
    pub elevated: [f32; 4],
    pub editor_bg: [f32; 4],
    pub gutter_bg: [f32; 4],
    pub border_subtle: [f32; 4],
    pub button_secondary: [f32; 4],
    pub button_primary: [f32; 4],
    pub active: [f32; 4],
    pub accent: [f32; 4],
    pub accent_soft: [f32; 4],
    pub on_accent: [f32; 4],
    pub border: [f32; 4],
    pub text_primary: [f32; 4],
    pub text_muted: [f32; 4],
    pub radius: f32,
}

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

/// Converts HSV (`hue_deg: 0..360`, `sat: 0..1`, `val: 0..1`) into `0xRRGGBB`.
pub fn hsv_to_rgb_u32(hue_deg: f32, sat: f32, val: f32) -> u32 {
    let h = hue_deg.rem_euclid(360.0);
    let s = sat.clamp(0.0, 1.0);
    let v = val.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    rgb_to_u32([r + m, g + m, b + m, 1.0])
}

/// Converts `0xRRGGBB` into `(hue_deg: 0..360, sat: 0..1, val: 0..1)`.
pub fn rgb_u32_to_hsv(rgb: u32) -> (f32, f32, f32) {
    let c = hex(rgb, 1.0);
    let (r, g, b) = (c[0], c[1], c[2]);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta <= 1e-6 {
        0.0
    } else if (max - r).abs() <= 1e-6 {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() <= 1e-6 {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    let sat = if max <= 1e-6 { 0.0 } else { delta / max };
    (hue.rem_euclid(360.0), sat, max)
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

impl SimonaTheme {
    /// Strict near-black monochrome dark palette with refined emerald default accent.
    pub const fn matte_dark() -> Self {
        let on_surface = hex(0xECECEE, 1.0);
        let on_surface_variant = hex(0x8A8A92, 1.0);
        let primary = hex(DEFAULT_ACCENT_RGB, 1.0);
        let on_primary = hex(0x0B0B0C, 1.0);
        let surface_dim = hex(0x0B0B0C, 1.0);
        let surface_container_lowest = hex(0x0D0D0E, 1.0);
        let surface = hex(0x101011, 1.0);
        let surface_container_low = hex(0x141415, 1.0);
        let surface_container = hex(0x161617, 1.0);
        let surface_container_high = hex(0x1A1A1C, 1.0);
        let surface_container_highest = hex(0x212124, 1.0);
        let outline_variant = hex(0x1F1F22, 1.0);
        let outline = hex(0x2A2A2E, 1.0);

        Self {
            surface_dim,
            surface,
            surface_container_lowest,
            surface_container_low,
            surface_container,
            surface_container_high,
            surface_container_highest,
            on_surface,
            on_surface_variant,
            outline,
            outline_variant,

            primary,
            on_primary,
            primary_container: hex(0x1B3228, 1.0),
            on_primary_container: hex(0xCCF2DF, 1.0),
            secondary: hex(0x4FBF8A, 1.0),
            on_secondary: hex(0x091F14, 1.0),
            secondary_container: hex(0x14291F, 1.0),
            on_secondary_container: hex(0x9EE8C6, 1.0),
            tertiary: hex(0xC68B59, 1.0),
            on_tertiary: hex(0x1F1308, 1.0),
            tertiary_container: hex(0x332316, 1.0),

            hover: hex(0xFFFFFF, 0.055),
            focus: hex(0xFFFFFF, 0.09),
            pressed: hex(0xFFFFFF, 0.12),
            dragged: hex(0xFFFFFF, 0.16),
            selected: hex(DEFAULT_ACCENT_RGB, 0.14),
            disabled: hex(0xFFFFFF, 0.36),

            ok: hex(0x4FBF8A, 1.0),
            warn: hex(0xE2A53F, 1.0),
            danger: hex(0xEA5A54, 1.0),

            // Compatibility aliases.
            background: surface_dim,
            surface_elevated: surface_container_high,
            elevated: surface_container_highest,
            editor_bg: surface_container_lowest,
            gutter_bg: surface_dim,
            border_subtle: hex(0x1F1F22, 0.9),
            button_secondary: surface_container_high,
            button_primary: primary,
            active: hex(0xFFFFFF, 0.10),
            accent: primary,
            accent_soft: hex(DEFAULT_ACCENT_RGB, 0.14),
            on_accent: on_primary,
            border: outline_variant,
            text_primary: on_surface,
            text_muted: on_surface_variant,
            radius: 6.0,
        }
    }

    /// Recomputes all accent-derived roles from an sRGB `0xRRGGBB` value,
    /// picking dark or light `on_primary` ink automatically for maximum contrast.
    pub fn with_accent(mut self, rgb: u32) -> Self {
        let primary = hex(rgb, 1.0);
        let dark_ink = hex(0x0B0B0C, 1.0);
        let light_ink = hex(0xF5F5F7, 1.0);
        let on_primary = if contrast_ratio(primary, dark_ink) >= contrast_ratio(primary, light_ink)
        {
            dark_ink
        } else {
            light_ink
        };
        let primary_container = [
            self.surface_container[0] + (primary[0] - self.surface_container[0]) * 0.18,
            self.surface_container[1] + (primary[1] - self.surface_container[1]) * 0.18,
            self.surface_container[2] + (primary[2] - self.surface_container[2]) * 0.18,
            1.0,
        ];
        let on_primary_container = [
            0.95 + (primary[0] - 0.95) * 0.22,
            0.95 + (primary[1] - 0.95) * 0.22,
            0.95 + (primary[2] - 0.95) * 0.22,
            1.0,
        ];
        let soft = [primary[0], primary[1], primary[2], 0.14];

        self.primary = primary;
        self.on_primary = on_primary;
        self.primary_container = primary_container;
        self.on_primary_container = on_primary_container;
        self.selected = soft;
        self.accent = primary;
        self.accent_soft = soft;
        self.on_accent = on_primary;
        self.button_primary = primary;
        self
    }

    pub fn apply(&self, style: &mut Style) {
        ACTIVE_THEME.with(|cell| cell.set(*self));
        style.window_rounding = self.radius + 2.0;
        style.child_rounding = self.radius;
        style.frame_rounding = self.radius;
        style.popup_rounding = self.radius + 2.0;
        style.scrollbar_rounding = 999.0;
        style.grab_rounding = self.radius;
        style.tab_rounding = self.radius;

        style.window_border_size = 1.0;
        style.child_border_size = 0.0;
        style.frame_border_size = 0.0;
        style.popup_border_size = 1.0;

        style.window_padding = [16.0, 16.0];
        style.frame_padding = [10.0, 6.0];
        style.item_spacing = [10.0, 8.0];
        style.item_inner_spacing = [8.0, 6.0];
        style.scrollbar_size = 7.0 * crate::style::metrics::ui_scale();
        style.grab_min_size = 12.0;

        let c = &mut style.colors;
        c[StyleColor::Text as usize] = self.on_surface;
        c[StyleColor::TextDisabled as usize] = self.on_surface_variant;
        c[StyleColor::WindowBg as usize] = self.surface;
        c[StyleColor::ChildBg as usize] = self.surface_container_lowest;
        c[StyleColor::PopupBg as usize] = self.surface_container;
        c[StyleColor::Border as usize] = self.outline_variant;
        c[StyleColor::BorderShadow as usize] = [0.0, 0.0, 0.0, 0.0];

        c[StyleColor::FrameBg as usize] = self.surface_container_high;
        c[StyleColor::FrameBgHovered as usize] = self.hover;
        c[StyleColor::FrameBgActive as usize] = self.pressed;

        c[StyleColor::TitleBg as usize] = self.surface;
        c[StyleColor::TitleBgActive as usize] = self.surface;
        c[StyleColor::TitleBgCollapsed as usize] = self.surface;

        c[StyleColor::MenuBarBg as usize] = self.surface_container_lowest;
        c[StyleColor::ScrollbarBg as usize] = [0.0, 0.0, 0.0, 0.0];
        c[StyleColor::ScrollbarGrab as usize] =
            [self.on_surface[0], self.on_surface[1], self.on_surface[2], 0.16];
        c[StyleColor::ScrollbarGrabHovered as usize] =
            [self.on_surface[0], self.on_surface[1], self.on_surface[2], 0.30];
        c[StyleColor::ScrollbarGrabActive as usize] =
            [self.on_surface[0], self.on_surface[1], self.on_surface[2], 0.46];

        c[StyleColor::CheckMark as usize] = self.primary;
        c[StyleColor::SliderGrab as usize] = self.primary;
        c[StyleColor::SliderGrabActive as usize] = self.primary;

        c[StyleColor::Button as usize] = self.surface_container_high;
        c[StyleColor::ButtonHovered as usize] = self.surface_container_highest;
        c[StyleColor::ButtonActive as usize] = self.pressed;

        c[StyleColor::Header as usize] = self.selected;
        c[StyleColor::HeaderHovered as usize] = self.hover;
        c[StyleColor::HeaderActive as usize] = self.pressed;

        c[StyleColor::Separator as usize] = self.border_subtle;
        c[StyleColor::SeparatorHovered as usize] = self.primary;
        c[StyleColor::SeparatorActive as usize] = self.primary;

        c[StyleColor::ResizeGrip as usize] = [0.0, 0.0, 0.0, 0.0];
        c[StyleColor::ResizeGripHovered as usize] = self.selected;
        c[StyleColor::ResizeGripActive as usize] = self.primary;

        c[StyleColor::Tab as usize] = self.surface_container;
        c[StyleColor::TabHovered as usize] = self.hover;
        c[StyleColor::TabActive as usize] = self.selected;
    }
}

impl Default for SimonaTheme {
    fn default() -> Self {
        Self::matte_dark()
    }
}

pub const DEFAULT_THEME: SimonaTheme = SimonaTheme::matte_dark();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matte_dark_meets_wcag_aa_contrast() {
        let t = SimonaTheme::matte_dark();
        let pairs = [
            ("on_surface / surface", t.on_surface, t.surface),
            (
                "on_surface_variant / surface_container",
                t.on_surface_variant,
                t.surface_container,
            ),
            ("on_primary / primary", t.on_primary, t.primary),
            (
                "on_primary_container / primary_container",
                t.on_primary_container,
                t.primary_container,
            ),
            (
                "on_secondary_container / secondary_container",
                t.on_secondary_container,
                t.secondary_container,
            ),
        ];
        for (name, fg, bg) in pairs {
            let ratio = contrast_ratio(fg, bg);
            assert!(ratio >= 4.5, "{name} contrast {ratio:.2}:1 is below 4.5:1");
        }
    }

    #[test]
    fn all_accent_presets_meet_wcag_aa_contrast() {
        for preset in ACCENT_PRESETS {
            let t = SimonaTheme::matte_dark().with_accent(preset.rgb);
            let ratio = contrast_ratio(t.on_primary, t.primary);
            assert!(
                ratio >= 4.5,
                "preset {} (0x{:06X}) on_primary contrast {:.2}:1 is below 4.5:1",
                preset.name,
                preset.rgb,
                ratio
            );
            let container_ratio = contrast_ratio(t.on_primary_container, t.primary_container);
            assert!(
                container_ratio >= 4.5,
                "preset {} container contrast {:.2}:1 is below 4.5:1",
                preset.name,
                container_ratio
            );
        }
    }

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
}
