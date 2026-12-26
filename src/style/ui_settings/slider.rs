use crate::backend::animation::AnimValue;
use crate::style::{
    colors::{active_theme, apply_alpha},
    metrics::UiMetrics,
};
use imgui::Ui;

/// Draws a slim horizontal slider with a track, accent fill, circular knob, and right-aligned readout.
#[allow(clippy::too_many_arguments)]
pub fn draw_slim_slider(
    ui: &Ui,
    id: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    readout: &str,
    total_w: f32,
    hover_anim: &mut AnimValue,
) -> bool {
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    let span = (hi - lo).max(1e-6);
    let eps = (span * 1e-4).max(1e-7);

    let m = UiMetrics::default();
    let scale = m.scale;
    let theme = active_theme();
    let dt = ui.io().delta_time.clamp(0.0, 0.05);
    let hit_h = (m.toggle_height * scale).round();
    let label_w = (m.padding() * 6.5).round();
    let gap = m.medium_padding().round();
    let track_w = (total_w - label_w - gap).max(60.0);
    let rail_h = (2.5 * scale).max(2.0);
    let start_local = ui.cursor_pos();
    let start_screen = ui.cursor_screen_pos();

    // Right-aligned readout on the left side of the track.
    let text_sz = ui.calc_text_size(readout);
    {
        let dl = ui.get_window_draw_list();
        dl.add_text(
            [
                start_screen[0] + (label_w - text_sz[0]).max(0.0),
                start_screen[1] + (hit_h - text_sz[1]) * 0.5,
            ],
            apply_alpha(theme.on_surface_variant),
            readout,
        );
    }

    ui.set_cursor_pos([start_local[0] + label_w + gap, start_local[1]]);
    let _ = ui.invisible_button(id, [track_w, hit_h]);
    let hovered = ui.is_item_hovered();
    let active = ui.is_item_active();
    hover_anim.set_target(if hovered || active { 1.0 } else { 0.0 });
    let h_t = hover_anim.update(dt);

    let pos = ui.item_rect_min();
    let mut changed = false;
    if active {
        let mouse_x = ui.io().mouse_pos[0];
        let t = ((mouse_x - pos[0]) / track_w.max(1.0)).clamp(0.0, 1.0);
        let next = lo + t * (hi - lo);
        if (next - *value).abs() > eps {
            *value = next;
            changed = true;
        }
    }

    let frac = ((*value - lo) / span).clamp(0.0, 1.0);
    let cy = pos[1] + hit_h * 0.5;
    let fill_x = pos[0] + track_w * frac;
    let knob_r = ((5.5 + 1.2 * h_t) * scale).round();

    {
        let dl = ui.get_window_draw_list();
        dl.add_rect(
            [pos[0], cy - rail_h * 0.5],
            [pos[0] + track_w, cy + rail_h * 0.5],
            apply_alpha(theme.outline),
        )
        .filled(true)
        .rounding(99.0)
        .build();

        if frac > 0.002 {
            dl.add_rect(
                [pos[0], cy - rail_h * 0.5],
                [fill_x, cy + rail_h * 0.5],
                apply_alpha(theme.accent),
            )
            .filled(true)
            .rounding(99.0)
            .build();
        }

        dl.add_circle([fill_x, cy], knob_r, apply_alpha(theme.on_surface))
            .filled(true)
            .build();
    }

    changed
}
