pub mod bind_window;
pub mod burger_window;
pub mod header;
pub mod settings_window;
pub mod shell;

use crate::wrapper::boards::Board;
use crate::wrapper::element::{Element, Widget};
use crate::wrapper::navigation::Navigation;
use imgui::{Condition, Ui, WindowFlags};

/// Visibility flags for standard window chrome buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowButtons {
    pub closable: bool,
    pub minimizable: bool,
    pub maximizable: bool,
}

impl Default for WindowButtons {
    fn default() -> Self {
        Self {
            closable: true,
            minimizable: true,
            maximizable: false,
        }
    }
}

/// Wrapper around `imgui::Window` with `show_title_bar` disabled by default.
pub struct Window {
    pub element: Element,
    pub title: String,
    pub opened: bool,
    pub show_title_bar: bool,
    pub resizable: bool,
    pub input_blocked: bool,
    pub buttons: WindowButtons,
}

impl Window {
    pub fn new(element: Element, title: impl Into<String>, buttons: WindowButtons) -> Self {
        Self {
            element,
            title: title.into(),
            opened: true,
            show_title_bar: false,
            resizable: false,
            input_blocked: false,
            buttons,
        }
    }

    pub fn with_title_bar(mut self, show: bool) -> Self {
        self.show_title_bar = show;
        self
    }

    pub fn with_resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    pub fn draw_with(&mut self, ui: &Ui, body: impl FnOnce(&Ui)) {
        if !self.opened {
            return;
        }
        let mut opened = self.opened;
        // Prevent parent focus from raising above child popups (Settings, Bind, Dropdown, ColorPicker)
        // on click or during exit animations.
        let mut flags = WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS;
        if !self.show_title_bar {
            flags |= WindowFlags::NO_TITLE_BAR;
        }
        if !self.resizable {
            flags |= WindowFlags::NO_RESIZE;
        }
        if self.input_blocked {
            flags |= WindowFlags::NO_INPUTS;
        }

        let mut builder = ui
            .window(&self.title)
            .position([self.element.x, self.element.y], Condition::FirstUseEver)
            .size(
                [self.element.width, self.element.height],
                Condition::FirstUseEver,
            )
            .collapsible(self.buttons.minimizable)
            .flags(flags);

        if self.buttons.closable && self.show_title_bar {
            builder = builder.opened(&mut opened);
        }

        builder.build(|| body(ui));
        self.opened = opened;
    }
}

impl Widget for Window {
    fn element(&self) -> &Element {
        &self.element
    }

    fn element_mut(&mut self) -> &mut Element {
        &mut self.element
    }

    fn draw(&mut self, ui: &Ui) {
        self.draw_with(ui, |_| {});
    }
}

/// Window with embedded `Navigation` switching between `Board`s.
pub struct TabbedWindow {
    pub window: Window,
    pub navigation: Navigation,
    pub boards: Vec<Board>,
}

impl TabbedWindow {
    pub fn new(window: Window, navigation: Navigation, boards: Vec<Board>) -> Self {
        Self {
            window,
            navigation,
            boards,
        }
    }

    pub fn draw(&mut self, ui: &Ui) {
        let nav = &mut self.navigation;
        let boards = &mut self.boards;
        self.window.draw_with(ui, |ui| {
            nav.draw_nav(ui);
            ui.separator();
            if let Some(board) = boards.get_mut(nav.active_index) {
                board.draw(ui);
            }
        });
    }
}
