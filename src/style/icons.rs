use crate::backend::svg::{CompiledSvg, IconAtlas};
use imgui::{TextureId, Ui};
use std::sync::OnceLock;

// Auto-generated `IconKind` enum from `assets/icons/*.svg`.
include!(concat!(env!("OUT_DIR"), "/icons_gen.rs"));

struct RegisteredAtlas {
    texture_id: TextureId,
    uvs: Vec<([f32; 2], [f32; 2])>,
    mark_uv: ([f32; 2], [f32; 2]),
}

static ATLAS_STATE: OnceLock<RegisteredAtlas> = OnceLock::new();

/// Registers the GPU-uploaded `IconAtlas` texture once at startup (lock-free hot path).
pub fn register_atlas(texture_id: TextureId, atlas: &IconAtlas) {
    let _ = ATLAS_STATE.set(RegisteredAtlas {
        texture_id,
        uvs: atlas.uvs().to_vec(),
        mark_uv: atlas.mark_uv(),
    });
}

fn icon_cache() -> &'static [OnceLock<CompiledSvg>; ICON_COUNT] {
    static CACHE: OnceLock<[OnceLock<CompiledSvg>; ICON_COUNT]> = OnceLock::new();
    CACHE.get_or_init(|| std::array::from_fn(|_| OnceLock::new()))
}

impl IconKind {
    pub fn compiled(self) -> &'static CompiledSvg {
        icon_cache()[self as usize].get_or_init(|| CompiledSvg::compile(self.source()))
    }
}

/// Function pointer callback for host-provided custom icons.
pub type CustomIconFn = fn(&imgui::DrawListMut<'_>, [f32; 2], f32, [f32; 4]);

/// Unified icon source supporting either built-in atlas icons or host callbacks.
#[derive(Clone, Copy)]
pub enum IconSource {
    BuiltIn(IconKind),
    Custom(CustomIconFn),
}

impl From<IconKind> for IconSource {
    fn from(kind: IconKind) -> Self {
        Self::BuiltIn(kind)
    }
}

/// Draws a built-in or custom icon inside the square `(pos, size)`.
#[inline]
pub fn draw_icon_source(ui: &Ui, source: IconSource, pos: [f32; 2], size: f32, color: [f32; 4]) {
    match source {
        IconSource::BuiltIn(kind) => draw_icon(ui, kind, pos, size, color),
        IconSource::Custom(draw_fn) => {
            if !(size > 0.0 && size.is_finite()) {
                return;
            }
            let color = crate::style::colors::apply_alpha(color);
            let dl = ui.get_window_draw_list();
            draw_fn(&dl, [pos[0].round(), pos[1].round()], size, color);
        }
    }
}

/// Draws a built-in icon from the registered `tiny-skia` `IconAtlas` as a single tinted GPU quad
/// onto an explicit [`imgui::DrawListMut`] (e.g. window or foreground draw list).
#[inline]
pub fn draw_icon_on(
    dl: &imgui::DrawListMut<'_>,
    kind: IconKind,
    pos: [f32; 2],
    size: f32,
    color: [f32; 4],
) {
    if !(size > 0.0 && size.is_finite()) {
        return;
    }
    let Some(atlas) = ATLAS_STATE.get() else {
        return;
    };
    let Some(&(uv0, uv1)) = atlas.uvs.get(kind as usize) else {
        return;
    };
    let snapped = [pos[0].round(), pos[1].round()];
    dl.add_image(
        atlas.texture_id,
        snapped,
        [snapped[0] + size, snapped[1] + size],
    )
    .uv_min(uv0)
    .uv_max(uv1)
    .col(crate::style::colors::apply_alpha(color))
    .build();
}

/// Draws a built-in icon from the registered `tiny-skia` `IconAtlas` as a single tinted GPU quad.
#[inline]
pub fn draw_icon(ui: &Ui, kind: IconKind, pos: [f32; 2], size: f32, color: [f32; 4]) {
    let dl = ui.get_window_draw_list();
    draw_icon_on(&dl, kind, pos, size, color);
}

/// Draws the Simona brand mark from the registered `IconAtlas`.
#[inline]
pub(crate) fn draw_atlas_mark(ui: &Ui, pos: [f32; 2], size: f32, color: [f32; 4]) {
    if !(size > 0.0 && size.is_finite()) {
        return;
    }
    let Some(atlas) = ATLAS_STATE.get() else {
        return;
    };
    let (uv0, uv1) = atlas.mark_uv;
    let snapped = [pos[0].round(), pos[1].round()];
    let dl = ui.get_window_draw_list();
    dl.add_image(
        atlas.texture_id,
        snapped,
        [snapped[0] + size, snapped[1] + size],
    )
    .uv_min(uv0)
    .uv_max(uv1)
    .col(crate::style::colors::apply_alpha(color))
    .build();
}

/// Smoothly rotating dropdown chevron (`open_t`: 0.0 down -> 1.0 up).
pub fn draw_chevron(ui: &Ui, center: [f32; 2], size: f32, open_t: f32, color: [f32; 4]) {
    if !(size > 0.0 && size.is_finite()) {
        return;
    }
    let t_clamped = if open_t.is_finite() {
        open_t.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let color = crate::style::colors::apply_alpha(color);
    let dl = ui.get_window_draw_list();
    let half = size * 0.32;
    let dy = size * 0.16 * (1.0 - 2.0 * t_clamped);
    let t = (size * 0.12).max(1.4);
    dl.add_line(
        [center[0] - half, center[1] - dy],
        [center[0], center[1] + dy],
        color,
    )
    .thickness(t)
    .build();
    dl.add_line(
        [center[0], center[1] + dy],
        [center[0] + half, center[1] - dy],
        color,
    )
    .thickness(t)
    .build();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_icons_compile_to_non_empty_commands() {
        assert!(!IconKind::ALL.is_empty());
        for &kind in IconKind::ALL {
            assert!(
                !kind.compiled().is_empty(),
                "IconKind::{kind:?} compiled to empty shapes"
            );
        }
        assert_eq!(IconKind::from_name("aim"), Some(IconKind::Aim));
    }
}
