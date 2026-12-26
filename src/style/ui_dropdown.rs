use crate::backend::animation::AnimValue;
use crate::style::icons::{self, IconKind};
use crate::style::metrics::UiMetrics;
use imgui::{Condition, MouseButton, StyleColor, StyleVar, Ui, WindowFlags};

/// Shared animated floating dropdown used by `ModeSetting` and `MultiBoolSetting`.
#[allow(clippy::too_many_arguments)]
pub fn draw_dropdown<F, S>(
    ui: &Ui,
    id_salt: u64,
    label: &str,
    preview: &str,
    width_factor: f32,
    open: &mut bool,
    open_anim: &mut AnimValue,
    item_count: usize,
    mut on_item: F,
) -> bool
where
    F: FnMut(usize, bool) -> (S, bool, bool),
    S: AsRef<str>,
{
    let m = UiMetrics::default();
    let row_h = m.row_h();
    let start = ui.cursor_pos();
    let text_h = ui.text_line_height();
    let right_edge = ui.window_content_region_max()[0];
    let avail = (right_edge - start[0]).max(180.0 * m.scale);

    ui.set_cursor_pos([start[0], start[1] + (row_h - text_h) * 0.5]);
    ui.text(label);

    let control_w = (avail * width_factor).clamp(124.0 * m.scale, 195.0 * m.scale);
    let ctrl_x = right_edge - control_w;
    ui.set_cursor_pos([ctrl_x, start[1]]);
    let pos = ui.cursor_screen_pos();

    let _dd_id = ui.push_id_usize(id_salt as usize);
    let btn_clicked = ui.invisible_button("##dd_btn", [control_w, row_h]);
    let btn_hovered = ui.is_item_hovered();
    if btn_clicked {
        *open = !*open;
    }

    open_anim.run(
        if *open { 1.0 } else { 0.0 },
        if *open {
            crate::backend::animation::AnimationPresets::ENTER
        } else {
            crate::backend::animation::AnimationPresets::EXIT
        },
    );
    let open_t = open_anim.update(ui.io().delta_time);

    let bg = crate::style::colors::apply_alpha(if btn_hovered || *open {
        ui.style_color(StyleColor::FrameBgHovered)
    } else {
        ui.style_color(StyleColor::FrameBg)
    });
    let text_col = crate::style::colors::apply_alpha(ui.style_color(StyleColor::Text));
    let raw_muted = ui.style_color(StyleColor::TextDisabled);
    let raw_accent = ui.style_color(StyleColor::CheckMark);

    let dl = ui.get_window_draw_list();
    dl.add_rect(pos, [pos[0] + control_w, pos[1] + row_h], bg)
        .rounding(m.rounding_for(row_h, false))
        .filled(true)
        .build();
    let clip_max = [pos[0] + control_w - m.medium_padding() * 1.9, pos[1] + row_h];
    dl.with_clip_rect_intersect(pos, clip_max, || {
        dl.add_text(
            [pos[0] + m.medium_padding(), pos[1] + (row_h - text_h) * 0.5],
            text_col,
            preview,
        );
    });
    drop(dl);

    icons::draw_chevron(
        ui,
        [pos[0] + control_w - m.medium_padding() * 1.1, pos[1] + row_h * 0.5],
        12.0 * m.scale,
        open_t,
        if *open { raw_accent } else { raw_muted },
    );

    let mut changed = false;
    let mut should_close = false;

    if open_t > 0.01 && item_count > 0 {
        let opt_h = 28.0 * m.scale;
        let pad = m.half_padding();
        let full_h = item_count as f32 * opt_h + pad * 2.0;
        let cur_h = (full_h * open_t).max(1.0);
        let dy = crate::wrapper::windows::shell::WindowAnimation::Dropdown
            .offset_y(open_t, full_h, m.scale);
        let raw_pos = [pos[0], pos[1] + row_h + 4.0 * m.scale + dy];
        let pop_pos = crate::wrapper::layout::Rect::new(raw_pos[0], raw_pos[1], control_w, cur_h)
            .clamp_inside(crate::wrapper::layout::Rect::from_viewport(ui))
            .min();

        let _alpha = ui.push_style_var(StyleVar::Alpha(open_t));
        let _ra = crate::style::colors::push_render_alpha(open_t);
        let _pad = ui.push_style_var(StyleVar::WindowPadding([pad, pad]));
        let _bg = ui.push_style_color(StyleColor::WindowBg, ui.style_color(StyleColor::PopupBg));

        let mut flags = WindowFlags::NO_TITLE_BAR
            | WindowFlags::NO_RESIZE
            | WindowFlags::NO_MOVE
            | WindowFlags::NO_COLLAPSE
            | WindowFlags::NO_SCROLLBAR
            | WindowFlags::NO_SAVED_SETTINGS;
        if !*open {
            flags |= WindowFlags::NO_INPUTS | WindowFlags::NO_FOCUS_ON_APPEARING;
        }

        let mut pop_id_buf = [0u8; 40];
        let pop_id = {
            use std::io::Write;
            let mut cursor = std::io::Cursor::new(&mut pop_id_buf[..]);
            let _ = write!(cursor, "##dd_pop_{id_salt}");
            let len = cursor.position() as usize;
            std::str::from_utf8(&pop_id_buf[..len]).unwrap_or("##dd_pop")
        };

        let mut popup_hovered = false;
        ui.window(pop_id)
            .position(pop_pos, Condition::Always)
            .size([control_w, cur_h], Condition::Always)
            .focused(*open)
            .flags(flags)
            .build(|| {
                popup_hovered = ui.is_window_hovered_with_flags(
                    imgui::WindowHoveredFlags::ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM
                        | imgui::WindowHoveredFlags::ROOT_AND_CHILD_WINDOWS,
                );
                let item_w = control_w - pad * 2.0;
                for idx in 0..item_count {
                    let _opt_id = ui.push_id_usize(idx);
                    ui.set_cursor_pos([pad, pad + idx as f32 * opt_h]);
                    let item_pos = ui.cursor_screen_pos();
                    let clicked = ui.invisible_button("##dd_opt", [item_w, opt_h]);
                    let hov = ui.is_item_hovered();
                    let (item_text, selected, close_after) = on_item(idx, clicked);
                    if clicked {
                        changed = true;
                        if close_after {
                            should_close = true;
                        }
                    }

                    let item_bg = crate::style::colors::apply_alpha(if selected {
                        ui.style_color(StyleColor::Header)
                    } else if hov {
                        ui.style_color(StyleColor::FrameBgHovered)
                    } else {
                        [0.0, 0.0, 0.0, 0.0]
                    });
                    let dl = ui.get_window_draw_list();
                    if item_bg[3] > 0.01 {
                        dl.add_rect(
                            item_pos,
                            [item_pos[0] + item_w, item_pos[1] + opt_h],
                            item_bg,
                        )
                        .rounding(m.rounding_for(opt_h, false))
                        .filled(true)
                        .build();
                    }
                    let fg = crate::style::colors::apply_alpha(if selected {
                        ui.style_color(StyleColor::CheckMark)
                    } else if hov {
                        ui.style_color(StyleColor::Text)
                    } else {
                        ui.style_color(StyleColor::TextDisabled)
                    });
                    dl.add_text(
                        [item_pos[0] + m.padding(), item_pos[1] + (opt_h - text_h) * 0.5],
                        fg,
                        item_text.as_ref(),
                    );
                    drop(dl);
                    if selected {
                        let ic_s = 12.0 * m.scale;
                        icons::draw_icon(
                            ui,
                            IconKind::Check,
                            [
                                item_pos[0] + item_w - ic_s - m.padding(),
                                item_pos[1] + (opt_h - ic_s) * 0.5,
                            ],
                            ic_s,
                            raw_accent,
                        );
                    }
                }
            });

        if should_close
            || (*open && !btn_hovered && !popup_hovered && ui.is_mouse_clicked(MouseButton::Left))
        {
            *open = false;
        }
    }

    ui.set_cursor_pos([start[0], start[1] + m.row_step()]);
    changed
}
