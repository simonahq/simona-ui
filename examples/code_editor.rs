//! Standalone code editor example demonstrating `draw_code_editor` with syntax highlighting
//! and headless screenshot capture (`--screenshot /tmp/simona-ui-editor.ppm`).

use glium::Surface;
use glium::framebuffer::SimpleFrameBuffer;
use glium::texture::{RawImage2d, Texture2d};
use imgui::{Condition, Context, WindowFlags};
use imgui_glium_renderer::Renderer;
use imgui_winit_support::{HiDpiMode, WinitPlatform};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::time::Instant;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;

use simona_ui::backend::syntax::SyntaxLanguage;
use simona_ui::style::colors::SimonaTheme;
use simona_ui::style::ui_code_editor::{CodeEditorOptions, draw_code_editor};

const SAMPLE_CODE: &str = "\
-- Version & token alignment check: 0.2.0-20.2.0-2
local version = \"0.2.0-20.2.0-2\"
local calc = 0.2.0-20.2.0-2

local function greet(name)
\tlocal label = \"Привет, \" .. name .. \"! (0.2.0-2)\"
\tprint(label, math.sin(42))
\treturn label
end

--[[ Multi-line block comment:
     tokens, selection, and caret must align pixel-for-pixel ]]
greet(\"Simona\")
";

fn save_ppm(path: &str, width: u32, height: u32, rgba: &[u8]) {
    let mut f = BufWriter::new(File::create(path).expect("failed to create screenshot file"));
    writeln!(f, "P6\n{width} {height}\n255").unwrap();
    let stride = (width as usize) * 4;
    for y in (0..height as usize).rev() {
        let row = &rgba[y * stride..(y + 1) * stride];
        for px in row.as_chunks::<4>().0 {
            f.write_all(&px[0..3]).unwrap();
        }
    }
    f.flush().unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let screenshot = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .cloned();

    let win_w = 820u32;
    let win_h = 460u32;
    let event_loop = EventLoop::new().expect("failed to create event loop");
    let (window, display) = glium::backend::glutin::SimpleWindowBuilder::new()
        .with_title("Simona - Code Editor")
        .with_inner_size(win_w, win_h)
        .build(&event_loop);

    if screenshot.is_some() {
        window.set_visible(false);
    }

    let theme = SimonaTheme::matte_dark();
    let mut imgui = Context::create();
    let fonts = simona_ui::init_context(&mut imgui, 1.0, theme);

    let mut platform = WinitPlatform::init(&mut imgui);
    platform.attach_window(imgui.io_mut(), &window, HiDpiMode::Default);
    let mut renderer = Renderer::init(&mut imgui, &display).expect("failed to init renderer");

    let mut source = SAMPLE_CODE.to_string();
    let opts = CodeEditorOptions {
        language: SyntaxLanguage::Lua,
        ..CodeEditorOptions::default()
    };

    if let Some(path) = screenshot {
        let tex = Texture2d::empty(&display, win_w, win_h).expect("failed to create tex");
        for frame in 0..4 {
            imgui.io_mut().display_size = [win_w as f32, win_h as f32];
            imgui.io_mut().display_framebuffer_scale = [1.0, 1.0];
            imgui.io_mut().delta_time = 1.0 / 60.0;
            if frame == 0 {
                imgui.io_mut().add_mouse_pos_event([196.0, 62.0]);
            } else if frame == 1 {
                imgui.io_mut().add_mouse_button_event(imgui::MouseButton::Left, true);
            } else if frame == 2 {
                imgui.io_mut().add_mouse_button_event(imgui::MouseButton::Left, false);
            }

            let ui = imgui.frame();
            draw_editor_root(ui, &mut source, fonts, &theme, opts);

            let mut fb = SimpleFrameBuffer::new(&display, &tex).expect("failed to create fb");
            let bg = theme.background;
            fb.clear_color_srgb(bg[0], bg[1], bg[2], 1.0);
            let draw_data = imgui.render();
            renderer.render(&mut fb, draw_data).expect("render failed");
        }
        let raw: RawImage2d<u8> = tex.read();
        save_ppm(&path, raw.width, raw.height, &raw.data);
        return;
    }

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
                let ui = imgui.frame();
                draw_editor_root(ui, &mut source, fonts, &theme, opts);

                let mut target = display.draw();
                let bg = theme.background;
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

fn draw_editor_root(
    ui: &imgui::Ui,
    source: &mut String,
    fonts: simona_ui::style::metrics::FontSet,
    theme: &SimonaTheme,
    opts: CodeEditorOptions,
) {
    let [w, h] = ui.io().display_size;
    ui.window("##code_editor_demo")
        .position([0.0, 0.0], Condition::Always)
        .size([w, h], Condition::Always)
        .flags(
            WindowFlags::NO_TITLE_BAR
                | WindowFlags::NO_RESIZE
                | WindowFlags::NO_MOVE
                | WindowFlags::NO_COLLAPSE,
        )
        .build(|| {
            let avail = ui.content_region_avail();
            draw_code_editor(ui, 1, source, avail, &fonts, theme, opts);
        });
}
