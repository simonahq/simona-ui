use crate::backend::animation::{AnimValue, AnimationPresets};
use crate::style::colors::push_render_alpha;
use crate::style::icons::{IconKind, IconSource};
use crate::style::metrics::UiMetrics;
use crate::style::ui_button::{ButtonSpec, ContentAlign, draw_button};
use crate::wrapper::element::{Element, ElementId};
use imgui::{StyleVar, Ui};

/// Item inside a `BurgerWindow` context menu.
#[derive(Clone)]
pub struct BurgerItem {
    pub icon: IconSource,
    pub label: String,
    pub color: Option<[f32; 4]>,
    hover_anim: AnimValue,
    sel_anim: AnimValue,
}

impl BurgerItem {
    pub fn new(icon: IconKind, label: impl Into<String>) -> Self {
        Self::with_icon_source(IconSource::BuiltIn(icon), label)
    }

    pub fn with_icon_source(icon: IconSource, label: impl Into<String>) -> Self {
        Self {
            icon,
            label: label.into(),
            color: None,
            hover_anim: AnimValue::fast(0.0),
            sel_anim: AnimValue::fast(0.0),
        }
    }

    pub fn with_color(mut self, color: [f32; 4]) -> Self {
        self.color = Some(color);
        self
    }
}

/// Animated context menu popup built from icon buttons with auto-computed width
/// and optional custom body extension (`draw_popup_with`).
pub struct BurgerWindow {
    pub element: Element,
    pub items: Vec<BurgerItem>,
    pub min_width: f32,
    popup_id: String,
    open_anim: AnimValue,
}

impl BurgerWindow {
    pub fn new(element: Element, parent: ElementId, items: Vec<BurgerItem>) -> Self {
        let popup_id = format!("##burger_{}", element.id.0);
        Self {
            element: element.with_parent(parent),
            items,
            min_width: 168.0,
            popup_id,
            open_anim: AnimValue::with_preset(0.0, AnimationPresets::ENTER),
        }
    }

    pub fn with_min_width(mut self, min_width: f32) -> Self {
        self.min_width = min_width;
        self
    }

    pub fn popup_id(&self) -> &str {
        &self.popup_id
    }

    pub fn open(&mut self, ui: &Ui) {
        self.open_anim.snap(0.0);
        self.open_anim.run(1.0, AnimationPresets::ENTER);
        ui.open_popup(&self.popup_id);
    }

    /// Draws the context menu popup with optional custom content appended below the items.
    /// Returns `Some(index)` when a built-in item is clicked.
    pub fn draw_popup_with(&mut self, ui: &Ui, extra_body: impl FnOnce(&Ui, f32)) -> Option<usize> {
        let mut clicked_idx = None;
        let m = UiMetrics::default();
        let row_h = 30.0 * m.scale;
        let pad = m.padding();

        let alpha = self.open_anim.update(ui.io().delta_time).clamp(0.0, 1.0);
        let _alpha = ui.push_style_var(StyleVar::Alpha(alpha));
        let _ra = push_render_alpha(alpha);
        let _pad = ui.push_style_var(StyleVar::WindowPadding([pad, pad]));

        ui.popup(&self.popup_id, || {
            let icon_slot = 26.0 * m.scale;
            let max_text_w = self
                .items
                .iter()
                .map(|it| ui.calc_text_size(&it.label)[0])
                .fold(0.0f32, f32::max);
            let width = (max_text_w + icon_slot + pad * 2.0).max(self.min_width * m.scale);

            let _id = ui.push_id_int(self.element.id.0 as i32);
            for (idx, item) in self.items.iter_mut().enumerate() {
                let _item_id = ui.push_id_int(idx as i32);
                let mut spec = ButtonSpec::new("##burger_btn", [width, row_h]);
                spec.label = Some(&item.label);
                match item.icon {
                    IconSource::BuiltIn(kind) => spec.icon = Some(kind),
                    IconSource::Custom(cb) => spec.custom_icon = Some(cb),
                }
                spec.align = ContentAlign::Start;
                spec.accent = item.color;
                spec.fill_idle = false;
                if draw_button(ui, spec, &mut item.hover_anim, Some(&mut item.sel_anim)).clicked {
                    clicked_idx = Some(idx);
                    ui.close_current_popup();
                }
            }
            extra_body(ui, width);
        });

        clicked_idx
    }

    /// Draws the context menu popup and returns `Some(index)` when an item is clicked.
    pub fn draw_popup(&mut self, ui: &Ui) -> Option<usize> {
        self.draw_popup_with(ui, |_, _| {})
    }
}
