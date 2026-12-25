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

    pub fn draw_card(&mut self, ui: &Ui) -> CardAction {
        let m = UiMetrics::default();
        let mut action = CardAction::None;

        if self.bind.poll(ui) {
            self.enabled = self.bind.active;
            action = CardAction::Toggled(self.enabled);
        }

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
        let pill_x = max[0] - pill_w - pad_x;
        let pill_y = pos[1] + (height - pill_h) * 0.5;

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

        // Non-overlapping hit zones: body + toggle pill trigger toggle; Key and More use separate invisible_button calls.
        let _card_id = ui.push_id_usize(self.element.id.0 as usize);
        let left_hit_w = (bind_local_x - start_local[0] - m.half_padding()).max(20.0);
        let clicked_left_body = ui.invisible_button("##card_l", [left_hit_w, height]);
        let hov_body = ui.is_item_hovered();

        ui.set_cursor_pos([start_local[0] + width - pad_x - pill_w, start_local[1]]);
        let clicked_toggle = ui.invisible_button("##card_t", [pill_w + pad_x, height]);
        let hov_toggle = ui.is_item_hovered();

        let hovered = hov_body || hov_toggle;
        let clicked_left = clicked_left_body || clicked_toggle;
        let clicked_right = hovered && self.allow_rmb_settings && ui.is_mouse_clicked(MouseButton::Right);
        let clicked_middle = hovered && self.allow_mmb_bind && ui.is_mouse_clicked(MouseButton::Middle);

        let dt = ui.io().delta_time;
        self.hover_anim.set_target(if hovered { 1.0 } else { 0.0 });
        self.toggle_anim
            .set_target(if self.enabled { 1.0 } else { 0.0 });
        let h_t = self.hover_anim.update(dt);
        let on_t = self.toggle_anim.update(dt);

        if clicked_left {
            self.enabled = !self.enabled;
            action = CardAction::Toggled(self.enabled);
        } else if clicked_right && self.has_settings {
            action = CardAction::OpenSettings;
        } else if clicked_middle {
            action = CardAction::OpenBind;
        }

        let base_bg = ui.style_color(StyleColor::FrameBg);
        let hover_bg = ui.style_color(StyleColor::FrameBgHovered);
        let accent = ui.style_color(StyleColor::CheckMark);
        let text_col = ui.style_color(StyleColor::Text);
        let muted_col = ui.style_color(StyleColor::TextDisabled);

        let tinted_on = lerp_color(base_bg, accent, 0.07);
        let state_bg = lerp_color(base_bg, tinted_on, on_t);
        let bg = crate::style::colors::apply_alpha(lerp_color(state_bg, hover_bg, h_t * 0.6));
        let card_r = m.rounding_for(height, false);

        let dl = ui.get_window_draw_list();
        dl.add_rect(pos, max, bg)
            .rounding(card_r)
            .filled(true)
            .build();

        let text_x = pos[0] + pad_x;
        let line_h = ui.text_line_height();
        let title_col = crate::style::colors::apply_alpha(lerp_color(text_col, accent, on_t * 0.25));
        let muted_a = crate::style::colors::apply_alpha(muted_col);

        match &self.subtitle {
            None => {
                dl.add_text(
                    [text_x, pos[1] + (height - line_h) * 0.5],
                    title_col,
                    &self.title,
                );
            }
            Some(sub) => {
                let gap = height * 0.06;
                let total_h = line_h * 2.0 + gap;
                let top_y = pos[1] + (height - total_h) * 0.5;
                dl.add_text([text_x, top_y], title_col, &self.title);
                dl.add_text([text_x, top_y + line_h + gap], muted_a, sub);
            }
        }

        drop(dl);

        crate::style::ui_boolean::draw_toggle_pill(ui, [pill_x, pill_y], on_t);

        ui.set_cursor_pos([bind_local_x, icon_local_y]);
        ui_bind::draw_bind_icon_trigger(ui, self.element.id.0, &self.title, &mut self.bind);

        if let Some(sx) = settings_local_x {
            ui.set_cursor_pos([sx, icon_local_y]);
            let spos = ui.cursor_screen_pos();
            let s_clicked = ui.invisible_button("##card_cfg", [icon_s, icon_s]);
            let s_hov = ui.is_item_hovered();
            if s_clicked {
                action = CardAction::OpenSettings;
            }
            if s_hov {
                ui.get_window_draw_list()
                    .add_rect(
                        spos,
                        [spos[0] + icon_s, spos[1] + icon_s],
                        crate::style::colors::apply_alpha(hover_bg),
                    )
                    .rounding(m.rounding_for(icon_s, false))
                    .filled(true)
                    .build();
            }
            let pad = icon_s * 0.20;
            icons::draw_icon(
                ui,
                IconKind::More,
                [spos[0] + pad, spos[1] + pad],
                icon_s - pad * 2.0,
                if s_hov { text_col } else { muted_col },
            );
        }

        ui.set_cursor_pos([start_local[0], start_local[1] + height + m.row_gap * m.scale]);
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
