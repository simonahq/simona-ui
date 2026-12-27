//! Draggable HUD watermark pill with optional icon and delimiter-separated segments.

use super::draw_hud_window;
use crate::backend::draggable::{DragResult, Draggable};
use crate::style::colors::{active_theme, apply_alpha};
use crate::style::icons::{self, IconKind};
use crate::style::metrics::UiMetrics;
use crate::style::shadow::ShadowStyle;
use crate::wrapper::element::{Element, ElementId};
use crate::wrapper::layout::Placement;
use imgui::Ui;

/// Leading icon source for [`Watermark`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WatermarkIcon {
    #[default]
    Brand,
    Icon(IconKind),
    None,
}

/// Compact horizontal HUD watermark bar built over [`Draggable`].
pub struct Watermark {
    pub draggable: Draggable,
    pub icon: WatermarkIcon,
    pub separator: &'static str,
    pub shadow: ShadowStyle,
    /// Optional corner radius override (before UI scale). Defaults to theme radius.
    pub rounding: Option<f32>,
}

impl Watermark {
    pub fn new(id: ElementId, x: f32, y: f32) -> Self {
        Self {
            draggable: Draggable::new(Element::new(id, x, y, 0.0, 0.0)),
            icon: WatermarkIcon::Brand,
            separator: "   |   ",
            shadow: ShadowStyle::popup(),
            rounding: None,
        }
    }

    pub fn from_placement(id: ElementId, placement: Placement) -> Self {
        Self {
            draggable: Draggable::from_placement(id, placement),
            icon: WatermarkIcon::Brand,
            separator: "   |   ",
            shadow: ShadowStyle::popup(),
            rounding: None,
        }
    }

    pub const fn with_icon(mut self, icon: WatermarkIcon) -> Self {
        self.icon = icon;
        self
    }

    pub const fn with_separator(mut self, separator: &'static str) -> Self {
        self.separator = separator;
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

    /// Renders the watermark bar with `segments` and updates its draggable position.
    pub fn draw(&mut self, ui: &Ui, segments: &[&str]) -> DragResult {
        let m = UiMetrics::default();
        let theme = active_theme();
        let pad_x = (m.padding() * 1.5).round();
        let pad_y = (m.padding() * 1.05).round();
        let line_h = ui.text_line_height();
        let icon_s = (line_h * 1.15).round();
        let icon_gap = (m.padding() * 1.05).round();
        let sep_w = if segments.len() > 1 {
            ui.calc_text_size(self.separator)[0]
        } else {
            0.0
        };

        let has_icon = self.icon != WatermarkIcon::None;
        let mut content_w = if has_icon {
            icon_s + if segments.is_empty() { 0.0 } else { icon_gap }
        } else {
            0.0
        };
        for (i, seg) in segments.iter().enumerate() {
            if i > 0 {
                content_w += sep_w;
            }
            content_w += ui.calc_text_size(seg)[0];
        }

        let w = (content_w + pad_x * 2.0).round();
        let h = (line_h.max(icon_s) + pad_y * 2.0).round();
        let icon = self.icon;
        let separator = self.separator;

        draw_hud_window(
            ui,
            "##simona_wm_",
            &mut self.draggable,
            [w, h],
            self.rounding,
            self.shadow,
            |ui, rect| {
                let mut cur_x = rect.x + pad_x;
                match icon {
                    WatermarkIcon::Brand => {
                        let iy = rect.y + (rect.h - icon_s) * 0.5;
                        icons::draw_atlas_mark(ui, [cur_x, iy], icon_s, theme.primary);
                        cur_x += icon_s + icon_gap;
                    }
                    WatermarkIcon::Icon(kind) => {
                        let iy = rect.y + (rect.h - icon_s) * 0.5;
                        icons::draw_icon(ui, kind, [cur_x, iy], icon_s, theme.primary);
                        cur_x += icon_s + icon_gap;
                    }
                    WatermarkIcon::None => {}
                }

                let text_y = (rect.y + (rect.h - line_h) * 0.5).round();
                let dl = ui.get_window_draw_list();
                for (i, seg) in segments.iter().enumerate() {
                    if i > 0 {
                        dl.add_text(
                            [cur_x.round(), text_y],
                            apply_alpha(theme.text_muted),
                            separator,
                        );
                        cur_x += sep_w;
                    }
                    let col = if i == 0 {
                        apply_alpha(theme.text_primary)
                    } else {
                        apply_alpha(theme.text_muted)
                    };
                    dl.add_text([cur_x.round(), text_y], col, seg);
                    cur_x += ui.calc_text_size(seg)[0];
                }
            },
        )
    }
}
