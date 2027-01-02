---
id: "3341"
title: The renderer counts draw calls, texture switches and uploads, and CI gates them on a stress scenario
type: infra
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3341 — The renderer counts draw calls, texture switches and uploads, and CI gates them on a stress scenario

## Context

Found by the blind-spot audit of 2026-11-23 (performance, "the painting
backend is outside every gate"). Checked against the code that day, and
again on 2026-12-22.

What is measured today, and what isn't:

- ADR-0008 §6 gates performance on numbers that come out the same on
  every run: instructions per frame, the heap's peak and the package's
  size. `shuyi bench` (ADR-0081) plays scenarios headless on the
  Harness, whose `present` only keeps the frame. So no gate ever sees
  what `shuyi-app` asks the GPU to do.
- CI's `render` job (`.github/workflows/ci.yml`, the `render:` job)
  runs the capture mode (ADR-0052) under Xvfb and Mesa's software GL. It
  compares pixels with the raster and nothing else.
- The renderer draws every quad through macroquad's `draw_rectangle` and
  `draw_texture_ex`, from three files. `crates/app/src/render.rs` has the
  clear and veil rectangles (`draw_frame`), the fills and glyphs
  (`draw_layers`), the items (`draw_items`, `draw_rect`, `draw_sprite`,
  `draw_painted`) and the textures it makes (`upload_rgba`,
  `update_from_bytes`). `render/masks.rs` draws each mark again into its
  mask's texture (`Masks::flush`). `render/target.rs` shows a frame drawn
  at a fraction of a pixel (`Stretch::draw`, `show`). Nothing counts any
  of it, and since a new draw may be added anywhere, a count written by
  hand beside each draw would miss the next one.
- A grep of the tickets, the ADRs and the crates for "draw call",
  "texture switch" and "batch" finds only parked work (2361, 3034) and
  ADR-0078. 2718 (parked) is the only stress scenario, and it is an RTS
  simulation gated on instructions per step, not on drawing.

How macroquad 0.4.16 batches (`src/quad_gl.rs`, `QuadGl::geometry`): a
quad joins the last draw call unless the texture, the clip, the
viewport, the camera's matrix or the pipeline differ, or the call would
pass `draw_call_vertex_capacity` (10,000) or `draw_call_index_capacity`
(5,000). Its `break_batching` flag also starts a call: changing the
material sets it, and so does setting a uniform, whatever its value. A
camera change draws all that waits first (`set_camera`). `shuyi-app` sets neither, so the defaults hold (`src/lib.rs`,
`Conf`). A quad is 4 vertices and 6 indices, so one call holds at most
833 quads, whatever the textures. macroquad's own `telemetry::drawcalls`
can't be used: `track_drawcall` makes a 128 × 128 render texture for
every call it records.

The research of 3034 (done in PR 532, `docs/research/3034-replacing-macroquad.md`)
counted one game's frames once, by hand, with a present hook: the
busiest frame was 3,551 quads (14,204 vertices), and at most 58 texture
switches a frame with one texture per image. Its "draw calls" column
counted texture switches only. By the capacity rule above, 3,551 quads
are at least 5 draw calls even on one atlas page. That measurement is
not repeatable and gates nothing.

Why it matters now: sprite atlases (2222, done), the wgpu renderer the
research plans, particles (2103, parked) and animated lights (3228) each
change these numbers. Without a counted, gated number a drop in batching
after a change goes unseen, and none of them can show it helped. 2222's
atlas page is drawn as a painted picture and has no number yet: by the
capacity rule, 2,000 sprites of 16 images drawn in turn are 2,000 draw
calls without an atlas and 3 from one page (833 + 833 + 334).

Amended 2026-12-22 (audit): every draw goes through one file that counts, held by a test, and the stress example gains atlas, masked and stretched frames.

## Nick input

None.

## Scope

**In:**
- One file of `shuyi-app` that every quad and every texture upload the
  `Renderer` makes goes through, and that counts them. It models
  macroquad's batching rule above, pinned to macroquad 0.4.16. A test
  fails when another file of the renderer calls macroquad's drawing
  functions itself.
- `DrawCounts` and `DrawBudget` in `shuyi_platform::capture`: plain
  data, backend-neutral, so another backend can fill the same counts.
  Both are new public types that may grow: `#[non_exhaustive]`, with a
  constructor (ADR-0039).
- `Renderer::counts(&self) -> DrawCounts`, the last frame's: an
  additive public method.
- The capture report (`capture.txt` and each capture's logged line)
  gives each captured frame's counts, and the run's peaks and totals.
- A stress example, `crates/app/examples/render_stress.rs`, with frames
  built in code (no file of any game), each compared with the raster and
  each count checked against numbers worked out by hand.
- The `render` job runs it.
- An optional `draws` budget in a capture plan, and Hello, Grid's plan
  with one.
- An ADR (the `write-adr` skill) extending ADR-0052 and ADR-0008 §6.

**Out (do not do):**
- Wall-clock frame times on devices, and any gate on a wall time
  (3340). This ticket gates counts only; it times the stress example
  only as the clause with 3340 says.
- Culling and chunked maps (3343, parked).
- Counts in the debug view, in `run --perf`'s trace, or in
  `shuyi bench` (headless: no renderer runs there).
- Draw budgets in the target profiles' `budgets`: the counts depend on
  the scene, not the target, so a budget belongs to a scenario.
- The `web-render` job: the counter is the same code in the web build,
  but this ticket runs the stress example natively only.
- Counting in any other backend, and what `crates/app/src/backend.rs`
  draws outside the `Renderer`: the loading card, the errors and the
  reload errors.
- Changing how anything is drawn. The counts describe today's renderer.

**From 4628 (done):** no frame has the clear rectangle: take it out of each
count worked out here, and add one quad for each black bar around the
console (none at a fraction of a pixel).

**Either order with 3228:** if 3228 is done, the `lights` frame of the
stress example draws its images through 3228's light material: its
uploads are 0 once the plain images are up, and the counter counts the
material's pipeline as a reason a draw call starts; it also adds a frame
of 600 sprites of one image in 600 different lights, expected at one draw
call besides the clear rectangle's, since a light is vertex data and no
uniform. If not, the frame records today's recoloured copies (128
uploads, below), its budget says so in a comment, and 3228's PR lowers it
and adds that frame.

**From 4166 (done):** build the counter on its constants,
`DRAW_CALL_VERTICES` and `DRAW_CALL_INDICES` in
`crates/app/src/window.rs` (a call is full at 6,138 indices or 4,092
vertices, so 1,023 quads are one call and the 1,024th starts another).
`atlas` is 3 draw calls (the clear rectangle, then 1,023 and 977);
`text` stays at 5.

**From 4185 (done):** a run of sprites of one image, blend and mask is one
draw call, up to the 1,023 quads a call holds. So add an `added` frame
(1,000 added sprites of one image: 2 draw calls with the clear rectangle),
and the `masked` frame draws 1,000 sprites inside its mask. A masked
material's uniforms are set only when one changes
(`crates/app/src/render/masks.rs`, `Told`): count only that as a reason a
call starts.

**Either order with 4165:** if 4165 is done, add a `fills` frame: every
cell filled, each row in 4 colours, so 40 × 4 rectangles and the clear
one. If not, nothing to do (4165 adds it and lowers Hello, Grid's
budget).

**From 4620 (done):** a painted picture's upload may be only the rectangle
written since the last (`update_part` in `draw_painted`), so `upload_bytes`
counts the bytes handed to the upload, not width × height × 4. The
`painted` frame writes through `pixels_mut`, so it stays a whole upload.

**From 4626 (done):** an item joins an earlier batch of its texture and
blend when nothing drawn between them overlaps it
(`crates/app/src/render/order.rs`, ADR-0301). So add a `grid` frame (48
entries side by side, each a back, a picture, a name and a count from four
textures, painted entry by entry: 4 draw calls), lay the sprites of
`interleaved` so that each overlaps the one before it, which keeps its
count, work out the other frames' counts with the plan in mind, and set
Hello, Grid's budget from the counts of that day.

**Either order with 3340:** if 3340 is done, time the stress example
too. It is an example, not a game, so `cargo shuyi bench --wall` can't
play it: build it in the release profile and record each frame's
interval and busy time as 3340's measure mode does, summed up with
`shuyi_ui::perf::spread`. Write the frame interval's and the busy
time's p99 for each frame kind on `docs/targets/desktop.md`, beside the
counts, with the machine. They are recorded, never a gate, and native
only (the web is Out). If not, nothing to do (3340 measures the stress
example among its scenarios).

**Estimated size:** about 1,500 lines (code 700, tests 550, docs 250;
estimated).

**Split:** past 900 lines, split off steps 7–8 (the plan's `draws`
field and Hello, Grid's budget) into a new ticket.

## Implementation steps

1. **`DrawCounts`** in `crates/platform/src/capture.rs`, with
   `Default`, `Clone`, `PartialEq` and `Debug`: `quads`, `vertices`,
   `draw_calls`, `texture_switches` (draw calls started because the
   texture differs from the last one's; the first call of a frame isn't
   one), `uploads` (textures made or updated), `upload_bytes`, and
   `live_textures` (the renderer's own, at the frame's end). Its
   `Display` is one line: `quads 3201, draw calls 5, switches 1, ...`.
2. **`DrawBudget`**, every field an `Option`: `quads`, `draw_calls`,
   `texture_switches`, `uploads`, `upload_bytes`, `live_textures`.
   `DrawCounts::over(&self, &DrawBudget) -> Vec<String>` names each
   count past its budget, as `draw calls 2001 > 64`.
3. **The counter**, in `crates/app/src/render/draws.rs` (private): a
   `DrawCounter` with `quad(&mut self, key: BatchKey)`,
   `upload(&mut self, bytes: usize)` and `break_batch(&mut self)`.
   `BatchKey` holds the texture (`Option<miniquad::TextureId>` from
   `Texture2D::raw_miniquad_id`, `None` for a plain rectangle), whether a
   material is on, and a camera generation, which stands for the render
   pass, the viewport and the matrix. A quad starts a new draw call when
   its key differs from the last call's, after a `break_batch`, or when
   the last call has 4,994 indices or more (5,000 − 6), or 9,996 vertices
   or more: `QuadGl::geometry`'s rule. A doc comment names macroquad
   0.4.16 and `src/quad_gl.rs`, so a bump of macroquad re-checks it.
4. **One door.** `Draws`, in the same file, wraps the calls and counts:
   `draw_rectangle`, `draw_texture_ex`, `set_camera`,
   `set_default_camera` (each moves the camera generation),
   `gl_use_material`, `gl_use_default_material` and a material's
   `set_uniform` (each breaks the batch as macroquad does),
   `Texture2D::from_rgba8` and `update_from_bytes` (each an upload of
   `width × height × 4` bytes, one outside a frame counted into the next).
   `render.rs`, `render/masks.rs` and `render/target.rs` take a
   `&mut Draws` and call it. `Renderer::draw` resets the frame's counts
   first; `Renderer::counts` returns the last frame's. The counter is
   always on: a few additions a quad.
   **The guard:** a test that reads the sources, as `target.rs`'s
   `only_this_module_names_a_render_target` does, fails a file under
   `crates/app/src` but `render/draws.rs` and `backend.rs` that names one
   of those functions.
5. **The capture report.** `crates/app/src/capture.rs`'s `Report` adds
   the captured frame's `DrawCounts` to its line, and `capture.txt`
   ends with the run's peaks (quads, draw calls, switches, per frame),
   totals (uploads, upload bytes) and the live textures at the end.
6. **The stress example**, `crates/app/examples/render_stress.rs`
   (`--features capture`), built as `render_card.rs` is: its pictures
   are PNG files encoded in code, 16 images of 16 × 16 pixels, and its
   console is 80 × 40 cells with every cell in the clear colour (no
   fills drawn) unless the frame says. One `Renderer` draws the frames
   in this order, each a few frames and then captured and compared with
   the raster:
   - `sorted`: 2,000 sprites, 125 of each image, drawn image by image;
   - `interleaved`: the same 2,000 sprites, each image after a
     different one;
   - `atlas`: the sprites of `interleaved`, from one atlas page;
   - `text`: every cell a non-space, non-bold glyph, no sprites;
   - `stretched`: `text` again, shown at a fractional scale
     (`ScaleMode::Fit`);
   - `masked`: one sprite that marks a mask, then 1,000 of the same image
     drawn inside it;
   - `added`: 1,000 sprites of one image, added;
   - `lights`: the 16 images each drawn in 8 different `Paint::Shaded`
     lights, then the same frame again;
   - `painted`: one 64 × 64 painted picture whose revision moves every
     frame.

   The expected counts sit in the example as constants, each with its
   sum in a comment. It exits 1 when a count differs, as a failed
   capture does. Its budget is the expected count itself: any change in
   batching moves a number and fails, and the PR that changes the
   renderer changes the constant and says why.
7. **The plan's `draws` field.** The plan file
   (`crates/platform/src/capture.rs`, `struct File`) gains
   `#[serde(default)] draws: Option<DrawBudget>`; `Plan::draws()`
   returns it. The capture mode checks it at each capture: the frame's
   quads, draw calls and switches; the uploads and upload bytes so far
   in the run; the live textures. A count past it fails the capture
   (exit 1), and the line names the count.
8. **Hello, Grid's budget.** `examples/hello-grid/capture/frames.ron`
   gets a `draws` budget. The values and where they come from (the
   counts on the day, rounded up, and why that headroom) go in a comment
   beside it.
9. **CI.** In the `render` job, after the render card: build and run
   `render_stress` under Xvfb into `target/capture/stress`. Its
   `capture.txt` joins the summary step's loop already. The two Hello,
   Grid runs' count lines must be the same: `cmp` their `capture.txt`
   counts, as the pictures are compared.
10. **Docs.** The ADR: counts, not times; the model of macroquad's
    batching and why its telemetry isn't used; budgets per scenario,
    not per target. A section in `docs/targets/desktop.md` beside its
    bench table: what the render job counts and the stress example's
    numbers.

## Acceptance criteria

- [ ] The counter's unit tests reach each rule: 833 quads on one
      texture are one draw call and the 834th starts another; a
      texture change, a material change, a uniform set and a camera
      change each start one; a plain rectangle after a sprite starts one.
- [ ] The guard fails on a renderer file that calls `draw_texture_ex`
      itself (tried once by hand, in the completion notes), and passes on
      the tree.
- [ ] The stress example's counts equal these, worked out from the
      rule (each frame also counts the clear rectangle, 1 quad, with no
      texture):
  - `sorted`: quads 2,001, draw calls 17, switches 16;
  - `interleaved`: quads 2,001, draw calls 2,001, switches 2,000;
  - `atlas`: quads 2,001, draw calls 4 (the clear rectangle, then 833,
    833, 334), switches 1;
  - `text`: quads 3,201, draw calls 5 (the clear rectangle, then
    3,200 glyphs at 833 a call: 833, 833, 833, 701), switches 1;
  - `stretched`: quads 3,202, draw calls 6, switches 2 (`text`'s, then
    the target's texture shown in the window);
  - `masked`: quads 1,003, draw calls 4, switches 1 (the clear rectangle,
    the marking sprite, its mark in the mask, and 1,000 masked sprites that
    set the mask's uniforms once);
  - `added`: quads 1,001, draw calls 2, switches 1;
  - `lights`, first frame (the plain images already up from `sorted`):
    uploads 128 (16 images × 8 lights), upload bytes 131,072
    (128 × 1,024); the same frame again: uploads 0. If 3228 is done:
    uploads 0 on both (the clause above);
  - `painted`: uploads 1 and upload bytes 16,384 on every frame after
    its first.
- [ ] Every frame of the stress example matches the raster within the
      default tolerance.
- [ ] A plan whose `draws` budget a capture goes past fails with exit 1,
      and its line names the count and the budget; a plan without
      `draws` runs as before.
- [ ] Two runs of Hello, Grid's plan give the same counts.
- [ ] The `render` job runs the stress example and its counts appear
      in the job's summary.
- [ ] The ADR is written and linked from ADR-0052 and ADR-0008.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `DrawCounter`'s rules (the acceptance cases above);
  `DrawCounts::over` names each count past its budget and none under
  it; a plan with `draws` parses, one with an unknown field in `draws`
  is refused.
- Integration: `render_stress` under Xvfb in the `render` job; the
  capture mode's tests (`cargo test -p shuyi-app -p shuyi-platform
  --features shuyi-app/capture`) cover a budget passed and a budget
  missed.
- Determinism: Hello, Grid's two runs' counts compared in CI.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
