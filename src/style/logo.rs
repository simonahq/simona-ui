use crate::style::icons;
use imgui::Ui;

/// Draws the Simona brand mark from the registered `tiny-skia` `IconAtlas`.
#[inline]
pub fn draw_mark(ui: &Ui, pos: [f32; 2], size: f32, color: [f32; 4], _bg_cutout: [f32; 4]) {
    icons::draw_atlas_mark(ui, pos, size, color);
}
