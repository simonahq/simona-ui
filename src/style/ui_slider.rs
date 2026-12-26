use crate::backend::settings::SliderSetting;
use crate::style::metrics::UiMetrics;
use crate::style::ui_bind;
use crate::wrapper::element::{Element, Widget};
use imgui::{StyleColor, Ui};

/// Single-row slider: label and optional bind icon on the left, value and track on the right.
pub fn draw(ui: &Ui, setting: &mut SliderSetting) -> bool {
    let m = UiMetrics::default();
    if let Some(bind) = &mut setting.bind {
        bind.poll(ui);
    }

    let row_h = m.row_h();
    let start = ui.cursor_pos();
    let text_h = ui.text_line_height();
    let right_edge = ui.window_content_region_max()[0];
    let avail = (right_edge - start[0]).max(180.0 * m.scale);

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

    let track_w = (avail * 0.42).clamp(110.0 * m.scale, 180.0 * m.scale);
    let track_x_local = right_edge - track_w;

    let mut val_buf = [0u8; 24];
    let val_str = {
        use std::io::Write;
        let mut cursor = std::io::Cursor::new(&mut val_buf[..]);
        let _ = write!(cursor, "{:.1}", setting.value);
        let len = cursor.position() as usize;
        std::str::from_utf8(&val_buf[..len]).unwrap_or("0.0")
    };
    let val_w = ui.calc_text_size(val_str)[0];
    ui.set_cursor_pos([
        track_x_local - val_w - m.padding() * 1.25,
        start[1] + (row_h - text_h) * 0.5,
    ]);
    ui.text_disabled(val_str);

    let hit_h = row_h;
    ui.set_cursor_pos([track_x_local, start[1]]);
    let pos = ui.cursor_screen_pos();

    let _id = ui.push_id_int(setting.element.id.0 as i32);
    ui.invisible_button("##slider", [track_w, hit_h]);
    let hovered = ui.is_item_hovered();
    let active = ui.is_item_active();

    let mut changed = false;
    let range = (setting.max - setting.min).max(f32::EPSILON);
    if active {
        let mouse_x = ui.io().mouse_pos[0];
        let frac = ((mouse_x - pos[0]) / track_w).clamp(0.0, 1.0);
        let next = setting.min + frac * range;
        if (next - setting.value).abs() > 1e-4 {
            setting.value = next;
            changed = true;
        }
    }

    setting.anim_value.set_target(setting.value);
    let display_val = setting.anim_value.update(ui.io().delta_time);
    let frac = ((display_val - setting.min) / range).clamp(0.0, 1.0);

    let track_h = 5.0 * m.scale;
    let track_r = m.pill_rounding(track_h);
    let cy = pos[1] + hit_h * 0.5;
    let fill_x = pos[0] + track_w * frac;

    let track_bg = crate::style::colors::apply_alpha(ui.style_color(StyleColor::FrameBg));
    let accent = crate::style::colors::apply_alpha(ui.style_color(StyleColor::CheckMark));
    let ring_col = crate::style::colors::apply_alpha(ui.style_color(StyleColor::Header));

    let dl = ui.get_window_draw_list();
    dl.add_rect(
        [pos[0], cy - track_h * 0.5],
        [pos[0] + track_w, cy + track_h * 0.5],
        track_bg,
    )
    .rounding(track_r)
    .filled(true)
    .build();

    if fill_x > pos[0] + track_h * 0.5 {
        dl.add_rect(
            [pos[0], cy - track_h * 0.5],
            [fill_x, cy + track_h * 0.5],
            accent,
        )
        .rounding(track_r)
        .filled(true)
        .build();
    }

    let knob_r = if active {
        7.2 * m.scale
    } else if hovered {
        6.5 * m.scale
    } else {
        5.5 * m.scale
    };
    if hovered || active {
        dl.add_circle([fill_x, cy], knob_r * 1.65, ring_col)
            .filled(true)
            .build();
    }
    dl.add_circle([fill_x, cy], knob_r, accent)
        .filled(true)
        .build();

    ui.set_cursor_pos([start[0], start[1] + row_h]);
    ui.dummy([0.0, 0.0]);
    changed
}

impl Widget for SliderSetting {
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
