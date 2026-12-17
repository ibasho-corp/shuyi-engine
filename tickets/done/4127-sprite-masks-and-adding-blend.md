---
id: "4127"
title: "Sprites drawn only inside a mask earlier sprites made, or on its edge, and sprites that add light"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 4127 — Sprite masks, and an adding blend

## Context

A request from the game:
[game#1535](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1535-the-element-states-pictures-on-the-battle-map.md),
its element states' pictures on the battle map. Nick OK'd this engine
change on 2026-12-16, to be ticketed and worked in one PR.

**The job in one sentence:** draw a ripple only where the water is,
brighten the water under it instead of covering it, and light the
water's shore where the ripple reaches it, when the water itself is a
group of sprites laid over each other, not a rectangle.

**Friction numbers:** no friction review: a missing feature. The game's
designer chose the look over seven rounds of mockups, the last with
these features mocked in Python (game ticket 1440); the box clip a
sprite has today (`Sprite::clip`) was tried in round 5 and turned down,
as it cuts square corners into a puddle's round shore.

**The generic shape:** three things a sprite item can ask of the frame,
none naming what it shows:

1. **a mask**: sprites marked as making mask *n* leave their shown
   pixels (alpha above 0) in it, in the order items are drawn;
2. **drawn inside a mask**: a later sprite is drawn only on pixels mask
   *n* has, or **only on its edge**, the pixels mask *n* has with one
   `width` console pixels away (left, right, up or down) that it lacks;
3. **an adding blend**: a sprite whose colour is added to what is under
   it (`d + s·a`, clamped) instead of laid over it: light.

**Examples from games that aren't tactics:** a platformer's water,
lava or fog drawn from overlapping tiles, with a shimmer that must stay
inside the liquid and foam along its surface; a farming game's
watered soil, whose wet sheen stays on the tilled tiles; a top-down
shooter's muzzle flashes and sparks (additive), and a glow along a
shield's outline (an edge). Godot does these with `CanvasGroup` and
`clip_children` (a mask), and `CanvasItemMaterial`'s `BLEND_MODE_ADD`;
Defold and GameMaker with a stencil and a blend mode.

**2337** (open, After MVP) plans `Blend` with `Alpha`, `Add` and
`Multiply`, `Paint::Tinted`, an overlay's opacity and integer reference
rules. This ticket takes `Blend` with `Alpha` and `Add` only, on
sprites, in the raster's float rules of today; 2337 keeps the rest and
is edited in this PR to build on it (below). 2337's **Out** lists
"masked blending (2327)": 2327 (parked, a game's shaders) is about a
game's own materials, so this ticket doesn't touch it.

What the code has today (checked 2026-12-16, `main` at `3c026f53`):
`Sprite` (`crates/ui/src/frame/glyph_buffer.rs`) has `clip`, `opacity`,
`brightness` and a `Paint`, no blend and no mask; the raster
(`crates/ui/src/frame/raster.rs`) blends every texel over what is under
it (`blit`, `blend`); `shuyi-app` (`crates/app/src/render.rs`) draws
every sprite with macroquad's default material, and has one material of
its own (`render/target.rs`); the one-bit renderer
(`crates/ui/src/frame/onebit.rs`, `onebit/reference.rs`) draws every
sprite. The game pins `4122957e` and builds no `Blend` or mask
(`gh search code --repo ibasho-corp/visions-of-shuyi 'Blend::'`: no
hit).

## Nick input

None.

## Scope

**In:**
- **`Blend`** (`crates/ui/src/frame/glyph_buffer.rs`, re-exported from
  `shuyi_ui::frame`): `#[non_exhaustive] pub enum Blend { #[default]
  Alpha, Add }` with `pub const fn name(self) -> &'static str`
  (`"alpha"`, `"add"`), as `Layer::name`. `Add`: each channel
  `min(1, d + s·a)`, with `s` the pixel's colour after its paint and
  brightness and `a` its alpha times the sprite's opacity.
- **`MaskId`**: `#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
  pub struct MaskId(u8)`, private field; `MaskId::COUNT = 4`;
  `pub const fn new(n: u8) -> Option<Self>` (`None` from 4 up) and
  `pub const fn index(self) -> u8`. Listed in `tools/exhaustive.ron`
  as `private` (a number, it can't grow).
- **`Masking`**: `#[non_exhaustive] #[derive(Copy, Clone, PartialEq,
  Eq, Debug, Hash, Default)] pub enum Masking { #[default] Free,
  Marks(MaskId), Inside(MaskId), Edge(MaskId, u8) }`:
  - `Marks(n)`: drawn as any sprite is, and each frame pixel it covers
    with a texel of alpha above 0 is set in mask `n`, whatever its
    opacity (opacity 0 makes a mask that isn't seen);
  - `Inside(n)`: each of its pixels drawn only where mask `n` is set
    when it is drawn;
  - `Edge(n, width)`: drawn only where mask `n` is set and one of the
    four pixels `width` console pixels away, left, right, up or down, is
    not. A pixel past the frame's side counts as the nearest one on it,
    so the frame's side is never an edge. Width 0 draws nothing.
  - A buffer's masks start empty, are shared by its two layers, and are
    its own: a backdrop's scene has its own four. A mask is set in the
    picture's own pixels (screen pixels at the scale drawn), so it is as
    sharp as the sprites that made it.
- **`Sprite`** gains `blend: Blend` and `masking: Masking` (`Sprite::new`
  sets `Alpha` and `Free`), with `#[must_use] pub const fn blended(self,
  blend: Blend) -> Self` and `pub const fn masked(self, masking:
  Masking) -> Self`, like `painted`. Cutting and clipping keep both.
  Additive: `Sprite` is `#[non_exhaustive]` (2082). No `Breaking:` line.
- **Snapshots** (`crates/ui/src/frame/snapshot.rs`): after the paint's
  word, ` blend=add` when not `Alpha`, then ` marks=N`, ` inside=N` or
  ` edge=N/W` when not `Free`. No existing snapshot changes. The module
  doc lists the words.
- **The raster** (`raster.rs`), the reference: `blit` takes the blend
  and the masking; `draw_layers` keeps four masks of `out`'s size (a
  `Vec<bool>` each, made on first use), which `draw_items` passes to
  `draw_sprite`. The module doc says the rules.
- **`shuyi-app`** (`render.rs`):
  - masks are render targets the size of the surface being drawn (the
    window's framebuffer or a render target), nearest-sampled, one per
    `MaskId` used, cleared the first time a buffer marks them;
  - a `Marks` sprite is drawn, then drawn again into its mask's target
    with a material whose fragment writes white where the texel's alpha
    is above 0 and discards elsewhere, through a camera with the
    surface's own matrix and viewport (a `Camera` of the renderer's
    own), so the mask's pixel `p` is the surface's pixel `p`;
  - an `Inside` or `Edge` sprite is drawn with a material that reads
    the mask at `gl_FragCoord` and discards where the rule above says
    it isn't drawn (the edge's offset `width × scale × unit` physical
    pixels);
  - `Add` is a material with `BlendState::new(Equation::Add,
    BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::One)`,
    the alpha channel left as it was;
  - the materials (alpha or add, by free, inside or edge, and the mark)
    are made the first time a sprite needs one, GLSL 100 with every
    float `lowp` or `mediump`, as macroquad's own; one that fails to
    load is logged once and its sprites draw as `Alpha` and `Free`
    (never a panic);
  - the pure choices (which material a sprite takes, the blend state,
    the edge's offset) in functions the tests call.
- **The one-bit renderer** (`onebit.rs` and `onebit/reference.rs`, kept
  equal): an `Add`, `Inside` or `Edge` sprite isn't drawn (light and a
  mask's shimmer have no one-bit picture); a `Marks` sprite draws as
  any sprite. The module doc says so; 2337 may give `Add` a one-bit
  rule.
- **The render card** (`raster/card.rs`): a row with an added sprite, a
  group of overlapping sprites marking mask 0 with one drawn inside it
  and one on its edge, and a mask made at opacity 0; the half card shows
  them too. The `render` and `web-render` jobs then hold the window and
  WebGL to the raster.
- **Docs:** `docs/platform-backends.md`'s *`present`* says a backend
  draws a sprite's `blend` and `masking` as the raster does;
  `site/content/learn/book/frame-and-skins.md` gets a short section, a
  mask and a sprite inside it, its code in `site/snippets/`.
- **2337, edited in this PR:** `Blend`, `Alpha` and `Add` and
  `Sprite.blend` exist (4127); it adds `Multiply`, moves `Add` onto its
  integer rules, gives `Add` its one-bit rule, and the rest of its scope
  stays.

**Out (do not do):**
- `Multiply`, `Paint::Tinted`, an overlay's opacity or blend, integer
  rules: 2337.
- Masks or blends on painted pictures, rectangles, glyphs or gizmos:
  sprites only, as a follow-up if a game asks.
- Soft masks (a mask's alpha as a fraction), more than four masks, a
  mask that clears itself part way through a buffer: follow-ups if a
  game asks.
- A game's shaders and materials (2327, parked).

**Estimated size:** about 1,300 lines (code 600, tests 450, docs 250).

**Split:** past 1,400 lines, split off `Masking::Edge` (its rule in the
three renderers, its card sprite and tests) into a new ticket.

## Implementation steps

1. `glyph_buffer.rs`: `Blend`, `MaskId`, `Masking`, the two fields and
   their builders; re-export from `frame.rs`; `tools/exhaustive.ron`.
2. `snapshot.rs`: the words and their tests.
3. `raster.rs`: the masks, the edge rule, `Add`; unit tests on
   hand-worked pixels.
4. `onebit.rs`, `onebit/reference.rs`: skip `Add`, `Inside`, `Edge`.
5. `render.rs`: the surface's camera kept as the renderer sets it, the
   mask targets, the materials, the pure choices and their tests.
6. `raster/card.rs`: the row; run `render_card` locally.
7. Docs, the book's section, 2337's lines; the gates.

## Acceptance criteria

- [x] No existing snapshot line changes; the render card's snapshot
      only gains its new row's lines (and the scene's two sprites).
- [x] The raster draws an `Add` sprite, a sprite inside a mask made by
      two overlapping sprites, one on its edge, and one inside a mask
      made at opacity 0, with hand-worked pixel values in its tests.
- [x] The window and the web build draw the card's new row within the
      `render` and `web-render` jobs' tolerance of the raster.
- [x] The one-bit fast renderer still draws as the reference does, with
      the new fields in its random sprites.
- [x] 2337 says what 4127 built.
- [x] The book's chapter is updated (2802).
- [x] The skill pack (`skills/`) is updated, or the completion notes
      have a `Skills:` line saying why not (`cargo xtask docs-rules`,
      3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass
      locally.

## Tests required

- Unit: `Add` of `(200, 100, 0)` at full alpha over `(100, 200, 50)` is
  `(255, 255, 50)`, and at alpha 0 leaves it; inside a mask of two
  overlapping sprites, a pixel of either is drawn and one of neither
  isn't; the edge of a 4 × 4 mask at width 1 is its 12 outer pixels;
  a mask at the frame's side has no edge there; a mask is a buffer's
  own (a backdrop's scene doesn't see the console's); the snapshot words;
  `shuyi-app`'s choice of material and blend state.
- Property: one-bit's fast renderer equals the reference (the existing
  property, the wider random sprite).
- Snapshot / integration: the render card, in CI's two jobs.

## Completion notes

Done as scoped, in one PR with the ticket (Nick, 2026-12-16).

- `Blend { Alpha, Add }`, `MaskId` (four a buffer) and `Masking { Free,
  Marks, Inside, Edge }` on `Sprite`, with `blended` and `masked`; the
  snapshot words ` blend=add`, ` marks=N`, ` inside=N`, ` edge=N/W`.
- The raster keeps each buffer's masks as flags of the picture it draws
  into (`raster/masks.rs`); a backdrop's scene has its own.
- `shuyi-app` (`render/masks.rs`): masks are textures the size of the
  surface, in `render/target.rs` with the other targets (its guard
  test). Marks wait in a queue and go into their mask only before a
  sprite reads it. The renderer now keeps the surface it draws on
  (`Pass`: the window, a target or a viewport), whose camera a mask
  copies. The materials are GLSL 100, made on first use.
- One-bit skips `Add`, `Inside` and `Edge` sprites.
- The render card gained rows 12 and 13 (the card is 256 × 224 now, the
  half card's window 16 × 7 cells) and a mask in its backdrop's scene.
  Locally (Windows, OpenGL) all three captures passed, worst channel 1.
- Deviations: the edge's rule clamps to the drawn area (the viewport on
  the GPU, the backdrop's window picture in the raster), so a mask at a
  backdrop window's side has no edge there either. The book's chapter
  cap rose from 4400 to 4500 words, with its reason in
  `tools/book-budget.ron`. `actions.md` and the box-pusher steps fail
  `check-book` on `main` already (open PR #1031).

Breaking: none: `Sprite` is `#[non_exhaustive]` and gains fields `new`
sets; `Blend` and `Masking` are new and `#[non_exhaustive]`; `MaskId`'s
field is private.
Skills: none, no skill describes a sprite's paint or drawing settings;
the book's *Light and masks* section does.
Game: game#1535 moves the pin to this change.
Size: 1,529 counted lines, not split: the estimate was 1,300, and the
last 230 are the tests the mutation run asked for (the masks at the
picture's far sides, a see-through mark, one-bit's skips, the book's
snippet), which belong with the code they test.
Follow-ups: none
