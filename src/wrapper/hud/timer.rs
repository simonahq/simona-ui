//! Draggable HUD timer / progress bar widget with animated fill and configurable bar color.

use super::draw_hud_window;
use crate::backend::animation::AnimValue;
use crate::backend::draggable::{DragResult, Draggable};
use crate::style::colors::{active_theme, apply_alpha};
use crate::style::icons::{self, IconKind};
use crate::style::metrics::UiMetrics;
use crate::style::shadow::ShadowStyle;
use crate::style::ui_hud;
use crate::wrapper::element::{Element, ElementId};
use crate::wrapper::layout::{Placement, Rect};
use imgui::Ui;

const DEFAULT_TIMER_WIDTH: f32 = 212.0;
const MIN_TIMER_WIDTH: f32 = 168.0;

/// Universal draggable timer / progress HUD widget.
pub struct TimerWidget {
    pub draggable: Draggable,
    pub title: String,
    pub icon: Option<IconKind>,
    /// Optional dynamic progress bar color override. Defaults to `active_theme().primary`.
    pub bar_color: Option<[f32; 4]>,
    /// Minimum widget width in logical pixels (scaled by `UiMetrics::scale`).
    pub width: f32,
    pub shadow: ShadowStyle,
    pub rounding: Option<f32>,
    progress_anim: AnimValue,
}

impl TimerWidget {
    pub fn new(id: ElementId, title: impl Into<String>, x: f32, y: f32) -> Self {
        Self {
            draggable: Draggable::new(Element::new(id, x, y, DEFAULT_TIMER_WIDTH, 0.0)),
            title: title.into(),
            icon: None,
            bar_color: None,
            width: DEFAULT_TIMER_WIDTH,
            shadow: ShadowStyle::popup(),
            rounding: None,
            progress_anim: AnimValue::smooth(1.0),
        }
    }

    pub fn from_placement(id: ElementId, title: impl Into<String>, placement: Placement) -> Self {
        let scale = UiMetrics::default().scale.max(0.5);
        let d = Draggable::from_placement(id, placement);
        let width = (d.element.width / scale).max(MIN_TIMER_WIDTH);
        Self {
            draggable: d,
            title: title.into(),
            icon: None,
            bar_color: None,
            width,
            shadow: ShadowStyle::popup(),
            rounding: None,
            progress_anim: AnimValue::smooth(1.0),
        }
    }

    pub const fn with_icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    pub const fn with_width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub const fn with_bar_color(mut self, color: [f32; 4]) -> Self {
        self.bar_color = Some(color);
        self
    }

    pub const fn with_shadow(mut self, shadow: ShadowStyle) -> Self {
        self.shadow = shadow;
        self
    }

    pub const fn with_rounding(mut self, rounding: f32) -> Self {
        self.rounding = Some(rounding);
        self
    }

    pub const fn with_can_drag(mut self, can_drag: bool) -> Self {
        self.draggable.can_drag = can_drag;
        self
    }

    /// Renders the timer widget with `value_text` (e.g. `"28.4s"`) and normalized `progress` (`0.0..=1.0`).
    pub fn draw(&mut self, ui: &Ui, value_text: &str, progress: f32) -> DragResult {
        let m = UiMetrics::default();
        let theme = active_theme();
        let dt = ui.io().delta_time.clamp(0.0, 0.05);
        self.progress_anim.set_target(progress.clamp(0.0, 1.0));
        let smooth_p = self.progress_anim.update(dt);

        let pad_x = (m.padding() * 1.55).round();
        let pad_y = (m.padding() * 1.15).round();
        let line_h = ui.text_line_height();
        let icon_s = (line_h * 0.95).round();
        let icon_gap = (m.padding() * 0.8).round();
        let bar_gap = (m.padding() * 1.15).round();
        let bar_h = (6.5 * m.scale).max(5.0).round();

        let title_w = ui.calc_text_size(&self.title)[0]
            + if self.icon.is_some() { icon_s + icon_gap } else { 0.0 };
        let val_w = ui.calc_text_size(value_text)[0];
        let min_content = title_w + m.padding() * 1.5 + val_w;
        let w = (min_content + pad_x * 2.0).max(self.width * m.scale).round();
        let h = (pad_y * 2.0 + line_h.max(icon_s) + bar_gap + bar_h).round();

        let title = &self.title;
        let icon = self.icon;
        let bar_color = self.bar_color;

        draw_hud_window(
            ui,
            "##simona_tm_",
            &mut self.draggable,
            [w, h],
            self.rounding,
            self.shadow,
            |ui, rect| {
                let row_h = line_h.max(icon_s);
                let top_y = rect.y + pad_y;
                let mut x = rect.x + pad_x;
                if let Some(ico) = icon {
                    let iy = top_y + (row_h - icon_s) * 0.5;
                    let col = bar_color.unwrap_or(theme.primary);
                    icons::draw_icon(ui, ico, [x, iy], icon_s, col);
                    x += icon_s + icon_gap;
                }

                let text_y = (top_y + (row_h - line_h) * 0.5).round();
                {
                    let dl = ui.get_window_draw_list();
                    dl.add_text([x.round(), text_y], apply_alpha(theme.on_surface), title);
                    let vx = (rect.x + rect.w - pad_x - val_w).round();
                    dl.add_text([vx, text_y], apply_alpha(theme.on_surface_variant), value_text);
                }

                let bar_rect = Rect::new(
                    rect.x + pad_x,
                    (top_y + row_h + bar_gap).round(),
                    (rect.w - pad_x * 2.0).max(0.0),
                    bar_h,
                );
                ui_hud::draw_hud_progress_bar(ui, bar_rect, smooth_p, bar_color);
            },
        )
    }
}
