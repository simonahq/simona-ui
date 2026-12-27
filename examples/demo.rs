use glium::framebuffer::SimpleFrameBuffer;
use glium::texture::{RawImage2d, Texture2d};
use glium::Surface;
use imgui::{Condition, Context, Key, StyleColor, WindowFlags};
use imgui_glium_renderer::Renderer;
use imgui_winit_support::{HiDpiMode, WinitPlatform};
use std::fs::File;
use std::io::Write;
use std::time::Instant;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;

use simona_ui::backend::bind::{BindMode, BindState};
use simona_ui::backend::dnd::{
    DndItemId, DropShape, DropZoneId, DropZoneSpec, ZoneAlign, ZoneLayout,
};
use simona_ui::backend::settings::{
    BindSetting, BoolSetting, BoolStyle, ButtonSetting, ColorSetting, ModeSetting,
    MultiBoolSetting, SliderSetting, TextFieldSetting,
};
use simona_ui::style::colors::{SimonaTheme, active_theme, apply_alpha, hex};
use simona_ui::style::icons::IconKind;
use simona_ui::style::metrics::{FontSet, UiMetrics};
use simona_ui::style::ui_card::{CardAction, ModuleCard};
use simona_ui::wrapper::boards::board_h::board_h;
use simona_ui::wrapper::boards::board_v::board_v;
use simona_ui::wrapper::boards::Board;
use simona_ui::wrapper::controllers::{TitlebarAction, TitlebarController, TitlebarKind};
use simona_ui::wrapper::dnd::{DndBoard, DndItem};
use simona_ui::wrapper::element::{Element, ElementId, Widget};
use simona_ui::wrapper::frames::Frame;
use simona_ui::wrapper::hud::{HudContainer, HudRow, HudRowStyle, TimerWidget, Watermark};
use simona_ui::wrapper::layout::Rect;
use simona_ui::wrapper::navigation::{NavItem, NavItemStyle, NavOrientation, Navigation};
use simona_ui::wrapper::notifications::{NotificationManager, ToastLevel};
use simona_ui::wrapper::windows::bind_window::BindWindow;
use simona_ui::wrapper::windows::burger_window::{BurgerItem, BurgerWindow};
use simona_ui::wrapper::windows::header::DEFAULT_POPUP_WIDTH;
use simona_ui::wrapper::windows::settings_window::SettingsWindow;
use simona_ui::wrapper::windows::shell::spawn_at_cursor;
use simona_ui::wrapper::windows::{Window, WindowButtons};

#[derive(Clone, Copy, PartialEq, Eq)]
enum DemoMode {
    App,
    Window,
}

struct CliArgs {
    mode: DemoMode,
    screenshot: Option<String>,
    open_settings: bool,
    open_bind: bool,
    tab: usize,
}

fn parse_args() -> CliArgs {
    let args: Vec<String> = std::env::args().collect();
    let mut mode = DemoMode::App;
    let mut screenshot = None;
    let mut open_settings = false;
    let mut open_bind = false;
    let mut tab = 0usize;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--mode" => {
                if let Some(val) = args.get(i + 1) {
                    if val == "window" {
                        mode = DemoMode::Window;
                    }
                    i += 1;
                }
            }
            "--screenshot" => {
                if let Some(path) = args.get(i + 1) {
                    screenshot = Some(path.clone());
                    i += 1;
                }
            }
            "--tab" => {
                if let Some(val) = args.get(i + 1) {
                    tab = val.parse().unwrap_or(0);
                    i += 1;
                }
            }
            "--open-settings" => open_settings = true,
            "--open-bind" => open_bind = true,
            _ => {}
        }
        i += 1;
    }

    CliArgs {
        mode,
        screenshot,
        open_settings,
        open_bind,
        tab,
    }
}

struct DemoState {
    frame: Frame,
    nav: Navigation,
    nav_burger: BurgerWindow,
    burger_target_tab: Option<usize>,
    rename_tab: Option<(usize, String)>,
    tab_color_step: usize,
    cards: Vec<ModuleCard>,
    visuals_board: Board,
    config_board: Board,
    config_actions: Board,
    settings_popup: Option<SettingsWindow>,
    bind_popup: Option<(usize, BindWindow)>,
    hud_drag_toggle: BoolSetting,
    dnd_board: DndBoard,
    dnd_items: Vec<(DndItemId, &'static str, IconKind, u8, DropZoneId)>,
    watermark: Watermark,
    keybinds_hud: HudContainer,
    timer_hud: TimerWidget,
    notifications: NotificationManager,
}

const TAB_PALETTE: [Option<[f32; 4]>; 4] = [
    None,
    Some(hex(0x79E2A8, 1.0)),
    Some(hex(0x7CA8FF, 1.0)),
    Some(hex(0xFF8A7C, 1.0)),
];

impl DemoState {
    fn new(frame_id: ElementId, initial_tab: usize) -> Self {
        let frame = Frame::new(Element::new(frame_id, 0.0, 0.0, 0.0, 0.0), "simona_main");

        let mut nav = Navigation::new(
            Element::new(ElementId(10), 0.0, 0.0, 0.0, 0.0).with_parent(frame_id),
            NavOrientation::Vertical,
            NavItemStyle::IconAndText,
        );
        nav.active_index = initial_tab.min(3);
        nav.push(NavItem::new("modules", "Modules").with_icon(IconKind::Aim));
        nav.push(NavItem::new("visuals", "Visuals").with_icon(IconKind::Eye));
        nav.push(NavItem::new("config", "Config").with_icon(IconKind::Sliders));
        nav.push(NavItem::new("hud_dnd", "HUD & DnD").with_icon(IconKind::Grid));

        // Context menu on right-click over any navigation item (color, order, rename).
        let nav_burger = BurgerWindow::new(
            Element::new(ElementId(15), 0.0, 0.0, 0.0, 0.0),
            ElementId(10),
            vec![
                BurgerItem::new(IconKind::ArrowUp, "Move Up"),
                BurgerItem::new(IconKind::ArrowDown, "Move Down"),
                BurgerItem::new(IconKind::Palette, "Cycle Color"),
                BurgerItem::new(IconKind::Edit, "Rename"),
            ],
        );

        let cards = vec![
            ModuleCard::new(Element::new(ElementId(101), 0.0, 0.0, 0.0, 0.0), "Aimbot")
                .with_enabled(true)
                .with_bind(BindState::new(Some(Key::F), BindMode::Toggle)),
            ModuleCard::new(Element::new(ElementId(102), 0.0, 0.0, 0.0, 0.0), "Triggerbot")
                .with_bind(BindState::new(Some(Key::V), BindMode::Hold)),
            ModuleCard::new(Element::new(ElementId(103), 0.0, 0.0, 0.0, 0.0), "Anti-Aim"),
            ModuleCard::new(Element::new(ElementId(104), 0.0, 0.0, 0.0, 0.0), "Auto Sprint")
                .with_enabled(true),
            ModuleCard::new(Element::new(ElementId(105), 0.0, 0.0, 0.0, 0.0), "Bunnyhop"),
            ModuleCard::new(Element::new(ElementId(106), 0.0, 0.0, 0.0, 0.0), "Fake Lag")
                .with_bind(BindState::new(Some(Key::Z), BindMode::Toggle)),
        ];

        let mut visuals_board = board_v(Element::new(ElementId(200), 0.0, 0.0, 0.0, 0.0), "Visuals");
        visuals_board.push(
            BoolSetting::new(Element::new(ElementId(201), 0.0, 0.0, 0.0, 0.0), "Player ESP", true)
                .with_style(BoolStyle::Toggle)
                .with_bind(BindState::new(Some(Key::G), BindMode::Toggle)),
        );
        visuals_board.push(SliderSetting::new(
            Element::new(ElementId(202), 0.0, 0.0, 0.0, 0.0),
            "Max Distance",
            280.0,
            25.0,
            600.0,
        ));
        visuals_board.push(MultiBoolSetting::new(
            Element::new(ElementId(203), 0.0, 0.0, 0.0, 0.0),
            "Elements",
            vec![
                ("Box".into(), true),
                ("Health".into(), true),
                ("Name".into(), false),
                ("Tracers".into(), false),
            ],
        ));
        visuals_board.push(ColorSetting::new(
            Element::new(ElementId(204), 0.0, 0.0, 0.0, 0.0),
            "Accent Color",
            [0.69, 0.48, 0.33, 1.0],
        ));
        let long_modes: Vec<String> = (1..=24).map(|i| format!("Preset #{i:02}")).collect();
        visuals_board.push(ModeSetting::new(
            Element::new(ElementId(205), 0.0, 0.0, 0.0, 0.0),
            "Long List (24)",
            long_modes,
        ));

        let mut config_board = board_v(Element::new(ElementId(300), 0.0, 0.0, 0.0, 96.0), "Config");
        config_board.push(TextFieldSetting::new(
            Element::new(ElementId(301), 0.0, 0.0, 0.0, 0.0),
            "Profile",
            "default",
        ));
        config_board.push(BindSetting::new(
            Element::new(ElementId(302), 0.0, 0.0, 0.0, 0.0),
            "Menu Key",
            BindState::new(Some(Key::Insert), BindMode::Toggle),
        ));

        let mut config_actions = board_h(Element::new(ElementId(310), 0.0, 0.0, 0.0, 44.0), "Actions");
        config_actions.push(ButtonSetting::new(
            Element::new(ElementId(303), 0.0, 0.0, 128.0, 34.0),
            "Save Config",
        ));
        config_actions.push(ButtonSetting::new(
            Element::new(ElementId(304), 0.0, 0.0, 128.0, 34.0),
            "Load Config",
        ));

        let hud_drag_toggle = BoolSetting::new(
            Element::new(ElementId(401), 0.0, 0.0, 0.0, 0.0),
            "Allow HUD Dragging (can_drag)",
            true,
        )
        .with_style(BoolStyle::Toggle);

        // Display mode per item: 0 = icon + text, 1 = text only, 2 = icon only (RMB cycles mode).
        let dnd_items = vec![
            (DndItemId(1), "Name", IconKind::Eye, 0, DropZoneId(1)),
            (DndItemId(2), "Health", IconKind::Zap, 0, DropZoneId(2)),
            (DndItemId(3), "Weapon", IconKind::Aim, 1, DropZoneId(3)),
            (DndItemId(4), "Flags", IconKind::Key, 2, DropZoneId(3)),
        ];

        let watermark = Watermark::new(ElementId(601), 500.0, 44.0).with_can_drag(true);
        let keybinds_hud = HudContainer::new(ElementId(602), "Keybinds", 420.0, 198.0)
            .with_icon(IconKind::Key)
            .with_can_drag(true);
        let timer_hud = TimerWidget::new(ElementId(603), "Action Timer", 420.0, 366.0)
            .with_icon(IconKind::Clock)
            .with_can_drag(true);
        let mut notifications = NotificationManager::new();
        notifications.push_with_icon(
            ToastLevel::Success,
            Some(IconKind::Plug),
            "Module Ready",
            Some("Custom icon notification".into()),
            60.0,
        );

        Self {
            frame,
            nav,
            nav_burger,
            burger_target_tab: None,
            rename_tab: None,
            tab_color_step: 0,
            cards,
            visuals_board,
            config_board,
            config_actions,
            settings_popup: None,
            bind_popup: None,
            hud_drag_toggle,
            dnd_board: DndBoard::new(),
            dnd_items,
            watermark,
            keybinds_hud,
            timer_hud,
            notifications,
        }
    }

    fn open_settings_for(&mut self, title: &str, pos: [f32; 2]) {
        let mut sw = SettingsWindow::new(
            Element::new(ElementId(500), pos[0], pos[1], 0.0, 0.0),
            ElementId(1),
        )
        .with_title(format!("{title} Settings"));
        sw.push(
            BoolSetting::new(Element::new(ElementId(501), 0.0, 0.0, 0.0, 0.0), "Silent Mode", true)
                .with_style(BoolStyle::Toggle)
                .with_bind(BindState::new(Some(Key::X), BindMode::Toggle)),
        );
        sw.push(
            SliderSetting::new(Element::new(ElementId(502), 0.0, 0.0, 0.0, 0.0), "FOV", 59.9, 1.0, 180.0)
                .with_bind(BindState::new(None, BindMode::Hold)),
        );
        sw.push(ModeSetting::new(
            Element::new(ElementId(503), 0.0, 0.0, 0.0, 0.0),
            "Hitbox",
            vec!["Head".into(), "Chest".into(), "Nearest".into()],
        ));
        self.settings_popup = Some(sw);
    }

    fn open_bind_for(&mut self, idx: usize, pos: [f32; 2]) {
        if let Some(card) = self.cards.get(idx) {
            let bw = BindWindow::new(
                Element::new(ElementId(600), pos[0], pos[1], 0.0, 0.0),
                card.element.id,
                card.title.clone(),
                card.bind,
            );
            self.bind_popup = Some((idx, bw));
        }
    }

    fn has_overlay(&self) -> bool {
        self.settings_popup.is_some() || self.bind_popup.is_some() || self.rename_tab.is_some()
    }

    fn draw_content(&mut self, ui: &imgui::Ui, fonts: FontSet) {
        let m = UiMetrics::default();
        let mut open_settings_title: Option<String> = None;
        let mut open_bind_idx: Option<usize> = None;

        let cards = &mut self.cards;
        let visuals_board = &mut self.visuals_board;
        let config_board = &mut self.config_board;
        let config_actions = &mut self.config_actions;
        let hud_drag_toggle = &mut self.hud_drag_toggle;
        let dnd_board = &mut self.dnd_board;
        let dnd_items = &mut self.dnd_items;

        let active_id = self
            .nav
            .items
            .get(self.nav.active_index)
            .map(|i| i.id.clone())
            .unwrap_or_default();

        let nav_ev = self.frame.draw_with_nav(ui, &mut self.nav, |ui, _| match active_id.as_str() {
            "modules" => {
                {
                    let _f = ui.push_font(fonts.title);
                    ui.text("Modules");
                }
                ui.dummy([0.0, m.padding()]);

                let gap = m.medium_padding();
                let avail_w = ui.content_region_avail()[0];
                let col_w = ((avail_w - gap) * 0.5).max(190.0 * m.scale);

                let start_x = ui.cursor_pos()[0];
                let mut row_y = ui.cursor_pos()[1];
                for (i, card) in cards.iter_mut().enumerate() {
                    let col = i % 2;
                    card.element.width = col_w;
                    ui.set_cursor_pos([start_x + col as f32 * (col_w + gap), row_y]);
                    match card.draw_card(ui) {
                        CardAction::OpenSettings => open_settings_title = Some(card.title.clone()),
                        CardAction::OpenBind => open_bind_idx = Some(i),
                        _ => {}
                    }
                    if col == 1 {
                        row_y = ui.cursor_pos()[1];
                    }
                }
            }
            "visuals" => {
                {
                    let _f = ui.push_font(fonts.title);
                    ui.text("Visuals");
                }
                ui.dummy([0.0, m.padding()]);
                visuals_board.draw(ui);
            }
            "hud_dnd" => {
                {
                    let _f = ui.push_font(fonts.title);
                    ui.text("HUD & Drag-and-Drop");
                }
                ui.dummy([0.0, m.half_padding()]);
                hud_drag_toggle.draw(ui);
                ui.dummy([0.0, m.half_padding()]);

                let origin = ui.cursor_screen_pos();
                let avail = ui.content_region_avail();
                let scene_w = avail[0].max(360.0);
                let scene_h = (avail[1] - m.padding()).max(260.0);
                let scene_rect = Rect::new(origin[0], origin[1], scene_w, scene_h);

                let pad = m.padding();
                let top_h = (56.0 * m.scale).round();
                let top_rect = Rect::new(
                    scene_rect.x + pad,
                    scene_rect.y + pad,
                    scene_rect.w - pad * 2.0,
                    top_h,
                );
                let body_y = top_rect.y + top_rect.h + pad;
                let body_h = (scene_rect.h - top_h - pad * 3.0).max(120.0);
                let circle_r = (body_h * 0.38).min(scene_rect.w * 0.16);
                let circle_center = [scene_rect.x + pad + circle_r + 8.0, body_y + body_h * 0.5];
                let tri_w = scene_rect.w * 0.28;
                let tri_x = scene_rect.x + scene_rect.w - pad - tri_w;
                let tri_verts = vec![
                    [tri_x + tri_w * 0.5, body_y],
                    [tri_x + tri_w, body_y + body_h],
                    [tri_x, body_y + body_h],
                ];

                let zones = [
                    DropZoneSpec::new(DropZoneId(1), DropShape::Rect(top_rect))
                        .with_layout(ZoneLayout::Horizontal)
                        .with_align(ZoneAlign::Center),
                    DropZoneSpec::new(
                        DropZoneId(2),
                        DropShape::Circle {
                            center: circle_center,
                            radius: circle_r,
                        },
                    )
                    .with_max_items(2),
                    DropZoneSpec::new(DropZoneId(3), DropShape::Polygon(tri_verts)),
                ];

                let view_items: Vec<DndItem<'_>> = dnd_items
                    .iter()
                    .map(|&(id, label, icon, mode, zone)| match mode {
                        0 => DndItem::new(id, label, zone).with_icon(icon),
                        2 => DndItem::icon_only(id, icon, zone),
                        _ => DndItem::new(id, label, zone),
                    })
                    .collect();

                let res = dnd_board.draw_scene_ex(ui, scene_rect, &zones, &view_items, |ui, b| {
                    let theme = active_theme();
                    let cx = b.x + b.w * 0.5;
                    let cy = body_y + body_h * 0.5;
                    let obj = Rect::new(
                        cx - 38.0 * m.scale,
                        cy - 52.0 * m.scale,
                        76.0 * m.scale,
                        104.0 * m.scale,
                    );
                    let dl = ui.get_window_draw_list();
                    dl.add_rect(obj.min(), obj.max(), apply_alpha(theme.surface_container_high))
                        .rounding(theme.radius * m.scale)
                        .filled(true)
                        .build();
                    dl.add_rect(obj.min(), obj.max(), apply_alpha(theme.outline))
                        .rounding(theme.radius * m.scale)
                        .thickness(1.2)
                        .build();
                });
                if let Some(ev) = res.dropped
                    && let Some(pos) = dnd_items.iter().position(|it| it.0 == ev.item_id)
                {
                    let mut entry = dnd_items.remove(pos);
                    entry.4 = ev.to_zone;
                    let mut seen = 0usize;
                    let mut insert_at = dnd_items.len();
                    for (idx, it) in dnd_items.iter().enumerate() {
                        if it.4 == ev.to_zone {
                            if seen == ev.index {
                                insert_at = idx;
                                break;
                            }
                            seen += 1;
                        }
                    }
                    dnd_items.insert(insert_at, entry);
                }
                if let Some(ctx) = res.context_click
                    && let Some(entry) = dnd_items.iter_mut().find(|it| it.0 == ctx.item_id)
                {
                    entry.3 = (entry.3 + 1) % 3;
                }
                ui.dummy([scene_w, scene_h]);
            }
            _ => {
                {
                    let _f = ui.push_font(fonts.title);
                    ui.text("Config");
                }
                ui.dummy([0.0, m.padding()]);
                config_board.draw(ui);
                ui.dummy([0.0, m.half_padding()]);
                config_actions.draw(ui);
            }
        });

        if let Some(idx) = nav_ev.right_clicked {
            self.burger_target_tab = Some(idx);
            self.nav_burger.open(ui);
        }

        if let Some(action_idx) = self.nav_burger.draw_popup(ui)
            && let Some(tab_idx) = self.burger_target_tab {
                match action_idx {
                    0 => self.nav.move_up(tab_idx),
                    1 => self.nav.move_down(tab_idx),
                    2 => {
                        self.tab_color_step = (self.tab_color_step + 1) % TAB_PALETTE.len();
                        self.nav.set_color(tab_idx, TAB_PALETTE[self.tab_color_step]);
                    }
                    3 => {
                        if let Some(item) = self.nav.items.get(tab_idx) {
                            self.rename_tab = Some((tab_idx, item.label.clone()));
                        }
                    }
                    _ => {}
                }
            }

        if let Some(title) = open_settings_title {
            let pos = spawn_at_cursor(ui, DEFAULT_POPUP_WIDTH, 190.0);
            self.open_settings_for(&title, pos);
        }
        if let Some(i) = open_bind_idx {
            let pos = spawn_at_cursor(ui, DEFAULT_POPUP_WIDTH, 130.0);
            self.open_bind_for(i, pos);
        }
    }

    /// Draws popup overlays after the root window to preserve Z-order and block lower layers.
    fn draw_overlays(&mut self, ui: &imgui::Ui, fonts: FontSet) {
        let m = UiMetrics::default();
        let bind_open = self.bind_popup.is_some();

        if let Some((tab_idx, buf)) = &mut self.rename_tab {
            let mut keep = true;
            let _bg = ui.push_style_color(StyleColor::WindowBg, ui.style_color(StyleColor::ChildBg));
            ui.window("##rename_tab")
                .size_constraints([240.0 * m.scale, 0.0], [240.0 * m.scale, f32::MAX])
                .flags(
                    WindowFlags::NO_TITLE_BAR
                        | WindowFlags::NO_COLLAPSE
                        | WindowFlags::NO_RESIZE
                        | WindowFlags::ALWAYS_AUTO_RESIZE,
                )
                .build(|| {
                    ui.text("Rename Tab");
                    let _w = ui.push_item_width(-1.0);
                    if ui.input_text("##rename_input", buf).enter_returns_true(true).build() {
                        self.nav.rename(*tab_idx, buf.clone());
                        keep = false;
                    }
                    if ui.button_with_size("Apply##rename_ok", [100.0 * m.scale, 28.0 * m.scale]) {
                        self.nav.rename(*tab_idx, buf.clone());
                        keep = false;
                    }
                    ui.same_line();
                    if ui.button_with_size("Cancel##rename_cancel", [100.0 * m.scale, 28.0 * m.scale]) {
                        keep = false;
                    }
                });
            if !keep {
                self.rename_tab = None;
            }
        }

        if let Some(sw) = &mut self.settings_popup
            && !sw.draw_window(ui, Some(fonts.title), bind_open) {
                self.settings_popup = None;
            }

        if let Some((idx, bw)) = &mut self.bind_popup {
            let alive = bw.draw_window(ui);
            if let Some(card) = self.cards.get_mut(*idx) {
                card.bind = bw.bind;
            }
            if !alive {
                self.bind_popup = None;
            }
        }

        let show_hud = self
            .nav
            .items
            .get(self.nav.active_index)
            .is_some_and(|it| it.id == "hud_dnd");
        if show_hud {
            let allow_drag = self.hud_drag_toggle.value;
            self.watermark.draggable.can_drag = allow_drag;
            self.keybinds_hud.draggable.can_drag = allow_drag;
            self.timer_hud.draggable.can_drag = allow_drag;

            self.watermark.draw(ui, &["Simona", "144 fps", "12 ms"]);
            let rows = [
                HudRow::new("Aimbot")
                    .with_right("[F] Toggle")
                    .with_style(HudRowStyle::Accent),
                HudRow::new("Triggerbot")
                    .with_right("[V] Hold")
                    .with_style(HudRowStyle::Normal),
                HudRow::new("Fake Lag")
                    .with_right("[Z] Off")
                    .with_style(HudRowStyle::Muted),
            ];
            self.keybinds_hud.draw_rows(ui, &rows);
            let progress = ((ui.time() * 0.25).sin() * 0.5 + 0.5) as f32;
            let theme = active_theme();
            self.timer_hud.bar_color = Some(if progress < 0.25 {
                theme.danger
            } else {
                theme.primary
            });
            let mut buf = [0u8; 16];
            let label = {
                use std::io::Write;
                let mut cur = std::io::Cursor::new(&mut buf[..]);
                let _ = write!(cur, "{:.1}s", progress * 40.0);
                let len = cur.position() as usize;
                std::str::from_utf8(&buf[..len]).unwrap_or("0.0s")
            };
            self.timer_hud.draw(ui, label, progress);
            self.notifications.draw(ui);
        }
    }
}

fn save_ppm(path: &str, width: u32, height: u32, rgba: &[u8]) {
    let mut f = File::create(path).expect("failed to create screenshot file");
    writeln!(f, "P6\n{width} {height}\n255").unwrap();
    let stride = (width as usize) * 4;
    for y in (0..height as usize).rev() {
        let row = &rgba[y * stride..(y + 1) * stride];
        for px in row.as_chunks::<4>().0 {
            f.write_all(&px[0..3]).unwrap();
        }
    }
}

fn main() {
    let cli = parse_args();
    let title = match cli.mode {
        DemoMode::App => "Simona - App Demo",
        DemoMode::Window => "Simona - Overlay Demo",
    };

    let win_w = 940u32;
    let win_h = 580u32;
    let event_loop = EventLoop::new().expect("failed to create event loop");
    let (window, display) = glium::backend::glutin::SimpleWindowBuilder::new()
        .with_title(title)
        .with_inner_size(win_w, win_h)
        .build(&event_loop);

    if cli.mode == DemoMode::App {
        window.set_decorations(false);
    }
    if cli.screenshot.is_some() {
        window.set_visible(false);
    }

    let mut imgui = Context::create();
    let fonts = simona_ui::init_context(&mut imgui, 1.0, SimonaTheme::matte_dark());

    let mut platform = WinitPlatform::init(&mut imgui);
    platform.attach_window(imgui.io_mut(), &window, HiDpiMode::Default);

    let mut renderer = Renderer::init(&mut imgui, &display).expect("failed to init renderer");
    if let Some(atlas) = simona_ui::backend::svg::IconAtlas::build_builtin(64) {
        let raw = glium::texture::RawImage2d::from_raw_rgba(
            atlas.image.rgba.clone(),
            (atlas.image.width, atlas.image.height),
        );
        let gl_tex = Texture2d::new(&display, raw).expect("icon atlas texture");
        let tex_id = renderer.textures().insert(imgui_glium_renderer::Texture {
            texture: std::rc::Rc::new(gl_tex),
            sampler: glium::uniforms::SamplerBehavior::default(),
        });
        simona_ui::style::icons::register_atlas(tex_id, &atlas);
    }
    let mut last_frame = Instant::now();

    let mut demo = DemoState::new(ElementId(1), cli.tab);
    if cli.open_settings {
        demo.open_settings_for("Aimbot", [220.0, 270.0]);
    }
    if cli.open_bind {
        demo.open_bind_for(0, [620.0, 270.0]);
    }

    let mut titlebar = TitlebarController::new(
        Element::new(ElementId(2), 0.0, 0.0, 0.0, 0.0),
        TitlebarKind::Auto,
        WindowButtons {
            closable: true,
            minimizable: true,
            maximizable: true,
        },
    );
    let mut overlay_window = Window::new(
        Element::new(ElementId(3), 80.0, 50.0, 760.0, 460.0),
        "##simona_overlay",
        WindowButtons::default(),
    );

    if let Some(path) = cli.screenshot {
        let tex = Texture2d::empty(&display, win_w, win_h).expect("failed to create offscreen tex");
        for _ in 0..3 {
            imgui.io_mut().display_size = [win_w as f32, win_h as f32];
            imgui.io_mut().display_framebuffer_scale = [1.0, 1.0];
            imgui.io_mut().delta_time = 1.0 / 60.0;

            let ui = imgui.frame();
            draw_scene(cli.mode, ui, fonts, &mut demo, &mut titlebar, &mut overlay_window);

            let mut fb = SimpleFrameBuffer::new(&display, &tex).expect("failed to create fb");
            let bg = SimonaTheme::matte_dark().background;
            fb.clear_color_srgb(bg[0], bg[1], bg[2], 1.0);
            let draw_data = imgui.render();
            renderer.render(&mut fb, draw_data).expect("render failed");
        }
        let raw: RawImage2d<u8> = tex.read();
        save_ppm(&path, raw.width, raw.height, &raw.data);
        return;
    }

    #[allow(deprecated)]
    event_loop
        .run(move |event, elwt| match event {
            Event::NewEvents(_) => {
                let now = Instant::now();
                imgui.io_mut().update_delta_time(now - last_frame);
                last_frame = now;
            }
            Event::AboutToWait => {
                platform
                    .prepare_frame(imgui.io_mut(), &window)
                    .expect("prepare_frame failed");
                window.request_redraw();
            }
            Event::WindowEvent {
                event: WindowEvent::RedrawRequested,
                ..
            } => {
                let tb_action = {
                    let ui = imgui.frame();
                    let action = draw_scene(
                        cli.mode,
                        ui,
                        fonts,
                        &mut demo,
                        &mut titlebar,
                        &mut overlay_window,
                    );

                    let mut target = display.draw();
                    let bg = SimonaTheme::matte_dark().background;
                    target.clear_color_srgb(bg[0], bg[1], bg[2], 1.0);
                    platform.prepare_render(ui, &window);
                    let draw_data = imgui.render();
                    renderer
                        .render(&mut target, draw_data)
                        .expect("render failed");
                    target.finish().expect("swap buffers failed");
                    action
                };

                match tb_action {
                    TitlebarAction::Drag => {
                        let _ = window.drag_window();
                    }
                    TitlebarAction::Minimize => window.set_minimized(true),
                    TitlebarAction::Maximize => window.set_maximized(!window.is_maximized()),
                    TitlebarAction::Close => elwt.exit(),
                    TitlebarAction::None => {}
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => elwt.exit(),
            Event::WindowEvent {
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                if new_size.width > 0 && new_size.height > 0 {
                    display.resize((new_size.width, new_size.height));
                }
                platform.handle_event(imgui.io_mut(), &window, &event);
            }
            event => {
                platform.handle_event(imgui.io_mut(), &window, &event);
            }
        })
        .expect("event loop error");
}

fn draw_scene(
    mode: DemoMode,
    ui: &imgui::Ui,
    fonts: FontSet,
    demo: &mut DemoState,
    titlebar: &mut TitlebarController,
    overlay_window: &mut Window,
) -> TitlebarAction {
    let mut tb_action = TitlebarAction::None;

    let blocked = demo.has_overlay();
    match mode {
        DemoMode::App => {
            let [w, h] = ui.io().display_size;
            let mut flags = WindowFlags::NO_TITLE_BAR
                | WindowFlags::NO_RESIZE
                | WindowFlags::NO_MOVE
                | WindowFlags::NO_COLLAPSE
                | WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS;
            if blocked {
                flags |= WindowFlags::NO_INPUTS;
            }
            ui.window("##simona_app_root")
                .position([0.0, 0.0], Condition::Always)
                .size([w, h], Condition::Always)
                .flags(flags)
                .build(|| {
                    tb_action = titlebar.draw_bar(ui);
                    ui.spacing();
                    demo.draw_content(ui, fonts);
                });
        }
        DemoMode::Window => {
            overlay_window.input_blocked = blocked;
            overlay_window.draw_with(ui, |ui| {
                demo.draw_content(ui, fonts);
            });
        }
    }

    demo.draw_overlays(ui, fonts);

    tb_action
}
