//! Reusable description block and styled modal popup helpers.

use crate::backend::animation::AnimValue;
use crate::style::{
    colors::active_theme,
    metrics::ui_scale,
    ui_button::{ButtonSpec, ContentAlign, draw_button},
    ui_divider,
};
use imgui::Ui;

/// Draws a muted helper description line with standard spacing.
pub fn draw_description(ui: &Ui, text: &str) {
    let theme = active_theme();
    ui.text_colored(theme.on_surface_variant, text);
}

/// Result of a standard two-button confirmation popup body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmAction {
    None,
    Confirm,
    Cancel,
}

/// Draws a modular modal header, divider, custom `body(ui)` slot, and Cancel / Confirm buttons.
#[allow(clippy::too_many_arguments)]
pub fn draw_modal_body_with(
    ui: &Ui,
    title: &str,
    confirm_label: &str,
    cancel_label: &str,
    confirm_hover: &mut AnimValue,
    cancel_hover: &mut AnimValue,
    body: impl FnOnce(&Ui),
) -> ConfirmAction {
    let scale = ui_scale();
    let theme = active_theme();
    ui.text_colored(theme.on_surface, title);
    ui.dummy([0.0, 4.0 * scale]);
    ui_divider::draw(ui);
    ui.dummy([0.0, 8.0 * scale]);
    body(ui);
    ui.dummy([0.0, 12.0 * scale]);

    let btn_h = (32.0 * scale).round();
    let confirm_w = (ui.calc_text_size(confirm_label)[0] + 28.0 * scale).max(88.0 * scale);
    let cancel_w = (ui.calc_text_size(cancel_label)[0] + 28.0 * scale).max(82.0 * scale);
    let gap = (8.0 * scale).round();
    let right_edge = ui.window_content_region_max()[0];
    ui.set_cursor_pos([
        (right_edge - confirm_w - cancel_w - gap).max(0.0),
        ui.cursor_pos()[1],
    ]);

    let mut cancel_spec = ButtonSpec::new("##popup_cancel", [cancel_w, btn_h]);
    cancel_spec.label = Some(cancel_label);
    cancel_spec.align = ContentAlign::Center;
    cancel_spec.fill_idle = true;
    if draw_button(ui, cancel_spec, cancel_hover, None).clicked {
        return ConfirmAction::Cancel;
    }

    ui.same_line_with_spacing(0.0, gap);
    let mut confirm_spec = ButtonSpec::new("##popup_confirm", [confirm_w, btn_h]);
    confirm_spec.label = Some(confirm_label);
    confirm_spec.align = ContentAlign::Center;
    confirm_spec.filled_primary = true;
    if draw_button(ui, confirm_spec, confirm_hover, None).clicked {
        return ConfirmAction::Confirm;
    }

    ConfirmAction::None
}

/// Draws a unified modal header, description, divider, and right-aligned Cancel / Confirm buttons.
#[allow(clippy::too_many_arguments)]
pub fn draw_confirm_body(
    ui: &Ui,
    title: &str,
    description: &str,
    confirm_label: &str,
    cancel_label: &str,
    confirm_hover: &mut AnimValue,
    cancel_hover: &mut AnimValue,
) -> ConfirmAction {
    draw_modal_body_with(
        ui,
        title,
        confirm_label,
        cancel_label,
        confirm_hover,
        cancel_hover,
        |ui| ui.text_wrapped(description),
    )
}
