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
        let pad_x = m.padding() * 1.2;
        let pad_y = m.half_padding() * 1.4;
        let text_sz = ui.calc_text_size(&self.text);
        let tip_w = text_sz[0] + pad_x * 2.0;
        let tip_h = text_sz[1] + pad_y * 2.0;
        let viewport = crate::wrapper::layout::Rect::from_viewport(ui);
        let tip_rect = crate::wrapper::layout::Rect::new(
            mp[0] + 12.0 * m.scale,
            mp[1] + 14.0 * m.scale,
            tip_w,
            tip_h,
        )
        .clamp_inside(viewport);

        let _alpha = ui.push_style_var(StyleVar::Alpha(alpha));
        let _ra = crate::style::colors::push_render_alpha(alpha);
        let _pad = ui.push_style_var(StyleVar::WindowPadding([pad_x, pad_y]));
        let _bg = ui.push_style_color(StyleColor::WindowBg, ui.style_color(StyleColor::PopupBg));

        let mut id_buf = [0u8; 40];
        let win_id = {
            use std::io::Write;
            let mut cursor = std::io::Cursor::new(&mut id_buf[..]);
            let _ = write!(cursor, "##simona_tip_{id_salt}");
            let len = cursor.position() as usize;
            std::str::from_utf8(&id_buf[..len]).unwrap_or("##simona_tip")
        };

        ui.window(win_id)
            .position(tip_rect.min(), Condition::Always)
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
