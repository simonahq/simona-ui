use crate::backend::animation::{AnimValue, lerp_color};
use crate::backend::bind::BindState;
use crate::style::icons::{self, IconKind};
use crate::style::metrics::UiMetrics;
use crate::style::ui_bind;
use crate::wrapper::element::{Element, Widget};
use imgui::{MouseButton, StyleColor, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardAction {
    None,
    Toggled(bool),
    OpenSettings,
    OpenBind,
}

/// Surface card for a module with dedicated bind (`Key`) and settings (`More`) buttons,
/// optional subtitle, and configurable hot-clicks (RMB / MMB).
pub struct ModuleCard {
    pub element: Element,
    pub title: String,
    pub subtitle: Option<String>,
    pub enabled: bool,
    pub has_settings: bool,
    pub allow_rmb_settings: bool,
    pub allow_mmb_bind: bool,
    pub bind: BindState,
    pub hover_anim: AnimValue,
    pub toggle_anim: AnimValue,
    pub last_action: CardAction,
}

impl ModuleCard {
    pub fn new(element: Element, title: impl Into<String>) -> Self {
        Self {
            element,
            title: title.into(),
            subtitle: None,
            enabled: false,
            has_settings: true,
            allow_rmb_settings: true,
            allow_mmb_bind: true,
            bind: BindState::default(),
            hover_anim: AnimValue::fast(0.0),
            toggle_anim: AnimValue::smooth(0.0),
            last_action: CardAction::None,
        }
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        let s = subtitle.into();
        self.subtitle = if s.is_empty() { None } else { Some(s) };
        self
    }

    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self.toggle_anim.snap(if enabled { 1.0 } else { 0.0 });
        self
    }

    pub fn with_settings(mut self, has_settings: bool) -> Self {
        self.has_settings = has_settings;
        self
    }

    pub fn with_bind(mut self, bind: BindState) -> Self {
        self.bind = bind;
        self
    }
}

struct CardLayout {
    start_local: [f32; 2],
    pos: [f32; 2],
    max: [f32; 2],
    width: f32,
    height: f32,
    pad_x: f32,
    pill_pos: [f32; 2],
    pill_w: f32,
    icon_s: f32,
    bind_local_x: f32,
    settings_local_x: Option<f32>,
    icon_local_y: f32,
}

fn draw_card_surface(ui: &Ui, m: &UiMetrics, layout: &CardLayout, h_t: f32, on_t: f32) {
    let base_bg = ui.style_color(StyleColor::FrameBg);
    let hover_bg = ui.style_color(StyleColor::FrameBgHovered);
    let accent = ui.style_color(StyleColor::CheckMark);

    let tinted_on = lerp_color(base_bg, accent, 0.07);
    let state_bg = lerp_color(base_bg, tinted_on, on_t);
    let bg = crate::style::colors::apply_alpha(lerp_color(state_bg, hover_bg, h_t * 0.6));

    ui.get_window_draw_list()
        .add_rect(layout.pos, layout.max, bg)
        .rounding(m.rounding_for(layout.height, false))
        .filled(true)
        .build();
}

impl ModuleCard {
    fn compute_layout(&self, ui: &Ui, m: &UiMetrics) -> CardLayout {
        let width = if self.element.width > 0.0 {
            self.element.width
        } else {
            ui.content_region_avail()[0].max(180.0 * m.scale)
        };
        let default_h = if self.subtitle.is_some() {
            m.card_height_with_sub
        } else {
            m.card_height_compact
        };
        let height = if self.element.height > 0.0 {
            self.element.height
        } else {
            default_h * m.scale
        };

        let start_local = ui.cursor_pos();
        let pos = ui.cursor_screen_pos();
        let max = [pos[0] + width, pos[1] + height];
        let pad_x = m.padding() * 1.75;
        let pill_h = m.toggle_height * m.scale;
        let pill_w = pill_h * m.toggle_aspect;
        let pill_pos = [max[0] - pill_w - pad_x, pos[1] + (height - pill_h) * 0.5];

        let icon_s = m.icon_btn_size * m.scale;
        let icon_gap = m.half_padding() * 1.5;
        let mut trailing_local_x = start_local[0] + width - pad_x - pill_w - m.padding();

        let settings_local_x = if self.has_settings {
            trailing_local_x -= icon_s;
            let x = trailing_local_x;
            trailing_local_x -= icon_gap;
            Some(x)
        } else {
            None
        };
        let bind_local_x = trailing_local_x - icon_s;
        let icon_local_y = start_local[1] + (height - icon_s) * 0.5;

        CardLayout {
            start_local,
            pos,
            max,
            width,
            height,
            pad_x,
            pill_pos,
            pill_w,
            icon_s,
            bind_local_x,
            settings_local_x,
            icon_local_y,
        }
    }

    fn draw_card_text(&self, ui: &Ui, layout: &CardLayout, on_t: f32) {
        let accent = ui.style_color(StyleColor::CheckMark);
        let text_col = ui.style_color(StyleColor::Text);
        let muted_col = ui.style_color(StyleColor::TextDisabled);
        let text_x = layout.pos[0] + layout.pad_x;
        let line_h = ui.text_line_height();
        let title_col = crate::style::colors::apply_alpha(lerp_color(text_col, accent, on_t * 0.25));
        let muted_a = crate::style::colors::apply_alpha(muted_col);

        let dl = ui.get_window_draw_list();
        match &self.subtitle {
            None => {
                dl.add_text(
                    [text_x, layout.pos[1] + (layout.height - line_h) * 0.5],
                    title_col,
                    &self.title,
                );
            }
            Some(sub) => {
                let gap = layout.height * 0.06;
                let total_h = line_h * 2.0 + gap;
                let top_y = layout.pos[1] + (layout.height - total_h) * 0.5;
                dl.add_text([text_x, top_y], title_col, &self.title);
                dl.add_text([text_x, top_y + line_h + gap], muted_a, sub);
            }
        }
    }

    fn draw_card_controls(
        &mut self,
        ui: &Ui,
        m: &UiMetrics,
        layout: &CardLayout,
        on_t: f32,
    ) -> bool {
        crate::style::ui_boolean::draw_toggle_pill(ui, layout.pill_pos, on_t);

        ui.set_cursor_pos([layout.bind_local_x, layout.icon_local_y]);
        ui_bind::draw_bind_icon_trigger(ui, self.element.id.0, &self.title, &mut self.bind);

        let Some(sx) = layout.settings_local_x else {
            return false;
        };
        ui.set_cursor_pos([sx, layout.icon_local_y]);
        let spos = ui.cursor_screen_pos();
        let s_clicked = ui.invisible_button("##card_cfg", [layout.icon_s, layout.icon_s]);
        let s_hov = ui.is_item_hovered();
        if s_hov {
            let hover_bg = ui.style_color(StyleColor::FrameBgHovered);
            ui.get_window_draw_list()
                .add_rect(
                    spos,
                    [spos[0] + layout.icon_s, spos[1] + layout.icon_s],
                    crate::style::colors::apply_alpha(hover_bg),
                )
                .rounding(m.rounding_for(layout.icon_s, false))
                .filled(true)
                .build();
        }
        let pad = layout.icon_s * 0.20;
        let icon_col = if s_hov {
            ui.style_color(StyleColor::Text)
        } else {
            ui.style_color(StyleColor::TextDisabled)
        };
        icons::draw_icon(
            ui,
            IconKind::More,
            [spos[0] + pad, spos[1] + pad],
            layout.icon_s - pad * 2.0,
            icon_col,
        );
        s_clicked
    }

    pub fn draw_card(&mut self, ui: &Ui) -> CardAction {
        let m = UiMetrics::default();
        let mut action = CardAction::None;

        if self.bind.poll(ui) {
            self.enabled = self.bind.active;
            action = CardAction::Toggled(self.enabled);
        }

        let layout = self.compute_layout(ui, &m);

        // Non-overlapping hit zones: body and toggle pill toggle state; Key and More own separate buttons.
        let _card_id = ui.push_id_usize(self.element.id.0 as usize);
        let left_hit_w = (layout.bind_local_x - layout.start_local[0] - m.half_padding()).max(20.0);
        let clicked_left_body = ui.invisible_button("##card_l", [left_hit_w, layout.height]);
        let hov_body = ui.is_item_hovered();

        ui.set_cursor_pos([
            layout.start_local[0] + layout.width - layout.pad_x - layout.pill_w,
            layout.start_local[1],
        ]);
        let clicked_toggle =
            ui.invisible_button("##card_t", [layout.pill_w + layout.pad_x, layout.height]);
        let hov_toggle = ui.is_item_hovered();

        let hovered = hov_body || hov_toggle;
        let dt = ui.io().delta_time;
        self.hover_anim.set_target(if hovered { 1.0 } else { 0.0 });
        self.toggle_anim
            .set_target(if self.enabled { 1.0 } else { 0.0 });
        let h_t = self.hover_anim.update(dt);
        let on_t = self.toggle_anim.update(dt);

        if clicked_left_body || clicked_toggle {
            self.enabled = !self.enabled;
            action = CardAction::Toggled(self.enabled);
        } else if hovered && self.allow_rmb_settings && ui.is_mouse_clicked(MouseButton::Right) && self.has_settings {
            action = CardAction::OpenSettings;
        } else if hovered && self.allow_mmb_bind && ui.is_mouse_clicked(MouseButton::Middle) {
            action = CardAction::OpenBind;
        }

        draw_card_surface(ui, &m, &layout, h_t, on_t);
        self.draw_card_text(ui, &layout, on_t);
        if self.draw_card_controls(ui, &m, &layout, on_t) {
            action = CardAction::OpenSettings;
        }

        ui.set_cursor_pos([
            layout.start_local[0],
            layout.start_local[1] + layout.height + m.row_gap * m.scale,
        ]);
        self.last_action = action;
        action
    }
}

impl Widget for ModuleCard {
    fn element(&self) -> &Element {
        &self.element
    }

    fn element_mut(&mut self) -> &mut Element {
        &mut self.element
    }

    fn draw(&mut self, ui: &Ui) {
        self.draw_card(ui);
    }
}
