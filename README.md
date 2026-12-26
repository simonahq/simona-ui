<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.png">
    <img alt="Simona" src="assets/banner-dark.png" height="72">
  </picture>

  <p>Modular Dear ImGui wrapper for standalone desktop applications and in-app overlays.</p>
</div>

## Overview

- **ImGui 0.12.0 ABI alignment**: matches `hudhook 0.9.3` (`imgui = "0.12.0"`) for conflict-free overlay integration.
- **Composable wrappers**: `Window`, `Frame`, `Navigation`, `Board` (`board_v` / `board_h`), `ModuleCard`, `SettingsWindow`, `BindWindow`, `BurgerWindow`, and declarative `Placement` / `Alignment` layout helpers.
- **Unified window lifecycle & shadows**: `WindowShell` handles `ENTER` / `EXIT` transitions, input locking during fade-out, outside-click / Escape dismissal, and cross-backend feathered shadows.
- **Single-pipeline SVG atlas**: `build.rs` discovers `assets/icons/*.svg`, `tiny-skia` rasterizes them (plus the brand mark) into one RGBA8 `IconAtlas`, and `icons::draw_icon` renders lock-free tinted quads.
- **Titlebar awareness**: `TitlebarController` detects Windows, Wayland, X11, and common tiling window managers.
- **Proportional metrics & typography**: embedded `Adwaita Sans` / `Adwaita Mono` with global `set_ui_scale(f32)` scaling.

## System Dependencies

- **Rust toolchain**: Rust with `edition = "2024"` support (1.85+), pinned to `imgui = "0.12.0"`.
- **Linux (Wayland)**: `wl-clipboard` (`wl-copy`, `wl-paste`) for system clipboard; `pkg-config`, `libxkbcommon`, `wayland`, and OpenGL/Mesa development libraries for standalone `winit`/`glium` builds.
- **Linux (X11)**: `xclip` or `xsel` for system clipboard; `libX11`, `libXi`, `libXrandr`, and `libXcursor` for standalone builds.
- **Windows**: system clipboard works out of the box (`clip` / PowerShell); MSVC Build Tools (or `cargo-xwin` for cross-compilation from Linux).

## Build & Demo

```sh
# Build library and run unit tests
cargo test

# Launch interactive demo (1: app, 2: window overlay, 3: pure wrapper)
./demo.sh

# Or launch a specific mode directly
./demo.sh app
./demo.sh window
./demo.sh pure
```

## Documentation

- [ARCHITECTURE.md](ARCHITECTURE.md) — module layout, composability rules, SVG pipeline, and hot-path performance contracts.
- [USAGE.md](USAGE.md) — integration guide for desktop apps and `hudhook` overlays.
- [AGENTS.md](AGENTS.md) — repository engineering constraints for automated contributors.
