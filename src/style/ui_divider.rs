use crate::style::metrics::UiMetrics;
use crate::wrapper::element::{Element, Widget};
use imgui::{StyleColor, Ui};

/// Horizontal separator line with symmetric vertical padding.
pub fn draw(ui: &Ui) {
    let m = UiMetrics::default();
    let pad = m.padding();
    let avail_w = ui.content_region_avail()[0].max(1.0);
    let pos = ui.cursor_screen_pos();
    let y = pos[1] + pad * 0.5;
    let col = crate::style::colors::apply_alpha(ui.style_color(StyleColor::Border));

    ui.get_window_draw_list()
        .add_line([pos[0], y], [pos[0] + avail_w, y], col)
        .thickness(1.0)
        .build();
    ui.dummy([avail_w, pad]);
}

/// Widget wrapper around `draw` for use inside `Board` or `SettingsWindow`.
pub struct Divider {
    pub element: Element,
}

impl Divider {
    pub const fn new(element: Element) -> Self {
        Self { element }
    }
}

impl Widget for Divider {
    fn element(&self) -> &Element {
        &self.element
    }

    fn element_mut(&mut self) -> &mut Element {
        &mut self.element
    }

    fn draw(&mut self, ui: &Ui) {
        draw(ui);
    }
}
