use crate::backend::animation::lerp_color;
use crate::backend::settings::{BoolSetting, BoolStyle};
use crate::style::metrics::UiMetrics;
use crate::style::ui_bind;
use crate::wrapper::element::{Element, Widget};
use imgui::{StyleColor, Ui};

/// Single-row boolean setting: label and optional bind icon on the left, control on the right.
pub fn draw(ui: &Ui, setting: &mut BoolSetting) -> bool {
    let m = UiMetrics::default();
    let mut changed = false;

    if let Some(bind) = &mut setting.bind
        && bind.poll(ui) {
            setting.value = bind.active;
            changed = true;
        }

    setting.anim.set_target(if setting.value { 1.0 } else { 0.0 });
    let t = setting.anim.update(ui.io().delta_time);

    let row_h = m.row_h();
    let start = ui.cursor_pos();
    let text_h = ui.text_line_height();

    ui.set_cursor_pos([start[0], start[1] + (row_h - text_h) * 0.5]);
    ui.text(&setting.label);

    if let Some(bind) = &mut setting.bind {
        let label_w = ui.calc_text_size(&setting.label)[0];
        let icon_s = m.icon_btn_size * m.scale;
        ui.set_cursor_pos([
            start[0] + label_w + m.padding(),
            start[1] + (row_h - icon_s) * 0.5,
        ]);
        ui_bind::draw_bind_icon_trigger(ui, setting.element.id.0, &setting.label, bind);
    }

    match setting.style {
        BoolStyle::Checkbox => {
            let _id = ui.push_id_usize(setting.element.id.0 as usize);
            let cb_s = ui.frame_height();
            let right_x = ui.window_content_region_max()[0] - cb_s;
            ui.set_cursor_pos([right_x, start[1] + (row_h - cb_s) * 0.5]);
            if ui.checkbox("##cb", &mut setting.value) {
                changed = true;
            }
        }
        BoolStyle::Toggle => {
            let height = m.toggle_height * m.scale;
            let width = height * m.toggle_aspect;
            let right_x = ui.window_content_region_max()[0] - width;
            ui.set_cursor_pos([right_x, start[1] + (row_h - height) * 0.5]);
            if draw_toggle(ui, setting.element.id.0, &mut setting.value, t) {
                changed = true;
            }
        }
    }

    ui.set_cursor_pos([start[0], start[1] + row_h]);
    ui.dummy([0.0, 0.0]);
    changed
}

/// Shared pill toggle renderer used by `BoolSetting` and `ModuleCard`.
pub fn draw_toggle_pill(ui: &Ui, pos: [f32; 2], anim_t: f32) {
    let m = UiMetrics::default();
    let height = m.toggle_height * m.scale;
    let width = height * m.toggle_aspect;
    let radius = m.pill_rounding(height);

    let bg_off = ui.style_color(StyleColor::WindowBg);
    let bg_on = ui.style_color(StyleColor::CheckMark);
    let border = ui.style_color(StyleColor::Border);
    let knob_off = ui.style_color(StyleColor::TextDisabled);
    let knob_on = ui.style_color(StyleColor::WindowBg);

    let bg = crate::style::colors::apply_alpha(lerp_color(bg_off, bg_on, anim_t));
    let knob = crate::style::colors::apply_alpha(lerp_color(knob_off, knob_on, anim_t));
    let border = crate::style::colors::apply_alpha(border);
    let dl = ui.get_window_draw_list();

    dl.add_rect(pos, [pos[0] + width, pos[1] + height], bg)
        .rounding(radius)
        .filled(true)
        .build();
    if anim_t < 0.95 {
        dl.add_rect(pos, [pos[0] + width, pos[1] + height], border)
            .rounding(radius)
            .thickness(1.4)
            .build();
    }

    let pad = height * 0.16;
    let knob_r = (radius - pad) * (0.82 + 0.18 * anim_t.clamp(0.0, 1.0));
    let min_x = pos[0] + radius;
    let max_x = pos[0] + width - radius;
    let knob_x = min_x + (max_x - min_x) * anim_t;

    dl.add_circle([knob_x, pos[1] + radius], knob_r, knob)
        .filled(true)
        .build();
}

fn draw_toggle(ui: &Ui, id_salt: u64, value: &mut bool, anim_t: f32) -> bool {
    let m = UiMetrics::default();
    let _id = ui.push_id_int(id_salt as i32);
    let height = m.toggle_height * m.scale;
    let width = height * m.toggle_aspect;
    let pos = ui.cursor_screen_pos();

    let clicked = ui.invisible_button("##toggle", [width, height]);
    if clicked {
        *value = !*value;
    }
    draw_toggle_pill(ui, pos, anim_t);
    clicked
}

impl Widget for BoolSetting {
    fn element(&self) -> &Element {
        &self.element
    }

    fn element_mut(&mut self) -> &mut Element {
        &mut self.element
    }

    fn draw(&mut self, ui: &Ui) {
        draw(ui, self);
    }
}
