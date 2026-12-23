---
id: "3765"
title: "`cargo shuyi doctor` and `shuyi new` give the command guard's install line, at the game's pinned engine revision"
type: infra
milestone: "Engine: studio"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3765 — `doctor` and `new` give the guard's install line

## Context

3741 built `shuyi-guard` (`crates/guard`), the floor's command guard,
and its hook, `scripts/guard-hook.sh`. The engine's hook runs it from
source (`cargo run -p shuyi-guard`). A game's hook can't: a game's
`cargo shuyi` builds the game first, and the guard must run when the
game doesn't compile. So a game's hook runs `shuyi-guard` from the path,
installed once per machine from the engine's git at the game's pinned
revision:

```text
cargo install --locked --git https://github.com/ibasho-corp/shuyi-engine --rev <shuyi-engine.rev> shuyi-guard
```

3741's scope said `cargo shuyi doctor` and `shuyi new` give that line;
it was left out of 3741's PR, which reached about 3,800 counted lines
with the guard alone, and moves here. The template's copy of the hook
itself is the game's conductor's work (crew#3719); this ticket only makes the
line easy to find.

The guard can't say its own version: `crates/guard/src/main.rs` ignores
its arguments and exits 2 on an empty input, and doctor's probe keeps only
a successful exit (`ThisMachine::output`,
`crates/cli/src/contract/doctor.rs:217`). Asked for `--version`, an
installed guard would read as missing. Its crate version wouldn't help
either: it is the workspace's, the same for every commit between two
releases. `cargo install --list` prints each installed program's source,
and for a git source its revision, so doctor can ask cargo and the guard
stays as it is.

Amended 2026-12-22 (audit): doctor reads the installed revision from
cargo, the row is optional and only in a game with the hook, and the
problem code is dropped.

## Nick input

None.

## Scope

**In:**
- `shuyi doctor` (the contract's `doctor`) gains an `optional` row,
  `shuyi-guard`, made as `doctor/sidecar.rs` makes its own. It is there
  only when the project has `scripts/guard-hook.sh`: without the hook
  nothing in the game runs the guard. No template has that file today.
  - The program is on the path: `Probe::starts`, which takes any exit.
  - Its revision: from `cargo install --list`, compared with the commit of
    the game's `Cargo.lock` (`contract::changes::lock::pin`). With no
    commit on one side (a game on a checkout, a guard installed another
    way), being on the path is enough, and the row says the revision isn't
    known.
  - Missing, or at another revision: the row fails with the install line
    above as its `help`, the game's commit filled in. `doctor` still
    passes. The row's `install` stays empty, since `shuyi setup` runs that
    field.
- `shuyi new`: its closing text names the same line once, when the game
  it wrote has `scripts/guard-hook.sh`. It reads the file, not a list of
  templates, so either order with crew#3719 holds: before crew#3719's template
  hook lands, `new` names nothing; after, it names the line, with no
  change to this code.

**Out (do not do):**
- The template's hook and pre-push check: crew#3719.
- Installing anything: `doctor` only says the line.
- A problem code or a new field of the answer: an optional row needs
  none.
- Any change in `crates/guard`: the hook's program fails closed, and stays
  without arguments.

**Estimated size:** about 200 lines (code 90, tests 90, docs 20).

## Implementation steps

1. Install the guard once with the line above, and copy what `cargo
   install --list` prints for it into a test. If it doesn't show the
   revision, stop and say so in the ticket.
2. The `doctor` row, over the `Probe` the tests replace.
3. `shuyi new`'s line.
4. The row in `docs/contract.md`'s `doctor`, and in the skill pack if a
   skill lists the rows.

## Acceptance criteria

- [ ] In a game with the hook file, `doctor` on a machine without
      `shuyi-guard` gives the install line with the game's pinned commit
      and still passes.
- [ ] A guard of another revision fails the row, naming both revisions; a
      guard of the game's revision passes it.
- [ ] A game without `scripts/guard-hook.sh` has no such row.
- [ ] `shuyi new` names the line once when the game has the hook file, and
      not at all when it doesn't.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the row with the guard found, missing, of another revision and of
  an unknown one, and no row without the hook file (a probe, over the real
  text of `cargo install --list`).
- Integration: `doctor`'s answer and `new`'s text in the contract's
  tests.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
