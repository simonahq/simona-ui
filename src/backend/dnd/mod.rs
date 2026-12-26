//! Shape-agnostic Drag & Drop backend (hit zones, slot layout, and drag state machine).

mod shape;
mod state;

pub use shape::DropShape;
pub use state::{ActiveDrag, DndState, DropEvent, is_any_dragging};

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
}

/// Alignment of stacked items within a [`DropZoneSpec`].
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
    pub align: ZoneAlign,
    pub padding: f32,
    pub gap: f32,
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
            align: ZoneAlign::Center,
            padding: 8.0,
            gap: 6.0,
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

    pub fn with_align(mut self, align: ZoneAlign) -> Self {
        self.align = align;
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
                    Some([_, ay]) => ay,
                    None => match self.align {
                        ZoneAlign::Start => inner.y,
                        ZoneAlign::Center => (inner.y + (inner.h - total_h) * 0.5).max(inner.y),
                        ZoneAlign::End => (inner.y + inner.h - total_h).max(inner.y),
                    },
                };
                for &[w, h] in item_sizes {
                    let x = match self.anchor {
                        Some([ax, _]) => match self.align {
                            ZoneAlign::Start => ax,
                            ZoneAlign::Center => ax - w * 0.5,
                            ZoneAlign::End => ax - w,
                        },
                        None => match self.align {
                            ZoneAlign::Start => inner.x,
                            ZoneAlign::Center => inner.x + (inner.w - w) * 0.5,
                            ZoneAlign::End => inner.x + inner.w - w,
                        },
                    };
                    out.push(Rect::new(x.round(), cur_y.round(), w, h));
                    cur_y += h + gap;
                }
            }
            ZoneLayout::Horizontal => {
                let total_w: f32 = item_sizes.iter().map(|sz| sz[0]).sum::<f32>() + total_gap;
                let mut cur_x = match self.anchor {
                    Some([ax, _]) => ax,
                    None => match self.align {
                        ZoneAlign::Start => inner.x,
                        ZoneAlign::Center => (inner.x + (inner.w - total_w) * 0.5).max(inner.x),
                        ZoneAlign::End => (inner.x + inner.w - total_w).max(inner.x),
                    },
                };
                for &[w, h] in item_sizes {
                    let y = match self.anchor {
                        Some([_, ay]) => match self.align {
                            ZoneAlign::Start => ay,
                            ZoneAlign::Center => ay - h * 0.5,
                            ZoneAlign::End => ay - h,
                        },
                        None => match self.align {
                            ZoneAlign::Start => inner.y,
                            ZoneAlign::Center => inner.y + (inner.h - h) * 0.5,
                            ZoneAlign::End => inner.y + inner.h - h,
                        },
                    };
                    out.push(Rect::new(cur_x.round(), y.round(), w, h));
                    cur_x += w + gap;
                }
            }
        }
    }

    /// Computes the insertion slot index for `cursor` given the zone's current slot rectangles.
    pub fn insertion_index(&self, cursor: [f32; 2], slots: &[Rect]) -> usize {
        for (i, slot) in slots.iter().enumerate() {
            let mid = match self.layout {
                ZoneLayout::Vertical => slot.y + slot.h * 0.5,
                ZoneLayout::Horizontal => slot.x + slot.w * 0.5,
            };
            let coord = match self.layout {
                ZoneLayout::Vertical => cursor[1],
                ZoneLayout::Horizontal => cursor[0],
            };
            if coord < mid {
                return i;
            }
        }
        slots.len()
    }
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
}
