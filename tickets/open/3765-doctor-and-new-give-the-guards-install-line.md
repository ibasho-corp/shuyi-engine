---
id: "3765"
title: "`cargo shuyi doctor` and `shuyi new` give the command guard's install line, at the game's pinned engine revision"
type: infra
milestone: "Engine: studio"
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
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

## Nick input

None.

## Scope

**In:**
- `shuyi doctor` (the contract's `doctor`): a check that `shuyi-guard`
  is on the path, at the version the game's engine revision builds. When
  it is missing, the finding names the install line above with the
  game's revision filled in. A finding, not an error: a game without the
  hook works.
- `shuyi new`: its closing text names the same line once, when the game
  it wrote has `scripts/guard-hook.sh`. It reads the file, not a list of
  templates, so either order with crew#3719 holds: before crew#3719's template
  hook lands, `new` names nothing; after, it names the line, with no
  change to this code.
- The problem code, its `explain` page and the contract's version, as
  the contract's rules say.

**Out (do not do):**
- The template's hook and pre-push check: crew#3719.
- Installing anything: `doctor` only says the line.

**Estimated size:** about 250 lines (code 100, tests 100, docs 50).

## Implementation steps

1. The `doctor` check and its finding, with a probe the tests replace.
2. `shuyi new`'s line.
3. The problem code's page, the contract's version, the skill pack.

## Acceptance criteria

- [ ] `doctor` on a machine without `shuyi-guard` names the install line
      with the game's pinned revision; with it, says it is there.
- [ ] `shuyi new` names the line once.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the check with the guard found and missing (a probe).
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
