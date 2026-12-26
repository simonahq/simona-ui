//! Declarative coordinate, alignment, inset, and element-attachment helpers.
//!
//! Replaces manual coordinate arithmetic with composable `Rect`, `Insets`, `Alignment`,
//! `AttachSide`, and `Placement` builders that integrate directly with `Element` and `imgui::Ui`.

use crate::wrapper::element::Element;
use imgui::Ui;

/// Axis-aligned rectangle in logical or screen pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn from_min_max(min: [f32; 2], max: [f32; 2]) -> Self {
        Self {
            x: min[0],
            y: min[1],
            w: (max[0] - min[0]).max(0.0),
            h: (max[1] - min[1]).max(0.0),
        }
    }

    /// Screen-space rectangle of the full ImGui display viewport.
    pub fn from_viewport(ui: &Ui) -> Self {
        let [dw, dh] = ui.io().display_size;
        Self::new(0.0, 0.0, dw, dh)
    }

    /// Window-local rectangle of the current ImGui window's content region.
    pub fn from_window_content(ui: &Ui) -> Self {
        let min = ui.window_content_region_min();
        let max = ui.window_content_region_max();
        Self::from_min_max(min, max)
    }

    #[inline]
    pub const fn min(self) -> [f32; 2] {
        [self.x, self.y]
    }

    #[inline]
    pub const fn max(self) -> [f32; 2] {
        [self.x + self.w, self.y + self.h]
    }

    #[inline]
    pub const fn size(self) -> [f32; 2] {
        [self.w, self.h]
    }

    #[inline]
    pub const fn center(self) -> [f32; 2] {
        [self.x + self.w * 0.5, self.y + self.h * 0.5]
    }

    /// Returns `true` if `pt` lies inside `[self.x..=self.x + self.w, self.y..=self.y + self.h]`.
    #[inline]
    pub fn contains(self, pt: [f32; 2]) -> bool {
        pt[0].is_finite()
            && pt[1].is_finite()
            && pt[0] >= self.x
            && pt[0] <= self.x + self.w
            && pt[1] >= self.y
            && pt[1] <= self.y + self.h
    }

    /// Shrinks the rectangle by `insets` (clamping dimensions to `>= 0`).
    #[inline]
    pub fn inset(self, insets: Insets) -> Self {
        let w = (self.w - insets.left - insets.right).max(0.0);
        let h = (self.h - insets.top - insets.bottom).max(0.0);
        Self::new(self.x + insets.left, self.y + insets.top, w, h)
    }

    /// Clamps this rectangle's position so it stays inside `bounds` when possible.
    #[inline]
    pub fn clamp_inside(self, bounds: Rect) -> Self {
        if !(bounds.x.is_finite()
            && bounds.y.is_finite()
            && bounds.w.is_finite()
            && bounds.h.is_finite()
            && self.x.is_finite()
            && self.y.is_finite()
            && self.w.is_finite()
            && self.h.is_finite())
        {
            return self;
        }
        let max_x = (bounds.x + bounds.w.max(0.0) - self.w.max(0.0)).max(bounds.x);
        let max_y = (bounds.y + bounds.h.max(0.0) - self.h.max(0.0)).max(bounds.y);
        Self::new(
            self.x.clamp(bounds.x, max_x),
            self.y.clamp(bounds.y, max_y),
            self.w,
            self.h,
        )
    }

    /// Moves the ImGui window-local cursor to `[self.x, self.y]`.
    #[inline]
    pub fn apply_cursor(self, ui: &Ui) {
        ui.set_cursor_pos([self.x, self.y]);
    }
}

impl From<&Element> for Rect {
    #[inline]
    fn from(el: &Element) -> Self {
        Self::new(el.x, el.y, el.width, el.height)
    }
}

impl From<Element> for Rect {
    #[inline]
    fn from(el: Element) -> Self {
        Self::new(el.x, el.y, el.width, el.height)
    }
}

/// Per-side padding or margin offsets.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Insets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Insets {
    pub const ZERO: Self = Self::all(0.0);

    pub const fn all(v: f32) -> Self {
        Self {
            top: v,
            right: v,
            bottom: v,
            left: v,
        }
    }

    pub const fn xy(horizontal: f32, vertical: f32) -> Self {
        Self {
            top: vertical,
            right: horizontal,
            bottom: vertical,
            left: horizontal,
        }
    }

    pub const fn trbl(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }

    pub const fn top(mut self, v: f32) -> Self {
        self.top = v;
        self
    }

    pub const fn right(mut self, v: f32) -> Self {
        self.right = v;
        self
    }

    pub const fn bottom(mut self, v: f32) -> Self {
        self.bottom = v;
        self
    }

    pub const fn left(mut self, v: f32) -> Self {
        self.left = v;
        self
    }
}

/// 9-point alignment inside a container rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Alignment {
    TopLeft,
    TopCenter,
    TopRight,
    CenterLeft,
    Center,
    CenterRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl Alignment {
    #[inline]
    const fn factors(self) -> (f32, f32) {
        match self {
            Self::TopLeft => (0.0, 0.0),
            Self::TopCenter => (0.5, 0.0),
            Self::TopRight => (1.0, 0.0),
            Self::CenterLeft => (0.0, 0.5),
            Self::Center => (0.5, 0.5),
            Self::CenterRight => (1.0, 0.5),
            Self::BottomLeft => (0.0, 1.0),
            Self::BottomCenter => (0.5, 1.0),
            Self::BottomRight => (1.0, 1.0),
        }
    }
}

/// Which edge of a target element to attach to externally.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttachSide {
    Left,
    Right,
    Top,
    Bottom,
}

/// Alignment along the perpendicular axis when attaching to an element's edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CrossAlign {
    Start,
    Center,
    End,
}

impl CrossAlign {
    #[inline]
    const fn factor(self) -> f32 {
        match self {
            Self::Start => 0.0,
            Self::Center => 0.5,
            Self::End => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum AnchorKind {
    Inside {
        container: Rect,
        alignment: Alignment,
    },
    Outside {
        target: Rect,
        side: AttachSide,
        cross: CrossAlign,
    },
}

/// Declarative position solver for elements, windows, and overlays.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    anchor: AnchorKind,
    size: [f32; 2],
    insets: Insets,
    gap: f32,
    offset: [f32; 2],
    clamp_bounds: Option<Rect>,
}

impl Placement {
    /// Aligns an item of `size` inside `container` (default: `Alignment::TopLeft`).
    pub fn inside(container: impl Into<Rect>, size: [f32; 2]) -> Self {
        Self {
            anchor: AnchorKind::Inside {
                container: container.into(),
                alignment: Alignment::TopLeft,
            },
            size,
            insets: Insets::ZERO,
            gap: 0.0,
            offset: [0.0, 0.0],
            clamp_bounds: None,
        }
    }

    /// Attaches an item of `size` outside `target` along `side` (default cross: `Start`).
    pub fn attach_to(target: impl Into<Rect>, size: [f32; 2], side: AttachSide) -> Self {
        Self {
            anchor: AnchorKind::Outside {
                target: target.into(),
                side,
                cross: CrossAlign::Start,
            },
            size,
            insets: Insets::ZERO,
            gap: 0.0,
            offset: [0.0, 0.0],
            clamp_bounds: None,
        }
    }

    /// Sets the 9-point alignment (for `Placement::inside`).
    pub const fn align(mut self, alignment: Alignment) -> Self {
        if let AnchorKind::Inside { container, .. } = self.anchor {
            self.anchor = AnchorKind::Inside {
                container,
                alignment,
            };
        }
        self
    }

    /// Sets cross-axis alignment (for `Placement::attach_to`).
    pub const fn cross(mut self, cross: CrossAlign) -> Self {
        if let AnchorKind::Outside { target, side, .. } = self.anchor {
            self.anchor = AnchorKind::Outside {
                target,
                side,
                cross,
            };
        }
        self
    }

    /// Applies per-side insets (container padding for `inside`, or fine edge margins).
    pub const fn insets(mut self, insets: Insets) -> Self {
        self.insets = insets;
        self
    }

    /// Sets the spacing gap between the target element and attached item.
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Adds a final `[dx, dy]` translation.
    pub const fn offset(mut self, dx: f32, dy: f32) -> Self {
        self.offset = [dx, dy];
        self
    }

    /// Clamps the resolved rectangle inside `bounds`.
    pub fn clamp_to(mut self, bounds: impl Into<Rect>) -> Self {
        self.clamp_bounds = Some(bounds.into());
        self
    }

    /// Computes the final resolved `Rect`.
    pub fn resolve(self) -> Rect {
        let [w, h] = self.size;
        let (mut x, mut y) = match self.anchor {
            AnchorKind::Inside {
                container,
                alignment,
            } => {
                let inner = container.inset(self.insets);
                let (fx, fy) = alignment.factors();
                (
                    inner.x + (inner.w - w) * fx,
                    inner.y + (inner.h - h) * fy,
                )
            }
            AnchorKind::Outside {
                target,
                side,
                cross,
            } => {
                let cf = cross.factor();
                match side {
                    AttachSide::Left => (
                        target.x - w - self.gap - self.insets.right,
                        target.y + self.insets.top + (target.h - h - self.insets.top - self.insets.bottom) * cf,
                    ),
                    AttachSide::Right => (
                        target.x + target.w + self.gap + self.insets.left,
                        target.y + self.insets.top + (target.h - h - self.insets.top - self.insets.bottom) * cf,
                    ),
                    AttachSide::Top => (
                        target.x + self.insets.left + (target.w - w - self.insets.left - self.insets.right) * cf,
                        target.y - h - self.gap - self.insets.bottom,
                    ),
                    AttachSide::Bottom => (
                        target.x + self.insets.left + (target.w - w - self.insets.left - self.insets.right) * cf,
                        target.y + target.h + self.gap + self.insets.top,
                    ),
                }
            }
        };

        x += self.offset[0];
        y += self.offset[1];
        let mut rect = Rect::new(x, y, w, h);
        if let Some(bounds) = self.clamp_bounds {
            rect = rect.clamp_inside(bounds);
        }
        rect
    }

    /// Resolves and writes `(x, y, width, height)` into `element`.
    pub fn apply_to(self, element: &mut Element) -> Rect {
        let rect = self.resolve();
        element.x = rect.x;
        element.y = rect.y;
        element.width = rect.w;
        element.height = rect.h;
        rect
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wrapper::element::ElementId;

    #[test]
    fn inside_alignment_and_insets() {
        let container = Rect::new(10.0, 20.0, 200.0, 100.0);
        let r = Placement::inside(container, [40.0, 20.0])
            .align(Alignment::BottomRight)
            .insets(Insets::all(10.0))
            .resolve();
        assert_eq!(r, Rect::new(160.0, 90.0, 40.0, 20.0));

        let c = Placement::inside(container, [40.0, 20.0])
            .align(Alignment::Center)
            .resolve();
        assert_eq!(c, Rect::new(90.0, 60.0, 40.0, 20.0));
    }

    #[test]
    fn attach_to_element_with_gap_and_clamp() {
        let target = Element::new(ElementId(1), 100.0, 50.0, 80.0, 40.0);
        let attached = Placement::attach_to(target, [60.0, 20.0], AttachSide::Right)
            .cross(CrossAlign::Center)
            .gap(8.0)
            .resolve();
        assert_eq!(attached, Rect::new(188.0, 60.0, 60.0, 20.0));

        let clamped = Placement::attach_to(target, [60.0, 20.0], AttachSide::Right)
            .gap(8.0)
            .clamp_to(Rect::new(0.0, 0.0, 220.0, 200.0))
            .resolve();
        assert_eq!(clamped.x, 160.0);
    }
}
