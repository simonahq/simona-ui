//! Reusable pointer-draggable region primitive composable with [`Element`] and [`Placement`].
//!
//! Callers control drag eligibility explicitly via [`Draggable::can_drag`]; when `false`, the
//! widget stays pinned and never captures pointer input.

use crate::backend::dnd;
use crate::wrapper::element::{Element, ElementId};
use crate::wrapper::layout::{Placement, Rect};
use imgui::{MouseButton, Ui};
use std::cell::Cell;

thread_local! {
    /// Ensures only one draggable widget captures the pointer at a time when regions overlap.
    static ACTIVE_DRAG_ID: Cell<Option<ElementId>> = const { Cell::new(None) };
}

/// Returns `true` while any [`Draggable`] widget currently holds an active drag lock.
#[inline]
pub fn is_any_dragging() -> bool {
    ACTIVE_DRAG_ID.with(|cell| cell.get().is_some())
}

/// Visual movement strategy while dragging.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DragMode {
    /// Keeps the widget anchored until release while showing a foreground outline preview
    /// at the snapped/clamped target position (zero frame-lag or outline overlap).
    #[default]
    Ghost,
    /// Moves the widget coordinates on every frame while dragging.
    Live,
}

/// Optional edge and grid snapping parameters for [`Draggable`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SnapConfig {
    /// Grid cell size in logical pixels (`<= 0.0` disables grid snapping).
    pub grid: f32,
    /// Distance in logical pixels to snap to parent/viewport edges (`<= 0.0` disables edge snap).
    pub edge_threshold: f32,
}

impl SnapConfig {
    pub const NONE: Self = Self {
        grid: 0.0,
        edge_threshold: 0.0,
    };

    pub const fn with_grid(mut self, grid: f32) -> Self {
        self.grid = grid;
        self
    }

    pub const fn with_edge(mut self, edge_threshold: f32) -> Self {
        self.edge_threshold = edge_threshold;
        self
    }
}

/// Per-frame interaction outcome returned by [`Draggable::update`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragResult {
    /// `true` while this widget is actively being dragged.
    pub dragging: bool,
    /// `true` if `pos` changed on this frame (on release in [`DragMode::Ghost`], or continuously in [`DragMode::Live`]).
    pub moved: bool,
    /// Current committed `[x, y]` position after clamping and optional snapping.
    pub pos: [f32; 2],
    /// Target `[x, y]` preview position while dragging in [`DragMode::Ghost`].
    pub preview_pos: Option<[f32; 2]>,
}

/// Reusable draggable geometry and pointer state.
#[derive(Debug, Clone, PartialEq)]
pub struct Draggable {
    pub element: Element,
    /// Explicit drag permission controlled by the caller (e.g., edit mode, menu/chat open).
    /// When `false`, dragging is disabled and no pointer input is consumed.
    pub can_drag: bool,
    /// Drag presentation mode (`Ghost` by default, or `Live`).
    pub mode: DragMode,
    /// Optional local drag-handle rectangle relative to `[element.x, element.y]`.
    /// When `None`, the full `[x, y, width, height]` region acts as the drag handle.
    pub handle: Option<Rect>,
    /// Optional clamping container. When `None`, clamps to the ImGui display viewport.
    pub bounds: Option<Rect>,
    pub snap: SnapConfig,
    pub dragging: bool,
    grab_offset: [f32; 2],
    preview_pos: Option<[f32; 2]>,
}

impl Drop for Draggable {
    fn drop(&mut self) {
        if self.dragging {
            release_active_drag(self.element.id);
        }
    }
}

impl Draggable {
    pub const fn new(element: Element) -> Self {
        Self {
            element,
            can_drag: false,
            mode: DragMode::Ghost,
            handle: None,
            bounds: None,
            snap: SnapConfig::NONE,
            dragging: false,
            grab_offset: [0.0, 0.0],
            preview_pos: None,
        }
    }

    /// Initializes a draggable region from a resolved [`Placement`].
    pub fn from_placement(id: ElementId, placement: Placement) -> Self {
        let r = placement.resolve();
        Self::new(Element::new(id, r.x, r.y, r.w, r.h))
    }

    pub const fn with_can_drag(mut self, can_drag: bool) -> Self {
        self.can_drag = can_drag;
        self
    }

    pub const fn with_mode(mut self, mode: DragMode) -> Self {
        self.mode = mode;
        self
    }

    pub const fn with_handle(mut self, handle: Rect) -> Self {
        self.handle = Some(handle);
        self
    }

    pub const fn with_bounds(mut self, bounds: Rect) -> Self {
        self.bounds = Some(bounds);
        self
    }

    pub const fn with_snap(mut self, snap: SnapConfig) -> Self {
        self.snap = snap;
        self
    }

    #[inline]
    pub const fn rect(&self) -> Rect {
        Rect::new(
            self.element.x,
            self.element.y,
            self.element.width,
            self.element.height,
        )
    }

    /// Returns the target ghost preview rectangle while actively dragging in [`DragMode::Ghost`].
    #[inline]
    pub const fn preview_rect(&self) -> Option<Rect> {
        match self.preview_pos {
            Some([x, y]) => Some(Rect::new(x, y, self.element.width, self.element.height)),
            None => None,
        }
    }

    #[inline]
    pub const fn pos(&self) -> [f32; 2] {
        [self.element.x, self.element.y]
    }

    #[inline]
    pub fn set_pos(&mut self, pos: [f32; 2]) {
        self.element.x = pos[0];
        self.element.y = pos[1];
    }

    #[inline]
    pub fn set_size(&mut self, size: [f32; 2]) {
        self.element.width = size[0].max(0.0);
        self.element.height = size[1].max(0.0);
    }

    /// Returns the screen-space interactive hit rectangle (either `handle` or full `rect`).
    #[inline]
    pub fn hit_rect(&self) -> Rect {
        match self.handle {
            Some(h) => Rect::new(self.element.x + h.x, self.element.y + h.y, h.w, h.h),
            None => self.rect(),
        }
    }

    /// Returns `true` when `mouse` is inside the drag handle and dragging is allowed.
    #[inline]
    pub fn is_hovered(&self, mouse: [f32; 2]) -> bool {
        self.can_drag && self.hit_rect().contains(mouse)
    }

    /// Advances drag state for the current ImGui window, respecting ImGui Z-order
    /// (`is_window_hovered`), active widget capture (`!is_any_item_active`), and active DnD drags.
    pub fn update(&mut self, ui: &Ui) -> DragResult {
        let viewport = Rect::from_viewport(ui);
        let mouse = ui.io().mouse_pos;
        let clicked = ui.is_mouse_clicked(MouseButton::Left);
        let down = ui.is_mouse_down(MouseButton::Left);
        let can_start =
            ui.is_window_hovered() && !ui.is_any_item_active() && !dnd::is_any_dragging();
        self.update_with_pointer(mouse, clicked, down, can_start, viewport)
    }

    /// Pure pointer-driven update usable in unit tests without an active ImGui frame.
    pub fn update_with_pointer(
        &mut self,
        mouse: [f32; 2],
        left_clicked: bool,
        left_down: bool,
        can_start: bool,
        fallback_bounds: Rect,
    ) -> DragResult {
        if !left_down {
            clear_stale_active_drag();
        }

        let bounds = self.bounds.unwrap_or(fallback_bounds);
        let prev = self.pos();

        if !self.can_drag {
            if self.dragging {
                self.dragging = false;
                self.preview_pos = None;
                release_active_drag(self.element.id);
            }
            if bounds.w > 0.0 && bounds.h > 0.0 {
                let clamped = self.rect().clamp_inside(bounds);
                self.element.x = clamped.x;
                self.element.y = clamped.y;
            }
            let pos = self.pos();
            let moved = (pos[0] - prev[0]).abs() > 1e-3 || (pos[1] - prev[1]).abs() > 1e-3;
            return DragResult {
                dragging: false,
                moved,
                pos,
                preview_pos: None,
            };
        }

        if self.dragging {
            if !left_down {
                self.dragging = false;
                release_active_drag(self.element.id);
                if let Some([px, py]) = self.preview_pos.take() {
                    self.element.x = px;
                    self.element.y = py;
                }
            }
        } else if can_start
            && left_clicked
            && self.hit_rect().contains(mouse)
            && try_claim_active_drag(self.element.id)
        {
            self.dragging = true;
            self.grab_offset = [mouse[0] - self.element.x, mouse[1] - self.element.y];
            if self.mode == DragMode::Ghost {
                self.preview_pos = Some(self.pos());
            }
        }

        if self.dragging && mouse[0].is_finite() && mouse[1].is_finite() {
            let mut next = Rect::new(
                mouse[0] - self.grab_offset[0],
                mouse[1] - self.grab_offset[1],
                self.element.width,
                self.element.height,
            );
            next = apply_snap(next, bounds, self.snap);
            next = next.clamp_inside(bounds);
            let snapped = [next.x.round(), next.y.round()];
            match self.mode {
                DragMode::Ghost => {
                    self.preview_pos = Some(snapped);
                }
                DragMode::Live => {
                    self.preview_pos = None;
                    self.element.x = snapped[0];
                    self.element.y = snapped[1];
                }
            }
        } else if bounds.w > 0.0 && bounds.h > 0.0 {
            let clamped = self.rect().clamp_inside(bounds);
            self.element.x = clamped.x;
            self.element.y = clamped.y;
        }

        let pos = self.pos();
        let moved = (pos[0] - prev[0]).abs() > 1e-3 || (pos[1] - prev[1]).abs() > 1e-3;
        DragResult {
            dragging: self.dragging,
            moved,
            pos,
            preview_pos: self.preview_pos,
        }
    }
}

fn apply_snap(mut rect: Rect, bounds: Rect, snap: SnapConfig) -> Rect {
    if snap.grid > 0.0 && snap.grid.is_finite() {
        rect.x = (rect.x / snap.grid).round() * snap.grid;
        rect.y = (rect.y / snap.grid).round() * snap.grid;
    }
    if snap.edge_threshold > 0.0 && snap.edge_threshold.is_finite() {
        let th = snap.edge_threshold;
        if (rect.x - bounds.x).abs() <= th {
            rect.x = bounds.x;
        } else if ((rect.x + rect.w) - (bounds.x + bounds.w)).abs() <= th {
            rect.x = bounds.x + bounds.w - rect.w;
        }
        if (rect.y - bounds.y).abs() <= th {
            rect.y = bounds.y;
        } else if ((rect.y + rect.h) - (bounds.y + bounds.h)).abs() <= th {
            rect.y = bounds.y + bounds.h - rect.h;
        }
    }
    rect
}

fn try_claim_active_drag(id: ElementId) -> bool {
    ACTIVE_DRAG_ID.with(|cell| {
        if cell.get().is_none() || cell.get() == Some(id) {
            cell.set(Some(id));
            true
        } else {
            false
        }
    })
}

fn release_active_drag(id: ElementId) {
    ACTIVE_DRAG_ID.with(|cell| {
        if cell.get() == Some(id) {
            cell.set(None);
        }
    });
}

fn clear_stale_active_drag() {
    ACTIVE_DRAG_ID.with(|cell| cell.set(None));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wrapper::layout::Alignment;

    #[test]
    fn ghost_mode_previews_until_release_and_commits_on_drop() {
        let bounds = Rect::new(0.0, 0.0, 800.0, 600.0);
        let mut d = Draggable::new(Element::new(ElementId(1), 50.0, 50.0, 120.0, 40.0))
            .with_can_drag(true);
        assert_eq!(d.mode, DragMode::Ghost);

        let r1 = d.update_with_pointer([80.0, 60.0], true, true, true, bounds);
        assert!(r1.dragging);
        assert_eq!(r1.pos, [50.0, 50.0]);
        assert_eq!(r1.preview_pos, Some([50.0, 50.0]));

        // While dragging in Ghost mode, committed pos stays put and preview_pos tracks cursor.
        let r2 = d.update_with_pointer([180.0, 140.0], false, true, true, bounds);
        assert!(r2.dragging);
        assert!(!r2.moved);
        assert_eq!(r2.pos, [50.0, 50.0]);
        assert_eq!(r2.preview_pos, Some([150.0, 130.0]));

        // Releasing mouse commits preview_pos immediately.
        let r3 = d.update_with_pointer([180.0, 140.0], false, false, true, bounds);
        assert!(!r3.dragging);
        assert!(r3.moved);
        assert_eq!(r3.pos, [150.0, 130.0]);
        assert_eq!(r3.preview_pos, None);
    }

    #[test]
    fn live_mode_moves_continuously_and_can_drag_false_blocks() {
        let bounds = Rect::new(0.0, 0.0, 800.0, 600.0);
        let mut d = Draggable::new(Element::new(ElementId(10), 50.0, 50.0, 120.0, 40.0))
            .with_mode(DragMode::Live);

        let r0 = d.update_with_pointer([80.0, 60.0], true, true, true, bounds);
        assert!(!r0.dragging);

        d.can_drag = true;
        let _ = d.update_with_pointer([80.0, 60.0], true, true, true, bounds);
        let r2 = d.update_with_pointer([180.0, 140.0], false, true, true, bounds);
        assert!(r2.dragging);
        assert!(r2.moved);
        assert_eq!(r2.pos, [150.0, 130.0]);

        d.can_drag = false;
        let r3 = d.update_with_pointer([300.0, 300.0], false, true, true, bounds);
        assert!(!r3.dragging);
        assert_eq!(r3.pos, [150.0, 130.0]);

        let small = Rect::new(0.0, 0.0, 200.0, 150.0);
        let r4 = d.update_with_pointer([0.0, 0.0], false, false, false, small);
        assert_eq!(r4.pos, [80.0, 110.0]);
    }

    #[test]
    fn drop_and_mouse_release_clear_global_drag_lock() {
        let bounds = Rect::new(0.0, 0.0, 800.0, 600.0);
        {
            let mut ephemeral = Draggable::new(Element::new(ElementId(99), 10.0, 10.0, 80.0, 30.0))
                .with_can_drag(true);
            let r = ephemeral.update_with_pointer([20.0, 20.0], true, true, true, bounds);
            assert!(r.dragging);
            assert!(is_any_dragging());
        }
        assert!(!is_any_dragging());

        let mut hidden = Draggable::new(Element::new(ElementId(100), 10.0, 10.0, 80.0, 30.0))
            .with_can_drag(true);
        assert!(hidden.update_with_pointer([20.0, 20.0], true, true, true, bounds).dragging);
        let mut other = Draggable::new(Element::new(ElementId(101), 10.0, 10.0, 80.0, 30.0))
            .with_can_drag(true);
        other.update_with_pointer([20.0, 20.0], false, false, true, bounds);
        assert!(other.update_with_pointer([20.0, 20.0], true, true, true, bounds).dragging);
    }

    #[test]
    fn handle_clamp_and_snap_work() {
        let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
        let p = Placement::inside(bounds, [100.0, 60.0]).align(Alignment::Center);
        let mut d = Draggable::from_placement(ElementId(2), p)
            .with_can_drag(true)
            .with_mode(DragMode::Live)
            .with_handle(Rect::new(0.0, 0.0, 100.0, 20.0))
            .with_snap(SnapConfig::NONE.with_grid(10.0).with_edge(12.0));

        assert_eq!(d.pos(), [150.0, 120.0]);
        assert!(!d.update_with_pointer([170.0, 160.0], true, true, true, bounds).dragging);
        assert!(!d.update_with_pointer([160.0, 130.0], true, true, false, bounds).dragging);

        assert!(d.update_with_pointer([160.0, 130.0], true, true, true, bounds).dragging);
        assert_eq!(d.update_with_pointer([18.0, 17.0], false, true, true, bounds).pos, [0.0, 0.0]);
        assert_eq!(d.update_with_pointer([900.0, 900.0], false, true, true, bounds).pos, [300.0, 240.0]);
        assert!(!d.update_with_pointer([300.0, 240.0], false, false, true, bounds).dragging);
    }
}
