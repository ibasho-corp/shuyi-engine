---
id: "3474"
title: "A running debug build answers its scene, its game events and its sounds over the live link, so an attached session reads the real game as a headless one does"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3474 — The scene, events and sounds over the live link

## Context

An MCP session attached to a running build (2560, done) answers `scene`
with the frame's text and the limit "no scene over the link", and
`events` with nothing. 2521 and 2560 left the game's scene, events and
sounds out "until an agent needs them". The game's own window is where
an agent checks what only the window shows (timing, the real renderer,
a person's play beside it), and there it is blind to the state.

- **Godot** (remote scene tree), **Bevy** (BRP `world_query`), **Unity**
  and **Unreal** all read the running game's objects.
- **Unreal** exposes `AIRuntimeCallable` tools in cooked builds; the
  **Defold** Automation Bridge reads live debug state.

The scene is built today by the game's tool program from a `Harness`
(`Headless::with_scene(impl Fn(&Harness<G>) -> Result<Scene, String>)`,
`crates/cli/src/contract/session.rs`; Hello, Grid's `tools::scene`
reads `h.screen::<StageScreen>()` and `h.ctx()`). A running build has no
Harness and no `shuyi-cli`. So the scene's builder must take what both
have, the `Game`, and live where both can call it.

Amended 2026-12-22 (audit): short-path (`BasicGame`) games get the scene
and events hooks too, and Snake moves onto them.

## Nick input

None.

## Scope

**In:**
- **A scene hook on the start:** `Start::with_scene(impl Fn(&Game<G>) ->
  Option<SceneJson> + 'static)` in `shuyi-platform` (`crates/platform/src/app.rs`;
  `Start` is `#[non_exhaustive]` with builders, ADR-0039), kept by `App`
  only in builds with the `link` feature. `SceneJson` (new, in
  `shuyi_platform::link`): `screen`, `kind`, `text`, `data` as JSON
  text (a `String`, so `shuyi-platform`'s `no_std` core needs no
  `serde_json::Value`).
- **`Headless` reads the same hook:** `Headless::with_scene_of_start`
  builds the session's `Scene` from the start's hook over the Harness's
  game, so a game writes its scene once. `with_scene` stays for games
  that keep their own.
- **Events and sounds:** `Start::with_events(impl Fn(&Game<G>) ->
  Vec<String>)` the same way; the sounds come from `App`'s own audio
  log of the frames since the last read (the Harness's `audio_log`
  equivalent in `App`, step 1 finds it).
- **Link requests** (`crates/platform/src/link.rs`, `VERSION` + 1):
  `Request::Scene` (the hook's answer for the frame shown last, or why
  not: no hook, no stage open), and `Request::Events { since }` and
  `Request::Sounds { since }` with cursors and `next`, as `Log` has.
  Each only reads (ADR-0047 stays true).
- **The attached session** (`crates/cli/src/mcp/attached.rs`): `scene`
  answers the build's scene (with `path` and `shape`: `shape` refused
  with a limit, the build has no schema), `events` and `step` the
  build's events and sounds; the limits "no scene over the link" and
  "no events over the link" go when the build answers them. `shuyi
  attach` gains `--scene` and `--events-since N`.
- **Hello, Grid and the grid template** move their scene and events
  builders onto the start (`hello_grid::start()`, the template's
  `lib.rs`), so their tool programs and their windows answer the same.
  The template's scene goes on the hook through whichever tools it has
  when this is worked (`BasicTools`, or its own `impl GameTools`).
- **Short-path games:** `BasicTools::with_scene` and `with_events`
  (3465, done) give them a scene and events headless; snake and trails
  use them. `BasicGame` gains a scene hook and an events hook beside
  `crash_record`, kept only with the `link` feature, which
  `BasicGame::start` passes to `Start`. The game keeps one typed function
  (`fn(&S) -> (String, D)`) that both `BasicTools` and the hook call, so
  `scene --shape` still has its schema; `Game::screen` finds `S`. Snake
  moves onto it here.
- **Either order with 3469:** if 3469 is done, `until` and `checks` work
  over the link on this scene, counting the build's frames; if not,
  nothing to do (3469 is told so). 3480's `watch` stays headless.
- **Either order with 4544:** if 4544 is done, the `Scene`, `Events` and
  `Sounds` requests join the batch `attach::played` sends
  (`Connection::ask_all`), so they describe the frame the status and the
  text do; if not, nothing to do (4544 puts them in its batch). The
  reason: `played` (`crates/cli/src/contract/attach.rs`) reads each
  answer before it sends the next request, so three more requests in the
  same style would come from three later frames.
- **From 3467 (done):** the attached session's `answer: "new"`
  covers only the log (`Attached::take_log`,
  `crates/cli/src/mcp/attached.rs`). With the scene, events and sounds
  over the link, it covers them as the headless session does, through
  the same `Carried` (`crates/cli/src/mcp/news.rs`).
- An ADR amending ADR-0047's consequences: the link reads the game's
  scene, events and sounds, still never changes anything.
- Docs: `docs/contract.md` (*Attaching to a running build*, the table
  *A session over the link*), the `shuyi-test` skill.

**Out (do not do):**
- The web build and the LAN (2522).
- Frame items and boxes over the link (3468 refuses them there).
- Pushing changes to the client between calls (a watch over the link):
  write a ticket when an agent needs it.
- Any write over the link (2356's commands aside).
- Moving the grid template's tools onto `BasicTools` (3762 does it).

**Estimated size:** about 1,600 lines (code 750, tests 630, docs 220).

**Split:** past 1,000 lines, split off events and sounds (their
requests, cursors and the session's `events`) into a ticket of their
own, keeping the scene here.

## Implementation steps

1. Read `crates/platform/src/app.rs` (`Start`, `App`), `link.rs`
   (`Request`, the listener), `crates/cli/src/mcp/attached.rs`,
   `contract/session.rs` (`Headless`, `with_scene`, `with_events`),
   `contract/attach.rs`, Hello, Grid's `tools.rs` and `lib.rs`,
   ADR-0047 and ADR-0084.
2. The ADR.
3. `SceneJson`, the start hooks, `App` keeping them under `link`.
4. `Headless::with_scene_of_start`; Hello, Grid and the template moved.
   `BasicGame`'s two hooks, and Snake onto them.
5. The link requests and `VERSION`.
6. The attached session and `attach` flags.
7. Schemas, docs, skill. Gates.

## Acceptance criteria

- [ ] Hello, Grid's link test build, attached and stepped into the
      stage: `scene` answers the same `data` as a headless session
      given the same script (a test compares them).
- [ ] `events` over the link answers the stage's events since the last
      read; a second read with `since` = `next` answers none.
- [ ] A build without a scene hook answers `scene` with a limit naming
      `Start::with_scene`.
- [ ] Snake's link test build answers the same scene data as its
      headless session.
- [ ] `cargo xtask check-layers` passes: `shuyi-platform` gains no
      `shuyi-cli` edge.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `SceneJson` round trip; the requests' JSON lines; cursors.
- Integration: the link tests beside 2521's and 2560's
  (`crates/cli/src/mcp/attached/tests.rs`, the platform's link tests);
  Hello, Grid's headless scene unchanged (its snapshot).

## Completion notes
