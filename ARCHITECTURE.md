# Architecture

`simona-ui` is a modular, host-agnostic Rust UI framework built on `imgui = "0.12.0"` (ABI-aligned with `hudhook = "0.9.3"`). It targets both standalone desktop applications (`glium`/`glow`/`wgpu` + `winit`) and in-game overlays (`hudhook` DX11/DX12/OpenGL) without coupling widget code to any single renderer or application.

## Module Layout

```text
src/
├── lib.rs
├── backend/
│   ├── animation.rs      # Monotonic easing curves, AnimationPresets, AnimValue, lerp_color
│   ├── bind.rs           # BindMode, BindState, physical key polling with want_text_input guard
│   ├── clipboard.rs      # Cross-platform clipboard helpers
│   ├── draw_util.rs      # Zero-allocation DrawList primitive helpers + DrawUtil::shadow
│   ├── font_util.rs      # Font measurement and text layout helpers
│   ├── input.rs          # Layout-independent physical key mapping and shortcut helpers
│   ├── settings.rs       # Pure data models for settings (Bool, Slider, Mode, MultiBool, Color, Text, Button, Bind)
│   ├── svg.rs            # Single-pipeline SVG -> tiny_skia::Path parser, rasterizer, IconAtlas
│   └── syntax.rs         # Zero-allocation streaming line tokenizer for code editors
├── style/
│   ├── colors.rs         # SimonaTheme tonal dark palette, thread-local active_theme(), RenderAlphaGuard
│   ├── icons.rs          # Build-time IconKind enum + lock-free OnceLock IconAtlas renderer
│   ├── logo.rs           # Brand mark renderer backed by IconAtlas
│   ├── metrics.rs        # UiMetrics, global atomic ui_scale, Adwaita Sans/Mono font loader
│   ├── shadow.rs         # Cross-backend feathered elevation shadows (ShadowStyle, draw_shadow)
│   ├── ui_bind.rs        # Composable bind trigger & BindWindow body (draw_bind_*_with)
│   ├── ui_boolean.rs     # Single-row bool setting + shared draw_toggle_pill
│   ├── ui_button.rs      # Unified animated draw_button primitive (standard, ghost, filled_primary)
│   ├── ui_card.rs        # ModuleCard with non-overlapping LMB/RMB/MMB hitboxes
│   ├── ui_code_editor.rs # Viewport-culled code editor with gutter and syntax highlighting
│   ├── ui_collapsible.rs # Animated accordion section with header action buttons
│   ├── ui_colorpicker.rs # Custom SV + Hue + optional Alpha + HEX floating picker
│   ├── ui_divider.rs     # Horizontal divider helper and Divider widget
│   ├── ui_dropdown.rs    # Floating animated dropdown primitive
│   ├── ui_mode.rs        # Single-choice ModeSetting over ui_dropdown
│   ├── ui_multibool.rs   # Multi-flag MultiBoolSetting over ui_dropdown
│   ├── ui_navigation.rs  # Navigation renderer built on draw_button
│   ├── ui_popup.rs       # Composable modal body helpers (draw_modal_body_with, draw_confirm_body)
│   ├── ui_settings.rs    # High-level settings rows and accent picker controls
│   ├── ui_slider.rs      # Single-row animated slider with stack-formatted readout
│   ├── ui_textfield.rs   # Single-row text input + CodeEditorStyle helper
│   ├── ui_titlebar_nav.rs# Compact titlebar navigation strip
│   └── ui_tooltip.rs     # Opt-in HoverTooltip
└── wrapper/
    ├── element.rs        # Element (id, x, y, width, height, parent) + Widget trait
    ├── layout.rs         # Declarative Rect, Insets, Alignment, AttachSide, CrossAlign, Placement
    ├── frames.rs         # Frame shell with default elevation shadow and optional nav layout
    ├── boards.rs         # Board grid/strip containers (board_v, board_h, BoardOptions)
    ├── navigation.rs     # Navigation state, reordering, per-item color & icons
    ├── notifications.rs  # Animated toast NotificationManager
    ├── controllers.rs    # TitlebarController + OS / Wayland / X11 / tiling WM detection
    └── windows/
        ├── shell.rs           # WindowShell lifecycle (ENTER/EXIT fade, shadow, outside-click, Escape)
        ├── header.rs          # Shared popup header (title + close icon + divider)
        ├── settings_window.rs # Composable SettingsWindow (Vec<Box<dyn Widget>> + draw_window_with)
        ├── bind_window.rs     # Composable BindWindow (optional modes + push_widget + draw_window_with)
        └── burger_window.rs   # Animated context menu (auto-width, IconSource, draw_popup_with)
```

## Architectural Rules

### 1. Strict Modularity & Composability
- **One responsibility per file.** Data models live in `backend/`, rendering primitives live in `style/`, and stateful layout/window wrappers live in `wrapper/`.
- **No hardcoded application logic.** Components must never assume a specific host action:
  - `BindWindow` / `ui_bind` support `BindBodyOptions { show_modes: false, .. }` and arbitrary extra controls via `push_widget(...)`, `draw_window_with(ui, |ui| ...)`, and `draw_bind_icon_trigger_with(...)` (e.g., attaching a target-value slider to a slider bind).
  - `SettingsWindow`, `BurgerWindow`, and `ui_popup` expose `*_with` entry points so callers can inject arbitrary widgets or immediate-mode UI without subclassing or duplicating shells.
  - `Element` stores geometry `(id, x, y, width, height, parent)` only; it does not own or recursively render child trees.

### 2. Declarative Layout (`wrapper::layout`)
- Prefer `Rect`, `Insets`, `Alignment`, `AttachSide`, `CrossAlign`, and `Placement` over ad-hoc coordinate arithmetic.
- `Placement::inside(container, size)` handles 9-point alignment with per-side `Insets`.
- `Placement::attach_to(&element, size, side)` attaches floating or sibling elements to any `Element`/`Rect` with `CrossAlign`, `gap`, and optional `clamp_to(bounds)`.

### 3. Single-Pipeline SVG Rendering (`tiny-skia`)
- `build.rs` discovers `assets/icons/*.svg` at compile time and generates `IconKind`, `IconKind::ALL`, `IconKind::from_name`, and `IconKind::source()`.
- `backend::svg::CompiledSvg` parses SVG primitives (`rect`, `circle`, `line`, `polygon`, `path` with `M/m/L/l/H/h/V/v/Q/q/C/c/Z/z`) directly into native `tiny_skia::Path` curves—no dual renderer, no manual triangulation.
- `IconAtlas::build_builtin(icon_px)` rasterizes all built-in icons and `assets/simona-mark.svg` into one padded straight-alpha white RGBA8 atlas (`[255, 255, 255, a]` prevents dark bilinear filtering halos; cutouts use `BlendMode::Clear` for true transparency).
- Hosts upload the atlas to a single GPU texture and register it once via `icons::register_atlas(tex_id, &atlas)`. `icons::draw_icon` and `logo::draw_mark` read the atlas lock-free via `OnceLock` and emit a single tinted GPU quad.

### 4. Cross-Backend Soft Shadows (`style::shadow`)
- Shadows are rendered via concentric feathered `DrawList` strokes strictly outside `[min, max]` with full-viewport clipping and `colors::apply_alpha`.
- This guarantees identical behavior across OpenGL (`glium`), DirectX 11 (`hudhook`), and other ImGui backends, respects window Z-order, fades synchronously with `WindowShell`, and never bleeds into translucent interiors.
- Enabled by default on `Frame` (`ShadowStyle::frame()`) and `WindowShell` (`ShadowStyle::popup()`); configurable or disabled via `.with_shadow(...)`.

### 5. Overlay Windows, Alpha Propagation & Input Isolation
- Overlay windows delegate lifecycle to `WindowShell`:
  - `open()` snaps alpha to `0.0`, resets `close_requested`, guards against opening-frame outside clicks, and runs `AnimationPresets::ENTER`.
  - `request_close()` sets `close_requested = true` (`WindowFlags::NO_INPUTS`) and runs `AnimationPresets::EXIT` until `alpha <= 0.01`.
  - `WindowShell::draw` takes `body: impl FnOnce(&Ui) -> bool` returning `close_requested: bool` (`true` closes the window).
- Custom `DrawList` calls do not inherit `StyleVar::Alpha` automatically. Every overlay/popup pushes `colors::push_render_alpha(alpha)` and every custom primitive passes colors through `colors::apply_alpha(color)`.

### 6. Performance Contracts (Hot Paths)
- **Zero per-frame heap allocations** in `draw` paths:
  - Never call `format!()` for widget IDs each frame; use `ui.push_id_usize(...)` / `ui.push_id_int(...)` with static `"##..."` literals, precompute top-level window IDs in constructors, or format into fixed stack `[u8; N]` buffers.
  - Never call `ui.clone_style()` per frame (copies ~1.1 KB `ImGuiStyle`). Read `colors::active_theme()` instead.
- **Lock-free rendering**:
  - `colors::active_theme()` uses `thread_local! { Cell<SimonaTheme> }`.
  - `icons::draw_icon()` reads `OnceLock<RegisteredAtlas>` without locking.
  - `colors::apply_alpha()` reads a relaxed `AtomicU32`.
- Guard all floating-point geometry against `NaN`/`Inf` before calling `f32::clamp` or submitting coordinates to ImGui.

### 7. Code & Comment Style
- **English only** across all source files, examples, scripts, and documentation.
- **Dry, technical comments only**: document non-obvious invariants, coordinate/ABI contracts, and why a workaround exists. Delete redundant comments that merely restate the code.
- All colors, rounding, and spacing must derive from `SimonaTheme` and `UiMetrics` rather than inline magic constants.
- `Cargo.toml` pins `imgui = "0.12.0"` for `hudhook = "0.9.3"` ABI compatibility.
