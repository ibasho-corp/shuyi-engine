---
id: "3904"
title: "The growable types of shuyi-core and the small crates are under ADR-0039, and the `open` kind is gone"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3556", "3901", "3902", "3903"]
nick_input: none
completed:
---

# 3904 — The growable types of shuyi-core and the small crates are under ADR-0039, and the `open` kind is gone

## Context

3556 (done) did ADR-0195's first part: the constructor check reads
`Result<Self, _>`, `Option<Self>` and `private` types, the deprecated
aliases are gone, and the errors, outputs, events and problems and the
contract's answers moved under ADR-0039. It split the rest one crate a
ticket, as its **Split** said, at 1,500 counted lines: this ticket is
`shuyi-core`'s and the small crates' (`shuyi-platform`, `shuyi-embed`, `shuyi-script`, `shuyi-net`), and the last: it removes the `open` kind.

[ADR-0195](../../docs/adr/0195-every-exhaustive-type-moved-or-argued-before-release.md)
(amending ADR-0039's *When*): before a crate's first release, every
exhaustive public struct and enum is either **moved** under ADR-0039
(`#[non_exhaustive]` and a constructor that takes no two neighbouring
numbers, ADR-0151; or private fields with `#[must_use]` setters, kind 8)
or **argued** (`plain`, `closed` or `private` in `tools/exhaustive.ron`,
with a `//` comment above its line saying why it can't grow, in words a
reader can check). Nick's decision of 2026-11-14 (*no run of breaking
versions after the MVP*, quoted in 2005's Context) is why: each type
that ships exhaustive and grows later is a major version.

**The open types**, as `tools/exhaustive.ron` lists them under `open`
when 3556 merged: 42 paths, 22 names:

`shuyi-core` (36 paths): `Balanced`, `EntrantTries`, `Horizon`,
`Judged`, `MedianTarget`, `Persona`, `PlaytestReport`, `Ranked`,
`Replayed`, `Report`, `Run`, `Stop`, `Threat`, `Tried`,
`UnknownFeature`, `Weighted`. `shuyi-platform`: `Presented`.
`shuyi-embed`: `Walk`, `Written`. `shuyi-script`: `Value`. `shuyi-net`:
`DotsSim`, `Roster`.

Read the list again from the file when you start: a PR that grew a type
in between moved it already.

**What the sessions said** (3556's coordination, 2026-12-03): the game's
tests build `shuyi_core::bots::playtest::Tried { seed, outcome, turns,
measures }` and `Band { min, max }` by literal (its
`crates/tools/src/playtest/sure/tests.rs`): `Tried` moves with a
constructor, and `Band` is `plain` and stays. `shuyi-server` (#796)
names `DotsSim` and builds no literal of it. The game names
`PlaytestReport` and matches `Found::Rate { … }` in its
`crates/tools/src/playtest.rs` (3556's Context).

This ticket is the last of 3556's split. **From 3903 (done):**
`shuyi-cli`'s `open` list is gone. **From 3902 (done):**
`shuyi-assets`' `open` list is gone. **From 3901 (done):**
`shuyi-ui`'s `open` list is gone too.

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

**Either order with 3934:** if 3934 is done, a reason is its group's `why`
field in `tools/exhaustive.ron`, not a `//` comment: put each type argued
out of `open` into a group with a `why`, and only the `open` lists' reader
is left to remove; if not, write the `//` comment as below, and 3934 turns
it into a `why`.

## Nick input

None. Nick decided on 2026-11-14 that a release brings no run of
breaking versions; how the types meet it is technical.

## Scope

**In:**

- Every `open` type of `shuyi-core`, `shuyi-platform`, `shuyi-embed`, `shuyi-script` and `shuyi-net`, at each of its paths, moved or argued
  (ADR-0195), the errors and the answers first if any are left.
- **The `open` kind removed** from `crates/xtask/src/api/exhaustive.rs`,
  its tests, `tools/exhaustive.ron`'s header and ADR-0039's *How it is
  held* (an amendment, the `write-adr` skill: ADR-0195 §2 says so). Only
  the head's file refuses an `open` key: `check` still reads the base's
  with a reader that takes its `open` lists, since the base (`main`) has
  them until this PR merges.
- **From 3933 (done):** each type argued out of `open` sits under a
  reason that `cargo xtask api` checks (`exhaustive::reasons`), never
  under its `// Not argued yet` marker, which refuses a path the base
  listed `open`; removing the `open` kind drops that reader's skip of
  `open` lists too.
- Each constructor added follows ADR-0151, and each name is US-spelled
  (ADR-0170, `cargo xtask api-text --check`).
- The book's chapter on public types and `skills/`' text on building
  engine types, where they show a type built by literal that now has a
  constructor (the `document` skill).

**Out (do not do):**

- The engine's own `_` arms beyond what the build needs: 2097.
- Splitting `shuyi-cli` into a contract crate: 3517.
- Traits (ADR-0039 kind 7) and struct-like enum variants (kind 6's last
  sentence).
- Pruning duplicate re-export paths: each path is moved or argued as it
  is.

**Either order with 4113:** if 4113 is done, write each new setter whose
whole body sets one field as a `with_fields!` row; if not, write them by
hand, and 4113 converts them.

**Estimated size:** about 1,100 lines (code 450, tests 350, data 150, docs 150), counted from the steps and doubled.

**Split:** past 1,500 lines, finish the crate in progress and open the PR; split the crates not yet done into a new ticket, `blocked_by` this one, milestone After MVP, tier 2, that takes over step 6 and the acceptance criterion on the `open` kind word for word.

## Implementation steps

1. For each name, at each of its paths: grep `tickets/open`
   (`grep -rnw '<Name>' tickets/open`): a ticket that adds a field or a
   variant now adds it to a `#[non_exhaustive]` type, and needs no change.
2. Decide moved or argued, by ADR-0039's kinds: a view, a config, an
   input, a report or a kind of thing grows; a value whose fields are its
   whole meaning, or a closed set, may be argued. Argue a type only with a
   reason a reader can check.
3. A moved type: `#[non_exhaustive]`, and a constructor when another crate,
   a template, an example, a snippet, a skill or a game builds it (ADR-0039
   kinds 2 to 4; ADR-0151 for its arguments, which `cargo xtask api`
   checks against `tools/constructors.ron`). Fix each literal and each
   exhaustive match in other crates, `templates/`, `examples/`,
   `site/snippets` and `skills/`, adding only the `_` arms the build needs
   (2097 checks the engine's own arms after the MVP).
4. Take each moved path out of the crate's `open` list, and move each
   argued one to its kind with its comment. At the end the crate's
   `open` list is gone.
5. Write a `Breaking:` line and a `migration` block for every break of
   the public API a moved type makes, whether or not the game uses it
   today (one line per crate where one sentence covers them, as
   `tickets/README.md` allows). Then search the game at the pin the PR
   sees (`gh search code --repo ibasho-corp/visions-of-shuyi '<Name>'`,
   or a checkout's `git grep` at `origin/main`): each literal, each
   struct pattern without `..` (in a `let`, or an arm of a match that has
   a `_` arm too), and each match of a moved enum without a `_` arm, it
   writes is a `find` of its block. Code that still compiles after the
   move (a value built by a function, a pattern with `..`) is none.
6. **The `open` kind removed** from `exhaustive.rs`, its tests and the
   file, once every list is empty. Only the head's file refuses an
   `open` key: `check` still reads the base's with a reader that takes
   its `open` lists, since the base (`main`) has them until this PR
   merges.

## Acceptance criteria

- [ ] `shuyi-core`, `shuyi-platform`, `shuyi-embed`, `shuyi-script` and `shuyi-net` has no `open` list in `tools/exhaustive.ron`.
- [ ] If the Split was not used: `tools/exhaustive.ron` has no `open`
      list, and `exhaustive.rs` fails a file that has one (a unit test).
      If it was: the crates this PR did have no `open` list, the PR names
      the split tickets, and the last of them carries this criterion
      (and step 7) word for word.
- [ ] Each type that left `open` for `plain`, `closed` or `private` has a
      `//` comment above its line saying why.
- [ ] Each moved type a game builds has a unit test building it through
      its constructor (so its mutants die).
- [ ] Completion notes: a `Breaking:` line with a `migration` block for
      each break a moved type makes, the game's literals and matches as
      its `find`s.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: one test per moved type that a game builds, building it through
  its constructor.
- Unit: `exhaustive.rs` refuses an `open` key in the head's file and
  still reads a base's file that has one.
- Integration: `crates/ui/tests/it/growing_types.rs` (or the crate's own
  `tests/`) gains a case for a moved enum a game matches, with its `_`
  arm.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
