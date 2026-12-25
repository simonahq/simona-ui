use crate::backend::animation::{AnimValue, AnimationPresets};
use crate::style::metrics::UiMetrics;
use imgui::{Condition, StyleColor, StyleVar, Ui, WindowFlags};

/// Optional animated hover tooltip; disabled by default on buttons and attached explicitly.
pub struct HoverTooltip {
    pub text: String,
    pub anim: AnimValue,
}

impl HoverTooltip {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            anim: AnimValue::with_preset(0.0, AnimationPresets::FAST),
        }
    }

    /// Must be called immediately after the target widget (uses `ui.is_item_hovered()`).
    pub fn draw_for_last_item(&mut self, ui: &Ui, id_salt: u64) {
        let hovered = ui.is_item_hovered();
        self.anim.run(
            if hovered { 1.0 } else { 0.0 },
            if hovered {
                AnimationPresets::FAST
            } else {
                AnimationPresets::EXIT
            },
        );
        let alpha = self.anim.update(ui.io().delta_time);
        if alpha <= 0.02 || self.text.is_empty() {
            return;
        }

        let m = UiMetrics::default();
        let mp = ui.io().mouse_pos;
        let _alpha = ui.push_style_var(StyleVar::Alpha(alpha));
        let _ra = crate::style::colors::push_render_alpha(alpha);
        let _pad = ui.push_style_var(StyleVar::WindowPadding([
            m.padding() * 1.2,
            m.half_padding() * 1.4,
        ]));
        let _bg = ui.push_style_color(StyleColor::WindowBg, ui.style_color(StyleColor::PopupBg));

        ui.window(format!("##simona_tip_{id_salt}"))
            .position([mp[0] + 12.0 * m.scale, mp[1] + 14.0 * m.scale], Condition::Always)
            .flags(
                WindowFlags::NO_TITLE_BAR
                    | WindowFlags::NO_RESIZE
                    | WindowFlags::NO_MOVE
                    | WindowFlags::NO_COLLAPSE
                    | WindowFlags::NO_INPUTS
                    | WindowFlags::ALWAYS_AUTO_RESIZE
                    | WindowFlags::NO_SAVED_SETTINGS
                    | WindowFlags::NO_FOCUS_ON_APPEARING,
            )
            .build(|| {
                ui.text(&self.text);
            });
    }
}
