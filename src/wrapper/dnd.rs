//! Modular Drag & Drop scene wrapper built on [`crate::backend::dnd`] and [`crate::style::ui_dnd`].

pub use crate::backend::dnd::{DndBoardResult, DndContextClick};

use crate::backend::dnd::{DndItemId, DndState, DropEvent, DropZoneId, DropZoneSpec};
use crate::backend::draggable;
use crate::style::icons::IconKind;
use crate::style::metrics::UiMetrics;
use crate::style::ui_dnd;
use crate::wrapper::layout::Rect;
use imgui::{Key, MouseButton, Ui};

/// Item descriptor passed each frame into [`DndBoard::draw_scene`] / [`DndBoard::draw_scene_ex`].
#[derive(Debug, Clone, Copy)]
pub struct DndItem<'a> {
    pub id: DndItemId,
    pub label: &'a str,
    pub icon: Option<IconKind>,
    pub zone: DropZoneId,
    /// Optional explicit `[width, height]`. When `None`, derived from `default_chip_size_with_icon`.
    pub size: Option<[f32; 2]>,
}

impl<'a> DndItem<'a> {
    pub const fn new(id: DndItemId, label: &'a str, zone: DropZoneId) -> Self {
        Self {
            id,
            label,
            icon: None,
            zone,
            size: None,
        }
    }

    /// Creates an icon-only DnD item (empty label + [`IconKind`]).
    pub const fn icon_only(id: DndItemId, icon: IconKind, zone: DropZoneId) -> Self {
        Self {
            id,
            label: "",
            icon: Some(icon),
            zone,
            size: None,
        }
    }

    pub const fn with_icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    pub const fn with_size(mut self, size: [f32; 2]) -> Self {
        self.size = Some(size);
        self
    }

    #[inline]
    fn resolved_size(&self, ui: &Ui) -> [f32; 2] {
        self.size
            .unwrap_or_else(|| ui_dnd::default_chip_size_with_icon(ui, self.label, self.icon))
    }
}

struct PendingDrag {
    id: DndItemId,
    from_zone: DropZoneId,
    from_index: usize,
    origin: [f32; 2],
    size: [f32; 2],
}

struct ZoneDrawCtx {
    scale: f32,
    is_dragging: bool,
    hovered_zone: Option<DropZoneId>,
    hovered_index: usize,
    active_id: Option<DndItemId>,
    can_start: bool,
    left_clicked: bool,
    right_clicked: bool,
}

/// Reusable Drag & Drop board that caches per-frame layout scratch buffers to avoid heap churn.
#[derive(Debug, Default)]
pub struct DndBoard {
    pub state: DndState,
    slot_sizes: Vec<[f32; 2]>,
    slot_rects: Vec<Rect>,
    zone_indices: Vec<usize>,
}

impl DndBoard {
    pub fn new() -> Self {
        Self::default()
    }

    /// Renders a Drag & Drop scene with default styled chips around/inside an arbitrary
    /// caller-drawn object (`draw_object`). Returns `Some(DropEvent)` when an item is dropped.
    pub fn draw_scene(
        &mut self,
        ui: &Ui,
        bounds: Rect,
        zones: &[DropZoneSpec],
        items: &[DndItem<'_>],
        draw_object: impl FnOnce(&Ui, Rect),
    ) -> Option<DropEvent> {
        self.draw_scene_ex(ui, bounds, zones, items, draw_object)
            .dropped
    }

    /// Renders a Drag & Drop scene with a custom item & ghost renderer.
    pub fn draw_scene_with(
        &mut self,
        ui: &Ui,
        bounds: Rect,
        zones: &[DropZoneSpec],
        items: &[DndItem<'_>],
        draw_object: impl FnOnce(&Ui, Rect),
        render_item: impl FnMut(&Ui, Rect, &DndItem<'_>, bool, bool),
    ) -> Option<DropEvent> {
        self.draw_scene_with_ex(ui, bounds, zones, items, draw_object, render_item)
            .dropped
    }

    /// Extended scene renderer returning both [`DropEvent`] and right-click [`DndContextClick`]
    /// so callers can attach any external action or popup without hardcoding menus inside DnD.
    pub fn draw_scene_ex(
        &mut self,
        ui: &Ui,
        bounds: Rect,
        zones: &[DropZoneSpec],
        items: &[DndItem<'_>],
        draw_object: impl FnOnce(&Ui, Rect),
    ) -> DndBoardResult {
        self.draw_scene_with_ex(
            ui,
            bounds,
            zones,
            items,
            draw_object,
            |ui, rect, item, hovered, ghost| {
                ui_dnd::draw_dnd_chip_with_icon(ui, rect, item.label, item.icon, hovered, ghost);
            },
        )
    }

    /// Extended scene renderer with a custom item & ghost renderer.
    pub fn draw_scene_with_ex(
        &mut self,
        ui: &Ui,
        bounds: Rect,
        zones: &[DropZoneSpec],
        items: &[DndItem<'_>],
        draw_object: impl FnOnce(&Ui, Rect),
        mut render_item: impl FnMut(&Ui, Rect, &DndItem<'_>, bool, bool),
    ) -> DndBoardResult {
        // 1. Draw the caller's underlying object (silhouette, polygon, card, etc.).
        draw_object(ui, bounds);

        let scale = UiMetrics::default().scale;
        let mouse = ui.io().mouse_pos;
        let left_clicked = ui.is_mouse_clicked(MouseButton::Left);
        let right_clicked = ui.is_mouse_clicked(MouseButton::Right);
        let down = ui.is_mouse_down(MouseButton::Left);
        let can_start =
            ui.is_window_hovered() && !ui.is_any_item_active() && !draggable::is_any_dragging();

        if self.state.is_dragging() && ui.is_key_pressed(Key::Escape) {
            self.state.cancel();
        }

        // 2. If dragging, update hovered zone & insertion slot using cached scratch buffers.
        if self.state.is_dragging() {
            self.update_active_hover(ui, zones, items, mouse, scale);
        }

        let ctx = ZoneDrawCtx {
            scale,
            is_dragging: self.state.is_dragging(),
            hovered_zone: self.state.hovered_zone(),
            hovered_index: self.state.hovered_index(),
            active_id: self.state.active().map(|a| a.item_id),
            can_start,
            left_clicked,
            right_clicked,
        };

        // 3. Draw every drop zone and its assigned items with ImGui hitboxes.
        let saved_cursor = ui.cursor_pos();
        let (mut start_drag, mut context_click) = (None, None);
        for zone in zones {
            let (zd, zc) = self.draw_zone_items(ui, zone, items, &ctx, &mut render_item);
            start_drag = start_drag.or(zd);
            context_click = context_click.or(zc);
        }
        ui.set_cursor_pos(saved_cursor);

        let just_started = start_drag.is_some();
        if let Some(p) = start_drag {
            self.state
                .begin_drag(p.id, Some(p.from_zone), p.from_index, mouse, p.origin, p.size);
            context_click = None;
        }

        // 4. Render dragged ghost under cursor above all windows.
        let can_finish = !just_started && !down;
        let dropped =
            self.draw_active_ghost(ui, zones, items, mouse, can_finish, &mut render_item);
        DndBoardResult { dropped, context_click }
    }

    fn update_active_hover(
        &mut self,
        ui: &Ui,
        zones: &[DropZoneSpec],
        items: &[DndItem<'_>],
        mouse: [f32; 2],
        scale: f32,
    ) {
        let active_id = self.state.active().map(|a| a.item_id);
        let slot_sizes = &mut self.slot_sizes;
        let slot_rects = &mut self.slot_rects;
        self.state.update_hover(
            mouse,
            zones,
            |zid| {
                items
                    .iter()
                    .filter(|it| it.zone == zid && Some(it.id) != active_id)
                    .count()
            },
            |zone, cursor| {
                slot_sizes.clear();
                for it in items {
                    if it.zone == zone.id && Some(it.id) != active_id {
                        slot_sizes.push(it.resolved_size(ui));
                    }
                }
                zone.compute_slot_rects_scaled(scale, slot_sizes, slot_rects);
                zone.insertion_index(cursor, slot_rects)
            },
        );
    }

    fn draw_zone_items(
        &mut self,
        ui: &Ui,
        zone: &DropZoneSpec,
        items: &[DndItem<'_>],
        ctx: &ZoneDrawCtx,
        render_item: &mut impl FnMut(&Ui, Rect, &DndItem<'_>, bool, bool),
    ) -> (Option<PendingDrag>, Option<DndContextClick>) {
        let z_hovered = ctx.is_dragging && ctx.hovered_zone == Some(zone.id);
        ui_dnd::draw_drop_shape(ui, &zone.shape, ctx.is_dragging, z_hovered);

        self.zone_indices.clear();
        self.slot_sizes.clear();
        for (idx, it) in items.iter().enumerate() {
            if it.zone == zone.id && Some(it.id) != ctx.active_id {
                self.zone_indices.push(idx);
                self.slot_sizes.push(it.resolved_size(ui));
            }
        }

        zone.compute_slot_rects_scaled(ctx.scale, &self.slot_sizes, &mut self.slot_rects);

        let mut start_drag = None;
        let mut context_click = None;
        for (slot_i, &item_idx) in self.zone_indices.iter().enumerate() {
            let rect = self.slot_rects[slot_i];
            let item = &items[item_idx];
            ui.set_cursor_screen_pos(rect.min());
            let _id = ui.push_id_int(item.id.0 as i32);
            let _ = ui.invisible_button("##dnd_chip", rect.size());
            let item_hovered = !ctx.is_dragging && ctx.can_start && ui.is_item_hovered();
            let item_activated = !ctx.is_dragging
                && ctx.can_start
                && (ui.is_item_activated() || (item_hovered && ctx.left_clicked));
            render_item(ui, rect, item, item_hovered, false);

            if item_activated && start_drag.is_none() {
                start_drag = Some(PendingDrag {
                    id: item.id,
                    from_zone: zone.id,
                    from_index: slot_i,
                    origin: rect.min(),
                    size: rect.size(),
                });
            } else if item_hovered
                && ctx.right_clicked
                && start_drag.is_none()
                && context_click.is_none()
            {
                context_click = Some(DndContextClick {
                    item_id: item.id,
                    zone_id: zone.id,
                    rect,
                });
            }
        }

        if z_hovered && zone.reorder {
            ui_dnd::draw_insertion_marker(ui, zone, &self.slot_rects, ctx.hovered_index);
        }

        (start_drag, context_click)
    }

    fn draw_active_ghost(
        &mut self,
        ui: &Ui,
        zones: &[DropZoneSpec],
        items: &[DndItem<'_>],
        mouse: [f32; 2],
        can_finish: bool,
        render_item: &mut impl FnMut(&Ui, Rect, &DndItem<'_>, bool, bool),
    ) -> Option<DropEvent> {
        let act = self.state.active()?;
        if let Some(item) = items.iter().find(|it| it.id == act.item_id) {
            let ghost_rect = Rect::new(
                (mouse[0] - act.grab_offset[0]).round(),
                (mouse[1] - act.grab_offset[1]).round(),
                act.item_size[0],
                act.item_size[1],
            );
            render_item(ui, ghost_rect, item, true, true);
        }

        if can_finish {
            self.state.finish(zones)
        } else {
            None
        }
    }
}
