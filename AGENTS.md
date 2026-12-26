# AGENTS.md

Engineering rules for contributors and automated agents working on `simona-ui`.

## Architecture & Module Boundaries

- Keep the 3-root module layout intact: `backend/` (pure state, animations, binds, draggable, DnD, input, SVG compiler, syntax tokenizers), `style/` (theme, metrics, icon cache, primitive & setting renderers), `wrapper/` (`Element`, `Widget`, containers, navigation, controllers, DnD board, HUD widgets, window shells).
- Avoid monolithic source and test files: split screens, tabs, and subsystems into focused domain modules (`ui/*`, `tabs/*`, `tests/<domain>.rs`).
- Extract shared window/layout/geometry helpers instead of duplicating boilerplate (e.g., use `Rect::contains`, `wrapper::hud::draw_hud_window`, `WindowShell`, `header::draw_window_header`).
- Never hardcode SVG icon geometry in Rust source files. Add `.svg` files under `assets/icons/` (auto-discovered by `build.rs`) or compile external SVGs via `CompiledSvg::compile`.
- Always prefer `simona-ui` primitives over raw ImGui / `DrawListMut` boilerplate:
  - Buttons, navigation items, burger items, bind actions, titlebar actions → `style::ui_button::draw_button`.
  - Floating windows (`SettingsWindow`, `BindWindow`, custom overlays) → `wrapper::windows::shell::WindowShell`.
  - Notifications & transient status → `wrapper::notifications::NotificationManager`.
  - Settings rows & toggles → `style::ui_settings::draw_*` and `style::ui_boolean::draw_toggle_pill`.
  - Dropdown lists → `style::ui_dropdown::draw_dropdown`.
  - Window headers & separators → `wrapper::windows::header::draw_window_header` and `style::ui_divider::draw`.

## Theme & Text Roles

- Never use border tokens (`theme.outline`, `theme.outline_variant`) for text rendering.
- Use the 3 canonical, WCAG AA contrast-verified text roles from `SimonaTheme`:
  - `theme.text_primary` (primary body & headings),
  - `theme.text_muted` (secondary labels, disabled/muted rows, comments),
  - `theme.text_accent` (accented text, active labels, syntax keywords; auto-adjusted in `with_accent` for both dark and light surfaces).
- Use `theme.on_primary` strictly for ink on filled primary buttons.

## Dynamic Layout & ImGui DrawList Discipline

- Compute positions, sizes, paddings, and centering dynamically from `UiMetrics::default()`, `ui.text_line_height()`, `ui.calc_text_size(...)`, and parent container dimensions. Never double-scale values stored in logical pixels.
- Use `wrapper::layout::{Rect, Placement, Alignment, Insets}` (`Rect::contains`, `Rect::clamp_inside`, etc.) instead of ad-hoc coordinate helpers.
- Avoid trailing bottom "chin" padding in auto-sized windows: finish single-row widgets with `ui.set_cursor_pos([start[0], start[1] + row_h]); ui.dummy([0.0, 0.0]);` (rather than `+ m.row_step()`) and measure custom groups via `ui.item_rect_max()[1] - ui.window_pos()[1]`.
- In `imgui 0.12.0`, `DrawListMut::add_polyline(...).filled(true)` fills the polygon interior rather than stroking a closed outline; stroke closed polygons edge-by-edge with `add_line` (zero allocations) and use ear-clipping triangulation for concave fills.
- Render floating drag ghosts on `ui.get_foreground_draw_list()` so they are never clipped by window or child bounds.

## Pointer Z-Order, State Safety & Performance

- Always gate pointer-driven drag/DnD starts on ImGui Z-order (`ui.is_window_hovered() && !ui.is_any_item_active()`) and check `backend::draggable::is_any_dragging()` so overlapping popups, HUD widgets, and DnD chips never capture the same click.
- Any thread-local interaction lock (such as `ACTIVE_DRAG_ID`) must release in `Drop` AND auto-clear on pointer release (`!left_down`) so hidden/dropped widgets can never deadlock input.
- Write blazing-fast, zero-overhead hot paths: avoid per-frame heap allocations (`format!`, `Vec::clone()`, string cloning) inside render loops; reuse scratch buffers, use `ui.push_id_int(...)` + static `"##..."` labels, and format numbers into stack `[u8; N]` buffers.
- Compile and upload heavy assets once at startup (`CompiledSvg::compile`, `IconAtlas::build_builtin`, `FontSet`), never per frame.
- Always drop `DrawListMut` before invoking any `simona-ui` widget to prevent ImGui draw-list borrow panics.
- Do not introduce `unsafe` blocks in `simona-ui` unless strictly unavoidable and documented.
- Pin `imgui` to `0.12.0` for ABI compatibility with `hudhook 0.9.3`, and keep `default = []` free of `winit`/`glium`.

## Code Style & Comments

- Write dry, technical English doc-comments only. Do not reference external projects, third-party design systems by name, or informal commentary in source files.
- Keep defaults minimal and opt-in: `Window::show_title_bar = false`, `Window::resizable = false`, `Frame::show_category_header = false`, `ModuleCard::subtitle = None`, tooltips opt-in via `HoverTooltip`.

## Verification

Before finishing any change:
1. Run `cargo test --offline`, `cargo test --offline --all-features`, `cargo check --examples --offline`, and `cargo clippy --offline --all-targets --all-features -- -W clippy::perf -D warnings` with zero warnings.
2. For visual or layout changes, capture headless screenshots (`--screenshot /tmp/check.ppm`) and inspect the rendered output directly.
