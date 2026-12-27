//! Draggable auto-sizing HUD container for keybind lists, spectator lists, and custom panels.

use super::draw_hud_window;
use crate::backend::draggable::{DragResult, Draggable};
use crate::style::colors::{active_theme, apply_alpha};
use crate::style::icons::{self, IconKind};
use crate::style::metrics::UiMetrics;
use crate::style::shadow::ShadowStyle;
use crate::style::ui_hud;
use crate::wrapper::element::{Element, ElementId};
use crate::wrapper::layout::{Placement, Rect};
use imgui::Ui;

const DEFAULT_CONTAINER_WIDTH: f32 = 204.0;

/// Explicit per-row visual emphasis for [`HudRow`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum HudRowStyle {
    #[default]
    Normal,
    Muted,
    Accent,
    Custom([f32; 4]),
}

/// Single row rendered inside [`HudContainer::draw_rows`].
#[derive(Debug, Clone, Copy)]
pub struct HudRow<'a> {
    pub left: &'a str,
    pub right: Option<&'a str>,
    pub icon: Option<IconKind>,
    pub style: HudRowStyle,
}

impl<'a> HudRow<'a> {
    pub const fn new(left: &'a str) -> Self {
        Self {
            left,
            right: None,
            icon: None,
            style: HudRowStyle::Normal,
        }
    }

    pub const fn with_right(mut self, right: &'a str) -> Self {
        self.right = Some(right);
        self
    }

    pub const fn with_icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    pub const fn with_style(mut self, style: HudRowStyle) -> Self {
        self.style = style;
        self
    }

    pub const fn with_color(mut self, color: [f32; 4]) -> Self {
        self.style = HudRowStyle::Custom(color);
        self
    }
}

/// Reusable draggable HUD list/content container with header, divider, and auto-height.
pub struct HudContainer {
    pub draggable: Draggable,
    pub title: String,
    pub icon: Option<IconKind>,
    /// Minimum container width in logical pixels (scaled by `UiMetrics::scale`).
    pub min_width: f32,
    pub shadow: ShadowStyle,
    pub rounding: Option<f32>,
    last_custom_body_h: f32,
}

impl HudContainer {
    pub fn new(id: ElementId, title: impl Into<String>, x: f32, y: f32) -> Self {
        Self {
            draggable: Draggable::new(Element::new(id, x, y, DEFAULT_CONTAINER_WIDTH, 0.0)),
            title: title.into(),
            icon: None,
            min_width: DEFAULT_CONTAINER_WIDTH,
            shadow: ShadowStyle::popup(),
            rounding: None,
            last_custom_body_h: 0.0,
        }
    }

    pub fn from_placement(id: ElementId, title: impl Into<String>, placement: Placement) -> Self {
        let scale = UiMetrics::default().scale.max(0.5);
        let d = Draggable::from_placement(id, placement);
        let min_w = (d.element.width / scale).max(DEFAULT_CONTAINER_WIDTH);
        Self {
            draggable: d,
            title: title.into(),
            icon: None,
            min_width: min_w,
            shadow: ShadowStyle::popup(),
            rounding: None,
            last_custom_body_h: 0.0,
        }
    }

    pub const fn with_icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    pub const fn with_min_width(mut self, min_width: f32) -> Self {
        self.min_width = min_width;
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

    /// Renders a titled HUD container with auto-sized rows (`HudRow`).
    pub fn draw_rows(&mut self, ui: &Ui, rows: &[HudRow<'_>]) -> DragResult {
        let m = UiMetrics::default();
        let theme = active_theme();
        let pad_x = (m.padding() * 1.55).round();
        let pad_y = (m.padding() * 1.05).round();
        let line_h = ui.text_line_height();
        let icon_s = (line_h * 0.95).round();
        let icon_gap = (m.padding() * 0.8).round();
        let row_gap = (m.padding() * 1.0).round();
        let col_gap = (m.padding() * 2.2).round();

        let title_w = ui.calc_text_size(&self.title)[0]
            + if self.icon.is_some() { icon_s + icon_gap } else { 0.0 };
        let mut content_w = title_w;
        for row in rows {
            let mut rw = ui.calc_text_size(row.left)[0];
            if row.icon.is_some() {
                rw += icon_s + icon_gap;
            }
            if let Some(right) = row.right {
                rw += col_gap + ui.calc_text_size(right)[0];
            }
            content_w = content_w.max(rw);
        }

        let header_h = (line_h.max(icon_s) + pad_y * 2.0).round();
        let body_h = if rows.is_empty() {
            0.0
        } else {
            let rows_h =
                rows.len() as f32 * line_h + rows.len().saturating_sub(1) as f32 * row_gap;
            (pad_y * 2.0 + rows_h).round()
        };
        let w = (content_w + pad_x * 2.0).max(self.min_width * m.scale).round();
        let h = header_h + body_h;

        let title = &self.title;
        let header_icon = self.icon;
        draw_hud_window(
            ui,
            "##simona_hc_",
            &mut self.draggable,
            [w, h],
            self.rounding,
            self.shadow,
            |ui, rect| {
                draw_header(ui, title, header_icon, rect, header_h, pad_x, icon_s, icon_gap);

                if !rows.is_empty() {
                    ui_hud::draw_hud_divider(
                        ui,
                        rect.x + pad_x,
                        rect.x + rect.w - pad_x,
                        rect.y + header_h,
                    );
                    let mut y = rect.y + header_h + pad_y;
                    for row in rows {
                        let (left_col, right_col) = match row.style {
                            HudRowStyle::Normal => (theme.text_primary, theme.text_muted),
                            HudRowStyle::Muted => (theme.text_muted, theme.text_muted),
                            HudRowStyle::Accent => (theme.text_accent, theme.text_accent),
                            HudRowStyle::Custom(c) => (c, c),
                        };
                        let mut x = rect.x + pad_x;
                        if let Some(ico) = row.icon {
                            let iy = y + (line_h - icon_s) * 0.5;
                            icons::draw_icon(ui, ico, [x, iy], icon_s, left_col);
                            x += icon_s + icon_gap;
                        }
                        let dl = ui.get_window_draw_list();
                        dl.add_text([x.round(), y.round()], apply_alpha(left_col), row.left);
                        if let Some(right) = row.right {
                            let rw = ui.calc_text_size(right)[0];
                            let rx = (rect.x + rect.w - pad_x - rw).round();
                            dl.add_text([rx, y.round()], apply_alpha(right_col), right);
                        }
                        y += line_h + row_gap;
                    }
                }
            },
        )
    }

    /// Renders a titled HUD container with arbitrary caller-provided content inside `body`.
    pub fn draw_with(&mut self, ui: &Ui, body: impl FnOnce(&Ui)) -> DragResult {
        let m = UiMetrics::default();
        let pad_x = (m.padding() * 1.55).round();
        let pad_y = (m.padding() * 1.05).round();
        let line_h = ui.text_line_height();
        let icon_s = (line_h * 0.95).round();
        let icon_gap = (m.padding() * 0.8).round();
        let header_h = (line_h.max(icon_s) + pad_y * 2.0).round();

        let title_w = ui.calc_text_size(&self.title)[0]
            + if self.icon.is_some() { icon_s + icon_gap } else { 0.0 };
        let w = (title_w + pad_x * 2.0).max(self.min_width * m.scale).round();
        let body_h = self.last_custom_body_h.max(line_h + pad_y * 2.0);
        let h = (header_h + body_h).round();

        let title = &self.title;
        let header_icon = self.icon;
        let mut measured_body_h = self.last_custom_body_h;

        let drag_res = draw_hud_window(
            ui,
            "##simona_hcc_",
            &mut self.draggable,
            [w, h],
            self.rounding,
            self.shadow,
            |ui, rect| {
                draw_header(ui, title, header_icon, rect, header_h, pad_x, icon_s, icon_gap);
                ui_hud::draw_hud_divider(
                    ui,
                    rect.x + pad_x,
                    rect.x + rect.w - pad_x,
                    rect.y + header_h,
                );

                ui.set_cursor_pos([pad_x, header_h + pad_y]);
                let group = ui.begin_group();
                body(ui);
                group.end();
                // Measure actual rendered group bounds to avoid trailing ImGui ItemSpacing.y.
                let group_bottom_local = ui.item_rect_max()[1] - ui.window_pos()[1];
                measured_body_h =
                    (group_bottom_local - header_h + pad_y).max(line_h + pad_y * 2.0);
            },
        );

        self.last_custom_body_h = measured_body_h;
        drag_res
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_header(
    ui: &Ui,
    title: &str,
    icon: Option<IconKind>,
    rect: Rect,
    header_h: f32,
    pad_x: f32,
    icon_s: f32,
    icon_gap: f32,
) {
    let theme = active_theme();
    let mut x = rect.x + pad_x;
    if let Some(ico) = icon {
        let iy = rect.y + (header_h - icon_s) * 0.5;
        icons::draw_icon(ui, ico, [x, iy], icon_s, theme.primary);
        x += icon_s + icon_gap;
    }
    let ty = (rect.y + (header_h - ui.text_line_height()) * 0.5).round();
    let dl = ui.get_window_draw_list();
    dl.add_text([x.round(), ty], apply_alpha(theme.on_surface), title);
}
