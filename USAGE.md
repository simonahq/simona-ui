# Usage Guide

## 1. Dependency Setup

Add `simona-ui` alongside `imgui = "0.12.0"` (or `hudhook = "0.9.3"`, which re-exports `imgui 0.12.0`).

For **in-app overlays / DLLs** (`default = []` keeps the core lightweight with zero `winit`/`glium` dependencies):

```toml
[dependencies]
simona-ui = { git = "https://github.com/simonahq/simona-ui.git", branch = "main" }
imgui = "0.12.0"
```

For **standalone desktop apps** (`winit` + `glium`), enable the optional integration features:

```toml
[dependencies]
simona-ui = { git = "https://github.com/simonahq/simona-ui.git", branch = "main", features = ["winit", "glium"] }
imgui = "0.12.0"
```

---

## 2. Startup Initialization (Theme, Fonts, Clipboard & Icon Atlas)

Run once after creating `imgui::Context` (works in both `winit` desktop apps and `hudhook`'s `ImguiRenderLoop::initialize`):

```rust
use simona_ui::style::colors::SimonaTheme;

// Configures ini_filename(None), SystemClipboard, UI scale, embedded fonts, and theme in one call.
let theme = SimonaTheme::matte_dark().with_accent(0xCFA8E2);
let fonts = simona_ui::init_context(&mut imgui, 1.0, theme);
```

With `features = ["glium"]`, uploading and registering the built-in SVG icon atlas is a single call:

```rust
simona_ui::backend::glium_support::upload_builtin_icon_atlas(&display, &mut renderer, 64)?;
```

Without the `glium` feature (e.g., DX11/DX12/OpenGL in `hudhook`), rasterize the atlas once and upload `atlas.image.rgba` (`atlas.image.width` x `atlas.image.height`) to your renderer texture:

```rust
if let Some(atlas) = simona_ui::backend::svg::IconAtlas::build_builtin(64) {
    simona_ui::style::icons::register_atlas(texture_id, &atlas);
}
```

### Custom Fonts

`FontSet` embeds `Adwaita Sans` (Regular, Bold, Italic) and `Adwaita Mono` (Regular, Bold) with Latin and Cyrillic glyph ranges, exposing `fonts.push_bold(ui)`, `fonts.push_mono(ui)`, `fonts.push_mono_bold(ui)`, `fonts.push_title(ui)`, and `fonts.push_small(ui)`. Override any face via `init_context_with_fonts`:

```rust
use simona_ui::style::colors::SimonaTheme;
use simona_ui::style::metrics::SimonaFontConfig;

let cfg = SimonaFontConfig::default()
    .with_ui_font_bytes(MY_SANS_TTF)
    .with_mono_font_bytes(MY_MONO_TTF);
let fonts = simona_ui::init_context_with_fonts(&mut imgui, 1.0, &cfg, SimonaTheme::matte_dark());
```

---

## 3. Standalone Desktop Setup (`features = ["winit", "glium"]`)

When using `TitlebarController`, disable OS decorations (`with_decorations(false)`) while keeping `with_resizable(true)` so tiling and floating WMs resize normally without double titlebars.

With `features = ["winit", "glium"]`, `InputHandler::handle_winit_event` and `TitlebarAction::apply_to_winit` handle modifiers, focus reset, layout-independent shortcuts (`Ctrl+C/V/X/A/Z/Y/S/O/W/F/N` on EN/RU/CapsLock), resize, and window controls out of the box:

```rust
use simona_ui::backend::glium_support::upload_builtin_icon_atlas;
use simona_ui::backend::input::{InputHandler, Shortcut};
use simona_ui::style::colors::SimonaTheme;

let fonts = simona_ui::init_context(&mut imgui, 1.0, SimonaTheme::matte_dark());
upload_builtin_icon_atlas(&display, &mut renderer, 64)?;
let mut input = InputHandler::new();

// Inside winit's event_loop.run:
let out = input.handle_winit_event(imgui.io_mut(), &window, &mut platform, &event);
if let Some((w, h)) = out.resized {
    display.resize((w, h));
}
if out.close_requested {
    elwt.exit();
}
if let Some(Shortcut::Save) = out.key.and_then(|k| k.shortcut) {
    // handle Ctrl+S regardless of keyboard layout
}

// After rendering a frame with TitlebarController:
if titlebar_action.apply_to_winit(&window) {
    elwt.exit();
}
```

### Low-Level Physical Keyboard Input (Win32 / `hudhook` / evdev)

Without the `winit` feature, feed `PhysicalKey::from_win32_vk(vk)` or `PhysicalKey::from_evdev_scancode(scancode)` directly into `InputHandler::handle_key_event`:

```rust
use simona_ui::backend::input::{InputHandler, KeyInputEvent, Modifiers, PhysicalKey, Shortcut};

let res = input_handler.handle_key_event(
    imgui.io_mut(),
    KeyInputEvent {
        key: PhysicalKey::from_win32_vk(vk), // or from_evdev_scancode(scancode)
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

### Bind Filter (Whitelist / Exclusions)

By default `BindState::poll` accepts every physical keyboard key, modifier and mouse button
(`LMB`/`RMB`/`MMB`/`M4`/`M5`). Restrict the capture set at startup:

```rust
use imgui::Key;
use simona_ui::backend::bind::{clear_bind_whitelist, exclude_bind_key, set_bind_whitelist};

// Only allow these binds:
set_bind_whitelist(&[Key::MouseX1, Key::MouseX2, Key::F, Key::LeftShift]);
// Or keep "allow all" and exclude the menu toggle key:
clear_bind_whitelist();
exclude_bind_key(Key::Delete);
```

`bind_filter()` returns a snapshot, and `is_bindable_key(key)` checks a single key.

### Extending `BindWindow` (Custom Actions & Extra Widgets)

`BindWindow` and `ui_bind::draw_bind_icon_trigger_with` do not lock you into `Toggle`/`Hold` or fixed actions. Compose any owned `Widget` via `BindWindow::push(...)`, configure modes/header via `BindBodyOptions`, or append immediate-mode `simona-ui` controls (such as a target-value slider) inside `extra_body`:

```rust
use simona_ui::style::ui_bind::{self, BindBodyOptions};
use simona_ui::style::ui_settings::draw_slim_slider;

let opts = BindBodyOptions {
    show_modes: true, // set false for one-shot or custom-action binds
    ..BindBodyOptions::default()
};

// Floating BindWindow with custom controls:
if let Some(bw) = &mut bind_win {
    bw.options = opts;
    if !bw.draw_window_with(ui, |ui| {
        let w = ui.content_region_avail()[0];
        let readout = format!("{target_fov:.1}");
        draw_slim_slider(ui, "##target_fov", &mut target_fov, 1.0, 180.0, &readout, w, &mut anim);
    }) {
        bind_win = None;
    }
}

// Or inline bind icon trigger on any custom row/setting:
ui_bind::draw_bind_icon_trigger_with(ui, id, "FOV", &mut bind_state, opts, |ui| {
    let w = ui.content_region_avail()[0];
    let readout = format!("{target_fov:.1}");
    draw_slim_slider(ui, "##override_fov", &mut target_fov, 1.0, 180.0, &readout, w, &mut anim);
});
```

---

## 7. Built-in Controls & Components

- **Buttons (`style::ui_button`)**: `ButtonSpec` supports standard tonal buttons (`fill_idle: true`), ghost buttons (`fill_idle: false`, subtle `on_surface` state layers), primary filled buttons (`filled_primary: true`), and custom icon callbacks (`custom_icon: Some(fn_ptr)`).
- **Accordion sections (`style::ui_collapsible`)**: `CollapsibleSection` with animated chevron, height/alpha reveal, and right-aligned header `SectionAction` buttons.
- **Modals (`style::ui_popup`)**: `draw_modal_body_with(...)` for custom modal bodies and `draw_confirm_body(...)` for two-button confirmations.
- **Code editor (`style::ui_code_editor`)**: `draw_code_editor` provides a viewport-culled multiline editor with line-number gutter, smooth caret, built-in `SyntaxLanguage::Lua` preset, and custom streaming `backend::syntax::SyntaxTokenizer` support via `CodeEditorOptions::with_tokenizer`.
- **Notifications (`wrapper::notifications`)**: `NotificationManager` renders animated toast stacks with severity accents (`ok`, `warn`, `danger`).
- **Shadows (`style::shadow` / `backend::draw_util`)**: `DrawUtil::shadow(ui, min, max, rounding, ShadowStyle::subtle())` for arbitrary cards or panels.
- **Settings controls**: `ui_boolean`, `ui_slider`, `ui_dropdown`, `ui_mode`, `ui_multibool`, `ui_colorpicker`, `ui_textfield`, `ui_divider`, `ui_tooltip`.

---

## 8. Draggable Regions (`backend::draggable`)

`Draggable` composes with `Element` and `Placement` to provide pointer dragging, optional local drag handles, clamping, and edge/grid snapping. By default it uses `DragMode::Ghost` (keeps the widget anchored while drawing a foreground outline preview, committing on release with zero lag); switch to `DragMode::Live` via `.with_mode(DragMode::Live)`. `wrapper::windows::Window` also embeds `Draggable` (`WindowFlags::NO_MOVE`), so menu position can be saved/restored identically to HUD widgets. Drag permission is controlled explicitly via `can_drag: bool` (never coupled to a specific menu state): when `false`, the widget stays pinned and consumes no input.

```rust
use simona_ui::backend::draggable::{Draggable, SnapConfig};
use simona_ui::wrapper::element::ElementId;
use simona_ui::wrapper::layout::{Alignment, Placement, Rect};

let mut drag = Draggable::from_placement(
    ElementId(1),
    Placement::inside(Rect::new(0.0, 0.0, 1280.0, 720.0), [200.0, 48.0]).align(Alignment::TopRight),
)
.with_snap(SnapConfig::NONE.with_grid(4.0).with_edge(10.0));

// Enable dragging under any application-defined condition (edit mode, chat open, menu open, etc.):
drag.can_drag = is_edit_mode;
let res = drag.update(ui);
if res.moved {
    save_position_to_config(res.pos);
}
```

---

## 9. Shape-Agnostic Drag & Drop (`backend::dnd`, `wrapper::dnd`)

`DropShape` supports `Rect`, `Circle`, `Polygon(Vec<[f32; 2]>)`, and `Custom { bounds, hit }`. `DropZoneSpec` supports `ZoneLayout::{Vertical, Horizontal, Wrap}`, independent `.with_main_align(...)` / `.with_cross_align(...)` (with `.with_align(...)` setting both), `.with_cross_gap(...)`, and `.with_max_per_line(...)`. `DndBoard::draw_scene` renders any caller-drawn object alongside arbitrary drop zones, item stacks, reorder indicators, and a cursor ghost, emitting `DropEvent { item_id, from_zone, to_zone, index }` so the caller owns all state.

```rust
use simona_ui::backend::dnd::{
    DndItemId, DropShape, DropZoneId, DropZoneSpec, ZoneAlign, ZoneLayout,
};
use simona_ui::wrapper::dnd::{DndBoard, DndItem};
use simona_ui::wrapper::layout::Rect;

let zones = [
    DropZoneSpec::new(DropZoneId(1), DropShape::Rect(top_rect))
        .with_layout(ZoneLayout::Wrap)
        .with_main_align(ZoneAlign::Center)
        .with_cross_align(ZoneAlign::Start)
        .with_max_per_line(4),
    DropZoneSpec::new(DropZoneId(2), DropShape::Rect(left_rect))
        .with_layout(ZoneLayout::Vertical)
        .with_main_align(ZoneAlign::Start)
        .with_cross_align(ZoneAlign::End),
    DropZoneSpec::new(DropZoneId(3), DropShape::Polygon(triangle_verts)),
];

if let Some(ev) = dnd_board.draw_scene(ui, scene_rect, &zones, &items, |ui, bounds| {
    // Draw any underlying object (silhouette, card, polygon, etc.).
}) {
    // Apply ev.item_id -> ev.to_zone at ev.index in your application state.
}

// Items can display text, icon + text, or icon only; use `draw_scene_ex` to handle right-click actions:
let items = [
    DndItem::new(DndItemId(1), "Name", DropZoneId(1)).with_icon(IconKind::Eye),
    DndItem::icon_only(DndItemId(2), IconKind::Aim, DropZoneId(2)),
];
let res = dnd_board.draw_scene_ex(ui, scene_rect, &zones, &items, |ui, bounds| { /* ... */ });
if let Some(ctx) = res.context_click {
    // Anchor any custom popup, SettingsWindow, or action at `ctx.rect` for `ctx.item_id`.
}
```

---

## 10. Modular HUD Widgets (`wrapper::hud`)

All HUD widgets build on `backend::draggable::Draggable` (`x`, `y`, `width`, `height`, `can_drag`, `Placement`, `ShadowStyle`):

```rust
use simona_ui::style::icons::IconKind;
use simona_ui::wrapper::element::ElementId;
use simona_ui::wrapper::hud::{HudContainer, HudRow, HudRowStyle, TimerWidget, Watermark};

// Watermark: icon + delimiter-separated segments.
watermark.draggable.can_drag = can_drag_hud;
watermark.draw(ui, &["App", "144 fps", "12 ms"]);

// HudContainer: titled auto-sizing list with explicit per-row styling (or `draw_with` for custom UI).
let rows = [
    HudRow::new("Feature A").with_right("[F] Toggle").with_style(HudRowStyle::Accent),
    HudRow::new("Feature B").with_right("[V] Hold").with_style(HudRowStyle::Muted),
];
keybinds_hud.draggable.can_drag = can_drag_hud;
keybinds_hud.draw_rows(ui, &rows);

// TimerWidget: icon, title, value text, animated progress bar, and dynamic bar color.
timer_hud.draggable.can_drag = can_drag_hud;
timer_hud.bar_color = Some(theme.primary);
timer_hud.draw(ui, "28.4s", 0.71);
```

---

## 11. Adding Custom Icons & Headless Verification

- **Built-in SVG icons**: drop any `.svg` file (`viewBox="0 0 24 24"`) into `assets/icons/` and rebuild. `build.rs` generates a matching `IconKind` variant automatically and `IconAtlas::build_builtin` packs it into the atlas.
- **Procedural host icons**: pass `IconSource::Custom(fn_ptr)` to `icons::draw_icon_source`, `ButtonSpec::custom_icon`, or `BurgerItem::with_icon_source`.
- **Headless framebuffer screenshots**:

```sh
cargo run --example demo -- --mode window --open-settings --open-bind --screenshot /tmp/out.ppm
cargo run --example pure_wrapper -- --open-color --open-dropdown --screenshot /tmp/pure.ppm
```
