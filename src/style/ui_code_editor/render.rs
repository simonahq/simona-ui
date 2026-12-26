use crate::backend::syntax::{SyntaxLanguage, for_each_token};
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

    let mut num_buf = [0u8; 16];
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
    pub(super) language: SyntaxLanguage,
    pub(super) syntax: &'a SyntaxPalette,
    pub(super) start: [f32; 2],
    pub(super) gutter_w: f32,
    pub(super) editor_w: f32,
    pub(super) view_h: f32,
    pub(super) pad_x: f32,
    pub(super) pad_y: f32,
    pub(super) line_h: f32,
    pub(super) char_w: f32,
    pub(super) scroll_y: f32,
    pub(super) first_vis: usize,
    pub(super) last_vis: usize,
    pub(super) active_row: Option<usize>,
    pub(super) caret_draw: Option<([f32; 2], f32)>,
    pub(super) scale: f32,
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
            let hover = crate::style::colors::active_theme().hover;
            let line_tint = [hover[0], hover[1], hover[2], hover[3] * 0.4];
            dl.add_rect(
                [ctx.start[0] + ctx.gutter_w + 1.0, y0],
                [ctx.start[0] + ctx.gutter_w + ctx.editor_w, y0 + ctx.line_h],
                crate::style::colors::apply_alpha(line_tint),
            )
            .filled(true)
            .build();
        }

        let mut in_block = false;
        for (line_idx, raw_line) in ctx.source.split('\n').enumerate() {
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            if line_idx < ctx.first_vis {
                in_block = for_each_token(line, ctx.language, in_block, |_| {});
                continue;
            }
            if line_idx >= ctx.last_vis {
                break;
            }
            let y = (text_origin_y + line_idx as f32 * ctx.line_h).round();
            let mut cur_x = text_origin_x;
            in_block = for_each_token(line, ctx.language, in_block, |tok| {
                if !tok.text.is_empty() {
                    dl.add_text([cur_x.round(), y], ctx.syntax.color_for(tok.kind), tok.text);
                    cur_x += if tok.text.is_ascii() && !tok.text.as_bytes().contains(&b'\t') {
                        tok.text.len() as f32 * ctx.char_w
                    } else {
                        ui.calc_text_size(tok.text)[0]
                    };
                }
            });
        }

        if let Some(([cx, cy], alpha)) = ctx.caret_draw {
            let mut col = ctx.syntax.caret;
            col[3] *= alpha;
            dl.add_rect([cx, cy], [cx + 2.0 * ctx.scale, cy + ctx.line_h], col)
                .filled(true)
                .rounding(1.0)
                .build();
        }
    });
}

fn format_usize(mut n: usize, buf: &mut [u8; 16]) -> &str {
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
