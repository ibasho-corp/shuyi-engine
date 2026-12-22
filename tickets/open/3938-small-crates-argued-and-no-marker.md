---
id: "3938"
title: "The small crates' argued exhaustive types say why they can't grow, and the `Not argued yet` marker is gone"
type: infra
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: blocked
blocked_by: ["3933", "3934", "3935", "3936", "3937"]
nick_input: none
completed:
---

# 3938 — The small crates' argued exhaustive types say why they can't grow, and the `Not argued yet` marker is gone

## Context

[ADR-0195](../../docs/adr/0195-every-exhaustive-type-moved-or-argued-before-release.md)
§1: an exhaustive public type stays exhaustive only when it is argued,
`plain`, `closed` or `private` in `tools/exhaustive.ron`, with a `//`
comment above it saying why it can't grow. 3933 made `cargo xtask api`
fail an argued path with no comment, and put the paths argued before
ADR-0195 under a comment `// Not argued yet (ADR-0209): <ticket> …`, a
group that only shrinks (ADR-0209). 3934 to 3937 empty it for
`shuyi-core`, `shuyi-assets`, `shuyi-ui` and `shuyi-cli`. This ticket
empties it for the eleven small crates, 96 paths and 80 type names when
3933 merged (`shuyi-platform` 28, `shuyi-app` 6, `shuyi-sound` 23,
`shuyi-sound-out` 4, `shuyi-playdate` 12, `shuyi-alloc-count` 3,
`shuyi-embed` 2, `shuyi-script` 2, `shuyi-net` 12, `shuyi-procgen` 2,
`shuyi-server` 2), and, last, takes the marker out of the check, as 3904
does for the `open` kind (ADR-0195 §2).

The rule of a comment's reach (ADR-0209, the file's header): a block of
`//` lines covers every path after it up to the next comment, a blank
line or the list's `]`.

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

## Nick input

None. Arguing or moving a type is technical (ADR-0195).

## Scope

**In:**

- Each small crate's path under the marker: read the type, then either
  argue it (a `//` comment above its group, in words a reader can check
  against the code, ADR-0039's kinds) or move it (`#[non_exhaustive]`
  with a constructor, ADR-0039 and ADR-0151, a `Breaking:` line and a
  `migration` block, as 3904's steps 3 to 5 say).
- **The marker removed** from `crates/xtask/src/api/exhaustive.rs`:
  `Cover::Unargued` and `Problem::NewlyUnargued` go, and a comment block
  starting `// Not argued yet` in the head's file fails (a unit test), so
  it can't pass as a reason. The file's header and ADR-0209's neighbour
  text (a new ADR amending ADR-0209, the `write-adr` skill) say so.

**Out (do not do):**

- The other crates' markers: 3934, 3935, 3936, 3937 (this ticket waits
  for them).
- The `open` kind: 3904.

**Estimated size:** about 450 lines (data 250, code 80, tests 70, docs
50), counted from the steps and doubled, if no type moves.

## Implementation steps

1. Argue or move each small crate's marked path, regrouping the lines.
2. In `exhaustive.rs`: drop `Cover::Unargued` and
   `Problem::NewlyUnargued`, and fail a comment block inside a list that
   starts `// Not argued yet` (a `Problem::File` naming the path it
   covers; the file's header, outside the lists, isn't read). `reasons`
   then needs no base: drop its parameter and `api.rs`'s argument, and
   rewrite the marker's unit tests as the refusal's. The amending ADR's
   number comes from `cargo xtask next-id adr`; it amends ADR-0209 §3.
   Leave each crate's `open` list alone: 3904's.
3. The header, the ADR amendment, `cargo test -p xtask` and the gates.

## Acceptance criteria

- [ ] `tools/exhaustive.ron` holds no `// Not argued yet` comment, and
      every argued path sits under a reason.
- [ ] `exhaustive.rs` fails a file with a `// Not argued yet` comment (a
      unit test).
- [ ] Each moved type has a constructor test and a `Breaking:` line with
      a `migration` block; or the notes say none moved.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the marker refused; `exhaustive.rs`'s test of the real file
  passes; a moved type's constructor test.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
