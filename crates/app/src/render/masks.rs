//! A sprite's blend and masking, and a rectangle's blend, in the window,
//! drawn as the raster draws them (`shuyi_ui::frame::raster`, by
//! `shuyi_ui::frame::blend`'s rules, within a step a channel).
//!
//! An added item takes the blend state `d + s·a`, a multiplied one
//! `d·s·a + d·(1 − a)` from a fragment that multiplies its colour by its
//! alpha (`d·(1 − a·(1 − s))`, the raster's rule).
//!
//! A mask is a texture the size of the surface being drawn on (the window's
//! framebuffer, or a target), one a [`MaskId`]: a sprite that marks it is
//! drawn as any sprite is, then again into the mask, white where its
//! texel's alpha is above 0, through a camera with the surface's own
//! matrix and viewport ([`Pass`]), so the mask's pixel `p` is the
//! surface's pixel `p`. A sprite inside a mask, or on its edge, is drawn
//! with a material that reads the mask at `gl_FragCoord` and discards
//! where the raster's rule doesn't draw. Marks wait in a queue and go
//! into their masks only before a sprite reads one, so a buffer that only
//! marks costs one draw more a sprite and no change of camera.
//!
//! The materials are GLSL 100, as macroquad's own, which desktop OpenGL
//! and the web's WebGL 1 both take; a Metal build would need them in MSL.
//! Each is made the first time a sprite needs it. One the driver refuses
//! is logged once, and its sprites draw as `Alpha` and `Free`.

use macroquad::miniquad::window::{dpi_scale, screen_size};
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams};
use macroquad::prelude::*;
use shuyi_ui::frame::{Blend, MaskId, Masking};

use super::target::{MaskTarget, MaskTargets, Target, viewport_camera};

/// The surface being drawn on, and the camera that draws there: what a
/// mask is the size of and drawn into alike.
#[derive(Clone)]
pub(super) enum Pass {
    /// The window, with macroquad's default camera.
    Window,
    /// The whole of a target, with its own camera.
    Target(Target),
    /// A viewport (left, row, width, height) of the window or of a target,
    /// `size` camera units big ([`viewport_camera`]).
    Viewport {
        size: (f32, f32),
        viewport: (i32, i32, i32, i32),
        on: Option<Target>,
    },
}

impl Pass {
    /// Sets its camera.
    pub(super) fn set(&self) {
        match self {
            Pass::Window => set_default_camera(),
            Pass::Target(target) => set_camera(&target.camera()),
            Pass::Viewport { size, viewport, on } => {
                set_camera(&viewport_camera(*size, *viewport, on.as_ref()));
            }
        }
    }

    /// Its camera's matrix: macroquad's default one's for the window (its
    /// `pixel_perfect_projection_matrix`).
    fn matrix(&self) -> Mat4 {
        match self {
            Pass::Window => {
                let ((width, height), dpi) = (screen_size(), dpi_scale());
                Mat4::orthographic_rh_gl(0.0, width / dpi, height / dpi, 0.0, -1.0, 1.0)
            }
            Pass::Target(target) => target.camera().matrix(),
            Pass::Viewport { size, viewport, on } => {
                viewport_camera(*size, *viewport, on.as_ref()).matrix()
            }
        }
    }

    const fn viewport(&self) -> Option<(i32, i32, i32, i32)> {
        match self {
            Pass::Viewport { viewport, .. } => Some(*viewport),
            Pass::Window | Pass::Target(_) => None,
        }
    }

    /// The surface's size in pixels.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a window's side
    fn pixels(&self) -> (u32, u32) {
        let target = match self {
            Pass::Target(target)
            | Pass::Viewport {
                on: Some(target), ..
            } => Some(target),
            Pass::Window | Pass::Viewport { on: None, .. } => None,
        };
        target.map_or_else(
            || {
                let (w, h) = screen_size();
                (w.round() as u32, h.round() as u32)
            },
            Target::size,
        )
    }

    /// The pixels drawn on, as `gl_FragCoord` counts them: `[left, bottom,
    /// right, top]`. A mask's pixel past them counts as the nearest one on
    /// them, as the raster's picture's side does.
    #[allow(clippy::cast_precision_loss)] // pixels of a window
    fn area(&self) -> [f32; 4] {
        self.viewport().map_or_else(
            || {
                let (w, h) = self.size();
                [0.0, 0.0, w, h]
            },
            |(x, y, w, h)| [x as f32, y as f32, (x + w) as f32, (y + h) as f32],
        )
    }

    /// [`pixels`](Self::pixels), as a material's uniform takes it.
    #[allow(clippy::cast_precision_loss)] // pixels of a window
    fn size(&self) -> (f32, f32) {
        let (w, h) = self.pixels();
        (w as f32, h as f32)
    }
}

/// How an item's colour meets what is under it here: as `Blend` says,
/// or laid over for a blend newer than this backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Meet {
    Over,
    Added,
    Multiplied,
}

impl Meet {
    /// The way `blend` meets what is under it.
    pub(super) const fn of(blend: Blend) -> Self {
        match blend {
            Blend::Add => Meet::Added,
            Blend::Multiply => Meet::Multiplied,
            // `Blend::Alpha`, and a blend newer than this backend.
            _ => Meet::Over,
        }
    }

    /// Its blend state.
    pub(super) fn state(self) -> BlendState {
        match self {
            Meet::Over => alpha_state(),
            Meet::Added => add_state(),
            Meet::Multiplied => multiply_state(),
        }
    }

    /// What the fragment writes: macroquad's colour, or for a multiplied
    /// item its colour times its alpha, which [`multiply_state`] needs.
    const fn output(self) -> &'static str {
        match self {
            Meet::Multiplied => {
                "vec4 c = color * texture2D(Texture, uv);
    gl_FragColor = vec4(c.rgb * c.a, c.a);"
            }
            Meet::Over | Meet::Added => "gl_FragColor = color * texture2D(Texture, uv);",
        }
    }

    const fn index(self) -> usize {
        match self {
            Meet::Over => 0,
            Meet::Added => 1,
            Meet::Multiplied => 2,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Meet::Over => "laid over",
            Meet::Added => "added",
            Meet::Multiplied => "multiplied",
        }
    }
}

/// What draws an item, by its blend and masking: [`material_for`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    /// macroquad's default material: laid over, unmasked.
    Plain,
    /// Added or multiplied, unmasked.
    Blended(Meet),
    /// Inside or on the edge of a mask, meeting what is under it so.
    Masked(MaskId, Meet),
    /// Not drawn: on an edge 0 pixels wide.
    Nothing,
}

/// The way `masking` and `blend` draw a sprite (a rectangle's masking is
/// `Free`).
pub(super) const fn material_for(blend: Blend, masking: Masking) -> Way {
    let meet = Meet::of(blend);
    match masking {
        Masking::Edge(_, 0) => Way::Nothing,
        Masking::Inside(mask) | Masking::Edge(mask, _) => Way::Masked(mask, meet),
        _ => match meet {
            Meet::Over => Way::Plain,
            Meet::Added | Meet::Multiplied => Way::Blended(meet),
        },
    }
}

/// How far, in the surface's pixels, a sprite of `masking` looks for the
/// pixel its mask lacks: `width` console pixels, each `scale` camera units
/// of `unit` pixels; 0 inside a mask.
pub(super) fn edge_reach(masking: Masking, scale: f32, unit: f32) -> f32 {
    match masking {
        Masking::Edge(_, width) => (f32::from(width) * scale * unit).round(),
        _ => 0.0,
    }
}

/// The blend state an added sprite's colour takes: `d + s·a`.
pub(super) fn add_state() -> BlendState {
    BlendState::new(
        Equation::Add,
        BlendFactor::Value(BlendValue::SourceAlpha),
        BlendFactor::One,
    )
}

/// The blend state a multiplied item's colour takes, from a fragment of
/// colour `s·a` and alpha `a` ([`Meet::output`]): `d·s·a + d·(1 − a)`.
pub(super) fn multiply_state() -> BlendState {
    BlendState::new(
        Equation::Add,
        BlendFactor::Value(BlendValue::DestinationColor),
        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
    )
}

/// The blend state a sprite laid over takes: macroquad's own.
pub(super) fn alpha_state() -> BlendState {
    BlendState::new(
        Equation::Add,
        BlendFactor::Value(BlendValue::SourceAlpha),
        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
    )
}

/// One sprite waiting to mark its mask: what was drawn, and where.
struct Mark {
    mask: u8,
    texture: Texture2D,
    at: (f32, f32),
    params: DrawTextureParams,
}

/// A material made the first time it is needed.
enum Slot {
    NotYet,
    Ready(Material),
    Refused,
}

/// What [`Masks::ready`] readied for a sprite.
pub(super) enum Ready<'a> {
    /// It isn't drawn at all: its mask is empty, or nothing draws it.
    Skip,
    /// macroquad's default material draws it.
    Default,
    /// This material draws it.
    With(&'a Material),
}

/// The masks of the buffer being drawn, and the materials that draw them.
pub(super) struct Masks {
    targets: MaskTargets,
    /// Which masks this buffer has marked.
    marked: [bool; MaskId::COUNT as usize],
    queue: Vec<Mark>,
    /// The mask the masked materials last read: another one waits for a
    /// flush, as a material's textures are shared by its queued draws.
    reading: Option<u8>,
    mark: Slot,
    /// Added and multiplied, unmasked ([`Meet::index`] less 1).
    blended: [Slot; 2],
    /// Masked, by [`Meet::index`].
    masked: [Slot; 3],
}

impl Default for Masks {
    fn default() -> Self {
        Self {
            targets: MaskTargets::default(),
            marked: [false; MaskId::COUNT as usize],
            queue: Vec::new(),
            reading: None,
            mark: Slot::NotYet,
            blended: [Slot::NotYet, Slot::NotYet],
            masked: [Slot::NotYet, Slot::NotYet, Slot::NotYet],
        }
    }
}

impl Masks {
    /// A buffer starts drawing: its masks are empty.
    pub(super) fn start_buffer(&mut self) {
        self.marked = [false; MaskId::COUNT as usize];
        self.queue.clear();
        self.reading = None;
    }

    /// The frame is drawn: forget the masks' textures it didn't use.
    pub(super) fn end_frame(&mut self) {
        self.targets.end_frame();
    }

    /// Queues a sprite of `masking` just drawn from `texture` at `at` with
    /// `params` to mark its mask, if it marks one.
    pub(super) fn leave(
        &mut self,
        masking: Masking,
        texture: &Texture2D,
        at: (f32, f32),
        params: &DrawTextureParams,
    ) {
        if let Masking::Marks(mask) = masking {
            self.queue.push(Mark {
                mask: mask.index(),
                texture: texture.clone(),
                at,
                params: params.clone(),
            });
        }
    }

    /// Readies the material that draws a sprite `way` on `pass`, its edge
    /// `reach` pixels: marks waiting for its mask go in first. A material
    /// the driver refused leaves the sprite to the default one.
    pub(super) fn ready(&mut self, way: Way, pass: &Pass, reach: f32) -> Ready<'_> {
        match way {
            Way::Plain => Ready::Default,
            Way::Nothing => Ready::Skip,
            Way::Blended(meet) => {
                let slot = &mut self.blended[meet.index().saturating_sub(1)];
                made(slot, meet.name(), || blended_material(meet))
                    .map_or(Ready::Default, Ready::With)
            }
            Way::Masked(mask, meet) => {
                let index = mask.index();
                self.flush(index, pass);
                if !self.marked[usize::from(index)] {
                    return Ready::Skip;
                }
                if self.reading.is_some_and(|last| last != index) {
                    // Draw what read the last mask before the textures change.
                    pass.set();
                }
                self.reading = Some(index);
                let texture = self.targets.get(index, pass.pixels()).texture();
                let slot = &mut self.masked[meet.index()];
                let Some(material) = made(slot, "masked", || masked_material(meet)) else {
                    return Ready::Default;
                };
                material.set_texture("Mask", texture);
                material.set_uniform("Size", pass.size());
                material.set_uniform("Area", pass.area());
                material.set_uniform("Reach", reach);
                Ready::With(material)
            }
        }
    }

    /// Draws the marks waiting for mask `index` into it, then gives `pass`
    /// its camera back.
    fn flush(&mut self, index: u8, pass: &Pass) {
        if !self.queue.iter().any(|mark| mark.mask == index) {
            return;
        }
        let target: MaskTarget = self.targets.get(index, pass.pixels());
        set_camera(&target.camera(pass.matrix(), pass.viewport()));
        let first = !core::mem::replace(&mut self.marked[usize::from(index)], true);
        if first {
            clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
        }
        let mark = made(&mut self.mark, "mark", mark_material);
        if let Some(material) = mark {
            gl_use_material(material);
        }
        for m in self.queue.iter().filter(|mark| mark.mask == index) {
            draw_texture_ex(&m.texture, m.at.0, m.at.1, WHITE, m.params.clone());
        }
        gl_use_default_material();
        self.queue.retain(|mark| mark.mask != index);
        pass.set();
    }
}

/// The material in `slot`, made by `make` the first time; logged and kept
/// refused if the driver refuses it.
fn made<'a>(
    slot: &'a mut Slot,
    name: &str,
    make: impl FnOnce() -> Result<Material, macroquad::Error>,
) -> Option<&'a Material> {
    if matches!(slot, Slot::NotYet) {
        *slot = match make() {
            Ok(material) => Slot::Ready(material),
            Err(e) => {
                log::warn!(target: "platform", "the {name} material: {e}");
                Slot::Refused
            }
        };
    }
    match slot {
        Slot::Ready(material) => Some(material),
        Slot::NotYet | Slot::Refused => None,
    }
}

/// macroquad's vertex shader (`quad_gl.rs`), in high precision where the
/// GPU has it, as `target.rs`'s opaque material.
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

/// The head of every fragment shader here: high precision where the GPU
/// has it, as `gl_FragCoord` of a big window needs.
const HEAD: &str = r"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec4 color;
varying vec2 uv;
uniform sampler2D Texture;
";

fn load(fragment: &str, params: MaterialParams) -> Result<Material, macroquad::Error> {
    let fragment = format!("{HEAD}{fragment}");
    let source = ShaderSource::Glsl {
        vertex: VERTEX,
        fragment: &fragment,
    };
    load_material(source, params)
}

/// White wherever the texel is seen at all, nothing elsewhere: a mark.
fn mark_material() -> Result<Material, macroquad::Error> {
    load(
        r"void main() {
    if (texture2D(Texture, uv).a <= 0.0) {
        discard;
    }
    gl_FragColor = vec4(1.0);
}",
        MaterialParams::default(),
    )
}

/// macroquad's own fragment, added or multiplied as `meet` says.
fn blended_material(meet: Meet) -> Result<Material, macroquad::Error> {
    let fragment = format!("void main() {{\n    {}\n}}", meet.output());
    load(&fragment, blended(meet.state(), Vec::new(), Vec::new()))
}

/// macroquad's own fragment, drawn only where `Mask` is set at the pixel
/// and, with a `Reach` above 0, a pixel that far away is not: inside a
/// mask, or on its edge. A pixel past `Area` reads the nearest on it.
fn masked_material(meet: Meet) -> Result<Material, macroquad::Error> {
    let uniforms = vec![
        UniformDesc::new("Size", UniformType::Float2),
        UniformDesc::new("Area", UniformType::Float4),
        UniformDesc::new("Reach", UniformType::Float1),
    ];
    load(
        &r"uniform sampler2D Mask;
uniform vec2 Size;
uniform vec4 Area;
uniform float Reach;

bool has(vec2 p) {
    vec2 q = clamp(floor(p), Area.xy, Area.zw - vec2(1.0)) + vec2(0.5);
    return texture2D(Mask, q / Size).r > 0.5;
}

void main() {
    vec2 p = gl_FragCoord.xy;
    if (!has(p)) {
        discard;
    }
    if (Reach > 0.0 && has(p + vec2(Reach, 0.0)) && has(p - vec2(Reach, 0.0))
        && has(p + vec2(0.0, Reach)) && has(p - vec2(0.0, Reach))) {
        discard;
    }
    OUTPUT
}"
        .replace("OUTPUT", meet.output()),
        blended(meet.state(), uniforms, vec!["Mask".to_owned()]),
    )
}

/// Material parameters with `state` as their colour's blend, the alpha
/// left as it was under them.
fn blended(state: BlendState, uniforms: Vec<UniformDesc>, textures: Vec<String>) -> MaterialParams {
    MaterialParams {
        pipeline_params: PipelineParams {
            color_blend: Some(state),
            alpha_blend: Some(BlendState::new(
                Equation::Add,
                BlendFactor::Zero,
                BlendFactor::One,
            )),
            ..Default::default()
        },
        uniforms,
        textures,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mask(n: u8) -> MaskId {
        MaskId::new(n).unwrap()
    }

    #[test]
    fn each_blend_and_masking_takes_its_way() {
        let cases = [
            (Blend::Alpha, Masking::Free, Way::Plain),
            (Blend::Alpha, Masking::Marks(mask(0)), Way::Plain),
            (Blend::Add, Masking::Free, Way::Blended(Meet::Added)),
            (
                Blend::Add,
                Masking::Marks(mask(1)),
                Way::Blended(Meet::Added),
            ),
            (
                Blend::Multiply,
                Masking::Free,
                Way::Blended(Meet::Multiplied),
            ),
            (
                Blend::Alpha,
                Masking::Inside(mask(2)),
                Way::Masked(mask(2), Meet::Over),
            ),
            (
                Blend::Add,
                Masking::Edge(mask(3), 1),
                Way::Masked(mask(3), Meet::Added),
            ),
            (
                Blend::Multiply,
                Masking::Inside(mask(1)),
                Way::Masked(mask(1), Meet::Multiplied),
            ),
            (Blend::Add, Masking::Edge(mask(3), 0), Way::Nothing),
        ];
        for (blend, masking, way) in cases {
            assert_eq!(material_for(blend, masking), way, "{blend:?} {masking:?}");
        }
    }

    #[test]
    fn an_edge_reaches_its_width_in_the_surfaces_pixels() {
        let edge = Masking::Edge(mask(0), 2);
        assert!((edge_reach(edge, 1.5, 2.0) - 6.0).abs() < f32::EPSILON);
        assert!(edge_reach(Masking::Inside(mask(0)), 3.0, 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn adding_keeps_whats_under_and_laying_over_takes_its_share() {
        let alpha = BlendFactor::Value(BlendValue::SourceAlpha);
        assert_eq!(
            add_state(),
            BlendState::new(Equation::Add, alpha, BlendFactor::One)
        );
        let rest = BlendFactor::OneMinusValue(BlendValue::SourceAlpha);
        assert_eq!(alpha_state(), BlendState::new(Equation::Add, alpha, rest));
    }

    #[test]
    fn multiplying_takes_whats_under_times_the_colour_and_keeps_the_rest() {
        let under = BlendFactor::Value(BlendValue::DestinationColor);
        let rest = BlendFactor::OneMinusValue(BlendValue::SourceAlpha);
        assert_eq!(
            multiply_state(),
            BlendState::new(Equation::Add, under, rest)
        );
        // Each blend takes its state, its fragment's colour by its alpha
        // only when multiplied.
        for (blend, state) in [
            (Blend::Alpha, alpha_state()),
            (Blend::Add, add_state()),
            (Blend::Multiply, multiply_state()),
        ] {
            let meet = Meet::of(blend);
            assert_eq!(meet.state(), state, "{blend:?}");
            assert_eq!(
                meet.output().contains("c.rgb * c.a"),
                blend == Blend::Multiply
            );
        }
    }
}
