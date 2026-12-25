# AGENTS.md

Engineering rules for contributors and automated agents working on `simona-ui`.

## Architecture & Module Boundaries

- Keep the 3-root module layout intact: `backend/` (pure state, animations, binds, SVG compiler), `style/` (theme, metrics, icon cache, primitive & setting renderers), `wrapper/` (`Element`, `Widget`, containers, navigation, controllers, window shells).
- Never hardcode SVG icon geometry in Rust source files. Add `.svg` files under `assets/icons/` (auto-discovered by `build.rs`) or compile external SVGs via `CompiledSvg::compile`.
- Reuse shared primitives instead of duplicating ImGui calls:
  - Buttons, navigation items, burger items, bind actions, titlebar actions → `style::ui_button::draw_button`.
  - Floating windows (`SettingsWindow`, `BindWindow`, custom overlays) → `wrapper::windows::shell::WindowShell`.
  - Toggle pills → `style::ui_boolean::draw_toggle_pill`.
  - Dropdown lists → `style::ui_dropdown::draw_dropdown`.
  - Window headers & separators → `wrapper::windows::header::draw_window_header` and `style::ui_divider::draw`.

## Performance & Safety

- Keep hot-path rendering zero-allocation wherever possible: prefer `ui.push_id_int(...)` + static `"##..."` labels over per-frame `format!`.
- All SVG triangulation must happen once in `CompiledSvg::compile`, never inside `CompiledSvg::draw`.
- Do not introduce `unsafe` blocks in `simona-ui` unless strictly unavoidable and documented.
- Pin `imgui` to `0.12.0` for ABI compatibility with `hudhook 0.9.3`.

## Code Style & Comments

- Write dry, technical doc-comments only. Do not reference external projects, third-party design systems by name, or informal commentary in source files.
- Keep defaults minimal and opt-in: `Window::show_title_bar = false`, `Window::resizable = false`, `Frame::show_category_header = false`, `ModuleCard::subtitle = None`, tooltips opt-in via `HoverTooltip`.

## Verification

Before finishing any change:
1. Run `cargo test --offline` and `cargo check --examples --offline` with zero warnings.
2. For visual or layout changes, capture headless screenshots (`--screenshot /tmp/check.ppm`) and inspect the rendered output directly.
