//! Lightweight zero-allocation primitive drawing helpers with automatic render-alpha scaling.

use crate::style::colors::apply_alpha;
use crate::style::shadow::{self, ShadowStyle};
use imgui::Ui;

pub struct DrawUtil;

impl DrawUtil {
    #[inline]
    pub fn rect(ui: &Ui, min: [f32; 2], max: [f32; 2], color: [f32; 4], rounding: f32) {
        let dl = ui.get_window_draw_list();
        dl.add_rect(min, max, apply_alpha(color))
            .filled(true)
            .rounding(rounding)
            .build();
    }

    #[inline]
    pub fn rect_outline(
        ui: &Ui,
        min: [f32; 2],
        max: [f32; 2],
        color: [f32; 4],
        rounding: f32,
        thickness: f32,
    ) {
        let dl = ui.get_window_draw_list();
        dl.add_rect(min, max, apply_alpha(color))
            .rounding(rounding)
            .thickness(thickness)
            .build();
    }

    #[inline]
    pub fn card(
        ui: &Ui,
        min: [f32; 2],
        max: [f32; 2],
        fill: [f32; 4],
        border: [f32; 4],
        rounding: f32,
    ) {
        let dl = ui.get_window_draw_list();
        dl.add_rect(min, max, apply_alpha(fill))
            .filled(true)
            .rounding(rounding)
            .build();
        dl.add_rect(min, max, apply_alpha(border))
            .rounding(rounding)
            .thickness(1.0)
            .build();
    }

    #[inline]
    pub fn circle(ui: &Ui, center: [f32; 2], radius: f32, color: [f32; 4]) {
        let dl = ui.get_window_draw_list();
        dl.add_circle(center, radius, apply_alpha(color))
            .filled(true)
            .build();
    }

    #[inline]
    pub fn circle_outline(
        ui: &Ui,
        center: [f32; 2],
        radius: f32,
        color: [f32; 4],
        thickness: f32,
    ) {
        let dl = ui.get_window_draw_list();
        dl.add_circle(center, radius, apply_alpha(color))
            .thickness(thickness)
            .build();
    }

    #[inline]
    pub fn line(ui: &Ui, a: [f32; 2], b: [f32; 2], color: [f32; 4], thickness: f32) {
        let dl = ui.get_window_draw_list();
        dl.add_line(a, b, apply_alpha(color))
            .thickness(thickness)
            .build();
    }

    #[inline]
    pub fn progress_bar(
        ui: &Ui,
        min: [f32; 2],
        width: f32,
        height: f32,
        fraction: f32,
        track: [f32; 4],
        fill: [f32; 4],
    ) {
        let f = fraction.clamp(0.0, 1.0);
        let r = height * 0.5;
        let dl = ui.get_window_draw_list();
        dl.add_rect(min, [min[0] + width, min[1] + height], apply_alpha(track))
            .filled(true)
            .rounding(r)
            .build();
        if f > 0.002 {
            dl.add_rect(
                min,
                [min[0] + width * f, min[1] + height],
                apply_alpha(fill),
            )
            .filled(true)
            .rounding(r)
            .build();
        }
    }

    #[inline]
    pub fn shadow(
        ui: &Ui,
        min: [f32; 2],
        max: [f32; 2],
        rounding: f32,
        style: ShadowStyle,
    ) {
        shadow::draw_shadow(ui, min, max, rounding, style);
    }
}
