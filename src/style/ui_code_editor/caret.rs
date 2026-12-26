use imgui::{InputTextCallbackHandler, TextCallbackData, Ui};
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Default, Clone, Copy)]
struct EditorRuntime {
    last_cursor: usize,
    last_move_time: f64,
    /// Document-local caret X coordinate (relative to `start[0]`).
    caret_x: f32,
    /// Document-local caret Y coordinate (relative to `start[1]`).
    caret_y: f32,
    caret_initialized: bool,
    was_active: bool,
}

thread_local! {
    static STATES: RefCell<HashMap<i32, EditorRuntime>> = RefCell::new(HashMap::new());
}

pub(super) struct CaretTracker<'a> {
    pub(super) cursor_byte: &'a mut Option<usize>,
}

impl InputTextCallbackHandler for CaretTracker<'_> {
    fn on_always(&mut self, data: TextCallbackData) {
        *self.cursor_byte = Some(data.cursor_pos());
    }
}

pub(super) struct CaretContext<'a> {
    pub(super) id: i32,
    pub(super) source: &'a str,
    pub(super) is_active: bool,
    pub(super) cursor_byte: Option<usize>,
    pub(super) changed: bool,
    pub(super) start: [f32; 2],
    pub(super) view_w: f32,
    pub(super) view_h: f32,
    pub(super) gutter_w: f32,
    pub(super) pad_x: f32,
    pub(super) pad_y: f32,
    pub(super) line_h: f32,
    pub(super) scroll_x: f32,
    pub(super) scroll_y: f32,
    pub(super) scale: f32,
}

pub(super) struct CaretUpdate {
    pub(super) active_row: Option<usize>,
    pub(super) caret_draw: Option<([f32; 2], f32)>,
}

pub(super) fn update_caret(ui: &Ui, ctx: CaretContext<'_>) -> CaretUpdate {
    if !ctx.is_active {
        STATES.with(|states| {
            if let Some(st) = states.borrow_mut().get_mut(&ctx.id) {
                st.was_active = false;
            }
        });
        return CaretUpdate {
            active_row: None,
            caret_draw: None,
        };
    }

    let Some(pos) = ctx.cursor_byte else {
        STATES.with(|states| {
            if let Some(st) = states.borrow_mut().get_mut(&ctx.id) {
                st.was_active = false;
            }
        });
        return CaretUpdate {
            active_row: None,
            caret_draw: None,
        };
    };

    let clamped = pos.min(ctx.source.len());
    let prefix = safe_prefix(ctx.source, clamped);
    let row = prefix.bytes().filter(|&b| b == b'\n').count();
    let line_start = prefix.rfind('\n').map_or(0, |idx| idx + 1);
    let col_slice = &prefix[line_start..];
    let col_px = ui.calc_text_size(col_slice)[0];
    let local_x = ctx.gutter_w + ctx.pad_x + col_px;
    let local_y = ctx.pad_y + row as f32 * ctx.line_h;

    let now = ui.time();
    let dt = ui.io().delta_time.clamp(0.0, 0.05);

    let caret_draw = STATES.with(|states| {
        let mut map = states.borrow_mut();
        let st = map.entry(ctx.id).or_default();
        let moved = clamped != st.last_cursor || ctx.changed || !st.was_active;
        if moved {
            st.last_cursor = clamped;
            st.last_move_time = now;

            // Keep caret inside visible viewport when moving/typing.
            let sb = ui.clone_style().scrollbar_size;
            let scroll_view_h = (ctx.view_h - sb).max(ctx.line_h * 2.0);
            let top_margin = ctx.pad_y + ctx.line_h * 0.5;
            let bot_margin = scroll_view_h - ctx.line_h * 1.5;
            if local_y < ctx.scroll_y + top_margin {
                ui.set_scroll_y((local_y - ctx.pad_y).max(0.0));
            } else if local_y > ctx.scroll_y + bot_margin {
                ui.set_scroll_y((local_y - bot_margin).max(0.0));
            }

            let scroll_view_w = (ctx.view_w - ctx.gutter_w - sb - ctx.pad_x).max(80.0 * ctx.scale);
            let rel_x = col_px + ctx.pad_x;
            if rel_x < ctx.scroll_x + ctx.pad_x {
                ui.set_scroll_x((rel_x - ctx.pad_x).max(0.0));
            } else if rel_x > ctx.scroll_x + scroll_view_w - ctx.pad_x {
                ui.set_scroll_x((rel_x - scroll_view_w + ctx.pad_x * 2.0).max(0.0));
            }
        }

        // Interpolate in document-local space so scrolling or window motion never lags the caret.
        let dist = (local_x - st.caret_x).abs() + (local_y - st.caret_y).abs();
        if !st.caret_initialized || !st.was_active || dist > 360.0 * ctx.scale {
            st.caret_x = local_x;
            st.caret_y = local_y;
            st.caret_initialized = true;
        } else {
            let k = 1.0 - (-28.0 * dt).exp();
            st.caret_x += (local_x - st.caret_x) * k;
            st.caret_y += (local_y - st.caret_y) * k;
        }
        st.was_active = true;

        // Solid while typing or moving; smooth fade blink after 0.55s idle.
        let idle = (now - st.last_move_time).max(0.0);
        let caret_alpha = if idle < 0.55 {
            1.0
        } else {
            let phase = ((idle - 0.55) * std::f64::consts::TAU * 0.95).cos();
            (0.5 + 0.5 * phase as f32).clamp(0.12, 1.0)
        };
        Some((
            [(ctx.start[0] + st.caret_x).round(), (ctx.start[1] + st.caret_y).round()],
            caret_alpha,
        ))
    });

    CaretUpdate {
        active_row: Some(row),
        caret_draw,
    }
}

fn safe_prefix(s: &str, mut byte_idx: usize) -> &str {
    while byte_idx > 0 && !s.is_char_boundary(byte_idx) {
        byte_idx -= 1;
    }
    &s[..byte_idx]
}
