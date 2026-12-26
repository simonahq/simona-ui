use super::{ShapeKind, SvgShape};
use tiny_skia::{BlendMode, Color, FillRule, LineCap, LineJoin, Paint, Pixmap, Stroke, Transform};

/// Straight-alpha RGBA8 bitmap ready for GPU texture upload.
#[derive(Debug, Clone)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Rasterizes normalized `[0..1]` SVG shapes into a white straight-alpha RGBA8 `size x size` image.
pub(super) fn rasterize_shapes(shapes: &[SvgShape], size: u32) -> Option<RgbaImage> {
    let mut pixmap = Pixmap::new(size, size)?;
    let s = size as f32;
    let xform = Transform::from_scale(s, s);

    let mut fill_paint = Paint {
        anti_alias: true,
        blend_mode: BlendMode::SourceOver,
        ..Paint::default()
    };
    fill_paint.set_color(Color::WHITE);

    let clear_paint = Paint {
        anti_alias: true,
        blend_mode: BlendMode::Clear,
        ..Paint::default()
    };

    for shape in shapes {
        match shape.kind {
            ShapeKind::Fill(rule) => {
                pixmap.fill_path(&shape.path, &fill_paint, rule, xform, None);
            }
            ShapeKind::Cutout => {
                pixmap.fill_path(&shape.path, &clear_paint, FillRule::Winding, xform, None);
            }
            ShapeKind::Stroke(norm_w) => {
                let stroke = Stroke {
                    width: norm_w.max(1.25 / s),
                    line_cap: LineCap::Round,
                    line_join: LineJoin::Round,
                    ..Stroke::default()
                };
                pixmap.stroke_path(&shape.path, &fill_paint, &stroke, xform, None);
            }
        }
    }

    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for px in pixmap.pixels() {
        rgba.extend_from_slice(&[255, 255, 255, px.alpha()]);
    }
    Some(RgbaImage {
        width: size,
        height: size,
        rgba,
    })
}
