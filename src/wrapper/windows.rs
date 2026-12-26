pub mod bind_window;
pub mod burger_window;
pub mod header;
pub mod settings_window;
pub mod shell;

use crate::backend::draggable::{DragMode, DragResult, Draggable};
use crate::style::colors::active_theme;
use crate::style::ui_hud;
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

/// Wrapper around `imgui::Window` backed by [`Draggable`] (`WindowFlags::NO_MOVE`),
/// with `show_title_bar` disabled by default.
pub struct Window {
    pub element: Element,
    pub draggable: Draggable,
    pub title: String,
    pub opened: bool,
    pub show_title_bar: bool,
    pub resizable: bool,
    pub input_blocked: bool,
    pub buttons: WindowButtons,
}

impl Window {
    pub fn new(element: Element, title: impl Into<String>, buttons: WindowButtons) -> Self {
        let draggable = Draggable::new(element)
            .with_can_drag(true)
            .with_mode(DragMode::Ghost);
        Self {
            element,
            draggable,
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

    pub fn with_can_drag(mut self, can_drag: bool) -> Self {
        self.draggable.can_drag = can_drag;
        self
    }

    pub fn with_drag_mode(mut self, mode: DragMode) -> Self {
        self.draggable.mode = mode;
        self
    }

    /// Renders the window and runs [`Draggable::update`] after `body` so interactive child
    /// widgets (buttons, sliders, `DndBoard` chips) capture input before window dragging starts.
    pub fn draw_with(&mut self, ui: &Ui, body: impl FnOnce(&Ui)) -> DragResult {
        if !self.opened {
            return DragResult {
                dragging: false,
                moved: false,
                pos: [self.element.x, self.element.y],
                preview_pos: None,
            };
        }

        // Keep `draggable.element` synced if the caller mutated `self.element` directly.
        self.draggable.element.x = self.element.x;
        self.draggable.element.y = self.element.y;
        self.draggable.element.width = self.element.width;
        self.draggable.element.height = self.element.height;

        let mut opened = self.opened;
        let mut flags = WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS | WindowFlags::NO_MOVE;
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
            .position([self.element.x, self.element.y], Condition::Always)
            .size(
                [self.element.width, self.element.height],
                Condition::FirstUseEver,
            )
            .collapsible(self.buttons.minimizable)
            .flags(flags);

        if self.buttons.closable && self.show_title_bar {
            builder = builder.opened(&mut opened);
        }

        let mut drag_res = DragResult {
            dragging: self.draggable.dragging,
            moved: false,
            pos: self.draggable.pos(),
            preview_pos: self.draggable.preview_rect().map(|r| r.min()),
        };
        let blocked = self.input_blocked;
        let saved_can_drag = self.draggable.can_drag;
        if blocked {
            self.draggable.can_drag = false;
        }

        let draggable = &mut self.draggable;
        let win_rounding = active_theme().radius + 2.0;
        builder.build(|| {
            draggable.set_size(ui.window_size());
            body(ui);
            drag_res = draggable.update(ui);
            if let Some(preview) = draggable.preview_rect() {
                ui_hud::draw_drag_ghost(ui, preview, win_rounding);
            }
        });

        self.draggable.can_drag = saved_can_drag;
        self.element.x = self.draggable.element.x;
        self.element.y = self.draggable.element.y;
        self.element.width = self.draggable.element.width;
        self.element.height = self.draggable.element.height;
        self.opened = opened;
        drag_res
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
