//! Visual primitives for shape-agnostic Drag & Drop zones, chips, insertion markers, and ghosts.

use crate::backend::dnd::{DropShape, DropZoneSpec, ZoneLayout};
use crate::style::colors::{active_theme, apply_alpha};
use crate::style::metrics::UiMetrics;
use crate::style::shadow::{ShadowStyle, draw_shadow};
use crate::wrapper::layout::Rect;
use imgui::{DrawListMut, Ui};

/// Renders a [`DropShape`] outline and subtle fill, highlighted when `hovered` is `true`.
pub fn draw_drop_shape(ui: &Ui, shape: &DropShape, active_drag: bool, hovered: bool) {
    let m = UiMetrics::default();
    let theme = active_theme();
    let rounding = theme.radius * m.scale;

    let fill = if hovered {
        let mut c = theme.primary_container;
        c[3] = 0.36;
        apply_alpha(c)
    } else if active_drag {
        let mut c = theme.surface_container_high;
        c[3] = 0.28;
        apply_alpha(c)
    } else {
        let mut c = theme.surface_container_low;
        c[3] = 0.16;
        apply_alpha(c)
    };

    let border = if hovered {
        apply_alpha(theme.primary)
    } else if active_drag {
        apply_alpha(theme.outline)
    } else {
        apply_alpha(theme.outline_variant)
    };
    let thickness = if hovered { 1.8 * m.scale } else { 1.0 * m.scale };

    let dl = ui.get_window_draw_list();
    match shape {
        DropShape::Rect(r) | DropShape::Custom { bounds: r, .. } => {
            dl.add_rect(r.min(), r.max(), fill)
                .rounding(rounding)
                .filled(true)
                .build();
            dl.add_rect(r.min(), r.max(), border)
                .rounding(rounding)
                .thickness(thickness)
                .build();
        }
        DropShape::Circle { center, radius } => {
            dl.add_circle(*center, *radius, fill).filled(true).build();
            dl.add_circle(*center, *radius, border)
                .thickness(thickness)
                .build();
        }
        DropShape::Polygon(verts) if verts.len() >= 3 => {
            fill_polygon(&dl, verts, fill);
            // Draw closed perimeter edge-by-edge with zero heap allocations.
            let n = verts.len();
            for i in 0..n {
                dl.add_line(verts[i], verts[(i + 1) % n], border)
                    .thickness(thickness)
                    .build();
            }
        }
        DropShape::Polygon(_) => {}
    }
}

/// Ear-clipping triangulation for arbitrary simple polygons (convex or concave).
fn fill_polygon(dl: &DrawListMut<'_>, verts: &[[f32; 2]], color: [f32; 4]) {
    let n = verts.len();
    if n < 3 {
        return;
    }
    if n == 3 {
        dl.add_triangle(verts[0], verts[1], verts[2], color)
            .filled(true)
            .build();
        return;
    }

    // Signed area determines winding order (CCW > 0 in screen coords means y-down CW).
    let mut area2 = 0.0f32;
    for i in 0..n {
        let a = verts[i];
        let b = verts[(i + 1) % n];
        area2 += a[0] * b[1] - b[0] * a[1];
    }
    let winding = if area2 >= 0.0 { 1.0 } else { -1.0 };

    let mut idx: Vec<usize> = (0..n).collect();
    let mut guard = n * n;
    while idx.len() > 3 && guard > 0 {
        guard -= 1;
        let m = idx.len();
        let mut clipped = false;
        for k in 0..m {
            let prev = idx[(k + m - 1) % m];
            let curr = idx[k];
            let next = idx[(k + 1) % m];
            let a = verts[prev];
            let b = verts[curr];
            let c = verts[next];
            if cross2(a, b, c) * winding <= 1e-5 {
                continue;
            }
            let any_inside = idx.iter().any(|&v| {
                v != prev && v != curr && v != next && point_in_tri(verts[v], a, b, c)
            });
            if !any_inside {
                dl.add_triangle(a, b, c, color).filled(true).build();
                idx.remove(k);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        dl.add_triangle(verts[idx[0]], verts[idx[1]], verts[idx[2]], color)
            .filled(true)
            .build();
    }
}

#[inline]
fn cross2(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

#[inline]
fn point_in_tri(p: [f32; 2], a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> bool {
    let d1 = cross2(p, a, b);
    let d2 = cross2(p, b, c);
    let d3 = cross2(p, c, a);
    let has_neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let has_pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(has_neg && has_pos)
}

/// Computes the default chip dimensions for a text label based on current font and `UiMetrics`.
pub fn default_chip_size(ui: &Ui, label: &str) -> [f32; 2] {
    let m = UiMetrics::default();
    let text_sz = ui.calc_text_size(label);
    let pad_x = m.padding() * 1.1;
    let h = (ui.text_line_height() + m.half_padding() * 2.0).round();
    [(text_sz[0] + pad_x * 2.0).round(), h]
}

/// Draws a default styled draggable chip inside `rect`.
/// When `ghost` is `true`, renders on the foreground draw list so it is never clipped by window edges.
pub fn draw_dnd_chip(ui: &Ui, rect: Rect, label: &str, hovered: bool, ghost: bool) {
    let m = UiMetrics::default();
    let theme = active_theme();
    let rounding = m.rounding_for(rect.h, false);

    if ghost {
        draw_shadow(ui, rect.min(), rect.max(), rounding, ShadowStyle::popup());
    }

    let mut bg = if ghost {
        theme.surface_container_highest
    } else if hovered {
        theme.surface_container_high
    } else {
        theme.surface_container
    };
    if ghost {
        bg[3] *= 0.92;
    }
    let border = if ghost || hovered {
        theme.primary
    } else {
        theme.outline_variant
    };
    let text_col = if ghost {
        theme.text_accent
    } else {
        theme.text_primary
    };

    let text_sz = ui.calc_text_size(label);
    let text_pos = [
        (rect.x + (rect.w - text_sz[0]) * 0.5).round(),
        (rect.y + (rect.h - text_sz[1]) * 0.5).round(),
    ];

    let dl = if ghost {
        ui.get_foreground_draw_list()
    } else {
        ui.get_window_draw_list()
    };
    dl.add_rect(rect.min(), rect.max(), apply_alpha(bg))
        .rounding(rounding)
        .filled(true)
        .build();
    dl.add_rect(rect.min(), rect.max(), apply_alpha(border))
        .rounding(rounding)
        .thickness(1.0 * m.scale)
        .build();
    dl.add_text(text_pos, apply_alpha(text_col), label);
}

/// Draws an insertion indicator line inside `zone` at `index` during reorder hover.
pub fn draw_insertion_marker(ui: &Ui, zone: &DropZoneSpec, slots: &[Rect], index: usize) {
    if slots.is_empty() {
        return;
    }
    let m = UiMetrics::default();
    let col = apply_alpha(active_theme().primary);
    let thick = (2.0 * m.scale).max(1.5);
    let half_gap = zone.gap * m.scale * 0.5;
    let clamped = index.min(slots.len());

    let (p0, p1) = match zone.layout {
        ZoneLayout::Vertical => {
            let (x0, x1, y) = if clamped < slots.len() {
                let s = slots[clamped];
                (s.x, s.x + s.w, s.y - half_gap)
            } else {
                let s = slots[slots.len() - 1];
                (s.x, s.x + s.w, s.y + s.h + half_gap)
            };
            ([x0, y.round()], [x1, y.round()])
        }
        ZoneLayout::Horizontal | ZoneLayout::Wrap => {
            let (x, y0, y1) = if clamped < slots.len() {
                let s = slots[clamped];
                (s.x - half_gap, s.y, s.y + s.h)
            } else {
                let s = slots[slots.len() - 1];
                (s.x + s.w + half_gap, s.y, s.y + s.h)
            };
            ([x.round(), y0], [x.round(), y1])
        }
    };

    let dl = ui.get_window_draw_list();
    dl.add_line(p0, p1, col).thickness(thick).build();
}
