use crate::backend::animation::AnimValue;
use crate::style::{
    colors::{
        AccentPreset, active_theme, apply_alpha, hex, hsv_to_rgb_u32, parse_hex_rgb, rgb_u32_to_hsv,
    },
    metrics::UiMetrics,
    ui_divider,
};
use imgui::{StyleColor, StyleVar, Ui};

use super::rows::{draw_setting_row, draw_slider_row};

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
            hex_buf: String::with_capacity(7),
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
        write_rgb_hex(&mut self.hex_buf, rgb);
    }
}

fn write_rgb_hex(buf: &mut String, rgb: u32) {
    use std::fmt::Write;
    buf.clear();
    let _ = write!(buf, "#{:06X}", rgb & 0x00FF_FFFF);
}

fn format_i32_label<'a>(
    buf: &'a mut [u8; 24],
    value: i32,
    suffix: &str,
    fallback: &'a str,
) -> &'a str {
    use std::io::Write;
    let mut cursor = std::io::Cursor::new(&mut buf[..]);
    let _ = write!(cursor, "{value}{suffix}");
    let len = cursor.position() as usize;
    std::str::from_utf8(&buf[..len]).unwrap_or(fallback)
}

fn draw_swatch_circle(
    ui: &Ui,
    center: [f32; 2],
    radius: f32,
    rgb: u32,
    selected: bool,
    hover_t: f32,
    scale: f32,
) {
    let theme = active_theme();
    let dl = ui.get_window_draw_list();
    if selected {
        dl.add_circle(center, radius + (3.0 * scale), apply_alpha(theme.on_surface))
            .thickness((1.5 * scale).max(1.2))
            .build();
        dl.add_circle(center, radius + (1.5 * scale), apply_alpha(theme.surface))
            .thickness((1.5 * scale).max(1.2))
            .build();
    } else if hover_t > 0.01 {
        let ring = [
            theme.on_surface[0],
            theme.on_surface[1],
            theme.on_surface[2],
            0.45 * hover_t,
        ];
        dl.add_circle(center, radius + (2.5 * scale), apply_alpha(ring))
            .thickness((1.2 * scale).max(1.0))
            .build();
    }

    dl.add_circle(center, radius, apply_alpha(hex(rgb, 1.0)))
        .filled(true)
        .build();
    dl.add_circle(center, radius, apply_alpha(theme.outline_variant))
        .thickness(1.0)
        .build();
}

fn draw_preset_swatches(
    ui: &Ui,
    current_rgb: u32,
    presets: &[AccentPreset],
    state: &mut AccentPickerState,
    scale: f32,
) -> Option<u32> {
    let theme = active_theme();
    let dt = ui.io().delta_time.clamp(0.0, 0.05);
    let mut updated_rgb = None;

    ui.text_colored(theme.on_surface_variant, "Accent");
    ui.dummy([0.0, (8.0 * scale).round()]);

    let diam = (22.0 * scale).round();
    let gap = (10.0 * scale).round();
    let ring_pad = (3.5 * scale).round();
    let hit = diam + ring_pad * 2.0;
    let row_start = ui.cursor_pos();

    for (i, preset) in presets.iter().enumerate() {
        ui.set_cursor_pos([
            row_start[0] + i as f32 * (hit + gap - ring_pad),
            row_start[1],
        ]);
        let _swatch_id = ui.push_id_usize(i);
        let clicked = ui.invisible_button("##accent_swatch", [hit, hit]);
        let hovered = ui.is_item_hovered();
        let selected = preset.rgb == current_rgb;
        state.preset_hovers[i].set_target(if hovered { 1.0 } else { 0.0 });
        let h_t = state.preset_hovers[i].update(dt);

        let pos = ui.item_rect_min();
        let center = [pos[0] + hit * 0.5, pos[1] + hit * 0.5];
        draw_swatch_circle(ui, center, diam * 0.5, preset.rgb, selected, h_t, scale);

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
    updated_rgb
}

fn draw_hex_input_row(
    ui: &Ui,
    display_rgb: u32,
    state: &mut AccentPickerState,
    scale: f32,
) -> Option<u32> {
    let theme = active_theme();
    let preview_w = (34.0 * scale).round();
    let preview_h = (28.0 * scale).round();
    let hex_w = (96.0 * scale).round();
    let pair_gap = (8.0 * scale).round();
    let ctrl_w = preview_w + pair_gap + hex_w;
    let mut updated_rgb = None;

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
                let rounding = (6.0 * scale).round();
                dl.add_rect(
                    screen,
                    [screen[0] + preview_w, screen[1] + preview_h],
                    apply_alpha(hex(display_rgb, 1.0)),
                )
                .filled(true)
                .rounding(rounding)
                .build();
                dl.add_rect(
                    screen,
                    [screen[0] + preview_w, screen[1] + preview_h],
                    apply_alpha(theme.outline),
                )
                .rounding(rounding)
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

    updated_rgb
}

fn draw_hsv_sliders(ui: &Ui, state: &mut AccentPickerState) -> Option<u32> {
    let mut updated_rgb = None;

    let mut hue_buf = [0u8; 24];
    let hue_label = format_i32_label(&mut hue_buf, state.hue_deg.round() as i32, " deg", "0 deg");
    if draw_slider_row(
        ui,
        "##accent_hue_slider",
        "Accent hue",
        Some("Where on the colour wheel the accent sits"),
        &mut state.hue_deg,
        0.0,
        359.0,
        hue_label,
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
        write_rgb_hex(&mut state.hex_buf, next);
        updated_rgb = Some(next);
    }

    let mut depth_pct = state.depth * 100.0;
    let mut depth_buf = [0u8; 24];
    let depth_label = format_i32_label(&mut depth_buf, depth_pct.round() as i32, "%", "0%");
    if draw_slider_row(
        ui,
        "##accent_depth_slider",
        "Accent depth",
        Some("Saturation and intensity of the accent"),
        &mut depth_pct,
        0.0,
        100.0,
        depth_label,
        false,
        &mut state.depth_hover,
        false,
    ) {
        state.depth = (depth_pct / 100.0).clamp(0.0, 1.0);
        let val = state.value.clamp(0.48, 0.92);
        let next = hsv_to_rgb_u32(state.hue_deg, state.depth, val);
        state.synced_rgb = next;
        write_rgb_hex(&mut state.hex_buf, next);
        updated_rgb = Some(next);
    }

    updated_rgb
}

/// Complete accent customization block:
/// 1. Circular preset swatches with selection ring.
/// 2. Accent colour row with live swatch preview and `#RRGGBB` hex field.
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

    let scale = UiMetrics::default().scale;
    let mut updated_rgb = draw_preset_swatches(ui, current_rgb, presets, state, scale);

    if let Some(parsed) = draw_hex_input_row(ui, updated_rgb.unwrap_or(current_rgb), state, scale) {
        updated_rgb = Some(parsed);
    }
    if let Some(next) = draw_hsv_sliders(ui, state) {
        updated_rgb = Some(next);
    }

    updated_rgb
}
