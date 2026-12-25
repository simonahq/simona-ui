use crate::backend::animation::{AnimValue, lerp_color};
use crate::style::{
    colors::{AccentPreset, active_theme, apply_alpha, hex, hsv_to_rgb_u32, rgb_u32_to_hsv},
    icons::{self, IconKind},
    metrics::ui_scale,
    ui_boolean,
    ui_button::{ButtonSpec, ContentAlign, draw_button},
    ui_divider,
};
use imgui::{StyleColor, StyleVar, Ui};

/// Persistent UI state for [`draw_accent_picker`].
#[derive(Debug, Clone)]
pub struct AccentPickerState {
    pub hex_buf: String,
    pub hue_deg: f32,
    pub depth: f32,
    pub value: f32,
    pub synced_rgb: u32,
    pub preset_hovers: Vec<AnimValue>,
    pub hue_hover: AnimValue,
    pub depth_hover: AnimValue,
}

impl AccentPickerState {
    pub fn new(initial_rgb: u32) -> Self {
        let mut s = Self {
            hex_buf: format!("#{:06X}", initial_rgb & 0x00FF_FFFF),
            hue_deg: 0.0,
            depth: 0.7,
            value: 0.7,
            synced_rgb: initial_rgb & 0x00FF_FFFF,
            preset_hovers: Vec::new(),
            hue_hover: AnimValue::fast(0.0),
            depth_hover: AnimValue::fast(0.0),
        };
        s.sync_from_rgb(initial_rgb);
        s
    }

    pub fn sync_from_rgb(&mut self, rgb: u32) {
        let rgb = rgb & 0x00FF_FFFF;
        let (h, s, v) = rgb_u32_to_hsv(rgb);
        self.synced_rgb = rgb;
        if s > 0.02 {
            self.hue_deg = h;
        }
        self.depth = s;
        self.value = v.max(0.28);
        self.hex_buf = format!("#{:06X}", rgb);
    }
}

/// Draws a left-sidebar settings category item (`34px` tall, `6px` rounding).
/// Active item uses `surface_container_highest` + `on_surface`; inactive uses transparent idle + `on_surface_variant`.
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
    let scale = ui_scale();
    let theme = active_theme();
    let dt = ui.io().delta_time.clamp(0.0, 0.05);
    let height = (34.0 * scale).round();
    let pad_x = (12.0 * scale).round();
    let icon_sz = (15.0 * scale).round();
    let icon_gap = (10.0 * scale).round();
    let rounding = (6.0 * scale).round();

    let clicked = ui.invisible_button(id, [width.max(40.0), height]);
    let hovered = ui.is_item_hovered();
    hover_anim.set_target(if hovered { 1.0 } else { 0.0 });
    select_anim.set_target(if selected { 1.0 } else { 0.0 });
    let h_t = hover_anim.update(dt);
    let s_t = select_anim.update(dt);

    let pos = ui.item_rect_min();
    let max = ui.item_rect_max();

    {
        let dl = ui.get_window_draw_list();
        if s_t > 0.01 {
            let mut bg = theme.surface_container_highest;
            bg[3] *= s_t;
            dl.add_rect(pos, max, apply_alpha(bg))
                .filled(true)
                .rounding(rounding)
                .build();
        }
        if h_t > 0.01 && s_t < 0.99 {
            let bg = [
                theme.hover[0],
                theme.hover[1],
                theme.hover[2],
                theme.hover[3] * h_t * (1.0 - s_t),
            ];
            dl.add_rect(pos, max, apply_alpha(bg))
                .filled(true)
                .rounding(rounding)
                .build();
        }
    }

    let fg = lerp_color(theme.on_surface_variant, theme.on_surface, s_t.max(h_t * 0.7));
    let icon_pos = [pos[0] + pad_x, pos[1] + (height - icon_sz) * 0.5];
    icons::draw_icon(ui, icon, icon_pos, icon_sz, fg);

    let text_h = ui.text_line_height();
    let text_pos = [
        pos[0] + pad_x + icon_sz + icon_gap,
        pos[1] + (height - text_h) * 0.5,
    ];
    {
        let dl = ui.get_window_draw_list();
        dl.add_text(text_pos, apply_alpha(fg), label);
    }

    clicked
}

/// Full-width horizontal setting row: title + optional muted description on the left,
/// vertically centered control on the right, and an optional 1px hairline divider below.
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
    let scale = ui_scale();
    let theme = active_theme();
    let avail_w = ui.content_region_avail()[0].max(200.0);
    let pad_y = (12.0 * scale).round();
    let line_h = ui.text_line_height();
    let text_gap = (3.0 * scale).round();
    let text_block_h = if description.is_some() {
        line_h * 2.0 + text_gap
    } else {
        line_h
    };
    let min_h = if description.is_some() {
        (58.0 * scale).round()
    } else {
        (46.0 * scale).round()
    };
    let row_h = (text_block_h + pad_y * 2.0)
        .max(control_height + pad_y * 2.0)
        .max(min_h);
    let start_local = ui.cursor_pos();
    let start_screen = ui.cursor_screen_pos();

    // Left text column.
    let text_top = start_screen[1] + (row_h - text_block_h) * 0.5;
    {
        let dl = ui.get_window_draw_list();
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
    }

    // Right control column (vertically centered using the exact control height).
    let ctrl_w = control_width.min((avail_w * 0.55).max(80.0));
    let ctrl_x = start_local[0] + (avail_w - ctrl_w).max(0.0);
    let ctrl_y = start_local[1] + (row_h - control_height) * 0.5;
    ui.set_cursor_pos([ctrl_x, ctrl_y]);
    draw_control(ui, ctrl_w);

    // Advance cursor cleanly below the full row.
    ui.set_cursor_pos([start_local[0], start_local[1] + row_h]);
    if show_divider {
        ui_divider::draw(ui);
    }
}

/// Draws a slim horizontal slider with a 2.5px track, accent fill, circular knob, and right-aligned readout.
#[allow(clippy::too_many_arguments)]
pub fn draw_slim_slider(
    ui: &Ui,
    id: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    readout: &str,
    total_w: f32,
    hover_anim: &mut AnimValue,
) -> bool {
    let scale = ui_scale();
    let theme = active_theme();
    let dt = ui.io().delta_time.clamp(0.0, 0.05);
    let hit_h = (22.0 * scale).round();
    let label_w = (54.0 * scale).round();
    let gap = (12.0 * scale).round();
    let track_w = (total_w - label_w - gap).max(60.0);
    let rail_h = (2.5 * scale).max(2.0);
    let start_local = ui.cursor_pos();
    let start_screen = ui.cursor_screen_pos();

    // Right-aligned readout on the left side of the track.
    let text_sz = ui.calc_text_size(readout);
    {
        let dl = ui.get_window_draw_list();
        dl.add_text(
            [
                start_screen[0] + (label_w - text_sz[0]).max(0.0),
                start_screen[1] + (hit_h - text_sz[1]) * 0.5,
            ],
            apply_alpha(theme.on_surface_variant),
            readout,
        );
    }

    ui.set_cursor_pos([start_local[0] + label_w + gap, start_local[1]]);
    let _ = ui.invisible_button(id, [track_w, hit_h]);
    let hovered = ui.is_item_hovered();
    let active = ui.is_item_active();
    hover_anim.set_target(if hovered || active { 1.0 } else { 0.0 });
    let h_t = hover_anim.update(dt);

    let pos = ui.item_rect_min();
    let mut changed = false;
    if active {
        let mouse_x = ui.io().mouse_pos[0];
        let t = ((mouse_x - pos[0]) / track_w.max(1.0)).clamp(0.0, 1.0);
        let next = min + t * (max - min);
        if (next - *value).abs() > 1e-4 {
            *value = next;
            changed = true;
        }
    }

    let frac = ((*value - min) / (max - min).max(1e-6)).clamp(0.0, 1.0);
    let cy = pos[1] + hit_h * 0.5;
    let fill_x = pos[0] + track_w * frac;
    let knob_r = ((5.5 + 1.2 * h_t) * scale).round();

    {
        let dl = ui.get_window_draw_list();
        dl.add_rect(
            [pos[0], cy - rail_h * 0.5],
            [pos[0] + track_w, cy + rail_h * 0.5],
            apply_alpha(theme.outline),
        )
        .filled(true)
        .rounding(99.0)
        .build();

        if frac > 0.002 {
            dl.add_rect(
                [pos[0], cy - rail_h * 0.5],
                [fill_x, cy + rail_h * 0.5],
                apply_alpha(theme.accent),
            )
            .filled(true)
            .rounding(99.0)
            .build();
        }

        dl.add_circle([fill_x, cy], knob_r, apply_alpha(theme.on_surface))
            .filled(true)
            .build();
    }

    changed
}

/// Ready-made setting row with a smooth toggle pill on the right.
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
    let scale = ui_scale();
    let dt = ui.io().delta_time.clamp(0.0, 0.05);
    let pill_w = (40.0 * scale).round();
    let pill_h = (22.0 * scale).round();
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

/// Ready-made setting row with a slim slider + readout on the right.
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
    let scale = ui_scale();
    let ctrl_w = (232.0 * scale).round();
    let ctrl_h = (22.0 * scale).round();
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

/// Ready-made setting row with an aligned action button (`32px` tall) on the right.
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
    let scale = ui_scale();
    let btn_h = (32.0 * scale).round();
    let btn_w = (ui.calc_text_size(button_label)[0] + 44.0 * scale).max(116.0 * scale);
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

fn parse_hex_rgb(input: &str) -> Option<u32> {
    let trimmed = input.trim().trim_start_matches('#');
    if trimmed.len() == 6 {
        u32::from_str_radix(trimmed, 16).ok()
    } else {
        None
    }
}

/// Complete accent customization block:
/// 1. Circular preset swatches with crisp selection ring.
/// 2. Accent colour row with live swatch preview + `#RRGGBB` hex field.
/// 3. Accent hue slim slider (`0..359 deg`).
/// 4. Accent depth slim slider (`0%..100%` saturation).
///
/// Returns `Some(new_rgb)` whenever the user modifies the accent.
pub fn draw_accent_picker(
    ui: &Ui,
    current_rgb: u32,
    presets: &[AccentPreset],
    state: &mut AccentPickerState,
) -> Option<u32> {
    let current_rgb = current_rgb & 0x00FF_FFFF;
    if state.synced_rgb != current_rgb {
        state.sync_from_rgb(current_rgb);
    }
    if state.preset_hovers.len() != presets.len() {
        state.preset_hovers = (0..presets.len())
            .map(|_| AnimValue::fast(0.0))
            .collect();
    }

    let scale = ui_scale();
    let theme = active_theme();
    let dt = ui.io().delta_time.clamp(0.0, 0.05);
    let mut updated_rgb: Option<u32> = None;

    // 1. Section label + circular preset swatch row.
    ui.text_colored(theme.on_surface_variant, "Accent");
    ui.dummy([0.0, (8.0 * scale).round()]);

    let diam = (22.0 * scale).round();
    let gap = (10.0 * scale).round();
    let ring_pad = (3.5 * scale).round();
    let hit = diam + ring_pad * 2.0;
    let row_start = ui.cursor_pos();

    for (i, preset) in presets.iter().enumerate() {
        ui.set_cursor_pos([row_start[0] + i as f32 * (hit + gap - ring_pad), row_start[1]]);
        let clicked = ui.invisible_button(format!("##accent_swatch_{i}"), [hit, hit]);
        let hovered = ui.is_item_hovered();
        let selected = preset.rgb == current_rgb;
        state.preset_hovers[i].set_target(if hovered { 1.0 } else { 0.0 });
        let h_t = state.preset_hovers[i].update(dt);

        let pos = ui.item_rect_min();
        let center = [pos[0] + hit * 0.5, pos[1] + hit * 0.5];
        let radius = diam * 0.5;

        {
            let dl = ui.get_window_draw_list();
            if selected {
                dl.add_circle(
                    center,
                    radius + (3.0 * scale),
                    apply_alpha(theme.on_surface),
                )
                .thickness((1.5 * scale).max(1.2))
                .build();
                dl.add_circle(
                    center,
                    radius + (1.5 * scale),
                    apply_alpha(theme.surface),
                )
                .thickness((1.5 * scale).max(1.2))
                .build();
            } else if h_t > 0.01 {
                let ring = [
                    theme.on_surface[0],
                    theme.on_surface[1],
                    theme.on_surface[2],
                    0.45 * h_t,
                ];
                dl.add_circle(center, radius + (2.5 * scale), apply_alpha(ring))
                    .thickness((1.2 * scale).max(1.0))
                    .build();
            }

            dl.add_circle(center, radius, apply_alpha(hex(preset.rgb, 1.0)))
                .filled(true)
                .build();
            dl.add_circle(center, radius, apply_alpha([1.0, 1.0, 1.0, 0.12]))
                .thickness(1.0)
                .build();
        }

        if hovered {
            ui.tooltip_text(preset.name);
        }
        if clicked {
            state.sync_from_rgb(preset.rgb);
            updated_rgb = Some(preset.rgb);
        }
    }

    ui.set_cursor_pos([row_start[0], row_start[1] + hit + (12.0 * scale).round()]);
    ui_divider::draw(ui);

    // 2. Accent colour row (swatch preview + #RRGGBB hex field).
    let preview_w = (34.0 * scale).round();
    let preview_h = (28.0 * scale).round();
    let hex_w = (96.0 * scale).round();
    let pair_gap = (8.0 * scale).round();
    let ctrl_w = preview_w + pair_gap + hex_w;

    draw_setting_row(
        ui,
        "Accent colour",
        Some("Pick any colour for buttons, selection and highlights"),
        ctrl_w,
        preview_h,
        true,
        |ui, _| {
            let start = ui.cursor_pos();
            let screen = ui.cursor_screen_pos();
            {
                let dl = ui.get_window_draw_list();
                dl.add_rect(
                    screen,
                    [screen[0] + preview_w, screen[1] + preview_h],
                    apply_alpha(hex(updated_rgb.unwrap_or(current_rgb), 1.0)),
                )
                .filled(true)
                .rounding((6.0 * scale).round())
                .build();
                dl.add_rect(
                    screen,
                    [screen[0] + preview_w, screen[1] + preview_h],
                    apply_alpha(theme.outline),
                )
                .rounding((6.0 * scale).round())
                .thickness(1.0)
                .build();
            }

            ui.set_cursor_pos([start[0] + preview_w + pair_gap, start[1]]);
            let _bg = ui.push_style_color(StyleColor::FrameBg, theme.surface_container_lowest);
            let _bdr = ui.push_style_color(StyleColor::Border, theme.outline);
            let _bsz = ui.push_style_var(StyleVar::FrameBorderSize(1.0));
            let _rnd = ui.push_style_var(StyleVar::FrameRounding((6.0 * scale).round()));
            let _pad = ui.push_style_var(StyleVar::FramePadding([8.0 * scale, 5.0 * scale]));
            let _w = ui.push_item_width(hex_w);
            if ui.input_text("##accent_hex", &mut state.hex_buf).build()
                && let Some(parsed) = parse_hex_rgb(&state.hex_buf)
            {
                let (h, s, v) = rgb_u32_to_hsv(parsed);
                if s > 0.02 {
                    state.hue_deg = h;
                }
                state.depth = s;
                state.value = v.max(0.28);
                state.synced_rgb = parsed;
                updated_rgb = Some(parsed);
            }
        },
    );

    // 3. Accent hue slider.
    let hue_label = format!("{} deg", state.hue_deg.round() as i32);
    if draw_slider_row(
        ui,
        "##accent_hue_slider",
        "Accent hue",
        Some("Where on the colour wheel the accent sits"),
        &mut state.hue_deg,
        0.0,
        359.0,
        &hue_label,
        false,
        &mut state.hue_hover,
        true,
    ) {
        let sat = state.depth.max(0.25);
        let val = state.value.clamp(0.45, 0.92);
        let next = hsv_to_rgb_u32(state.hue_deg, sat, val);
        state.depth = sat;
        state.value = val;
        state.synced_rgb = next;
        state.hex_buf = format!("#{:06X}", next);
        updated_rgb = Some(next);
    }

    // 4. Accent depth slider (saturation).
    let mut depth_pct = state.depth * 100.0;
    let depth_label = format!("{}%", depth_pct.round() as i32);
    if draw_slider_row(
        ui,
        "##accent_depth_slider",
        "Accent depth",
        Some("Saturation and intensity of the accent"),
        &mut depth_pct,
        0.0,
        100.0,
        &depth_label,
        false,
        &mut state.depth_hover,
        false,
    ) {
        state.depth = (depth_pct / 100.0).clamp(0.0, 1.0);
        let val = state.value.clamp(0.48, 0.92);
        let next = hsv_to_rgb_u32(state.hue_deg, state.depth, val);
        state.synced_rgb = next;
        state.hex_buf = format!("#{:06X}", next);
        updated_rgb = Some(next);
    }

    updated_rgb
}
