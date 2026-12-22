---
id: "3934"
title: "Public types likely to grow can do so without breaking a game, and every other exhaustive type says why it can't"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3933"]
nick_input: none
completed:
---

# 3934 — Public types likely to grow can do so without breaking a game

## Context

A public struct or enum without `#[non_exhaustive]` breaks every game that
builds or matches it the day it gains a field.
[ADR-0195](../../docs/adr/0195-every-exhaustive-type-moved-or-argued-before-release.md)
§1 lets one stay exhaustive only when it is argued: `plain`, `closed` or
`private` in `tools/exhaustive.ron`, under a `//` comment saying why it
can't grow. 3933 made `cargo xtask api` fail an argued path with no
comment, and put the paths argued before ADR-0195 under `// Not argued yet
(ADR-0209): <ticket> …`, a group that only shrinks (ADR-0209).

Counted on 2026-12-21, 32 markers cover 591 paths: `shuyi-core` 124,
`shuyi-assets` 107, `shuyi-ui` 212, `shuyi-cli` 52, and the eleven small
crates 96.

**This ticket took in 3935, 3936, 3937 and 3938 on 2026-12-21**: they were
one job cut by crate, and most of it was a sentence per type. What helps a
game is the part that moves the types that will grow. The markers that
name 3935 to 3938 are this ticket's.

A comment covers every path after it up to the next comment, a blank line
or the list's `]`, so one reason may head a whole group of like types.

The first release doesn't wait for this
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). A break costs
least before it, so it is cheapest done early.

## Nick input

None. Arguing or moving a type is technical (ADR-0195).

## Scope

**In:**

- Read each marked path's type once, crate by crate, and sort it:
  - **It will grow:** an open ticket plans a field or a variant for it
    (`grep -rnw '<Name>' tickets/open`), or it is a view, a config, an
    input or a report. **Move it:** `#[non_exhaustive]` with a constructor
    (ADR-0039, ADR-0151), out of the file, with a `Breaking:` line and a
    `migration` block, as 3904's steps 3 to 5 say.
  - **It won't:** argue it by group. One reason per kind or per module, in
    words a reader can check against the code (its fields are its whole
    meaning, the set is closed, a private field means no game builds it),
    over every type it is true of. No reason per type.
- **Last, the marker is gone** from `crates/xtask/src/api/exhaustive.rs`:
  `Cover::Unargued` and `Problem::NewlyUnargued` go, and a comment inside a
  list that starts `// Not argued yet` fails (a `Problem::File` naming the
  path it covers), so it can't pass as a reason. `reasons` then needs no
  base: drop its parameter and `api.rs`'s argument. The file's header and a
  new ADR amending ADR-0209 §3 say so.

**Out (do not do):**

- The `open` types: 3904.
- Types that already have a reason.

**Estimated size:** about 1,200 lines (code 500, data 400, tests 250, docs
50), counted from the steps and doubled. It depends on how many types move.

**Split:** past 1,200 lines, finish the crate in progress and move the
crates not started, with the marker's removal, to a new ticket. Take them
in this order: `shuyi-ui`, `shuyi-assets`, `shuyi-core`, `shuyi-cli`, the
small crates.

## Implementation steps

1. List the marked paths of a crate by type name, and sort them as above.
2. Move the ones that will grow. Fix each literal and match in other
   crates, `templates/`, `examples/`, `site/snippets` and `skills/`.
3. Regroup the rest under shared reasons, and drop the crate's markers.
4. When no crate has one, remove the marker from `exhaustive.rs` and write
   the ADR.

## Acceptance criteria

- [ ] `tools/exhaustive.ron` holds no `// Not argued yet` comment, and
      every argued path sits under a reason.
- [ ] Each marked type that an open ticket plans to grow is
      `#[non_exhaustive]`; the notes list them with their tickets.
- [ ] `exhaustive.rs` fails a file with a `// Not argued yet` comment (a
      unit test).
- [ ] Each moved type has a constructor test and a `Breaking:` line with
      a `migration` block.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the marker refused; `exhaustive.rs`'s test of the real file
  passes; each moved type's constructor.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
