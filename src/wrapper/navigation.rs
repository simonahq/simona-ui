use crate::backend::animation::AnimValue;
use crate::style::icons::IconKind;
use crate::wrapper::element::{Element, Widget};
use imgui::Ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavOrientation {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavItemStyle {
    IconOnly,
    TextOnly,
    IconAndText,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NavEvent {
    pub switched: Option<usize>,
    pub right_clicked: Option<usize>,
}

pub struct NavItem {
    pub id: String,
    pub label: String,
    pub icon: Option<IconKind>,
    pub color: Option<[f32; 4]>,
    pub selection_anim: AnimValue,
    pub hover_anim: AnimValue,
}

impl NavItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            color: None,
            selection_anim: AnimValue::smooth(0.0),
            hover_anim: AnimValue::fast(0.0),
        }
    }

    pub fn with_icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_color(mut self, color: [f32; 4]) -> Self {
        self.color = Some(color);
        self
    }
}

/// Navigation bar supporting custom item colors, vector icons, reordering, and right-click events.
pub struct Navigation {
    pub element: Element,
    pub orientation: NavOrientation,
    pub item_style: NavItemStyle,
    pub items: Vec<NavItem>,
    pub active_index: usize,
}

impl Navigation {
    pub fn new(element: Element, orientation: NavOrientation, item_style: NavItemStyle) -> Self {
        Self {
            element,
            orientation,
            item_style,
            items: Vec::new(),
            active_index: 0,
        }
    }

    pub fn push(&mut self, mut item: NavItem) {
        if self.items.len() == self.active_index {
            item.selection_anim.snap(1.0);
        }
        self.items.push(item);
    }

    pub fn move_up(&mut self, idx: usize) {
        if idx > 0 && idx < self.items.len() {
            self.items.swap(idx, idx - 1);
            if self.active_index == idx {
                self.active_index = idx - 1;
            } else if self.active_index == idx - 1 {
                self.active_index = idx;
            }
        }
    }

    pub fn move_down(&mut self, idx: usize) {
        if idx + 1 < self.items.len() {
            self.items.swap(idx, idx + 1);
            if self.active_index == idx {
                self.active_index = idx + 1;
            } else if self.active_index == idx + 1 {
                self.active_index = idx;
            }
        }
    }

    pub fn set_color(&mut self, idx: usize, color: Option<[f32; 4]>) {
        if let Some(item) = self.items.get_mut(idx) {
            item.color = color;
        }
    }

    pub fn rename(&mut self, idx: usize, label: impl Into<String>) {
        if let Some(item) = self.items.get_mut(idx) {
            item.label = label.into();
        }
    }

    pub fn draw_nav(&mut self, ui: &Ui) -> Option<usize> {
        crate::style::ui_navigation::draw(ui, self).switched
    }

    pub fn draw_nav_events(&mut self, ui: &Ui) -> NavEvent {
        crate::style::ui_navigation::draw(ui, self)
    }
}

impl Widget for Navigation {
    fn element(&self) -> &Element {
        &self.element
    }

    fn element_mut(&mut self) -> &mut Element {
        &mut self.element
    }

    fn draw(&mut self, ui: &Ui) {
        self.draw_nav(ui);
    }
}
