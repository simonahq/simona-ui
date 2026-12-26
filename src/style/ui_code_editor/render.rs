use crate::backend::syntax::SyntaxTokenizer;
use crate::style::colors::apply_alpha;
use imgui::Ui;

use super::palette::SyntaxPalette;

pub(super) struct GutterContext {
    pub(super) start: [f32; 2],
    pub(super) gutter_w: f32,
    pub(super) inner_h: f32,
    pub(super) pad_x: f32,
    pub(super) pad_y: f32,
    pub(super) line_h: f32,
    pub(super) digit_w: f32,
    pub(super) first_vis: usize,
    pub(super) last_vis: usize,
    pub(super) active_row: Option<usize>,
    pub(super) gutter_bg: [f32; 4],
    pub(super) border: [f32; 4],
    pub(super) line_number: [f32; 4],
    pub(super) active_number: [f32; 4],
}

pub(super) fn draw_gutter(ui: &Ui, ctx: GutterContext) {
    let dl = ui.get_window_draw_list();
    dl.add_rect(
        ctx.start,
        [ctx.start[0] + ctx.gutter_w, ctx.start[1] + ctx.inner_h],
        ctx.gutter_bg,
    )
    .filled(true)
    .build();
    dl.add_line(
        [ctx.start[0] + ctx.gutter_w, ctx.start[1]],
        [ctx.start[0] + ctx.gutter_w, ctx.start[1] + ctx.inner_h],
        ctx.border,
    )
    .thickness(1.0)
    .build();

    let mut num_buf = [0u8; 20];
    for idx in ctx.first_vis..ctx.last_vis {
        let label = format_usize(idx + 1, &mut num_buf);
        let label_w = label.len() as f32 * ctx.digit_w;
        let x = (ctx.start[0] + ctx.gutter_w - ctx.pad_x - label_w).round();
        let y = (ctx.start[1] + ctx.pad_y + idx as f32 * ctx.line_h).round();
        let num_col = if ctx.active_row == Some(idx) {
            ctx.active_number
        } else {
            ctx.line_number
        };
        dl.add_text([x, y], num_col, label);
    }
}

pub(super) struct HighlightContext<'a> {
    pub(super) source: &'a str,
    pub(super) tokenizer: &'a dyn SyntaxTokenizer,
    pub(super) syntax: &'a SyntaxPalette,
    pub(super) start: [f32; 2],
    pub(super) gutter_w: f32,
    pub(super) editor_w: f32,
    pub(super) view_h: f32,
    pub(super) pad_x: f32,
    pub(super) pad_y: f32,
    pub(super) line_h: f32,
    pub(super) scroll_y: f32,
    pub(super) first_vis: usize,
    pub(super) last_vis: usize,
    pub(super) active_row: Option<usize>,
    pub(super) caret_draw: Option<([f32; 2], f32)>,
    pub(super) scale: f32,
}

/// Resolves the byte offset of `tok_text` inside `line` without `unsafe`, falling back to
/// `fallback` if a custom tokenizer emits a non-subslice string.
#[inline]
pub(super) fn resolve_token_offset(line: &str, tok_text: &str, fallback: usize) -> usize {
    let base = line.as_ptr() as usize;
    let end = base + line.len();
    let ptr = tok_text.as_ptr() as usize;
    if ptr >= base && ptr <= end {
        let offset = ptr - base;
        if line.is_char_boundary(offset) {
            return offset;
        }
    }
    fallback.min(line.len())
}

/// Token X cursor that computes exact prefix width (`CalcTextSize(&line[..tok_start])`) on
/// normal lines so rounded token advances never accumulate drift relative to ImGui's caret
/// and selection, while falling back to O(N) incremental advances on huge single-line buffers
/// (`> 512` bytes) to prevent O(N^2) frame spikes.
pub(super) struct LineCursor {
    origin_x: f32,
    x: f32,
    prev_end: usize,
}

const EXACT_PREFIX_LIMIT_BYTES: usize = 512;

impl LineCursor {
    #[inline]
    pub(super) const fn new(origin_x: f32) -> Self {
        Self {
            origin_x,
            x: origin_x,
            prev_end: 0,
        }
    }

    /// Returns the rounded screen X for `tok_text` starting at `tok_start` in `line`.
    #[inline]
    pub(super) fn advance(&mut self, ui: &Ui, line: &str, tok_start: usize, tok_text: &str) -> f32 {
        let draw_x = if line.len() <= EXACT_PREFIX_LIMIT_BYTES {
            let prefix_w = if tok_start == 0 {
                0.0
            } else {
                ui.calc_text_size(&line[..tok_start])[0]
            };
            (self.origin_x + prefix_w).round()
        } else {
            if tok_start > self.prev_end {
                self.x += ui.calc_text_size(&line[self.prev_end..tok_start])[0];
            }
            let x = self.x.round();
            if !tok_text.is_empty() {
                self.x += ui.calc_text_size(tok_text)[0];
            }
            x
        };
        self.prev_end = (tok_start + tok_text.len()).min(line.len());
        draw_x
    }
}

pub(super) fn draw_highlighted_layer(ui: &Ui, ctx: HighlightContext<'_>) {
    let text_origin_x = ctx.start[0] + ctx.gutter_w + ctx.pad_x;
    let text_origin_y = ctx.start[1] + ctx.pad_y;
    let clip_min = [ctx.start[0] + ctx.gutter_w, ctx.start[1] + ctx.scroll_y];
    let clip_max = [
        ctx.start[0] + ctx.gutter_w + ctx.editor_w,
        ctx.start[1] + ctx.scroll_y + ctx.view_h,
    ];

    let dl = ui.get_window_draw_list();
    dl.with_clip_rect_intersect(clip_min, clip_max, || {
        if let Some(row) = ctx.active_row {
            let y0 = (text_origin_y + row as f32 * ctx.line_h).round();
            dl.add_rect(
                [ctx.start[0] + ctx.gutter_w + 1.0, y0],
                [ctx.start[0] + ctx.gutter_w + ctx.editor_w, y0 + ctx.line_h],
                apply_alpha(ctx.syntax.active_line),
            )
            .filled(true)
            .build();
        }

        let mut in_block = false;
        for (line_idx, raw_line) in ctx.source.split('\n').enumerate() {
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            if line_idx < ctx.first_vis {
                in_block = ctx.tokenizer.tokenize_line(line, in_block, &mut |_| {});
                continue;
            }
            if line_idx >= ctx.last_vis {
                break;
            }
            let y = (text_origin_y + line_idx as f32 * ctx.line_h).round();
            let mut cursor = LineCursor::new(text_origin_x);
            in_block = ctx.tokenizer.tokenize_line(line, in_block, &mut |tok| {
                let tok_start = resolve_token_offset(line, tok.text, cursor.prev_end);
                let x = cursor.advance(ui, line, tok_start, tok.text);
                if !tok.text.is_empty() {
                    dl.add_text([x, y], apply_alpha(ctx.syntax.color_for(tok.kind)), tok.text);
                }
            });
        }

        if let Some(([cx, cy], alpha)) = ctx.caret_draw {
            let mut col = ctx.syntax.caret;
            col[3] *= alpha;
            dl.add_rect(
                [cx, cy],
                [cx + 2.0 * ctx.scale, cy + ctx.line_h],
                apply_alpha(col),
            )
            .filled(true)
            .rounding(1.0)
            .build();
        }
    });
}

fn format_usize(mut n: usize, buf: &mut [u8; 20]) -> &str {
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    std::str::from_utf8(&buf[i..]).unwrap_or("0")
}
