---
id: "3262"
title: "Textured, vertex-coloured triangles as frame items: a 2D mesh drawn by one integer fill rule in every renderer"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2336"]
nick_input: none
completed:
---

# 3262 — Textured triangles as frame items

## Context

2336 draws lines, circles and polygons as frame items, filled or
outlined, by one integer rule that every renderer shares (its ADR: the
top-left fill rule at pixel centres). Its **Out** leaves "textured
polygons and triangles", and only the parked Spine ticket (2217) says
it would add them. The Bevy coverage audit of 2026-11-28
(`docs/ROADMAP.md`, *Bevy's game coverage*) found the games that need
them: deforming or squash-and-stretch characters, mesh-skinned 2D art
(2160), 2D water surfaces and soft bodies, ribbon trails and
gradient-shaded vector art. Bevy draws them as 2D meshes with
`ColorMaterial`, vertex colours and a texture
(`crates/bevy_sprite_render/src/mesh2d/`; `examples/2d/mesh2d.rs`,
`mesh2d_manual.rs`, `mesh2d_vertex_color_texture.rs`).

Rule 9 holds: logic builds the mesh as plain view data, and a skin
paints it.

**A mesh doesn't fit in an `Item`.** Every `Item`
(`crates/ui/src/frame/glyph_buffer.rs`) is a fixed-size value that is
`Copy`, `Eq` and `Hash`; 2336 caps a polygon at 16 points to keep it so.
What an item needs beyond that is in a table of the buffer beside
`items`, as painted pictures (`pictures`, by id) and text runs (`runs`,
boxed, `None` when there are none) are. A mesh's vertices need such a
table, and everything that copies, moves or compares items must carry it:
`blit`, `copy_from` and `copy_cells_from` (screen transitions),
`show_frame_of`, `clone_from`, `fade`, the derived `PartialEq` of
`GlyphBuffer`, and the one-bit renderer's `render_changed`, which redraws
only what differs. Without it a blitted mesh would draw another buffer's
vertices, and two frames with different meshes would compare equal.

Amended 2026-12-22 (audit): the vertices live in a side table of the
frame, which had been taken to exist, and the copies and comparisons that
must carry it are in the scope.

## Nick input

None.

## Scope

**In:**
- `Item::Triangles(Mesh)` in `crates/ui/src/frame/`: an optional image, a
  range of vertices and one of triangle indices, an offset in console
  pixels, a brightness, a layer, a `SortKey` and a clip. A vertex is a
  position in console pixels with 1/16-pixel fixed point, a texel
  position and an `Rgb`.
- **The mesh table:** `GlyphBuffer` gains one `Option<Box<MeshTable>>`,
  boxed as `runs` is, with a list of vertices and one of indices that the
  items' ranges point into. It is emptied where the frame's items are, and
  keeps its capacity.
  - `blit` and `copy_from` append the meshes the copied items reach and
    rebase their ranges; `show_frame_of` takes the other frame's table
    whole. `blit` moves the item's offset, never the vertices.
  - `fade` lowers the item's brightness, as a sprite's, never the vertex
    colours: `cut_items` may leave several pieces that share a range.
  - Two buffers are equal when their items reach equal vertices and
    indices, whatever the ranges: `GlyphBuffer`'s `PartialEq` is written
    by hand, or the table is kept in one form (say which in the PR).
    `render_changed` compares the same way, as it compares a painted
    item's picture.
  - `clone_from` refills the table in its own capacity.
- **One fill rule:** 2336's top-left rule at pixel centres in `i64`, so
  two triangles sharing an edge never both cover a pixel; colours and
  texels interpolated with integer barycentric weights (affine, no
  perspective); texels sampled nearest.
- **Every renderer:** the raster (frame-png), the one-bit renderer
  (each pixel's colour dithered by the existing rule) and `shuyi-app`
  paint the same pixels. `shuyi-app` may draw through macroquad's
  meshes if a test shows the same pixels; otherwise it paints through
  2399's painted pictures.
- **Snapshot text** lists the item as plain data (vertex count, image,
  bounds).
- `GlyphBuffer::add_triangles` builds it; the new types follow ADR-0039.

**Out (do not do):**
- Spine's triangles: 2217 (parked) draws through this item;
- perspective-correct texturing and 3D (3103, parked);
- anti-aliased edges: 3236's research (question 8);
- filtered sampling (3236's smooth tier);
- skeletal meshes: 2160 (parked) builds them on this item;
- a mesh asset kind: a skin builds triangles from its own view data.

**Estimated size:** about 1,500 lines (code 700, tests 650, docs 150).

**Split:** past 1,000 lines, split off the one-bit renderer's path into
a new ticket blocked by this one, and add it to the `blocked_by` of 2160
and 2217, which draw through this item on every renderer. Until it lands
the one-bit renderer draws nothing for a mesh, and its doc says so.

## Implementation steps

1. Read 2336's ADR and `frame/shape.rs`, `glyph_buffer.rs` with its
   `copy.rs`, `runs.rs`, `veil.rs` and `cut_tests.rs`, `snapshot.rs`, the
   raster (`crates/ui/src/frame/raster.rs`), the one-bit renderer
   (`frame/onebit.rs`, `render_changed` too) and
   `crates/app/src/render.rs`.
2. Add the item, its builder and the mesh table, with the copies and the
   comparison of the Scope and their tests, before any painter. Add a mesh
   to the kinds `draw` makes in `cut_tests.rs`, whose property compares
   `cut_items` with `cut_items_reference`, and to `clone_tests.rs`.
3. Write the rasteriser as runs per row (`for_each_run`), with a plain
   per-pixel reference in the tests.
4. Paint it in the raster, the one-bit renderer and `shuyi-app`, and add
   a mesh to the render card (`frame/raster/card.rs`).
5. Add snapshot text and a fixture.
6. Write the docs page: a ribbon trail built from a skin's view data.

## Acceptance criteria

- [ ] Two triangles sharing an edge cover every pixel of their union
  exactly once (property test over random quads).
- [ ] A triangle's runs equal the per-pixel reference.
- [ ] A buffer with a mesh blitted into one that has a mesh of its own
  draws both as each drew alone, the blitted one moved; the same for
  `copy_from` and a screen transition.
- [ ] Two buffers with the same items and other vertices are not equal,
  and `render_changed` between them draws what `render` draws.
- [ ] Two buffers with the same items and vertices but other ranges (one
  drawn straight, one after a mesh was added and cut away) are equal.
- [ ] A mesh cut by a `fill_rect` into several pieces, then faded, is
  darkened once.
- [ ] `clone_from` allocates nothing on the second frame with a mesh.
- [ ] A vertex-coloured triangle in frame-png equals its golden picture,
  and `shuyi-app`'s capture mode (2018) matches it within ADR-0052's
  tolerance.
- [ ] The one-bit renderer draws a textured triangle without panicking
  and equals its golden picture.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: barycentric interpolation, the fill rule's edge cases; the mesh
  table through `blit`, `copy_from`, `fade`, `clone_from` and equality.
- Property: shared edges; runs against the reference; `cut_items` against
  its reference with meshes among the items.
- Snapshot / integration: frame-png and one-bit goldens; the capture.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
