//! Pure state machine for shape-agnostic Drag & Drop interactions.

use super::{DndItemId, DropZoneId, DropZoneSpec};
use crate::wrapper::layout::Rect;
use std::cell::Cell;

thread_local! {
    static ACTIVE_DND_COUNT: Cell<usize> = const { Cell::new(0) };
}

/// Returns `true` while any [`DndState`] currently has an active drag in flight.
#[inline]
pub fn is_any_dragging() -> bool {
    ACTIVE_DND_COUNT.with(|c| c.get() > 0)
}

fn inc_dnd_active() {
    ACTIVE_DND_COUNT.with(|c| c.set(c.get().saturating_add(1)));
}

fn dec_dnd_active() {
    ACTIVE_DND_COUNT.with(|c| c.set(c.get().saturating_sub(1)));
}

/// Emitted when an item is dropped into a valid [`DropZoneSpec`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DropEvent {
    pub item_id: DndItemId,
    pub from_zone: Option<DropZoneId>,
    pub to_zone: DropZoneId,
    pub index: usize,
}

/// Emitted when an idle DnD item receives a secondary (right-button) click.
/// Carries the item's screen-space `rect` so callers can anchor any external popup or action.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DndContextClick {
    pub item_id: DndItemId,
    pub zone_id: DropZoneId,
    pub rect: Rect,
}

/// Per-frame outcome returned by [`crate::wrapper::dnd::DndBoard::draw_scene_ex`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DndBoardResult {
    pub dropped: Option<DropEvent>,
    pub context_click: Option<DndContextClick>,
}

/// Active in-flight drag payload.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActiveDrag {
    pub item_id: DndItemId,
    pub from_zone: Option<DropZoneId>,
    pub from_index: usize,
    pub grab_offset: [f32; 2],
    pub cursor: [f32; 2],
    pub item_size: [f32; 2],
}

/// Stateful Drag & Drop controller shared across a scene's drop zones.
#[derive(Debug, Default)]
pub struct DndState {
    active: Option<ActiveDrag>,
    hovered_zone: Option<DropZoneId>,
    hovered_index: usize,
}

impl Drop for DndState {
    fn drop(&mut self) {
        if self.active.is_some() {
            dec_dnd_active();
        }
    }
}

impl DndState {
    pub const fn new() -> Self {
        Self {
            active: None,
            hovered_zone: None,
            hovered_index: 0,
        }
    }

    #[inline]
    pub const fn is_dragging(&self) -> bool {
        self.active.is_some()
    }

    #[inline]
    pub const fn active(&self) -> Option<ActiveDrag> {
        self.active
    }

    #[inline]
    pub const fn hovered_zone(&self) -> Option<DropZoneId> {
        self.hovered_zone
    }

    #[inline]
    pub const fn hovered_index(&self) -> usize {
        self.hovered_index
    }

    /// Begins dragging `item_id` from `from_zone` at slot `from_index`.
    pub fn begin_drag(
        &mut self,
        item_id: DndItemId,
        from_zone: Option<DropZoneId>,
        from_index: usize,
        cursor: [f32; 2],
        item_origin: [f32; 2],
        item_size: [f32; 2],
    ) {
        if self.active.is_none() {
            inc_dnd_active();
        }
        self.active = Some(ActiveDrag {
            item_id,
            from_zone,
            from_index,
            grab_offset: [cursor[0] - item_origin[0], cursor[1] - item_origin[1]],
            cursor,
            item_size,
        });
        self.hovered_zone = from_zone;
        self.hovered_index = from_index;
    }

    /// Cancels any active drag without emitting a [`DropEvent`].
    pub fn cancel(&mut self) {
        if self.active.take().is_some() {
            dec_dnd_active();
        }
        self.hovered_zone = None;
        self.hovered_index = 0;
    }

    /// Updates cursor position and resolves which zone (if any) can accept the dragged item.
    pub fn update_hover(
        &mut self,
        cursor: [f32; 2],
        zones: &[DropZoneSpec],
        zone_item_count: impl Fn(DropZoneId) -> usize,
        mut zone_insertion_index: impl FnMut(&DropZoneSpec, [f32; 2]) -> usize,
    ) {
        let Some(active) = &mut self.active else {
            self.hovered_zone = None;
            self.hovered_index = 0;
            return;
        };
        active.cursor = cursor;
        let from_zone = active.from_zone;

        self.hovered_zone = None;
        self.hovered_index = 0;

        for zone in zones {
            if !zone.shape.contains(cursor) {
                continue;
            }
            let same_zone = from_zone == Some(zone.id);
            if same_zone && !zone.reorder {
                // Still allow hovering the origin zone without reordering (no-op drop).
                self.hovered_zone = Some(zone.id);
                self.hovered_index = zone_item_count(zone.id);
                return;
            }
            if !same_zone && let Some(limit) = zone.max_items && zone_item_count(zone.id) >= limit {
                continue;
            }
            self.hovered_zone = Some(zone.id);
            self.hovered_index = if zone.reorder {
                zone_insertion_index(zone, cursor)
            } else {
                zone_item_count(zone.id)
            };
            return;
        }
    }

    /// Completes the active drag on pointer release, returning a [`DropEvent`] if dropped on an
    /// eligible zone (and either moved across zones or reordered within the same zone).
    pub fn finish(&mut self, zones: &[DropZoneSpec]) -> Option<DropEvent> {
        let active = self.active.take()?;
        dec_dnd_active();
        let to_zone = self.hovered_zone.take()?;
        let index = self.hovered_index;
        self.hovered_index = 0;

        let same_zone = active.from_zone == Some(to_zone);
        if same_zone {
            let allows_reorder = zones
                .iter()
                .find(|z| z.id == to_zone)
                .is_some_and(|z| z.reorder);
            if !allows_reorder || index == active.from_index {
                return None;
            }
        }

        Some(DropEvent {
            item_id: active.item_id,
            from_zone: active.from_zone,
            to_zone,
            index,
        })
    }
}
