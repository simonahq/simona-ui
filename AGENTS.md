# AGENTS.md

Engineering rules for contributors and automated agents working on `simona-ui`.

## Architecture & Module Boundaries

- Keep the 3-root module layout intact: `backend/` (pure state, animations, binds, SVG compiler), `style/` (theme, metrics, icon cache, primitive & setting renderers), `wrapper/` (`Element`, `Widget`, containers, navigation, controllers, window shells).
- Avoid monolithic source and test files: split screens, tabs, and integration test suites into focused domain modules (`ui/*`, `tabs/*`, `tests/<domain>.rs`).
- Never hardcode SVG icon geometry in Rust source files. Add `.svg` files under `assets/icons/` (auto-discovered by `build.rs`) or compile external SVGs via `CompiledSvg::compile`.
- Always prefer `simona-ui` primitives over raw ImGui / `DrawListMut` boilerplate:
  - Buttons, navigation items, burger items, bind actions, titlebar actions → `style::ui_button::draw_button`.
  - Floating windows (`SettingsWindow`, `BindWindow`, custom overlays) → `wrapper::windows::shell::WindowShell`.
  - Notifications & transient status → `wrapper::notifications::NotificationManager`.
  - Settings rows & toggles → `style::ui_settings::draw_*` and `style::ui_boolean::draw_toggle_pill`.
  - Dropdown lists → `style::ui_dropdown::draw_dropdown`.
  - Window headers & separators → `wrapper::windows::header::draw_window_header` and `style::ui_divider::draw`.

## Dynamic Layout (No Magic Coordinates)

- Compute positions, sizes, paddings, and centering dynamically from `UiMetrics::default()`, `ui.text_line_height()`, `ui.calc_text_size(...)`, and parent container dimensions (e.g. `(bar_h - logo_s) * 0.5`, `(card_h - block_h) * 0.5`).
- Use `wrapper::layout::{Rect, Placement, Alignment, Insets}` for alignment and clamping instead of ad-hoc pixel offsets.
- Ensure symmetric horizontal padding inside every scrollable/content container so widgets never clip or overflow the right edge.

## Performance & Safety

- Write blazing-fast, zero-overhead hot paths: avoid per-frame heap allocations (`format!`, `Vec` reallocations, string cloning) inside render loops; prefer `ui.push_id_int(...)` + static `"##..."` labels and pre-computed geometry.
- Compile and upload heavy assets once at startup (`CompiledSvg::compile`, `IconAtlas::build_builtin`, `FontSet`), never per frame.
- Always drop `DrawListMut` before invoking any `simona-ui` widget to prevent ImGui draw-list borrow panics.
- Do not introduce `unsafe` blocks in `simona-ui` unless strictly unavoidable and documented.
- Pin `imgui` to `0.12.0` for ABI compatibility with `hudhook 0.9.3`.

## Code Style & Comments

- Write dry, technical doc-comments only. Do not reference external projects, third-party design systems by name, or informal commentary in source files.
- Keep defaults minimal and opt-in: `Window::show_title_bar = false`, `Window::resizable = false`, `Frame::show_category_header = false`, `ModuleCard::subtitle = None`, tooltips opt-in via `HoverTooltip`.

## Verification

Before finishing any change:
1. Run `cargo test --offline` and `cargo check --examples --offline` with zero warnings.
2. For visual or layout changes, capture headless screenshots (`--screenshot /tmp/check.ppm`) and inspect the rendered output directly.
