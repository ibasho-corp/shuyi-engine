# Agentic game engines compared, and where Shuyi is behind

Research for ticket 2924, written **2026-11-28** by ten research agents in one
session (five on the field, five mapping it against this repository's
tickets), at engine commit `2679b6a3`. Nothing was cloned or run: every fact
about another project comes from its README, docs, GitHub metadata or
vendor pages, read that day, and marketing claims are reported as claims.

Nick's rule for this work (2026-11-28, `docs/decisions.md`): assume nothing
about Shuyi being ahead. A feature another engine has and Shuyi lacks, or
does worse, is a gap. The tickets that close the gaps, and the ones
unparked for them, are listed in ticket 2924's completion notes.

The four parts below are the field reports as written. Their notes on how
Shuyi compares were written before Nick's rule reached the agents, and may
flatter it: read them as the field's features, not as a verdict on Shuyi.

1. [Arcane](#part-1-arcane): `github.com/jsvd/arcane`, a 2D engine with a Rust core and TypeScript games.
2. [Wanaka](#part-2-wanaka): Wanaka Studio, a closed, hosted, browser 3D engine with its own agent.
3. [The field](#part-3-the-field): Vitric, ForgeAX, Context Engine, VibeGame, Unity-MCP, Godot's servers and Solers, bevy_mcp_harness, Rosebud.
4. [Mainstream engines](#part-4-mainstream-engines): how agents drive Godot, Unity, Unreal, Roblox, Bevy, Phaser, Defold, GameMaker, PICO-8 and others.

## Part 1: Arcane


Researched 2026-11-28 through the GitHub API only (nothing cloned or run). Every claim below comes from a file in the repository at HEAD (`main`, last commit 2026-03-03, v0.26.1) unless it is marked as my reading.

### 0. Snapshot

| Fact | Value | Evidence |
|---|---|---|
| Tagline | "A code-first, test-native, agent-native 2D game engine." | `README.md` |
| Languages | Rust core (wgpu 24, deno_core 0.385/V8, winit 0.30, rodio 0.20, gilrs, tiny_http, notify) plus a TypeScript game runtime | `docs/architecture.md` "Dependency Choices" |
| License | Apache-2.0 | `LICENSE`, `README.md` |
| Distribution | `cargo install arcane-engine` (one binary that embeds the TS runtime and the template); crates `arcane-core` and `arcane-engine`. The npm packages are deprecated | `docs/technical-decisions.md` ADR-016, `docs/publishing-guide.md` |
| Size | 496 files; 30 commits on main (squashed history), 502 contributions by `jsvd`, 2 by `claude` | git tree, contributors API |
| Velocity | Repo created 2026-02-08; v0.1.0 on 2026-02-09; v0.26.1 on 2026-03-03, so 26 minor releases in about 3.5 weeks. Nothing pushed since 2026-03-03 (about 9 months dormant) | `CHANGELOG.md`, releases list |
| Community | 9 stars, 0 issues ever, 3 merged PRs (all from the owner's CI and release fixes) | `gh issue list`, `gh pr list` |
| Tests claimed | "2418 TS (Node) + 2421 (V8) + 389 Rust tests passing"; TS coverage 88.9% of lines, Rust 40.8% | `README.md`, `docs/roadmap.md` "Test Coverage Strategy" |
| Built by | The engine itself is built by Claude Code: "Arcane is built by AI agents. The engine is the proof of concept." | `docs/roadmap.md` "Bootstrap Philosophy" |

### 1. Feature inventory

Categories follow the brief: agent-tooling, testing-verification, determinism-replay, rendering, audio, input, assets-formats, scripting-language, ui, physics-collision, animation, networking, export-platforms, docs-learning, editor-inspection, ai-content-generation, scaffolding-templates, performance, other.

#### 1.1 CLI (`cli/src/main.rs`)

| Feature | Description | Category | Evidence |
|---|---|---|---|
| `arcane new <name>` | Scaffolds a project from the embedded template and copies the whole TS runtime into `<project>/runtime/` | scaffolding-templates | `cli/src/commands/new.rs` |
| `arcane init` | Initialises a project in the current directory | scaffolding-templates | `cli/src/commands/init.rs` |
| `arcane dev [entry.ts]` | Opens a window, hot-reloads on `.ts` save, and starts the MCP HTTP server by default on an auto-assigned port, written to `.arcane/mcp-port`. Flags: `--mcp-port`, `--no-mcp`, `--inspector <port>` | agent-tooling / editor-inspection | `cli/src/main.rs`, `cli/src/commands/dev.rs` |
| `arcane mcp [entry.ts]` | Stdio JSON-RPC bridge to the HTTP MCP server. It finds the port from `.arcane/mcp-port`, launches `arcane dev` if nothing is running, and relaunches and retries once if the dev server dies | agent-tooling | `cli/src/commands/mcp_bridge.rs` |
| `arcane test [path]` | Finds `*.test.ts` files (skipping `target`, `node_modules`, `templates`, `tools`), type-checks them, then runs them headless in embedded V8 | testing-verification | `cli/src/commands/test.rs` |
| `arcane check [path]` | Fast type-check through an external `tsc --noEmit`. **If `tsc` is not installed it prints a warning and exits OK** | testing-verification | `cli/src/commands/type_check.rs` |
| `arcane describe <entry> [--verbosity]` | Headless text description of game state, from the game's `describe` callback | agent-tooling | `cli/src/commands/describe.rs` |
| `arcane inspect <entry> <path>` | Headless query of a dot-path in the state | agent-tooling | `cli/src/commands/inspect.rs` |
| `arcane catalog [pack] [--sounds] [--browser]` | Local web UI for browsing about 50+ CC0 Kenney packs, with a persistent cross-pack "cart". It blocks until the user clicks "Copy & Close", then prints the selection as JSON on stdout for the agent to turn into code. It downloads zips by scraping kenney.nl pages | assets-formats / ai-content-generation (human in the loop) | `cli/src/commands/catalog.rs`, `catalog/*.html`, `catalog/catalog.json`, ADR-019 |
| `arcane screenshot <out.png>` | Saves the running window's frame (through `capture_frame`) | editor-inspection | `cli/src/commands/screenshot.rs`, CHANGELOG 0.21.0 |
| Removed: `arcane add` (recipes) and `arcane assets` | Recipes were removed in 0.19.0 because "LLM agents generate equivalent code from types/*.d.ts". `assets` was removed in 0.15.0 (stale URLs) in favour of skills | scaffolding-templates | CHANGELOG 0.19.0, 0.15.0 |

#### 1.2 Agent protocol and MCP

| Feature | Description | Category | Evidence |
|---|---|---|---|
| `registerAgent({ name, getState, setState \| store, actions, describe })` | The game opts in. It installs `globalThis.__arcaneAgent`, which Rust drives by evaluating JS strings (`eval_to_string`) | agent-tooling | `runtime/agent/protocol.ts`, `docs/architecture.md` |
| Named actions with descriptions and argument schemas | `actions: { heal: { handler(state,args), description, args } }`. Agents call them by name with JSON arguments. Errors come back as `{ok:false,error}` | agent-tooling | `runtime/agent/protocol.ts`, `runtime/agent/types.ts` |
| `simulateAction` ("what if") | Runs an action on a deep clone (a JSON round-trip) and returns the resulting state without committing it | agent-tooling / determinism-replay | `runtime/agent/protocol.ts` |
| `rewind` | Resets to the state captured when `registerAgent` was called (the docs claim N-step rewind; the code only goes back to the initial state) | agent-tooling | `runtime/agent/protocol.ts`, `core/src/agent/mcp.rs` (`Rewind { steps: 0 }`) |
| `captureSnapshot` | Deep clone plus a timestamp | agent-tooling | `runtime/agent/protocol.ts` |
| Default describe | A generic summariser at three verbosities: minimal is the keys, normal is the first 3 keys or items, detailed is pretty JSON | agent-tooling | `runtime/agent/describe.ts` |
| MCP server (JSON-RPC 2.0 over HTTP, tiny_http, background thread, requests queued through an MPSC channel into the frame callback) | **13 tools in code:** `get_state`, `describe_state`, `list_actions`, `execute_action`, `inspect_scene`, `capture_snapshot`, `hot_reload`, `run_tests` (spawns a subprocess), `rewind`, `simulate_action`, `get_frame_stats`, `capture_frame` (PNG with scale and crop region, auto-downscaled to 10 MB or less), plus `ping`/`initialize`. The docs say "10 tools" and list `get_history`/`rewind_state`/`step_frames`, which are absent or renamed in code | agent-tooling | `core/src/agent/mcp.rs`, `docs/agent-tooling.md`, `README.md` |
| HTTP inspector (`--inspector`) | REST routes: `GET /health`, `/state`, `/state/<path>`, `/describe?verbosity=`, `/actions`, `/history`, `/frame_stats`, `/capture?scale=&regionX=...`; `POST /action`, `/rewind`, `/simulate` | editor-inspection | `core/src/agent/inspector.rs` |
| Zero-config MCP for three IDEs | The template ships `.mcp.json`, `.cursor/mcp.json` and `.vscode/mcp.json`, each running `arcane mcp src/visual.ts` | agent-tooling / scaffolding-templates | `templates/default/.mcp.json`, CHANGELOG 0.9.0 (Phase 21) |
| `hot_reload` tool that bypasses a hung main thread | Through an `AtomicBool`. It probes whether the window is alive and returns a clear error if not | agent-tooling | CHANGELOG 0.12.3, 0.13.2 |
| Frame watchdog | A thread notices a frame stuck for more than 2 s and forces a reload | performance / agent-tooling | `cli/src/commands/dev.rs` lines ~98-185 |
| Slow-frame stderr warnings | Prints `[perf] Slow frame` for frames over 32 ms | performance | `cli/src/commands/dev.rs` |
| `get_frame_stats` | `{frame_time_ms, draw_calls, fps}` | performance | `core/src/agent/mcp.rs`, CHANGELOG 0.12.3 |
| Asset-generation MCP server (separate Node package) | `arcane-asset-gen` with three tools: generate a sprite, a tileset (grid), or an animation sheet (frames). Backends: Draw Things, ComfyUI (Flux schnell) and DiffusionKit, all local. Includes palette extraction and quantisation, and metadata | ai-content-generation | `tools/asset-gen-mcp/src/server.ts`, `backends.ts`, `palette.ts`, `metadata.ts` |

#### 1.3 Skills, agents and hooks shipped to game projects (`templates/default/`)

| Feature | Description | Category | Evidence |
|---|---|---|---|
| `AGENTS.md` agent guide (about 280 lines) | Persona ("expert game developer… translate non-technical requests"), file layout rules (`game.ts` pure, `visual.ts` thin), an iteration cycle (write, `/check`, `/start`, test, commit), about 35 numbered "Common Mistakes", a "What should I draw?" decision tree, a layer map, and a recommended reading order per genre | docs-learning | `templates/default/AGENTS.md` |
| `CLAUDE.md` pointer | Points to AGENTS.md and `types/` | docs-learning | `templates/default/CLAUDE.md` |
| Per-module `types/*.d.ts` with JSDoc | 15 files (rendering.d.ts alone is 194 KB). Described as "the primary API reference for LLMs" and generated by `scripts/generate-declarations.sh`; CI fails when they are stale | docs-learning | `templates/default/types/`, `.github/workflows/ci.yml` |
| 22 topic guides | animation, assets, audio, coordinates, entities, game-patterns, grids, input, juice, particles, physics, procgen, rendering, scenes, sdf, shaders, testing, tilemaps, transitions, tweening, ui, visual-composition | docs-learning | `templates/default/docs/` |
| `/start` skill | Idempotent launcher: it pings the port in `.arcane/mcp-port` and only runs `nohup arcane dev` if nothing answers, then polls for 15 s | agent-tooling | `templates/default/.claude/skills/start/SKILL.md` |
| `/check` skill | Runs `arcane test` (type-check plus tests) and has a table of common errors | testing-verification | `.../skills/check/SKILL.md` |
| `/api` skill | Greps `types/*.d.ts` for a module or symbol and shows its JSDoc | docs-learning | `.../skills/api/SKILL.md` |
| `/sprite`, `/sound` skills | Launch `arcane catalog`, parse the JSON the user picks, copy the pack into `assets/`, and generate `loadAtlasFromDef()` / `loadSound()` code | assets-formats | `.../skills/sprite/SKILL.md`, `.../skills/sound/SKILL.md` |
| `@arcane-api` subagent (Sonnet, read-only) | A conversational "how do I…?" API expert | docs-learning | `templates/default/.claude/agents/arcane-api.md` |
| PostToolUse hook | After every Edit or Write it runs `arcane check` and prints "[hook] Type errors detected" | testing-verification | `templates/default/.claude/settings.json` |
| `/asset-generation` skill (engine repo) | "SDF-first" decision: use an SDF shape if one will do, otherwise generate an image through the MCP, matching the palette | ai-content-generation | `.claude/skills/asset-generation/SKILL.md` |
| Engine-dev skills and agents | `/test-all`, `/verify`, `/api-sync`, `/phase-complete`, `/release`, `/ci-check`; agents `rust-engine`, `ts-runtime`, `arcane-tester` | other (process) | `.claude/skills/*`, `.claude/agents/*`, `docs/agent-tooling.md` |

#### 1.4 Testing and verification (`runtime/testing/`)

| Feature | Description | Category | Evidence |
|---|---|---|---|
| Universal test harness | `describe`/`it`/`assert`. Uses `node:test` under Node and a built-in runner under V8, and every test runs in both | testing-verification | `runtime/testing/harness.ts`, ADR-009 |
| Headless no-op rendering | All render calls do nothing without a GPU, so tests can import rendering code | testing-verification | `docs/engineering-philosophy.md` "Visual Code Needs Testing Too" |
| Draw-call capture and visual assertions | `enableDrawCallCapture`, `getDrawCalls`, `findDrawCalls({type,x,y,screenSpace})`, `assertSpriteDrawn`, `assertTextDrawn`, `assertDrawCallCount`, `assertNothingDrawnAt`, `assertLayerHasDrawCalls`, `assertScreenSpaceDrawn`, `getDrawCallSummary`. Draw calls are captured as a typed union (sprite, text, rect, panel, bar, label, tilemap, circle, line, triangle) at the TS layer | testing-verification | `runtime/testing/visual.ts`, `templates/default/docs/testing.md` |
| Mock renderer | `installMockRenderer()` records calls | testing-verification | `runtime/testing/mock-renderer.ts` |
| Snapshot-replay | `startRecording`/`recordFrame`/`stopRecording`, `replay(rec, update, init, {assertFrame})`, `diffReplays` (first divergence), `replayWithSnapshots`, `compareReplaySnapshots`. `InputFrame` = keysDown, keysPressed, mouse, optional dt | determinism-replay | `runtime/testing/replay.ts` |
| World snapshots | `captureWorldSnapshot` / `restoreWorldSnapshot` over animations, blends, FSMs, tweens, particles, emitters and the scene stack; `serializeSnapshot`, `diffSnapshots` | determinism-replay | `runtime/testing/snapshot.ts` |
| Property-based testing with shrinking | `checkProperty`/`assertProperty({seed,numRuns,framesPerRun,initialState,update,invariant,generator})`. Generators: `randomKeys`, `randomClicks`, `randomActions`, `combineGenerators`. Shrinks automatically to the smallest failing input | testing-verification | `runtime/testing/property.ts` |
| TAS session | `createTASSession(state, update)`: `step`/`stepN`, named checkpoints (`save`/`load`), isolated `branch()`, and **`findInput({goal, maxFrames, inputs})`, a breadth-first search for the shortest input sequence that reaches a goal** | testing-verification / determinism-replay | `runtime/testing/tas.ts`, CHANGELOG 0.24.0 |
| `inputSequence()` DSL | `.hold(key,n).press().combo().holdCombo().wait().click().repeat().append().frames()` | testing-verification | `runtime/testing/tas.ts` |
| Recording serialisation | `serializeRecording` / `deserializeRecording` (JSON) | determinism-replay | `runtime/testing/tas.ts` |
| Live debug session | `createDebugSession()` with named per-frame probes, `debugScript().holdKey("d",60).release().measure("post-stop",180,"camera").onComplete(...)`, and analysis helpers `detectJumps`, `maxDrift`, `isStable`. Built to find camera jitter | testing-verification / editor-inspection | `runtime/testing/debug.ts`, CHANGELOG 0.26.0 |
| Input override layer | `setInputOverride`/`clearInputOverride` fake the keyboard, mouse and buttons, and action maps follow them | testing-verification / input | `runtime/rendering/input.ts`, CHANGELOG 0.26.0 |
| WFC `generateAndTest` | Generates N levels in a batch and reports how many pass a test function | testing-verification | `docs/world-authoring.md` |
| CI | Node TS tests, V8 TS tests, Rust tests, headless `cargo check --no-default-features`, an up-to-date check on API declarations, and a full build. No GPU or golden-image job | testing-verification | `.github/workflows/ci.yml` |
| E2E smoke script | Runs `arcane new` + `test` + `describe` on a temporary project | testing-verification | `scripts/smoke-test.sh` |
| Headless GPU tests | Some renderer tests use wgpu without a surface | testing-verification | `core/tests/renderer_gpu_tests.rs`, `core/src/renderer/test_harness.rs`, `scripts/run-gpu-tests.sh` |

#### 1.5 State, rules, determinism

| Feature | Description | Category | Evidence |
|---|---|---|---|
| Game-is-a-database store | `createStore`: `getState`, `dispatch(mutations)`, `observe(pattern)`, `query`, `get`, `has`, `replaceState`, `getHistory`, and a component index | other (state) | `runtime/state/store.ts` |
| Transactions with mutations and diffs | `transaction(state, [set("player.hp",80), update, push, remove])`. Atomic, each mutation carries a description, and each transaction records a diff in history | determinism-replay | `runtime/state/transaction.ts` |
| Path queries with combinators | `query(state,"enemies",{alive:true})`, `within()`, `lt/gt/eq/oneOf`, `*` wildcards | other | `runtime/state/query.ts` |
| Observers with wildcard patterns | `"enemies.*.hp"` | other | `runtime/state/observe.ts` |
| Pure seeded PRNG | xoshiro128** seeded by splitmix32, serialisable. `rollDice("2d6+3")` with a branded `DiceNotation` type, plus a mutable `createRng(seed)` wrapper with `fork`/`snapshot`/`restore` | determinism-replay | `runtime/state/prng.ts`, `runtime/state/rng.ts` |
| Systems/rules | `system(name,[rule("attack").when(...).then(...)])`, plus `extend()` with `.replaces()` for customising | scripting-language | `runtime/systems/system.ts` |
| Physics at a fixed 1/60 step with an accumulator and 4 sub-steps (in f32) | Deterministic on one machine but not across platforms; the live frame loop uses a variable `dt`, capped at 250 ms | physics-collision / determinism-replay | `core/src/physics/world.rs`, `runtime/rendering/loop.ts`, CHANGELOG 0.23.0 |
| Physics replay snapshots | Rust ops for snapshotting physics state | determinism-replay | `core/src/scripting/replay_ops.rs` |

#### 1.6 Rendering (wgpu)

| Feature | Description | Category | Evidence |
|---|---|---|---|
| Unified `drawSprite()` | Texture or `color`, uv, tint, opacity, rotation, pivot, flip, blend modes (additive, multiply, screen), per-sprite `shaderId`, `parallax`, tiling `tileW/H`, `screenSpace`, `layer` | rendering | CHANGELOG 0.22.0, `runtime/rendering/sprites.ts` |
| Bulk sprite batch | All of a frame's sprites go to Rust in one `Float32Array` op | performance | ADR / CHANGELOG 0.13.0 |
| Geometry pipeline | circle, line, triangle, ellipse, ring, capsule, polygon, arc, sector, rectangle (flat colour) | rendering | `core/src/renderer/geometry.rs`, ADR-017 |
| SDF pipeline | TS builds an SDF node tree, which is compiled to WGSL, with one cached pipeline per expression and fill. 8 primitives (circle, box, roundedBox, triangle, star, heart, line, polygon); CSG (union, smoothUnion, subtract, intersect); domain transforms (offset, mirrorX, repeat, round, outline); fills (solid, glow, gradient, solidOutline, cosinePalette); animation helpers (pulse, spin, bob, breathe); `sdfEntity()` | rendering | `docs/visual-pipeline.md`, `docs/sdf-shapes.md`, `core/src/renderer/sdf.rs`, `runtime/rendering/sdf.ts` |
| Layer-interleaved merge of the 3 pipelines | Sprites, SDF and geometry are sorted together by layer | rendering | `docs/visual-pipeline.md` |
| Lighting | Ambient, point, directional and spot lights; colour-temperature presets; day/night cycle | rendering | `docs/architecture.md`, `runtime/rendering/lighting.ts` |
| 2D global illumination with Radiance Cascades | Compute shader: emissives, occluders, 4 cascades; `setGIQuality` | rendering | `core/src/renderer/radiance.rs`, `shaders/radiance.wgsl` |
| Post-processing | bloom, blur, vignette, CRT scanlines, custom effects | rendering | `core/src/renderer/postprocess.rs` |
| Custom WGSL shaders | Built-in uniforms (time, delta, resolution, mouse) injected automatically, named uniforms (`createShader`, `setShaderUniform`), 16 vec4 slots, and 8 preset effects (outline, flash, dissolve, pixelate, hologram, water, glow, grayscale). The roadmap admits several presets are "visually broken" | rendering | `core/src/renderer/shader.rs`, `runtime/rendering/effects.ts`, roadmap "Shader Showcase Effects Audit" |
| Render targets | `createRenderTarget`/`begin`/`end`, usable as textures | rendering | `core/src/renderer/rendertarget.rs` |
| Text | CP437 bitmap font, MSDF fonts (built-in plus bmfont/JSON loading), outlines and shadows, wrapping and alignment, typewriter reveal, floating damage numbers | rendering / ui | `core/src/renderer/msdf.rs`, `runtime/rendering/text.ts`, `typewriter.ts`, `floatingtext.ts` |
| Camera | follow, smooth follow, deadzone, bounds, smooth zoom, shake, `trackTarget()` declarative tracking, an option to turn off rounding | rendering | `runtime/rendering/camera.ts`, CHANGELOG 0.23.0, 0.25.1 |
| Tilemaps | Layers, 4- and 8-bit autotiling, animated tiles, tile properties, culling | rendering | `core/src/renderer/tilemap.rs`, `runtime/rendering/tilemap.ts`, `autotile.ts` |
| Isometric and hex grids | Diamond and staggered iso with depth sorting; cube hex coordinates; tilemaps for both | rendering | `runtime/rendering/isometric.ts`, `iso-tilemap.ts`, `hex.ts`, `hex-tilemap.ts`, `docs/isometric-games.md` |
| Screen transitions | fade, wipe, circle iris, diamond, pixelate | rendering | `runtime/rendering/transition.ts` |
| Nine-slice, trails/ribbons, sprite shadows, placeholder sprites | Visual polish features | rendering | `nineslice.ts`, `trail.ts`, `placeholder.ts` |
| Juice combinator | `impact()` = hitstop + shake + flash + particles + sound | rendering | `runtime/rendering/juice.ts` |
| Particles | TS emitters with affectors and pooling, plus a Rust-native simulation (xorshift32); presets (dust, fire, sparks, smoke); `drawBurst`, `spawnBurst` (destroys itself), `drawContinuous`; a global particle cap | rendering / performance | `runtime/particles/*`, `core/src/scripting/particle_ops.rs`, ADR-018 |
| Transform hierarchy and sprite groups | `createNode`, `setParent`, `getWorldTransform`; multi-part characters | animation / rendering | `runtime/game/transform.ts`, `sprite-group.ts` |
| Texture filtering | `nearest` (default) or `linear` | rendering | CHANGELOG 0.22.0 |
| Colour helpers and palettes | `rgb()` (0-255 in, 0-1 out), `warnColor` checks at run time, `setPalette` | ui | `runtime/ui/colors.ts`, `palette.ts` |

#### 1.7 Animation, tweening

| Feature | Description | Category | Evidence |
|---|---|---|---|
| Sprite-sheet animation | Frame events through `onFrameEvent` | animation | `runtime/rendering/animation.ts` |
| Animation state machine | States, transitions with conditions, crossfade blending | animation | `runtime/rendering/animation-fsm.ts` |
| SpriteAtlas | `loadAtlasFromDef` and `createAtlasBuilder`: pixel coordinates to UVs, tag queries, `atlas.draw()` | assets-formats / animation | `runtime/rendering/atlas.ts` |
| Tweening | 30 easings, `sequence`/`parallel`/`stagger`, pause/cancel | animation | `runtime/tweening/*` |

#### 1.8 Audio, input, UI, physics, scenes, persistence, procgen, pathfinding

| Feature | Description | Category | Evidence |
|---|---|---|---|
| Audio | rodio on its own thread; instance-based playback; spatial audio (listener and `playSoundAt`); 4 buses; music crossfade; pooling; pitch variation; wav/ogg/mp3/flac | audio | `core/src/audio/mod.rs`, `runtime/rendering/audio.ts` |
| Input | Keyboard (key names normalised), mouse, gamepad (gilrs), multi-touch (10 points) | input | `core/src/platform/*.rs` |
| Action maps | `createInputMap(WASD_ARROWS)`, rebinding, buffering, combos, presets; `KeyName` type for compile-time checks | input | `runtime/input/actions.ts`, `presets.ts` |
| Direction mapping helper | screen-aligned or grid-aligned (for iso) | input | `runtime/input/direction.ts` |
| UI widgets (immediate mode) | button, checkbox, radio group, slider, text input, focus/tab manager, layout (`verticalStack`, `horizontalRow`, `anchorTo`), panels and bars, `hud.text/bar/label/overlay`, `withScreenSpace()` | ui | `runtime/ui/*`, `runtime/game/hud.ts` |
| Physics (homebrew Rust) | AABB, circle and convex polygon bodies; SAT; "TGS Soft" solver with manifolds, Sutherland-Hodgman clipping, speculative contacts and friction anchors; distance and revolute joints, including soft (Hz/damping) versions; kinematic velocity; island sleep; spatial hash; raycasts and AABB queries; `getManifolds()`; `drawBody()` | physics-collision | `core/src/physics/*`, ADR-015, CHANGELOG 0.14.x |
| TS collision helpers | AABB, `sweepCircleAABB`, a collision event registry | physics-collision | `runtime/physics/aabb.ts`, `runtime/game/collision.ts` |
| Platformer controller | Coyote time, jump buffer, one-way platforms, knockback | other (gameplay kit) | `runtime/game/platformer.ts` |
| Entity handles | Sprite and physics body together | other | `runtime/game/entity.ts` |
| `createGame()` bootstrap | `autoSubsystems` updates tweens, particles and transitions automatically; `ctx.dt/vpW/vpH`; `maxDeltaTime` | scripting-language | `runtime/game/game.ts` |
| Scenes | Scene stack, push/pop, lifecycle hooks, transitions | other | `runtime/scenes/scene.ts` |
| Persistence | `saveGame`/`loadGame` with slots, `listSaves`, versioned `registerMigration`, autosave | other | `runtime/persistence/*` |
| Procgen (WFC) | Backtracking WFC, weights, seed; constraints `reachability`, `exactCount`, `min`/`maxCount`, `border`, `custom`; `validateLevel`, `generateAndTest` | other (procgen) | `runtime/procgen/*`, `docs/world-authoring.md` |
| Pathfinding | Grid A* (binary heap), hex A*, flood fill for reachable cells | other | `runtime/pathfinding/*` |
| Hot reload | `notify` watcher starts a fresh V8 isolate in 50-200 ms. Texture and sound IDs are kept, but game state is lost on every reload. Assets do not hot-reload | editor-inspection | `docs/testing-hot-reload.md`, roadmap "Asset Hot-Reload" |

#### 1.9 Demos, docs, export

| Feature | Description | Category | Evidence |
|---|---|---|---|
| 31 demos | Including platformer, roguelike (BSP and shadowcasting FOV), breakout, tower defence, card battler, sokoban, asteroids, physics playground, iso dungeon, hex strategy, WFC dungeon, lighting, audio, juice, menu flow, shapes, SDF ×4, MSDF text, shader showcase, UI, gamepad platformer, agent-testing. Many have `*.test.ts` | docs-learning | `demos/` |
| Engine design docs | architecture, API design ("LLM-friendly API rules"), engineering philosophy, glossary, roadmap, technical decisions (ADRs), rendering philosophy, visual pipeline, world authoring, isometric guide, SDF shapes, development workflow (agent teams, worktrees), documentation-refresh checklist, publishing guide | docs-learning | `docs/*.md` |
| Export/packaging | **None.** No build, export, bundle, web, mobile or console target. A game only runs through `arcane dev` from source with the `arcane` binary installed. wgpu could target WebGPU, but nothing is wired up | export-platforms | absence across `cli/src/commands/`, roadmap |
| Networking | **None** | networking | absence |
| Editor | None, by design ("Code-is-the-scene") | editor-inspection | `README.md` |

### 2. Stated philosophy and design claims

- **The question it asks:** "What would a game engine look like if it was built for an intelligence that thinks in text, operates at superhuman speed, but can't see?" (`README.md`).
- **Four principles:** Code-is-the-scene (no editor, no scene files); Game-is-a-database (queryable, observable, transactional state); Testing-first (logic runs headless with no GPU; "The engine provides performance, not correctness"); Agent-native (a protocol for querying state, running actions, and "seeing" the game as text). The engine's CLAUDE.md adds "Explicit over implicit", "Functional core — state in, state out" and "no singletons, no magic strings".
- **"Rails for games":** it wins by being opinionated and productive, not by being more powerful than Unity.
- **Two layers:** TypeScript is "the layer AI agents write" because LLMs are fluent in it; Rust is "what the engine provides". Game logic must be testable without the engine.
- **Structured data over perception** (`docs/agent-tooling.md`): "Agents fail at processing perceptual output: screenshots…". A "Lesson Learned: Screenshot API" records that a screenshot endpoint was proposed, judged non-functional, and replaced by draw-call capture. *Later, in v0.20-0.25, they shipped `capture_frame` PNG capture anyway and tuned it for the 20 MB limit of Claude sessions*, which quietly reverses that position.
- **LLM-friendly API rules** (`docs/api-design.md`): fixed verb prefixes (`get`/`query`/`set`/`add`/`remove`/`is`/`create`/`apply`/`roll`), no magic strings, no implicit state, no overloads, a small surface ("50 well-designed functions beat 500"), "types are documentation", error messages that say what to do. "If an agent struggles to use an API, the API is wrong — not the agent."
- **Three Laws of engineering** (correct, clear, minimal) plus a "Zeroth Law: Have Fun" (`docs/engineering-philosophy.md`).
- **Scope:** 2D only ("3D art pipelines incompatible with agent authoring"); target genres are RPG, roguelike, tactics, adventure and platformer, "the sweet spot where agents can author everything except pixel art".
- **Self-evolving tooling:** review agents, skills and MCP tools at every phase; "retire aggressively"; "CLI tools over custom skills".

### 3. What an agent's workflow looks like, end to end

1. **Install and scaffold.** `cargo install arcane-engine`, then `arcane new my-game`. The project gets the runtime source in `runtime/`, `types/*.d.ts`, `AGENTS.md`, 22 docs, `/start /check /api /sprite /sound`, `@arcane-api`, a PostToolUse type-check hook, and MCP configs for Claude Code, Cursor and VS Code. Files: `src/config.ts`, `game.ts` (pure, `tick(state, input)`), `render.ts`, `visual.ts` (frame loop), `game.test.ts`.
2. **Learn the API.** Read `AGENTS.md`, look up signatures with `/api` (grep over `.d.ts`), ask `@arcane-api` for patterns, read the genre-ordered topic guides.
3. **Write code.** Logic goes in `game.ts` as pure functions; the visuals are immediate-mode draw calls in `visual.ts`/`render.ts` inside `createGame().onFrame(ctx)`. The game calls `registerAgent({getState,setState,actions,describe})` to expose itself to MCP.
4. **Check.** The PostToolUse hook runs `arcane check` (tsc) after each edit; `/check` runs `arcane test`.
5. **Run and look.** `/start` launches `arcane dev` (idempotent), and the window hot-reloads in about 200 ms with state reset. The agent then calls MCP tools through `arcane mcp`: `get_state`/`inspect_scene`/`describe_state` to read state, `list_actions`/`execute_action`/`simulate_action` to act, `capture_frame` for a PNG (scaled or cropped), `get_frame_stats` for timing, `hot_reload`, `rewind`.
6. **Test.** Headless `describe/it` tests on pure functions; draw-call assertions for HUD and rendering; property tests with shrinking over random input; replays and `diffReplays`; a TAS session with `findInput` BFS to show a goal can be reached; `generateAndTest` for WFC levels.
7. **Debug.** `createDebugSession` with probes and scripted input inside the live loop (`detectJumps`/`isStable`), stderr slow-frame warnings, the watchdog, and `run_tests` through MCP.
8. **Assets.** `/sprite` or `/sound` open a browser catalog where **the human picks** Kenney CC0 sprites; the agent receives JSON and writes the atlas code. Alternatively the separate asset-gen MCP drives a local Stable Diffusion/Flux backend. The "SDF-first" rule tells the agent to draw terrain, collectibles and effects procedurally.
9. **Ship.** No step exists: there is no export or packaging.

Limits on this loop: the live MCP cannot step frames or inject inputs (there is no `step_frames` in the code). An agent acts only through game-defined state-transforming actions, which skip the real input path, or by calling `hot_reload`. The window runs in real time at a variable `dt`. Frame-exact input driving exists only inside TS test code (TAS/replay over the game's own pure `update` function) and inside the game process through `createDebugSession`.

### 4. Clever or novel ideas worth noting

- **TAS-style `findInput` BFS goal search** with checkpoints and isolated branches. It is a "can the player reach X within N frames?" solver for testing reachability and difficulty.
- **Property-based testing with input shrinking** that ships to game authors (randomKeys, randomClicks, randomActions generators).
- **`simulateAction` "what-if"** in the agent protocol: try an action on a clone and look at the result without committing it.
- **Draw-call capture as a typed discriminated union, with assertion helpers** (`assertNothingDrawnAt`, `assertLayerHasDrawCalls`, `assertScreenSpaceDrawn`). Rendering tests read the *intent* of draw calls, with no images involved.
- **Debug-session DSL** (`debugScript().holdKey().measure()`) with `detectJumps`/`maxDrift`/`isStable` analysers. It turned a 150-line camera-jitter state machine into about 30 lines.
- **`capture_frame` auto-downscaling** so the PNG stays under the size limit of agent sessions, plus a crop region.
- **The stdio MCP bridge launches and relaunches the dev server itself**, and `/start` pings before launching so it never starts a duplicate.
- **A PostToolUse type-check hook in the template**, because hot reload fails silently on TS errors and the window keeps showing the last working state. The failure mode is named and caught.
- **A numbered "Common Mistakes" list in AGENTS.md** written from real agent failures (for example #26 "`hud.text` uses `tint:` not `color:` — passing one silently does nothing", #27 "rgb() inside onFrame causes GC freezes").
- **A "What should I draw?" decision tree and a layer map** to keep agents from picking the wrong one of five ways to draw a rectangle.
- **SDF-first art policy**: terrain, collectibles and effects are procedural SDF trees compiled to WGSL; only characters need images. A shared palette in `manifest.json` keeps SDF and sprite art consistent.
- **A human-in-the-loop asset catalog** that returns machine-readable JSON to the agent, which closes the "agents can't choose art" gap without vision.
- **The CI job that checks API declarations are current** keeps the LLM-facing `.d.ts` in step with the code.
- **WFC with gameplay constraints** (reachability, counts, border) plus batch `generateAndTest`.
- **Radiance Cascades 2D GI** is unusual for a hobby engine.
- **A dated record of ergonomics research against other engines** (Unity, Godot, Phaser, Bevy, LÖVE, Defold) in the roadmap, used to justify boilerplate cuts (`autoSubsystems`, `trackTarget`, `withScreenSpace`, `drawBody`, `spawnBurst`, dt clamp).

### 5. Weaknesses and gaps

- **No export or shipping at all.** No release build, packaging, web, mobile, Steam Deck or console target. A "game" is TS source run by `arcane dev`. This is the biggest gap for anyone actually shipping.
- **Determinism is partial.** The live loop uses a variable `dt`; physics is f32 (only the accumulator is fixed-step); JS numbers are doubles; simulation uses `Math.random` in places (the `/sound` skill example calls `Math.random()`). Replay works only for the game's own pure `update` function in tests, not for a running game. There is no frame-exact headless run of the real game and no cross-platform determinism guarantee.
- **The live agent protocol is thin.** It has no frame stepping, no input injection over MCP, no pausing; `rewind` only returns to the initial state; history is mostly a stub. Actions are hand-written state transforms registered by the game, so an agent tests a parallel path rather than the real controls. The docs advertise tools (`step_frames`, `get_history`, `rewind_state`) that do not exist in `mcp.rs`.
- **Stale or contradictory docs.** "10 tools" against 13 in code; the screenshot "lesson learned" was later contradicted by `capture_frame`; the README says MCP is on `--mcp <port>`; the roadmap still lists `arcane add` and recipes as complete although they were removed; `engineering-philosophy.md` refers to `arcane create`; ADR-014 (CLI asset management) was superseded but never marked so.
- **The API breaks its own rules.** "No implicit state" and "no overloads" are stated, but the runtime is immediate-mode global state (`onFrame` singleton, `withScreenSpace` context, global particle cap, global input override) and has overloads (`setAmbientLight` takes a Color or r,g,b). Layer defaults differ by function family (0/90/100), which is a known footgun.
- **Lots of breaking churn:** 26 minor versions in about 3.5 weeks with many BREAKING renames (the coordinate origin, `sdf*` prefixes, `*Effect` suffixes, six function renames). It is hard for an agent with older training data or older docs to stay current.
- **Silent failure modes they had to work around:** hot reload silently keeps the last good state on a TS error; `arcane check` silently passes when `tsc` is missing (so the PostToolUse hook becomes a no-op on a fresh machine); `hud.text({color})` is silently ignored; colours mix 0-255 and 0-1.
- **Errors are strings, not codes.** There is no catalogue of problem codes, no `explain`, no stable machine-branchable error IDs (errors are `{ok:false,error:"Unknown action: x"}`).
- **No lint and no layer enforcement.** The rule that `game.ts` must not import rendering is only advice in AGENTS.md; nothing checks it.
- **Weak automated verification of looks.** There are no golden images and no perceptual tests; the roadmap admits shader presets are "visually broken"; Rust coverage is 41% with 0% on GPU pipelines and CLI.
- **Large context cost.** `rendering.d.ts` is 194 KB; the whole TS runtime is copied into every project (no version pinning or upgrade path for existing games: an engine upgrade means re-copying `runtime/`).
- **The asset story depends on a human or a local GPU.** The catalog needs a human clicking in a browser and scrapes kenney.nl HTML (fragile); asset-gen needs a local Draw Things, ComfyUI or DiffusionKit install. There is no SFX synthesis and no baking or import pipeline; assets do not hot-reload.
- **Missing UI:** scroll containers, drag-and-drop, modal dialogs. Missing world-authoring DSL and ASCII level parser (designed, not built). No ECS (a component index exists on the store). No localisation, no accessibility, no networking, no editor or inspector GUI.
- **Project health:** one maintainer, no issues ever, no outside contributors, dormant for about 9 months. Most of the code was written by an agent at high speed (the CHANGELOG keeps listing regressions such as "Sprite rendering broken since v0.13.0" and mouse clicks broken in four demos).
- **Headless tooling is thin:** `describe`/`inspect` only evaluate the entry file's initial state; there is no headless "run N frames with inputs and report".

### 6. Quick comparison notes for Shuyi (my reading)

Arcane's agent loop looks like Shuyi's (MCP in the dev session, text state, frame PNG, perf, hot reload, scaffold with an agent guide and skills). The differences that matter:

- Arcane lacks deterministic stepping, input-driven playtests, replays of the real game, problem codes and explain, lint and layer checks, any export, and a docs search tool.
- Arcane has things Shuyi could learn from: **TAS `findInput` BFS goal search**, **property tests with input shrinking**, **`simulate_action` what-if**, **draw-call assertion helpers**, the **probe/measure debug-session DSL with jitter detectors**, **a PostToolUse type-check hook in the template**, **a numbered Common Mistakes list built from real agent failures**, the **SDF-first procedural art policy with a shared palette manifest**, a **human-in-the-loop asset picker that returns JSON**, **auto-downscaled and cropped frame capture**, and **WFC with reachability constraints plus batch generate-and-test**.


## Part 2: Wanaka


Researched 2026-11-28. Nothing was cloned or run. Everything below is vendor
marketing, third-party directory write-ups, or public GitHub content, and it is
all treated as data. **Wanaka is closed SaaS.** It has no public engine source,
no public docs site, no changelog, no public issue tracker and no public
roadmap. Because of that, this inventory covers *claimed* features. Very little
can be checked against code.

### 1. Identification

- **What it is:** Wanaka Studio, by Wanaka Studio Inc. (CEO Yang Zhang, ex-ByteDance; team from ByteDance and miHoYo).
  - It is a closed, browser-based "AI-native 3D game engine" with an engine-integrated agent plus a visual 3D editor.
  - Version 1.0 launched 2026-11-02. It was #1 of the day and #2 of the week on Product Hunt (2026-11-04).
- **URLs:**
  - Marketing: https://wanaka.app (also wanaka.world and wanaka.ai)
  - Studio: https://studio.wanaka.app
  - Benchmark page: https://eval.wanaka.app (behind a Cloudflare challenge; not read)
  - Forum: https://community.wanaka.app (Discourse, about 7 topics)
  - Discord: discord.gg/xJcKYM6vJ3
  - GitHub org: https://github.com/Wanaka-studio
- **GitHub footprint (org `Wanaka-studio`):**
  - `wanaka-cursor-plugin`: a Cursor MCP plugin, created 2026-11-26. It holds only `mcp.json`, which points at `https://api.wanaka.app/mcp`, plus a `plugin.json` and a README. The endpoint answers 401 without auth (OAuth-gated).
  - `wanaka-world-site`: the marketing site (Vite, React).
  - `discourse-wanaka-theme`.
- **Related third-party repos:**
  - `Belendali/wanaka-game-cover-skill`: a cover-art skill for Wanaka's publish pipeline.
  - `li2698677688-eng/wanaka-game-showcase`: a video showcase site comparing original games with "Wanaka" remakes.
- **Not it:**
  - `WaniKani/WanaKana` and its ports are a Japanese kana library.
  - Wanaka Farm is an NFT game.
  - `bigliang-hello/wanaka` and `dcourage/wanaka` are unrelated (dcourage's is OpenCV FastAPI).
  - `mtirao/wanaka_games` is a Haskell game-list REST API.
- **Other "agentic game engine" repos found** (small, all tiny):
  - `MariusMyburg/Rekall_AgenticGameEngine`: C#/.NET, "inspectable, generic, composable engine contracts" for AI agents.
  - `nayupls1/rayengine`: raylib-based.
  - `garbage-compiler/garbaje-compiler`: "multi-agent game engine".
  - `SharathSPhD/sage`, `Fablestarexpanse/sage-engine`.
  - A competitor named in Chinese press: **SEELE AI**. It runs its own multimodal game models and outputs Unity and Three.js projects.
  - VibeGame (arXiv 2610.33106) is an AI-native engine on Phaser with an adversarial agent team.

**Key difference from Shuyi:** Wanaka is 3D, consumer-facing, no-code and hosted. It is not a library or engine a developer owns. Its "agent" is Wanaka's own hosted agent, billed in credits. An outside agent (Cursor) reaches it only through a coarse task-level MCP: "create game" and "check progress". There are no fine-grained step, scene or frame tools.

### 2. Feature inventory

| # | Feature | One-line description | Category | Evidence |
|---|---|---|---|---|
| 1 | Engine-integrated creation agent | Hosted agent plans and assembles scenes, characters, logic and audio from a text prompt (up to 280 characters) | agent-tooling | producthunt.com/products/wanaka-studio; chatgate.ai/post/wanaka-studio |
| 2 | Declarative engine API "co-designed for AI" | The agent edits a structured, declarative game description, not raw engine code | agent-tooling | Product Hunt maker post; completeaitraining.com/ai-tools/wanaka-studio.md |
| 3 | 30+ atomic engine tools | Fine-grained agent tools for physics, terrain, prefabs, behaviors and lighting (not named publicly) | agent-tooling | Product Hunt; AINativeF X post |
| 4 | Plan Mode | Agent and user refine a game design doc (mechanics, gameplay, asset list) before generation | agent-tooling | Product Hunt comment (Zhang Shuai); ai-bot.cn/sites/89335.html |
| 5 | Max / Lite agent modes | Quality-first versus budget-first agent tiers | agent-tooling | ai-bot.cn/sites/89335.html; artrealmai.com article ("Wanaka Max") |
| 6 | Long-running autonomous iteration | Agent can iterate for hours to deliver a playable build | agent-tooling | ai-bot.cn |
| 7 | Closed-loop self-playtest | Agent runs a live test session, plays the game, spots problems, fixes them and reruns | testing-verification | Product Hunt; search-result excerpt of a Wanaka post |
| 8 | Live runtime inspection | Agent inspects the running game's state to catch its own bugs | testing-verification / editor-inspection | Product Hunt; completeaitraining |
| 9 | Multimodal playability analysis | Runtime state plus performance data plus visuals analyzed to judge playability and optimize | testing-verification / performance | ai-bot.cn |
| 10 | Rollback | Agent can roll back its own bad changes | determinism-replay (versioning) | Product Hunt ("self-playtest & rollback system") |
| 11 | Version history / compare iterations | Switch between or compare project versions | editor-inspection | completeaitraining |
| 12 | Two-way synced visual IDE | 3D viewport and editor stay in real-time sync with the agent; the agent sees manual edits and continues from them, never regenerating from scratch | editor-inspection | Product Hunt; artrealmai.com |
| 13 | Drag-and-drop editing / parameter tuning | Manual scene editing, asset placement and parameter tweaking with no code | editor-inspection / ui | wanaka.app; chatgate |
| 14 | Everything stays editable | Terrain, models, characters and gameplay rules remain editable by prompt or by hand | editor-inspection | Product Hunt CEO comment |
| 15 | AI character generation + auto-rigging | Characters made from a prompt or reference image into 3D models with skeletons and animations "in seconds" (Tripo AI) | ai-content-generation / animation | completeaitraining; Product Hunt |
| 16 | Voice generation | ElevenLabs voices, multi-language | ai-content-generation / audio | completeaitraining |
| 17 | Music and SFX generation | "AI game team" covers audio and music | ai-content-generation / audio | wanaka.app; chatgate |
| 18 | UI / VFX generation | Generates interfaces and visual effects | ai-content-generation / ui | wanaka.app; ai-bot.cn |
| 19 | Terrain/scene generation | Terrain and scene tools in the agent toolset | ai-content-generation / rendering | Product Hunt; ai-bot.cn |
| 20 | "AI game team" roles | Agent teammates for planning, assets, audio, testing, art, music, development and promotion | agent-tooling | wanaka.app |
| 21 | Reference-image input | Attach an image to the idea prompt | ai-content-generation | wanaka.app |
| 22 | Local asset import | Import your own files to fix what the AI got wrong | assets-formats | chatgate |
| 23 | Asset export | Assets exportable to tools such as Blender (vaguely confirmed) | assets-formats | Product Hunt (Stefania Chen reply) |
| 24 | Real-time physics and lighting | Built-in physics and lighting; "AAA-style", "4K / 60+ FPS" claims | physics-collision / rendering | artrealmai.com |
| 25 | Prefabs and behaviors | Reusable prefabs and attachable behaviors as agent tools | scripting-language | Product Hunt |
| 26 | Native multiplayer | Built-in networking and state sync, so any creation can become multiplayer with no setup | networking | Product Hunt; completeaitraining |
| 27 | Agent-chosen server deployment | Agent picks a server setup for the game type and deploys it; hosting is free to the user | networking | ai-bot.cn |
| 28 | One-click publish to a link | Compiles to a browser link playable on desktop, phone and tablet; publishing costs zero tokens | export-platforms | wanaka.app; artrealmai.com |
| 29 | Browser-only target | No native, Steam or console export stated; hosted on Wanaka's domain, no custom domain yet | export-platforms | chatgate; completeaitraining |
| 30 | Wanaka mobile app (瓦那卡) | Consumer app for playing, remixing and social; has its own privacy and account-deletion pages | export-platforms / other | ai-bot.cn; wanaka.app/games/privacy-policy |
| 31 | Remix | Play published worlds and remix them into your own | scaffolding-templates | wanaka.app |
| 32 | Genre templates | Racers, shooters, platformers, tower defense, exploration, puzzle, simulation, multiplayer arenas, city builders | scaffolding-templates | artrealmai.com; wanaka.app |
| 33 | Auto-generated store cover at publish | Publish pipeline captures an editor-scene shot and a preview shot plus an "intent brief" distilled from chat, then an image model makes a 2:1 cover ("transform, don't invent") | ai-content-generation | github.com/Belendali/wanaka-game-cover-skill/SKILL.md |
| 34 | Skills (prompt specs) | Internal "skills" shape output style, e.g. a pending fix for all-caps text and design quirks | agent-tooling | Product Hunt (Stefania Chen) |
| 35 | Customizable settings panel (roadmap) | Creators expose parameters, colors, difficulty and text to players; "in testing in Toolbox" | ui | Product Hunt (Bowie) |
| 36 | Cursor MCP plugin | Remote MCP (`api.wanaka.app/mcp`, OAuth) to check credits, list games, start a game task with a credit ceiling, poll progress, refine owned projects; auto-publishes after "verification"; returns a play link only after a successful publish | agent-tooling | github.com/Wanaka-studio/wanaka-cursor-plugin (README, plugin.json, mcp.json) |
| 37 | Credit ceilings and approval | MCP actions consume credits within a finite ceiling the user approves; async task IDs | agent-tooling / other | plugin.json description |
| 38 | Internal eval (eval.wanaka.app) | 8-task benchmark versus "Opus 5.5 + Unity": about $5.74 / 23.9 min against $32.19 / 121.1 min (82% cheaper, 80% faster); vendor-judged and partly extrapolated | performance / docs-learning | artrealmai.com; ai-bot.cn |
| 39 | Localization | UI in English, Simplified Chinese, Japanese and Korean | docs-learning | wanaka.app |
| 40 | Community playtests | Forum and Discord for WIP sharing and community playtests | docs-learning / testing-verification | wanaka.app; community.wanaka.app |
| 41 | Freemium credits | Free start, monthly and yearly plans (yearly is 2 months free); no published allowances; API access and custom domains are roadmap items | other | wanaka.app; completeaitraining |

Not found anywhere:
- determinism or replay of play sessions
- a scripting language exposed to users
- input mapping
- a CLI, a local SDK or offline use
- tests as code, problem codes, or a docs site for agents

### 3. Philosophy and design claims

- **"Instead of making AI fight with Unity, we built an engine it can actually use"** (launch post, via search excerpt).
  - Their thesis is that general coding agents waste tokens and time driving engines built for humans.
  - An engine whose API is declarative and split into small "atomic" tools is cheaper and more reliable for an agent.
  - This is the same core bet as Shuyi's tool contract.
- **Built for humans and AI at once.**
  - The human sets taste and feel, the agent implements, and the engine keeps the output editable and runnable.
  - Manual edits are first-class and the agent must respect them.
- **"Making a game should be as easy as making a video"** (CEO).
  - The audience is non-developers and UGC creators, not engineers.
- **Closed loop:** generate, playtest in a live runtime, inspect, fix, roll back, repeat.
- **One workspace for everything:** modeling, rigging, scene, logic, sound, multiplayer and publishing. Third-party generators (Tripo, ElevenLabs, GPT image) are wired in.
- **Honesty in marketing artifacts:** the cover skill's rule is that a cover must not show anything absent from the game.

### 4. An agent's end-to-end workflow

**Inside Wanaka (the hosted agent):**

1. The user types an idea (and an optional reference image).
2. In Plan Mode, the agent proposes mechanics, a gameplay loop and an asset list, and the user refines it.
3. The user picks Max or Lite. The agent calls its 30+ atomic tools (terrain, prefabs, behaviors, physics, lighting) and the asset generators: characters with auto-rig and animation, voices, music, UI, VFX.
4. The user watches progress and previews. The 3D editor shows the scene live, and the user may drag and tune things. The agent sees these edits through two-way sync.
5. **See and test:** the agent runs a self-playtest in a live session. It analyzes runtime state, performance and visuals, then fixes the game or rolls back. Version history lets the user compare iterations.
6. Multiplayer is optional: the agent picks a server setup and deploys it.
7. Publish: a one-click compile produces a browser link. The pipeline auto-captures screenshots and makes a cover. The game appears in the mobile app for others to play and remix.

**From an outside agent (Cursor via MCP):**

1. Sign in with OAuth.
2. Check the credit balance.
3. Start a game task, confirming its credit ceiling.
4. Poll the task ID.
5. Get the play link after the publish succeeds.
6. Later, "refine" a project you own.

The outside agent cannot step, read the scene, grab frames or run tests itself. It hands off whole tasks to Wanaka's own agent.

### 5. Novel ideas worth noting for Shuyi

- **Two-way sync between a human visual editor and the agent:** the agent continues from manual edits instead of overwriting them.
  - Shuyi has `attach` to a debug build. A comparable "human edited this; here is the diff" feed to the agent could matter.
- **Plan Mode:** a structured design-doc step (mechanics, loop, asset list) before any building.
- **Rollback as part of the agent's own loop:** a checkpoint before each change, with automatic revert when a playtest regresses.
- **Cost and time benchmark against "frontier model + Unity":** a public eval page used as marketing.
  - Shuyi could publish one: an agent's token and time cost to build a fixed task set with the MCP, compared with a baseline.
- **Credit ceilings and task-level MCP:** a coarse "make me a game" async tool with a budget cap, next to fine-grained tools.
- **Publish-time auto key art:** a fidelity contract ("transform, don't invent") built from an editor-scene shot, a gameplay preview and an intent brief distilled from chat.
  - This pairs with Shuyi's `frame_png`.
- **Native multiplayer with agent-chosen server topology.**
- **Remix of published games and a consumer distribution app.**
- **Agent "team" roles,** for example a promotion or marketing role.

### 6. Weaknesses

- **Closed and hosted:** no source, no local or offline use, no API yet (roadmap), no custom domains.
  - Games live on Wanaka's domain and play only in the browser.
  - There is no native, Steam, console or handheld export.
- **Nothing to verify:**
  - Tools are not named.
  - There is no public docs site, changelog, issue tracker or public roadmap.
  - The engine's internals (renderer, physics, scripting) are undisclosed.
- **Self-run benchmark:** vendor-judged quality, single trials, some Unity rows extrapolated, and the costs exclude generation tools.
- **No stated determinism, replay or test-as-code.**
  - "Self-playtest" is an LLM loop, not reproducible regression tests.
  - There is nothing like seeds, replays or golden frames.
- **Thin outside-agent contract:**
  - The Cursor MCP is task-level only. It was only 2 days old at research time and is version 0.1.0.
  - It is credit-metered, so heavy iteration costs money.
- **Output quality issues reported:** "AI-style" artifacts (all-caps text, design quirks) that need hand fixes.
- **Not for developers who need codebase control** or Unity/Unreal pipeline integration (completeaitraining review).
- **Young ecosystem:** the forum has about 7 topics in total.
- **Lock-in:** asset export is only loosely confirmed. The game logic cannot be exported.

### Sources

- https://wanaka.app
- https://studio.wanaka.app
- https://github.com/Wanaka-studio/wanaka-cursor-plugin
- https://github.com/Wanaka-studio/wanaka-world-site
- https://www.producthunt.com/products/wanaka-studio
- https://completeaitraining.com/ai-tools/wanaka-studio.md
- https://artrealmai.com/article/wanaka-studio-1-0-ai-native-3d-multiplayer-game-engine
- https://chatgate.ai/post/wanaka-studio
- https://ai-bot.cn/sites/89335.html
- https://futuretools.io/tools/wanaka-55439d3f
- https://x.com/wanakaofficial/status/2117315926588846082 (seen only as a search excerpt)
- https://x.com/AINativeF/status/2122223557425950929 (search excerpt)
- https://community.wanaka.app
- https://github.com/Belendali/wanaka-game-cover-skill
- https://github.com/li2698677688-eng/wanaka-game-showcase
- https://eval.wanaka.app (blocked by a Cloudflare challenge; figures are from secondary reports)


## Part 3: The field


Scope: engines, frameworks and harnesses that are explicitly built for AI
agents or LLMs to make games, excluding `jsvd/arcane` and "wanaka" (covered
elsewhere). Facts below come from each project's README, docs and GitHub
metadata (stars and last push read through the GitHub API on 2026-11-28). No
downloaded code was run. Marketing claims are reported as claims.

How I searched: `gh search repos` for "agentic game engine", "AI-native game
engine", "game engine MCP", "LLM game engine", "headless game engine agents",
"vibe coding game engine", "game engine for AI agents", "agent-first game
engine", "godot mcp", "unity mcp", "bevy mcp", "pico-8 mcp", "game engine
claude code"; web searches for agent-native/headless/deterministic engines,
Show HN posts and Rosebud AI.

The field splits into three kinds:

1. **Agent-first engines** (the engine itself is designed for agents):
   Vitric, ForgeAX, Context Engine, ClaudeEngine, VibeGame's engine.
2. **Agent bridges onto human engines** (MCP servers or forks): Unity-MCP
   ("AI Game Developer"), Godot MCP servers, Solers (a Godot fork),
   bevy_mcp_harness.
3. **Hosted prompt-to-game products**: Rosebud AI.

### Summary table

| Project | Kind | Language | License | Stars | Last push | Maturity |
|---|---|---|---|---|---|---|
| Vitric | engine | Rust (+ QuickJS) | MIT | 3 | 2026-08-25 | pre-1.0, 650+ tests, binaries for Linux/Windows, two gated games |
| ForgeAX Engine | engine | TypeScript (WebGPU, wgpu WASM) | Apache-2.0 | 175 | 2026-11-28 | active, npm `@next` channel, shipped showcase games |
| Context Engine | engine | C++20 (V8 TS, WebGPU) | source-available EULA (not open source) | 6 | 2026-11-14 | pre-alpha |
| VibeGame | multi-agent framework + engine on Phaser | Python + JS | Apache-2.0 | 403 | 2026-11-21 | research release + arXiv paper (2610.33106) |
| Unity-MCP (AI Game Developer) | bridge | C# + Node CLI | Apache-2.0 | 4,716 | 2026-11-28 | mature, OpenUPM package, CI on 4 Unity versions |
| Godot MCP servers | bridge | JS / GDScript | MIT (most) | 6,805 (Coding-Solo) | 2026-04-16 | many forks; Godot-MCP-Pro claims 162 tools |
| Solers | engine fork (Godot 4.7.1) | C++ | MIT | 38 | 2026-09-05 | source-only, active development |
| bevy_mcp_harness | QA harness | Rust | MIT OR Apache-2.0 | 5 | 2026-10-28 | 0.4 for Bevy 0.20, ADRs |
| Rosebud AI | hosted product | web (JS) | proprietary SaaS | n/a | n/a | commercial, freemium |

Also seen, smaller or not quite in scope: `basedglye/claude-engine`
(ClaudeEngine, TS, MIT, 0 stars, phase-0 scaffolding but a clear design),
`MariusMyburg/Rekall_AgenticGameEngine` (C#, 1 star), `nutshot2000/pico-8-mcp`
(headless PICO-8 simulation, screenshots, balancing), `cristonj/vertex`
(SVG-path assets, JSON scenes), `nayupls1/rayengine` (raylib),
`Yuan-ManX/SparkLabs`, `arp-engine/arp`, `IvanMurzak/Context-Engine`'s
sibling RQL, OpenGame (CUHK, prompt-to-web-game agent framework, not an
engine), and benchmarks GameDevBench and GameCraft-Bench.

---

### 1. Vitric — the closest analogue to Shuyi

- URL: https://github.com/BlackBearCC/vitric
- Language: Rust workspace (`vitric-ecs`, `-data`, `-rules`, `-script`
  (QuickJS), `-sim`, `-render`, `-control`, `-playtest`, `-cli`), plus a
  Node MCP server.
- License: MIT. Stars 3; created 2026-06-10, last push 2026-08-25.
- Pitch: "the glass-box game engine for AI agents": every state visible,
  operable, verifiable; aims at shippable commercial games, not demos.

Agent-relevant features:

- **Create**: games are data (schema'd JSON manifest, scenes, entities).
  About 80% of gameplay is declarative `when X then Y` rules, deliberately
  not Turing-complete, cascade loops a hard error. The rest is JS/TS
  systems that must **declare the components they read and write**;
  undeclared writes are rejected ("blast radius" known). A 12-module
  gameplay library (`inventory`, `quest`, `dialogue`, `combat`, `shop`,
  `crafting`, ...) composed by `includes`, installed with `vitric install
  <module>`; modules declare domain assertions (`testAssertions`).
- **Run**: headless; HTTP JSON-RPC control plane on a port (`sim/pause`,
  `sim/step`, `input/inject` by action, `world/get`, mutate, assertions).
- **Observe**: `render/screenshot` (CPU rasterizer is the deterministic
  truth; screenshots are byte-identical and assertable without a GPU);
  `render/describe` — a semantic view built for models: entity list,
  **ego-centric spatial relations to the focal entity** (direction,
  distance, line of sight), **an ASCII map of the level**, the declared
  input actions, and a **frame-to-frame diff since the last call**; on-screen
  text described semantically (no OCR); `events/recent` as a causal chain
  (collision -> coin-collected -> game-won).
- **Test**: `vitric playtest --sessions N --html` runs a swarm of
  deterministic agents and reports clear rate, unreachable endings,
  soft-locks (clustered and replayable), dead content, pacing stalls,
  economy runaway/overflow, dominant strategy, and optional LLM playtesters
  for clarity/continuity. Strategies include **lookahead search** (snapshot,
  roll forward, score, restore). Playtest thresholds can be declared as a
  gate in `vitric.json`.
- **Balance**: `vitric balance` binary-searches one numeric knob to a target
  clear-rate band by re-running the swarm on throwaway copies.
- **Replay**: input recordings; `vitric replay` verifies checkpoint hashes
  bit-exactly.
- **Ship gate**: `vitric gate` — a **winning recording becomes a delivery
  certificate** (bit-exact replay + required terminal event + per-tick
  assertions). Certificates also **seed the swarm**, which perturbs the
  known solution (reorder, branch, drop a step) to find what breaks it.
  `vitric bundle` packages; Linux/Windows binaries; web (WASM) is roadmap.
- **Determinism**: fixed timestep, seeded PCG32 shared across Rust and JS,
  exact snapshot/restore (saves are full snapshots).
- **Errors**: every error has a path, a stable code and a fix hint, **all
  reported at once**; an error catalog doc.
- **Docs for agents**: `llms.txt`, agent guide (EN/ZH), 21-recipe cookbook,
  a bundled Claude Code skill, MCP server (14 tools).
- **Multi-agent**: `vitric team` (role tickets as skills, a coordination
  blackboard) and `vitric turf` (territory enforcement so agents don't edit
  each other's files); an MCP `vitric_role` tool hands out roles.
- **Content**: `vitric assets` harmonizes PNG files onto one shared palette
  (deterministic median-cut), generates normal maps procedurally or by
  image-to-image; frame-atlas pipeline with BC7. 2D lighting, shadows, bloom.
- **Hot reload**: scripts yes; rules and scenes on the roadmap.

Ideas Shuyi may lack: winning-recording certificates as a ship gate and as
swarm seeds; lookahead playtest via snapshot/restore; ego-centric relations
+ ASCII map + frame diff in the scene view; declared read/write sets for
scripts; team/turf multi-agent coordination; palette harmonization of
generated art; installable gameplay modules with their own assertions.

### 2. ForgeAX Engine

- URL: https://github.com/ForgeAX/forgeax-engine (site forgeax.github.io)
- Language: TypeScript, WebGPU (browser) and wgpu WASM; Rapier physics.
- License: Apache-2.0. Stars 175; created 2026-10-15, last push 2026-11-28.
- Pitch: "AI agents are its primary users"; goal is "verified useful work"
  per context, failed attempts and round trips. 2D/3D.

Agent-relevant features:

- **Create/scaffold**: `forgeax project new my-game --template game-3d|empty`;
  generated projects carry their own README and skills.
- **CLI-first, JSON everywhere**: `forgeax help --tree --json` (the whole
  command tree as data), `project check`, `dev start|status|capture|stop
  --json`, `project test`, `project package --format web-zip`. Persistent
  live instances ("DevKit").
- **Observe**: **observations carry a `revision`**, so an agent knows
  whether what it read is current; captures return PNG plus references;
  `Remote` queries live entities; **RHI-debug records and replays
  self-contained render frames**, exposing draws/dispatches, bindings,
  resources and pixels; a null RHI backend for structural validation
  without a GPU; bounded CPU profiler captures with offline comparison.
- **Errors**: `Result` with **closed error unions**: codes, expectations,
  hints, details; capability absence and fallback are reported explicitly
  (e.g. execution tier `auto` reports what it picked and why).
- **Assets as code**: `ScriptablePack` (`.pack.ts`) generates asset
  collections at build time; `.pack.json` declares them for diff review;
  stable GUIDs connect sources and cooked artifacts; repair goes through the
  producer.
- **Reversible changes**: plugin lifecycle (Cordis) where a failed
  configuration update restores the last working state.
- **Docs for agents**: `AGENTS.md`, 24 skills (`forgeax-engine-cli`,
  `-authoring`, `-debug`, `-performance`, ...), package READMEs as contracts,
  JSON schemas. Notably a **`forgeax-engine-evolve` skill**: mine real
  game-development traces (agent conversations, repeated failures, costly
  workarounds) to decide what the engine owns, fix it, and improve the
  discovery path ("walk the consumer discovery path" — replay the request on
  the current engine through the game agent's normal entry and record where
  each concept first became visible).
- **Ship**: web, WeChat Mini Game, Steam, Steam Deck, Switch.
- Determinism: not a stated guarantee (FixedUpdate exists; no state hash).

Ideas Shuyi may lack: revisions on observations; render-frame
capture/replay down to draws; a `help --tree --json` self-description; the
evolve loop that turns agent transcripts into engine fixes and docs.

### 3. Context Engine (IvanMurzak)

- URL: https://github.com/IvanMurzak/Context-Engine (ai-game.dev)
- Language: C++20, TypeScript gameplay on embedded V8, C++/WASM hot tier,
  WebGPU (native and browser), 2D first-class.
- License: **source-available EULA, not open source** (royalty above
  $200k). Stars 6; pre-alpha; last push 2026-11-14.

Agent-relevant features:

- **Files are the single source of truth**; a headless daemon
  (EditorKernel) keeps a live index; every edit is a file write; GUI, CLI
  and agents are equal clients.
- **One contract, three faces**: each verb is a CLI command, an RPC method
  and an MCP tool definition; `context describe --json` returns the whole
  contract.
- **JSON envelope**: `{"ok": ..., "data": ...}` or an `error` with a stable
  code on every verb.
- **Deterministic sessions**: `context session new --seed --scenario`,
  `session step --ticks 600`, `session hash` (canonical state hash);
  determinism checked **across the CI OS matrix**; a `deterministic` build
  preset with strict floating point.
- Canonical JSON, stable ids, schema migration, **structural 3-way merge**
  of project files.
- `context new`, `context doctor --target all`, headless `context build
  --target linux|windows|macos|web`.

Ideas Shuyi may lack: a structural 3-way merge for scene/data files (useful
when parallel agents edit the same level); a single `describe` of the whole
contract (Shuyi has `docs`/`modules`, check parity).

### 4. VibeGame

- URL: https://github.com/tettethu/VibeGame (vibegame.tettet.org; arXiv
  2610.33106)
- Language: Python CLI/orchestrator; Phaser-based JS engine; experimental
  Godot 4 companion.
- License: Apache-2.0 (with a requested, non-binding commercial
  notification). Stars 403; last push 2026-11-21.

Agent-relevant features:

- **AI-native engine on Phaser**: project state is schema-validated
  structured text (`*.node.json`, `config/*.json`), frame-synchronous
  runtime control through a `RuntimeBridge` (inject input, advance frames,
  snapshot state, screenshot): `vibegame run`, `vibegame play screenshot`,
  `vibegame close`. The same `play` protocol drives the Godot bridge.
- **Adversarial agent team** (8 roles as Claude Code/Codex subagents:
  architect, designer, programmer, artist, auditor, reviewer, player, ...),
  separating implementation from review across rounds. The `player` agent
  owns runtime verification: state assertions, screenshots, interaction
  traces, evidence saved to a task folder.
- **VLM as verifier** (`vibegame vlm`) for visual fine-tuning: collider
  positions, sprite scale, anchors, UI placement.
- **Self-evolution**: accepted projects are distilled into reusable
  skeletons (`2d-action-boss-fight`, `roguelike-deckbuilder`,
  `roguelike-dungeon-shooter`, ...), modules and collaboration contracts;
  `self-evolve` and `artist-self-evolve` skills.
- **Per-game test guide**: each project carries a `play.md` (how to run,
  core loop, controls, win/lose, test scenarios) that agents read first.
- **Art generation**: image-gen pipeline (`docs/IMAGEGEN.md`), sprite
  generation prompts.
- **Dashboard**: web UI to chat with agents, preview animations, adjust
  sprite bounds, edit objects **with conflict detection while agents work**,
  and play.
- Skills: `vibegame-start`, `vibegame-build`, `vibegame-edit`. Benchmarked
  on GameCraft-Bench (prompt-to-game and prompt+assets-to-game).
- Determinism: not a stated guarantee.

Ideas Shuyi may lack: a VLM check of visual layout; a per-game test guide
file the agent reads first; distilling finished games into new templates;
a human dashboard that edits beside working agents safely.

### 5. Unity-MCP / "AI Game Developer" (IvanMurzak)

- URL: https://github.com/IvanMurzak/Unity-MCP (ai-game.dev)
- Language: C# Unity package + Node `unity-mcp-cli`. License: Apache-2.0.
- Stars 4,716; last push 2026-11-28; CI on Unity 2022.3, 6000.0/.3/.6.
- (For scale: `CoplayDev/unity-mcp`, MIT, 16,259 stars, is the biggest
  Unity bridge; similar tool surface.)

Agent-relevant features:

- Read/change scenes, prefabs, assets and C#; Roslyn compile and run;
  EditMode/PlayMode tests (`tests-run`, `unity-mcp-cli test --mode
  PlayMode`); isolated screenshots.
- **A query language (RQL)** over the scene/object graph:
  `objects | where name starts-with "Tree" | count`; `rql-schema` lets the
  agent discover sources and types. Their benchmark claims about 5x fewer
  prompt tokens and 2–3 calls per task versus 30–37 with
  one-tool-per-action reflection tools, at equal or better success.
- **Tools hidden until shown**: a small default set; more are installed but
  revealed on demand.
- **Custom tools by attribute**: any C# method becomes a tool with
  `[AiTool]`; tools also run **inside the built game** (runtime tools for
  live debugging, NPC logic).
- **Skills or MCP**: generate Skills from the tool set in one click instead
  of connecting MCP.
- CLI for CI: install plugin, open project, compile, test, setup MCP for a
  given client.
- Security: auth `none` vs `token` modes; a cloud relay option.

Ideas Shuyi may lack: a query language over scene/state instead of many
fine-grained tools; a measured token/tool-call benchmark of the contract;
progressive disclosure of tools; game-defined tools exposed through the
same contract.

### 6. Godot via MCP, and Solers (a Godot fork)

**Godot MCP servers** — https://github.com/Coding-Solo/godot-mcp (JS, MIT,
6,805 stars, last push 2026-04-16): launch editor, run project in debug,
capture console output and errors, stop, list/analyze projects, create
scenes and nodes, load sprites, export mesh libraries, UID management.
Forks extend it: `youichi-uda/godot-mcp-pro` (162 tools: animation, physics,
particles, shader, input simulation), `tugcantopaloglu/godot-mcp` (157
tools, GDScript and C#), native in-editor servers in GDScript. These are the
baseline the market knows: run + logs + scene editing, little determinism.

**Solers** — https://github.com/brandlll-lee/SolersEngine (C++, MIT, 38
stars, last push 2026-09-05): a Godot 4.7.1 fork with an in-engine agent
module (`modules/solers_ai`), bring-your-own model (Codex OAuth,
OpenAI-compatible, local models), and an MCP-compatible surface.

- Live 2D/3D scene and resource editing through Godot's own UndoRedo,
  importer and debugger; run, pause, step, remote tree, stacks, errors,
  performance, rendered output.
- **State preconditions**: a mutation names the state it was based on, so
  **stale observations cannot overwrite newer work** (optimistic
  concurrency between human and agent).
- **Receipts, checkpoints and session journals** make every mutation
  traceable and recoverable; permissions per tool.
- Long tasks continue across turns and context boundaries, preserving
  "confirmed facts and current intent".
- A deterministic protocol for tracking upstream Godot releases.

Ideas Shuyi may lack: preconditions on mutating tools (based on a scene
revision); a receipt/journal of every agent mutation for undo and audit.

### 7. bevy_mcp_harness

- URL: https://github.com/nchashch/bevy_mcp_harness
- Language: Rust (`rmcp`, Bevy Remote Protocol). License: MIT OR
  Apache-2.0. Stars 5; v0.4 for Bevy 0.20; last push 2026-10-28; ADRs in
  `docs/agents/adr/`.

Agent-relevant features (QA playtesting of any Bevy app, dev builds only,
loopback only):

- Tools: `client_info` (call first), `game_state` (a host-registered
  snapshot hook), `ui_tree`, `screenshot`, `keyboard_input`,
  `gamepad_input`, `mouse_input`, `input_sequence`, `click_node`,
  **`wait_until`**, **`game_assert`**, **`plan_check`**, **`read_guide`**.
- **Screenshots return an entity-to-pixel table**: visible entities
  projected into screenshot pixels (name, center, bounding box, depth),
  nearest first; also standalone as `entities_on_screen`.
- **Token-efficient images**: `crop` and `max_dimension` shape only the
  served view while the full frame stays on disk with a JSON state sidecar;
  **pixel-identical polls answer `unchanged: true`** instead of resending.
- **Render debug views** in the capture (depth, normals, motion vectors,
  wireframe, physics colliders); several views batched in one call.
- **`ui_tree`**: an accessibility-style dump of every UI node with its rect
  in screenshot pixels, text, clickability, hover/press state — "read this
  instead of OCR-ing screenshots".
- **`plan_check`**: pre-flight an intended call sequence against declared
  preconditions ("play before connect", "screenshot with no rendering")
  before sending anything.
- Input goes through the game's **real binding resolution** (mocked
  gamepad entity, dead zones), not by poking state.
- `read_guide` serves the bundled playtest and bug-report playbooks over
  MCP with sections, so a connected agent needs no repo checkout.
- Offscreen/headless mode retargets cameras to an offscreen texture.

Ideas Shuyi may lack: entity boxes in frame_png answers; `unchanged` on
repeated frames; crop/downscale for token cost; a `wait_until` condition
step; `plan_check` preflight; a UI tree with screen rects; guides served
over the contract.

### 8. Rosebud AI (hosted product)

- URL: https://rosebud.ai, https://lab.rosebud.ai
- Proprietary browser platform; 2D/3D (JS, Three.js-based); freemium.
- An in-browser agent ("Rosie") writes physics, animation, characters and
  logic from prompts; "agent mode" turns a description into a playable
  game; templates (e.g. RPG maker); AI art and asset generation; one-click
  web publishing, remixing others' games; their blog covers multiplayer for
  AI-generated games and porting Wesnoth with "amnesiac agents", and a post
  arguing CLI agents are coming for game development.
- Little for coding agents outside their own UI: no public engine contract,
  no determinism or replay story found.

Ideas relevant to Shuyi: instant web publish + remix as a distribution loop
for agent-made games (Shuyi has web export but no hosted share/remix).

### ClaudeEngine (early, noted for its framing)

https://github.com/basedglye/claude-engine (TS, MIT, phase 0). Deterministic
20 Hz sim kernel with seeded RNG and no host imports; "one sim, N hosts"
(offline browser, authoritative server, headless harness); a harness
returning JSON snapshots, event logs, perf and screenshots; a Claude Code
plugin with skill, agents and templates; engine-owned netcode, persistence
and security so agents generate only content. Rule: "every engine feature
must answer: how does an agent observe this working?"

---

### Where Shuyi already stands

Shuyi's contract (start/step/scene/frame_png/events/perf/playtest/
autobalance/replay/docs/explain/lint/check/new/add/import/export/bake/sfx/
doctor/crash/attach), fixed-point determinism, problem codes with
`explain`, skills, templates and multi-target export already match or exceed
most of the field. Only Vitric matches it on deterministic replay +
automated playtest + balancing; only Context matches on a state hash checked
across platforms. No competitor targets Playdate, a text console or GBA/NDS
class hardware, and none has fixed-point (Vitric and Context are
float-deterministic by build settings). Shuyi's `sfx` (procedural sound) is
rare: only ClaudeEngine claims procedural audio.

### Novel ideas Shuyi might lack (ranked by likely value)

1. **Winning recordings as delivery certificates** and as seeds that a
   playtest swarm perturbs (Vitric).
2. **Lookahead playtest strategy** via snapshot/step/score/restore (Vitric).
3. **Model-shaped scene view**: ego-centric relations to the focal entity,
   an ASCII map, and a diff since the last call (Vitric); entity-to-pixel
   boxes alongside frames (bevy harness).
4. **Token economy on frames**: crop, max dimension, `unchanged: true` for
   identical frames (bevy harness); a measured token/call benchmark of the
   contract (Unity-MCP).
5. **A query language over state** instead of more tools (Unity-MCP RQL).
6. **Revisions and preconditions**: observations carry a revision (ForgeAX);
   mutations carry the state they assume and stale ones are refused
   (Solers); a `plan_check` pre-flight of a tool sequence (bevy harness).
7. **`wait_until` / per-tick assertions** as contract steps (bevy harness,
   Vitric).
8. **Declared read/write sets for game systems**, enforced (Vitric).
9. **Engine evolution from agent transcripts**: a skill that mines failed
   agent sessions for engine fixes and discovery gaps (ForgeAX evolve);
   distilling finished games into templates (VibeGame self-evolve).
10. **Multi-agent coordination** inside the engine: roles, a blackboard,
    file territory (Vitric team/turf); adversarial implement/review/play
    agent teams (VibeGame).
11. **VLM verification** of visual layout (VibeGame); render-frame
    capture/replay down to draw calls (ForgeAX).
12. **Art-pipeline fixes for generated art**: palette harmonization,
    procedural normal maps (Vitric); assets as build-time code with stable
    GUIDs (ForgeAX).
13. **Structural 3-way merge** of scene/data files (Context).
14. **Game-defined tools** exposed through the engine's contract, even in
    the built game (Unity-MCP `[AiTool]`).
15. **Per-game test guide** (`play.md`) read before testing (VibeGame).
16. **Hosted share/remix** of web builds (Rosebud).

### Features seen across the field

- MCP server for agents — Vitric, Context, Unity-MCP, Godot MCP, Solers, bevy harness, (Arcane); Shuyi has it
- One contract as CLI + RPC + MCP — Context, ForgeAX (CLI/JSON), Vitric (CLI + HTTP RPC + MCP)
- Whole contract self-description as JSON — Context (`describe --json`), ForgeAX (`help --tree --json`), Unity-MCP (`unity-tool-list`)
- JSON result envelope with stable error codes — Context, ForgeAX (closed error unions), Vitric (path + code + fix hint)
- All errors reported at once with fix hints — Vitric
- Headless run without GPU or window — Vitric, Context, ForgeAX (null RHI), bevy harness (offscreen), ClaudeEngine
- Deterministic fixed-tick simulation with seeded RNG — Vitric, Context, ClaudeEngine
- Canonical state hash / bit-exact replay verification — Vitric, Context (across CI OS matrix)
- Exact snapshot/restore as one primitive for save, replay and search — Vitric
- Frame stepping and input injection by action — Vitric, Context, VibeGame, bevy harness, Solers
- Screenshots for the agent — Vitric (deterministic CPU raster), ForgeAX, VibeGame, Unity-MCP, bevy harness, Solers
- Assertable byte-identical screenshots — Vitric
- Entity-to-pixel table with screenshots — bevy harness
- Token-shaped images (crop, downscale, unchanged flag) — bevy harness
- Semantic scene description for models (relations, ASCII map, diff) — Vitric
- UI tree with screen rects and clickability — bevy harness
- Causal event log — Vitric (`events/recent`), ClaudeEngine
- Live entity query — ForgeAX (Remote), bevy harness (BRP), Unity-MCP (RQL), Solers
- Query language over state — Unity-MCP (RQL)
- Observation revisions / state preconditions on mutations — ForgeAX, Solers
- Plan pre-flight against declared preconditions — bevy harness
- Wait-until conditions and in-game assertions — bevy harness, Vitric
- Render-frame capture and replay down to draws — ForgeAX (RHI-debug)
- Render debug views (depth, normals, colliders) — bevy harness
- Profiler captures for agents — ForgeAX, Solers, Shuyi (`perf`)
- Automated playtest swarm with structured report — Vitric, pico-8-mcp (headless sim), Shuyi (`playtest`)
- Lookahead search playtest — Vitric
- LLM playtesters for clarity/continuity — Vitric (optional), VibeGame (player agent)
- Auto-balance a knob to a target band — Vitric (`balance`), pico-8-mcp, Shuyi (`autobalance`)
- Winning-recording delivery certificate / gate — Vitric
- Declarative rules layer for most gameplay — Vitric
- Declared read/write sets for scripts — Vitric
- Reusable installable gameplay modules — Vitric (12 modules), VibeGame (skeletons)
- Scaffolding from templates — ForgeAX, Context, VibeGame, Vitric, ClaudeEngine, Shuyi (`new`)
- Project files as source of truth, plain text/JSON — Context, Vitric, VibeGame, ForgeAX (`.pack.json`), Solers (Godot files)
- Structural 3-way merge of project files — Context
- Assets as build-time code with stable GUIDs — ForgeAX (ScriptablePack)
- AI image/sprite generation — VibeGame, Rosebud, Vitric (image-to-image normal maps)
- Palette harmonization of generated art — Vitric
- Procedural audio — ClaudeEngine (claimed), Shuyi (`sfx`)
- VLM visual verification — VibeGame
- Hot reload — Vitric (scripts), Unity/Godot bridges (editor), ForgeAX (dev server)
- Skills / agent docs (AGENTS.md, llms.txt, SKILL.md) — ForgeAX (24 skills, AGENTS.md), Vitric (llms.txt, skill), VibeGame (skills, agents), Unity-MCP (generated skills), bevy harness (guides over MCP), ClaudeEngine (plugin)
- Guides served over the contract — bevy harness (`read_guide`), Shuyi (`docs`)
- Progressive tool disclosure — Unity-MCP
- Game-defined tools in the contract, also at runtime — Unity-MCP (`[AiTool]`), bevy harness (custom BRP methods with preconditions)
- Multi-agent roles and coordination — Vitric (team/turf/blackboard), VibeGame (8-role adversarial team)
- Engine improvement from agent traces — ForgeAX (evolve skill), VibeGame (self-evolve)
- Mutation receipts, checkpoints, journals — Solers
- Bring-your-own model inside the editor — Solers, Rosebud (built-in agent)
- Human dashboard beside agents with conflict detection — VibeGame
- Doctor / toolchain check — Context (`doctor --target all`), Shuyi (`doctor`)
- Multi-target packaging — ForgeAX (web, WeChat, Steam, Deck, Switch), Context (Linux/Windows/macOS/web), Vitric (Linux/Windows), Shuyi (desktop, web, Playdate, Deck, text console)
- Token-efficiency benchmark of the agent contract — Unity-MCP, ForgeAX (stated goal)
- Hosted publish and remix — Rosebud

### Sources

- https://github.com/BlackBearCC/vitric (README, llms.txt)
- https://github.com/ForgeAX/forgeax-engine (README, skills/forgeax-engine-evolve)
- https://github.com/IvanMurzak/Context-Engine
- https://github.com/tettethu/VibeGame (README, src/agents/player.md, src/.vibegame/play.md), https://arxiv.org/abs/2610.33106
- https://github.com/IvanMurzak/Unity-MCP, https://github.com/CoplayDev/unity-mcp
- https://github.com/Coding-Solo/godot-mcp, https://github.com/youichi-uda/godot-mcp-pro
- https://github.com/brandlll-lee/SolersEngine
- https://github.com/nchashch/bevy_mcp_harness
- https://github.com/basedglye/claude-engine
- https://www.rosebud.ai, https://lab.rosebud.ai/blog/cli-agents-are-coming-for-game-development, https://lab.rosebud.ai/engineering


## Part 4: Mainstream engines


Scope: agent integrations of Godot, Unity, Unreal, Roblox Studio, Bevy, Phaser, Defold, LÖVE,
PICO-8/TIC-80, GameMaker. Sources are docs pages, READMEs and GitHub search, read on
2026-11-28. Tool counts are the projects' own figures, not checked. No downloaded code was run.

### The common shape

Nearly every integration has the same shape. An MCP server (Python, Node or Rust) talks over
WebSocket or HTTP to a plugin running inside the **editor**. The plugin calls the editor's API.
State is seen through hierarchy and property dumps, console logs and viewport screenshots.
The running game is a second process, usually reached through a debug bridge. Nothing here is
deterministic. Play runs on wall-clock time, "step" means stepping one rendered frame in the
debugger, and two runs of the same input timeline aren't promised to match. The common pain
points are tool lists too large for the context (each vendor now has a lazy-discovery answer),
long calls hitting client timeouts, and no undo for file-level writes.

---

### Godot

**Official:** nothing for agents. The Godot Foundation's 2026 contribution policy bans
autonomous-agent and vibe-coded PRs to the engine (news coverage; official text not checked).
I found no official llms.txt. A docs MCP project notes that docs.godotengine.org sits behind a
Cloudflare challenge, so agents can't fetch the docs directly. Community docs servers fill that
gap (godot-mcp-docs on PyPI, an Algolia docs MCP).

**Community MCP servers** (the asset library lists more than eight): hi-godot/godot-ai, the best
documented, with 46 tools and 120+ ops; hybridindie/godot-mcp (175 tools, only the inspection set
on by default); NPGameDev Godot MCP Toolkit (`discover_tools` turns on tool groups as needed);
IvanMurzak Godot-MCP (C#, shares a backend with his Unity-MCP); Godot MCP Pro (paid).

godot-ai's operations (docs/TOOLS.md):
- **Scene and nodes:** `scene_get_hierarchy`, `node_get_properties`, `node_find`, `node_create`,
  `node_set_property`, `batch_execute`, signals, autoloads, the input map, editable children.
  Scene and node edits go through the editor's undo.
- **Scripts:** `script_create`, `script_patch` and `script_attach`. GDScript is parse-checked and
  hot-reloaded. C# is handled as text only, with no compiler errors. `find_symbols` outlines a file.
- **Play:** `project_run` returns `game_status` (live, not_live, launching, break). There's a stop
  op, and `editor_state` mirrors whether the game is playing.
- **Input injection:** `game_manage`. It covers actions, gamepad, keyboard and mouse.
  **`input_sequence`** runs a frame-timed input timeline in one call. `suspend`, `resume` and
  `next_frame` step frames through the debugger.
- **Logs:** `logs_read` reads the plugin, game and editor buffers. It uses run IDs and cursors for
  incremental polling, and `include_details` adds stack traces and error trees. **Write responses
  carry `diagnostics` and "new error" doorbells**, so the agent learns of an error without polling.
- **Screenshots:** `editor_screenshot` captures the 2D or 3D editor viewport, a camera render or
  the running game. It can save to `res://` and return only metadata. Optional "vision routing"
  replaces the image with a text description.
- **Performance:** `monitors_get` and a `godot://performance` resource. There's no profiler tool.
- **Tests:** `test_run` and `results_get` run GDScript test suites.
- **Assets:** import settings get and set (with revision checks), reimport and filesystem ops that
  refuse unsafe cases. It builds `sprite_frames_create`, `tileset_create_atlas` and
  `physics_shape_generate`. Resource inspection has depth and size limits.
- **Domains:** tilemaps, tilesets, navigation, animation (including AnimationTree state machines and
  blend trees), materials and shaders, audio buses, particles, UI and themes, cameras.
  `api_manage get_class` gives a class reference.
- **Safety:** connections use rotating local credentials, writes stay inside the project, and
  `project.godot` and `.godot/` are off limits.

**GDScript LSP:** the Godot editor serves a language server on a local port. A few small projects
(madewithscience/godot-lsp-mcp) hand its diagnostics to agents. Most servers parse-check scripts
themselves instead.

**Export:** none of the servers I read lists an export or build tool.

### Unity

**Official:** the AI Assistant package (Unity 6+, still beta; the "Unity AI" brand is being
retired). It has three parts:
- **In-editor Assistant** with Ask, Plan and Agent modes. Agent mode creates assets and changes
  GameObjects, and the user approves every change. Plan mode writes a step plan for the user to
  approve first.
- **Generators:** Sprite Generator (text or reference image), Sound Generator, Animation Generator
  (text or video), audio editing in plain language, materials and cubemaps. Every generated asset
  is tagged as AI-made.
- **Unity MCP server** (outside-in): Cursor, Claude Code, Codex, Gemini and others drive the
  editor. Unity's example has the agent read the console and the scripts and fix a null reference.
  Custom tools are C# methods registered as MCP tools. The docs I read don't list the tools. One
  Unity page says it's free; another says it needs a subscription.

**Community** (very large):
- CoplayDev/unity-mcp: about 16k stars, about 50 tool entry points. Scenes, GameObjects, C#
  edits checked with Roslyn, assets, tests, profiling, builds, VFX, animation and UI tool groups,
  asset generation, routing between several editor instances, a hosted server with auth, and an
  "Autopilot" automated game tester.
- IvanMurzak/Unity-MCP: about 4.7k stars. It ships skills, an MCP server and a CLI. One attribute
  turns any C# method into a tool, and the README pitches it as a full develop-and-test loop.
- AnkleBreaker-Studio/unity-mcp-server: 268 tools, including builds, the profiler, Shader Graph,
  NavMesh and multiplayer play mode.
- Others: FunplayAI (execute_code, input simulation, screenshots, play-mode automation) and
  isuzu-shiranui (the editor serves MCP over HTTP itself, plus a CLI).

### Unreal

**Official:** Unreal MCP, an experimental plugin in Unreal Engine 5.8 that embeds an MCP server in the
editor. It came to UEFN in August 2026.
- **Areas covered:** spawning and editing actors, Blueprints and Widget Blueprints, materials,
  MetaSounds, PCG, Niagara, Sequencer, Slate widget inspection, profiling (CSV, the GPU profiler,
  stats) and automation tests. `ImportFile` imports textures, meshes, sounds and data or curve
  tables. Tools can return images and audio, with a "dump media to disk" option. `ExitEditor` lets
  the agent restart the editor.
- **Lazy tool discovery:** `tools/list` returns four meta-tools (`list_toolsets`,
  `describe_toolsets`, `describe_tools`, `call_tool`) instead of every schema.
- **Access modes:** `AIAccessMode` Read, Write or Execute maps to MCP's `readOnlyHint`, so the
  client knows when to ask the user.
- **Extension:** toolsets in Python or C++ (`AICallable` functions in a shared Toolset Registry
  that other AI features also use). **Agent skills are first-class**: a `UAgentSkill` class or a
  `SKILL.md` folder.
- **Instance identity:** the `initialize` result says which editor the agent reached.
- **Cooked builds:** only `AIRuntimeCallable` tools are exposed there, a runtime tool surface.
- **Limits:** calls run one at a time on the game thread, the transport is HTTP or SSE only, the
  server listens on loopback with no auth, there are no prompts, and Claude Code's 120 s timeout
  means long work is split up or reports progress.

**Community:** chir24/unreal_mcp, flopperam (hosted or local), db-lyon/ue-mcp (30 category
tools), unreal-engine-mcp (Remote Control API plus editor Python, no C++ to compile) and unrealmcp
(280 commands). They add Play-In-Editor control, Python exec, log reads and screenshots.

### Roblox Studio (mainstream for agents, so included)

**Official:** an MCP server built into Studio, switched on from Assistant. Roblox has moved its
work from the open-source `studio-rust-mcp-server` to the built-in one.
- **Playtests:** the agent starts and stops them, reads the mode with `get_studio_mode`, and reads
  playtest logs with `get_console_output`.
- **Teleports:** playtest automation follows a player across places, so the agent reads the other
  server's output without publishing.
- **Playtest subagent (beta):** a playtest subagent in Assistant plays the game through MCP tools
  that include input simulation. Roblox warns that it can report "Pass" when other evidence shows
  a failure.
- **Community:** robloxstudio-mcp runs solo and multi-client playtests and takes screenshots.

### Bevy

**Engine side:** the Bevy Remote Protocol (BRP), JSON-RPC over HTTP from `RemotePlugin`.
- **World access:** query, get, insert and remove components; spawn and despawn; resources;
  reparenting; `rpc.discover`; registry and schema queries.
- **bevy_brp_mcp** (natepiano/bevy_brp; versions follow Bevy's):
  - `brp_list_bevy` finds apps and examples, and `brp_launch` starts one with logging.
  - `world_query` and `world_find_entities_by_name` (exact, prefix, suffix or contains).
    `world_mutate_components` edits by **mutation path**, and `world_trigger_event` fires events.
  - `world_get_components_watch` streams component changes.
  - **`brp_type_guide`** returns spawn and insert examples and the mutation paths for a type, so the
    agent learns the type's shape before it writes.
  - `read_log`.
  - **bevy_brp_extras** adds screenshots, including crops to a named entity or UI node; keys and
    typing; mouse; macOS trackpad gestures; analog gamepad axes and buttons; window title;
    diagnostics (FPS and frame time); and shutdown.
  - **`brp_list_agent_tools` and `brp_execute`** expose BRP methods the app itself defines as
    agent tools with JSON schemas.
- **Others:** nchashch/bevy_mcp_harness is a harness to inspect and playtest Bevy apps. There are
  several small bevy-mcp repos.
- **Gaps:** Bevy has no official MCP, AGENTS.md or llms.txt as far as I found. There's no
  deterministic stepping beyond what an app builds itself.

### Phaser and the web

- **Phaser Editor MCP server** (official, ships with Editor v5, `@phaserjs/editor-mcp-server`).
  It edits scenes and content in a running editor.
- **Phaser Game Agent** (June–July 2026, official): it builds a whole playable browser game, with
  code, art and sound, from one sentence. It runs acceptance tests before it publishes. Its MCP
  setup works with Claude Code, Cursor, Codex and Gemini.
  - **Phaser AE:** a "verb-based component API" built for how an agent reasons, with collision
    and pooling hidden away.
  - **Component library:** games are assembled from known-good, capability-named components. A
    person plays each new game before its parts join the library.
  - **Sandbox:** each build runs in a prebuilt sandbox.
- **Skills:** many community skill packs (phaser-core, phaser-arcade-physics,
  phaser-best-practices). I found no official Phaser llms.txt.
- **General web:** agents drive the game through browser automation (Playwright or Chrome MCP),
  reading the DOM and console and taking screenshots.

### Defold

**Official stance:** "interfaces over protocols". The `defold.com/manuals/ai-agents` manual says
Defold doesn't need an MCP server and doesn't ship one or audit the community ones. It provides:
- **Editor HTTP API** described by `/openapi.json`: editor commands, build results, console output,
  reference search `/ref`, scene previews, preferences and editor-script routes.
- **Engine service and the official Automation Bridge extension:** live debug state, input
  injection, screenshots and operations an extension defines, on a running game.
- **Bob CLI:** builds, reports and bundles.
- **Docs for agents:** **`llms.txt`**, an index, and **`llms-full.txt`**, one file for offline RAG.
- **Project files** in text formats that agents can edit.
- **Guidance:**
  - Sort tools into **privilege tiers**: read-only, verification, modification, and privileged
    (`/eval` and external commands).
  - Keep the editor token out of prompts and logs.
  - Deletes, dependency changes and publishing need approval.
  - Run **bounded repair loops** with acceptance criteria, timeouts and a maximum number of tries.
  - AGENTS.md and skills belong to each project.

**Community:** several defold-mcp servers (35+ tools in 11 domains), and mcp-defold, which builds,
launches and playtests through an in-game debug bridge.

### LÖVE

Almost nothing. GitHub has one demo repo (love-mcp-demo). GameCodex (a docs and workflow MCP for
29 engines) covers LÖVE. Agents use LÖVE as plain Lua with the shell: run `love .`, read stdout.

### PICO-8 / TIC-80

- **EBonura/pico8-mcp-server:** token counting, code analysis, validation, minification and
  cart comparison through shrinko8, plus docs resources.
- **nutshot2000/pico-8-mcp** (a fork): **headless simulation, screenshots, sprite, sfx and music
  authoring, and "balancing" games**. It's the closest thing found to Shuyi's
  playtest/autobalance/sfx.
- **slyi/pico8MCP:** an adapter for PICO-8 Education Edition, with CI that needs no admin rights.
- **TIC-80:** no MCP server found.
- **The real advantage here:** the fantasy console's hard limits (token, sprite and sound budgets)
  give agents a clear target to check against.

### GameMaker

- **Official:** nothing.
- **yearningss/gamemaker-mcp:** 225 tools, GML static analysis, refactoring and automated builds.
- **mehdivijeh/gamemaker-mcp** (macOS): edits scripts, objects and rooms, builds and runs through
  Igor, and controls the running game live (variables, instances, input, screenshots).
- **Others:** Petah/gamemaker-mcp (offline GML docs search), dcc-mcp-gamemaker (sprite frame
  import through gm-cli), GameCodex.

### Engines with official agent files

| Engine | Official MCP | Official skills | llms.txt | Official AGENTS.md |
|---|---|---|---|---|
| Unreal | yes (5.8, experimental) | yes: `SKILL.md` and `UAgentSkill` | not found | no |
| Unity | yes (Assistant package, beta) | no (the community IvanMurzak pack has some) | not found | no |
| Roblox | yes (built into Studio) | no | the docs serve `.md` copies of pages (`create.roblox.com/docs/studio/mcp.md`) | no |
| Phaser | yes (Editor MCP, Game Agent) | community only | not found | no |
| Defold | no, on purpose (HTTP and OpenAPI instead) | no; left to projects | **yes**: `llms.txt` and `llms-full.txt` | left to projects |
| Godot, Bevy, GameMaker, LÖVE, PICO-8 | no | no | no | no |

---

### Capabilities an agent gets in at least one mainstream engine

Legend: **[match]** a headless deterministic 2D Rust engine can match it easily. **[beat]** such
an engine can do it better because of determinism, a headless run or data-first design. **[n/a]**
doesn't apply or is hard.

1. **Scene tree / hierarchy dump**: Godot, Unity, Unreal, Roblox, Bevy (query), GameMaker. **[beat]**
   A plain-data scene from the rules is exact and stable across runs, not an editor's view.
2. **Entity / component query by name or type**: Bevy (`world_find_entities_by_name`, `world_query`),
   Godot (`node_find`), Unity. **[match]**
3. **Property / component edit, including by mutation path**: all; Bevy edits by path. **[match]**
   In Shuyi, edits are commands, so an edit can be replayed.
4. **Type and schema discovery before writing** (`brp_type_guide`, `api_manage get_class`):
   Bevy, Godot. **[beat]** `docs` and `explain` at the game's pinned engine revision.
5. **Batch execution of several writes in one call**: Godot (`batch_execute`). **[match]**
6. **Editor undo for agent edits**: Godot, Unity, Unreal. **[beat]** Replay and reset make every run
   reversible.
7. **Screenshots of the viewport or game**: all except LÖVE. **[beat]** `frame_png` comes from a
   headless render of a known step, so the image is the same on every run.
8. **Screenshot cropped to an entity or UI node**: Bevy extras. **[match]** Crop from the scene's
   bounds.
9. **Vision routing (image replaced by a text description)**: Godot (godot-ai). **[beat]** The
   scene and text-console target are already text.
10. **Input injection (keys, mouse, gamepad, analog axes, gestures)**: Godot, Bevy, Defold, Unity
    (community), Roblox, GameMaker. **[beat]** Inputs per step go straight into the simulation,
    with no OS events.
11. **Frame-timed input timeline in one call**: Godot (`input_sequence`). **[beat]** An input list
    per step is the replay format itself, and it gives the same result on every run.
12. **Play / stop / play-mode status**: all editors. **[match]**
13. **Pause / step one frame**: Godot (debugger suspend, resume, `next_frame`). **[beat]** `step N`
    is exact and deterministic, and runs faster than real time.
14. **Console and log reads with cursors, run IDs and stack traces**: Godot, Unity, Roblox, Bevy,
    Defold. **[match]** `events` and `crash`. Adding cursors and run IDs is worth copying.
15. **Error doorbells on write responses (diagnostics pushed with each write)**: Godot.
    **[match, worth copying]** Attach `lint` and `check` problem codes to each `add` and `new`
    answer.
16. **Performance monitors (FPS, frame time)**: Godot, Bevy, Unity, Unreal. **[beat]** `perf` with
    deterministic step costs and per-target budgets (Playdate and others) checked against them.
17. **Full profiler (CPU/GPU traces, CSV)**: Unreal, Unity (community). **[n/a / match]** CPU only.
18. **Script edit with parse or compile diagnostics**: Godot (GDScript checked, LSP), Unity (Roslyn),
    GameMaker (GML static analysis). **[match]** cargo check and the engine lint give diagnostics as
    problem codes.
19. **Test runner**: Godot (`test_run`), Unity, Unreal (automation tests). **[beat]** Deterministic
    replays and golden scenes work as tests, with no flaky timing.
20. **Agent playtesting (a subagent plays the game and returns pass or fail)**: Roblox (beta, which
    warns of false "Pass"), Unity community (Autopilot), mcp-defold, PICO-8 fork. **[beat]** A
    `playtest` whose result can be replayed and checked against state, not a model's opinion.
21. **Headless simulation for balancing**: PICO-8 fork only. **[beat]** `autobalance` runs many
    seeded runs faster than real time. Mainstream engines can't do this deterministically.
22. **Multiplayer or multi-client playtest**: Roblox (teleports, multi-client in community).
    **[n/a for now]**
23. **Asset import with import settings**: Godot, Unreal (`ImportFile`), Unity, GameMaker.
    **[match]** `import` and `bake`. Formats are plugins, and the text source is the truth.
24. **Building derived assets (sprite frames, tileset atlases, collision shapes)**: Godot.
    **[match]** `bake`.
25. **Generative assets (sprites, sound, animation from text)**: Unity (official generators, with
    AI-made tags), Phaser Game Agent, Unity community. **[match]** `sfx` makes procedural sound from
    parameters, which is deterministic, licence-clean and needs no model. Tagging where each
    asset came from is worth copying.
26. **Build / export / package**: Unity, Unreal, Defold (Bob), GameMaker (Igor), Unity community.
    **[beat]** `export` to desktop, web, Playdate, Steam Deck and text console from one command.
27. **Project scaffolding**: GameCodex, Phaser Game Agent. **[match]** `new`, templates and `add`.
28. **Docs search and references for agents**: Defold (`llms.txt`, `llms-full.txt`, `/ref`),
    Roblox (`.md` copies of pages), Godot community docs servers, GameMaker docs MCP. **[beat]**
    `docs` searches at the game's pinned engine revision, and `explain` covers problem codes.
29. **Official agent skills**: Unreal (`SKILL.md` and `UAgentSkill`), Unity community (IvanMurzak),
    Phaser community. **[match]** The skill pack already exists.
30. **Lazy tool discovery and tool groups**: Unreal (four meta-tools), Godot Toolkit
    (`discover_tools`), hybridindie (only inspection on by default), CoplayDev (tool groups).
    **[match]** Shuyi's contract is small (about 25 tools), so it doesn't need this yet.
31. **Tool access modes (read, write, execute mapped to `readOnlyHint`)**: Unreal; Defold
    recommends privilege tiers. **[match, cheap and worth copying]**
32. **Instance identity and routing between several editors**: Unreal (`initialize` reports the
    instance), CoplayDev (multi-instance). **[match]** `attach` and `link` say which build the
    session reached.
33. **Game-defined tools exposed to agents**: Bevy (`brp_list_agent_tools` and `brp_execute`),
    Unity (C# attribute), Unreal (`AICallable`), Godot (`custom_manage`), Defold (extensions).
    **[match, worth considering]** A game registers its own debug commands as contract tools.
34. **Runtime tools in shipped or cooked builds**: Unreal (`AIRuntimeCallable`), Defold Automation
    Bridge. **[match]** `attach` to a debug build.
35. **Arbitrary code execution (Python or C#, `/eval`)**: Unreal community, Unity community, Defold
    (privileged tier). **[n/a on purpose]** The pure core, and commands as the only way to change
    state, argue against it.
36. **Streaming watches of component changes**: Bevy (`world_get_components_watch`). **[beat]**
    Diff the scene between steps, or read `events`.
37. **Write sandboxing and credentials (project-only writes, rotating tokens, token kept out of
    logs)**: Godot (godot-ai), Defold guidance. **[match]**
38. **Bounded repair loops (acceptance criteria, timeouts, maximum tries)**: Defold guidance,
    Phaser Game Agent acceptance tests. **[match]** Put it in the skill pack.
39. **Agent-oriented API design (a small verb API, a library of known-good components)**:
    Phaser AE. **[match]** Close to Shuyi's templates and `add` modules. Making a part reusable
    only after a person has played it is worth noting.
40. **Fantasy-console budgets as a checkable target (tokens, sprites, sound)**: PICO-8 MCP.
    **[beat]** Per-target budgets in the target profiles, such as Playdate, checked by
    `check` and `perf`.
41. **Install and health check**: none of the mainstream tools has it as a tool. **[beat]**
    `doctor`.
42. **Deterministic replay of a whole session**: none found in any mainstream integration.
    **[beat, unique]** `replay`.

### The largest openings for Shuyi

- **No mainstream integration is deterministic.** Step, input timelines, tests and playtests all
  run on wall-clock time in an editor. `step`, `replay`, `playtest` and `autobalance` on a
  fixed-point core have no mainstream equal. Only a niche PICO-8 fork comes close.
- **Every mainstream integration depends on an editor GUI.** Unreal's calls queue one at a time on
  the game thread, and Unity and Godot need the editor open. Shuyi's contract runs headless and in
  CI.
- **Ideas worth copying:**
  - error doorbells and diagnostics on write answers (Godot);
  - read, write and execute access modes (Unreal and Defold);
  - game-defined agent tools (Bevy, Unreal);
  - cursors and run IDs on logs (Godot);
  - crops of a screenshot to an entity (Bevy);
  - a published `llms.txt` and `llms-full.txt` for the docs (Defold);
  - tags on generated assets saying where they came from (Unity);
  - bounded repair loops in the skill pack (Defold).
- **A warning from Roblox:** an AI playtester's "Pass" can be wrong. Deterministic checks against
  state are the selling point.

### Sources

- godot-ai: https://github.com/hi-godot/godot-ai and docs/TOOLS.md
- Godot asset library MCP listings (5050, 5245, 5375, 4961 and others); hybridindie/godot-mcp
- Godot AI contribution policy coverage: thenewstack.io/godot-bans-ai-coding-agents, gamingonlinux.com 2026/07
- madewithscience/godot-lsp-mcp (GitHub search)
- Unity: unity.com/blog/unity-ai-mcp-how-to-get-started; docs.unity3d.com com.unity.ai.assistant 2.11 MCP overview and generator-assistant; com.unity.ai.generators
- CoplayDev/unity-mcp, IvanMurzak/Unity-MCP, AnkleBreaker-Studio/unity-mcp-server, FunplayAI/funplay-unity-mcp, isuzu-shiranui/UnityMCP
- Unreal: dev.epicgames.com/documentation/en-us/unreal-engine/unreal-mcp-in-unreal-editor; fortnite.com/news/unreal-mcp-is-now-available-in-uefn; chir24/unreal_mcp, db-lyon/ue-mcp, flopperam/unreal-engine-mcp
- Roblox: create.roblox.com/docs/studio/mcp; devforum "Studio Assistant & MCP Playtest Agent"; Roblox/studio-rust-mcp-server
- Bevy: docs.rs/bevy_brp_mcp (0.23.0); natepiano/bevy_brp; nchashch/bevy_mcp_harness
- Phaser: docs.phaser.io/phaser-editor/ai/mcp-server; phaser.io/news/2026/06/phaser-game-agent; phaser.io/news/2026/07/phaser-game-agent-mcp-setup
- Defold: defold.com/manuals/ai-agents
- PICO-8: EBonura/pico8-mcp-server, nutshot2000/pico-8-mcp, slyi/pico8MCP
- GameMaker: yearningss/gamemaker-mcp, mehdivijeh/gamemaker-mcp, Petah/gamemaker-mcp, dcc-mcp/dcc-mcp-gamemaker
- LÖVE: pinguimcartola/love-mcp-demo; GameCodex (gamecodex-d60883.gitlab.io)
