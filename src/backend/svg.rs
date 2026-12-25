//! Single-pipeline SVG parser and `tiny-skia` anti-aliased rasterizer + icon atlas.
//!
//! Parses `<rect>`, `<circle>`, `<line>`, `<polygon>`, and `<path d="M/m/L/l/H/h/V/v/Q/q/C/c/Z/z">`
//! directly into native `tiny_skia::Path` geometry (preserving cubic and quadratic Bézier curves)
//! and rasterizes into straight-alpha white RGBA8 bitmaps for single-quad GPU rendering in ImGui.

use crate::style::icons::IconKind;
use tiny_skia::{
    BlendMode, Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke,
    Transform,
};

#[derive(Debug, Clone)]
enum ShapeKind {
    Fill(FillRule),
    Cutout,
    Stroke(f32),
}

#[derive(Debug, Clone)]
struct SvgShape {
    path: Path,
    kind: ShapeKind,
}

/// Normalized `[0..1]` vector geometry ready for `tiny-skia` rasterization at any pixel size.
#[derive(Debug, Clone)]
pub struct CompiledSvg {
    shapes: Vec<SvgShape>,
}

/// Straight-alpha RGBA8 bitmap ready for GPU texture upload.
#[derive(Debug, Clone)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Pre-rasterized texture atlas containing all built-in `IconKind` icons and the Simona brand mark.
#[derive(Debug, Clone)]
pub struct IconAtlas {
    pub image: RgbaImage,
    pub cell_px: u32,
    uvs: Vec<([f32; 2], [f32; 2])>,
    mark_uv: ([f32; 2], [f32; 2]),
}

impl IconAtlas {
    /// Rasterizes every built-in `IconKind` plus `assets/simona-mark.svg` into a single padded
    /// RGBA8 atlas (recommended `icon_px`: `48` or `64`).
    pub fn build_builtin(icon_px: u32) -> Option<Self> {
        let icon_px = icon_px.clamp(16, 256);
        let pad = 2u32;
        let cell = icon_px + pad * 2;
        let icon_count = IconKind::ALL.len();
        let total = (icon_count + 1) as u32;
        let cols = (total as f32).sqrt().ceil() as u32;
        let rows = total.div_ceil(cols);
        let width = cols * cell;
        let height = rows * cell;

        // Transparent white padding prevents dark fringes under bilinear GPU filtering.
        let mut rgba = vec![255u8; (width * height * 4) as usize];
        for px in rgba.chunks_exact_mut(4) {
            px[3] = 0;
        }

        let inv_w = 1.0 / width as f32;
        let inv_h = 1.0 / height as f32;
        let mut blit = |slot: usize, svg: &CompiledSvg| -> ([f32; 2], [f32; 2]) {
            let col = slot as u32 % cols;
            let row = slot as u32 / cols;
            let dst_x = col * cell + pad;
            let dst_y = row * cell + pad;
            if let Some(bmp) = svg.rasterize(icon_px) {
                let row_bytes = (icon_px * 4) as usize;
                for y in 0..icon_px {
                    let src_off = (y * icon_px * 4) as usize;
                    let dst_off = (((dst_y + y) * width + dst_x) * 4) as usize;
                    rgba[dst_off..dst_off + row_bytes]
                        .copy_from_slice(&bmp.rgba[src_off..src_off + row_bytes]);
                }
            }
            (
                [dst_x as f32 * inv_w, dst_y as f32 * inv_h],
                [
                    (dst_x + icon_px) as f32 * inv_w,
                    (dst_y + icon_px) as f32 * inv_h,
                ],
            )
        };

        let mut uvs = Vec::with_capacity(icon_count);
        for (idx, &kind) in IconKind::ALL.iter().enumerate() {
            uvs.push(blit(idx, kind.compiled()));
        }
        let mark_svg = CompiledSvg::compile(include_str!("../../assets/simona-mark.svg"));
        let mark_uv = blit(icon_count, &mark_svg);

        Some(Self {
            image: RgbaImage {
                width,
                height,
                rgba,
            },
            cell_px: icon_px,
            uvs,
            mark_uv,
        })
    }

    #[inline]
    pub fn uvs(&self) -> &[([f32; 2], [f32; 2])] {
        &self.uvs
    }

    #[inline]
    pub fn uv(&self, kind: IconKind) -> Option<([f32; 2], [f32; 2])> {
        self.uvs.get(kind as usize).copied()
    }

    #[inline]
    pub const fn mark_uv(&self) -> ([f32; 2], [f32; 2]) {
        self.mark_uv
    }
}

impl CompiledSvg {
    /// Compiles an SVG document into normalized `[0..1]` `tiny_skia::Path` shapes.
    pub fn compile(svg: &str) -> Self {
        let (vb_x, vb_y, vb_w, vb_h) = parse_viewbox(svg).unwrap_or((0.0, 0.0, 24.0, 24.0));
        let inv_w = if vb_w.abs() > 1e-6 { 1.0 / vb_w } else { 1.0 };
        let inv_h = if vb_h.abs() > 1e-6 { 1.0 / vb_h } else { 1.0 };
        let inv_min = inv_w.min(inv_h);
        let nx = |v: f32| (v - vb_x) * inv_w;
        let ny = |v: f32| (v - vb_y) * inv_h;

        let mut shapes = Vec::new();
        let bytes = svg.as_bytes();
        let mut i = 0;

        while i < bytes.len() {
            if bytes[i] == b'<'
                && let Some(end_rel) = svg[i + 1..].find('>')
            {
                let tag = svg[i + 1..i + 1 + end_rel].trim();
                i = i + 2 + end_rel;

                if tag.starts_with('/') || tag.starts_with('?') || tag.starts_with('!') {
                    continue;
                }
                let name = tag.split_whitespace().next().unwrap_or("");
                let cutout = attr(tag, "fill").is_some_and(|f| f == "cutout");

                match name {
                    "rect" => {
                        let x = attr_f32(tag, "x").unwrap_or(0.0);
                        let y = attr_f32(tag, "y").unwrap_or(0.0);
                        let w = attr_f32(tag, "width").unwrap_or(0.0);
                        let h = attr_f32(tag, "height").unwrap_or(0.0);
                        let rx = attr_f32(tag, "rx").unwrap_or(0.0);
                        if let Some(path) =
                            rounded_rect_path(nx(x), ny(y), w * inv_w, h * inv_h, rx * inv_min)
                        {
                            shapes.push(SvgShape {
                                path,
                                kind: if cutout {
                                    ShapeKind::Cutout
                                } else {
                                    ShapeKind::Fill(FillRule::Winding)
                                },
                            });
                        }
                    }
                    "circle" => {
                        let cx = attr_f32(tag, "cx").unwrap_or(0.0);
                        let cy = attr_f32(tag, "cy").unwrap_or(0.0);
                        let r = attr_f32(tag, "r").unwrap_or(0.0);
                        if r > 0.0
                            && let Some(path) = PathBuilder::from_circle(nx(cx), ny(cy), r * inv_min)
                        {
                            shapes.push(SvgShape {
                                path,
                                kind: if cutout {
                                    ShapeKind::Cutout
                                } else {
                                    ShapeKind::Fill(FillRule::Winding)
                                },
                            });
                        }
                    }
                    "line" => {
                        let x1 = attr_f32(tag, "x1").unwrap_or(0.0);
                        let y1 = attr_f32(tag, "y1").unwrap_or(0.0);
                        let x2 = attr_f32(tag, "x2").unwrap_or(0.0);
                        let y2 = attr_f32(tag, "y2").unwrap_or(0.0);
                        let sw = attr_f32(tag, "stroke-width").unwrap_or(2.0);
                        let mut pb = PathBuilder::new();
                        pb.move_to(nx(x1), ny(y1));
                        pb.line_to(nx(x2), ny(y2));
                        if let Some(path) = pb.finish() {
                            shapes.push(SvgShape {
                                path,
                                kind: ShapeKind::Stroke(sw * inv_min),
                            });
                        }
                    }
                    "polygon" => {
                        if let Some(pts_str) = attr(tag, "points") {
                            let nums = parse_numbers(pts_str);
                            let mut pb = PathBuilder::new();
                            for (idx, pair) in nums.chunks_exact(2).enumerate() {
                                if idx == 0 {
                                    pb.move_to(nx(pair[0]), ny(pair[1]));
                                } else {
                                    pb.line_to(nx(pair[0]), ny(pair[1]));
                                }
                            }
                            pb.close();
                            if let Some(path) = pb.finish() {
                                shapes.push(SvgShape {
                                    path,
                                    kind: if cutout {
                                        ShapeKind::Cutout
                                    } else {
                                        ShapeKind::Fill(FillRule::Winding)
                                    },
                                });
                            }
                        }
                    }
                    "path" => {
                        if let Some(d) = attr(tag, "d") {
                            let evenodd = attr(tag, "fill-rule").is_some_and(|r| r == "evenodd");
                            let stroke_only = attr(tag, "fill").is_some_and(|f| f == "none")
                                && attr(tag, "stroke").is_some();
                            let sw = attr_f32(tag, "stroke-width").unwrap_or(2.0) * inv_min;
                            if let Some(path) = parse_path_to_skia(d, vb_x, vb_y, inv_w, inv_h) {
                                let kind = if stroke_only {
                                    ShapeKind::Stroke(sw)
                                } else if cutout {
                                    ShapeKind::Cutout
                                } else if evenodd {
                                    ShapeKind::Fill(FillRule::EvenOdd)
                                } else {
                                    ShapeKind::Fill(FillRule::Winding)
                                };
                                shapes.push(SvgShape { path, kind });
                            }
                        }
                    }
                    _ => {}
                }
                continue;
            }
            i += 1;
        }

        Self { shapes }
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

        for shape in &self.shapes {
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
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}=\"");
    let mut search_from = 0;
    while let Some(rel) = tag[search_from..].find(&needle) {
        let pos = search_from + rel;
        let boundary_ok = pos == 0 || tag.as_bytes()[pos - 1].is_ascii_whitespace();
        if boundary_ok {
            let start = pos + needle.len();
            let end = tag[start..].find('"')?;
            return Some(&tag[start..start + end]);
        }
        search_from = pos + 1;
    }
    None
}

fn attr_f32(tag: &str, name: &str) -> Option<f32> {
    attr(tag, name)?.trim().parse::<f32>().ok()
}

fn parse_viewbox(svg: &str) -> Option<(f32, f32, f32, f32)> {
    let vb = attr(svg, "viewBox")?;
    let n = parse_numbers(vb);
    if n.len() >= 4 {
        Some((n[0], n[1], n[2], n[3]))
    } else {
        None
    }
}

fn parse_numbers(s: &str) -> Vec<f32> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in s.chars() {
        if ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '+' {
            if (ch == '-' || ch == '+') && !cur.is_empty() {
                if let Ok(v) = cur.parse::<f32>() {
                    out.push(v);
                }
                cur.clear();
            }
            cur.push(ch);
        } else if !cur.is_empty() {
            if let Ok(v) = cur.parse::<f32>() {
                out.push(v);
            }
            cur.clear();
        }
    }
    if !cur.is_empty()
        && let Ok(v) = cur.parse::<f32>()
    {
        out.push(v);
    }
    out
}

fn parse_path_to_skia(d: &str, vb_x: f32, vb_y: f32, inv_w: f32, inv_h: f32) -> Option<Path> {
    let nx = |v: f32| (v - vb_x) * inv_w;
    let ny = |v: f32| (v - vb_y) * inv_h;

    let mut pb = PathBuilder::new();
    let mut cx = 0.0f32;
    let mut cy = 0.0f32;
    let mut sx = 0.0f32;
    let mut sy = 0.0f32;
    let mut chars = d.chars().peekable();
    let mut cmd = ' ';

    let next_num = |chars: &mut std::iter::Peekable<std::str::Chars>| -> Option<f32> {
        while let Some(&c) = chars.peek() {
            if c.is_whitespace() || c == ',' {
                chars.next();
            } else {
                break;
            }
        }
        let mut s = String::new();
        while let Some(&c) = chars.peek() {
            if c.is_ascii_digit() || c == '.' || ((c == '-' || c == '+') && s.is_empty()) {
                s.push(c);
                chars.next();
            } else {
                break;
            }
        }
        s.parse::<f32>().ok()
    };

    while let Some(&c) = chars.peek() {
        if c.is_whitespace() || c == ',' {
            chars.next();
            continue;
        }
        if c.is_ascii_alphabetic() {
            cmd = c;
            chars.next();
        }
        match cmd {
            'M' | 'm' | 'L' | 'l' => {
                if let (Some(x), Some(y)) = (next_num(&mut chars), next_num(&mut chars)) {
                    let is_rel = cmd.is_ascii_lowercase();
                    let is_move = cmd == 'M' || cmd == 'm';
                    if is_rel {
                        cx += x;
                        cy += y;
                    } else {
                        cx = x;
                        cy = y;
                    }
                    if is_move {
                        sx = cx;
                        sy = cy;
                        pb.move_to(nx(cx), ny(cy));
                        cmd = if is_rel { 'l' } else { 'L' };
                    } else {
                        pb.line_to(nx(cx), ny(cy));
                    }
                }
            }
            'H' | 'h' => {
                if let Some(x) = next_num(&mut chars) {
                    cx = if cmd == 'h' { cx + x } else { x };
                    pb.line_to(nx(cx), ny(cy));
                }
            }
            'V' | 'v' => {
                if let Some(y) = next_num(&mut chars) {
                    cy = if cmd == 'v' { cy + y } else { y };
                    pb.line_to(nx(cx), ny(cy));
                }
            }
            'Q' | 'q' => {
                if let (Some(x1), Some(y1), Some(x2), Some(y2)) = (
                    next_num(&mut chars),
                    next_num(&mut chars),
                    next_num(&mut chars),
                    next_num(&mut chars),
                ) {
                    let is_rel = cmd == 'q';
                    let (ax1, ay1) = if is_rel { (cx + x1, cy + y1) } else { (x1, y1) };
                    let (ax2, ay2) = if is_rel { (cx + x2, cy + y2) } else { (x2, y2) };
                    pb.quad_to(nx(ax1), ny(ay1), nx(ax2), ny(ay2));
                    cx = ax2;
                    cy = ay2;
                }
            }
            'C' | 'c' => {
                if let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x3), Some(y3)) = (
                    next_num(&mut chars),
                    next_num(&mut chars),
                    next_num(&mut chars),
                    next_num(&mut chars),
                    next_num(&mut chars),
                    next_num(&mut chars),
                ) {
                    let is_rel = cmd == 'c';
                    let (ax1, ay1) = if is_rel { (cx + x1, cy + y1) } else { (x1, y1) };
                    let (ax2, ay2) = if is_rel { (cx + x2, cy + y2) } else { (x2, y2) };
                    let (ax3, ay3) = if is_rel { (cx + x3, cy + y3) } else { (x3, y3) };
                    pb.cubic_to(nx(ax1), ny(ay1), nx(ax2), ny(ay2), nx(ax3), ny(ay3));
                    cx = ax3;
                    cy = ay3;
                }
            }
            'Z' | 'z' => {
                pb.close();
                cx = sx;
                cy = sy;
                cmd = ' ';
            }
            _ => {
                chars.next();
            }
        }
    }
    pb.finish()
}

fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, rx: f32) -> Option<Path> {
    if !(x.is_finite() && y.is_finite() && w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) {
        return None;
    }
    let rx_safe = if rx.is_finite() { rx } else { 0.0 };
    let r = rx_safe.clamp(0.0, (w * 0.5).min(h * 0.5));
    if r <= 1e-4 {
        let rect = tiny_skia::Rect::from_xywh(x, y, w, h)?;
        return Some(PathBuilder::from_rect(rect));
    }
    const K: f32 = 0.552_284_8;
    let c = r * K;
    let x2 = x + w;
    let y2 = y + h;

    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x2 - r, y);
    pb.cubic_to(x2 - r + c, y, x2, y + r - c, x2, y + r);
    pb.line_to(x2, y2 - r);
    pb.cubic_to(x2, y2 - r + c, x2 - r + c, y2, x2 - r, y2);
    pb.line_to(x + r, y2);
    pb.cubic_to(x + r - c, y2, x, y2 - r + c, x, y2 - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - c, x + r - c, y, x + r, y);
    pb.close();
    pb.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_svg_primitives() {
        let svg = r#"<svg viewBox="0 0 24 24"><rect x="2" y="2" width="10" height="10" rx="2"/><circle cx="12" cy="12" r="4"/></svg>"#;
        let compiled = CompiledSvg::compile(svg);
        assert_eq!(compiled.shape_count(), 2);
        let bmp = compiled.rasterize(32).expect("rasterize");
        assert_eq!(bmp.rgba.len(), 32 * 32 * 4);
        assert!(bmp.rgba.chunks_exact(4).any(|px| px[3] > 0));
    }

    #[test]
    fn builds_non_empty_builtin_icon_atlas() {
        let atlas = IconAtlas::build_builtin(32).expect("atlas should build");
        assert!(atlas.image.width >= 32 && atlas.image.height >= 32);
        assert_eq!(atlas.uvs().len(), IconKind::ALL.len());
        assert!(atlas.image.rgba.chunks_exact(4).any(|px| px[3] > 0));
    }
}
