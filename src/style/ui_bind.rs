use crate::backend::bind::{BindMode, BindState};
use crate::backend::settings::BindSetting;
use crate::style::icons::{self, IconKind};
use crate::style::metrics::UiMetrics;
use crate::style::ui_button::{ButtonSpec, draw_button};
use crate::wrapper::element::{Element, Widget};
use crate::wrapper::windows::header::{self, DEFAULT_POPUP_WIDTH, POPUP_PAD_X};
use crate::wrapper::windows::shell::spawn_at_cursor;
use imgui::{StyleColor, Ui};

/// Configurable layout and text options for `BindWindow` / bind popups.
#[derive(Debug, Clone, Copy)]
pub struct BindBodyOptions {
    pub show_header: bool,
    pub show_divider: bool,
    pub closable: bool,
    /// When `false`, hides the built-in Toggle/Hold mode selector so callers can supply
    /// custom or undefined bind actions via `extra_body`.
    pub show_modes: bool,
    pub prompt_text: &'static str,
    pub toggle_label: &'static str,
    pub hold_label: &'static str,
}

impl Default for BindBodyOptions {
    fn default() -> Self {
        Self {
            show_header: true,
            show_divider: true,
            closable: true,
            show_modes: true,
            prompt_text: "Press key...",
            toggle_label: "Toggle",
            hold_label: "Hold",
        }
    }
}

/// Bind trigger button that opens an animated `WindowShell` with caller-extensible `extra_body`
/// (e.g. a target-value slider when binding a `SliderSetting`, or custom action controls).
pub fn draw_bind_icon_trigger_with(
    ui: &Ui,
    id_salt: u64,
    title: &str,
    state: &mut BindState,
    opts: BindBodyOptions,
    extra_body: impl FnOnce(&Ui),
) -> bool {
    let m = UiMetrics::default();
    let _id = ui.push_id_int(id_salt as i32);
    let size = m.icon_btn_size * m.scale;
    let pos = ui.cursor_screen_pos();

    let clicked = ui.invisible_button("##bind_ico", [size, size]);
    let hovered = ui.is_item_hovered();
    if clicked {
        if state.popup_active && state.popup_shell.can_interact() {
            state.popup_shell.request_close();
        } else {
            state.popup_pos = spawn_at_cursor(ui, DEFAULT_POPUP_WIDTH, 130.0);
            state.popup_active = true;
            state.popup_shell.open();
        }
    }

    let accent = ui.style_color(StyleColor::CheckMark);
    let accent_soft = ui.style_color(StyleColor::Header);
    let hover_bg = ui.style_color(StyleColor::FrameBgHovered);
    let muted = ui.style_color(StyleColor::TextDisabled);
    let text = ui.style_color(StyleColor::Text);

    let dl = ui.get_window_draw_list();
    let max = [pos[0] + size, pos[1] + size];
    if state.key.is_some() {
        dl.add_rect(pos, max, crate::style::colors::apply_alpha(accent_soft))
            .rounding(m.rounding_for(size, false))
            .filled(true)
            .build();
    } else if hovered {
        dl.add_rect(pos, max, crate::style::colors::apply_alpha(hover_bg))
            .rounding(m.rounding_for(size, false))
            .filled(true)
            .build();
    }
    drop(dl);

    let icon_col = if state.key.is_some() {
        accent
    } else if hovered {
        text
    } else {
        muted
    };
    let pad = size * 0.20;
    icons::draw_icon(
        ui,
        IconKind::Key,
        [pos[0] + pad, pos[1] + pad],
        size - pad * 2.0,
        icon_col,
    );

    let mut popup_changed = false;
    if state.popup_active {
        let mut shell = state.popup_shell;
        let pop_pos = state.popup_pos;
        let was_listening = state.listening;
        let mut id_buf = [0u8; 40];
        let win_id = stack_id(&mut id_buf, "##bind_shell_", id_salt);
        let alive = shell.draw(
            ui,
            win_id,
            Some(pop_pos),
            DEFAULT_POPUP_WIDTH,
            false,
            !was_listening,
            |ui| {
                let (ch, close_req) =
                    draw_bind_window_body_with(ui, id_salt, title, state, opts, extra_body);
                popup_changed = ch;
                close_req
            },
        );
        state.popup_shell = shell;
        if !shell.can_interact() {
            state.listening = false;
        }
        if !alive {
            state.popup_active = false;
            state.listening = false;
        }
    }

    popup_changed
}

/// Default bind icon trigger opening a standard `BindWindow` popup.
pub fn draw_bind_icon_trigger(
    ui: &Ui,
    id_salt: u64,
    title: &str,
    state: &mut BindState,
) -> bool {
    draw_bind_icon_trigger_with(ui, id_salt, title, state, BindBodyOptions::default(), |_| {})
}

fn stack_id<'a>(buf: &'a mut [u8; 40], prefix: &str, id: u64) -> &'a str {
    use std::io::Write;
    let mut cursor = std::io::Cursor::new(&mut buf[..]);
    let _ = write!(cursor, "{prefix}{id}");
    let len = cursor.position() as usize;
    std::str::from_utf8(&buf[..len]).unwrap_or("##bind")
}

/// Modular bind window body with optional `Toggle/Hold` modes and caller-supplied `extra_body`.
pub fn draw_bind_window_body_with(
    ui: &Ui,
    id_salt: u64,
    title: &str,
    state: &mut BindState,
    opts: BindBodyOptions,
    extra_body: impl FnOnce(&Ui),
) -> (bool, bool) {
    let _id = ui.push_id_int(id_salt as i32);
    let was_listening = state.listening;
    let prev_key = state.key;
    let mut changed = if was_listening { state.poll(ui) } else { false };
    if was_listening && !state.listening && state.key != prev_key {
        changed = true;
    }
    let mut close_requested = false;
    let m = UiMetrics::default();
    let w = ui
        .content_region_avail()[0]
        .max((DEFAULT_POPUP_WIDTH - POPUP_PAD_X * 2.0) * m.scale * 0.85);
    let btn_h = 30.0 * m.scale;

    if opts.show_header {
        close_requested = header::draw_window_header(
            ui,
            id_salt,
            title,
            w,
            None,
            opts.closable,
            opts.show_divider,
        );
    } else if opts.show_divider {
        crate::style::ui_divider::draw(ui);
    }

    let has_key = state.key.is_some();
    let clear_w = if has_key { btn_h } else { 0.0 };
    let gap = if has_key { m.half_padding() } else { 0.0 };
    let key_btn_w = w - clear_w - gap;

    let mut label_buf = [0u8; 32];
    let key_text = if state.listening {
        opts.prompt_text
    } else {
        state.format_label(&mut label_buf)
    };
    let mut key_spec = ButtonSpec::new("##bind_listen", [key_btn_w, btn_h]);
    key_spec.label = Some(key_text);
    key_spec.selected = state.listening;
    if draw_button(ui, key_spec, &mut state.anims.key_hover, Some(&mut state.anims.key_sel)).clicked {
        state.start_listening();
    }

    if has_key {
        ui.same_line_with_spacing(0.0, gap);
        let mut clr_spec = ButtonSpec::new("##bind_clear", [clear_w, btn_h]);
        clr_spec.icon = Some(IconKind::Trash);
        if draw_button(
            ui,
            clr_spec,
            &mut state.anims.clear_hover,
            Some(&mut state.anims.clear_sel),
        )
        .clicked
        {
            state.clear();
            changed = true;
        }
    }

    if opts.show_modes {
        let seg_h = 28.0 * m.scale;
        let half_w = (w - m.half_padding()) * 0.5;

        let mut t_spec = ButtonSpec::new("##bind_toggle", [half_w, seg_h]);
        t_spec.label = Some(opts.toggle_label);
        t_spec.selected = state.mode == BindMode::Toggle;
        t_spec.rounding_selected = true;
        if draw_button(
            ui,
            t_spec,
            &mut state.anims.toggle_hover,
            Some(&mut state.anims.toggle_sel),
        )
        .clicked
            && state.mode != BindMode::Toggle
        {
            state.mode = BindMode::Toggle;
            changed = true;
        }

        ui.same_line_with_spacing(0.0, m.half_padding());

        let mut h_spec = ButtonSpec::new("##bind_hold", [half_w, seg_h]);
        h_spec.label = Some(opts.hold_label);
        h_spec.selected = state.mode == BindMode::Hold;
        h_spec.rounding_selected = true;
        if draw_button(
            ui,
            h_spec,
            &mut state.anims.hold_hover,
            Some(&mut state.anims.hold_sel),
        )
        .clicked
            && state.mode != BindMode::Hold
        {
            state.mode = BindMode::Hold;
            changed = true;
        }
    }

    extra_body(ui);

    (changed, close_requested)
}

/// Standard `BindWindow` body without additional controls.
pub fn draw_bind_window_body(
    ui: &Ui,
    id_salt: u64,
    title: &str,
    state: &mut BindState,
    opts: BindBodyOptions,
) -> (bool, bool) {
    draw_bind_window_body_with(ui, id_salt, title, state, opts, |_| {})
}

pub fn draw(ui: &Ui, setting: &mut BindSetting) -> bool {
    let polled = setting.state.poll(ui);
    let m = UiMetrics::default();
    let row_h = m.row_h();
    let start = ui.cursor_pos();
    let text_h = ui.text_line_height();

    ui.set_cursor_pos([start[0], start[1] + (row_h - text_h) * 0.5]);
    ui.text(&setting.label);

    let icon_s = m.icon_btn_size * m.scale;
    let right_x = ui.window_content_region_max()[0] - icon_s;
    ui.set_cursor_pos([right_x, start[1] + (row_h - icon_s) * 0.5]);
    let edited = draw_bind_icon_trigger(ui, setting.element.id.0, &setting.label, &mut setting.state);

    ui.set_cursor_pos([start[0], start[1] + row_h]);
    ui.dummy([0.0, 0.0]);
    polled || edited
}

impl Widget for BindSetting {
    fn element(&self) -> &Element {
        &self.element
    }

    fn element_mut(&mut self) -> &mut Element {
        &mut self.element
    }

    fn draw(&mut self, ui: &Ui) {
        draw(ui, self);
    }
}
