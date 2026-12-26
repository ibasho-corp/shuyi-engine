---
id: "2882"
title: "`docs/platform-backends.md` says how a backend sends the other mouse buttons and the modifiers, and MCP clients are told `verify --guide`, `patch` and playtest's `time`"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2882 — `docs/platform-backends.md` says how a backend sends the other mouse buttons and the modifiers, and MCP clients are told `verify --guide`, `patch` and playtest's `time`

## Context

Found by the retro of PRs #838–#941 (2026-12-14, report 4.3). Two homes
of the docs map (`docs/README.md`) fell behind the code that changed
under them.

**What a platform backend must do.** Its home is
`docs/platform-backends.md` (the map's row "What a platform backend must
do"). Four tickets of 2026-12-13 changed the input a backend sends, under
ADR-0213 (`docs/adr/0213-the-mouses-other-buttons-and-the-modifiers-are-keys.md`,
amending ADR-0134):

- 2415 (#902): the right and middle buttons are keys (`MouseRight`,
  `MouseMiddle`), sent as `RawInputEvent::Down` of the key for a press
  inside the frame and `Up` for its release wherever it happens, by the
  primary button's rules; `Shift`, `Ctrl` and `Alt` are keys of their
  own, either side's, let go with their last side; a modifier or a mouse
  button goes down as a plain chord, never shifted (ADR-0213 §§1–4;
  `crates/app/src/keys.rs`, `to_key` about line 115, `last_sides` about
  line 190, `ordered` about line 210);
- 2419 (#912): the back and forward buttons (`MouseBack`,
  `MouseForward`) are read beside macroquad: on the web by the engine's
  `shuyi_mouse` plugin, on Windows by `GetAsyncKeyState`, and on Linux
  and macOS not at all (`crates/app/src/pointer.rs`, module doc, lines
  1–30);
- 2421 (#938): a frame's keys and mouse buttons go in one stream, in the
  order they happened, so a modifier let go after a click in the same frame
  comes after it; the pointer's place first, the wheel last, then the
  characters typed; a backend that knows only each frame's sets falls
  back to every release before every press (`keys.rs`, the comment
  above `merge`, about lines 320–345, `merge` at about line 361, and
  `from_sets`);
- 2420 (#927): the key bindings screen takes a bare modifier on its
  release (ADR-0217); nothing a backend sends changed for it.

`platform-backends.md`'s `poll_input` (lines 283–321) still says keys
come "with Shift in the chord" and only the primary button points (lines
287–289, 304–317): it names none of the other buttons, the modifiers as
keys, or the one ordered stream. A backend written from it (`shuyi-playdate`
has no mouse, but input over winit or a console's backend will read one)
would drop them.

**Why it slipped, and the class:** the docs rule `platform-boundary`
(`tools/docs-rules.ron`, lines 118–126) fires only on
`crates/platform/src/platform.rs` and `crates/platform/src/app.rs`, the
trait and the loop. What a backend sends is shown by the reference
backend's input readers, `crates/app/src/keys.rs`, `pointer.rs` and
`pads.rs` and their folders, which the four PRs changed and no rule
watches. The class is every change to how `shuyi-app` reads input; the
guard is the rule's triggers covering those files.

**What an MCP client is told.** The tool contract's homes are
`docs/contract.md` and the schemas (the map's row "The tool contract"),
and, as the `document` skill says, each tool's description in
`crates/cli/src/mcp.rs`. Two things a client reads are behind:

- The server's `INSTRUCTIONS` (`crates/cli/src/mcp/server.rs`, lines
  80–98), the first text a client gets, names the session tools,
  `explain` and `docs`, and not `verify`'s `guide` (3475, #908: "read it
  first", as the `verify` tool's own description says,
  `crates/cli/src/mcp.rs` `VERIFY`, about line 1234), nor `patch`
  (3773, #919), the way to edit a data file against its hash. The docs
  map names no home for `INSTRUCTIONS`.
- 3785 (#935) gave `playtest` a `time` input (stop after that many
  seconds; `crates/cli/schemas/playtest.input.json`, line 69;
  `docs/contract.md`, line 624). Its description (`mcp.rs`, about line
  1379) still says each bot "plays `tries` tries", while
  `autobalance`'s names its `time`. A client does see `time` in the
  input schema (`tool_listing` keeps the input's descriptions; only the
  output schema is compacted, `mcp.rs` about line 1491), so this one is
  a wrong sentence, not a hidden field.

Amended 2026-12-22 (audit): the lookups and the finish line come first in
`INSTRUCTIONS`, and the text's length is left to the ticket that caps it.

## Nick input

None.

## Scope

**In:**

- **`docs/platform-backends.md`, `poll_input`.** Rewrite its bullets on
  keys and on the pointer to say what a backend sends now, for a
  backend's author and in this page's words: the keys as `Down(Chord)`
  and `Up(Key)`, the modifiers as keys of their own (either side the
  same key, let go with its last side) and Shift in the chords of the
  keys it shifts (`Key::takes_shift`); the mouse's other buttons as the
  keys `MouseRight`, `MouseMiddle`, `MouseBack` and `MouseForward`, a
  press only inside the frame and every press sent given its release;
  the order, one stream of keys and buttons as they happened, between
  the pointer's place and the wheel, then the typed characters, and the
  fallback when a device gives only each frame's sets; and what
  `shuyi-app` does where (which platforms read the side buttons). Link
  ADR-0213 for why, as a relative `adr/0213-….md` link as the page's
  other ADR links are. Read every fact from `keys.rs` and `pointer.rs` as
  they are, not from this ticket.
- **The rule.** `platform-boundary` in `tools/docs-rules.ron` also
  triggers on `crates/app/src/keys.rs`, `crates/app/src/keys/**`,
  `crates/app/src/pointer.rs`, `crates/app/src/pointer/**`,
  `crates/app/src/pads.rs` and `crates/app/src/pads/**`; its `changes`
  says "The platform boundary, or how the reference backend reads input".
  Its mark stays `Backends:`. The docs map's row "What a platform
  backend must do" says it is updated on a change to how `shuyi-app`
  reads input too.
- **`INSTRUCTIONS`** names, in its style and in a sentence or two: call
  `verify` with `guide` first on a game, for its play guide (its
  controls from the keymap, how it is won and lost, its scenarios), and
  `verify` to have the engine judge them; and edit a data file with
  `patch` (a first call with no `ops` answers the file's `hash`). The text
  is about 1,650 characters today (counted by hand), and stays short.
  - **The order.** A client may read only the start of a long text (Codex's
    MCP page advises keeping the first 512 characters self-contained; not
    checked in this audit), so the lookups and the finish line come first.
    The first 512 characters hold, as whole sentences: what the server is
    and `project`; call `verify` with `guide` first; call `docs` before
    guessing a name; `start`, `step`, `scene`, `frame_png` and `stop` to
    play; a failed answer has a `code`, which `explain` reads. The rest
    follows: `answer: "new"`, `expect`, `link`, `patch`, the resources.
    Today `explain` starts near character 775 and the sentence on `docs`
    near 970 (counted by hand). Count on the text as it is on the day:
    other changes rewrite sentences near the front.
- **A test pins it** (in `crates/cli/src/mcp/server/tests.rs`, beside
  the `initialize` tests that read `instructions`): `INSTRUCTIONS` names
  in backticks each tool of a list in the test (`start`, `step`,
  `scene`, `frame_png`, `events`, `perf`, `reset`, `stop`, `explain`,
  `docs`, `verify`, `patch`), and each of them is a tool the server lists
  (the one-off and the session tools), so a renamed tool fails it. Leave
  out a name the server no longer lists on the day. It also asserts that
  `docs`, `explain`, `verify`, `start` and `step` each appear before
  character 512, and that the sentence holding the last of them ends there
  or earlier (the text is ASCII, so bytes will do).
- **`playtest`'s description** says it stops at `time` seconds when
  given, with the seeds every entrant finished, as `autobalance`'s does.
- **The docs map's "The tool contract" row** names as its homes, beside
  `contract.md` and the schemas, each tool's description and input
  (`description` in `crates/cli/src/mcp.rs`) and what a client reads
  first (`INSTRUCTIONS`, `crates/cli/src/mcp/server.rs`), updated on a
  change that adds an operation an agent should call before the others.
  The `document` skill's *Homes that are easy to miss* bullet on a
  contract op names `INSTRUCTIONS` too; run `pwsh -File
  scripts/sync-agent-skills.ps1`, then `-Check` (`AGENTS.md`).

**Out (do not do):**

- Who takes `project` in `INSTRUCTIONS` and `contract.md`, the stale
  `export` and `doctor` descriptions, and the `contract-mcp` docs rule:
  3427's.
- A cap on the length of `INSTRUCTIONS` and of the tools' descriptions
  (3789 does it, with a test).
- One mark per rule and waivers with a reason: 3557's.
- Changing what any backend reads: this ticket writes down what it does.
- Checking every input field is named in its tool's description: the
  input schema carries each field's own description to the client.

**Either order with 3427:** if 3427 is done, `INSTRUCTIONS` already says
who takes `project`: add the first steps to its words, and its
`contract-mcp` rule may fire on this PR's `mcp.rs` change (satisfied by
it); if not, nothing to do for 3427 (it rewrites the `project` sentence
and keeps the first steps and the test this ticket adds).

**Either order with 4546:** if 4546 is done, `INSTRUCTIONS` teaches one
`patch` call with a `test` on the value read, not a first call with no
`ops`; if not, write the sentence as above (4546 changes it).

## Implementation steps

1. Read ADR-0134, ADR-0213 and ADR-0217, `crates/app/src/keys.rs`
   (`to_key`, `from_sets`, `last_sides`, `ordered`, the stream's comment
   and `merge`), `crates/app/src/pointer.rs` (its module doc,
   `PointerReader::events`, `begin`, `PointerFrame`), and
   `docs/platform-backends.md` from *The platform trait* to
   `system_events`.
2. Rewrite `poll_input`'s two bullets; `cargo xtask check-links`.
3. The rule's triggers and `changes`; `cargo xtask docs-rules` (every
   glob must match a tracked file) and its tests
   (`crates/xtask/src/docs_rules/tests.rs`).
4. Write the `INSTRUCTIONS` test and see it fail on today's text; then
   `INSTRUCTIONS` and `playtest`'s description; `cargo test -p
   shuyi-cli` (the description tests in `crates/cli/src/mcp/tests.rs`
   keep a description on one line, with no run of spaces).
5. The docs map's two rows, the `document` skill, the sync.
6. Run the gates (`run-gates`).

## Acceptance criteria

- [ ] `poll_input` in `docs/platform-backends.md` names the mouse's
      other buttons as keys, the modifiers as keys, how each is pressed
      and released, and the order of a frame's events, as `keys.rs` and
      `pointer.rs` do them, and links ADR-0213.
- [ ] A PR that changes `crates/app/src/keys.rs` or
      `crates/app/src/pointer.rs` and not `docs/platform-backends.md`
      fails `cargo xtask docs-rules` under `platform-boundary` without a
      `Backends:` line (a case in `docs_rules/tests.rs`).
- [ ] `INSTRUCTIONS` names `verify`, its `guide` (before `start`) and
      `patch`, and the test fails when one of its listed tools is dropped
      or isn't a tool (shown in the completion notes).
- [ ] The test fails when `docs`, `explain`, `verify`, `start` or `step`
      first appears past character 512, or its sentence ends past it.
- [ ] `playtest`'s description names `time`.
- [ ] The docs map's contract row names the tools' descriptions and
      `INSTRUCTIONS`; the `document` skill names `INSTRUCTIONS`;
      `sync-agent-skills.ps1 -Check` passes.
- [ ] The completion notes have a `Guard:` line naming the rule's new
      triggers and the `INSTRUCTIONS` test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the `INSTRUCTIONS` test; the `platform-boundary` case in
  `crates/xtask/src/docs_rules/tests.rs` for a change to `keys.rs`.
- The existing description tests in `crates/cli/src/mcp/tests.rs`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
