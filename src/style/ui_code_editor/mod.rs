//! Reusable multiline code editor with viewport-culled line gutter, syntax highlighting,
//! smooth caret interpolation, active-line highlight, and automatic cursor-following scroll.

mod caret;
mod palette;
mod render;

pub use palette::{CodeEditorOptions, SyntaxPalette};

use crate::style::colors::SimonaTheme;
use crate::style::metrics::{FontSet, UiMetrics};
use crate::style::ui_textfield::CodeEditorStyle;
use imgui::{InputTextFlags, InputTextMultilineCallback, StyleColor, StyleVar, Ui, WindowFlags};

struct EditorLayout {
    line_count: usize,
    max_line_cols: usize,
    gutter_w: f32,
    digit_w: f32,
    char_w: f32,
}

fn measure_editor_layout(
    ui: &Ui,
    source: &str,
    show_line_numbers: bool,
    pad_x: f32,
    scale: f32,
) -> EditorLayout {
    let mut line_count = 0usize;
    let mut max_line_cols = 0usize;
    for line in source.split('\n') {
        line_count += 1;
        let cols: usize = line.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum();
        max_line_cols = max_line_cols.max(cols);
    }
    line_count = line_count.max(1);

    let char_w = ui.calc_text_size("M")[0].max(7.0 * scale);
    let (gutter_w, digit_w) = if show_line_numbers {
        let mut digits = 1usize;
        let mut n = line_count;
        while n >= 10 {
            n /= 10;
            digits += 1;
        }
        let digit_w = ui.calc_text_size("9")[0].max(char_w * 0.9);
        let w = (digit_w * digits.max(3) as f32 + pad_x * 2.0).max(44.0 * scale);
        (w, digit_w)
    } else {
        (0.0, 0.0)
    };

    EditorLayout {
        line_count,
        max_line_cols,
        gutter_w,
        digit_w,
        char_w,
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
    opts: CodeEditorOptions<'_>,
) -> bool {
    let m = UiMetrics::default();
    let ed_style = CodeEditorStyle::from_theme(theme);
    let syntax = SyntaxPalette::from_theme(theme);
    let tokenizer = opts.resolved_tokenizer();
    let _id = ui.push_id_int(id);
    let _mono = fonts.push_mono_lg(ui);

    let line_h = ui.text_line_height().max(1.0);
    let pad_x = m.padding();
    let pad_y = (m.padding() * 0.85).round();
    let layout = measure_editor_layout(ui, source, opts.show_line_numbers, pad_x, m.scale);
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
            let avail = ui.content_region_avail();
            let view_w = if size[0] > 0.0 {
                size[0]
            } else {
                avail[0].max(1.0)
            };
            let view_h = if size[1] > 0.0 {
                size[1]
            } else {
                avail[1].max(1.0)
            };
            let content_w = avail[0].max(view_w);
            let content_h = avail[1].max(view_h);
            let inner_h = (layout.line_count as f32 * line_h + pad_y * 2.0).max(content_h);
            let needed_editor_w = layout.max_line_cols as f32 * layout.char_w + pad_x * 4.0;
            let editor_w = (content_w - layout.gutter_w)
                .max(needed_editor_w)
                .max(120.0 * m.scale);

            let scroll_y = ui.scroll_y();
            let scroll_x = ui.scroll_x();
            let first_vis = ((scroll_y - pad_y).max(0.0) / line_h).floor() as usize;
            let vis_rows = (view_h / line_h).ceil() as usize + 3;
            let last_vis = (first_vis + vis_rows).min(layout.line_count);

            let start = ui.cursor_screen_pos();

            // 1. Render interactive multiline input first so we know exact cursor position
            // for active-line highlighting and cursor-following auto-scroll.
            // When syntax highlighting is active, keep FrameBg and Text transparent so the
            // child InputTextMultiline draw list only composites the translucent selection
            // rectangle without covering the highlighted tokens drawn on the parent list.
            let highlight = tokenizer.is_some();
            ui.set_cursor_pos([layout.gutter_w, 0.0]);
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

            let flags = InputTextFlags::CALLBACK_RESIZE
                | InputTextFlags::ALLOW_TAB_INPUT
                | InputTextFlags::NO_HORIZONTAL_SCROLL;
            let mut cursor_byte: Option<usize> = None;
            changed = ui
                .input_text_multiline("##code_input", source, [editor_w, inner_h])
                .flags(flags)
                .callback(
                    InputTextMultilineCallback::ALWAYS,
                    caret::CaretTracker {
                        cursor_byte: &mut cursor_byte,
                    },
                )
                .build();
            let is_active = ui.is_item_active();

            // Compute cursor row/col and update smooth caret + auto-scroll state.
            let caret_state = caret::update_caret(
                ui,
                caret::CaretContext {
                    id,
                    source,
                    is_active,
                    cursor_byte,
                    changed,
                    start,
                    view_w,
                    view_h,
                    gutter_w: layout.gutter_w,
                    pad_x,
                    pad_y,
                    line_h,
                    scroll_x,
                    scroll_y,
                    scale: m.scale,
                },
            );

            // 2. Draw gutter background, divider, and viewport-culled line numbers.
            if opts.show_line_numbers {
                render::draw_gutter(
                    ui,
                    render::GutterContext {
                        start,
                        gutter_w: layout.gutter_w,
                        inner_h,
                        pad_x,
                        pad_y,
                        line_h,
                        digit_w: layout.digit_w,
                        first_vis,
                        last_vis,
                        active_row: caret_state.active_row,
                        gutter_bg: ed_style.gutter_bg,
                        border: ed_style.border,
                        line_number: ed_style.line_number,
                        active_number: theme.on_surface,
                    },
                );
            }

            // 3. Draw active-line highlight, syntax-highlighted tokens, and smooth caret.
            if let Some(tok) = tokenizer {
                render::draw_highlighted_layer(
                    ui,
                    render::HighlightContext {
                        source,
                        tokenizer: tok,
                        syntax: &syntax,
                        start,
                        gutter_w: layout.gutter_w,
                        editor_w,
                        view_h,
                        pad_x,
                        pad_y,
                        line_h,
                        scroll_y,
                        first_vis,
                        last_vis,
                        active_row: caret_state.active_row,
                        caret_draw: caret_state.caret_draw,
                        scale: m.scale,
                    },
                );
            }
        });

    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::syntax::{SyntaxLanguage, SyntaxTokenizer};
    use crate::style::colors::SimonaTheme;
    use crate::style::metrics::load_default_fonts;
    use imgui::Context;

    #[test]
    fn code_editor_grows_empty_string_past_64_bytes() {
        let _guard = crate::TEST_IMGUI_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ctx = Context::create();
        ctx.set_ini_filename(None);
        let fonts = load_default_fonts(&mut ctx, 1.0);
        let theme = SimonaTheme::matte_dark();
        theme.apply(ctx.style_mut());
        ctx.fonts().build_rgba32_texture();

        let payload = "local function simona_resize_test(x) return x * 2 + 1234567890 end -- padded beyond 64 bytes";
        assert!(payload.len() > 64);

        let mut source = String::new();
        let opts = CodeEditorOptions {
            language: SyntaxLanguage::Lua,
            ..CodeEditorOptions::default()
        };

        let render_frame = |ctx: &mut Context, source: &mut String| {
            ctx.io_mut().display_size = [800.0, 600.0];
            ctx.io_mut().delta_time = 1.0 / 60.0;
            let ui = ctx.new_frame();
            ui.window("##test_ed")
                .position([0.0, 0.0], imgui::Condition::Always)
                .size([700.0, 400.0], imgui::Condition::Always)
                .flags(WindowFlags::NO_TITLE_BAR | WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE)
                .build(|| {
                    draw_code_editor(ui, 1, source, [640.0, 320.0], &fonts, &theme, opts);
                });
            let _ = ctx.render();
        };

        // Frame 1: hover inside the code editor area (past the gutter).
        ctx.io_mut().add_mouse_pos_event([200.0, 120.0]);
        render_frame(&mut ctx, &mut source);

        // Frame 2: click to activate InputTextMultiline.
        ctx.io_mut().add_mouse_button_event(imgui::MouseButton::Left, true);
        render_frame(&mut ctx, &mut source);

        // Frame 3: release mouse button.
        ctx.io_mut().add_mouse_button_event(imgui::MouseButton::Left, false);
        render_frame(&mut ctx, &mut source);

        // Frame 4: type > 64 ASCII characters into the initially empty String.
        for ch in payload.chars() {
            ctx.io_mut().add_input_character(ch);
        }
        render_frame(&mut ctx, &mut source);

        assert_eq!(source, payload);
        assert!(source.len() > 64);
    }

    #[test]
    fn highlighted_tokens_align_with_caret_on_versions_and_cyrillic() {
        use crate::backend::syntax::{LUA_TOKENIZER, SyntaxLanguage};

        let _guard = crate::TEST_IMGUI_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ctx = Context::create();
        ctx.set_ini_filename(None);
        let fonts = load_default_fonts(&mut ctx, 1.0);
        let theme = SimonaTheme::matte_dark();
        theme.apply(ctx.style_mut());
        ctx.fonts().build_rgba32_texture();

        ctx.io_mut().display_size = [800.0, 600.0];
        ctx.io_mut().delta_time = 1.0 / 60.0;
        {
            let ui = ctx.new_frame();
            let _mono = fonts.push_mono_lg(ui);

            let origin_x = 64.0f32;
            for line in [
                "0.2.0-20.2.0-2",
                "local msg = \"привет мир 0.2.0-2\" .. \t42 -- коммент",
            ] {
                let mut cursor = render::LineCursor::new(origin_x);
                let mut prev_x = origin_x;
                let mut byte_offset = 0usize;
                LUA_TOKENIZER.tokenize_line(line, false, &mut |tok| {
                    let tok_start = render::resolve_token_offset(line, tok.text, byte_offset);
                    byte_offset = (tok_start + tok.text.len()).min(line.len());

                    let tok_x = cursor.advance(ui, line, tok_start, tok.text);
                    let caret_x = (origin_x + ui.calc_text_size(&line[..tok_start])[0]).round();
                    assert_eq!(
                        tok_x, caret_x,
                        "token {:?} at byte {tok_start} diverged from caret X",
                        tok.text
                    );
                    assert!(tok_x >= prev_x, "token X moved backwards for {:?}", tok.text);
                    prev_x = tok_x;
                });
                assert_eq!(byte_offset, line.len());
            }
        }

        // Verify CodeEditorOptions resolves both built-in presets and custom tokenizers.
        assert!(CodeEditorOptions::default().resolved_tokenizer().is_none());
        assert!(
            CodeEditorOptions {
                language: SyntaxLanguage::Lua,
                ..CodeEditorOptions::default()
            }
            .resolved_tokenizer()
            .is_some()
        );
        assert!(CodeEditorOptions::with_tokenizer(&LUA_TOKENIZER).resolved_tokenizer().is_some());

        let _ = ctx.render();
    }
}
