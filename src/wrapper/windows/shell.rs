use crate::backend::animation::{AnimValue, AnimationPreset, AnimationPresets};
use crate::style::metrics::UiMetrics;
use crate::style::shadow::{self, ShadowStyle};
use crate::wrapper::windows::header::{POPUP_PAD_X, POPUP_PAD_Y};
use imgui::{Condition, Key, MouseButton, StyleColor, StyleVar, Ui, WindowFlags};

/// Transition mode for overlay windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowAnimation {
    Fade,
    Scale,
    Slide,
    Dropdown,
}

impl WindowAnimation {
    #[inline]
    pub fn offset_y(self, progress: f32, height: f32, ui_scale: f32) -> f32 {
        let inv = 1.0 - progress.clamp(0.0, 1.0);
        -inv * match self {
            Self::Slide => 6.0 * ui_scale,
            Self::Dropdown => height * 0.12,
            Self::Fade | Self::Scale => 0.0,
        }
    }
}

/// Computes a viewport-clamped anchor position near the current mouse cursor.
pub fn spawn_at_cursor(ui: &Ui, est_w: f32, est_h: f32) -> [f32; 2] {
    let m = UiMetrics::default();
    let mp = ui.io().mouse_pos;
    let [dw, dh] = ui.io().display_size;
    let pad = m.padding();
    let mut x = mp[0] + pad;
    let mut y = mp[1] + pad;
    if dw > 0.0 {
        x = x.clamp(pad, (dw - est_w * m.scale - pad).max(pad));
    }
    if dh > 0.0 {
        y = y.clamp(pad, (dh - est_h * m.scale - pad).max(pad));
    }
    [x, y]
}

/// Shared lifecycle, transition state, and input policy for floating windows.
#[derive(Debug, Clone, Copy)]
pub struct WindowShell {
    pub animation: WindowAnimation,
    pub enter_preset: AnimationPreset,
    pub exit_preset: AnimationPreset,
    pub close_on_outside_click: bool,
    pub close_on_escape: bool,
    pub close_requested: bool,
    pub just_opened: bool,
    pub alpha_anim: AnimValue,
    pub anchor_pos: Option<[f32; 2]>,
    pub last_height: f32,
    pub shadow: ShadowStyle,
    pub padding: Option<[f32; 2]>,
    pub max_height: Option<f32>,
    pub extra_flags: WindowFlags,
}

impl Default for WindowShell {
    fn default() -> Self {
        Self::new_open()
    }
}

impl WindowShell {
    pub fn new_open() -> Self {
        let mut alpha_anim = AnimValue::with_preset(0.0, AnimationPresets::ENTER);
        alpha_anim.run(1.0, AnimationPresets::ENTER);
        Self {
            animation: WindowAnimation::Scale,
            enter_preset: AnimationPresets::ENTER,
            exit_preset: AnimationPresets::EXIT,
            close_on_outside_click: true,
            close_on_escape: true,
            close_requested: false,
            just_opened: true,
            alpha_anim,
            anchor_pos: None,
            last_height: 120.0,
            shadow: ShadowStyle::popup(),
            padding: None,
            max_height: None,
            extra_flags: WindowFlags::empty(),
        }
    }

    pub fn new_closed() -> Self {
        let mut s = Self::new_open();
        s.close_requested = true;
        s.just_opened = false;
        s.alpha_anim.snap(0.0);
        s
    }

    pub const fn with_animation(mut self, animation: WindowAnimation) -> Self {
        self.animation = animation;
        self
    }

    pub const fn with_shadow(mut self, shadow: ShadowStyle) -> Self {
        self.shadow = shadow;
        self
    }

    pub const fn with_padding(mut self, pad_x: f32, pad_y: f32) -> Self {
        self.padding = Some([pad_x, pad_y]);
        self
    }

    pub const fn with_max_height(mut self, max_h: f32) -> Self {
        self.max_height = Some(max_h);
        self
    }

    pub const fn with_extra_flags(mut self, flags: WindowFlags) -> Self {
        self.extra_flags = flags;
        self
    }

    pub fn open(&mut self) {
        self.close_requested = false;
        self.just_opened = true;
        self.anchor_pos = None;
        self.alpha_anim.snap(0.0);
        self.alpha_anim.run(1.0, self.enter_preset);
    }

    pub fn request_close(&mut self) {
        if !self.close_requested {
            self.close_requested = true;
            self.alpha_anim.run(0.0, self.exit_preset);
        }
    }

    #[inline]
    pub const fn can_interact(&self) -> bool {
        !self.close_requested
    }

    #[inline]
    pub const fn alpha(&self) -> f32 {
        self.alpha_anim.value()
    }

    /// Updates transition state and renders a non-resizable auto-sized overlay window.
    /// Uses `StyleColor::PopupBg` so nested calls inside transparent child regions retain an opaque surface.
    ///
    /// `body(ui)` returns `close_requested: bool` (`true` requests closing the window; `false` keeps it open).
    #[allow(clippy::too_many_arguments)]
    pub fn draw<F>(
        &mut self,
        ui: &Ui,
        window_id: &str,
        pos: Option<[f32; 2]>,
        width: f32,
        input_blocked: bool,
        allow_escape_now: bool,
        body: F,
    ) -> bool
    where
        F: FnOnce(&Ui) -> bool,
    {
        let alpha = self.alpha_anim.update(ui.io().delta_time);
        if self.close_requested && alpha <= 0.01 {
            return false;
        }

        let m = UiMetrics::default();
        let win_w = width * m.scale;
        let [pad_x, pad_y] = match self.padding {
            Some([x, y]) => [x * m.scale, y * m.scale],
            None => [POPUP_PAD_X * m.scale, POPUP_PAD_Y * m.scale],
        };
        let max_h = self
            .max_height
            .map_or(f32::MAX, |h| (h * m.scale).max(40.0));

        let _alpha = ui.push_style_var(StyleVar::Alpha(alpha));
        let _ra = crate::style::colors::push_render_alpha(alpha);
        let _pad = ui.push_style_var(StyleVar::WindowPadding([pad_x, pad_y]));
        let _bg = ui.push_style_color(StyleColor::WindowBg, ui.style_color(StyleColor::PopupBg));

        let interactive = self.can_interact() && !input_blocked;
        let mut flags = WindowFlags::NO_TITLE_BAR
            | WindowFlags::NO_COLLAPSE
            | WindowFlags::NO_RESIZE
            | WindowFlags::ALWAYS_AUTO_RESIZE
            | WindowFlags::NO_SAVED_SETTINGS
            | self.extra_flags;
        if !interactive {
            flags |= WindowFlags::NO_INPUTS;
        }

        let mut win = ui
            .window(window_id)
            .size_constraints([win_w, 0.0], [win_w, max_h])
            .flags(flags);

        if self.anchor_pos.is_none() {
            self.anchor_pos = pos;
        }
        if let Some(p) = self.anchor_pos {
            let dy = self.animation.offset_y(alpha, self.last_height, m.scale);
            let cond = if self.just_opened || dy.abs() > 0.01 {
                Condition::Always
            } else {
                Condition::FirstUseEver
            };
            win = win.position([p[0], p[1] + dy], cond);
        }

        let mut close_req = false;
        let mut hovered_any = false;
        let mut measured_h = self.last_height;
        let mut current_win_pos = self.anchor_pos;
        let shadow_style = self.shadow;
        let win_rounding = crate::style::colors::active_theme().radius + 2.0;
        win.build(|| {
            let wpos = ui.window_pos();
            let wsize = ui.window_size();
            if shadow_style.enabled && wsize[0] > 1.0 && wsize[1] > 1.0 {
                shadow::draw_shadow(
                    ui,
                    wpos,
                    [wpos[0] + wsize[0], wpos[1] + wsize[1]],
                    win_rounding,
                    shadow_style,
                );
            }
            measured_h = wsize[1].max(60.0);
            if !self.alpha_anim.is_alive() {
                current_win_pos = Some(wpos);
            }
            hovered_any = ui.is_window_hovered_with_flags(
                imgui::WindowHoveredFlags::ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM
                    | imgui::WindowHoveredFlags::CHILD_WINDOWS,
            );
            close_req = body(ui);
        });
        if alpha > 0.9 {
            self.last_height = measured_h;
            self.anchor_pos = current_win_pos;
        }

        if interactive && !self.just_opened {
            if self.close_on_escape && allow_escape_now && ui.is_key_pressed(Key::Escape) {
                close_req = true;
            }
            if self.close_on_outside_click
                && !hovered_any
                && !ui.is_any_item_active()
                && alpha > 0.5
                && ui.is_mouse_clicked(MouseButton::Left)
            {
                close_req = true;
            }
        }
        self.just_opened = false;

        if close_req {
            self.request_close();
        }
        true
    }
}
