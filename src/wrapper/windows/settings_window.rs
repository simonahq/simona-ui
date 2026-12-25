use crate::style::metrics::UiMetrics;
use crate::wrapper::element::{Element, ElementId, Widget};
use crate::wrapper::windows::header::{self, DEFAULT_POPUP_WIDTH, POPUP_PAD_X};
use crate::wrapper::windows::shell::WindowShell;
use imgui::{FontId, Ui};

/// Modular settings container window backed by `WindowShell`.
///
/// Renders owned `Widget` items and/or immediate-mode content via `draw_window_with`.
pub struct SettingsWindow {
    pub element: Element,
    pub title: String,
    pub width: f32,
    pub show_header: bool,
    pub show_divider: bool,
    pub closable: bool,
    pub shell: WindowShell,
    pub settings: Vec<Box<dyn Widget>>,
    win_id: String,
}

impl SettingsWindow {
    pub fn new(element: Element, parent_window: ElementId) -> Self {
        let win_id = format!("##settings_win_{}", element.id.0);
        Self {
            element: element.with_parent(parent_window),
            title: String::new(),
            width: DEFAULT_POPUP_WIDTH,
            show_header: true,
            show_divider: true,
            closable: true,
            shell: WindowShell::new_open(),
            settings: Vec::new(),
            win_id,
        }
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn with_width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn push(&mut self, setting: impl Widget + 'static) {
        self.settings.push(Box::new(setting));
    }

    /// Draws the settings window, rendering `self.settings` followed by caller-provided `extra_body`.
    pub fn draw_window_with(
        &mut self,
        ui: &Ui,
        title_font: Option<FontId>,
        input_blocked: bool,
        extra_body: impl FnOnce(&Ui),
    ) -> bool {
        let m = UiMetrics::default();
        let pad_x = self.shell.padding.map_or(POPUP_PAD_X, |[x, _]| x);
        let content_w = (self.width - pad_x * 2.0) * m.scale;
        let pos = Some([self.element.x, self.element.y]);

        let show_header = self.show_header && !self.title.is_empty();
        let title = &self.title;
        let closable = self.closable;
        let show_divider = self.show_divider;
        let el_id = self.element.id.0;
        let settings = &mut self.settings;

        self.shell
            .draw(ui, &self.win_id, pos, self.width, input_blocked, true, |ui| {
                let mut close_req = false;
                if show_header {
                    let cw = ui.content_region_avail()[0].max(content_w * 0.85);
                    close_req = header::draw_window_header(
                        ui,
                        el_id,
                        title,
                        cw,
                        title_font,
                        closable,
                        show_divider,
                    );
                }
                for setting in settings.iter_mut() {
                    setting.draw(ui);
                }
                extra_body(ui);
                close_req
            })
    }

    pub fn draw_window(
        &mut self,
        ui: &Ui,
        title_font: Option<FontId>,
        input_blocked: bool,
    ) -> bool {
        self.draw_window_with(ui, title_font, input_blocked, |_| {})
    }
}

impl Widget for SettingsWindow {
    fn element(&self) -> &Element {
        &self.element
    }

    fn element_mut(&mut self) -> &mut Element {
        &mut self.element
    }

    fn draw(&mut self, ui: &Ui) {
        for setting in &mut self.settings {
            setting.draw(ui);
        }
    }
}
