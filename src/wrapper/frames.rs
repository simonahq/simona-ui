use crate::style::logo;
use crate::style::metrics::UiMetrics;
use crate::style::shadow::{self, ShadowStyle};
use crate::wrapper::element::{Element, Widget};
use crate::wrapper::navigation::{NavEvent, NavOrientation, Navigation};
use imgui::{StyleColor, StyleVar, Ui};

/// Root frame container hosting category navigation and the active content area.
pub struct Frame {
    pub element: Element,
    pub title: String,
    pub show_brand_mark: bool,
    pub show_category_header: bool,
    pub visible: bool,
    pub border: bool,
    pub nav_width: f32,
    pub shadow: ShadowStyle,
}

impl Frame {
    pub fn new(element: Element, title: impl Into<String>) -> Self {
        Self {
            element,
            title: title.into(),
            show_brand_mark: true,
            show_category_header: false,
            visible: true,
            border: false,
            nav_width: 184.0,
            shadow: ShadowStyle::frame(),
        }
    }

    pub const fn with_shadow(mut self, shadow: ShadowStyle) -> Self {
        self.shadow = shadow;
        self
    }

    pub fn with_category_header(mut self, show: bool) -> Self {
        self.show_category_header = show;
        self
    }

    pub fn draw_with(&mut self, ui: &Ui, body: impl FnOnce(&Ui)) {
        if !self.visible {
            return;
        }
        if self.element.x > 0.0 || self.element.y > 0.0 {
            ui.set_cursor_pos([self.element.x, self.element.y]);
        }
        if self.shadow.enabled {
            let min = ui.cursor_screen_pos();
            let avail = ui.content_region_avail();
            let resolve_dim = |dim: f32, avail_dim: f32| -> f32 {
                if dim > 0.0 {
                    dim
                } else if dim < 0.0 {
                    (avail_dim + dim).max(0.0)
                } else {
                    avail_dim.max(0.0)
                }
            };
            let w = resolve_dim(self.element.width, avail[0]);
            let h = resolve_dim(self.element.height, avail[1]);
            if w > 1.0 && h > 1.0 {
                let rounding = crate::style::colors::active_theme().radius;
                shadow::draw_shadow(ui, min, [min[0] + w, min[1] + h], rounding, self.shadow);
            }
        }
        let _id = ui.push_id_usize(self.element.id.0 as usize);
        let _bg = ui.push_style_color(StyleColor::ChildBg, [0.0, 0.0, 0.0, 0.0]);
        ui.child_window("##frame_root")
            .size([self.element.width, self.element.height])
            .border(self.border)
            .build(|| body(ui));
    }

    /// Renders a frame with a vertical sidebar or horizontal top navigation bar and content body.
    /// Returns `NavEvent` for item switches and right-clicks (e.g. `BurgerWindow`).
    pub fn draw_with_nav(
        &mut self,
        ui: &Ui,
        nav: &mut Navigation,
        mut render_category: impl FnMut(&Ui, usize),
    ) -> NavEvent {
        if !self.visible {
            return NavEvent::default();
        }
        let m = UiMetrics::default();
        let nav_width = self.nav_width * m.scale;
        let show_mark = self.show_brand_mark;
        let nav_bg = ui.style_color(StyleColor::ChildBg);
        let mut nav_event = NavEvent::default();

        self.draw_with(ui, |ui| match nav.orientation {
            NavOrientation::Vertical => {
                let _bg = ui.push_style_color(StyleColor::ChildBg, nav_bg);
                let _pad = ui.push_style_var(StyleVar::WindowPadding([
                    m.medium_padding(),
                    m.medium_padding(),
                ]));
                ui.child_window("##frame_nav")
                    .size([nav_width, 0.0])
                    .border(false)
                    .flags(imgui::WindowFlags::ALWAYS_USE_WINDOW_PADDING)
                    .build(|| {
                        if show_mark {
                            let mark_size = 30.0 * m.scale;
                            let avail_w = ui.content_region_avail()[0];
                            let pos = ui.cursor_screen_pos();
                            let mx = pos[0] + (avail_w - mark_size) * 0.5;
                            let my = pos[1] + m.half_padding();
                            logo::draw_mark(
                                ui,
                                [mx, my],
                                mark_size,
                                ui.style_color(StyleColor::CheckMark),
                                nav_bg,
                            );
                            ui.dummy([avail_w, mark_size + m.padding() * 2.0]);
                        }
                        nav_event = nav.draw_nav_events(ui);
                    });
                drop(_pad);
                drop(_bg);

                ui.same_line_with_spacing(0.0, m.medium_padding());

                // Zero top padding on the body avoids a gap above the content area.
                let _body_bg = ui.push_style_color(StyleColor::ChildBg, [0.0, 0.0, 0.0, 0.0]);
                let _body_pad = ui.push_style_var(StyleVar::WindowPadding([m.half_padding(), 0.0]));
                ui.child_window("##frame_body")
                    .size([0.0, 0.0])
                    .border(false)
                    .flags(imgui::WindowFlags::ALWAYS_USE_WINDOW_PADDING)
                    .build(|| {
                        render_category(ui, nav.active_index);
                    });
            }
            NavOrientation::Horizontal => {
                nav_event = nav.draw_nav_events(ui);
                ui.spacing();
                let _body_bg = ui.push_style_color(StyleColor::ChildBg, [0.0, 0.0, 0.0, 0.0]);
                ui.child_window("##frame_body")
                    .size([0.0, 0.0])
                    .border(false)
                    .build(|| {
                        render_category(ui, nav.active_index);
                    });
            }
        });

        nav_event
    }
}

impl Widget for Frame {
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
