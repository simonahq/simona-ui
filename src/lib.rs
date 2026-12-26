pub mod backend;
pub mod style;
pub mod wrapper;

/// Initializes an `imgui::Context` with `simona-ui` defaults in a single call:
/// disables `imgui.ini`, installs `SystemClipboard`, sets UI scale, loads embedded fonts,
/// and applies `theme`. Works identically for standalone apps and `hudhook` overlays.
pub fn init_context(
    imgui: &mut imgui::Context,
    scale: f32,
    theme: style::colors::SimonaTheme,
) -> style::metrics::FontSet {
    init_context_with_fonts(
        imgui,
        scale,
        theme,
        &style::metrics::SimonaFontConfig::default(),
    )
}

/// Same as [`init_context`], allowing custom UI/monospace font byte overrides.
pub fn init_context_with_fonts(
    imgui: &mut imgui::Context,
    scale: f32,
    theme: style::colors::SimonaTheme,
    font_config: &style::metrics::SimonaFontConfig,
) -> style::metrics::FontSet {
    imgui.set_ini_filename(None);
    backend::clipboard::install(imgui);
    style::metrics::set_ui_scale(scale);
    let fonts = style::metrics::load_fonts(imgui, scale, font_config);
    theme.apply(imgui.style_mut());
    fonts
}

#[cfg(test)]
pub(crate) static TEST_IMGUI_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
