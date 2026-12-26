//! Reusable multiline code editor with viewport-culled line gutter, syntax highlighting,
//! smooth caret interpolation, active-line highlight, and automatic cursor-following scroll.

use crate::backend::syntax::{SyntaxLanguage, TokenKind, for_each_token};
use crate::style::colors::{SimonaTheme, hex};
use crate::style::metrics::{FontSet, UiMetrics};
use crate::style::ui_textfield::CodeEditorStyle;
use imgui::{
    InputTextCallbackHandler, InputTextFlags, InputTextMultilineCallback, StyleColor, StyleVar,
    TextCallbackData, Ui, WindowFlags,
};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

#[derive(Default, Clone, Copy)]
struct EditorRuntime {
    last_cursor: usize,
    last_move_time: f64,
    caret_x: f32,
    caret_y: f32,
    caret_initialized: bool,
    was_active: bool,
}

fn editor_states() -> &'static Mutex<HashMap<i32, EditorRuntime>> {
    static STATES: OnceLock<Mutex<HashMap<i32, EditorRuntime>>> = OnceLock::new();
    STATES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Color palette for syntax token categories derived from `SimonaTheme`.
#[derive(Debug, Clone, Copy)]
pub struct SyntaxPalette {
    pub plain: [f32; 4],
    pub keyword: [f32; 4],
    pub builtin: [f32; 4],
    pub string: [f32; 4],
    pub number: [f32; 4],
    pub comment: [f32; 4],
    pub function: [f32; 4],
    pub operator: [f32; 4],
    pub caret: [f32; 4],
}

impl SyntaxPalette {
    /// Builds a high-contrast syntax palette harmonized with `theme`.
    pub const fn from_theme(theme: &SimonaTheme) -> Self {
        Self {
            plain: theme.on_surface,
            keyword: hex(0xC4B5FD, 1.0),
            builtin: theme.warn,
            string: hex(0x6EE7B7, 1.0),
            number: hex(0xFDBA74, 1.0),
            comment: theme.outline,
            function: hex(0x93C5FD, 1.0),
            operator: theme.on_surface_variant,
            caret: theme.primary,
        }
    }

    #[inline]
    pub const fn color_for(&self, kind: TokenKind) -> [f32; 4] {
        match kind {
            TokenKind::Plain => self.plain,
            TokenKind::Keyword => self.keyword,
            TokenKind::Builtin => self.builtin,
            TokenKind::String => self.string,
            TokenKind::Number => self.number,
            TokenKind::Comment => self.comment,
            TokenKind::Function => self.function,
            TokenKind::Operator => self.operator,
        }
    }
}

/// Configuration for `draw_code_editor`.
#[derive(Debug, Clone, Copy)]
pub struct CodeEditorOptions {
    pub language: SyntaxLanguage,
    pub show_line_numbers: bool,
}

impl Default for CodeEditorOptions {
    fn default() -> Self {
        Self {
            language: SyntaxLanguage::Plain,
            show_line_numbers: true,
        }
    }
}

struct CaretTracker<'a> {
    cursor_byte: &'a mut Option<usize>,
}

impl InputTextCallbackHandler for CaretTracker<'_> {
    fn on_always(&mut self, data: TextCallbackData) {
        *self.cursor_byte = Some(data.cursor_pos());
    }
}

/// Renders a multiline code editor with synchronized gutter, live syntax highlighting,
/// smooth caret motion (solid while typing/moving), and automatic scroll-to-cursor.
/// Returns `true` when `source` was modified.
pub fn draw_code_editor(
    ui: &Ui,
    id: i32,
    source: &mut String,
    size: [f32; 2],
    fonts: &FontSet,
    theme: &SimonaTheme,
    opts: CodeEditorOptions,
) -> bool {
    let m = UiMetrics::default();
    let ed_style = CodeEditorStyle::from_theme(theme);
    let syntax = SyntaxPalette::from_theme(theme);
    let _id = ui.push_id_int(id);
    let _mono = fonts.push_mono_lg(ui);

    let line_h = ui.text_line_height();
    let pad_x = 12.0 * m.scale;
    let pad_y = 10.0 * m.scale;

    let mut line_count = 0usize;
    let mut max_line_chars = 0usize;
    for line in source.split('\n') {
        line_count += 1;
        max_line_chars = max_line_chars.max(line.len());
    }
    line_count = line_count.max(1);

    let char_w = ui.calc_text_size("M")[0].max(7.0);
    let gutter_w = if opts.show_line_numbers {
        let mut digits = 1usize;
        let mut n = line_count;
        while n >= 10 {
            n /= 10;
            digits += 1;
        }
        let digit_w = ui.calc_text_size("9")[0].max(char_w * 0.9);
        (digit_w * digits.max(3) as f32 + pad_x * 2.0).max(44.0 * m.scale)
    } else {
        0.0
    };
    let radius = theme.radius * m.scale;

    let _outer_bg = ui.push_style_color(StyleColor::ChildBg, ed_style.editor_bg);
    let _outer_round = ui.push_style_var(StyleVar::ChildRounding(radius));
    let _outer_pad = ui.push_style_var(StyleVar::WindowPadding([0.0, 0.0]));
    let _outer_border = ui.push_style_var(StyleVar::ChildBorderSize(0.0));

    let mut changed = false;

    ui.child_window("##simona_code_scroll")
        .size(size)
        .flags(WindowFlags::HORIZONTAL_SCROLLBAR)
        .build(|| {
            let content_w = ui.content_region_avail()[0].max(size[0]);
            let content_h = ui.content_region_avail()[1].max(size[1]);
            let inner_h = (line_count as f32 * line_h + pad_y * 2.0).max(content_h);
            let needed_editor_w = max_line_chars as f32 * char_w + pad_x * 4.0;
            let editor_w = (content_w - gutter_w).max(needed_editor_w).max(120.0);

            let scroll_y = ui.scroll_y();
            let scroll_x = ui.scroll_x();
            let first_vis = ((scroll_y - pad_y).max(0.0) / line_h).floor() as usize;
            let vis_rows = (size[1] / line_h).ceil() as usize + 3;
            let last_vis = (first_vis + vis_rows).min(line_count);

            let start = ui.cursor_screen_pos();

            // 1. Render interactive multiline input first so we know exact cursor position
            // for active-line highlighting and cursor-following auto-scroll.
            // When syntax highlighting is active, keep FrameBg and Text transparent so the
            // child InputTextMultiline draw list only composites the translucent selection
            // rectangle without covering the highlighted tokens drawn on the parent list.
            let highlight = opts.language != SyntaxLanguage::Plain;
            ui.set_cursor_pos([gutter_w, 0.0]);
            let frame_bg = if highlight {
                [0.0, 0.0, 0.0, 0.0]
            } else {
                ed_style.editor_bg
            };
            let _bg = ui.push_style_color(StyleColor::FrameBg, frame_bg);
            let text_col = if highlight {
                [0.0, 0.0, 0.0, 0.0]
            } else {
                ed_style.text
            };
            let _text = ui.push_style_color(StyleColor::Text, text_col);
            let _sel = ui.push_style_color(StyleColor::TextSelectedBg, theme.accent_soft);
            let _border = ui.push_style_var(StyleVar::FrameBorderSize(0.0));
            let _pad = ui.push_style_var(StyleVar::FramePadding([pad_x, pad_y]));
            let _rounding = ui.push_style_var(StyleVar::FrameRounding(0.0));

            let flags = InputTextFlags::ALLOW_TAB_INPUT | InputTextFlags::NO_HORIZONTAL_SCROLL;
            let mut cursor_byte: Option<usize> = None;
            changed = ui
                .input_text_multiline("##code_input", source, [editor_w, inner_h])
                .flags(flags)
                .callback(
                    InputTextMultilineCallback::ALWAYS,
                    CaretTracker {
                        cursor_byte: &mut cursor_byte,
                    },
                )
                .build();
            let is_active = ui.is_item_active();

            // Compute cursor row/col and update smooth caret + auto-scroll state.
            let mut active_row: Option<usize> = None;
            let mut caret_draw: Option<([f32; 2], f32)> = None;
            if is_active
                && let Some(pos) = cursor_byte
            {
                let clamped = pos.min(source.len());
                let prefix = safe_prefix(source, clamped);
                let row = prefix.bytes().filter(|&b| b == b'\n').count();
                let line_start = prefix.rfind('\n').map_or(0, |idx| idx + 1);
                let col_slice = &prefix[line_start..];
                let col_px = ui.calc_text_size(col_slice)[0];
                let local_x = gutter_w + pad_x + col_px;
                let local_y = pad_y + row as f32 * line_h;
                active_row = Some(row);

                let now = ui.time();
                let dt = ui.io().delta_time.clamp(0.0, 0.05);
                if let Ok(mut map) = editor_states().lock() {
                    let st = map.entry(id).or_default();
                    let moved = clamped != st.last_cursor || changed || !st.was_active;
                    if moved {
                        st.last_cursor = clamped;
                        st.last_move_time = now;

                        // Keep caret inside visible viewport when moving/typing.
                        let view_h = (size[1] - 14.0 * m.scale).max(line_h * 2.0);
                        let top_margin = pad_y + line_h * 0.5;
                        let bot_margin = view_h - line_h * 1.5;
                        if local_y < scroll_y + top_margin {
                            ui.set_scroll_y((local_y - pad_y).max(0.0));
                        } else if local_y > scroll_y + bot_margin {
                            ui.set_scroll_y((local_y - bot_margin).max(0.0));
                        }

                        let view_w = (size[0] - gutter_w - 20.0 * m.scale).max(80.0);
                        let rel_x = col_px + pad_x;
                        if rel_x < scroll_x + pad_x {
                            ui.set_scroll_x((rel_x - pad_x).max(0.0));
                        } else if rel_x > scroll_x + view_w - pad_x {
                            ui.set_scroll_x((rel_x - view_w + pad_x * 2.0).max(0.0));
                        }
                    }

                    let target_x = start[0] + local_x;
                    let target_y = start[1] + local_y;
                    let dist = (target_x - st.caret_x).abs() + (target_y - st.caret_y).abs();
                    if !st.caret_initialized || !st.was_active || dist > 360.0 {
                        st.caret_x = target_x;
                        st.caret_y = target_y;
                        st.caret_initialized = true;
                    } else {
                        let k = 1.0 - (-28.0 * dt).exp();
                        st.caret_x += (target_x - st.caret_x) * k;
                        st.caret_y += (target_y - st.caret_y) * k;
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
                    caret_draw = Some(([st.caret_x.round(), st.caret_y.round()], caret_alpha));
                }
            } else if let Ok(mut map) = editor_states().lock()
                && let Some(st) = map.get_mut(&id)
            {
                st.was_active = false;
            }

            // 2. Draw gutter background, divider, and viewport-culled line numbers.
            if opts.show_line_numbers {
                let dl = ui.get_window_draw_list();
                dl.add_rect(
                    start,
                    [start[0] + gutter_w, start[1] + inner_h],
                    ed_style.gutter_bg,
                )
                .filled(true)
                .build();
                dl.add_line(
                    [start[0] + gutter_w, start[1]],
                    [start[0] + gutter_w, start[1] + inner_h],
                    ed_style.border,
                )
                .thickness(1.0)
                .build();

                let mut num_buf = [0u8; 16];
                for idx in first_vis..last_vis {
                    let label = format_usize(idx + 1, &mut num_buf);
                    let label_w = ui.calc_text_size(label)[0];
                    let x = (start[0] + gutter_w - pad_x - label_w).round();
                    let y = (start[1] + pad_y + idx as f32 * line_h).round();
                    let num_col = if active_row == Some(idx) {
                        theme.on_surface
                    } else {
                        ed_style.line_number
                    };
                    dl.add_text([x, y], num_col, label);
                }
            }

            // 3. Draw active-line highlight, syntax-highlighted tokens, and smooth caret.
            if highlight {
                let text_origin_x = start[0] + gutter_w + pad_x;
                let text_origin_y = start[1] + pad_y;
                let clip_min = [start[0] + gutter_w, start[1] + scroll_y];
                let clip_max = [start[0] + gutter_w + editor_w, start[1] + scroll_y + size[1]];

                let dl = ui.get_window_draw_list();
                dl.with_clip_rect_intersect(clip_min, clip_max, || {
                    if let Some(row) = active_row {
                        let y0 = (text_origin_y + row as f32 * line_h).round();
                        dl.add_rect(
                            [start[0] + gutter_w + 1.0, y0],
                            [start[0] + gutter_w + editor_w, y0 + line_h],
                            [1.0, 1.0, 1.0, 0.03],
                        )
                        .filled(true)
                        .build();
                    }

                    let mut in_block = false;
                    for (line_idx, raw_line) in source.split('\n').enumerate() {
                        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
                        if line_idx < first_vis {
                            in_block = for_each_token(line, opts.language, in_block, |_| {});
                            continue;
                        }
                        if line_idx >= last_vis {
                            break;
                        }
                        let y = (text_origin_y + line_idx as f32 * line_h).round();
                        in_block = for_each_token(line, opts.language, in_block, |tok| {
                            if !tok.text.is_empty() {
                                let tok_start =
                                    tok.text.as_ptr() as usize - line.as_ptr() as usize;
                                let x = (text_origin_x
                                    + ui.calc_text_size(&line[..tok_start])[0])
                                .round();
                                dl.add_text([x, y], syntax.color_for(tok.kind), tok.text);
                            }
                        });
                    }

                    if let Some(([cx, cy], alpha)) = caret_draw {
                        let mut col = syntax.caret;
                        col[3] *= alpha;
                        dl.add_rect(
                            [cx, cy],
                            [cx + 2.0 * m.scale, cy + line_h],
                            col,
                        )
                        .filled(true)
                        .rounding(1.0)
                        .build();
                    }
                });
            }
        });

    changed
}

fn safe_prefix(s: &str, mut byte_idx: usize) -> &str {
    while byte_idx > 0 && !s.is_char_boundary(byte_idx) {
        byte_idx -= 1;
    }
    &s[..byte_idx]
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
