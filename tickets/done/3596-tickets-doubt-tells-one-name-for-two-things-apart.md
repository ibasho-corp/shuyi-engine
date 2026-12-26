---
id: "3596"
title: "cargo xtask tickets doubt tells two things of one name apart by where each ticket puts it"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: ["3570"]
nick_input: none
completed: 2026-12-03
---

# 3596 — One name, two things

## Context

3570's `cargo xtask tickets doubt` reports a ticket that names a
backticked name another open ticket's steps create, with no edge
between them. On `main` the day it landed it printed 21 doubts, and 6
held when checked by hand (its completion notes). Most of the misses were
one name meaning two things in two tickets: 2121's `Hex` grid against
1120's `Projection::Hex` and 2737's `Hex(turns)` move, 2730's
testimony `Meter` against 2330's and 3235's widget, 2375's
`GizmoRole::Alert` against 2760's `Alert(target)` state, 3060's
`crash::add_session` against 2633's accounts' `add_session`, and 2122's
`Curve`, 2712's `Patrol`, 2123's `max_steps` the same way.

The tickets often say where a name goes: the path before it in its span
(`crash::add_session`, `GizmoRole::Alert`, `Projection::Hex`), or the
crate or file the step adds it to. A use is of the created thing only
when that place can be the same.

## Nick input

None.

## Scope

**In:**
- In `crates/xtask/src/tickets/doubt.rs`, a created name keeps the
  qualifier its span gives it (`crash`, `GizmoRole`), and each use keeps
  its own. Two qualifiers that differ are two things: no kind 1 and no
  kind 2 between them. A bare one matches any.
- A use in a ticket whose predicted footprint (3567, without co-change)
  shares no crate with the creator's, and that names neither the
  creator's id nor its qualifier, is a different thing too.
- Run it on `main` again, check its doubts by hand, and put the share
  that held beside 3570's 6 of 21 in the completion notes.

**Out (do not do):**
- Kind 3 and kind 4: unchanged.
- Gating on it: 3570's **Out** still holds.

**Estimated size:** about 250 lines (code 90, tests 130, docs 30).

## Implementation steps

1. `doubt.rs`: `Open` keeps each created and named name's qualifier, and
   kinds 1 and 2 compare them.
2. The crate test over the two footprints.
3. Run it on `main`; check its doubts by hand; update the share in the
   `write-ticket` skill's line (*Check the dependency chain*).

## Acceptance criteria

- [x] `Projection::Hex` in one ticket and an added `Hex` in another with
      `GridKind::Hex`'s qualifier are no doubt; a bare `Hex` use is.
- [x] A use in a ticket sharing no crate with the creator, naming
      neither its id nor its qualifier, is no doubt.
- [x] The completion notes give the share of `main`'s doubts that held.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`doubt/tests.rs`): each acceptance case on tickets written in
  the test, as 3570's are.

## Completion notes

In `crates/xtask/src/tickets/doubt.rs`, each created and named name is a
`Named`, with the qualifier its span gives it: the identifier just
before it when only `::` stands between (`crash` of
`crash::add_session`; `crate`, `self`, `super` and `Self` are no
qualifier). Kinds 1 and 2 match two names only when their qualifiers can
be one place (`Named::fits`, `Named::one_thing`), and kind 1 drops a use
`elsewhere`: no crate the user's footprint sees is one of the creator's,
and the user's text names neither the creator's id nor the qualifier.
Kinds 3 and 4 are unchanged. Tests in `doubt/tests.rs`, one per case.

**The doubts checked by hand.** On `main` (`6fa1102d`) the command
printed 22 doubts before this change (3570's 21 and 3596's own `Hex`)
and prints **17** after it. I checked all 17: **6 held (35%)**, against
3570's 6 of 21 (29%). Leaving out this ticket's own line, which goes
with it to `done/`, 6 of 16 (38%).
- Held, the same 6 as 3570's: 2299's `Dir8` (2117), 2334's `Widget`
  (3230), 2507's `DebugBack` (2357), 3015's `WindowFacts` (3231), 3122's
  `WorldPick` (3107), and 2714's "ai player".
- Gone, all 5 misses: 1120's `Projection::Hex` (2121's `Hex` is bare
  and 2121 never names `Projection`), 2760's `Alert` (2375's
  `GizmoRole::Alert`, in crates 2760's can't use), 2633's `add_session`
  (3060's `crash::add_session`), 2330's and 3235's `Meter` (2730's, in
  its planned `crates/mystery`).
- Still misses, 11: five bare names for two things in crates that can
  see each other (2119's `max_steps`, 2143's `Patrol`, 2288's `Motion`,
  2737's `Hex(turns)`, 2135's `Curve` named to say it is 2122's), three
  mentions (2107's `UnitId`, 2361's `CommandDriver`, 3596's own `Hex`),
  1147's prose clause, kind 2's two `Widget`s (3418's is in
  `crates/cli`, which uses 3230's `crates/core`), and kind 3's 3325.

Deviations:
- **A crate the user's code can use is a shared crate.** The rule as
  written (no crate shared) dropped 2299's `Dir8`, one of the 6 that
  held: 2299 works in `crates/assets` and 2117 in `crates/core`, and
  assets uses core. So the user's crates are taken with the workspace
  crates they depend on (`[dependencies]` and target dependencies, not
  dev-dependencies: `crates/core` uses `crates/assets` only in its
  tests), read from the tracked `Cargo.toml` files (`crate_uses`). A
  footprint with no crate says nothing, and drops no use.
- **A bare creation is under a qualifier only when its ticket names
  it.** "A bare one matches any" left 1120's `Projection::Hex` a doubt
  against 2121's bare `Hex`. A bare creator whose text never names
  `Projection` doesn't put its `Hex` there, so a qualified use (or a
  second, qualified creation) matches a bare creation only when the bare
  creator's text names that qualifier. A bare use still matches any
  creation, as the criterion asks.

Book: none, no public item of the engine changed: `xtask` ships nothing.
Skills: none, no schema, template, format or problem code changed; the
repository's own `write-ticket` skill has the new share.
Guides: none, no direction, module or move.

No break.

Coordinated: no peers (no other open session names a ticket of this
repository).

Follow-ups: none
