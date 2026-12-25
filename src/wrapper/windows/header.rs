use crate::style::icons::{self, IconKind};
use crate::style::metrics::UiMetrics;
use crate::style::ui_divider;
use imgui::{FontId, StyleColor, Ui};

/// Default width and padding for popup windows (`SettingsWindow`, `BindWindow`).
pub const DEFAULT_POPUP_WIDTH: f32 = 276.0;
pub const POPUP_PAD_X: f32 = 14.0;
pub const POPUP_PAD_Y: f32 = 12.0;

/// Draws a window header with title, optional close button, and optional divider.
/// Returns `true` if the close button was clicked.
pub fn draw_window_header(
    ui: &Ui,
    id_salt: u64,
    title: &str,
    content_width: f32,
    title_font: Option<FontId>,
    closable: bool,
    show_divider: bool,
) -> bool {
    let m = UiMetrics::default();
    let _id = ui.push_id_int(id_salt as i32);
    let mut close_req = false;

    let start = ui.cursor_pos();
    let close_s = 22.0 * m.scale;
    let header_h = close_s;

    {
        let _f = title_font.map(|f| ui.push_font(f));
        let text_h = ui.text_line_height();
        ui.set_cursor_pos([start[0], start[1] + (header_h - text_h) * 0.5]);
        ui.text(title);
    }

    if closable {
        let right_x = start[0] + content_width - close_s;
        ui.set_cursor_pos([right_x, start[1]]);
        let cpos = ui.cursor_screen_pos();
        if ui.invisible_button("##win_x", [close_s, close_s]) {
            close_req = true;
        }
        let chov = ui.is_item_hovered();
        if chov {
            ui.get_window_draw_list()
                .add_rect(
                    cpos,
                    [cpos[0] + close_s, cpos[1] + close_s],
                    crate::style::colors::apply_alpha(ui.style_color(StyleColor::FrameBgHovered)),
                )
                .rounding(m.rounding_for(close_s, false))
                .filled(true)
                .build();
        }
        let ic = close_s * 0.52;
        icons::draw_icon(
            ui,
            IconKind::Close,
            [cpos[0] + (close_s - ic) * 0.5, cpos[1] + (close_s - ic) * 0.5],
            ic,
            if chov {
                ui.style_color(StyleColor::Text)
            } else {
                ui.style_color(StyleColor::TextDisabled)
            },
        );
    }

    ui.set_cursor_pos([start[0], start[1] + header_h + m.half_padding()]);
    if show_divider {
        ui_divider::draw(ui);
    }

    close_req
}
