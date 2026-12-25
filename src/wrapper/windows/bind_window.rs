use crate::backend::bind::BindState;
use crate::style::ui_bind::{self, BindBodyOptions};
use crate::wrapper::element::{Element, ElementId, Widget};
use crate::wrapper::windows::header::DEFAULT_POPUP_WIDTH;
use crate::wrapper::windows::shell::WindowShell;
use imgui::Ui;

/// Modular keybind editor window backed by `WindowShell`.
///
/// Supports arbitrary attached widgets (`push_widget`) or immediate-mode content (`draw_window_with`)
/// so callers can bind actions with custom parameters (e.g. slider target values, mode overrides).
pub struct BindWindow {
    pub element: Element,
    pub title: String,
    pub width: f32,
    pub bind: BindState,
    pub options: BindBodyOptions,
    pub shell: WindowShell,
    pub extra_widgets: Vec<Box<dyn Widget>>,
    win_id: String,
}

impl BindWindow {
    pub fn new(
        element: Element,
        parent_window: ElementId,
        title: impl Into<String>,
        bind: BindState,
    ) -> Self {
        let win_id = format!("##bind_window_{}", element.id.0);
        Self {
            element: element.with_parent(parent_window),
            title: title.into(),
            width: DEFAULT_POPUP_WIDTH,
            bind,
            options: BindBodyOptions::default(),
            shell: WindowShell::new_open(),
            extra_widgets: Vec::new(),
            win_id,
        }
    }

    pub fn with_options(mut self, options: BindBodyOptions) -> Self {
        self.options = options;
        self
    }

    pub fn with_width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Attaches an additional widget rendered inside the bind window below the key controls.
    pub fn push_widget(&mut self, widget: impl Widget + 'static) {
        self.extra_widgets.push(Box::new(widget));
    }

    /// Draws the bind window with optional immediate-mode content rendered after `extra_widgets`.
    pub fn draw_window_with(&mut self, ui: &Ui, extra_body: impl FnOnce(&Ui)) -> bool {
        let pos = Some([self.element.x, self.element.y]);
        let was_listening = self.bind.listening;
        let el_id = self.element.id.0;
        let title = &self.title;
        let bind = &mut self.bind;
        let options = self.options;
        let extra_widgets = &mut self.extra_widgets;

        let alive = self.shell.draw(
            ui,
            &self.win_id,
            pos,
            self.width,
            false,
            !was_listening,
            |ui| {
                let (_, req) = ui_bind::draw_bind_window_body_with(
                    ui,
                    el_id,
                    title,
                    bind,
                    options,
                    |ui| {
                        for w in extra_widgets.iter_mut() {
                            w.draw(ui);
                        }
                        extra_body(ui);
                    },
                );
                req
            },
        );

        if !self.shell.can_interact() {
            self.bind.listening = false;
        }
        alive
    }

    pub fn draw_window(&mut self, ui: &Ui) -> bool {
        self.draw_window_with(ui, |_| {})
    }
}

impl Widget for BindWindow {
    fn element(&self) -> &Element {
        &self.element
    }

    fn element_mut(&mut self) -> &mut Element {
        &mut self.element
    }

    fn draw(&mut self, ui: &Ui) {
        let extra_widgets = &mut self.extra_widgets;
        ui_bind::draw_bind_window_body_with(
            ui,
            self.element.id.0,
            &self.title,
            &mut self.bind,
            self.options,
            |ui| {
                for w in extra_widgets.iter_mut() {
                    w.draw(ui);
                }
            },
        );
    }
}
