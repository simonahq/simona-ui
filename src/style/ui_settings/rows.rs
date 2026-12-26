use crate::backend::animation::AnimValue;
use crate::style::{
    colors::{active_theme, apply_alpha},
    icons::IconKind,
    metrics::UiMetrics,
    ui_boolean,
    ui_button::{ButtonSpec, ContentAlign, draw_button},
    ui_divider,
};
use imgui::Ui;

use super::slider::draw_slim_slider;

/// Draws a sidebar settings category item using the unified `draw_button` primitive and `UiMetrics`.
#[allow(clippy::too_many_arguments)]
pub fn draw_category_item(
    ui: &Ui,
    id: &str,
    icon: IconKind,
    label: &str,
    selected: bool,
    width: f32,
    hover_anim: &mut AnimValue,
    select_anim: &mut AnimValue,
) -> bool {
    let m = UiMetrics::default();
    let mut spec = ButtonSpec::new(id, [width.max(40.0 * m.scale), m.row_h()]);
    spec.label = Some(label);
    spec.icon = Some(icon);
    spec.align = ContentAlign::Start;
    spec.selected = selected;
    spec.fill_idle = false;
    draw_button(ui, spec, hover_anim, Some(select_anim)).clicked
}

/// Full-width horizontal setting row: clipped title + optional muted description on the left,
/// vertically centered control on the right, and an optional hairline divider below.
pub fn draw_setting_row<F>(
    ui: &Ui,
    title: &str,
    description: Option<&str>,
    control_width: f32,
    control_height: f32,
    show_divider: bool,
    draw_control: F,
) where
    F: FnOnce(&Ui, f32),
{
    let m = UiMetrics::default();
    let theme = active_theme();
    let avail_w = ui.content_region_avail()[0].max(200.0 * m.scale);
    let pad_y = m.medium_padding().round();
    let line_h = ui.text_line_height();
    let text_gap = (m.half_padding() * 0.75).round();
    let text_block_h = if description.is_some() {
        line_h * 2.0 + text_gap
    } else {
        line_h
    };
    let min_h = if description.is_some() {
        (m.row_h() * 1.9).round()
    } else {
        (m.row_h() * 1.5).round()
    };
    let row_h = (text_block_h + pad_y * 2.0)
        .max(control_height + pad_y * 2.0)
        .max(min_h);
    let start_local = ui.cursor_pos();
    let start_screen = ui.cursor_screen_pos();

    let ctrl_w = control_width.min((avail_w * 0.55).max(80.0 * m.scale));
    let text_max_x = start_screen[0] + (avail_w - ctrl_w - m.padding()).max(40.0 * m.scale);
    let text_top = start_screen[1] + (row_h - text_block_h) * 0.5;
    {
        let dl = ui.get_window_draw_list();
        dl.with_clip_rect_intersect(
            start_screen,
            [text_max_x, start_screen[1] + row_h],
            || {
                dl.add_text(
                    [start_screen[0], text_top],
                    apply_alpha(theme.on_surface),
                    title,
                );
                if let Some(desc) = description {
                    dl.add_text(
                        [start_screen[0], text_top + line_h + text_gap],
                        apply_alpha(theme.on_surface_variant),
                        desc,
                    );
                }
            },
        );
    }

    let ctrl_x = start_local[0] + (avail_w - ctrl_w).max(0.0);
    let ctrl_y = start_local[1] + (row_h - control_height) * 0.5;
    ui.set_cursor_pos([ctrl_x, ctrl_y]);
    draw_control(ui, ctrl_w);

    ui.set_cursor_pos([start_local[0], start_local[1] + row_h]);
    if show_divider {
        ui_divider::draw(ui);
    }
}

/// Setting row with an animated toggle pill on the right.
#[allow(clippy::too_many_arguments)]
pub fn draw_toggle_row(
    ui: &Ui,
    id: &str,
    title: &str,
    description: Option<&str>,
    value: &mut bool,
    anim: &mut AnimValue,
    show_divider: bool,
) -> bool {
    let m = UiMetrics::default();
    let dt = ui.io().delta_time.clamp(0.0, 0.05);
    let pill_h = (m.toggle_height * m.scale).round();
    let pill_w = (pill_h * m.toggle_aspect).round();
    let mut changed = false;
    draw_setting_row(
        ui,
        title,
        description,
        pill_w,
        pill_h,
        show_divider,
        |ui, w| {
            if ui.invisible_button(id, [w, pill_h]) {
                *value = !*value;
                changed = true;
            }
            anim.set_target(if *value { 1.0 } else { 0.0 });
            let t = anim.update(dt);
            ui_boolean::draw_toggle_pill(ui, ui.item_rect_min(), t);
        },
    );
    changed
}

/// Setting row with a slim slider and readout on the right.
#[allow(clippy::too_many_arguments)]
pub fn draw_slider_row(
    ui: &Ui,
    id: &str,
    title: &str,
    description: Option<&str>,
    value: &mut f32,
    min: f32,
    max: f32,
    readout: &str,
    disabled: bool,
    hover_anim: &mut AnimValue,
    show_divider: bool,
) -> bool {
    let m = UiMetrics::default();
    let ctrl_w = (m.row_h() * 7.5).round();
    let ctrl_h = (m.toggle_height * m.scale).round();
    let mut changed = false;
    draw_setting_row(
        ui,
        title,
        description,
        ctrl_w,
        ctrl_h,
        show_divider,
        |ui, w| {
            let _dis = ui.begin_disabled(disabled);
            changed = draw_slim_slider(ui, id, value, min, max, readout, w, hover_anim);
        },
    );
    changed
}

/// Setting row with an aligned action button on the right.
#[allow(clippy::too_many_arguments)]
pub fn draw_button_row(
    ui: &Ui,
    id: &str,
    title: &str,
    description: Option<&str>,
    button_label: &str,
    icon: Option<IconKind>,
    disabled: bool,
    hover_anim: &mut AnimValue,
    show_divider: bool,
) -> bool {
    let m = UiMetrics::default();
    let btn_h = m.row_h().round();
    let btn_w = (ui.calc_text_size(button_label)[0] + m.padding() * 5.0).max(m.row_h() * 3.8);
    let mut clicked = false;
    draw_setting_row(
        ui,
        title,
        description,
        btn_w,
        btn_h,
        show_divider,
        |ui, w| {
            let _dis = ui.begin_disabled(disabled);
            let mut spec = ButtonSpec::new(id, [w, btn_h]);
            spec.label = Some(button_label);
            spec.icon = icon;
            spec.align = ContentAlign::Center;
            spec.fill_idle = true;
            if draw_button(ui, spec, hover_anim, None).clicked {
                clicked = true;
            }
        },
    );
    clicked
}
