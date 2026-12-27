//! Shared `winit` + `glium` runner and headless PPM screenshot capture for examples.

use glium::Surface;
use glium::framebuffer::SimpleFrameBuffer;
use glium::texture::{RawImage2d, Texture2d};
use imgui::{Context, Io, Ui};
use imgui_glium_renderer::Renderer;
use imgui_winit_support::{HiDpiMode, WinitPlatform};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::time::Instant;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;

use simona_ui::style::colors::SimonaTheme;
use simona_ui::style::metrics::FontSet;
use simona_ui::wrapper::controllers::TitlebarAction;

pub struct ExampleConfig {
    pub title: &'static str,
    pub width: u32,
    pub height: u32,
    pub decorations: bool,
    pub load_icons: bool,
    pub theme: SimonaTheme,
    pub screenshot: Option<String>,
    pub screenshot_frames: usize,
}

impl ExampleConfig {
    pub fn new(title: &'static str, width: u32, height: u32) -> Self {
        Self {
            title,
            width,
            height,
            decorations: true,
            load_icons: true,
            theme: SimonaTheme::matte_dark(),
            screenshot: None,
            screenshot_frames: 4,
        }
    }
}

pub fn find_screenshot_arg(args: &[String]) -> Option<String> {
    args.iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn save_ppm(path: &str, width: u32, height: u32, rgba: &[u8]) {
    let mut f = BufWriter::new(File::create(path).expect("failed to create screenshot file"));
    writeln!(f, "P6\n{width} {height}\n255").expect("failed to write ppm header");
    let stride = (width as usize) * 4;
    for y in (0..height as usize).rev() {
        let row = &rgba[y * stride..(y + 1) * stride];
        for px in row.as_chunks::<4>().0 {
            f.write_all(&px[0..3]).expect("failed to write ppm pixel");
        }
    }
    f.flush().expect("failed to flush ppm file");
}

#[allow(clippy::too_many_arguments)]
fn capture_screenshot<D, I>(
    path: &str,
    display: &glium::Display<glium::glutin::surface::WindowSurface>,
    imgui: &mut Context,
    renderer: &mut Renderer,
    fonts: FontSet,
    config: &ExampleConfig,
    on_screenshot_frame: &mut I,
    draw: &mut D,
) where
    D: FnMut(&Ui, FontSet, &SimonaTheme) -> TitlebarAction,
    I: FnMut(usize, &mut Io),
{
    let tex = Texture2d::empty(display, config.width, config.height)
        .expect("failed to create offscreen tex");
    let bg = config.theme.background;
    for frame in 0..config.screenshot_frames {
        let io = imgui.io_mut();
        io.display_size = [config.width as f32, config.height as f32];
        io.display_framebuffer_scale = [1.0, 1.0];
        io.delta_time = 1.0 / 60.0;
        on_screenshot_frame(frame, io);

        let ui = imgui.frame();
        let _ = draw(ui, fonts, &config.theme);

        let mut fb = SimpleFrameBuffer::new(display, &tex).expect("failed to create fb");
        fb.clear_color_srgb(bg[0], bg[1], bg[2], 1.0);
        let draw_data = imgui.render();
        renderer.render(&mut fb, draw_data).expect("render failed");
    }
    let raw: RawImage2d<u8> = tex.read();
    save_ppm(path, raw.width, raw.height, &raw.data);
}

pub fn run_example<D, I>(config: ExampleConfig, mut on_screenshot_frame: I, mut draw: D)
where
    D: FnMut(&Ui, FontSet, &SimonaTheme) -> TitlebarAction + 'static,
    I: FnMut(usize, &mut Io),
{
    let event_loop = EventLoop::new().expect("failed to create event loop");
    let (window, display) = glium::backend::glutin::SimpleWindowBuilder::new()
        .with_title(config.title)
        .with_inner_size(config.width, config.height)
        .build(&event_loop);

    if !config.decorations {
        window.set_decorations(false);
    }
    if config.screenshot.is_some() {
        window.set_visible(false);
    }

    let mut imgui = Context::create();
    let fonts = simona_ui::init_context(&mut imgui, 1.0, config.theme);

    let mut platform = WinitPlatform::init(&mut imgui);
    platform.attach_window(imgui.io_mut(), &window, HiDpiMode::Default);

    let mut renderer = Renderer::init(&mut imgui, &display).expect("failed to init renderer");
    if config.load_icons
        && let Some(atlas) = simona_ui::backend::svg::IconAtlas::build_builtin(64)
    {
        let raw = RawImage2d::from_raw_rgba(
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

    if let Some(path) = config.screenshot.as_deref() {
        capture_screenshot(
            path,
            &display,
            &mut imgui,
            &mut renderer,
            fonts,
            &config,
            &mut on_screenshot_frame,
            &mut draw,
        );
        return;
    }

    let theme = config.theme;
    let bg = theme.background;
    let mut last_frame = Instant::now();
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
                    let action = draw(ui, fonts, &theme);

                    let mut target = display.draw();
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
