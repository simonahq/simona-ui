//! Cross-backend soft elevation shadows rendered via ImGui DrawList.
//!
//! Draws concentric feathered rings outside the target rectangle using full-viewport
//! clipping so shadows respect window Z-order without bleeding into translucent interiors
//! and work identically across OpenGL (`glium`), DirectX 11 (`hudhook`), and other backends.

use crate::style::colors::apply_alpha;
use crate::style::metrics::UiMetrics;
use imgui::{DrawListMut, Ui};

/// Configurable soft drop-shadow parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowStyle {
    pub enabled: bool,
    /// Horizontal and vertical shadow offset in logical pixels (before UI scale).
    pub offset: [f32; 2],
    /// Outer feather radius in logical pixels.
    pub blur: f32,
    /// Uniform expansion (positive) or contraction (negative) before feathering.
    pub spread: f32,
    /// Base shadow RGBA (alpha controls peak opacity near the edge).
    pub color: [f32; 4],
    /// Number of concentric feather rings (2..=20).
    pub layers: u8,
}

impl ShadowStyle {
    pub const fn none() -> Self {
        Self {
            enabled: false,
            offset: [0.0, 0.0],
            blur: 0.0,
            spread: 0.0,
            color: [0.0, 0.0, 0.0, 0.0],
            layers: 0,
        }
    }

    /// Default elevation shadow for primary frames.
    pub const fn frame() -> Self {
        Self {
            enabled: true,
            offset: [0.0, 6.0],
            blur: 20.0,
            spread: 0.0,
            color: [0.0, 0.0, 0.0, 0.42],
            layers: 10,
        }
    }

    /// Elevation shadow for floating popups (`SettingsWindow`, `BindWindow`, `BurgerWindow`).
    pub const fn popup() -> Self {
        Self {
            enabled: true,
            offset: [0.0, 4.0],
            blur: 14.0,
            spread: 0.0,
            color: [0.0, 0.0, 0.0, 0.36],
            layers: 8,
        }
    }

    /// Subtle low-elevation shadow for cards and floating controls.
    pub const fn subtle() -> Self {
        Self {
            enabled: true,
            offset: [0.0, 2.0],
            blur: 8.0,
            spread: 0.0,
            color: [0.0, 0.0, 0.0, 0.24],
            layers: 6,
        }
    }

    pub const fn with_offset(mut self, x: f32, y: f32) -> Self {
        self.offset = [x, y];
        self
    }

    pub const fn with_blur(mut self, blur: f32) -> Self {
        self.blur = blur;
        self
    }

    pub const fn with_spread(mut self, spread: f32) -> Self {
        self.spread = spread;
        self
    }

    pub const fn with_alpha(mut self, alpha: f32) -> Self {
        self.color[3] = alpha;
        self
    }

    pub const fn with_color(mut self, color: [f32; 4]) -> Self {
        self.color = color;
        self
    }
}

impl Default for ShadowStyle {
    fn default() -> Self {
        Self::frame()
    }
}

/// Renders a soft feathered shadow strictly outside `[min, max]` in the current window's Z-order.
pub fn draw_shadow(
    ui: &Ui,
    min: [f32; 2],
    max: [f32; 2],
    rounding: f32,
    style: ShadowStyle,
) {
    let dl = ui.get_window_draw_list();
    draw_shadow_on(&dl, ui, min, max, rounding, style);
}

/// Renders a soft feathered shadow onto an explicit [`DrawListMut`] (e.g. foreground draw list
/// for overlay toasts rendered outside any ImGui window).
pub fn draw_shadow_on(
    dl: &DrawListMut<'_>,
    ui: &Ui,
    min: [f32; 2],
    max: [f32; 2],
    rounding: f32,
    style: ShadowStyle,
) {
    if !style.enabled
        || style.layers == 0
        || !(style.blur > 0.5 && style.blur.is_finite())
        || !(style.color[3] > 0.002 && style.color[3].is_finite())
        || !(min[0].is_finite()
            && min[1].is_finite()
            && max[0].is_finite()
            && max[1].is_finite()
            && min[0] < max[0]
            && min[1] < max[1])
    {
        return;
    }

    let m = UiMetrics::default();
    let layers = style.layers.clamp(2, 20) as usize;
    let blur = style.blur * m.scale;
    let spread = if style.spread.is_finite() {
        (style.spread * m.scale).max(0.0)
    } else {
        0.0
    };
    let ox = if style.offset[0].is_finite() {
        style.offset[0] * m.scale
    } else {
        0.0
    };
    let oy = if style.offset[1].is_finite() {
        style.offset[1] * m.scale
    } else {
        0.0
    };
    let step = blur / layers as f32;
    let offset_step = ox.abs().max(oy.abs()) / (layers - 1) as f32;
    let thickness = ((step + offset_step) * 1.25).max(1.0);
    let half_t = thickness * 0.5;
    let base_rounding = if rounding.is_finite() {
        rounding.max(0.0)
    } else {
        0.0
    };

    let base_col = apply_alpha(style.color);
    if !(base_col[3] > 0.002 && base_col[3].is_finite()) {
        return;
    }

    let [dw, dh] = ui.io().display_size;
    let clip_max = if dw > 0.0 && dh > 0.0 {
        [dw, dh]
    } else {
        [max[0] + blur + ox.abs() + 64.0, max[1] + blur + oy.abs() + 64.0]
    };

    // Weight normalization so total opacity stays consistent regardless of layer count.
    let norm = 2.0 / (layers as f32 + 1.0);
    dl.with_clip_rect([0.0, 0.0], clip_max, || {
        for i in 0..layers {
            let t = i as f32 / layers as f32;
            let falloff = (1.0 - t) * (1.0 - t);
            let alpha = (base_col[3] * falloff * norm * 1.65).min(base_col[3]);
            if alpha <= 0.002 {
                continue;
            }
            let (r_min, r_max, r) = shadow_ring_rect(
                min,
                max,
                base_rounding,
                spread,
                half_t,
                step,
                [ox, oy],
                i,
                layers,
            );
            if r_min[0] < r_max[0] && r_min[1] < r_max[1] {
                let col = [base_col[0], base_col[1], base_col[2], alpha];
                dl.add_rect(r_min, r_max, col)
                    .rounding(r)
                    .thickness(thickness)
                    .build();
            }
        }
    });
}

/// Computes the stroke centerline rectangle and corner radius for shadow ring `i`.
///
/// Interpolates `[ox, oy]` linearly from `0.0` at `i = 0` to full offset at `i = layers - 1`
/// so ring `0` hugs `[min, max]` tightly without leaving an offset gap ("chin") beneath rounded
/// corners while progressively extending the feather along the offset direction.
#[allow(clippy::too_many_arguments)]
fn shadow_ring_rect(
    min: [f32; 2],
    max: [f32; 2],
    base_rounding: f32,
    spread: f32,
    half_t: f32,
    step: f32,
    offset: [f32; 2],
    i: usize,
    layers: usize,
) -> ([f32; 2], [f32; 2], f32) {
    let shift_t = if layers > 1 {
        i as f32 / (layers - 1) as f32
    } else {
        0.0
    };
    let sx = offset[0] * shift_t;
    let sy = offset[1] * shift_t;
    let expand = spread + half_t + step * i as f32;
    let r_min = [min[0] + sx.min(0.0) - expand, min[1] + sy.min(0.0) - expand];
    let r_max = [max[0] + sx.max(0.0) + expand, max[1] + sy.max(0.0) + expand];
    let r = base_rounding + expand;
    (r_min, r_max, r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_shadow_starts_flush_and_overlaps_without_chin_gap() {
        let style = ShadowStyle::frame();
        let min = [100.0, 100.0];
        let max = [400.0, 300.0];
        let layers = style.layers as usize;
        let step = style.blur / layers as f32;
        let offset_step = style.offset[0].abs().max(style.offset[1].abs()) / (layers - 1) as f32;
        let thickness = ((step + offset_step) * 1.25).max(1.0);
        let half_t = thickness * 0.5;

        let (_, first_max, _) = shadow_ring_rect(
            min,
            max,
            10.0,
            0.0,
            half_t,
            step,
            style.offset,
            0,
            layers,
        );
        // Inner edge of ring 0 must sit flush against max[1] (no offset gap).
        assert!(((first_max[1] - half_t) - max[1]).abs() < 1e-4);

        let mut prev_outer_bottom = first_max[1] + half_t;
        for i in 1..layers {
            let (_, r_max, _) = shadow_ring_rect(
                min,
                max,
                10.0,
                0.0,
                half_t,
                step,
                style.offset,
                i,
                layers,
            );
            let inner_bottom = r_max[1] - half_t;
            assert!(
                inner_bottom <= prev_outer_bottom + 1e-4,
                "gap detected between shadow rings {} and {}",
                i - 1,
                i
            );
            prev_outer_bottom = r_max[1] + half_t;
        }
    }
}
