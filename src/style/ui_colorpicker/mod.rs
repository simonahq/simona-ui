mod popup;

use crate::backend::settings::{ColorSetting, write_hex_into};
use crate::style::colors::apply_alpha;
use crate::style::metrics::UiMetrics;
use crate::wrapper::element::{Element, Widget};
use imgui::{StyleColor, Ui};

/// Single-row color picker with label and swatch; clicking opens a floating popup
/// containing a Saturation/Value square, vertical Hue and optional Alpha sliders, and a HEX input.
pub fn draw(ui: &Ui, setting: &mut ColorSetting) -> bool {
    let m = UiMetrics::default();
    let row_h = m.row_h();
    let start = ui.cursor_pos();
    let text_h = ui.text_line_height();

    ui.set_cursor_pos([start[0], start[1] + (row_h - text_h) * 0.5]);
    ui.text(&setting.label);

    let swatch_w = 34.0 * m.scale;
    let swatch_h = 20.0 * m.scale;
    let right_x = ui.window_content_region_max()[0] - swatch_w;
    ui.set_cursor_pos([right_x, start[1] + (row_h - swatch_h) * 0.5]);
    let pos = ui.cursor_screen_pos();

    let _id = ui.push_id_usize(setting.element.id.0 as usize);
    let btn_clicked = ui.invisible_button("##color_btn", [swatch_w, swatch_h]);
    let btn_hovered = ui.is_item_hovered();
    if btn_clicked {
        setting.open = !setting.open;
        write_hex_into(&mut setting.hex_buf, setting.color, setting.alpha_enabled);
    }

    let dl = ui.get_window_draw_list();
    let r = m.rounding_for(swatch_h, false);
    dl.add_rect(
        pos,
        [pos[0] + swatch_w, pos[1] + swatch_h],
        apply_alpha(setting.color),
    )
    .rounding(r)
    .filled(true)
    .build();
    dl.add_rect(
        pos,
        [pos[0] + swatch_w, pos[1] + swatch_h],
        apply_alpha(ui.style_color(StyleColor::Border)),
    )
    .rounding(r)
    .thickness(1.0)
    .build();
    drop(dl);

    setting.open_anim.run(
        if setting.open { 1.0 } else { 0.0 },
        if setting.open {
            crate::backend::animation::AnimationPresets::ENTER
        } else {
            crate::backend::animation::AnimationPresets::EXIT
        },
    );
    let open_t = setting.open_anim.update(ui.io().delta_time);

    let changed = if open_t > 0.01 {
        popup::draw_popup(
            ui,
            setting,
            &m,
            pos,
            [swatch_w, swatch_h],
            open_t,
            btn_hovered,
        )
    } else {
        false
    };

    ui.set_cursor_pos([start[0], start[1] + row_h]);
    ui.dummy([0.0, 0.0]);
    changed
}

impl Widget for ColorSetting {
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
