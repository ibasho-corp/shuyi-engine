//! The renderer's render targets: the only code that holds one. A
//! target's texture is drawn into the window by
//! [`Stretch::show`] alone, with the opaque material.
//!
//! macroquad's pipeline blends alpha as it blends colour, so a
//! half-transparent item drawn into a target leaves its alpha at
//! `a² + (1 − a)`, under 1, while its colour is already blended there.
//! Drawn into the window blended, such a pixel would come out darker by
//! that alpha. The test below fails any other file of the engine that
//! names a render target.

use std::collections::HashMap;

use macroquad::prelude::*;
use shuyi_ui::frame::console::Placement;

use crate::window::view;

/// A texture the renderer draws into, then shows from with
/// [`Stretch::show`]. Its texture is reachable in this module alone.
#[derive(Clone)]
pub(crate) struct Target(RenderTarget);

impl Target {
    /// The camera that draws on it: one unit per pixel, `y` down from its
    /// top-left corner ([`Stretch`]).
    pub(super) fn camera(&self) -> Camera2D {
        let (w, h) = (self.0.texture.width(), self.0.texture.height());
        Camera2D {
            target: vec2(w / 2.0, h / 2.0),
            zoom: vec2(2.0 / w, 2.0 / h),
            render_target: Some(self.0.clone()),
            ..Default::default()
        }
    }

    /// Its size in pixels.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a texture's side
    pub(super) fn size(&self) -> (u32, u32) {
        let texture = &self.0.texture;
        (texture.width() as u32, texture.height() as u32)
    }
}

/// The textures a buffer's masks are drawn into: one a mask
/// and a size of surface, nearest-sampled, kept between frames while a
/// frame uses them. A mask's texture is never drawn into the window: its
/// pixels are only read, by the materials of `render/masks.rs`.
#[derive(Default)]
pub(super) struct MaskTargets {
    /// By mask and size: the target, and whether this frame used it.
    kept: HashMap<(u8, (u32, u32)), (RenderTarget, bool)>,
}

impl MaskTargets {
    /// Mask `index`'s target for a surface `size` pixels big (at least
    /// 1 × 1), kept or made now.
    pub(super) fn get(&mut self, index: u8, size: (u32, u32)) -> MaskTarget {
        let size = (size.0.max(1), size.1.max(1));
        let (target, used) = self.kept.entry((index, size)).or_insert_with(|| {
            let target = render_target(size.0, size.1);
            target.texture.set_filter(FilterMode::Nearest);
            (target, false)
        });
        *used = true;
        MaskTarget(target.clone())
    }

    /// Forgets the targets this frame didn't use, and starts the next.
    pub(super) fn end_frame(&mut self) {
        self.kept.retain(|_, (_, used)| core::mem::take(used));
    }
}

/// One mask's texture, drawn into through [`MaskTarget::camera`].
pub(super) struct MaskTarget(RenderTarget);

impl MaskTarget {
    /// Its pixels, for a material to read.
    pub(super) fn texture(&self) -> Texture2D {
        self.0.texture.clone()
    }

    /// The camera that draws into it as `matrix` and `viewport` draw into
    /// the surface it is the size of, so its pixel `p` is the surface's
    /// pixel `p` (`gl_FragCoord` alike in both).
    pub(super) fn camera(&self, matrix: Mat4, viewport: Option<(i32, i32, i32, i32)>) -> SameAs {
        SameAs {
            matrix,
            viewport,
            pass: self.0.render_pass.clone(),
        }
    }
}

/// A camera with another's matrix and viewport, drawing into a mask.
pub(super) struct SameAs {
    matrix: Mat4,
    viewport: Option<(i32, i32, i32, i32)>,
    pass: RenderPass,
}

impl Camera for SameAs {
    fn matrix(&self) -> Mat4 {
        self.matrix
    }

    fn depth_enabled(&self) -> bool {
        false
    }

    fn render_pass(&self) -> Option<RenderPass> {
        Some(self.pass.clone())
    }

    fn viewport(&self) -> Option<(i32, i32, i32, i32)> {
        self.viewport
    }
}

/// A camera of `size` units, one per physical pixel, `y` down, that draws
/// into `viewport` (left, row, width, height) of `on`, or of the window
/// when `on` is `None`.
pub(crate) fn viewport_camera(
    size: (f32, f32),
    viewport: (i32, i32, i32, i32),
    on: Option<&Target>,
) -> Camera2D {
    let (w, h) = size;
    Camera2D {
        target: vec2(w / 2.0, h / 2.0),
        zoom: vec2(2.0 / w, 2.0 / h),
        viewport: Some(viewport),
        render_target: on.map(|target| target.0.clone()),
        ..Default::default()
    }
}

/// The window's first `size` pixels as drawn so far this frame, counted
/// from the bottom left, bottom row first: macroquad's `get_screen_data` of
/// a window with more than the game's picture in it.
#[cfg(any(feature = "link", feature = "capture"))]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a screen's sides
pub(crate) fn screen_data(size: (f32, f32)) -> Image {
    // Setting a camera draws what waits for the last one.
    view::set_window_camera();
    let texture = render_target(size.0 as u32, size.1 as u32).texture;
    texture.grab_screen();
    texture.get_texture_data()
}

/// The texture a picture shown at a fraction of a pixel is drawn into at
/// a whole scale first, then stretched from with linear filtering, so a
/// pixel's edge blends over one window pixel at most (ADR-0140). It is
/// kept between frames and made again when its size changes.
///
/// Its camera has one unit per texture pixel and `y` down. macroquad turns
/// `y` the other way for a render target (its `Camera2D::matrix`), so the
/// frame's top row is the texture's first row, which a draw of the texture
/// puts at the top: neither is flipped.
pub(crate) struct Stretch {
    target: Option<Target>,
    /// How its texture is sampled: linear to stretch a frame, nearest for
    /// a half-size backdrop's scene.
    filter: FilterMode,
    /// What [`show`](Self::show) draws with: made the first time.
    opaque: Opaque,
}

impl Default for Stretch {
    fn default() -> Self {
        Self {
            target: None,
            filter: FilterMode::Linear,
            opaque: Opaque::NotYet,
        }
    }
}

impl Stretch {
    /// A target sampled at the nearest pixel.
    pub(super) fn nearest() -> Self {
        Self {
            filter: FilterMode::Nearest,
            ..Self::default()
        }
    }

    /// Draws a `frame`-pixel picture shown at `placed`: `paint` draws it at
    /// [`draw_scale`](Placement::draw_scale) on the target (whose camera
    /// is set, cleared to `clear`), then the target is stretched into `placed`'s rectangle,
    /// divided by `dpi`. A rectangle of 0 pixels draws nothing.
    pub(crate) fn draw(
        &mut self,
        frame: (u32, u32),
        placed: Placement,
        dpi: f32,
        clear: Color,
        paint: impl FnOnce(&Target),
    ) {
        if placed.w == 0 || placed.h == 0 {
            return;
        }
        let size = (
            frame.0.saturating_mul(placed.draw_scale).max(1),
            frame.1.saturating_mul(placed.draw_scale).max(1),
        );
        let target = self.target_of(size);
        set_camera(&target.camera());
        clear_background(clear);
        paint(&target);
        self.show_placed(placed, dpi);
    }

    /// Stretches the picture the target holds into `placed`'s rectangle of
    /// the window, divided by `dpi`: the end of [`draw`](Self::draw), or the
    /// whole of a frame equal to the one drawn last.
    pub(super) fn show_placed(&mut self, placed: Placement, dpi: f32) {
        if placed.w == 0 || placed.h == 0 {
            return;
        }
        view::set_window_camera();
        #[allow(clippy::cast_precision_loss)] // whole pixels of a window
        let params = DrawTextureParams {
            dest_size: Some(vec2(placed.w as f32 / dpi, placed.h as f32 / dpi)),
            ..Default::default()
        };
        #[allow(clippy::cast_precision_loss)] // whole pixels of a window
        let (x, y) = (placed.x as f32 / dpi, placed.y as f32 / dpi);
        self.show((x, y), params);
    }

    /// The target, `size` pixels big (at least 1 × 1): the one kept, or a
    /// new one.
    pub(super) fn target_of(&mut self, size: (u32, u32)) -> Target {
        let size = (size.0.max(1), size.1.max(1));
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a texture's side
        let kept = self.target.as_ref().filter(|target| {
            let texture = &target.0.texture;
            (texture.width() as u32, texture.height() as u32) == size
        });
        if let Some(target) = kept {
            return target.clone();
        }
        let target = render_target(size.0, size.1);
        target.texture.set_filter(self.filter);
        let target = Target(target);
        self.target = Some(target.clone());
        target
    }

    /// Gives the target back, if it isn't `size` pixels big.
    pub(super) fn keep_only(&mut self, size: Option<(u32, u32)>) {
        self.target = self.target.take().filter(|t| Some(t.size()) == size);
    }

    /// Whether [`show`](Self::show) shows the target as it is: not where
    /// the driver refused the opaque material.
    pub(super) fn shows_as_is(&mut self) -> bool {
        if self.opaque == Opaque::NotYet {
            self.opaque = opaque_material().map_or(Opaque::Refused, Opaque::Made);
        }
        matches!(self.opaque, Opaque::Made(_))
    }

    /// Draws the target's texture at `at` with `params`, on the camera set,
    /// as it is: every pixel opaque and none blended, so a see-through
    /// item drawn into the target shows the colour it blended to there,
    /// whatever alpha it left. The one draw of a target's
    /// texture. Nothing before a target is made.
    pub(super) fn show(&mut self, at: (f32, f32), params: DrawTextureParams) {
        self.shows_as_is();
        let Some(target) = &self.target else {
            return;
        };
        if let Opaque::Made(material) = &self.opaque {
            gl_use_material(material);
        }
        draw_texture_ex(&target.0.texture, at.0, at.1, WHITE, params);
        gl_use_default_material();
    }
}

/// The material [`opaque_material`] makes, once.
#[derive(PartialEq)]
enum Opaque {
    /// Not asked for yet.
    NotYet,
    /// Made.
    Made(Material),
    /// The driver refused it (logged): targets are drawn blended.
    Refused,
}

/// macroquad's own shader (`quad_gl.rs`, GLSL 100, which the desktop and
/// the web both take), but every pixel opaque and none blended, and its
/// texture coordinates in high precision where the GPU has it in a
/// fragment shader (else medium, never macroquad's low): a texel centre of
/// a target over a thousand pixels wide needs more than low's 2⁻⁸. A texture
/// drawn with it replaces what is beneath, as the raster copies a
/// backdrop's window in. `None`, logged, if the driver refuses it: the
/// target is then drawn blended.
fn opaque_material() -> Option<Material> {
    const VERTEX: &str = r"#version 100
    #ifdef GL_FRAGMENT_PRECISION_HIGH
    precision highp float;
    #else
    precision mediump float;
    #endif
    attribute vec3 position;
    attribute vec2 texcoord;
    attribute vec4 color0;

    varying vec2 uv;
    varying vec4 color;

    uniform mat4 Model;
    uniform mat4 Projection;

    void main() {
        gl_Position = Projection * Model * vec4(position, 1);
        color = color0 / 255.0;
        uv = texcoord;
    }";
    const FRAGMENT: &str = r"#version 100
    #ifdef GL_FRAGMENT_PRECISION_HIGH
    precision highp float;
    #else
    precision mediump float;
    #endif
    varying vec4 color;
    varying vec2 uv;

    uniform sampler2D Texture;

    void main() {
        gl_FragColor = vec4((color * texture2D(Texture, uv)).rgb, 1.0);
    }";
    let source = ShaderSource::Glsl {
        vertex: VERTEX,
        fragment: FRAGMENT,
    };
    // No blending: `PipelineParams::default()` has none.
    load_material(source, MaterialParams::default())
        .inspect_err(|e| log::warn!(target: "platform", "the opaque material: {e}"))
        .ok()
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    /// What names a render target, or reaches one through a camera.
    const NAMES: [&str; 2] = ["RenderTarget", "render_target"];

    /// The Rust files under `dir`, recursively.
    fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                rust_files(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push(path);
            }
        }
    }

    /// Ticket 3291's guard: a render target drawn into the window blended
    /// darkens its half-transparent pixels, so no file of the engine's
    /// crates, examples or templates but this one makes, holds or draws
    /// one. A new kind of target is a [`Stretch`](super::Stretch), shown
    /// by its `show`.
    #[test]
    fn only_this_module_names_a_render_target() {
        let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = crate_dir.join("../..");
        let this = crate_dir
            .join("src/render/target.rs")
            .canonicalize()
            .unwrap();
        let mut files = Vec::new();
        for dir in ["crates", "examples", "templates"] {
            rust_files(&root.join(dir), &mut files);
        }
        assert!(files.len() > 100, "found {} Rust files", files.len());
        let offenders: Vec<String> = files
            .iter()
            .filter(|path| path.canonicalize().ok().as_ref() != Some(&this))
            .filter(|path| {
                let text = std::fs::read_to_string(path).unwrap_or_default();
                NAMES.iter().any(|name| text.contains(name))
            })
            .map(|path| path.display().to_string())
            .collect();
        assert!(
            offenders.is_empty(),
            "a render target outside crates/app/src/render/target.rs, which draws \
             every target into the window opaque (ticket 3291): {offenders:?}"
        );
    }
}
