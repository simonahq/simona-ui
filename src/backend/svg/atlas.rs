use super::{CompiledSvg, RgbaImage};
use crate::style::icons::IconKind;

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
        let (pixels, _) = rgba.as_chunks_mut::<4>();
        for px in pixels {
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
        let mark_svg = CompiledSvg::compile(include_str!("../../../assets/simona-mark.svg"));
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
