# Usage Guide

## 1. Dependency Setup

Add `simona-ui` alongside `imgui = "0.12.0"` (or `hudhook = "0.9.3"`, which re-exports `imgui 0.12.0`):

```toml
[dependencies]
simona-ui = { git = "https://github.com/simonahq/simona-ui.git", branch = "main" }
imgui = "0.12.0"
```

---

## 2. Startup Initialization (Theme, Fonts & Icon Atlas)

Run once after creating `imgui::Context` (or inside `hudhook`'s `ImguiRenderLoop::initialize`):

```rust
use simona_ui::backend::svg::IconAtlas;
use simona_ui::style::colors::{SimonaTheme, hex};
use simona_ui::style::icons;
use simona_ui::style::metrics::{load_default_fonts, set_ui_scale};

set_ui_scale(1.0);
let fonts = load_default_fonts(&mut imgui, 1.0);

SimonaTheme::matte_dark()
    .with_accent(hex(0xCFA8E2, 1.0)) // optional custom accent
    .apply(imgui.style_mut());

// Rasterize all built-in SVG icons + brand mark into one RGBA8 atlas (64px per cell).
if let Some(atlas) = IconAtlas::build_builtin(64) {
    // Upload `atlas.image.rgba` (`atlas.image.width` x `atlas.image.height`)
    // to a single GPU texture in your renderer and pass its `imgui::TextureId`:
    icons::register_atlas(texture_id, &atlas);
}
```

### Uploading `IconAtlas` in `glium` + `imgui-glium-renderer`

```rust
let raw = glium::texture::RawImage2d::from_raw_rgba(
    atlas.image.rgba.clone(),
    (atlas.image.width, atlas.image.height),
);
let gl_tex = glium::Texture2d::new(&display, raw)?;
let tex_id = renderer.textures().insert(imgui_glium_renderer::Texture {
    texture: std::rc::Rc::new(gl_tex),
    sampler: glium::uniforms::SamplerBehavior::default(),
});
icons::register_atlas(tex_id, &atlas);
```

### Custom Fonts

`FontSet` embeds `Adwaita Sans` (Regular, Bold, Italic) and `Adwaita Mono` (Regular, Bold) with Latin and Cyrillic glyph ranges, exposing `fonts.push_bold(ui)`, `fonts.push_mono(ui)`, `fonts.push_mono_bold(ui)`, `fonts.push_title(ui)`, and `fonts.push_small(ui)`. Override any face via `SimonaFontConfig`:

```rust
use simona_ui::style::metrics::{SimonaFontConfig, load_fonts};

let cfg = SimonaFontConfig::default()
    .with_ui_font_bytes(MY_SANS_TTF)
    .with_mono_font_bytes(MY_MONO_TTF);
let fonts = load_fonts(&mut imgui, 1.0, &cfg);
```

---

## 3. Standalone Desktop Setup (`winit` + `glium`, Wayland / X11 / Tiling WM)

### Disable OS Decorations

When using `TitlebarController`, disable system decorations so there is no double titlebar while keeping window resizing functional on both tiling and floating WMs:

```rust
let window_builder = winit::window::WindowBuilder::new()
    .with_title("App")
    .with_decorations(false)
    .with_resizable(true);
```

### Handle `WindowEvent::Resized`

Update both `glium::Display` and ImGui display metrics on every resize event:

```rust
WindowEvent::Resized(new_size) => {
    if new_size.width > 0 && new_size.height > 0 {
        display.resize((new_size.width, new_size.height));
        let scale = window.scale_factor() as f32;
        imgui.io_mut().display_size = [
            new_size.width as f32 / scale,
            new_size.height as f32 / scale,
        ];
        imgui.io_mut().display_framebuffer_scale = [scale, scale];
    }
}
```

### Physical Keyboard Input & System Clipboard (`backend::input`, `backend::clipboard`)

Install `SystemClipboard` once at startup and route keyboard events through `InputHandler` using typed `PhysicalKey` + `Modifiers` (no string key names or character hardcoding):

```rust
use simona_ui::backend::clipboard;
use simona_ui::backend::input::{InputHandler, KeyInputEvent, Modifiers, PhysicalKey, Shortcut};

clipboard::install(&mut imgui);
let mut input_handler = InputHandler::new();

// Inside your backend keyboard callback:
let res = input_handler.handle_key_event(
    imgui.io_mut(),
    KeyInputEvent {
        key: PhysicalKey::from_evdev_scancode(scancode), // or from_win32_vk(vk)
        pressed,
        repeat,
        modifiers: Modifiers { ctrl, shift, alt, super_key },
        text: event_text,
    },
);
if let Some(Shortcut::Save) = res.shortcut {
    // handle layout-independent Ctrl+S
}

// On window focus loss:
input_handler.reset(imgui.io_mut());
```

---

## 4. Core Menu Composition (`Window`, `Frame`, `Navigation`, `Board`)

```rust
use simona_ui::backend::bind::{BindMode, BindState};
use simona_ui::backend::settings::{BoolSetting, BoolStyle, ColorSetting, SliderSetting};
use simona_ui::style::icons::IconKind;
use simona_ui::style::shadow::ShadowStyle;
use simona_ui::style::ui_divider::Divider;
use simona_ui::wrapper::boards::board_v::board_v;
use simona_ui::wrapper::element::{Element, ElementId};
use simona_ui::wrapper::frames::Frame;
use simona_ui::wrapper::navigation::{NavItem, NavItemStyle, NavOrientation, Navigation};
use simona_ui::wrapper::windows::{Window, WindowButtons};

let mut window = Window::new(
    Element::new(ElementId(1), 80.0, 60.0, 760.0, 460.0),
    "##menu",
    WindowButtons::default(),
)
.with_title_bar(false)
.with_resizable(false);

// `Frame` enables `ShadowStyle::frame()` by default; customize via `.with_shadow(...)`.
let mut frame = Frame::new(Element::new(ElementId(2), 0.0, 0.0, 0.0, 0.0), "main")
    .with_shadow(ShadowStyle::frame());

let mut nav = Navigation::new(
    Element::new(ElementId(3), 0.0, 0.0, 0.0, 0.0),
    NavOrientation::Vertical,
    NavItemStyle::IconAndText,
);
nav.push(NavItem::new("aim", "Aim").with_icon(IconKind::Aim));
nav.push(NavItem::new("visuals", "Visuals").with_icon(IconKind::Eye));

let mut board = board_v(Element::new(ElementId(10), 0.0, 0.0, 0.0, 0.0), "Visuals");
board.push(
    BoolSetting::new(Element::new(ElementId(11), 0.0, 0.0, 0.0, 0.0), "ESP", true)
        .with_style(BoolStyle::Toggle)
        .with_bind(BindState::new(Some(imgui::Key::G), BindMode::Toggle)),
);
board.push(SliderSetting::new(
    Element::new(ElementId(12), 0.0, 0.0, 0.0, 0.0),
    "Distance",
    250.0,
    25.0,
    600.0,
));
board.push(Divider::new(Element::new(ElementId(13), 0.0, 0.0, 0.0, 0.0)));
board.push(
    ColorSetting::new(
        Element::new(ElementId(14), 0.0, 0.0, 0.0, 0.0),
        "Box Color",
        [0.81, 0.66, 0.89, 1.0],
    )
    .with_alpha(true),
);
```

---

## 5. Declarative Layout & Alignment (`wrapper::layout`)

Replace manual coordinate math with `Rect`, `Insets`, `Alignment`, `AttachSide`, `CrossAlign`, and `Placement`:

```rust
use simona_ui::wrapper::layout::{Alignment, AttachSide, CrossAlign, Insets, Placement, Rect};

// Align a badge inside the current window's content region.
let badge = Placement::inside(Rect::from_window_content(ui), [96.0, 24.0])
    .align(Alignment::BottomRight)
    .insets(Insets::all(12.0))
    .resolve();
badge.apply_cursor(ui);

// Attach a popup to the right edge of another Element, clamped to the viewport.
let popup = Placement::attach_to(&anchor_element, [240.0, 140.0], AttachSide::Right)
    .cross(CrossAlign::Center)
    .gap(8.0)
    .clamp_to(Rect::from_viewport(ui))
    .resolve();
```

---

## 6. Composable Floating Windows & Input Isolation

Floating windows (`SettingsWindow`, `BindWindow`, custom `WindowShell`) handle `ENTER`/`EXIT` fade transitions, outside-click dismissal, Escape closing, and `ShadowStyle::popup()` shadows.

1. Set `window.input_blocked = settings_win.is_some() || bind_win.is_some()` before drawing the root window.
2. Render overlay windows **after** the root window.
3. In `WindowShell::draw`, `body(ui)` returns `close_requested: bool` (`true` closes the window; `false` keeps it open).

```rust
window.input_blocked = settings_win.is_some() || bind_win.is_some();
window.draw_with(ui, |ui| {
    let nav_ev = frame.draw_with_nav(ui, &mut nav, |ui, idx| {
        // render active category
    });
    if nav_ev.right_clicked.is_some() {
        burger.open(ui);
    }
    let _ = burger.draw_popup_with(ui, |ui, _width| {
        // optional extra controls inside the context menu
    });
});

let bind_open = bind_win.is_some();
if let Some(sw) = &mut settings_win {
    if !sw.draw_window_with(ui, Some(fonts.title), bind_open, |ui| {
        // optional immediate-mode controls appended after owned widgets
    }) {
        settings_win = None;
    }
}
```

### Extending `BindWindow` (e.g., Target Value for a Slider Bind)

`BindWindow` and `ui_bind::draw_bind_icon_trigger_with` do not lock you into `Toggle`/`Hold` only:

```rust
use simona_ui::style::ui_bind::{self, BindBodyOptions};

let opts = BindBodyOptions {
    show_modes: true, // set false for one-shot or custom-action binds
    ..BindBodyOptions::default()
};

if let Some(bw) = &mut bind_win {
    if !bw.draw_window_with(ui, |ui| {
        // Render a target-value slider or any custom widget inside the bind popup.
        ui.slider("Target FOV", 1.0, 180.0, &mut target_fov);
    }) {
        bind_win = None;
    }
}

// Or inline on any control:
ui_bind::draw_bind_icon_trigger_with(ui, id, "FOV", &mut bind_state, opts, |ui| {
    ui.slider("Override", 1.0, 180.0, &mut target_fov);
});
```

---

## 7. Built-in Controls & Components

- **Buttons (`style::ui_button`)**: `ButtonSpec` supports standard tonal buttons (`fill_idle: true`), ghost buttons (`fill_idle: false`, subtle `on_surface` state layers), primary filled buttons (`filled_primary: true`), and custom icon callbacks (`custom_icon: Some(fn_ptr)`).
- **Accordion sections (`style::ui_collapsible`)**: `CollapsibleSection` with animated chevron, height/alpha reveal, and right-aligned header `SectionAction` buttons.
- **Modals (`style::ui_popup`)**: `draw_modal_body_with(...)` for custom modal bodies and `draw_confirm_body(...)` for two-button confirmations.
- **Code editor (`style::ui_code_editor`)**: `draw_code_editor` provides a viewport-culled multiline editor with line-number gutter, blinking caret, and streaming `backend::syntax::SyntaxLanguage::Lua` highlighting.
- **Notifications (`wrapper::notifications`)**: `NotificationManager` renders animated toast stacks with severity accents (`ok`, `warn`, `danger`).
- **Shadows (`style::shadow` / `backend::draw_util`)**: `DrawUtil::shadow(ui, min, max, rounding, ShadowStyle::subtle())` for arbitrary cards or panels.
- **Settings controls**: `ui_boolean`, `ui_slider`, `ui_dropdown`, `ui_mode`, `ui_multibool`, `ui_colorpicker`, `ui_textfield`, `ui_divider`, `ui_tooltip`.

---

## 8. Adding Custom Icons & Headless Verification

- **Built-in SVG icons**: drop any `.svg` file (`viewBox="0 0 24 24"`) into `assets/icons/` and rebuild. `build.rs` generates a matching `IconKind` variant automatically and `IconAtlas::build_builtin` packs it into the atlas.
- **Procedural host icons**: pass `IconSource::Custom(fn_ptr)` to `icons::draw_icon_source`, `ButtonSpec::custom_icon`, or `BurgerItem::with_icon_source`.
- **Headless framebuffer screenshots**:

```sh
cargo run --example demo -- --mode window --open-settings --open-bind --screenshot /tmp/out.ppm
cargo run --example pure_wrapper -- --open-color --open-dropdown --screenshot /tmp/pure.ppm
```
