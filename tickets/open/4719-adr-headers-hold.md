---
id: "4719"
title: "An ADR's header can't mislead: every crate is governed by an ADR, and no Status line says its tickets are parked"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4719 — An ADR's header can't mislead

## Context

From the audit of 2026-12-22. A session trusts two header lines of an ADR:
`Governs:`, which `cargo xtask adrs-for` looks a path up in
(`work-ticket` §0.2 requires it), and `Status:`, which the generated index
copies. Both are wrong today, and no check sees it.

**A crate no ADR governs.** ADR-0189 decides `shuyi-ecs`: the order of
iteration, what the dump and the hash hold, and the rules a parallel
schedule keeps. Its `Governs:` line names `docs/research/ecs.md`,
`docs/modules.ron` and `crates/core/src/arena.rs`, as `crates/ecs` didn't
exist yet. No ADR's `Governs:` line names `crates/ecs` or a path in it, so
`adrs-for crates/ecs/src/lib.rs` answers "no ADR governs this path".
`crates/guard` is in the same state: ADR-0210 §5 names `shuyi-guard` in its
text and governs no path of it. `adrs::lint` checks that each governed path
exists, never that a crate has an ADR. ADR-0205's *Consequences* say so.

**Built work called parked.** Twelve ADRs say in `Status:` that their
tickets are parked: 0003, 0006, 0008, 0010, 0011, 0012, 0014, 0015, 0016,
0021, 0033 and 0034. Several are no longer true:

- 0021 says "its tickets are parked". Of those it lists, 2210–2215, 2902,
  2903 and 3030–3034 are done, and `crates/sound`, `crates/sound-out` and
  `crates/embed` exist.
- 0003 says the same, though 2137 built `TickSim` and 1119–1127 are open
  with no `Parked:` title.
- 0006 excepts only 2613–2619, though 1140 and 1142 are done.
- 0010's 2701–2704 and 0014's 2205 and 2206 have no `Parked:` title.

`AGENTS.md` rule 3 forbids starting parked work, so an agent that believes
the line concludes that an area is off limits, or not built. The truth is
already in one place, a ticket's `Parked:` title. ADR-0205 §3 allows the
clause as a hand-written note; 3516 (done) moved only the links to later
ADRs out of `Status:`.

## Nick input

None.

## Scope

**In:**
- **`adrs::lint` fails a crate no ADR governs:** each folder right under
  `crates/` with a tracked `Cargo.toml` needs an ADR, not superseded whole,
  with a `Governs:` path that is that folder, holds it, or lies inside it.
  Nested packages (`crates/embed/fixture`) aren't asked.
- **`Governs:` gains** `crates/ecs/` in ADR-0189, and `crates/guard/` in
  ADR-0210 unless the session finds an ADR that decides more of it. The line
  is metadata, so the decisions' text stays as it is.
- **`adrs::lint` fails a `Status:` line with the word `parked`**, naming the
  file and saying that a ticket's `Parked:` title carries it.
- **The twelve `Status:` lines** lose the clause and keep the rest ("Nick
  chose plan B, …"). In the same files, a `Related tickets:` line that says
  "all parked" loses that note.
- **An ADR** (`write-adr`) amending ADR-0205: §3 (a `Status:` line holds the
  state and no fact a ticket holds) and §6 (the two checks). It says that
  changing an older ADR's `Governs:` or `Status:` line this way is no change
  of meaning, since §5 describes a PR as touching no older ADR.
- `docs/adr/0000-template.md` and the `write-adr` skill, if they show the
  clause.

**Out (do not do):**
- Comparing prose with the tickets: the clause goes instead.
- Unparking or parking anything, and any edit of a ticket's title.
- How `adrs-for` prints what it finds: 3972.
- Asking that a crate be governed whole: a path inside it is enough.

## Implementation steps

1. Write the two checks in `crates/xtask/src/adrs.rs`, with their tests, and
   run `cargo xtask check-docs`. Its answer is the list to fix: two crates
   and twelve lines when this was written.
2. Read each ADR's header before cutting, so that no other note goes with
   the clause.
3. Fix the fixtures in `crates/xtask/src/adrs/tests.rs` (lines 112 and 258
   use the clause for `row_status`): any other note does there.
4. Write the ADR. The bot writes the index on `main`: leave it.

## Acceptance criteria

- [ ] `cargo xtask adrs-for crates/ecs/src/lib.rs` lists ADR-0189, and one
      for `crates/guard/src/lib.rs` lists an ADR.
- [ ] **Guard:** `check-docs` fails a fixture with a crate no ADR governs,
      naming the crate, and passes one governed only by a file inside it.
- [ ] **Guard:** `check-docs` fails a fixture whose `Status:` line says
      `parked`, and `check-docs` passes on the repository.
- [ ] No sentence of an ADR's *Context* or *Decision* changed
      (`git diff` of `docs/adr/` shows header lines only, beside the new
      file).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`adrs/tests.rs`): a crate governed by its folder, by a folder above
  it, by a file in it, by a superseded ADR only, and by none; a nested
  `Cargo.toml`; a `Status:` line with and without the word.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:` line
naming the tickets it leaves or saying `Follow-ups: none`.)*
