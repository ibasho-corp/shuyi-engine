---
id: "3237"
title: "Screen effect passes (CRT, bloom, palette remap, vignette) are an asset that draws on today's backend, with CPU references in the raster"
type: feature
milestone: "Engine: 2D effects"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3237 — Screen effect passes on today's backend

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): 2328, which waits for this ticket, is in this release for its demo, after the new renderer (3325 to 3333). If macroquad is gone (3333) when this starts, write the passes on `shuyi-gpu` only, in WGSL, against the same CPU reference; 2326 then has nothing left to port, and the PR that closes this ticket says so there.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): visual effects moves to tier 2, the work that brings Shuyi to parity with the other engines.

## Context

The blind-spot audit of 2026-11-23 found that a 2D game gets no screen
effect before the renderer that replaces macroquad's (`shuyi-gpu`, 3325;
the window on it, 3326, is parked). Godot, Defold, GameMaker, LÖVE and
macroquad itself give a game shaders and render targets from the start. A
CRT look and a day-to-night palette remap are among the first things a 2D
developer reaches for.

Shaders on today's backend are already in use: 2337 (done) put its blend
materials on macroquad with `macroquad::material::load_material`, a safe
function, and 4127 (done) its masks (`crates/app/src/render/masks.rs`).
macroquad 0.4.16 (the version in `Cargo.lock`) also has a safe
`Material::set_uniform_array`. `shuyi-app` denies `unsafe_code`; none of
these needs it.

So this ticket lands the effects on macroquad:

- the data contract: an `EffectChain` asset and the frame field that names
  one;
- the CPU references in the raster (ADR-0052: the raster is the
  reference picture), so `frame-png` shows the effect without a GPU;
- a first GPU implementation in `shuyi-app` on macroquad, compared with
  the raster in CI as 2337's blends are.

2326 then ports the same passes to `shuyi-gpu` against the same raster.

Graphics are a skin (ADR-0002 §4, `AGENTS.md` rule 9). Effects are look
data a skin sets on the frame. No scene, view, simulation or record holds
them, and tests of what happened never read them.

**What the renderer draws into today** (read 2026-12-22). A frame at a
whole scale is drawn straight into the window. One at a fraction is drawn
into a texture first and stretched (`Stretch::draw`), a half-size
backdrop's scene and the masks have targets too, and all of them are in
`crates/app/src/render/target.rs`. That module's test,
`only_this_module_names_a_render_target`, fails any other file that names
one. Why (3291, done): macroquad blends alpha as it blends colour, so a
half-transparent item leaves the target's alpha under 1, and the target
drawn blended comes out dark there (424 pixels of the render card, the
worst by 56 a channel, in 3291's notes). `Stretch::show` therefore draws a
target with `opaque_material`: alpha 1, no blending.

Checked on 2026-12-22: no type named `EffectChain` or `EffectsRef` exists
in `crates/`.

Amended 2026-12-22 (audit): the palette swap moves to a small ticket of
its own on the renderer's recoloured copies (step 1), and the passes go
through `render/target.rs`, drawn opaque.

## Nick input

None. Nick kept it at tier 2 (Nick, 2026-12-01, `docs/decisions.md`, *what 1.0 is for*): effects come on today's renderer, after the first release.

## Open questions

- Q1 [technical] At what size do the passes before `Crt` run: the frame's logical size, or its `draw_scale`? | default: the `draw_scale`, with a pass's distances in console pixels times the scale, in the raster too: a half-step nine-slice (`Sprite::on_screen`) and a half-size backdrop are laid out in screen pixels, and a frame drawn at the logical size and scaled up would lose them | open

## Scope

**In:**
- **`EffectChain`**, an asset kind in `shuyi-assets`
  (`crates/assets/src/effects.rs`), read from RON (`effects.ron` in a
  skin) through the format registry (ADR-0007, ADR-0019):
  - `Crt { scanlines: u8, curvature: u8, mask: Aperture | Slot | None }`;
  - `Bloom { threshold: u8, strength: u8, radius: u8 }`;
  - `Remap { to: palette id }`: each colour of the frame's palette
    becomes the same-named colour of another palette (day to night), at
    most 64 colours (checked at load, naming the file and line);
  - `Vignette { strength: u8 }`;
  - each pass has two flags: `optional` (a painter that can't run it
    drops it) and `flashing` (dropped when `Settings::flashing` is off).
  - `EffectChain` and the pass enum are `#[non_exhaustive]` with
    constructors (ADR-0039): 2327 adds a `Custom` pass later.
- **The frame** (`crates/ui/src/frame/glyph_buffer.rs`): `GlyphBuffer`
  gains `effects: Option<EffectsRef>` (a chain id and one `amount: u8`
  per pass, so a skin fades a pass in and out), with `set_effects` and
  `effects`. Its fields are private, so this is additive.
- **Snapshots** (`crates/ui/src/frame/snapshot.rs`): one line
  `effects <chain id> <amount> <amount> …` after the backdrop line when
  the frame has a chain, so no existing snapshot changes. The module doc
  (the format's spec) lists it, and reserves the words
  ` (not drawn on cpu)` for a pass or material without a CPU reference,
  which 2327's game shaders will use. Every pass here has one.
- **The CPU references** in `shuyi_ui::frame::raster` (2332), integers
  only, `no_std`:
  - after the frame is painted, the chain runs in order on the image, at
    the size Q1 settles: `Remap` (exact colour match), `Bloom` (a
    threshold, a box blur of `radius` pixels in integers, added at
    `strength`), `Vignette` (a darkening by squared distance from the
    centre, in integers); each pass at `amount` 0 leaves the image as
    it was, and at 255 is the full pass;
  - `Crt` runs last, at the window's size, in the window path only; the
    raster draws it as the scanlines alone (every other row darkened by
    `scanlines`), and its doc says so.
- **`shuyi-app`**, on macroquad:
  - the chain's two targets (ping-pong) and every draw of one live in
    `crates/app/src/render/target.rs`. `render.rs` hands the chain over
    and never names a render target;
  - every pass material writes alpha 1 with blending off, as
    `opaque_material` does, so the see-through items' alpha in the target
    never darkens the picture again;
  - with a chain, the frame is drawn into a target also at a whole scale,
    then each pass is a full-screen quad drawn from one target into the
    other, with a GLSL 100 material per pass made the first time it is
    needed, as `masks.rs` makes its own (logged once if the driver
    refuses it, and the pass skipped; never a panic). The last target is
    shown by today's placement: nearest at a whole scale, linear where
    `Stretch::draw` stretches a fraction. `Crt` is that last draw, at the
    window's size;
  - `Remap` sends its colour pairs with `set_uniform_array`; the loop in
    GLSL 100 runs to a constant bound of 64 and stops at the count;
  - with no chain the frame draws exactly as today, with no more targets.
- **Other painters**: the one-bit renderer and the Playdate painter ignore
  `effects`. **Either order with 3017:** if 3017 is done, add `shaders` to
  its `Capabilities` and `screen_passes` to its `Needs`, as its clause
  with this ticket describes them; if not, nothing to do (3017 adds them).
- **Player settings**: `Settings::screen_effects: bool` (on by default)
  in `crates/ui/src/settings.rs`, saved, with an option row. With it
  off, only `Remap` runs (it can carry meaning, such as night). A pass
  marked `flashing` is dropped when `Settings::flashing` is off.
- **Hot reload**: `effects.ron` reloads through 2220's `Hot` values, as
  other assets do; a broken file keeps the last good one, with the error
  shown as 2220 shows it.
- **CI**: a capture plan per pass (2018's capture mode,
  `shuyi_platform::capture`), compared with the raster by
  `raster::compare` within a `Tolerance` the worker picks on the test
  frames and writes why, in the `render` and `web-render` jobs. The render
  card gets a chain at amount 0, captured at a whole scale and at a
  fraction (`crates/app/examples/render_card.rs`), which must equal the
  card without one.
- **`hello-grid`** (`examples/hello-grid`) gets a CRT chain, turned on
  and off by the `screen_effects` row.
- **Docs**: `docs/platform-backends.md`'s *`present`* says a backend
  runs a frame's `effects` to the raster's rules or drops the optional
  ones; the book's chapter on the frame and skins
  (`site/content/learn/book/frame-and-skins.md`) gets a short section
  with a chain, its code in `site/snippets/`.
- **For the game**: its frames don't change (no chain). The new field is
  additive.

**Out (do not do):**
- the palette swap and sprite materials: the ticket step 1 files;
- a game's own shaders (WGSL or GLSL), `Custom` passes, naga, and
  shader materials: 2327 plans them on the wgpu renderer, where a game
  writes WGSL once;
- these passes on `shuyi-gpu`: 2326, blocked by this ticket;
- render-graph nodes (2331 already plans moving the passes into nodes);
- 2D lights (2328) and normal maps;
- whole-frame flash, shake and transitions (2340 and 2339, done);
- smooth filtering or a smooth 2D tier (3236);
- the frame's colour space and blending space (3227): passes work on
  the frame's sRGB bytes, as 2337's blends do.

**Estimated size:** about 1,900 lines (code 950, tests 650, docs 300).

**Split:** past 1,000 lines, split off steps 7–9 (the macroquad passes in
`shuyi-app`, the capture plans and `hello-grid`) into a new ticket blocked
by this one, and add it to the `blocked_by` of 2326, 2328, 4139 and 4140,
which build on what it ships. This PR then ships the asset, the frame
field, the snapshot line, the raster references and the setting.

## Implementation steps

1. **File the swap ticket.** Write it with the `write-ticket` skill from
   *The swap ticket* below, tier 2, with no blocker. Point the clause of
   2327 with this ticket, 3017's `materials` need and 4152's Q6 and its
   lines on this ticket at it. Then delete that section here. Either of
   the two may be worked first.
2. Read ADR-0002 §4, ADR-0007, ADR-0019, ADR-0039, ADR-0052, ADR-0140;
   `glyph_buffer.rs`, `snapshot.rs`, `raster.rs` and `raster/card.rs`,
   `settings.rs`, `crates/assets/src/cinematic.rs` (a RON kind to copy),
   `crates/app/src/render.rs`, `render/target.rs` and `render/masks.rs`,
   and macroquad 0.4.16's `src/material.rs`. Settle Q1.
3. Write `crates/assets/src/effects.rs`: `EffectChain`, its RON format
   and checks with file and line; register the kind; add the golden row
   `effects: ron` (`shuyi_assets::golden`) and the random-bytes test.
4. Add `EffectsRef`, `set_effects` and the snapshot line, with their
   tests.
5. Write the CPU references in `raster`, with unit and property tests.
6. Add `Settings::screen_effects`, its saved form and its row, and the
   `flashing` and `screen_effects` drop rules (pure functions the tests
   call).
7. In `render/target.rs`, add the chain's targets, its draws and the pass
   materials, with pure functions for the uniform packing and the chain's
   order after the drop rules.
8. Add the capture plans and the card's chain at amount 0, and run them in
   `render` and `web-render`.
9. Give `hello-grid` its chain, and add hot reload of the file.
10. Write the docs and run the gates.

## Acceptance criteria

- [ ] No existing snapshot changes: no `.snap` file and no snapshot
      string in a test is edited.
- [ ] Each pass has a committed `frame-png` picture of its test frame,
      with hand-worked pixel values in its unit test.
- [ ] A pass at amount 0 leaves the frame's pixels unchanged (a
      property test in the raster).
- [ ] In the window, the render card (half-transparent sprites and masks)
      with a chain of every pass at amount 0 equals the card with no
      chain, at a whole scale and at a fraction, and so does the half card
      (a half-size backdrop) at a whole scale, in the `render` and
      `web-render` jobs.
- [ ] The desktop and web builds draw each test frame within the plan's
      tolerance of the raster, in the `render` and `web-render` jobs.
- [ ] `only_this_module_names_a_render_target` passes unchanged.
- [ ] A frame with no chain draws in `shuyi-app` with the targets it uses
      today and no other (a unit test of the pure choice).
- [ ] With `Settings::flashing` off, a `flashing` pass never runs; with
      `screen_effects` off, only `Remap` runs (tests).
- [ ] A chain with 65 remap colours fails at load with file and line.
- [ ] Random bytes never panic the format; the golden row passes on
      wasm32 in the `determinism` job.
- [ ] `shuyi-ui` still builds for `thumbv7em-none-eabihf`.
- [ ] The swap ticket is in `tickets/open/`, and 2327, 3017 and 4152 name
      it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the format's checks; each CPU pass on small images at amounts
  0, 128 and 255; the snapshot line, absent without a chain; the drop
  rules; the uniform packing; the `screen_effects` saved form.
- Property: a pass at amount 0 is the identity; `Remap` to the same
  palette is the identity; random bytes into the format.
- Snapshot / integration: each test frame through `frame-png`; the
  desktop and web windows against the raster through the capture plans.

## The swap ticket

Not this ticket's work: the text step 1 files. Its outcome: a sprite is
drawn with some of its colours swapped for others (team colours, a
recoloured enemy), in every painter that draws pictures.

**Why it is apart.** It needs no shader. The renderer already recolours a
picture on the CPU once and keeps the copy: `Recolour` and `recoloured()`
in `crates/app/src/render.rs`, for `Paint::Dimmed` and `Paint::Shaded`. A
fixed list of colour pairs is the same case, and a copy works with every
blend and mask, where `material_for` (`render/masks.rs`) gives a sprite
one material by its blend and masking, so a swap shader would need a
variant of each.

**Scope:**
- **`MaterialSet`**, an asset kind in `shuyi-assets` (`materials.ron` in a
  skin): named materials, of one kind for now, `PaletteSwap { from:
  [colour names], to: [colour names] }` (equal lengths, at most 16 pairs,
  names checked against the skin's palette at load). `#[non_exhaustive]`:
  2327's shader materials join it. Its golden row `materials: ron` and
  random-bytes test.
- **`Sprite::material: Option<MaterialRef>`** (a material id), `None` from
  `Sprite::new`, with a `#[must_use] pub const fn with_material`.
  Additive: `Sprite` is `#[non_exhaustive]`.
- **The snapshot** word ` material=<id>` on a sprite's line, after
  ` blend=`, only when it has one.
- **The raster:** a texel whose colour equals a `from` colour becomes the
  paired `to` colour, before the paint, the tint and the blend.
- **`shuyi-app`:** a recoloured copy per image, swap and the sprite's own
  recolour, so a dimmed swapped sprite is right. The copies of a swap are
  dropped when `materials.ron` reloads and when the colour theme changes
  (a swap names palette colours), and an image's when its file is saved,
  as `Renderer::remake` does today. The cost is one texture for each
  (image, swap, recolour) drawn: say so in the docs.
- **3228** (open) caps the recoloured copies and moves `Paint::Shaded` to
  a shader. Write an either-order clause on both sides: with 3228, a
  swapped `Shaded` sprite is its swapped copy drawn through the light
  material, and the copies are in its capped cache; without it, the light
  is part of the copy's key.
- The one-bit renderer and the Playdate painter draw a swapped sprite as
  `Paint::Image`; the docs say so.
- Hot reload of `materials.ron` (2220), one swapped sprite in
  `hello-grid`, a capture of a swapped sprite in the `render` and
  `web-render` jobs, and the book's section.
- **Out:** a swap on a sprite atlas's sprite or any painted picture
  (`PaintedSprite` has no material; 4152 asks for one); materials with a
  shader (2327).

**Criteria:** hand-worked pixels of a swapped sprite, before tint and
blend; a swapped sprite that is dimmed, added, multiplied, or inside a
mask, equal to the raster in the window; a swap with unequal lists, an
unknown colour name or 17 pairs fails at load with file and line; `from ==
to` is the identity; no existing snapshot changes; after a theme change
and after a reload the window shows the new colours.

**Size:** about 600 lines, estimated (code 250, tests 250, docs 100).

## Completion notes

*(Filled in by the session that completes the ticket.)*
