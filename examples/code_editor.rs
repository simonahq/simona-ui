//! Standalone code editor example demonstrating `draw_code_editor` with syntax highlighting
//! and headless screenshot capture (`--screenshot /tmp/simona-ui-editor.ppm`).

mod common;

use imgui::{Condition, WindowFlags};

use simona_ui::backend::syntax::SyntaxLanguage;
use simona_ui::style::colors::SimonaTheme;
use simona_ui::style::ui_code_editor::{CodeEditorOptions, draw_code_editor};
use simona_ui::wrapper::controllers::TitlebarAction;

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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let screenshot = common::find_screenshot_arg(&args);

    let mut source = SAMPLE_CODE.to_string();
    let opts = CodeEditorOptions {
        language: SyntaxLanguage::Lua,
        ..CodeEditorOptions::default()
    };

    let mut config = common::ExampleConfig::new("Simona - Code Editor", 820, 460);
    config.load_icons = false;
    config.screenshot = screenshot;

    common::run_example(
        config,
        |frame, io| {
            if frame == 0 {
                io.add_mouse_pos_event([196.0, 62.0]);
            } else if frame == 1 {
                io.add_mouse_button_event(imgui::MouseButton::Left, true);
            } else if frame == 2 {
                io.add_mouse_button_event(imgui::MouseButton::Left, false);
            }
        },
        move |ui, fonts, theme| {
            draw_editor_root(ui, &mut source, fonts, theme, opts);
            TitlebarAction::None
        },
    );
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
