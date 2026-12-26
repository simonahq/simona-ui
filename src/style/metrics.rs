use imgui::{Context, FontConfig, FontGlyphRanges, FontId, FontSource, Ui};
use std::sync::atomic::{AtomicU32, Ordering};

pub const FONT_UI: &[u8] = include_bytes!("../../assets/fonts/AdwaitaSans-Regular.ttf");
pub const FONT_UI_BOLD: &[u8] = include_bytes!("../../assets/fonts/UiSans-Bold.ttf");
pub const FONT_UI_ITALIC: &[u8] = include_bytes!("../../assets/fonts/AdwaitaSans-Italic.ttf");
pub const FONT_MONO: &[u8] = include_bytes!("../../assets/fonts/AdwaitaMono-Regular.ttf");
pub const FONT_MONO_BOLD: &[u8] = include_bytes!("../../assets/fonts/AdwaitaMono-Bold.ttf");

static GLOBAL_UI_SCALE_BITS: AtomicU32 = AtomicU32::new(1.0f32.to_bits());

/// Sets the global UI scale factor used by `UiMetrics::default()`.
pub fn set_ui_scale(scale: f32) {
    let safe = if scale.is_finite() {
        scale.clamp(0.5, 3.0)
    } else {
        1.0
    };
    GLOBAL_UI_SCALE_BITS.store(safe.to_bits(), Ordering::Relaxed);
}

#[inline]
pub fn ui_scale() -> f32 {
    f32::from_bits(GLOBAL_UI_SCALE_BITS.load(Ordering::Relaxed))
}

/// Font handles loaded into `imgui::Context`.
#[derive(Debug, Clone, Copy)]
pub struct FontSet {
    pub regular: FontId,
    pub bold: FontId,
    pub h1: FontId,
    pub h2: FontId,
    pub title: FontId,
    pub small: FontId,
    pub italic: FontId,
    pub mono: FontId,
    pub mono_bold: FontId,
    pub mono_lg: FontId,
    pub mono_lg_bold: FontId,
}

impl FontSet {
    /// Pushes the page-heading font (`h1`, 22px bold).
    #[inline]
    pub fn push_h1<'ui>(&self, ui: &'ui Ui) -> imgui::FontStackToken<'ui> {
        ui.push_font(self.h1)
    }

    /// Pushes the section-heading font (`h2`, 18.5px bold).
    #[inline]
    pub fn push_h2<'ui>(&self, ui: &'ui Ui) -> imgui::FontStackToken<'ui> {
        ui.push_font(self.h2)
    }

    /// Pushes the bold UI font for emphasis, card headers, and titles.
    #[inline]
    pub fn push_bold<'ui>(&self, ui: &'ui Ui) -> imgui::FontStackToken<'ui> {
        ui.push_font(self.bold)
    }

    /// Pushes the monospace font for consoles, logs, and compact code.
    #[inline]
    pub fn push_mono<'ui>(&self, ui: &'ui Ui) -> imgui::FontStackToken<'ui> {
        ui.push_font(self.mono)
    }

    /// Pushes the bold monospace font for highlighted code or log headers.
    #[inline]
    pub fn push_mono_bold<'ui>(&self, ui: &'ui Ui) -> imgui::FontStackToken<'ui> {
        ui.push_font(self.mono_bold)
    }

    /// Pushes the larger monospace font (`16px`) for code editors.
    #[inline]
    pub fn push_mono_lg<'ui>(&self, ui: &'ui Ui) -> imgui::FontStackToken<'ui> {
        ui.push_font(self.mono_lg)
    }

    /// Pushes the larger bold monospace font (`16px`).
    #[inline]
    pub fn push_mono_lg_bold<'ui>(&self, ui: &'ui Ui) -> imgui::FontStackToken<'ui> {
        ui.push_font(self.mono_lg_bold)
    }

    /// Pushes the title font for headings and card titles.
    #[inline]
    pub fn push_title<'ui>(&self, ui: &'ui Ui) -> imgui::FontStackToken<'ui> {
        ui.push_font(self.title)
    }

    /// Pushes the small optical-size UI font.
    #[inline]
    pub fn push_small<'ui>(&self, ui: &'ui Ui) -> imgui::FontStackToken<'ui> {
        ui.push_font(self.small)
    }
}

/// Optional custom font byte overrides for host applications.
#[derive(Debug, Clone, Copy)]
pub struct SimonaFontConfig {
    pub ui_regular: &'static [u8],
    pub ui_bold: &'static [u8],
    pub ui_italic: &'static [u8],
    pub mono: &'static [u8],
    pub mono_bold: &'static [u8],
    pub regular_px: f32,
    pub h1_px: f32,
    pub title_px: f32,
    pub small_px: f32,
    pub mono_px: f32,
    pub mono_lg_px: f32,
}

impl Default for SimonaFontConfig {
    fn default() -> Self {
        Self {
            ui_regular: FONT_UI,
            ui_bold: FONT_UI_BOLD,
            ui_italic: FONT_UI_ITALIC,
            mono: FONT_MONO,
            mono_bold: FONT_MONO_BOLD,
            regular_px: 15.5,
            h1_px: 22.0,
            title_px: 18.5,
            small_px: 13.0,
            mono_px: 14.5,
            mono_lg_px: 16.0,
        }
    }
}

impl SimonaFontConfig {
    pub const fn with_ui_font_bytes(mut self, bytes: &'static [u8]) -> Self {
        self.ui_regular = bytes;
        self
    }

    pub const fn with_ui_bold_bytes(mut self, bytes: &'static [u8]) -> Self {
        self.ui_bold = bytes;
        self
    }

    pub const fn with_ui_italic_bytes(mut self, bytes: &'static [u8]) -> Self {
        self.ui_italic = bytes;
        self
    }

    pub const fn with_mono_font_bytes(mut self, bytes: &'static [u8]) -> Self {
        self.mono = bytes;
        self
    }

    pub const fn with_mono_bold_bytes(mut self, bytes: &'static [u8]) -> Self {
        self.mono_bold = bytes;
        self
    }
}

/// Proportional layout metrics and spacing constants.
#[derive(Debug, Clone, Copy)]
pub struct UiMetrics {
    pub scale: f32,
    pub base_padding: f32,
    pub rounding_factor: f32,
    pub selected_rounding_factor: f32,
    pub content_padding_factor: f32,
    pub nav_item_height: f32,
    pub row_height: f32,
    pub row_gap: f32,
    pub card_height_compact: f32,
    pub card_height_with_sub: f32,
    pub toggle_height: f32,
    pub toggle_aspect: f32,
    pub icon_btn_size: f32,
}

impl Default for UiMetrics {
    fn default() -> Self {
        Self {
            scale: ui_scale(),
            base_padding: 8.0,
            rounding_factor: 0.26,
            selected_rounding_factor: 0.50,
            content_padding_factor: 0.26,
            nav_item_height: 38.0,
            row_height: 34.0,
            row_gap: 10.0,
            card_height_compact: 50.0,
            card_height_with_sub: 66.0,
            toggle_height: 22.0,
            toggle_aspect: 1.85,
            icon_btn_size: 24.0,
        }
    }
}

impl UiMetrics {
    #[inline]
    pub const fn padding(&self) -> f32 {
        self.base_padding * self.scale
    }

    #[inline]
    pub const fn half_padding(&self) -> f32 {
        self.base_padding * 0.5 * self.scale
    }

    #[inline]
    pub const fn medium_padding(&self) -> f32 {
        self.base_padding * 1.5 * self.scale
    }

    #[inline]
    pub const fn row_h(&self) -> f32 {
        self.row_height * self.scale
    }

    #[inline]
    pub const fn row_step(&self) -> f32 {
        (self.row_height + self.row_gap) * self.scale
    }

    #[inline]
    pub const fn rounding_for(&self, height: f32, selected: bool) -> f32 {
        let f = if selected {
            self.selected_rounding_factor
        } else {
            self.rounding_factor
        };
        height * f
    }

    #[inline]
    pub const fn pill_rounding(&self, height: f32) -> f32 {
        height * 0.5
    }
}

/// Loads fonts with Latin + Cyrillic glyph support using the given `SimonaFontConfig`.
pub fn load_fonts(imgui: &mut Context, scale: f32, cfg: &SimonaFontConfig) -> FontSet {
    imgui.fonts().clear();
    let add = |imgui: &mut Context, data: &'static [u8], px: f32| -> FontId {
        let size = (px * scale).round();
        imgui.fonts().add_font(&[FontSource::TtfData {
            data,
            size_pixels: size,
            config: Some(FontConfig {
                size_pixels: size,
                oversample_h: 2,
                oversample_v: 2,
                glyph_ranges: FontGlyphRanges::cyrillic(),
                ..FontConfig::default()
            }),
        }])
    };

    let regular = add(imgui, cfg.ui_regular, cfg.regular_px);
    let bold = add(imgui, cfg.ui_bold, cfg.regular_px);
    let h1 = add(imgui, cfg.ui_bold, cfg.h1_px);
    let h2 = add(imgui, cfg.ui_bold, cfg.title_px);
    let title = h2;
    let small = add(imgui, cfg.ui_regular, cfg.small_px);
    let italic = add(imgui, cfg.ui_italic, cfg.regular_px);
    let mono = add(imgui, cfg.mono, cfg.mono_px);
    let mono_bold = add(imgui, cfg.mono_bold, cfg.mono_px);
    let mono_lg = add(imgui, cfg.mono, cfg.mono_lg_px);
    let mono_lg_bold = add(imgui, cfg.mono_bold, cfg.mono_lg_px);
    FontSet {
        regular,
        bold,
        h1,
        h2,
        title,
        small,
        italic,
        mono,
        mono_bold,
        mono_lg,
        mono_lg_bold,
    }
}

/// Loads embedded `AdwaitaSans` + `AdwaitaMono` in optical sizes with Latin + Cyrillic glyph support.
pub fn load_default_fonts(imgui: &mut Context, scale: f32) -> FontSet {
    load_fonts(imgui, scale, &SimonaFontConfig::default())
}
