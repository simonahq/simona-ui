use crate::backend::settings::MultiBoolSetting;
use crate::style::ui_dropdown;
use crate::wrapper::element::{Element, Widget};
use imgui::Ui;

/// Single-row multi-select dropdown backed by `ui_dropdown`.
pub fn draw(ui: &Ui, setting: &mut MultiBoolSetting) -> bool {
    let active_names: Vec<&str> = setting
        .items
        .iter()
        .filter_map(|(name, enabled)| enabled.then_some(name.as_str()))
        .collect();
    let preview = if active_names.is_empty() {
        "None".to_string()
    } else {
        active_names.join(", ")
    };

    let count = setting.items.len();
    let items = &mut setting.items;

    ui_dropdown::draw_dropdown(
        ui,
        setting.element.id.0,
        &setting.label,
        &preview,
        0.52,
        &mut setting.open,
        &mut setting.open_anim,
        count,
        |idx, clicked| {
            if clicked {
                items[idx].1 = !items[idx].1;
            }
            (items[idx].0.clone(), items[idx].1, false)
        },
    )
}

impl Widget for MultiBoolSetting {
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
