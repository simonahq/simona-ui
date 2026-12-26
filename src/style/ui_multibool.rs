use crate::backend::settings::MultiBoolSetting;
use crate::style::ui_dropdown;
use crate::wrapper::element::{Element, Widget};
use imgui::Ui;

/// Single-row multi-select dropdown backed by `ui_dropdown`.
pub fn draw(ui: &Ui, setting: &mut MultiBoolSetting) -> bool {
    let mut preview_buf = [0u8; 160];
    let preview = {
        use std::io::Write;
        let mut cursor = std::io::Cursor::new(&mut preview_buf[..]);
        let mut first = true;
        for (name, enabled) in &setting.items {
            if *enabled {
                if !first {
                    let _ = cursor.write_all(b", ");
                }
                let _ = cursor.write_all(name.as_bytes());
                first = false;
            }
        }
        let len = cursor.position() as usize;
        if len == 0 {
            "None"
        } else {
            std::str::from_utf8(&preview_buf[..len]).unwrap_or("None")
        }
    };

    let count = setting.items.len();
    let items = &mut setting.items;

    ui_dropdown::draw_dropdown(
        ui,
        setting.element.id.0,
        &setting.label,
        preview,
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
