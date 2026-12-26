use super::{ShapeKind, SvgShape};
use tiny_skia::{FillRule, Path, PathBuilder};

pub(super) fn compile_shapes(svg: &str) -> Vec<SvgShape> {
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
                        let (pairs, _) = nums.as_chunks::<2>();
                        for (idx, &[px, py]) in pairs.iter().enumerate() {
                            if idx == 0 {
                                pb.move_to(nx(px), ny(py));
                            } else {
                                pb.line_to(nx(px), ny(py));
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

    shapes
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
