use imgui::{StyleColor, StyleVar, Ui, WindowFlags};

use crate::backend::animation::{AnimValue, lerp_color};
use crate::style::colors::{apply_alpha, push_render_alpha};
use crate::style::icons::{self, IconKind};
use crate::style::metrics::UiMetrics;
use crate::style::ui_button::{self, ButtonSpec, ContentAlign};

/// Action button rendered on the right side of a collapsible section header.
#[derive(Debug, Clone, Copy)]
pub struct SectionAction {
    pub id: u64,
    pub icon: IconKind,
}

/// Result of `CollapsibleSection::draw`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CollapsibleResult {
    /// True if the header was clicked to collapse or expand the section this frame.
    pub toggled: bool,
    /// ID of the clicked header action button, if any.
    pub clicked_action: Option<u64>,
}

/// Collapsible accordion section for sidebars, script lists, and grouped controls.
///
/// Renders a header with an animated chevron, optional icon, and trailing action buttons,
/// followed by an animated expandable content region.
#[derive(Debug, Clone)]
pub struct CollapsibleSection {
    pub id: u64,
    pub title: String,
    pub open: bool,
    pub icon: Option<IconKind>,
    pub indent: f32,
    anim: AnimValue,
    hover_anim: AnimValue,
    action_hovers: Vec<AnimValue>,
    content_height: f32,
}

impl CollapsibleSection {
    pub fn new(id: u64, title: impl Into<String>, open: bool) -> Self {
        Self {
            id,
            title: title.into(),
            open,
            icon: None,
            indent: 14.0,
            anim: AnimValue::smooth(if open { 1.0 } else { 0.0 }),
            hover_anim: AnimValue::fast(0.0),
            action_hovers: Vec::new(),
            content_height: 0.0,
        }
    }

    pub fn with_icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_indent(mut self, indent: f32) -> Self {
        self.indent = indent;
        self
    }

    /// Draws the header and, when `open_t > 0.01`, the animated body.
    pub fn draw<F>(&mut self, ui: &Ui, actions: &[SectionAction], body: F) -> CollapsibleResult
    where
        F: FnOnce(&Ui),
    {
        let m = UiMetrics::default();
        let mut res = CollapsibleResult::default();
        let avail_w = ui.content_region_avail()[0].max(60.0 * m.scale);
        let header_h = 28.0 * m.scale;
        let action_s = 22.0 * m.scale;
        let action_gap = 4.0 * m.scale;
        let actions_w = if actions.is_empty() {
            0.0
        } else {
            actions.len() as f32 * action_s
                + (actions.len() - 1) as f32 * action_gap
                + 4.0 * m.scale
        };

        if self.action_hovers.len() != actions.len() {
            self.action_hovers.resize_with(actions.len(), || AnimValue::fast(0.0));
        }

        let _sec_id = ui.push_id_usize(self.id as usize);
        let start_local = ui.cursor_pos();
        let header_pos = ui.cursor_screen_pos();
        let toggle_w = (avail_w - actions_w).max(32.0 * m.scale);

        let clicked = ui.invisible_button("##collapsible_hdr", [toggle_w, header_h]);
        let hovered = ui.is_item_hovered();
        if clicked {
            self.open = !self.open;
            res.toggled = true;
        }

        let dt = ui.io().delta_time;
        self.anim.set_target(if self.open { 1.0 } else { 0.0 });
        let open_t = self.anim.update(dt);
        self.hover_anim.set_target(if hovered { 1.0 } else { 0.0 });
        let h_t = self.hover_anim.update(dt);

        let text_col = ui.style_color(StyleColor::Text);
        let muted_col = ui.style_color(StyleColor::TextDisabled);
        let hover_bg = ui.style_color(StyleColor::FrameBgHovered);
        let fg_raw = lerp_color(muted_col, text_col, open_t.max(h_t));

        let dl = ui.get_window_draw_list();
        if h_t > 0.01 {
            let mut bg = hover_bg;
            bg[3] *= h_t * 0.55;
            dl.add_rect(
                header_pos,
                [header_pos[0] + avail_w, header_pos[1] + header_h],
                apply_alpha(bg),
            )
            .rounding(m.rounding_for(header_h, false))
            .filled(true)
            .build();
        }
        drop(dl);

        let mut cursor_x = header_pos[0] + m.half_padding() + 4.0 * m.scale;
        let cy = header_pos[1] + header_h * 0.5;
        icons::draw_chevron(ui, [cursor_x, cy], 10.0 * m.scale, open_t, fg_raw);
        cursor_x += 12.0 * m.scale;

        if let Some(icon) = self.icon {
            let ic_s = 13.0 * m.scale;
            icons::draw_icon(ui, icon, [cursor_x, cy - ic_s * 0.5], ic_s, fg_raw);
            cursor_x += ic_s + 6.0 * m.scale;
        }

        let text_h = ui.text_line_height();
        let dl = ui.get_window_draw_list();
        dl.add_text([cursor_x, cy - text_h * 0.5], apply_alpha(fg_raw), &self.title);
        drop(dl);

        if !actions.is_empty() {
            let act_y = start_local[1] + (header_h - action_s) * 0.5;
            let mut ax = start_local[0] + avail_w - action_s;
            for (idx, act) in actions.iter().enumerate().rev() {
                let _act_id = ui.push_id_usize(act.id as usize);
                ui.set_cursor_pos([ax, act_y]);
                let mut spec = ButtonSpec::new("##sec_act", [action_s, action_s]);
                spec.icon = Some(act.icon);
                spec.align = ContentAlign::Center;
                spec.fill_idle = false;
                if ui_button::draw_button(ui, spec, &mut self.action_hovers[idx], None).clicked {
                    res.clicked_action = Some(act.id);
                }
                ax -= action_s + action_gap;
            }
        }

        let body_top_local_y = start_local[1] + header_h + m.half_padding() * open_t;
        ui.set_cursor_pos([start_local[0], body_top_local_y]);

        if open_t > 0.01 {
            let indent_px = self.indent * m.scale;
            let cur_h = if self.content_height > 0.0 {
                (self.content_height * open_t).max(1.0)
            } else {
                1.0
            };

            let _alpha = ui.push_style_var(StyleVar::Alpha(open_t));
            let _ra = push_render_alpha(open_t);
            let _bg = ui.push_style_color(StyleColor::ChildBg, [0.0, 0.0, 0.0, 0.0]);
            let _pad = ui.push_style_var(StyleVar::WindowPadding([0.0, 0.0]));

            let mut measured = 0.0f32;
            ui.child_window("##collapsible_body")
                .size([avail_w, cur_h])
                .border(false)
                .flags(WindowFlags::NO_SCROLLBAR | WindowFlags::NO_SCROLL_WITH_MOUSE)
                .build(|| {
                    ui.set_cursor_pos([indent_px, 0.0]);
                    let y0 = ui.cursor_pos()[1];
                    ui.group(|| {
                        body(ui);
                    });
                    measured = (ui.cursor_pos()[1] - y0).max(0.0);
                });

            if measured > 0.5 {
                self.content_height = measured;
            }

            let next_y =
                body_top_local_y + self.content_height * open_t + m.half_padding() * open_t;
            ui.set_cursor_pos([start_local[0], next_y]);
        }

        res
    }
}
