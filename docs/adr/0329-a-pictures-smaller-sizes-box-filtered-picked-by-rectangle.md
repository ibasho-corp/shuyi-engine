# ADR-0329: A picture's smaller sizes, box filtered, held in the pack and picked by the draw rectangle

- **Status:** Accepted
- **Date:** 2027-01-01
- **Related tickets:** 3851 (this); 3072 (the window icon's downscale); 3236 (the smooth tier, still a research)
- **Extends:** ADR-0057 (a `sizes` section of a picture's settings); ADR-0023 (a pack may hold files made from a source, which its check knows)
- **Governs:** `crates/assets/src/image/sizes.rs`, `crates/assets/src/pack/bake.rs`, `crates/app/src/image_textures.rs`, `crates/ui/src/frame/raster.rs`

## Context

The engine draws nearest-neighbour, so a picture drawn at half its size
drops every other pixel. A game that shows one icon at 64, 32 and 16
pixels needs each size to keep the shape. The window icon already has an
integer box filter (ADR-0061). A pack's check refuses a file its sources
lack.

## Decision

- A picture's settings list its smaller sizes, `(sizes: (px: [32, 16]))`,
  each the longer side, under the picture's own. `ImageTable` reads them
  (`ImageTable::sizes`). The box filter moves to
  `image::sizes::downscale`, and the window icon calls it.
- A sprite whose `src` is its whole picture is drawn from the smallest
  listed size not under the longer side of its `dest`, in the pixels of
  the buffer it is added to, else from the picture (`Sprite::at_size`).
  The window and the raster both call it, so no scale or zoom changes the
  pick.
- `Bake::bake` adds each made size at `<picture>@<size>`, raw RGBA after a
  magic, the source file's hash and the size. `Bake::check` makes them
  again from the sources and compares. A run reads a packed size only if
  its hash is that of the picture's bytes, else makes it on its first
  draw.

## Consequences

- An icon keeps its shape at small sizes, with the same bytes on every
  platform and no new dependency.
- A picture that lists sizes is decoded when it is baked, and adds raw
  pixels to the pack. A game that lists none pays nothing.
- A sheet's cell, a nine-slice's part and a drawing by the one-bit
  renderer are drawn from the picture itself.
- Under `--watch`, a saved settings file takes effect at the next start.

## Alternatives considered

- **Filtering on the GPU** (mipmaps, bilinear): the window and `frame-png`
  would differ, and it leaves the pixel tier (3236).
- **Making sizes only at run time:** no pack format, but each run pays the
  decode and the filter on a first draw, and the ticket asks for a bake.
- **Picking by physical pixels:** a picture would change with the window's
  size, and `frame-png` would not match it.
- **Mapping a sheet's cell into a smaller sheet:** a cell whose edges
  don't divide would take its neighbour's pixels.
