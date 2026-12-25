use crate::backend::settings::{ColorSetting, format_hex, parse_hex};
use crate::style::metrics::UiMetrics;
use crate::wrapper::element::{Element, Widget};
use imgui::{Condition, MouseButton, StyleColor, StyleVar, Ui, WindowFlags};

fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let s = if max > 0.0 { d / max } else { 0.0 };
    let h = if d <= 1e-6 {
        0.0
    } else if (max - r).abs() < 1e-6 {
        ((g - b) / d + if g < b { 6.0 } else { 0.0 }) / 6.0
    } else if (max - g).abs() < 1e-6 {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    (h.clamp(0.0, 1.0), s.clamp(0.0, 1.0), max.clamp(0.0, 1.0))
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h6 = (h.rem_euclid(1.0)) * 6.0;
    let i = h6.floor() as i32;
    let f = h6 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    match i % 6 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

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

    let btn_clicked = ui.invisible_button(format!("##color_btn_{}", setting.element.id.0), [swatch_w, swatch_h]);
    let btn_hovered = ui.is_item_hovered();
    if btn_clicked {
        setting.open = !setting.open;
        setting.hex_buf = format_hex(setting.color, setting.alpha_enabled);
    }

    let dl = ui.get_window_draw_list();
    let r = m.rounding_for(swatch_h, false);
    dl.add_rect(
        pos,
        [pos[0] + swatch_w, pos[1] + swatch_h],
        crate::style::colors::apply_alpha(setting.color),
    )
    .rounding(r)
    .filled(true)
    .build();
    dl.add_rect(
        pos,
        [pos[0] + swatch_w, pos[1] + swatch_h],
        crate::style::colors::apply_alpha(ui.style_color(StyleColor::Border)),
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

    let mut changed = false;

    if open_t > 0.01 {
        let pad = m.medium_padding();
        let sv_size = 160.0 * m.scale;
        let bar_w = 16.0 * m.scale;
        let gap = m.padding();
        let bars_w = if setting.alpha_enabled {
            bar_w * 2.0 + gap * 2.0
        } else {
            bar_w + gap
        };
        let total_w = pad * 2.0 + sv_size + bars_w;
        let pop_pos = [
            (pos[0] + swatch_w - total_w).max(8.0),
            pos[1] + swatch_h + 6.0 * m.scale,
        ];

        let _alpha = ui.push_style_var(StyleVar::Alpha(open_t));
        let _ra = crate::style::colors::push_render_alpha(open_t);
        let _pad = ui.push_style_var(StyleVar::WindowPadding([pad, pad]));
        let _bg = ui.push_style_color(StyleColor::WindowBg, ui.style_color(StyleColor::PopupBg));

        let mut flags = WindowFlags::NO_TITLE_BAR
            | WindowFlags::NO_RESIZE
            | WindowFlags::NO_MOVE
            | WindowFlags::NO_COLLAPSE
            | WindowFlags::ALWAYS_AUTO_RESIZE
            | WindowFlags::NO_SAVED_SETTINGS;
        if !setting.open {
            flags |= WindowFlags::NO_INPUTS | WindowFlags::NO_FOCUS_ON_APPEARING;
        }

        let mut popup_hovered = false;
        ui.window(format!("##color_pop_{}", setting.element.id.0))
            .position(pop_pos, Condition::Always)
            .size_constraints([total_w, 0.0], [total_w, f32::MAX])
            .focused(true)
            .flags(flags)
            .build(|| {
                popup_hovered = ui.is_window_hovered_with_flags(
                    imgui::WindowHoveredFlags::ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM
                        | imgui::WindowHoveredFlags::ROOT_AND_CHILD_WINDOWS,
                );
                let (mut h, mut s, mut v) =
                    rgb_to_hsv(setting.color[0], setting.color[1], setting.color[2]);
                let mut a = if setting.alpha_enabled {
                    setting.color[3]
                } else {
                    1.0
                };
                let mut edited = false;

                let sv_pos = ui.cursor_screen_pos();
                ui.invisible_button(format!("##sv_{}", setting.element.id.0), [sv_size, sv_size]);
                if ui.is_item_active() {
                    let mp = ui.io().mouse_pos;
                    s = ((mp[0] - sv_pos[0]) / sv_size).clamp(0.0, 1.0);
                    v = (1.0 - (mp[1] - sv_pos[1]) / sv_size).clamp(0.0, 1.0);
                    edited = true;
                }

                let pure = hsv_to_rgb(h, 1.0, 1.0);
                let ca = crate::style::colors::apply_alpha;
                let dl = ui.get_window_draw_list();
                dl.add_rect_filled_multicolor(
                    sv_pos,
                    [sv_pos[0] + sv_size, sv_pos[1] + sv_size],
                    ca([1.0, 1.0, 1.0, 1.0]),
                    ca([pure[0], pure[1], pure[2], 1.0]),
                    ca([pure[0], pure[1], pure[2], 1.0]),
                    ca([1.0, 1.0, 1.0, 1.0]),
                );
                dl.add_rect_filled_multicolor(
                    sv_pos,
                    [sv_pos[0] + sv_size, sv_pos[1] + sv_size],
                    [0.0, 0.0, 0.0, 0.0],
                    [0.0, 0.0, 0.0, 0.0],
                    ca([0.0, 0.0, 0.0, 1.0]),
                    ca([0.0, 0.0, 0.0, 1.0]),
                );
                let cur_x = sv_pos[0] + s * sv_size;
                let cur_y = sv_pos[1] + (1.0 - v) * sv_size;
                dl.add_circle([cur_x, cur_y], 5.5 * m.scale, ca([1.0, 1.0, 1.0, 1.0]))
                    .thickness(2.0)
                    .num_segments(16)
                    .build();
                drop(dl);

                ui.same_line_with_spacing(0.0, gap);
                let hue_pos = ui.cursor_screen_pos();
                ui.invisible_button(format!("##hue_{}", setting.element.id.0), [bar_w, sv_size]);
                if ui.is_item_active() {
                    h = ((ui.io().mouse_pos[1] - hue_pos[1]) / sv_size).clamp(0.0, 1.0);
                    edited = true;
                }

                let hue_stops: [[f32; 4]; 7] = [
                    [1.0, 0.0, 0.0, 1.0],
                    [1.0, 1.0, 0.0, 1.0],
                    [0.0, 1.0, 0.0, 1.0],
                    [0.0, 1.0, 1.0, 1.0],
                    [0.0, 0.0, 1.0, 1.0],
                    [1.0, 0.0, 1.0, 1.0],
                    [1.0, 0.0, 0.0, 1.0],
                ];
                let seg_h = sv_size / 6.0;
                let dl = ui.get_window_draw_list();
                for i in 0..6 {
                    let y0 = hue_pos[1] + i as f32 * seg_h;
                    let y1 = y0 + seg_h;
                    dl.add_rect_filled_multicolor(
                        [hue_pos[0], y0],
                        [hue_pos[0] + bar_w, y1],
                        ca(hue_stops[i]),
                        ca(hue_stops[i]),
                        ca(hue_stops[i + 1]),
                        ca(hue_stops[i + 1]),
                    );
                }
                let hy = hue_pos[1] + h * sv_size;
                dl.add_rect(
                    [hue_pos[0] - 1.0, hy - 2.0],
                    [hue_pos[0] + bar_w + 1.0, hy + 2.0],
                    ca([1.0, 1.0, 1.0, 1.0]),
                )
                .rounding(2.0)
                .filled(true)
                .build();
                drop(dl);

                if setting.alpha_enabled {
                    ui.same_line_with_spacing(0.0, gap);
                    let a_pos = ui.cursor_screen_pos();
                    ui.invisible_button(format!("##alpha_{}", setting.element.id.0), [bar_w, sv_size]);
                    if ui.is_item_active() {
                        a = (1.0 - (ui.io().mouse_pos[1] - a_pos[1]) / sv_size).clamp(0.0, 1.0);
                        edited = true;
                    }
                    let rgb = hsv_to_rgb(h, s, v);
                    let dl = ui.get_window_draw_list();
                    dl.add_rect_filled_multicolor(
                        a_pos,
                        [a_pos[0] + bar_w, a_pos[1] + sv_size],
                        ca([rgb[0], rgb[1], rgb[2], 1.0]),
                        ca([rgb[0], rgb[1], rgb[2], 1.0]),
                        ca([rgb[0], rgb[1], rgb[2], 0.05]),
                        ca([rgb[0], rgb[1], rgb[2], 0.05]),
                    );
                    let ay = a_pos[1] + (1.0 - a) * sv_size;
                    dl.add_rect(
                        [a_pos[0] - 1.0, ay - 2.0],
                        [a_pos[0] + bar_w + 1.0, ay + 2.0],
                        ca([1.0, 1.0, 1.0, 1.0]),
                    )
                    .rounding(2.0)
                    .filled(true)
                    .build();
                    drop(dl);
                }

                if edited {
                    let rgb = hsv_to_rgb(h, s, v);
                    setting.color = [rgb[0], rgb[1], rgb[2], a];
                    setting.hex_buf = format_hex(setting.color, setting.alpha_enabled);
                    changed = true;
                }

                ui.dummy([0.0, m.half_padding() * 0.5]);
                let _w = ui.push_item_width(sv_size + bars_w);
                if ui
                    .input_text(format!("##hex_{}", setting.element.id.0), &mut setting.hex_buf)
                    .build()
                {
                    if let Some(parsed) = parse_hex(&setting.hex_buf, setting.alpha_enabled) {
                        setting.color = parsed;
                        changed = true;
                    }
                }
            });

        if setting.open
            && !btn_hovered
            && !popup_hovered
            && !ui.is_any_item_active()
            && ui.is_mouse_clicked(MouseButton::Left)
        {
            setting.open = false;
        }
    }

    ui.set_cursor_pos([start[0], start[1] + m.row_step()]);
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
