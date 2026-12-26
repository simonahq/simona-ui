//! `glium` + `imgui-glium-renderer` texture upload helpers (enabled with `feature = "glium"`).

use crate::backend::svg::IconAtlas;
use crate::style::icons;
use glium::backend::Facade;
use glium::texture::{RawImage2d, Texture2d, TextureCreationError};
use glium::uniforms::SamplerBehavior;
use imgui::TextureId;
use imgui_glium_renderer::{Renderer, Texture};
use std::rc::Rc;

/// Rasterizes the built-in SVG icon set and brand mark at `icon_px` (recommended: `64`),
/// uploads the resulting RGBA8 atlas to `facade`, registers it in `renderer` and
/// `simona_ui::style::icons`, and returns the assigned [`TextureId`].
pub fn upload_builtin_icon_atlas<F: Facade>(
    facade: &F,
    renderer: &mut Renderer,
    icon_px: u32,
) -> Result<Option<TextureId>, TextureCreationError> {
    let Some(atlas) = IconAtlas::build_builtin(icon_px) else {
        return Ok(None);
    };
    let raw = RawImage2d::from_raw_rgba(
        atlas.image.rgba.clone(),
        (atlas.image.width, atlas.image.height),
    );
    let gl_tex = Texture2d::new(facade, raw)?;
    let tex_id = renderer.textures().insert(Texture {
        texture: Rc::new(gl_tex),
        sampler: SamplerBehavior::default(),
    });
    icons::register_atlas(tex_id, &atlas);
    Ok(Some(tex_id))
}
