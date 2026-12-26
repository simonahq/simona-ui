use crate::backend::animation::{AnimValue, lerp_color};
use crate::style::{
    colors::{active_theme, apply_alpha},
    icons::{self, IconKind},
    metrics::UiMetrics,
};
use imgui::Ui;

#[derive(Debug, Clone, Copy)]
pub struct TitlebarNavItem<'a> {
    pub id: &'a str,
    pub icon: IconKind,
    pub tooltip: &'a str,
}

/// Draws centered icon-only navigation tabs in a titlebar with a crisp bottom accent underline
/// on the active tab. Returns `(clicked_index, [x_min, x_max])` in window-local coordinates
/// so callers can keep drag regions clear of the navigation strip.
pub fn draw_titlebar_nav(
    ui: &Ui,
    center_x: f32,
    top_y: f32,
    bar_h: f32,
    items: &[TitlebarNavItem<'_>],
    active_index: usize,
    hover_anims: &mut [AnimValue],
) -> (Option<usize>, [f32; 2]) {
    if items.is_empty() {
        return (None, [center_x, center_x]);
    }
    let m = UiMetrics::default();
    let scale = m.scale;
    let theme = active_theme();
    let item_w = (m.row_h() * 1.45).round();
    let gap = m.half_padding().round();
    let total_w = items.len() as f32 * item_w + (items.len().saturating_sub(1)) as f32 * gap;
    let start_x = (center_x - total_w * 0.5).round();
    let icon_sz = (bar_h * 0.44).clamp(13.0 * scale, 18.0 * scale).round();
    let indicator_w = (item_w * 0.55).round();
    let indicator_h = (2.0 * scale).max(2.0);
    let hover_rounding = m.rounding_for(bar_h, false);

    let idle_col = [
        theme.on_surface_variant[0],
        theme.on_surface_variant[1],
        theme.on_surface_variant[2],
        0.78,
    ];
    let hover_col = lerp_color(theme.on_surface_variant, theme.on_surface, 0.55);

    let mut clicked = None;
    for (i, item) in items.iter().enumerate() {
        let x = start_x + i as f32 * (item_w + gap);
        ui.set_cursor_pos([x, top_y]);
        let hit = ui.invisible_button(item.id, [item_w, bar_h]);
        if hit {
            clicked = Some(i);
        }
        let hovered = ui.is_item_hovered();
        let active = i == active_index;
        let dt = ui.io().delta_time.clamp(0.0, 0.05);
        let h_t = if let Some(anim) = hover_anims.get_mut(i) {
            anim.set_target(if hovered { 1.0 } else { 0.0 });
            anim.update(dt)
        } else if hovered {
            1.0
        } else {
            0.0
        };

        let pos = ui.item_rect_min();
        let max = ui.item_rect_max();

        {
            let dl = ui.get_window_draw_list();
            if h_t > 0.01 && !active {
                let bg = apply_alpha([
                    theme.hover[0],
                    theme.hover[1],
                    theme.hover[2],
                    theme.hover[3] * h_t,
                ]);
                let pad_y = (4.0 * scale).round();
                dl.add_rect([pos[0] + 2.0, pos[1] + pad_y], [max[0] - 2.0, max[1] - pad_y], bg)
                    .filled(true)
                    .rounding(hover_rounding)
                    .build();
            }

            if active {
                let ix0 = (pos[0] + (item_w - indicator_w) * 0.5).round();
                let iy0 = (max[1] - indicator_h).round();
                dl.add_rect(
                    [ix0, iy0],
                    [ix0 + indicator_w, max[1]],
                    apply_alpha(theme.accent),
                )
                .filled(true)
                .rounding(1.0)
                .build();
            }
        }

        let icon_color = if active {
            theme.on_surface
        } else {
            lerp_color(idle_col, hover_col, h_t)
        };
        let icon_pos = [
            pos[0] + (item_w - icon_sz) * 0.5,
            pos[1] + (bar_h - icon_sz) * 0.5,
        ];
        icons::draw_icon(ui, item.icon, icon_pos, icon_sz, icon_color);

        if hovered && !item.tooltip.is_empty() {
            ui.tooltip_text(item.tooltip);
        }
    }

    (clicked, [start_x, start_x + total_w])
}
