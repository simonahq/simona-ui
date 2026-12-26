//! Lightweight text rendering helpers with alignment, clipping, and description layouts.

use crate::style::{
    colors::{active_theme, apply_alpha},
    metrics::UiMetrics,
};
use imgui::Ui;

pub struct FontUtil;

impl FontUtil {
    #[inline]
    pub fn text(ui: &Ui, pos: [f32; 2], color: [f32; 4], text: &str) {
        let dl = ui.get_window_draw_list();
        dl.add_text([pos[0].round(), pos[1].round()], apply_alpha(color), text);
    }

    #[inline]
    pub fn text_centered(ui: &Ui, min: [f32; 2], max: [f32; 2], color: [f32; 4], text: &str) {
        let sz = ui.calc_text_size(text);
        let x = min[0] + ((max[0] - min[0]) - sz[0]) * 0.5;
        let y = min[1] + ((max[1] - min[1]) - sz[1]) * 0.5;
        Self::text(ui, [x, y], color, text);
    }

    #[inline]
    pub fn text_right(ui: &Ui, right_x: f32, y: f32, color: [f32; 4], text: &str) {
        let sz = ui.calc_text_size(text);
        Self::text(ui, [right_x - sz[0], y], color, text);
    }

    /// Draws `text` clipped cleanly to `max_width` so it never bleeds into neighboring controls.
    #[inline]
    pub fn text_clipped(ui: &Ui, pos: [f32; 2], max_width: f32, color: [f32; 4], text: &str) {
        let line_h = ui.text_line_height();
        let dl = ui.get_window_draw_list();
        dl.with_clip_rect_intersect(
            [pos[0], pos[1] - 2.0],
            [pos[0] + max_width.max(1.0), pos[1] + line_h + 4.0],
            || {
                dl.add_text([pos[0].round(), pos[1].round()], apply_alpha(color), text);
            },
        );
    }

    /// Draws a stacked title + muted description block and returns total height consumed.
    pub fn title_and_description(
        ui: &Ui,
        pos: [f32; 2],
        title: &str,
        description: Option<&str>,
    ) -> f32 {
        let theme = active_theme();
        let line_h = ui.text_line_height();
        let gap = (UiMetrics::default().half_padding() * 0.5).round();
        Self::text(ui, pos, theme.on_surface, title);
        if let Some(desc) = description {
            Self::text(
                ui,
                [pos[0], pos[1] + line_h + gap],
                theme.on_surface_variant,
                desc,
            );
            line_h * 2.0 + gap
        } else {
            line_h
        }
    }
}
