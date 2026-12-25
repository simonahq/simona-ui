# Usage Guide

## 1. Dependency Setup

Add `simona-ui` alongside `imgui = "0.12.0"` (or `hudhook = "0.9.3"`, which re-exports `imgui 0.12.0`):

```toml
[dependencies]
simona-ui = { path = "../simona-ui" }
imgui = "0.12.0"
```

## 2. Initialization (Theme & Fonts)

Call once after creating `imgui::Context` (or inside `hudhook`'s `ImguiRenderLoop::initialize`):

```rust
use simona_ui::style::colors::{SimonaTheme, hex};
use simona_ui::style::metrics::{load_default_fonts, set_ui_scale};

set_ui_scale(1.0);
let fonts = load_default_fonts(&mut imgui, 1.0);

SimonaTheme::matte_dark()
    .with_accent(hex(0xB07B55, 1.0))
    .apply(imgui.style_mut());
```

## 3. Building a Menu with `Window`, `Frame`, `Navigation`, and `Board`

```rust
use simona_ui::backend::bind::{BindMode, BindState};
use simona_ui::backend::settings::{BoolSetting, BoolStyle, ColorSetting, ModeSetting, SliderSetting};
use simona_ui::style::icons::IconKind;
use simona_ui::style::ui_divider::Divider;
use simona_ui::wrapper::boards::board_v::board_v;
use simona_ui::wrapper::element::{Element, ElementId, Widget};
use simona_ui::wrapper::frames::Frame;
use simona_ui::wrapper::navigation::{NavItem, NavItemStyle, NavOrientation, Navigation};
use simona_ui::wrapper::windows::{Window, WindowButtons};

let mut window = Window::new(
    Element::new(ElementId(1), 80.0, 60.0, 760.0, 460.0),
    "##menu",
    WindowButtons::default(),
)
.with_title_bar(false)
.with_resizable(false); // opt-in: .with_resizable(true)

let mut frame = Frame::new(Element::new(ElementId(2), 0.0, 0.0, 0.0, 0.0), "main");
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
        [0.69, 0.48, 0.33, 1.0],
    )
    .with_alpha(true),
);
```

## 4. Spawning `SettingsWindow`, `BindWindow`, and `BurgerWindow`

- Use `spawn_at_cursor(ui, DEFAULT_POPUP_WIDTH, est_height)` to position floating windows near the pointer.
- Set `window.input_blocked = settings.is_some() || bind.is_some()` before drawing the root window, then render overlay windows **after** the root window:

```rust
window.input_blocked = settings_win.is_some() || bind_win.is_some();
window.draw_with(ui, |ui| {
    let nav_ev = frame.draw_with_nav(ui, &mut nav, |ui, idx| {
        // draw board for active category
    });
    if let Some(tab_idx) = nav_ev.right_clicked {
        burger.open(ui);
    }
    if let Some(action) = burger.draw_popup(ui) {
        // handle Move Up / Move Down / Color / Rename
    }
});

let bind_open = bind_win.is_some();
if let Some(sw) = &mut settings_win {
    if !sw.draw_window(ui, Some(fonts.title), bind_open) {
        settings_win = None;
    }
}
if let Some(bw) = &mut bind_win {
    if !bw.draw_window(ui) {
        bind_win = None;
    }
}
```

## 5. Adding Custom SVG Icons

Drop any `.svg` file (`viewBox="0 0 24 24"`) into `assets/icons/` and rebuild — `build.rs` automatically generates a matching `IconKind` variant and `IconKind::from_name("...")` entry.

For runtime SVGs outside `assets/icons/`:

```rust
use simona_ui::backend::svg::CompiledSvg;
use simona_ui::style::icons::draw_svg;

let custom = CompiledSvg::compile(svg_source);
draw_svg(ui, &custom, pos, 16.0, color);
```

## 6. Headless Screenshot Verification

Both examples support offscreen framebuffer capture without showing a window:

```sh
cargo run --example demo -- --mode window --open-settings --open-bind --screenshot /tmp/out.ppm
cargo run --example pure_wrapper -- --open-color --open-dropdown --screenshot /tmp/pure.ppm
```

---

## Standalone Window Setup (Wayland / X11 / Tiling WM)

### 1. Disable system decorations to avoid double titlebars

When rendering a custom titlebar with `TitlebarController`, disable OS decorations on the `winit` window builder:

```rust
let window_builder = winit::window::WindowBuilder::new()
    .with_title("App")
    .with_decorations(false)
    .with_resizable(true);
```

Tiling WMs continue to manage window geometry automatically, while floating WMs support edge drag-resizing and titlebar dragging via `TitlebarController`.

### 2. Handle `WindowEvent::Resized` correctly (`glium` + `imgui-winit-support`)

Forward resize events to both `glium::Display` and `imgui-winit-support` so the UI never clips or drifts after tiling/resizing:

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

### 3. Palette tokens & Code Editor gutter

`SimonaTheme::matte_dark()` provides low-contrast tonal steps:
- Surfaces: `background`, `surface`, `surface_container`, `surface_container_high`, `surface_elevated`, `elevated`
- Editor: `editor_bg`, `gutter_bg`, `border_subtle` (via `ui_textfield::CodeEditorStyle::from_theme(&theme)`)
- Buttons: `button_secondary`, `button_primary`
- Accent customization: `SimonaTheme::matte_dark().with_accent(hex(0x7DA6D8, 1.0))`

### 4. Built-in animated Settings & navigation widgets

Use the library widgets instead of raw `imgui` popups/windows:
- `SettingsWindow` / `WindowShell` — animated fade + slight vertical offset (`push_render_alpha` propagates alpha to all `DrawList` primitives).
- `CollapsibleSection` — animated chevron + smooth height/alpha expand/collapse with right-aligned header `SectionAction` buttons.
- `BurgerWindow` — context menu built from `ui_button::draw_button` with SVG icons.
- Controls: `ui_boolean`, `ui_slider`, `ui_dropdown`, `ui_mode`, `ui_multibool`, `ui_colorpicker`, `ui_divider`.

### 5. Simona M3 Expressive dark palette roles (`SimonaTheme::matte_dark()`)

The default theme uses the Simona M3 Expressive dark tonal hierarchy (lavender-violet primary, mint-sage secondary, terracotta-sand tertiary; all core foreground/background pairs pass WCAG AA `>= 4.5:1`, verified by unit test):
- **Surfaces**: `surface_dim` (`#0F0E13`), `surface_container_lowest` (`#121117`), `surface` (`#16151C`), `surface_container_low` (`#1C1A23`), `surface_container` (`#22202B`), `surface_container_high` (`#2A2734`), `surface_container_highest` (`#332F40`)
- **Content & outlines**: `on_surface` (`#EAE6F0`), `on_surface_variant` (`#B5AEBF`), `outline` (`#7F7991`), `outline_variant` (`#3E3A4D`)
- **Primary**: `primary` (`#CFA8E2`), `on_primary` (`#321B40`), `primary_container` (`#493259`), `on_primary_container` (`#F1DFFF`)
- **Secondary**: `secondary` (`#8FD4A8`), `on_secondary` (`#123622`), `secondary_container` (`#244A34`), `on_secondary_container` (`#C7F2D5`)
- **Tertiary**: `tertiary` (`#DBAE95`), `on_tertiary` (`#3B2215`), `tertiary_container` (`#523526`)
- **State layers** (`on_surface` overlays): `hover` (`8%`), `focus` (`12%`), `pressed` (`12%`), `dragged` (`16%`), `selected` (`primary @ 16%`), `disabled` (`38%`)
- **Semantic**: `ok` (`#8FD4A8`), `warn` (`#E8C684`), `danger` (`#F09EA6`)

Button modes in `ButtonSpec`:
- `filled_primary: true` — M3 Filled Primary (`theme.primary` background, `theme.on_primary` foreground, soft `on_primary` state layer on hover/press).
- `fill_idle: false` — Ghost button with subtle `on_surface` state layers on hover (`8%`) and press (`12%`).

`WindowShell::open()` resets the fade animation to `0.0`, clears `close_requested`, and guards against outside-click closure on the opening frame. In `WindowShell::draw`, `body(ui)` returns `close_requested: bool` (`true` closes the window; `false` keeps it open). `BurgerWindow::open(&mut self, ui)` starts its fade animation and `draw_popup` sizes itself automatically from the longest item label.

---

### 6. Deep Basalt Palette, M3 Scrollbars, Mono Font & Custom Icons

- **Deep Basalt surface hierarchy** (`SimonaTheme::matte_dark()`):
  `surface_dim` `#060608`, `surface_container_lowest` `#09090C`, `surface` `#0C0C10`, `surface_container_low` `#101015`, `surface_container` `#14141A`, `surface_container_high` `#1A1A22`, `surface_container_highest` `#21212B`, `outline_variant` `#2B2B36`, `outline` `#6E6C78`.
- **M3 auto-hiding scrollbars** (applied automatically by `SimonaTheme::apply`):
  `scrollbar_size = 7.0 * ui_scale()`, `scrollbar_rounding = 999.0`, transparent track (`ScrollbarBg = transparent`), translucent `on_surface` grab (`18%` idle, `34%` hovered, `50%` active).
- **Monospace font & custom fonts**:
  `FontSet` now includes `mono: FontId` (`AdwaitaMono-Regular.ttf` embedded with Latin + Cyrillic support) and convenience helpers `fonts.push_mono(ui)`, `fonts.push_title(ui)`, `fonts.push_small(ui)`. Override fonts via `SimonaFontConfig`:

```rust
use simona_ui::style::metrics::{SimonaFontConfig, load_fonts};

let cfg = SimonaFontConfig::default()
    .with_ui_font_bytes(MY_SANS_TTF)
    .with_mono_font_bytes(MY_MONO_TTF);
let fonts = load_fonts(&mut imgui, 1.0, &cfg);
```

- **Extended & custom icons**:
  Added `FileCode`, `Copy`, `Upload`, `Terminal`, `Code`, `Zap`, `Link`, `Lock`, `Unlock`, `EyeOff`, `ChevronRight`, `ChevronDown`, `CheckCircle`, `AlertTriangle`. Host apps can also supply custom icon callbacks via `ButtonSpec::custom_icon` or `icons::draw_icon_source(ui, IconSource::Custom(fn_ptr), pos, size, color)`.

### 7. Bold Fonts & Syntax-Highlighted Code Editor

- `FontSet` includes `bold: FontId` (`push_bold(ui)`) and `mono_bold: FontId` (`push_mono_bold(ui)`), and `title` uses the bold UI face. Override via `SimonaFontConfig::with_ui_bold_bytes` / `with_mono_bold_bytes`.
- `style::ui_code_editor::draw_code_editor` provides a reusable viewport-culled multiline editor with line numbers, blinking primary caret, and streaming `backend::syntax::SyntaxLanguage::Lua` highlighting harmonized with `SimonaTheme`.

---

## Shadows, Declarative Layout & `tiny-skia` SVG Atlas

### 6. Soft Shadows (`style::shadow::ShadowStyle`)

Cross-backend feathered elevation shadows work identically on OpenGL (`glium`), DirectX 11 (`hudhook`), and other ImGui backends:
- `Frame` enables `ShadowStyle::frame()` by default; customize or disable via `.with_shadow(ShadowStyle::none())`.
- `WindowShell` (`SettingsWindow`, `BindWindow`, `BurgerWindow`) enables `ShadowStyle::popup()` by default; customize via `.with_shadow(...)`.
- Arbitrary rectangles can draw shadows with `DrawUtil::shadow(ui, min, max, rounding, ShadowStyle::subtle())`.

### 7. Declarative Coordinates & Alignment (`wrapper::layout`)

Use `Rect`, `Insets`, `Alignment`, `AttachSide`, `CrossAlign`, and `Placement` instead of manual coordinate math:

```rust
use simona_ui::wrapper::layout::{Alignment, AttachSide, CrossAlign, Insets, Placement, Rect};

let badge = Placement::inside(Rect::from_window_content(ui), [80.0, 24.0])
    .align(Alignment::BottomRight)
    .insets(Insets::all(12.0))
    .resolve();

let popup = Placement::attach_to(&button_element, [220.0, 140.0], AttachSide::Right)
    .cross(CrossAlign::Center)
    .gap(8.0)
    .clamp_to(Rect::from_viewport(ui))
    .resolve();
```

### 8. Crisp Anti-Aliased SVG Icons & Brand Mark via `tiny-skia`

All built-in icons and the Simona brand mark share a single `tiny-skia` pipeline (`simona_ui::backend::svg::IconAtlas`). Build the atlas once at startup, upload its RGBA8 bitmap to one GPU texture, and register its `TextureId`:

```rust
use simona_ui::backend::svg::IconAtlas;
use simona_ui::style::icons;

let atlas = IconAtlas::build_builtin(64).expect("icon atlas");
// Upload `atlas.image.rgba` (`atlas.image.width` x `atlas.image.height`) to your backend texture -> `tex_id`
icons::register_atlas(tex_id, &atlas);
```

`icons::draw_icon(...)` and `logo::draw_mark(...)` then render a single lock-free, anti-aliased GPU quad per icon with true transparent cutouts.

### 9. Composable Windows (`BindWindow`, `SettingsWindow`, `BurgerWindow`, `ui_popup`)

Every floating window accepts caller-defined content without hardcoding actions:
- `BindWindow::draw_window_with(ui, |ui| { ... })` / `BindWindow::push_widget(...)` / `ui_bind::draw_bind_icon_trigger_with(...)` (set `BindBodyOptions { show_modes: false, .. }` when a bind has a custom/undefined action, or inject a target-value slider for slider binds).
- `SettingsWindow::draw_window_with(ui, title_font, input_blocked, |ui| { ... })`.
- `BurgerWindow::draw_popup_with(ui, |ui, width| { ... })` (also supports `IconSource::Custom`).
- `ui_popup::draw_modal_body_with(...)` for custom modal bodies.
