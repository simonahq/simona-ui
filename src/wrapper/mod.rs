pub mod boards;
pub mod controllers;
pub mod dnd;
pub mod element;
pub mod frames;
pub mod hud;
pub mod layout;
pub mod navigation;
pub mod notifications;
pub mod windows;

use crate::wrapper::frames::Frame;
use crate::wrapper::navigation::Navigation;
use imgui::Ui;

/// Pairs a `Navigation` bar with a list of switchable `Frame`s.
pub struct FrameSwitcher {
    pub navigation: Navigation,
    pub frames: Vec<Frame>,
}

impl FrameSwitcher {
    pub fn new(navigation: Navigation, frames: Vec<Frame>) -> Self {
        Self { navigation, frames }
    }

    pub fn draw(&mut self, ui: &Ui, mut render_active: impl FnMut(&Ui, usize, &mut Frame)) {
        self.navigation.draw_nav(ui);
        let active = self.navigation.active_index;
        if let Some(frame) = self.frames.get_mut(active) {
            frame.visible = true;
            render_active(ui, active, frame);
        }
    }
}
