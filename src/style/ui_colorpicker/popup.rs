use crate::backend::settings::{ColorSetting, parse_hex, write_hex_into};
use crate::style::colors::{apply_alpha, hsv_to_rgb, push_render_alpha, rgb_to_hsv};
use crate::style::metrics::UiMetrics;
use crate::wrapper::layout::Rect;
use imgui::{Condition, MouseButton, StyleColor, StyleVar, Ui, WindowFlags, WindowHoveredFlags};

const HUE_STOPS: [[f32; 4]; 7] = [
    [1.0, 0.0, 0.0, 1.0],
    [1.0, 1.0, 0.0, 1.0],
    [0.0, 1.0, 0.0, 1.0],
    [0.0, 1.0, 1.0, 1.0],
    [0.0, 0.0, 1.0, 1.0],
    [1.0, 0.0, 1.0, 1.0],
    [1.0, 0.0, 0.0, 1.0],
];

pub(super) fn draw_popup(
    ui: &Ui,
    setting: &mut ColorSetting,
    m: &UiMetrics,
    swatch_pos: [f32; 2],
    swatch_size: [f32; 2],
    open_t: f32,
    btn_hovered: bool,
) -> bool {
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
    let est_h = pad * 2.0 + sv_size + m.half_padding() * 0.5 + ui.frame_height();

    let raw_pos = [
        swatch_pos[0] + swatch_size[0] - total_w,
        swatch_pos[1] + swatch_size[1] + 6.0 * m.scale,
    ];
    let pop_pos = Rect::new(raw_pos[0], raw_pos[1], total_w, est_h)
        .clamp_inside(Rect::from_viewport(ui))
        .min();

    let _alpha = ui.push_style_var(StyleVar::Alpha(open_t));
    let _ra = push_render_alpha(open_t);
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

    let mut pop_id_buf = [0u8; 40];
    let pop_id = {
        use std::io::Write;
        let mut cursor = std::io::Cursor::new(&mut pop_id_buf[..]);
        let _ = write!(cursor, "##color_pop_{}", setting.element.id.0);
        let len = cursor.position() as usize;
        std::str::from_utf8(&pop_id_buf[..len]).unwrap_or("##color_pop")
    };

    let mut changed = false;
    let mut popup_hovered = false;

    ui.window(pop_id)
        .position(pop_pos, Condition::Always)
        .size_constraints([total_w, 0.0], [total_w, f32::MAX])
        .focused(setting.open)
        .flags(flags)
        .build(|| {
            popup_hovered = ui.is_window_hovered_with_flags(
                WindowHoveredFlags::ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM
                    | WindowHoveredFlags::ROOT_AND_CHILD_WINDOWS,
            );

            let (mut h, mut s, mut v) =
                rgb_to_hsv(setting.color[0], setting.color[1], setting.color[2]);
            let mut a = if setting.alpha_enabled {
                setting.color[3]
            } else {
                1.0
            };
            let mut edited = false;

            // Saturation / Value square.
            let sv_pos = ui.cursor_screen_pos();
            ui.invisible_button("##sv", [sv_size, sv_size]);
            if ui.is_item_active() {
                let mp = ui.io().mouse_pos;
                s = ((mp[0] - sv_pos[0]) / sv_size).clamp(0.0, 1.0);
                v = (1.0 - (mp[1] - sv_pos[1]) / sv_size).clamp(0.0, 1.0);
                edited = true;
            }
            draw_sv_square(ui, sv_pos, sv_size, h, s, v, m.scale);

            // Vertical Hue bar.
            ui.same_line_with_spacing(0.0, gap);
            let hue_pos = ui.cursor_screen_pos();
            ui.invisible_button("##hue", [bar_w, sv_size]);
            if ui.is_item_active() {
                h = ((ui.io().mouse_pos[1] - hue_pos[1]) / sv_size).clamp(0.0, 1.0);
                edited = true;
            }
            draw_hue_bar(ui, hue_pos, bar_w, sv_size, h);

            // Optional vertical Alpha bar.
            if setting.alpha_enabled {
                ui.same_line_with_spacing(0.0, gap);
                let a_pos = ui.cursor_screen_pos();
                ui.invisible_button("##alpha", [bar_w, sv_size]);
                if ui.is_item_active() {
                    a = (1.0 - (ui.io().mouse_pos[1] - a_pos[1]) / sv_size).clamp(0.0, 1.0);
                    edited = true;
                }
                let rgb = hsv_to_rgb(h, s, v);
                draw_alpha_bar(ui, a_pos, bar_w, sv_size, rgb, a);
            }

            if edited {
                let rgb = hsv_to_rgb(h, s, v);
                setting.color = [rgb[0], rgb[1], rgb[2], a];
                write_hex_into(&mut setting.hex_buf, setting.color, setting.alpha_enabled);
                changed = true;
            }

            ui.dummy([0.0, m.half_padding() * 0.5]);
            let _w = ui.push_item_width(sv_size + bars_w);
            if ui.input_text("##hex", &mut setting.hex_buf).build()
                && let Some(parsed) = parse_hex(&setting.hex_buf, setting.alpha_enabled)
            {
                setting.color = parsed;
                changed = true;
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

    changed
}

fn draw_sv_square(ui: &Ui, sv_pos: [f32; 2], sv_size: f32, h: f32, s: f32, v: f32, scale: f32) {
    let pure = hsv_to_rgb(h, 1.0, 1.0);
    let dl = ui.get_window_draw_list();
    dl.add_rect_filled_multicolor(
        sv_pos,
        [sv_pos[0] + sv_size, sv_pos[1] + sv_size],
        apply_alpha([1.0, 1.0, 1.0, 1.0]),
        apply_alpha([pure[0], pure[1], pure[2], 1.0]),
        apply_alpha([pure[0], pure[1], pure[2], 1.0]),
        apply_alpha([1.0, 1.0, 1.0, 1.0]),
    );
    dl.add_rect_filled_multicolor(
        sv_pos,
        [sv_pos[0] + sv_size, sv_pos[1] + sv_size],
        [0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0],
        apply_alpha([0.0, 0.0, 0.0, 1.0]),
        apply_alpha([0.0, 0.0, 0.0, 1.0]),
    );
    let cur_x = sv_pos[0] + s * sv_size;
    let cur_y = sv_pos[1] + (1.0 - v) * sv_size;
    dl.add_circle([cur_x, cur_y], 5.5 * scale, apply_alpha([1.0, 1.0, 1.0, 1.0]))
        .thickness(2.0)
        .num_segments(16)
        .build();
}

fn draw_hue_bar(ui: &Ui, hue_pos: [f32; 2], bar_w: f32, sv_size: f32, h: f32) {
    let seg_h = sv_size / 6.0;
    let dl = ui.get_window_draw_list();
    for i in 0..6 {
        let y0 = hue_pos[1] + i as f32 * seg_h;
        let y1 = y0 + seg_h;
        dl.add_rect_filled_multicolor(
            [hue_pos[0], y0],
            [hue_pos[0] + bar_w, y1],
            apply_alpha(HUE_STOPS[i]),
            apply_alpha(HUE_STOPS[i]),
            apply_alpha(HUE_STOPS[i + 1]),
            apply_alpha(HUE_STOPS[i + 1]),
        );
    }
    let hy = hue_pos[1] + h * sv_size;
    dl.add_rect(
        [hue_pos[0] - 1.0, hy - 2.0],
        [hue_pos[0] + bar_w + 1.0, hy + 2.0],
        apply_alpha([1.0, 1.0, 1.0, 1.0]),
    )
    .rounding(2.0)
    .filled(true)
    .build();
}

fn draw_alpha_bar(ui: &Ui, a_pos: [f32; 2], bar_w: f32, sv_size: f32, rgb: [f32; 3], a: f32) {
    let dl = ui.get_window_draw_list();
    dl.add_rect_filled_multicolor(
        a_pos,
        [a_pos[0] + bar_w, a_pos[1] + sv_size],
        apply_alpha([rgb[0], rgb[1], rgb[2], 1.0]),
        apply_alpha([rgb[0], rgb[1], rgb[2], 1.0]),
        apply_alpha([rgb[0], rgb[1], rgb[2], 0.05]),
        apply_alpha([rgb[0], rgb[1], rgb[2], 0.05]),
    );
    let ay = a_pos[1] + (1.0 - a) * sv_size;
    dl.add_rect(
        [a_pos[0] - 1.0, ay - 2.0],
        [a_pos[0] + bar_w + 1.0, ay + 2.0],
        apply_alpha([1.0, 1.0, 1.0, 1.0]),
    )
    .rounding(2.0)
    .filled(true)
    .build();
}
