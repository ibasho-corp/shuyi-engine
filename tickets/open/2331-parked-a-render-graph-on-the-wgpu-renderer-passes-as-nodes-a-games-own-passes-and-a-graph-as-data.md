---
id: "2331"
title: "A render graph on the wgpu renderer: passes as nodes with named inputs and outputs, a game's own passes, encoded in parallel on native"
type: feature
milestone: "Engine: 2D effects"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3034", "3325"]
nick_input: none
completed:
---

# 2331 — A render graph on the wgpu renderer

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): visual effects moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Nick, 2026-10-20 ([`docs/decisions.md`](../../docs/decisions.md)): every feature
on Bevy's homepage. Its Render Graph composes render pipelines as a
graph: nodes render in parallel, render logic is modular and reusable,
and it is not tied to one graphics API.

Today `shuyi-app` paints with macroquad. 3034 planned the move to winit
and our own 2D renderer over wgpu, which already isn't tied to one API
(Vulkan, Metal, Direct3D 12, OpenGL, WebGL 2, WebGPU). 2326 plans screen
effects on it, 2327 a game's own WGSL passes, and 2328 2D lights. Each
is a pass. This ticket makes the passes a graph, so they compose
without each knowing the others.

The renderer is `shuyi-gpu` (3325, ADR-0136), in this one's
`blocked_by`, as in 2326's: the graph is built in the renderer's
crate, and its `Frame` of passes into targets is what the graph runs
(ADR-0136 §8).

## Nick input

None.

## Scope

**In:**
- **`RenderGraph`** in the wgpu renderer's crate, `shuyi-gpu`
  (ADR-0136 §2; its public API names no wgpu type, ADR-0119):
  - a node has named inputs and outputs (textures and buffers, with
    their formats and sizes relative to the frame), and a `run` that
    records commands;
  - the graph sorts nodes by their links, in a stable order (ties by
    the order they were added), and rejects cycles and unlinked inputs
    with the nodes' names;
  - textures are reused between nodes whose lifetimes don't overlap;
  - **on native, independent nodes record their command buffers on
    threads**, then submit in the sorted order; on the web, one thread.
    The output is the same image either way (a test reads both back).
- **The engine's own drawing as nodes:** the frame (glyphs, sprites),
  then 2326's effects, 2327's game passes and 2328's lights where they
  are done, each moved to a node. **Either order:** a ticket of those
  three still open when this lands adds its pass as a node.
- **A graph as data:** `render.ron` lists the nodes a game turns on and
  their settings, so a skin's look (ADR-0002, graphics are a skin) is a
  file, reloadable with 2220. For 2326's screen effects, `render.ron`
  turns each pass's node on or off; the passes' numbers stay in 2326's
  `effects.ron`, and their amounts in the frame's `effects`.
- **A game's own node:** a Rust type implementing the node trait,
  added to the graph by name.

**Out (do not do):**
- follow-ups written on 2026-12-20 for what the lines below leave out
  (`docs/ROADMAP.md`, *A game-vocabulary list*): 3124 (a 3D render graph
  on wgpu);
- 3D passes in the graph (3124 decides how the graph hosts them, and its
  build tickets do it);
- a visual editor for the graph.

## Implementation steps

1. Read 3034's ADR and the renderer's code, and 2326–2328.
2. Write the graph, its sort and its checks, with fake nodes.
3. Move the frame's drawing into nodes; add the threaded recording.
4. Add `render.ron` and the game node example.
5. Run the gates.

## Acceptance criteria

- [ ] A cycle or a missing input is an error naming the nodes.
- [ ] The threaded and single-thread runs give the same image (a test
      reading the output back).
- [ ] Turning an effect off in `render.ron` removes its node and the
      frame's snapshot changes only by that effect.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the sort, checks and texture reuse, with fake nodes.
- Snapshot: frames with each built-in node on and off.

## Completion notes

*(Filled in by the session that completes the ticket.)*
