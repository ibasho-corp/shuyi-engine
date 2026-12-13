# Shuyi Crew pins

Developing the engine requires Shuyi Crew, at the revision the engine
pins ([ADR-0214](adr/0214-crew-develops-the-engine.md), ticket 3772). This
is the ledger of that pin: one section per move, newest last.

## The pin

[`shuyi-crew.rev`](../shuyi-crew.rev), at the root, holds one full commit
of `ibasho-corp/shuyi-crew` and a newline: a release's tagged commit, or a
commit of its `main` before its first release (crew#0005). Projects that
pin the engine read it to run the same Shuyi Crew, so its path and its
form are a promise: a change to either is a `Breaking:` line. Once Shuyi
Crew ships versions, the pin becomes a version in
`crates/xtask/Cargo.toml` (3775), and this ledger follows it.

- `cargo xtask crew` installs the pinned `shuyi-crew` into
  `target/shuyi-crew/<rev>/`, once per revision, and prints the program's
  path; `cargo xtask crew --check` says whether the installed one is the
  pin's. Run it once per clone, and again after a pin moves.
- [`shuyi-crew.ron`](../shuyi-crew.ron), at the root, is the engine's
  profile: the commands of the engine's that answer Shuyi Crew's questions,
  in the schema the pinned revision reads (Shuyi Crew's
  `docs/shuyi-crew-ron.md`).
- CI's `crew` job installs the pin and runs it on the profile on every PR
  and on `main`. Red there is the engine's to fix, by moving the pin or
  the profile.
- On `main`, once CI passes, its `crew-status` job sets the commit status
  `shuyi-engine` on the pinned commit in Shuyi Crew's repository: which of
  its commits the engine was green on. It is a record, not a gate.

## How a pin moves

The watcher, [`crew-watch.yml`](../.github/workflows/crew-watch.yml),
runs hourly and when Shuyi Crew's release workflow starts it (crew#0006).
It keeps one open issue labelled `crew-pin`, which it marks as its own,
while the pin is behind Shuyi Crew's newest release (its `main`, before
the first), listing the Shuyi Crew PRs between them, and closes it when
the pin reaches it. A session
works the issue with the `work-ticket` skill's *A Crew pin PR*:

1. a branch `crew-pin-<to 8 hex>` off `main`;
2. `shuyi-crew.rev` at the new commit, and `shuyi-crew.ron` as the new
   revision reads it;
3. a section here, with a decision for each Shuyi Crew PR the move
   passes, and the code a `fixed:` row names;
4. `cargo xtask crew`, then `cargo xtask crew-pin --check`;
5. a PR titled `Crew pin: <from 8 hex> → <to 8 hex>`, which needs no
   ticket (`tickets/README.md`, *Pull requests*); the section's heading
   says `#0` until the PR has its number.

Any PR that changes this ledger, a pin PR or a ticket's that moves the
pin, keeps every section `main` has as it was written and adds one, from
`main`'s pin. It changes no file beside the pin, the profile and this
ledger but one a `fixed:` row of its section names whole in backticks,
or a new ticket a row adopts, adds nothing to the public API,
breaks no ticket command, and leaves behind no docs home a rule of
`tools/docs-rules.ron` names: CI fails each, and such a fix is a ticket's
work, which its row adopts.

An engine PR that breaks a ticket command the pinned Shuyi Crew reads
moves the pin in the same PR, to a Shuyi Crew commit that reads the new
version ([`ticket-commands.md`](ticket-commands.md)), which Shuyi Crew
lands first.

## A section

Headed `## YYYY-MM-DD: <from 8 hex> → <to 8 hex> (N Shuyi Crew PRs),
#<engine PR>`, its table has a row for each of the N Shuyi Crew PRs the
move passes, with one decision each:

- `fixed: <what the engine changed>`: the engine's profile or code;
- `adopt → NNNN`: an engine ticket that takes up what the PR offers;
- `nothing for the engine: <why>`.

`cargo xtask crew-pin --check` (CI's `tickets` job) fails when the last
section's `to` isn't the pin, a section's `from` isn't the `to` before
it, a section's rows aren't its N, a PR has two rows, or a row has no
decision. The ticket lint asks the section a PR adds, once, that each
`adopt → NNNN` names a ticket in `tickets/open/`: the work it defers
has an owner. A section kept from before isn't asked again, as its
ticket may be done, moved or retired since. The first section is the
baseline, `## YYYY-MM-DD: baseline → <to 8 hex>`, with no table.

## 2026-12-13: baseline → 92715055

The first pin, at Shuyi Crew's `main` (it has no release yet): crew#0010,
`shuyi-crew plan`, the newest PR there (#14). The profile is the engine's
as Shuyi Crew's `docs/profiles/shuyi-engine.ron` gives it at that commit.
