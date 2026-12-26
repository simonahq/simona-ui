//! Shape-agnostic hit-testing and bounding-box geometry for Drag & Drop zones.

use crate::wrapper::layout::Rect;

/// Arbitrary geometric hit region for a drop zone.
#[derive(Clone)]
pub enum DropShape {
    /// Axis-aligned rectangle.
    Rect(Rect),
    /// Circle defined by center and radius.
    Circle { center: [f32; 2], radius: f32 },
    /// Arbitrary closed polygon (triangle, trapezoid, silhouette, etc.) with >= 3 vertices.
    Polygon(Vec<[f32; 2]>),
    /// Caller-defined predicate paired with a bounding rectangle for layout and framing.
    Custom {
        bounds: Rect,
        hit: fn([f32; 2]) -> bool,
    },
}

impl std::fmt::Debug for DropShape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rect(r) => f.debug_tuple("Rect").field(r).finish(),
            Self::Circle { center, radius } => f
                .debug_struct("Circle")
                .field("center", center)
                .field("radius", radius)
                .finish(),
            Self::Polygon(pts) => f.debug_tuple("Polygon").field(pts).finish(),
            Self::Custom { bounds, .. } => f
                .debug_struct("Custom")
                .field("bounds", bounds)
                .finish(),
        }
    }
}

impl DropShape {
    /// Returns `true` if screen-space point `pt` lies inside this shape.
    pub fn contains(&self, pt: [f32; 2]) -> bool {
        if !(pt[0].is_finite() && pt[1].is_finite()) {
            return false;
        }
        match self {
            Self::Rect(r) => r.contains(pt),
            Self::Circle { center, radius } => {
                if *radius <= 0.0 {
                    return false;
                }
                let dx = pt[0] - center[0];
                let dy = pt[1] - center[1];
                dx * dx + dy * dy <= radius * radius
            }
            Self::Polygon(verts) => point_in_polygon(pt, verts),
            Self::Custom { hit, .. } => hit(pt),
        }
    }

    /// Returns the axis-aligned bounding box enclosing this shape.
    pub fn bounds(&self) -> Rect {
        match self {
            Self::Rect(r) => *r,
            Self::Circle { center, radius } => {
                let r = radius.max(0.0);
                Rect::new(center[0] - r, center[1] - r, r * 2.0, r * 2.0)
            }
            Self::Polygon(verts) => polygon_bounds(verts),
            Self::Custom { bounds, .. } => *bounds,
        }
    }
}

fn polygon_bounds(verts: &[[f32; 2]]) -> Rect {
    let Some(&first) = verts.first() else {
        return Rect::default();
    };
    let mut min_x = first[0];
    let mut min_y = first[1];
    let mut max_x = first[0];
    let mut max_y = first[1];
    for &p in &verts[1..] {
        min_x = min_x.min(p[0]);
        min_y = min_y.min(p[1]);
        max_x = max_x.max(p[0]);
        max_y = max_y.max(p[1]);
    }
    Rect::new(min_x, min_y, (max_x - min_x).max(0.0), (max_y - min_y).max(0.0))
}

/// Even-odd ray-casting point-in-polygon test.
fn point_in_polygon(pt: [f32; 2], verts: &[[f32; 2]]) -> bool {
    let n = verts.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let [xi, yi] = verts[i];
        let [xj, yj] = verts[j];
        let crosses = (yi > pt[1]) != (yj > pt[1]);
        if crosses {
            let denom = yj - yi;
            if denom.abs() > f32::EPSILON {
                let intersect_x = (xj - xi) * (pt[1] - yi) / denom + xi;
                if pt[0] < intersect_x {
                    inside = !inside;
                }
            }
        }
        j = i;
    }
    inside
}
