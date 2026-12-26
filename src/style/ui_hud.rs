//! Shared visual surface and element renderers for modular HUD widgets (`wrapper::hud`).

use crate::style::colors::{active_theme, apply_alpha};
use crate::style::metrics::UiMetrics;
use crate::style::shadow::{ShadowStyle, draw_shadow};
use crate::wrapper::layout::Rect;
use imgui::Ui;

/// Draws a standard HUD panel surface with elevation shadow, rounded background, and border.
/// Highlights the border with `theme.primary` while being dragged or hovered in drag-enabled mode.
pub fn draw_hud_panel(
    ui: &Ui,
    rect: Rect,
    rounding: f32,
    shadow: ShadowStyle,
    dragging: bool,
    drag_hovered: bool,
) {
    let m = UiMetrics::default();
    let theme = active_theme();

    draw_shadow(ui, rect.min(), rect.max(), rounding, shadow);

    let bg = apply_alpha(theme.surface_container);
    let border = if dragging {
        apply_alpha(theme.primary)
    } else if drag_hovered {
        apply_alpha(theme.outline)
    } else {
        apply_alpha(theme.outline_variant)
    };
    let thick = if dragging { 1.5 * m.scale } else { 1.0 * m.scale };

    let dl = ui.get_window_draw_list();
    dl.add_rect(rect.min(), rect.max(), bg)
        .rounding(rounding)
        .filled(true)
        .build();
    dl.add_rect(rect.min(), rect.max(), border)
        .rounding(rounding)
        .thickness(thick)
        .build();
}

/// Draws a horizontal divider line inside a HUD panel at screen-space `y`.
pub fn draw_hud_divider(ui: &Ui, x0: f32, x1: f32, y: f32) {
    let m = UiMetrics::default();
    let col = apply_alpha(active_theme().outline_variant);
    let dl = ui.get_window_draw_list();
    dl.add_line([x0, y.round()], [x1, y.round()], col)
        .thickness(1.0 * m.scale)
        .build();
}

/// Draws an animated horizontal progress bar (`0.0..=1.0`) inside `rect`.
pub fn draw_hud_progress_bar(ui: &Ui, rect: Rect, fraction: f32, bar_color: Option<[f32; 4]>) {
    let m = UiMetrics::default();
    let theme = active_theme();
    let r = m.pill_rounding(rect.h);
    let frac = fraction.clamp(0.0, 1.0);
    let fill_col = apply_alpha(bar_color.unwrap_or(theme.primary));
    let track_col = apply_alpha(theme.surface_container_highest);

    let dl = ui.get_window_draw_list();
    dl.add_rect(rect.min(), rect.max(), track_col)
        .rounding(r)
        .filled(true)
        .build();

    let fill_w = (rect.w * frac).round();
    if fill_w > 0.5 {
        dl.add_rect(rect.min(), [rect.x + fill_w, rect.y + rect.h], fill_col)
            .rounding(r)
            .filled(true)
            .build();
    }
}

/// Draws a foreground translucent ghost outline showing the target position during `DragMode::Ghost`.
pub fn draw_drag_ghost(ui: &Ui, rect: Rect, rounding: f32) {
    let m = UiMetrics::default();
    let theme = active_theme();
    let mut fill = theme.primary;
    fill[3] = 0.12;
    let border = apply_alpha(theme.primary);
    let dl = ui.get_foreground_draw_list();
    dl.add_rect(rect.min(), rect.max(), apply_alpha(fill))
        .rounding(rounding)
        .filled(true)
        .build();
    dl.add_rect(rect.min(), rect.max(), border)
        .rounding(rounding)
        .thickness(1.5 * m.scale)
        .build();
}
