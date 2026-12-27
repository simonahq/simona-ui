//! Shape-agnostic Drag & Drop backend (hit zones, slot layout, and drag state machine).

mod shape;
mod state;

pub use shape::DropShape;
pub use state::{
    ActiveDrag, DndBoardResult, DndContextClick, DndState, DropEvent, is_any_dragging,
};

use crate::wrapper::layout::Rect;

/// Identifier for a draggable payload item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DndItemId(pub u64);

/// Identifier for a receiving drop zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DropZoneId(pub u64);

/// Primary stacking direction for items placed inside a [`DropZoneSpec`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ZoneLayout {
    #[default]
    Vertical,
    Horizontal,
    /// Horizontal flow that automatically wraps onto new rows when items exceed zone width
    /// or `max_per_line`.
    Wrap,
}

/// Alignment along a zone's main or cross axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ZoneAlign {
    #[default]
    Start,
    Center,
    End,
}

/// Declarative definition of a drop zone's hit shape, placement, and stacking rules.
#[derive(Debug, Clone)]
pub struct DropZoneSpec {
    pub id: DropZoneId,
    pub shape: DropShape,
    /// Optional explicit origin point for item layout. When `None`, derived from `shape.bounds()`.
    pub anchor: Option<[f32; 2]>,
    pub layout: ZoneLayout,
    /// Alignment along the primary stacking axis (`Y` for `Vertical`, `X` for `Horizontal`/`Wrap`).
    pub main_align: ZoneAlign,
    /// Alignment along the perpendicular axis (`X` for `Vertical`, `Y` for `Horizontal`/`Wrap`).
    pub cross_align: ZoneAlign,
    pub padding: f32,
    /// Spacing between items along the primary axis (in logical pixels before UI scale).
    pub gap: f32,
    /// Optional spacing between wrapped rows (defaults to `gap` when `None`).
    pub cross_gap: Option<f32>,
    /// Optional cap on items per row in [`ZoneLayout::Wrap`].
    pub max_per_line: Option<usize>,
    pub max_items: Option<usize>,
    pub reorder: bool,
}

impl DropZoneSpec {
    pub fn new(id: DropZoneId, shape: DropShape) -> Self {
        Self {
            id,
            shape,
            anchor: None,
            layout: ZoneLayout::Vertical,
            main_align: ZoneAlign::Center,
            cross_align: ZoneAlign::Center,
            padding: 8.0,
            gap: 6.0,
            cross_gap: None,
            max_per_line: None,
            max_items: None,
            reorder: true,
        }
    }

    pub fn with_anchor(mut self, anchor: [f32; 2]) -> Self {
        self.anchor = Some(anchor);
        self
    }

    pub fn with_layout(mut self, layout: ZoneLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Sets both `main_align` and `cross_align` to `align` (preserves symmetric default).
    pub fn with_align(mut self, align: ZoneAlign) -> Self {
        self.main_align = align;
        self.cross_align = align;
        self
    }

    /// Sets alignment along the primary stacking axis without changing `cross_align`.
    pub fn with_main_align(mut self, align: ZoneAlign) -> Self {
        self.main_align = align;
        self
    }

    /// Sets alignment along the perpendicular axis without changing `main_align`.
    pub fn with_cross_align(mut self, align: ZoneAlign) -> Self {
        self.cross_align = align;
        self
    }

    pub fn with_padding(mut self, padding: f32) -> Self {
        self.padding = padding.max(0.0);
        self
    }

    pub fn with_gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    pub fn with_cross_gap(mut self, cross_gap: f32) -> Self {
        self.cross_gap = Some(cross_gap.max(0.0));
        self
    }

    /// Caps the number of items per row when using [`ZoneLayout::Wrap`].
    pub fn with_max_per_line(mut self, limit: usize) -> Self {
        self.max_per_line = Some(limit.max(1));
        self
    }

    pub fn with_max_items(mut self, limit: usize) -> Self {
        self.max_items = Some(limit);
        self
    }

    pub fn with_reorder(mut self, reorder: bool) -> Self {
        self.reorder = reorder;
        self
    }

    /// Computes screen-space rectangles for items currently assigned to this zone into `out`.
    pub fn compute_slot_rects(&self, item_sizes: &[[f32; 2]], out: &mut Vec<Rect>) {
        self.compute_slot_rects_scaled(1.0, item_sizes, out);
    }

    /// Computes screen-space rectangles with `padding` and `gap` scaled by `scale`.
    pub fn compute_slot_rects_scaled(
        &self,
        scale: f32,
        item_sizes: &[[f32; 2]],
        out: &mut Vec<Rect>,
    ) {
        out.clear();
        if item_sizes.is_empty() {
            return;
        }
        let s = scale.max(0.0);
        let pad = self.padding * s;
        let gap = self.gap * s;
        let cross_gap = self.cross_gap.unwrap_or(self.gap) * s;
        let bounds = self.shape.bounds();
        let inner = Rect::new(
            bounds.x + pad,
            bounds.y + pad,
            (bounds.w - pad * 2.0).max(0.0),
            (bounds.h - pad * 2.0).max(0.0),
        );

        let total_gap = gap * (item_sizes.len().saturating_sub(1) as f32);
        match self.layout {
            ZoneLayout::Vertical => {
                let total_h: f32 = item_sizes.iter().map(|sz| sz[1]).sum::<f32>() + total_gap;
                let mut cur_y = match self.anchor {
                    Some([_, ay]) => align_anchor(ay, total_h, self.main_align),
                    None => align_span(inner.y, inner.h, total_h, self.main_align),
                };
                for &[w, h] in item_sizes {
                    let x = match self.anchor {
                        Some([ax, _]) => align_anchor(ax, w, self.cross_align),
                        None => align_span(inner.x, inner.w, w, self.cross_align),
                    };
                    out.push(Rect::new(x.round(), cur_y.round(), w, h));
                    cur_y += h + gap;
                }
            }
            ZoneLayout::Horizontal => {
                let total_w: f32 = item_sizes.iter().map(|sz| sz[0]).sum::<f32>() + total_gap;
                let mut cur_x = match self.anchor {
                    Some([ax, _]) => align_anchor(ax, total_w, self.main_align),
                    None => align_span(inner.x, inner.w, total_w, self.main_align),
                };
                for &[w, h] in item_sizes {
                    let y = match self.anchor {
                        Some([_, ay]) => align_anchor(ay, h, self.cross_align),
                        None => align_span(inner.y, inner.h, h, self.cross_align),
                    };
                    out.push(Rect::new(cur_x.round(), y.round(), w, h));
                    cur_x += w + gap;
                }
            }
            ZoneLayout::Wrap => {
                self.compute_wrap_rects(item_sizes, inner, gap, cross_gap, out);
            }
        }
    }

    fn compute_wrap_rects(
        &self,
        item_sizes: &[[f32; 2]],
        inner: Rect,
        gap: f32,
        cross_gap: f32,
        out: &mut Vec<Rect>,
    ) {
        let max_w = inner.w;
        let max_per_line = self.max_per_line;

        // Pass 1: compute total block height across all wrapped rows without heap allocations.
        let mut total_h = 0.0f32;
        let mut row_count = 0usize;
        let mut i = 0;
        while i < item_sizes.len() {
            let (end, _row_w, row_h) = next_wrap_row(item_sizes, i, max_w, gap, max_per_line);
            if row_count > 0 {
                total_h += cross_gap;
            }
            total_h += row_h;
            row_count += 1;
            i = end;
        }

        // Pass 2: emit slot rects row by row.
        let mut cur_y = match self.anchor {
            Some([_, ay]) => align_anchor(ay, total_h, self.cross_align),
            None => align_span(inner.y, inner.h, total_h, self.cross_align),
        };
        let mut i = 0;
        while i < item_sizes.len() {
            let (end, row_w, row_h) = next_wrap_row(item_sizes, i, max_w, gap, max_per_line);
            let mut cur_x = match self.anchor {
                Some([ax, _]) => align_anchor(ax, row_w, self.main_align),
                None => align_span(inner.x, inner.w, row_w, self.main_align),
            };
            for &[w, h] in &item_sizes[i..end] {
                let y = align_span(cur_y, row_h, h, self.cross_align);
                out.push(Rect::new(cur_x.round(), y.round(), w, h));
                cur_x += w + gap;
            }
            cur_y += row_h + cross_gap;
            i = end;
        }
    }

    /// Computes the insertion slot index for `cursor` given the zone's current slot rectangles.
    pub fn insertion_index(&self, cursor: [f32; 2], slots: &[Rect]) -> usize {
        if slots.is_empty() {
            return 0;
        }
        match self.layout {
            ZoneLayout::Vertical => {
                for (i, slot) in slots.iter().enumerate() {
                    if cursor[1] < slot.y + slot.h * 0.5 {
                        return i;
                    }
                }
                slots.len()
            }
            ZoneLayout::Horizontal => {
                for (i, slot) in slots.iter().enumerate() {
                    if cursor[0] < slot.x + slot.w * 0.5 {
                        return i;
                    }
                }
                slots.len()
            }
            ZoneLayout::Wrap => wrap_insertion_index(cursor, slots),
        }
    }
}

#[inline]
fn align_span(origin: f32, span: f32, item: f32, align: ZoneAlign) -> f32 {
    match align {
        ZoneAlign::Start => origin,
        ZoneAlign::Center => (origin + (span - item) * 0.5).max(origin),
        ZoneAlign::End => (origin + span - item).max(origin),
    }
}

#[inline]
fn align_anchor(anchor: f32, item: f32, align: ZoneAlign) -> f32 {
    match align {
        ZoneAlign::Start => anchor,
        ZoneAlign::Center => anchor - item * 0.5,
        ZoneAlign::End => anchor - item,
    }
}

fn next_wrap_row(
    item_sizes: &[[f32; 2]],
    start: usize,
    max_w: f32,
    gap: f32,
    max_per_line: Option<usize>,
) -> (usize, f32, f32) {
    let mut row_w = 0.0f32;
    let mut row_h = 0.0f32;
    let mut end = start;
    while end < item_sizes.len() {
        let [w, h] = item_sizes[end];
        let count = end - start;
        let next_w = if count == 0 { w } else { row_w + gap + w };
        let exceeds_w = count > 0 && max_w > 0.0 && next_w > max_w + 0.5;
        let exceeds_count = count > 0 && max_per_line.is_some_and(|lim| count >= lim);
        if exceeds_w || exceeds_count {
            break;
        }
        row_w = next_w;
        row_h = row_h.max(h);
        end += 1;
    }
    (end, row_w, row_h)
}

fn wrap_insertion_index(cursor: [f32; 2], slots: &[Rect]) -> usize {
    // Group contiguous slots sharing the same row (within half a slot height) and pick the
    // row closest to `cursor[1]`, then resolve X insertion within that row.
    let mut best_row_start = 0usize;
    let mut best_row_end = 0usize;
    let mut best_dist = f32::MAX;

    let mut i = 0;
    while i < slots.len() {
        let row_y = slots[i].y;
        let mut row_top = row_y;
        let mut row_bot = slots[i].y + slots[i].h;
        let mut end = i + 1;
        while end < slots.len() && (slots[end].y - row_y).abs() <= slots[i].h * 0.5 {
            row_top = row_top.min(slots[end].y);
            row_bot = row_bot.max(slots[end].y + slots[end].h);
            end += 1;
        }
        let dist = if cursor[1] < row_top {
            row_top - cursor[1]
        } else if cursor[1] > row_bot {
            cursor[1] - row_bot
        } else {
            0.0
        };
        if dist < best_dist {
            best_dist = dist;
            best_row_start = i;
            best_row_end = end;
        }
        i = end;
    }

    for (idx, slot) in slots.iter().enumerate().take(best_row_end).skip(best_row_start) {
        if cursor[0] < slot.x + slot.w * 0.5 {
            return idx;
        }
    }
    best_row_end
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diamond_hit(pt: [f32; 2]) -> bool {
        (pt[0] - 50.0).abs() + (pt[1] - 50.0).abs() <= 20.0
    }

    #[test]
    fn drop_shapes_hit_test_rect_circle_polygon_and_custom() {
        let rect = DropShape::Rect(Rect::new(10.0, 20.0, 100.0, 40.0));
        assert!(rect.contains([50.0, 40.0]));
        assert!(!rect.contains([5.0, 40.0]));

        let circle = DropShape::Circle {
            center: [100.0, 100.0],
            radius: 30.0,
        };
        assert!(circle.contains([115.0, 100.0]));
        assert!(!circle.contains([135.0, 100.0]));

        let triangle = DropShape::Polygon(vec![[0.0, 100.0], [50.0, 0.0], [100.0, 100.0]]);
        assert!(triangle.contains([50.0, 60.0]));
        assert!(!triangle.contains([10.0, 10.0]));
        assert_eq!(triangle.bounds(), Rect::new(0.0, 0.0, 100.0, 100.0));

        let custom = DropShape::Custom {
            bounds: Rect::new(30.0, 30.0, 40.0, 40.0),
            hit: diamond_hit,
        };
        assert!(custom.contains([50.0, 50.0]));
        assert!(!custom.contains([31.0, 31.0]));
    }

    #[test]
    fn dnd_state_transfers_enforces_limit_and_reorders() {
        let z1 = DropZoneSpec::new(DropZoneId(1), DropShape::Rect(Rect::new(0.0, 0.0, 100.0, 100.0)))
            .with_reorder(true);
        let z2 = DropZoneSpec::new(
            DropZoneId(2),
            DropShape::Circle {
                center: [200.0, 50.0],
                radius: 40.0,
            },
        )
        .with_max_items(1);
        let zones = [z1, z2];

        let mut st = DndState::new();
        st.begin_drag(
            DndItemId(10),
            Some(DropZoneId(1)),
            0,
            [20.0, 20.0],
            [10.0, 10.0],
            [60.0, 24.0],
        );

        // Zone 2 is full (count == 1 == max_items) -> hover must reject zone 2.
        st.update_hover([200.0, 50.0], &zones, |z| usize::from(z == DropZoneId(2)), |_, _| 0);
        assert_eq!(st.hovered_zone(), None);

        // Zone 2 has space (count == 0) -> hover accepts and finish emits DropEvent.
        st.update_hover([200.0, 50.0], &zones, |_| 0, |_, _| 0);
        assert_eq!(st.hovered_zone(), Some(DropZoneId(2)));
        let ev = st.finish(&zones);
        assert_eq!(
            ev,
            Some(DropEvent {
                item_id: DndItemId(10),
                from_zone: Some(DropZoneId(1)),
                to_zone: DropZoneId(2),
                index: 0,
            })
        );

        // Reorder within zone 1 to a different index emits event; dropping at same index is a no-op.
        st.begin_drag(
            DndItemId(11),
            Some(DropZoneId(1)),
            1,
            [20.0, 80.0],
            [10.0, 70.0],
            [60.0, 24.0],
        );
        assert_eq!(st.finish(&zones), None);

        st.begin_drag(
            DndItemId(11),
            Some(DropZoneId(1)),
            1,
            [20.0, 80.0],
            [10.0, 70.0],
            [60.0, 24.0],
        );
        st.update_hover([20.0, 15.0], &zones, |_| 2, |_, _| 0);
        assert_eq!(
            st.finish(&zones),
            Some(DropEvent {
                item_id: DndItemId(11),
                from_zone: Some(DropZoneId(1)),
                to_zone: DropZoneId(1),
                index: 0,
            })
        );
    }

    #[test]
    fn vertical_main_and_cross_align_are_independent() {
        let zone = DropZoneSpec::new(
            DropZoneId(1),
            DropShape::Rect(Rect::new(0.0, 0.0, 200.0, 200.0)),
        )
        .with_layout(ZoneLayout::Vertical)
        .with_main_align(ZoneAlign::Start)
        .with_cross_align(ZoneAlign::End)
        .with_padding(10.0)
        .with_gap(6.0);

        let mut slots = Vec::new();
        zone.compute_slot_rects(&[[60.0, 24.0], [80.0, 24.0]], &mut slots);
        assert_eq!(slots.len(), 2);
        // Stacked top-down from inner.y = 10, right-aligned to inner.x + inner.w = 190.
        assert_eq!(slots[0], Rect::new(130.0, 10.0, 60.0, 24.0));
        assert_eq!(slots[1], Rect::new(110.0, 40.0, 80.0, 24.0));
    }

    #[test]
    fn wrap_layout_wraps_by_width_max_per_line_and_2d_insertion() {
        // inner.w = 160 (200 - 2*20); each chip is 60px + 10px gap -> 2 chips fit per row (130 <= 160), 3rd wraps.
        let zone = DropZoneSpec::new(
            DropZoneId(2),
            DropShape::Rect(Rect::new(0.0, 0.0, 200.0, 140.0)),
        )
        .with_layout(ZoneLayout::Wrap)
        .with_main_align(ZoneAlign::Start)
        .with_cross_align(ZoneAlign::Start)
        .with_padding(20.0)
        .with_gap(10.0);

        let mut slots = Vec::new();
        zone.compute_slot_rects(&[[60.0, 24.0]; 5], &mut slots);
        assert_eq!(slots.len(), 5);
        // Row 0: indices 0, 1 at y = 20
        assert_eq!(slots[0], Rect::new(20.0, 20.0, 60.0, 24.0));
        assert_eq!(slots[1], Rect::new(90.0, 20.0, 60.0, 24.0));
        // Row 1: indices 2, 3 at y = 54
        assert_eq!(slots[2], Rect::new(20.0, 54.0, 60.0, 24.0));
        assert_eq!(slots[3], Rect::new(90.0, 54.0, 60.0, 24.0));
        // Row 2: index 4 at y = 88
        assert_eq!(slots[4], Rect::new(20.0, 88.0, 60.0, 24.0));

        // 2D insertion index picks correct row and column.
        assert_eq!(zone.insertion_index([30.0, 30.0], &slots), 0);
        assert_eq!(zone.insertion_index([85.0, 30.0], &slots), 1);
        assert_eq!(zone.insertion_index([160.0, 30.0], &slots), 2);
        assert_eq!(zone.insertion_index([30.0, 64.0], &slots), 2);
        assert_eq!(zone.insertion_index([100.0, 64.0], &slots), 3);
        assert_eq!(zone.insertion_index([160.0, 96.0], &slots), 5);

        // max_per_line overrides width even when more chips would fit.
        let capped = zone.clone().with_max_per_line(1);
        capped.compute_slot_rects(&[[60.0, 24.0]; 2], &mut slots);
        assert_eq!(slots[0].y, 20.0);
        assert_eq!(slots[1].y, 54.0);
    }
}
