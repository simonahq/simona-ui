use crate::backend::animation::AnimValue;
use crate::style::icons::IconKind;
use crate::style::metrics::UiMetrics;
use crate::style::ui_button::{ButtonSpec, draw_button};
use crate::wrapper::element::{Element, Widget};
use crate::wrapper::windows::WindowButtons;
use imgui::Ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitlebarKind {
    Auto,
    Gtk,
    Qt,
    Windows,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayServer {
    Windows,
    Wayland,
    X11,
    Unknown,
}

/// Detected display server and tiling window manager state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TitlebarEnv {
    pub display: DisplayServer,
    pub is_tiling_wm: bool,
}

impl TitlebarEnv {
    pub fn detect() -> Self {
        #[cfg(target_os = "windows")]
        {
            return Self {
                display: DisplayServer::Windows,
                is_tiling_wm: false,
            };
        }

        #[cfg(not(target_os = "windows"))]
        {
            let display = if std::env::var_os("WAYLAND_DISPLAY").is_some() {
                DisplayServer::Wayland
            } else if std::env::var_os("DISPLAY").is_some() {
                DisplayServer::X11
            } else {
                DisplayServer::Unknown
            };

            let tiling_env = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()
                || std::env::var_os("SWAYSOCK").is_some()
                || std::env::var_os("I3SOCK").is_some()
                || std::env::var_os("BSPWM_SOCKET").is_some()
                || std::env::var_os("NIRI_SOCKET").is_some();

            let desktop = std::env::var("XDG_CURRENT_DESKTOP")
                .unwrap_or_default()
                .to_ascii_lowercase();
            let tiling_desktop = ["hyprland", "sway", "i3", "bspwm", "dwm", "awesome", "river", "niri", "qtile"]
                .iter()
                .any(|wm| desktop.contains(wm));

            Self {
                display,
                is_tiling_wm: tiling_env || tiling_desktop,
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitlebarAction {
    None,
    Drag,
    Minimize,
    Maximize,
    Close,
}

impl TitlebarAction {
    /// Applies the titlebar action to a `winit::window::Window`.
    /// Returns `true` when `TitlebarAction::Close` was requested.
    #[cfg(feature = "winit")]
    pub fn apply_to_winit(self, window: &winit::window::Window) -> bool {
        match self {
            Self::Drag => {
                let _ = window.drag_window();
                false
            }
            Self::Minimize => {
                window.set_minimized(true);
                false
            }
            Self::Maximize => {
                window.set_maximized(!window.is_maximized());
                false
            }
            Self::Close => true,
            Self::None => false,
        }
    }
}

/// Titlebar button controller with display-server and tiling WM detection.
/// Hides `minimize`/`maximize` on tiling WMs by default unless `respect_tiling` is `false`.
pub struct TitlebarController {
    pub element: Element,
    pub kind: TitlebarKind,
    pub env: TitlebarEnv,
    pub buttons: WindowButtons,
    pub respect_tiling: bool,
    pub last_action: TitlebarAction,
    btn_hovers: [AnimValue; 3],
}

impl TitlebarController {
    pub fn new(element: Element, kind: TitlebarKind, buttons: WindowButtons) -> Self {
        Self {
            element,
            kind,
            env: TitlebarEnv::detect(),
            buttons,
            respect_tiling: true,
            last_action: TitlebarAction::None,
            btn_hovers: [
                AnimValue::fast(0.0),
                AnimValue::fast(0.0),
                AnimValue::fast(0.0),
            ],
        }
    }

    pub fn effective_buttons(&self) -> WindowButtons {
        if self.respect_tiling && self.env.is_tiling_wm {
            WindowButtons {
                closable: self.buttons.closable,
                minimizable: false,
                maximizable: false,
            }
        } else {
            self.buttons
        }
    }

    pub fn button_size(&self) -> f32 {
        let m = UiMetrics::default();
        26.0 * m.scale
    }

    pub fn total_width(&self) -> f32 {
        let m = UiMetrics::default();
        let b = self.effective_buttons();
        let count = usize::from(b.minimizable) + usize::from(b.maximizable) + usize::from(b.closable);
        if count == 0 {
            return 0.0;
        }
        let btn = self.button_size();
        count as f32 * btn + (count - 1) as f32 * m.half_padding()
    }

    /// Draws the draggable titlebar area on the left and window buttons on the right.
    pub fn draw_bar(&mut self, ui: &Ui) -> TitlebarAction {
        let m = UiMetrics::default();
        let b = self.effective_buttons();
        let btn = self.button_size();
        let _id = ui.push_id_int(self.element.id.0 as i32);

        let mut action = TitlebarAction::None;
        let start = ui.cursor_pos();
        let bar_w = self.total_width();
        let right_edge = ui.window_content_region_max()[0];
        let drag_w = (right_edge - start[0] - bar_w - m.padding()).max(0.0);

        if drag_w > 16.0 {
            ui.invisible_button("##tb_drag", [drag_w, btn]);
            if ui.is_item_hovered() && ui.is_mouse_clicked(imgui::MouseButton::Left) {
                action = TitlebarAction::Drag;
            }
        }

        let mut x = (right_edge - bar_w).max(start[0]);
        let draw_btn = |ui: &Ui, id: &str, x: f32, y: f32, icon: IconKind, hov: &mut AnimValue| -> bool {
            ui.set_cursor_pos([x, y]);
            let mut spec = ButtonSpec::new(id, [btn, btn]);
            spec.icon = Some(icon);
            spec.fill_idle = false;
            draw_button(ui, spec, hov, None).clicked
        };

        if b.minimizable {
            if draw_btn(ui, "##tb_min", x, start[1], IconKind::Minimize, &mut self.btn_hovers[0]) {
                action = TitlebarAction::Minimize;
            }
            x += btn + m.half_padding();
        }
        if b.maximizable {
            if draw_btn(ui, "##tb_max", x, start[1], IconKind::Maximize, &mut self.btn_hovers[1]) {
                action = TitlebarAction::Maximize;
            }
            x += btn + m.half_padding();
        }
        if b.closable
            && draw_btn(ui, "##tb_close", x, start[1], IconKind::Close, &mut self.btn_hovers[2]) {
                action = TitlebarAction::Close;
            }

        ui.set_cursor_pos([start[0], start[1] + btn]);
        self.last_action = action;
        action
    }
}

impl Widget for TitlebarController {
    fn element(&self) -> &Element {
        &self.element
    }

    fn element_mut(&mut self) -> &mut Element {
        &mut self.element
    }

    fn draw(&mut self, ui: &Ui) {
        self.draw_bar(ui);
    }
}
