---
id: "3074"
title: "The Playdate export proves the pack it ships equal to its sources, as the desktop and web exports do"
type: bug
milestone: "Engine: Playdate"
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3007"]
nick_input: none
completed:
---

# 3074 — The Playdate export proves the pack it ships

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.4): the Playdate ships later than the releases lined up so far. No game asks for this ticket; if one does, the request is questioned first (D-2026-12-30.5).

## Context

[ADR-0023](../../docs/adr/0023-the-pack-one-indexed-file-of-baked-assets-proven-equal-to-its-sources.md),
ADR-0007 §4: a pack is proven equal to its sources (`Bake::check`).

**What is there.** `shuyi bake [--target <id>] --check` reads the pack at
`--out` and proves it, each difference an error naming its file
(`check_file` in `crates/cli/src/contract/bake.rs`, from 3300). A release
export of `windows`, `linux`, `macos` or `web` runs it on the pack it
ships: `ExportCx::bake_pack` (`crates/cli/src/export.rs`) bakes, sets
`input.check` and bakes again
([ADR-0110](../../docs/adr/0110-desktop-and-web-exports-ship-a-baked-pack-beside-the-program.md)
§3).

**The bug.** The Playdate's exporter doesn't go through `bake_pack`. Its
`prepare` (`crates/cli/src/export/playdate.rs`) calls
`bake(game, project, &bake_input(cx))` once and returns `Ok`; `bake_input`
leaves `check` false. So nothing proves the pack a `.pdx` carries, and it
is the pack that differs most from its sources: every picture in it is made
one-bit (`Bake::under_as`, 3007), some from the target's own layer. Only a
test of Hello, Grid (`tests/it/onebit.rs`) proves one.

**A second hole.** `check --baked` proves the pack of no target. The
command line refuses `--baked` with `--target`
(`contract::check::parse_args`), but MCP's `check` tool reads `CheckInput`
itself, and `dispatch` (`crates/cli/src/contract/dispatch.rs`) hands any
input with a `target` to `check::targets`, which never reads `baked`. So
`check {"baked": true, "target": "web"}` can answer ok with no pack baked.

This ticket used to plan `check --baked --target <id>` and `--target all`.
That would be a second spelling of `bake --target <id>` then the same with
`--check`, so it is dropped on purpose.

Amended 2026-12-22 (audit): `bake --check --target` already proves a
target's pack, so the ticket is now the export's missing proof and the pair
MCP ignores, not a new flag.

## Nick input

None.

## Scope

**In:**
- **One function bakes and proves.** Take the bake-then-check half of
  `ExportCx::bake_pack` out into a function over a `BakeInput`
  (`bake_proven(game, project, input) -> Result<(), ExportError>`), with
  its two messages and `problems_of`. `bake_pack` and the Playdate's
  `prepare` both call it. The Playdate's own copy of the problem-joining
  code goes: it keeps only each problem's `message`, so its errors lose
  their file and line today.
  - The check pass bakes no sound again: with `check` set, `bake` returns
    from `check_file` before any audio work. So `input.audio` stays.
  - It runs on every Playdate export, debug ones too, since each bakes a
    pack. For an edition with a `content` folder, the check runs the tool
    program built with that folder a second time, as `bake_pack` does.
- **`baked` with `target` is refused**, in `check::targets`, which both
  `check::check` and `dispatch` reach: `SH0001`, naming
  `bake --target <id>` and then the same with `--check`.
- **Docs.** `docs/contract.md`: `check`'s `--baked` flag names the two
  `bake` commands for a target's pack; `export` says the Playdate's pack is
  proven too, with its `SH3011`. The `shuyi-ship` skill's step 6 pairs
  `bake --target web --out dist/game.shuyipak` with an untargeted
  `check --baked`, which proves another pack: its second line becomes the
  same `bake` with `--check`. ADR-0110 §3 gets a line saying the
  Playdate's exporter does the same.
- **`Behaviour:` lines** in the completion notes: a Playdate export fails
  on a pack that differs from its sources, and MCP's `check` refuses the
  pair.

**Out (do not do):**
- `check --baked --target` and `--target all --baked` (above);
- `bake` running the check itself;
- the load times a bake measures.

**Estimated size:** about 200 lines (code 60, tests 100, docs 40).

## Implementation steps

1. Write `bake_proven` in `crates/cli/src/export.rs`, and call it from
   `bake_pack` and from the Playdate's `prepare` with `bake_input(cx)`.
2. Refuse the pair at the top of `check::targets`.
3. The tests, the docs, the skill and the ADR's line.

## Acceptance criteria

- [ ] A fake game whose pack reads differently from its sources makes the
      Playdate's `prepare` fail, before anything is compiled, naming the
      file and how many differences there are (test).
- [ ] The guard for the class: one test walks every registered exporter
      that ships a pack, and each refuses that fake game.
- [ ] `cargo shuyi bake --target playdate`, then the same with `--check`,
      passes on Hello, Grid.
- [ ] `dispatch` of `check` with `baked: true` and a `target` is refused
      with `SH0001`, and names `bake --check` (test through `dispatch`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `bake_proven` on a pack that differs, one that doesn't, and a bake
  with errors; the Playdate's `prepare`; the refused pair, through
  `check::check` and through `dispatch`.
- Integration: Hello, Grid's Playdate pack through `bake --check`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
