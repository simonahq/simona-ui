//! Single-pipeline SVG parser and `tiny-skia` anti-aliased rasterizer + icon atlas.
//!
//! Parses `<rect>`, `<circle>`, `<line>`, `<polygon>`, and `<path d="M/m/L/l/H/h/V/v/Q/q/C/c/Z/z">`
//! directly into native `tiny_skia::Path` geometry (preserving cubic and quadratic Bézier curves)
//! and rasterizes into straight-alpha white RGBA8 bitmaps for single-quad GPU rendering in ImGui.

mod atlas;
mod parser;
mod raster;

pub use atlas::IconAtlas;
pub use raster::RgbaImage;

use tiny_skia::{FillRule, Path};

#[derive(Debug, Clone)]
pub(crate) enum ShapeKind {
    Fill(FillRule),
    Cutout,
    Stroke(f32),
}

#[derive(Debug, Clone)]
pub(crate) struct SvgShape {
    pub(crate) path: Path,
    pub(crate) kind: ShapeKind,
}

/// Normalized `[0..1]` vector geometry ready for `tiny-skia` rasterization at any pixel size.
#[derive(Debug, Clone)]
pub struct CompiledSvg {
    shapes: Vec<SvgShape>,
}

impl CompiledSvg {
    /// Compiles an SVG document into normalized `[0..1]` `tiny_skia::Path` shapes.
    pub fn compile(svg: &str) -> Self {
        Self {
            shapes: parser::compile_shapes(svg),
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.shapes.is_empty()
    }

    #[inline]
    pub fn shape_count(&self) -> usize {
        self.shapes.len()
    }

    /// Rasterizes this SVG into a white straight-alpha RGBA8 `size x size` image.
    pub fn rasterize(&self, size: u32) -> Option<RgbaImage> {
        raster::rasterize_shapes(&self.shapes, size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::icons::IconKind;

    #[test]
    fn compiles_svg_primitives() {
        let svg = r#"<svg viewBox="0 0 24 24"><rect x="2" y="2" width="10" height="10" rx="2"/><circle cx="12" cy="12" r="4"/></svg>"#;
        let compiled = CompiledSvg::compile(svg);
        assert_eq!(compiled.shape_count(), 2);
        let bmp = compiled.rasterize(32).expect("rasterize");
        assert_eq!(bmp.rgba.len(), 32 * 32 * 4);
        assert!(bmp.rgba.as_chunks::<4>().0.iter().any(|px| px[3] > 0));
    }

    #[test]
    fn builds_non_empty_builtin_icon_atlas() {
        let atlas = IconAtlas::build_builtin(32).expect("atlas should build");
        assert!(atlas.image.width >= 32 && atlas.image.height >= 32);
        assert_eq!(atlas.uvs().len(), IconKind::ALL.len());
        assert!(atlas.image.rgba.as_chunks::<4>().0.iter().any(|px| px[3] > 0));
    }
}
