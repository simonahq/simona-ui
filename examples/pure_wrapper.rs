//! Pure wrapper demo mode (`./demo.sh pure`):
//! Builds the entire UI through `simona-ui` wrappers without direct `imgui` widget calls.

use glium::framebuffer::SimpleFrameBuffer;
use glium::texture::{RawImage2d, Texture2d};
use glium::Surface;
use imgui::{Context, Key};
use imgui_glium_renderer::Renderer;
use imgui_winit_support::{HiDpiMode, WinitPlatform};
use std::fs::File;
use std::io::Write;
use std::time::Instant;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;

use simona_ui::backend::bind::{BindMode, BindState};
use simona_ui::backend::settings::{
    BindSetting, BoolSetting, BoolStyle, ButtonSetting, ColorSetting, ModeSetting,
    MultiBoolSetting, SliderSetting, TextFieldSetting,
};
use simona_ui::style::colors::{SimonaTheme, hex};
use simona_ui::style::icons::IconKind;
use simona_ui::style::metrics::load_default_fonts;
use simona_ui::style::ui_card::{CardAction, ModuleCard};
use simona_ui::style::ui_divider::Divider;
use simona_ui::wrapper::boards::board_h::board_h_with_options;
use simona_ui::wrapper::boards::board_v::board_v;
use simona_ui::wrapper::boards::{Board, BoardOptions};
use simona_ui::wrapper::element::{Element, ElementId, Widget};
use simona_ui::wrapper::frames::Frame;
use simona_ui::wrapper::navigation::{NavItem, NavItemStyle, NavOrientation, Navigation};
use simona_ui::wrapper::windows::bind_window::BindWindow;
use simona_ui::wrapper::windows::burger_window::{BurgerItem, BurgerWindow};
use simona_ui::wrapper::windows::header::DEFAULT_POPUP_WIDTH;
use simona_ui::wrapper::windows::settings_window::SettingsWindow;
use simona_ui::wrapper::windows::shell::spawn_at_cursor;
use simona_ui::wrapper::windows::{Window, WindowButtons};

struct PureMenu {
    root_window: Window,
    frame: Frame,
    nav: Navigation,
    burger: BurgerWindow,
    burger_tab: Option<usize>,
    combat_cards: Vec<ModuleCard>,
    visuals_board: Board,
    config_board: Board,
    settings_win: Option<SettingsWindow>,
    bind_win: Option<(usize, BindWindow)>,
}

impl PureMenu {
    fn new(open_color: bool, open_dropdown: bool) -> Self {
        let win_id = ElementId(1);
        let root_window = Window::new(
            Element::new(win_id, 60.0, 40.0, 820.0, 500.0),
            "##simona_pure",
            WindowButtons::default(),
        )
        .with_title_bar(false)
        .with_resizable(false);

        let frame = Frame::new(Element::new(ElementId(2), 0.0, 0.0, 0.0, 0.0), "pure_frame");

        let mut nav = Navigation::new(
            Element::new(ElementId(3), 0.0, 0.0, 0.0, 0.0).with_parent(win_id),
            NavOrientation::Horizontal,
            NavItemStyle::IconAndText,
        );
        nav.push(NavItem::new("combat", "Combat").with_icon(IconKind::Grid));
        nav.push(
            NavItem::new("visuals", "Visuals")
                .with_icon(IconKind::Eye)
                .with_color(hex(0x79E2A8, 1.0)),
        );
        nav.push(NavItem::new("config", "Config").with_icon(IconKind::Sliders));

        if open_color {
            nav.active_index = 1;
        }

        let burger = BurgerWindow::new(
            Element::new(ElementId(4), 0.0, 0.0, 0.0, 0.0),
            ElementId(3),
            vec![
                BurgerItem::new(IconKind::ArrowUp, "Move Left"),
                BurgerItem::new(IconKind::ArrowDown, "Move Right"),
                BurgerItem::new(IconKind::Palette, "Reset Color"),
            ],
        );

        let combat_cards = vec![
            ModuleCard::new(Element::new(ElementId(10), 0.0, 0.0, 360.0, 0.0), "Aimbot")
                .with_subtitle("Configurable with LMB buttons")
                .with_enabled(true)
                .with_bind(BindState::new(Some(Key::F), BindMode::Toggle)),
            ModuleCard::new(Element::new(ElementId(11), 0.0, 0.0, 360.0, 0.0), "Triggerbot")
                .with_bind(BindState::new(Some(Key::V), BindMode::Hold)),
            ModuleCard::new(Element::new(ElementId(12), 0.0, 0.0, 360.0, 0.0), "Auto Sprint")
                .with_settings(false)
                .with_enabled(true),
        ];

        let mut visuals_board = board_v(Element::new(ElementId(20), 0.0, 0.0, 0.0, 0.0), "Visuals");
        visuals_board.push(
            BoolSetting::new(Element::new(ElementId(21), 0.0, 0.0, 0.0, 0.0), "Player ESP", true)
                .with_style(BoolStyle::Toggle)
                .with_bind(BindState::new(Some(Key::G), BindMode::Toggle)),
        );
        visuals_board.push(SliderSetting::new(
            Element::new(ElementId(22), 0.0, 0.0, 0.0, 0.0),
            "Render Distance",
            320.0,
            25.0,
            600.0,
        ));
        visuals_board.push(Divider::new(Element::new(ElementId(23), 0.0, 0.0, 0.0, 0.0)));
        let mut color_alpha = ColorSetting::new(
            Element::new(ElementId(24), 0.0, 0.0, 0.0, 0.0),
            "Box Color (RGBA)",
            [0.69, 0.48, 0.33, 0.85],
        )
        .with_alpha(true);
        if open_color {
            color_alpha.open = true;
            color_alpha.open_anim.snap(1.0);
        }
        visuals_board.push(color_alpha);
        visuals_board.push(
            ColorSetting::new(
                Element::new(ElementId(25), 0.0, 0.0, 0.0, 0.0),
                "Glow Color (RGB only)",
                [0.47, 0.89, 0.66, 1.0],
            )
            .with_alpha(false),
        );
        let mut mode = ModeSetting::new(
            Element::new(ElementId(26), 0.0, 0.0, 0.0, 0.0),
            "Box Style",
            vec!["Full".into(), "Corners".into(), "Filled".into()],
        );
        if open_dropdown {
            mode.open = true;
            mode.open_anim.snap(1.0);
        }
        visuals_board.push(mode);
        visuals_board.push(MultiBoolSetting::new(
            Element::new(ElementId(27), 0.0, 0.0, 0.0, 0.0),
            "Flags",
            vec![
                ("Health".into(), true),
                ("Weapon".into(), true),
                ("Distance".into(), false),
            ],
        ));

        let mut config_board = board_h_with_options(
            Element::new(ElementId(30), 0.0, 0.0, 0.0, 0.0),
            "Config",
            BoardOptions {
                max_in_row: Some(1),
                max_in_col: None,
            },
        );
        config_board.push(TextFieldSetting::new(
            Element::new(ElementId(31), 0.0, 0.0, 0.0, 0.0),
            "Profile",
            "legit",
        ));
        config_board.push(BindSetting::new(
            Element::new(ElementId(32), 0.0, 0.0, 0.0, 0.0),
            "Menu Toggle",
            BindState::new(Some(Key::Insert), BindMode::Toggle),
        ));
        config_board.push(Divider::new(Element::new(ElementId(33), 0.0, 0.0, 0.0, 0.0)));
        config_board.push(ButtonSetting::new(
            Element::new(ElementId(34), 0.0, 0.0, 140.0, 34.0),
            "Save Profile",
        ));

        Self {
            root_window,
            frame,
            nav,
            burger,
            burger_tab: None,
            combat_cards,
            visuals_board,
            config_board,
            settings_win: None,
            bind_win: None,
        }
    }

    fn draw(&mut self, ui: &imgui::Ui, title_font: imgui::FontId) {
        let mut open_settings: Option<String> = None;
        let mut open_bind: Option<usize> = None;

        let frame = &mut self.frame;
        let nav = &mut self.nav;
        let burger = &mut self.burger;
        let burger_tab = &mut self.burger_tab;
        let cards = &mut self.combat_cards;
        let visuals = &mut self.visuals_board;
        let config = &mut self.config_board;

        let blocked = self.settings_win.is_some() || self.bind_win.is_some();
        self.root_window.input_blocked = blocked;
        self.root_window.draw_with(ui, |ui| {
            let active_id = nav
                .items
                .get(nav.active_index)
                .map(|i| i.id.clone())
                .unwrap_or_default();

            let ev = frame.draw_with_nav(ui, nav, |ui, _| match active_id.as_str() {
                "combat" => {
                    for (i, card) in cards.iter_mut().enumerate() {
                        match card.draw_card(ui) {
                            CardAction::OpenSettings => open_settings = Some(card.title.clone()),
                            CardAction::OpenBind => open_bind = Some(i),
                            _ => {}
                        }
                    }
                }
                "visuals" => visuals.draw(ui),
                _ => config.draw(ui),
            });

            if let Some(idx) = ev.right_clicked {
                *burger_tab = Some(idx);
                burger.open(ui);
            }
            if let Some(act) = burger.draw_popup(ui) {
                if let Some(idx) = *burger_tab {
                    match act {
                        0 => nav.move_up(idx),
                        1 => nav.move_down(idx),
                        2 => nav.set_color(idx, None),
                        _ => {}
                    }
                }
            }
        });

        if let Some(title) = open_settings {
            let pos = spawn_at_cursor(ui, DEFAULT_POPUP_WIDTH, 190.0);
            let mut sw = SettingsWindow::new(
                Element::new(ElementId(700), pos[0], pos[1], 0.0, 0.0),
                ElementId(1),
            )
            .with_title(format!("{title} Settings"));
            sw.push(
                BoolSetting::new(Element::new(ElementId(701), 0.0, 0.0, 0.0, 0.0), "Silent", true)
                    .with_style(BoolStyle::Toggle)
                    .with_bind(BindState::new(Some(Key::X), BindMode::Toggle)),
            );
            sw.push(
                SliderSetting::new(Element::new(ElementId(702), 0.0, 0.0, 0.0, 0.0), "FOV", 36.0, 1.0, 180.0)
                    .with_bind(BindState::new(None, BindMode::Hold)),
            );
            sw.push(ModeSetting::new(
                Element::new(ElementId(703), 0.0, 0.0, 0.0, 0.0),
                "Target",
                vec!["Head".into(), "Chest".into(), "Nearest".into()],
            ));
            self.settings_win = Some(sw);
        }

        if let Some(i) = open_bind {
            if let Some(card) = self.combat_cards.get(i) {
                let pos = spawn_at_cursor(ui, DEFAULT_POPUP_WIDTH, 130.0);
                self.bind_win = Some((
                    i,
                    BindWindow::new(
                        Element::new(ElementId(750), pos[0], pos[1], 0.0, 0.0),
                        card.element.id,
                        card.title.clone(),
                        card.bind,
                    ),
                ));
            }
        }

        let bind_open = self.bind_win.is_some();
        if let Some(sw) = &mut self.settings_win {
            if !sw.draw_window(ui, Some(title_font), bind_open) {
                self.settings_win = None;
            }
        }
        if let Some((idx, bw)) = &mut self.bind_win {
            let alive = bw.draw_window(ui);
            if let Some(card) = self.combat_cards.get_mut(*idx) {
                card.bind = bw.bind;
            }
            if !alive {
                self.bind_win = None;
            }
        }
    }
}

fn save_ppm(path: &str, width: u32, height: u32, rgba: &[u8]) {
    let mut f = File::create(path).expect("failed to create screenshot file");
    writeln!(f, "P6\n{width} {height}\n255").unwrap();
    let stride = (width as usize) * 4;
    for y in (0..height as usize).rev() {
        let row = &rgba[y * stride..(y + 1) * stride];
        for px in row.chunks_exact(4) {
            f.write_all(&px[0..3]).unwrap();
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let screenshot = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let open_color = args.iter().any(|a| a == "--open-color");
    let open_dropdown = args.iter().any(|a| a == "--open-dropdown");

    let win_w = 940u32;
    let win_h = 580u32;
    let event_loop = EventLoop::new().expect("failed to create event loop");
    let (window, display) = glium::backend::glutin::SimpleWindowBuilder::new()
        .with_title("Simona - Pure Wrapper Demo")
        .with_inner_size(win_w, win_h)
        .build(&event_loop);

    if screenshot.is_some() {
        window.set_visible(false);
    }

    let mut imgui = Context::create();
    imgui.set_ini_filename(None);
    let fonts = load_default_fonts(&mut imgui, 1.0);
    SimonaTheme::matte_dark().apply(imgui.style_mut());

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
    let mut menu = PureMenu::new(open_color, open_dropdown);

    if let Some(path) = screenshot {
        let tex = Texture2d::empty(&display, win_w, win_h).expect("failed to create tex");
        for _ in 0..4 {
            imgui.io_mut().display_size = [win_w as f32, win_h as f32];
            imgui.io_mut().display_framebuffer_scale = [1.0, 1.0];
            imgui.io_mut().delta_time = 1.0 / 60.0;

            let ui = imgui.frame();
            menu.draw(ui, fonts.title);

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
                let ui = imgui.frame();
                menu.draw(ui, fonts.title);

                let mut target = display.draw();
                let bg = SimonaTheme::matte_dark().background;
                target.clear_color_srgb(bg[0], bg[1], bg[2], 1.0);
                platform.prepare_render(ui, &window);
                let draw_data = imgui.render();
                renderer
                    .render(&mut target, draw_data)
                    .expect("render failed");
                target.finish().expect("swap buffers failed");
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
