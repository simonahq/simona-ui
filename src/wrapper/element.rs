use imgui::Ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ElementId(pub u64);

/// Base widget geometry and optional parent reference.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Element {
    pub id: ElementId,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub parent: Option<ElementId>,
}

impl Element {
    pub const fn new(id: ElementId, x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id,
            x,
            y,
            width,
            height,
            parent: None,
        }
    }

    pub const fn with_parent(mut self, parent: ElementId) -> Self {
        self.parent = Some(parent);
        self
    }
}

pub trait Widget {
    fn element(&self) -> &Element;
    fn element_mut(&mut self) -> &mut Element;
    fn draw(&mut self, ui: &Ui);
}
