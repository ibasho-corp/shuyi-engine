---
id: "3526"
title: "Nick decides the editor's path: its research now, visual scripting on grid-game blocks, and three groundwork tickets before the first release"
type: decision
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 3526 — Nick decides the editor's path

## Context

The blind-spot audit of 2026-11-23 found questions about the editor
that only Nick can answer. Three are still open. Each one unparks work
he parked, or moves work ahead of the first release (2005).

What exists today:

- **The editor track is parked** (`docs/decisions.md`, 2026-10-19:
  "The editor is parked, with 1135"). It is research on the workspace
  (2506), then the shell with a live view, a tree and an inspector
  (2507), then the graph panel (2508). Nick asked for it twice: "UI /
  graphical coding (like Blueprints from Unreal)" (2026-10-14) and "a
  UI layer for visual code, like Godot editor or Unreal Blueprints"
  (2026-10-19).
- **Most of the editor's groundwork is done.** 2506 is blocked by
  1129, 2316, 2521 and 2907. 1129 (the tool contract), 2521 (the live
  link), 2907 (one description of a game's types) and 2316 (the debug
  view in real time) are done.
- **What the editor is built with is still open, while the in-game
  layout is designed now.** 2329 (layout) and 2330 (`.ui.ron`) are
  `todo`. If the editor were built on the engine's own UI, both would
  need docking, tree views, scroll areas and dense mouse-first text,
  which they don't plan. `crates/ui/src/widgets` holds four widgets:
  `ask`, `list`, `menu` and `name_entry`.
- **2506 weighs two constraints that don't fit a developer tool.**
  - Its Context counts `wasm-bindgen` against `egui` (lines 64-66),
    because the game's web build has none (game ADR-0034). A native
    editor never enters a game's web build.
  - 2507's inspector bullet applies rule 8 to the editor's text boxes:
    they "paste from the clipboard on an action, never a key", and
    "typing follows 2346's name box". Every desktop editor has the
    usual shortcuts.
  - 2506 doesn't measure `egui-miniquad`, which draws `egui` on the
    engine's present backend.
- **Visual scripting waits for two real-time examples.** 1135 is blocked
  by 2101 (done), 2907 (done), 1125 (a walkable town) and 1127 (a
  platformer). Both are unparked (D-2026-11-28.28), but they need the
  movement work that starts only after the first release
  (D-2026-12-21.3). 1135 takes its first nodes from those two examples.
  2508's sign-off is a door and a switch in the platformer. Yet
  everything a first graph compiles to already exists in turn games:
  - dialogue branches (`.dlg`);
  - scripts (2101, Rhai);
  - the `hello-grid` example and the box-pushing tutorial (2803);
  - story variables (2140) and event sequences (2141), both done, and
    quests as data (2177) and their file format (2180), both done.

  Godot removed VisualScript because it lacked high-level blocks (1135's
  Context). Quests, dialogue choices, switches and win conditions are
  such blocks.
- **The editor's groundwork isn't ordered before the first release.**
  Nick wants no run of breaking versions after the MVP
  (`docs/decisions.md`, 2026-11-14). Three open, unparked tickets add
  public shapes the editor and agents both use:
  - 2515, every kind with its schema;
  - 3418, inspector hints and a game's own panels as data;
  - 3416, frame items that record the file they came from.

  All are `After MVP`. The other groundwork is done: the comment-keeping
  RON editor (2244), the `patch` operation (3417, 3773) and the debug
  view in real time (2316). Landing the three after the release risks a
  break, or a shape bent to avoid one. ADR-0039 (`#[non_exhaustive]`
  types) softens this but doesn't remove it.

Shuyi Studio, an app of our own, is the north star's tier 3 (Nick, 2026-11-28, `docs/decisions.md`, *the north star*): its research, crew#3718 (parked), blocks on this ticket, because question 1's answer may host it. Nothing in this ticket's questions changes for it.

Amended 2026-12-22 (audit): the question on the accessibility tree and
text size is gone (answered by D-2026-11-28.28), and questions 2 and 3
name only what is still open.

## Nick input

**Decision:** three questions, asked with the `ask-nick` skill, one at a
time, in the words below. None is technical.

1. **May the editor's research start now, while building it stays
   parked?** The research decides where the editor runs and what it is
   built with. Deciding it now lets the in-game menus be built without
   guessing whether the editor will reuse them. The likely answer of the
   research is a separate desktop program for developers, built on a
   common Rust UI library (`egui`). It is never part of a game a player
   downloads. It uses the usual desktop shortcuts (Ctrl+Z, Ctrl+C),
   not the game's rebindable controls, and is offered as a ready-made
   download.
   - **Yes, the whole research (2506).** It can start now: the real-time
     debug view (2316) has landed. This unparks 2506 only; 2507 and 2508 stay
     parked.
   - **Yes, only "where it runs and what it is built with", now.** That
     part becomes a ticket of its own that needs nothing first. The rest
     of 2506 stays parked.
   - **No.** As today. The menu work goes ahead and the editor adapts
     to it later.
2. **Should visual scripting be built from turn-based game pieces, so
   it doesn't wait for games with free movement?** Today its first
   building blocks come from a walking town and a platformer, which
   start only after the first release. Turn-based pieces exist now:
   dialogue choices, switches and doors on a grid, quests, story flags
   and scripts. Pieces for free movement come later.
   - **Yes, and unpark the research (1135) now.**
   - **Yes, but it stays parked with the editor.** It no longer waits for
     those two games, only for Nick to unpark the editor's track.
   - **No.** As today.
3. **Should the rest of the editor's groundwork land before the first
   release, so it never forces a breaking version later?** It is three
   open tickets that agents would use too: a description of every
   file's fields, hints that say how a field is shown, and a record of
   which file a thing on screen came from. The cost: the first release
   waits for three more tickets.
   - **Yes, all three before the first release.**
   - **Only their shapes before the release.** The shapes are settled
     so they can grow without a break; they are built afterwards.
   - **No.** After the release, accepting a possible break.

## Scope

**In:**
- Ask the three questions and record each answer in Nick's words in
  `docs/decisions.md`.
- Apply each answer to the tickets, as below. For each ticket it
  unparks, set `status: todo`, drop `Parked:` from the title and the
  Parked note, and update `docs/ROADMAP.md`.
- **Question 1, "Yes" (either):**
  - 2506 (or the split-off ticket) gets the audit's candidate as the
    option to measure first, beside its others. The ADR keeps the
    build-time and `cargo deny` measurements 2506 asks for. The
    candidate:
    1. a `shuyi-editor` crate: a native `eframe`/`egui` binary,
       dev-only, with its own line in `tools/layers.ron`; no game crate
       depends on it;
    2. the game in its own process and window, reached over the live
       link (2521), so a crash or a desync in one never takes the other;
    3. every edit through one patch operation (3773), shared with
       agents and the CLI;
    4. ordinary desktop text editing and shortcuts, outside rule 8 and
       the console-grid look, as the CLI is;
    5. `egui_dock` for docking and `egui-snarl` for graphs, each
       license checked;
    6. prebuilt editor and CLI binaries attached to releases, signed
       when 3051 lands.
  - 2506's Context: its `wasm-bindgen` note says it applies only if the
    editor runs in a browser. `egui-miniquad` joins the measured
    options.
  - 2507's inspector bullet: the "never a key" and "name box" lines say
    the ADR decides. 2507 stays parked.
  - If the split is chosen: write the split-off ticket
    (`write-ticket`), with `blocked_by: []`, and narrow 2506 to the rest.
- **Question 2, "Yes" (either):**
  - 1135: drop 1125 and 1127 from `blocked_by`. Its first nodes come
    from `hello-grid`, the tutorial's box pusher (2803), `.dlg`
    dialogue, story variables (2140), event sequences (2141), quests
    (2177) and scripts (2101).
    Add 2145 (scripts that reload) to `blocked_by`: the graph compiles
    to scripts, and editing it live needs them to reload. Free-movement
    nodes become later node-kind tickets, `blocked_by` 1125 and 1127.
  - 2508: its example and sign-off become a switch that opens a door in
    a grid game.
  - For "Yes, and unpark": unpark 1135 too.
- **Question 3:**
  - "Yes": set 2515, 3418 and 3416 to `milestone: MVP`, and add them to
    2005's `blocked_by`.
  - "Only their shapes": write one ticket (`write-ticket`) that 2005
    needs. It settles each shape as ADR-0039 says: what a kind's schema
    answer holds, the reserved schema-hint keys and the frame item's
    optional `source` field. The three tickets stay `After MVP`.
  - **From 3528 (done):** its answer moved none of the three into the
    MVP.

**Out (do not do):**
- Building any of the tickets named here, or writing 2506's ADR.
- Changing 2329 or 2330. If question 1 leads to the engine's own UI as
  the editor's, 2506's ADR writes what they need then.
- Whether a game's whole rules can be a script (2146): 3525 answered
  it (2026-12-01: yes, after the first release).
  The graph doesn't wait for it.
- The accessibility tree (2322 does it) and the text size a player picks
  (2323 does it): both are unparked.
- Unparking 2507 or 2508.
- Editing `AGENTS.md`'s rule 8. If 2506's ADR exempts the editor, that
  ADR's ticket adds the line.

## Implementation steps

1. Read `docs/decisions.md` (2026-10-14, 2026-10-19, 2026-11-14,
   2026-11-28 and 2026-12-21), and 2506, 2507, 2508, 1135, 2515, 3416
   and 3418 as they are then. Check that each fact in the Context still
   holds (blockers done, tickets still parked) and correct a question
   that has gone stale.
2. Ask the three questions with `ask-nick`, one at a time, in the words
   above.
3. Record each answer verbatim in `docs/decisions.md`.
4. Apply each answer to the tickets as the Scope says, and write the
   new tickets it calls for.
5. Run `cargo xtask ticket-lint`.

## Acceptance criteria

- [ ] `docs/decisions.md` has the three answers in Nick's words.
- [ ] Each ticket an answer unparks has `status: todo`, no `Parked:`
      prefix and no Parked note, and `docs/ROADMAP.md` agrees.
- [ ] Each "Yes" has its ticket edits or new ticket, as the Scope says.
- [ ] `cargo xtask ticket-lint` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
