---
id: "3102"
title: "Meshes, materials, skeletons and clips as asset kinds, loaded from glTF 2.0, with OBJ as a second format"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2201", "3101"]
nick_input: none
completed:
---

# 3102 — Meshes, materials, skeletons and clips from glTF

> **For 0.4.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.6): 3D up to a first small 3D game on the website's Examples page (3169) is in this release.

> **Unparked** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.6): "by 0.4.0 we should have a first demo 3D game on our examples page". It was parked on 2026-12-21 (D-2026-12-21.4).

> **Sprint of 2026-12-15** (`docs/ROADMAP.md`, *The sprint of 2026-12-15*): **From 4007 (done):** `shuyi blender run` checks each `.glb` or `.gltf` a script promises for glTF 2.0 only (`gltf_2` in `crates/cli/src/contract/blender.rs`, `SH3026`, ADR-0227 §4). This ticket replaces that check with a load as its meshes, under the same code, and drops the answer's limit that names 3102.

> **Sprint of 2026-12-15** (`docs/ROADMAP.md`, *The sprint of 2026-12-15*): the 3D slice's second ticket. Meshes made by Blender scripts come through 4007.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): 3D moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

[ADR-0011](../../docs/adr/0011-3d-fixed-point-space-a-3d-view-in-the-frame-and-hd-2d-as-a-skin.md)
§4. glTF 2.0 is the standard 3D format, so it always loads when the `3d`
module is on
([ADR-0007](../../docs/adr/0007-formats-are-plugins-standard-files-always-optimized-ones-optional.md)
§3). Wavefront `.obj` is a second format, behind a feature, for simple
static props. Both give the same asset kinds:

- `Mesh`: positions in `Fx12` (3101), normals, UVs, skin weights;
- `Material`: base colour, a texture, emission, alpha, and a `pixel`
  flag for pixel-art textures;
- `Skeleton` and `Clip3`: bones and their keys over time.

Skeletons and clips keep their values as the file gives them. 3104 writes
the one clip sampler, in `Fx12`, and turns the keys into `Fx12` with
`fx12_from_f32_bits`, so the rules may read a pose too.
Positions feed collision (3105), so they are integers.

Amended 2026-12-22 (audit): the rules may read a pose, through 3104's
`Fx12` sampler.

It builds on 2201 (`Format`, the registry, `AssetPath`, `DecodeCx`) and
3101 (`Fx12`, `FxVec3`, the crate).

3105 (collision) builds static meshes from a `Mesh`. Either order works:
if 3105 has landed, add `TriMesh::from_mesh(&Mesh, &FxTransform)` to it
here, with a test; if not, 3105 adds it.

**The `gltf` crate:** version 1.4.1, MIT OR Apache-2.0, checked on
crates.io on 2026-10-17. Check the current version and license again
before adding it, and check its dependency tree with `cargo deny`.

## Nick input

None.

## Scope

**In:**
- **Asset kinds** in `shuyi_3d::mesh`:
  - `Mesh`: `positions: Vec<FxVec3>`, `normals: Option<Vec<FxVec3>>`,
    `uvs: Option<Vec<[Fx12; 2]>>`, `skin: Option<Vec<SkinWeights>>`,
    and `primitives: Vec<Primitive { material: Option<AssetPath>,
    indices: Vec<u32> }>`, triangles only;
  - `SkinWeights { joints: [u16; 4], weights: [u8; 4] }`, the weights
    summing to 255 (rounded by largest remainder, ties to the lower
    index);
  - `Material { base_colour: [u8; 4], texture: Option<AssetPath>,
    emission: [u8; 3], alpha: Opaque | Cutout(u8) | Blend,
    double_sided: bool, pixel: bool }`;
  - `Skeleton { joints: Vec<Joint { name, parent: Option<u16>,
    inverse_bind: [f32; 16] }> }`;
  - `Clip3 { name, length_ms: u32, channels: Vec<Channel { joint: u16,
    property: Translation | Rotation | Scale, times_ms: Vec<u32>,
    values: Vec<f32>, step: bool }> }`;
  - a text dump for each kind (counts, the first vertices, and a hash),
    and a `hash()` over every value's bits.
- **Sub-asset paths**: one glTF file holds many assets, named
  `house.glb#mesh/Roof`, `#material/Tiles`, `#skeleton/<skin name>`
  and `#clip/<animation name>`. **From 2201 (done):** its `AssetPath`
  (`crates/assets/src/format.rs`) holds a path and the name errors
  show it by, with no fragment: add one.
- **Format `gltf`** (extensions `gltf` and `glb`, sniffing the `glTF`
  magic of `.glb`) through `gltf` with `default-features = false` and
  only the features we need (no `import`, so it never reads files or
  decodes images itself):
  - `.gltf`'s `.bin` and image URIs, and `.glb`'s embedded buffers and
    images, are resolved through `DecodeCx`, never the file system;
  - textures decode through the registry's image formats (PNG from
    2201, others from 2203);
  - **floats become `Fx12` by their bits.** `fx12_from_f32_bits(u32)`
    reads sign, exponent and mantissa in integers and rounds toward
    negative infinity. NaN, infinity and values out of range are errors
    naming the accessor;
  - times become milliseconds the same way;
  - triangle strips and fans become triangles; points and lines are an
    error naming the primitive;
  - `pixel` is true when the base colour texture's sampler uses
    `NEAREST` for magnification (Blender's *Closest*);
  - `CUBICSPLINE` channels, morph targets (3110 adds them) and required
    extensions are errors naming the file and the place; optional
    extensions are ignored and listed in the decode's `limits`;
  - size limits from `DecodeCx`: bytes, vertices, joints (256) and
    channels.
- **Format `obj`** behind the `obj` feature of `shuyi-3d`, our own
  small parser (no crate):
  - `v`, `vt`, `vn`, `f` (polygons split as fans), `o`, `g`,
    `usemtl` and `mtllib`;
  - `.mtl` with `Kd`, `Ke`, `d` and `map_Kd`;
  - decimals parsed straight into `Fx12` in integers.
- **Features of `shuyi-3d`:** `gltf` (on by default, needs `std`) and
  `obj` (off). The `3d` feature of `shuyi` turns on `gltf`, so glTF
  always loads where 3D is on.
- **ADR-0007 duties** for each format:
  - a fuzz-style property test (random bytes, and truncated fixtures,
    never panic);
  - a determinism fixture: each fixture's text dump and hash are
    checked in and compared on native and `wasm32`.
- **Fixtures made for the tests** (ours, CC0): a textured cube with a
  nearest-filtered texture, a two-bone arm with one clip, both as
  `.gltf` + `.bin` and as `.glb`, and the cube as `.obj` + `.mtl`.

**Out (do not do):**
- **an optimized mesh format.** It is derived at bake time in 2204's
  pack and tested equal to its glTF (ADR-0011 §4, ADR-0007 §4): 3111;
- glTF's node tree and scenes (a level with many placed meshes): 3115;
- glTF cameras and lights (they come from the scene, 3103);
- more than one UV set (3118 reads the second, for lightmaps);
- drawing (3103, 3104);
- metallic-roughness, normal, occlusion and emissive maps, shading
  models and blend modes: 3116.

**Estimated size:** about 1,900 lines (code 1,000, tests 650, docs 250). A guess from the scope, written when it was unparked (2026-12-31).

**Split:** past 1,000 lines, split off the OBJ format, and then skeletons and clips, into new tickets; the meshes, the materials and glTF stay.

## Implementation steps

1. Write the kinds, their dumps and hashes, and `fx12_from_f32_bits`
   with a test over every `f32` exponent and random mantissas.
2. Add sub-asset paths: a fragment on `AssetPath`.
3. Write the `gltf` format, with the fixtures and error fixtures.
4. Write the `obj` format behind its feature, with the cube fixture.
5. Add the fuzz-style tests and the determinism fixtures.
6. Add `gltf` to `cargo deny`'s run, and write its license check in the
   PR.

## Acceptance criteria

- [ ] The cube decodes from `.gltf`, `.glb` and `.obj` to equal `Mesh`
      positions and indices (a test).
- [ ] The cube's material has `pixel: true`.
- [ ] The arm decodes to a skeleton of two joints and a clip whose
      dump matches its checked-in fixture.
- [ ] Every weight set sums to 255 (property test over random inputs).
- [ ] `fx12_from_f32_bits` agrees with exact rounding for every `f32`
      exponent and 10 000 random mantissas each, and rejects NaN,
      infinity and values out of range.
- [ ] Each bad fixture gives an error naming the file and the place
      (accessor, primitive, channel or line).
- [ ] Random and truncated bytes never panic either format.
- [ ] The fixtures' hashes match on native and `wasm32`.
- [ ] `cargo deny check` passes with `gltf`, and the web build passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each kind, the conversions, the sub-asset paths, each error.
- Exhaustive over exponents: `fx12_from_f32_bits`.
- Property: skin weights; random bytes for both formats.
- Fixture: the dumps and hashes, native and `wasm32`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
