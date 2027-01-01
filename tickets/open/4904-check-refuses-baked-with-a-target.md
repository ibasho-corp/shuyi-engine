---
id: "4904"
title: "check refuses `baked` with a target, instead of answering ok with no pack looked at, and names the commands that prove a target's pack"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4904 — `check` refuses `baked` with a target

## Context

Split out of 3074 on 2026-12-31. The rest of 3074 is the Playdate export's
own proof, which waits with the Playdate (D-2026-12-31.2); this part concerns
every target.

A pack is proven equal to its sources
([ADR-0023](../../docs/adr/0023-the-pack-one-indexed-file-of-baked-assets-proven-equal-to-its-sources.md)).
`check --baked` proves the pack of no target. For a target's, there is
`bake --target <id> --out <file>`, then the same with `--check`
(`check_file` in `crates/cli/src/contract/bake.rs`, from 3300).

**The bug.** The command line refuses `--baked` with `--target`
(`contract::check::parse_args`), but MCP's `check` tool reads `CheckInput`
itself. `dispatch` (`crates/cli/src/contract/dispatch.rs`) and
`check::check` hand any input with a `target` to `check::targets`
(`crates/cli/src/contract/check.rs`), which never reads `baked`. So
`check {"baked": true, "target": "web"}` can answer ok with no pack baked.

**The docs make the same mistake.** The `shuyi-ship` skill's step 6 pairs
`bake --target web --out dist/game.shuyipak` with `check --baked`, which
proves another pack than the one just written.

`tickets/done` has no earlier fix of this.

## Nick input

None.

## Scope

**In:**
- **`baked` with a `target` is refused** at the top of `check::targets`,
  which every caller reaches: `SH0001` (`codes::WRONG_ARGUMENTS`), naming
  `bake --target <id> --out <file>` and then the same with `--check`, with
  the target that was asked for. For `all`, the message says one target at a
  time.
- **Docs.** `docs/contract.md`: `check`'s `--baked` flag names those two
  commands for a target's pack. The skill's second line becomes the same
  `bake` with `--check`.
- A `Behaviour:` line: MCP's `check` refuses the pair.

**Out (do not do):**
- `check --baked --target <id>` as a new way to prove a pack: it would be a
  second spelling of `bake --check`.
- The Playdate's export proving the pack it ships: 3074.

## Implementation steps

1. The failing test, through `dispatch`.
2. The refusal in `check::targets`.
3. `docs/contract.md` and `skills/shuyi-ship/SKILL.md`, step 6. The skill is
   within 24 bytes of its cap (`tools/context-budget.ron`, `cargo xtask
   check-context`): shorten a line of it, don't raise the cap.

Expected size: about 70 lines (code 15, tests 40, docs 15).

## Acceptance criteria

- [ ] `dispatch` of `check` with `baked: true` and `target: "web"` fails with
      `SH0001`, and its message names `bake --target web` and `--check`.
- [ ] `check::check` refuses the same input the same way, and so does
      `target: "all"`.
- [ ] `check` with `baked` alone, and with a `target` alone, answers as
      before (the existing tests, unchanged).
- [ ] On Hello, Grid, the skill's two commands pass one after the other.
- [ ] The completion notes have a `Guard:` line naming the `dispatch` test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-cli`'s clippy and tests pass locally.

## Tests required

- Unit: the refused pair through `dispatch` and through `check::check`, for
  one target and for `all`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
