use crate::backend::settings::TextFieldSetting;
use crate::style::metrics::UiMetrics;
use crate::wrapper::element::{Element, Widget};
use imgui::Ui;

/// Single-row text input with label on the left and field on the right.
pub fn draw(ui: &Ui, setting: &mut TextFieldSetting) -> bool {
    let m = UiMetrics::default();
    let row_h = m.row_h();
    let start = ui.cursor_pos();
    let text_h = ui.text_line_height();

    ui.set_cursor_pos([start[0], start[1] + (row_h - text_h) * 0.5]);
    ui.text(&setting.label);

    let avail = ui.window_content_region_max()[0] - start[0];
    let control_w = (avail * 0.55).clamp(140.0 * m.scale, 220.0 * m.scale);
    let right_x = ui.window_content_region_max()[0] - control_w;
    ui.set_cursor_pos([right_x, start[1]]);

    let _id = ui.push_id_int(setting.element.id.0 as i32);
    let _w = ui.push_item_width(control_w);
    let changed = ui.input_text("##tf", &mut setting.value).build();

    ui.set_cursor_pos([start[0], start[1] + row_h]);
    ui.dummy([0.0, 0.0]);
    changed
}

impl Widget for TextFieldSetting {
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

/// Color tokens for a multiline code editor with a line-number gutter.
#[derive(Debug, Clone, Copy)]
pub struct CodeEditorStyle {
    pub editor_bg: [f32; 4],
    pub gutter_bg: [f32; 4],
    pub border: [f32; 4],
    pub text: [f32; 4],
    pub line_number: [f32; 4],
}

impl CodeEditorStyle {
    pub fn from_theme(theme: &crate::style::colors::SimonaTheme) -> Self {
        Self {
            editor_bg: theme.editor_bg,
            gutter_bg: theme.gutter_bg,
            border: theme.border_subtle,
            text: theme.text_primary,
            line_number: theme.text_muted,
        }
    }
}
