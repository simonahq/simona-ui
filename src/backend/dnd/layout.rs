//! Slot layout and insertion-index calculation for [`DropZoneSpec`].

use super::{DropZoneSpec, ZoneAlign, ZoneLayout};
use crate::wrapper::layout::Rect;

impl DropZoneSpec {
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
