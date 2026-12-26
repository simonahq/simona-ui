use crate::backend::settings::ModeSetting;
use crate::style::ui_dropdown;
use crate::wrapper::element::{Element, Widget};
use imgui::Ui;

/// Single-row mode selector backed by `ui_dropdown`.
pub fn draw(ui: &Ui, setting: &mut ModeSetting) -> bool {
    let preview = setting
        .options
        .get(setting.selected)
        .map_or("", String::as_str);
    let count = setting.options.len();
    let selected = &mut setting.selected;
    let options = &setting.options;

    ui_dropdown::draw_dropdown(
        ui,
        setting.element.id.0,
        &setting.label,
        preview,
        0.48,
        &mut setting.open,
        &mut setting.open_anim,
        count,
        |idx, clicked| {
            if clicked {
                *selected = idx;
            }
            (options[idx].as_str(), *selected == idx, true)
        },
    )
}

impl Widget for ModeSetting {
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
