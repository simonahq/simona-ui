use crate::backend::animation::{AnimValue, lerp_color};
use crate::backend::settings::ButtonSetting;
use crate::style::icons::{self, IconKind};
use crate::style::metrics::UiMetrics;
use crate::wrapper::element::{Element, Widget};
use imgui::{MouseButton, StyleColor, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentAlign {
    Start,
    Center,
    End,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ButtonResponse {
    pub clicked: bool,
    pub right_clicked: bool,
    pub hovered: bool,
}

/// Unified animated button specification shared across `ButtonSetting`, `Navigation`,
/// `BindWindow`, `BurgerWindow`, and `TitlebarController`.
#[derive(Debug, Clone, Copy)]
pub struct ButtonSpec<'a> {
    pub id: &'a str,
    pub label: Option<&'a str>,
    pub icon: Option<IconKind>,
    pub custom_icon: Option<icons::CustomIconFn>,
    pub size: [f32; 2],
    pub align: ContentAlign,
    pub selected: bool,
    pub accent: Option<[f32; 4]>,
    pub fill_idle: bool,
    pub filled_primary: bool,
    pub rounding_selected: bool,
}

impl<'a> ButtonSpec<'a> {
    pub const fn new(id: &'a str, size: [f32; 2]) -> Self {
        Self {
            id,
            label: None,
            icon: None,
            custom_icon: None,
            size,
            align: ContentAlign::Center,
            selected: false,
            accent: None,
            fill_idle: true,
            filled_primary: false,
            rounding_selected: false,
        }
    }
}

/// Renders an animated button without heap allocations.
pub fn draw_button(
    ui: &Ui,
    spec: ButtonSpec<'_>,
    hover_anim: &mut AnimValue,
    select_anim: Option<&mut AnimValue>,
) -> ButtonResponse {
    let m = UiMetrics::default();
    let [w, h] = spec.size;
    let pos = ui.cursor_screen_pos();
    let clicked = ui.invisible_button(spec.id, [w, h]);
    let hovered = ui.is_item_hovered();
    let pressed = ui.is_item_active();
    let right_clicked = hovered && ui.is_mouse_clicked(MouseButton::Right);

    let dt = ui.io().delta_time;
    hover_anim.set_target(if hovered { 1.0 } else { 0.0 });
    let h_t = hover_anim.update(dt);
    let s_t = match select_anim {
        Some(anim) => {
            anim.set_target(if spec.selected { 1.0 } else { 0.0 });
            anim.update(dt)
        }
        None => {
            if spec.selected {
                1.0
            } else {
                0.0
            }
        }
    };

    let accent = spec.accent.unwrap_or_else(|| ui.style_color(StyleColor::CheckMark));
    let accent_soft = match spec.accent {
        Some(c) => [c[0], c[1], c[2], 0.18],
        None => ui.style_color(StyleColor::Header),
    };
    let text_col = ui.style_color(StyleColor::Text);
    let (bg, fg) = if spec.filled_primary {
        let theme = crate::style::colors::active_theme();
        let primary = spec.accent.unwrap_or(theme.primary);
        let on_primary = theme.on_primary;
        let state_alpha = if pressed {
            0.12
        } else {
            0.08 * h_t
        };
        let bg = lerp_color(primary, on_primary, state_alpha);
        (bg, on_primary)
    } else {
        let idle_bg = if spec.fill_idle {
            ui.style_color(StyleColor::Button)
        } else {
            [0.0, 0.0, 0.0, 0.0]
        };
        let hover_bg = if spec.fill_idle {
            ui.style_color(StyleColor::ButtonHovered)
        } else {
            // M3 state layer for ghost buttons: on_surface at 8% alpha.
            [text_col[0], text_col[1], text_col[2], 0.08]
        };
        let mut bg = lerp_color(lerp_color(idle_bg, hover_bg, h_t), accent_soft, s_t);
        if pressed {
            let press_tint = if spec.fill_idle {
                accent
            } else {
                // M3 pressed state layer: on_surface at 12% alpha.
                [text_col[0], text_col[1], text_col[2], 0.12]
            };
            bg = lerp_color(bg, press_tint, if spec.fill_idle { 0.16 } else { 0.5 });
        }

        let muted_col = spec.accent.unwrap_or_else(|| ui.style_color(StyleColor::TextDisabled));
        let base_fg = if spec.fill_idle { text_col } else { muted_col };
        let fg = lerp_color(lerp_color(base_fg, text_col, h_t), accent, s_t);
        (bg, fg)
    };

    let bg = crate::style::colors::apply_alpha(bg);
    let fg = crate::style::colors::apply_alpha(fg);

    let base_r = m.rounding_for(h, false);
    let sel_r = m.rounding_for(h, spec.rounding_selected);
    let rounding = base_r + (sel_r - base_r) * s_t;

    let dl = ui.get_window_draw_list();
    if bg[3] > 0.01 {
        dl.add_rect(pos, [pos[0] + w, pos[1] + h], bg)
            .rounding(rounding)
            .filled(true)
            .build();
    }

    let icon_s = (h * 0.44).clamp(12.0 * m.scale, 18.0 * m.scale);
    let text_size = spec.label.map_or([0.0, 0.0], |t| ui.calc_text_size(t));
    let has_icon = spec.icon.is_some() || spec.custom_icon.is_some();
    let has_text = spec.label.is_some_and(|t| !t.is_empty());
    let gap = if has_icon && has_text { m.padding() * 1.1 } else { 0.0 };
    let content_w = (if has_icon { icon_s } else { 0.0 }) + gap + text_size[0];
    let pad = h * m.content_padding_factor * 1.4;

    let content_x = match spec.align {
        ContentAlign::Start => pos[0] + pad,
        ContentAlign::Center => pos[0] + (w - content_w) * 0.5,
        ContentAlign::End => pos[0] + w - pad - content_w,
    };

    if let Some(label) = spec.label {
        if !label.is_empty() {
            let tx = content_x + if has_icon { icon_s + gap } else { 0.0 };
            let ty = pos[1] + (h - text_size[1]) * 0.5;
            dl.add_text([tx, ty], fg, label);
        }
    }
    drop(dl);

    if let Some(kind) = spec.icon {
        icons::draw_icon(
            ui,
            kind,
            [content_x, pos[1] + (h - icon_s) * 0.5],
            icon_s,
            fg,
        );
    } else if let Some(draw_fn) = spec.custom_icon {
        icons::draw_icon_source(
            ui,
            icons::IconSource::Custom(draw_fn),
            [content_x, pos[1] + (h - icon_s) * 0.5],
            icon_s,
            fg,
        );
    }

    ButtonResponse {
        clicked,
        right_clicked,
        hovered,
    }
}

pub fn draw(ui: &Ui, setting: &mut ButtonSetting) -> bool {
    let m = UiMetrics::default();
    let _id = ui.push_id_int(setting.element.id.0 as i32);
    let text_size = ui.calc_text_size(&setting.label);
    let w = if setting.element.width > 0.0 {
        setting.element.width
    } else {
        text_size[0] + m.padding() * 3.0
    };
    let h = if setting.element.height > 0.0 {
        setting.element.height
    } else {
        m.row_h()
    };

    let mut spec = ButtonSpec::new("##btn", [w, h]);
    spec.label = Some(&setting.label);
    let resp = draw_button(ui, spec, &mut setting.hover_anim, None);

    if resp.clicked {
        if let Some(action) = &mut setting.on_click {
            action();
        }
    }
    resp.clicked
}

impl Widget for ButtonSetting {
    fn element(&self) -> &Element {
        &self.element
    }

    fn element_mut(&mut self) -> &mut Element {
        &mut self.element
    }

    fn draw(&mut self, ui: &Ui) {
        draw(ui, self);
    }
}
