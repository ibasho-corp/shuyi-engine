# Shuyi Crew pins

Developing the engine requires Shuyi Crew, at the release the engine
pins ([ADR-0214](adr/0214-crew-develops-the-engine.md), tickets 3772 and
3775, [ADR-0232](adr/0232-a-tool-dependency-run-as-its-program.md),
[ADR-0255](adr/0255-shuyi-crews-pin-is-a-workspace-of-its-own.md)). This
is the ledger of that pin: one section per move, newest last.

## The pin

[`tools/crew/Cargo.toml`](../tools/crew/Cargo.toml) depends on
`shuyi-crew`, one release of crates.io required exactly
(`shuyi-crew = { version = "=0.1.0", default-features = false }`), and
the [`Cargo.lock`](../tools/crew/Cargo.lock) beside it holds that
release, its `[[package]]` named `shuyi-crew`. It is a workspace of its
own, so the engine's lock never holds Shuyi Crew and no job that resolves
the engine downloads it from crates.io; until ticket 4259 the pin was in
`crates/xtask/Cargo.toml` and the engine's lock, as the sections below
say. The pin is the engine's alone: no project reads its
Shuyi Crew from it, so where it is and its form promise nothing to
anyone, and a change to either is no `Breaking:` line. A project that
uses Shuyi Crew installs it itself and pins its own release
([decision of 2026-12-20](decisions.md#2026-12-20-shuyi-crew-and-shuyi-studio-are-a-sidecar-install-the-engine-recommends-never-one-it-hands-on),
[ADR-0248](adr/0248-the-engine-recommends-its-sidecar-install.md)); the
engine only recommends it. `cargo xtask check-siblings` fails any
other manifest naming `shuyi-crew` or `shuyi-crew-plan`, the root's
included, a requirement in the pin's that isn't one exact release from
crates.io, and an engine's lock that holds either package. `cargo deny`
reads the pin's lock, Shuyi Crew's dependencies and their licenses, in
CI's `crew` job. Dependabot leaves both
packages alone: a pin moves only by the PR below.

Until Shuyi Crew's first release (crew#0005), the pin was a commit in a
file at the root, `shuyi-crew.rev`, which `cargo xtask crew` installed
from; the sections before `0.1.0` name commits by their first 8 hex
digits.

- `cargo xtask crew` builds the pinned program from the pin's lock
  (`cargo build --locked --manifest-path tools/crew/Cargo.toml -p
  shuyi-crew --bin shuyi-crew`, into `tools/crew/target/`), so what runs
  is what `cargo deny` read, and prints its path; `cargo xtask crew
  --check` builds nothing and says whether the program built is the
  pin's version. Run it once per clone, and again after a pin moves.
- [`shuyi-crew.ron`](../shuyi-crew.ron), at the root, is the engine's
  profile: the commands of the engine's that answer Shuyi Crew's questions,
  in the schema the pinned release reads (Shuyi Crew's
  `docs/shuyi-crew-ron.md`).
- CI's `crew` job builds the pin and runs it on the profile on every PR
  and on `main`. Red there is the engine's to fix, by moving the pin or
  the profile.
- On `main`, once CI passes, its `crew-status` job sets the commit status
  `shuyi-engine` on the commit Shuyi Crew's tag `v<version>` names in its
  repository: which of its releases the engine was green on. It is a
  record, not a gate.

## How a pin moves

The watcher, [`crew-watch.yml`](../.github/workflows/crew-watch.yml),
runs hourly and when Shuyi Crew's release workflow starts it (crew#0006).
It keeps one open issue labelled `crew-pin`, which it marks as its own,
while the locked version is behind Shuyi Crew's newest release, listing
the Shuyi Crew PRs between their tags, and closes it when the pin
reaches it. A session works the issue with the `work-ticket` skill's *A
Crew pin PR*:

1. a branch `crew-pin-<to version>` off `main`;
2. the new version in `tools/crew/Cargo.toml`, `cargo update
   --manifest-path tools/crew/Cargo.toml -p shuyi-crew` for the lock, and `shuyi-crew.ron` as the new release
   reads it;
3. a section here, with a decision for each Shuyi Crew PR the move
   passes, and the code a `fixed:` row names;
4. `cargo xtask crew`, then `cargo xtask crew-pin --check`;
5. a PR titled `Crew pin: <from version> → <to version>`, which needs no
   ticket (`tickets/README.md`, *Pull requests*); the section's heading
   says `#0` until the PR has its number.

Any PR that changes this ledger keeps every section `main` has as it
was written. One that moves the pin, a pin PR or a ticket's, adds one
section, from `main`'s pin; one that only changes the words above the
sections adds none. A pin PR changes no file beside the manifest, the lock,
the profile and this ledger but one a `fixed:` row of its section names
whole in backticks, or a new ticket a row adopts, adds nothing to the
public API, breaks no ticket command, and leaves behind no docs home a
rule of `tools/docs-rules.ron` names: CI fails each, and such a fix is a
ticket's work, which its row adopts.

An engine PR that breaks a ticket command the pinned Shuyi Crew reads
moves the pin in the same PR, to a Shuyi Crew release that reads the
new version ([`ticket-commands.md`](ticket-commands.md)), which Shuyi
Crew ships first.

## A section

Headed `## YYYY-MM-DD: <from> → <to> (N Shuyi Crew PRs), #<engine PR>`,
each pin a release's version (`0.1.0`; a commit's first 8 hex digits in
the sections before it), its table has a row for each of the N Shuyi
Crew PRs the move passes, with one decision each:

- `fixed: <what the engine changed>`: the engine's profile or code;
- `adopt → NNNN`: an engine ticket that takes up what the PR offers;
- `nothing for the engine: <why>`.

`cargo xtask crew-pin --check` (CI's `tickets` job) fails when the last
section's `to` isn't the pinned version, a section's `from` isn't the
`to` before it, a section's rows aren't its N, a PR has two rows, or a
row has no decision. The ticket lint asks the section a PR adds, once,
that each `adopt → NNNN` names a ticket in `tickets/open/`: the work it
defers has an owner. A section kept from before isn't asked again, as
its ticket may be done, moved or retired since. The first section is the
baseline, `## YYYY-MM-DD: baseline → <to>`, with no table.

## 2026-12-13: baseline → 92715055

The first pin, at Shuyi Crew's `main` (it has no release yet): crew#0010,
`shuyi-crew plan`, the newest PR there (#14). The profile is the engine's
as Shuyi Crew's `docs/profiles/shuyi-engine.ron` gives it at that commit.

## 2026-12-15: 92715055 → 0.1.0 (19 Shuyi Crew PRs), #1000

Shuyi Crew's first release, `v0.1.0` (`e27ffc87`, crew#0005): the pin
becomes a version in `crates/xtask/Cargo.toml` and `shuyi-crew.rev` goes
(ticket 3775). The profile is the engine's as Shuyi Crew's
`docs/profiles/shuyi-engine.ron` gives it at that release.

| Shuyi Crew PR | What | Decision |
| --- | --- | --- |
| ibasho-corp/shuyi-crew#15 | `land`, a local merge queue | fixed: `shuyi-crew.ron` lands by pull request, `land: (to: PullRequest)`, as Shuyi Crew's profile of the engine says |
| ibasho-corp/shuyi-crew#16 | Tickets: unhobble the harness | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#17 | `land` reads a PR's state through `land.pr_state` | nothing for the engine: without it `land` reads `origin`, which a landing by pull request pushes to |
| ibasho-corp/shuyi-crew#18 | Shuyi Crew's own `next-id` reserves ids | nothing for the engine: Shuyi Crew's own `xtask` |
| ibasho-corp/shuyi-crew#19 | Ticket 0034 | nothing for the engine: Shuyi Crew's own ticket |
| ibasho-corp/shuyi-crew#20 | git reads take no optional lock | nothing for the engine: inside Shuyi Crew |
| ibasho-corp/shuyi-crew#21 | Shuyi Crew reserves a project's new ids, and `land` refuses one not reserved | adopt → 3973 |
| ibasho-corp/shuyi-crew#22 | `--help` keeps each block's indent | nothing for the engine: Shuyi Crew's help |
| ibasho-corp/shuyi-crew#23 | `land` publishes only the commit its ids guard checked | nothing for the engine: inside `land` |
| ibasho-corp/shuyi-crew#24 | a failed landing says whether a pushed record was put back | nothing for the engine: inside `land` |
| ibasho-corp/shuyi-crew#25 | `land`'s `pr_state` tests bet on no clock | nothing for the engine: Shuyi Crew's tests |
| ibasho-corp/shuyi-crew#26 | Ticket 0005 waits for 0014 | nothing for the engine: Shuyi Crew's own ticket |
| ibasho-corp/shuyi-crew#27 | `journal start` repeats safely, `journal finish` refuses what closes nothing | nothing for the engine: the conductor's journal, which 3777 takes up with the conductor |
| ibasho-corp/shuyi-crew#28 | `status` in one budgeted answer, and charter read ids | nothing for the engine: the engine's profile names no `brief` or `charter`, and `status` runs without them |
| ibasho-corp/shuyi-crew#29 | `context` packs one item | fixed: `shuyi-crew.ron`'s `context.decisions` is `cargo xtask adrs-for {paths}`, as Shuyi Crew's profile of the engine says |
| ibasho-corp/shuyi-crew#30 | The conductor runs waves of tickets with fresh workers | adopt → 3777 |
| ibasho-corp/shuyi-crew#31 | The journal schema names `land`'s ids step | nothing for the engine: Shuyi Crew's journal schema |
| ibasho-corp/shuyi-crew#32 | Research: harness plugins and mods | nothing for the engine: Shuyi Studio's research |
| ibasho-corp/shuyi-crew#33 | The first release on crates.io | fixed: the pin is a version, in `crates/xtask/Cargo.toml` and `Cargo.lock` (3775) |

## 2026-12-16: 0.1.0 → 0.2.0 (28 Shuyi Crew PRs), #1027

Shuyi Crew's `v0.2.0` (`d7895338`). The profile is unchanged: it already
names every command Shuyi Crew's `docs/profiles/shuyi-engine.ron` gives
at that release (`charter`, and `context`'s `item`, `outlines` and
`docs`, from tickets 4046 and 4047), run as `cargo xtask-process`.
`items`, `plan --agents 4` and `context` run on it as they did.

| Shuyi Crew PR | What | Decision |
| --- | --- | --- |
| ibasho-corp/shuyi-crew#34 | Ticket 0005: the first release is out | nothing for the engine: Shuyi Crew's own ticket |
| ibasho-corp/shuyi-crew#35 | Ticket 0051: a question stands on its own | nothing for the engine: Shuyi Crew's own ticket |
| ibasho-corp/shuyi-crew#36 | The cap reads the harness's usage window | nothing for the engine: the reading is the harness's, recorded by Shuyi Crew's mod, and the profile has nothing to say |
| ibasho-corp/shuyi-crew#37 | Claims say true things | nothing for the engine: inside `claim` and `release` |
| ibasho-corp/shuyi-crew#38 | A footprint can say `{ "Semantic": <permille> }` | nothing for the engine: an addition, and `tickets footprint` never says it, as Shuyi Crew's doc of the profile notes |
| ibasho-corp/shuyi-crew#39 | A refused claim is recorded and `plan` reads it | nothing for the engine: Shuyi Crew's journal and planner |
| ibasho-corp/shuyi-crew#40 | Git probes say when git can't answer | nothing for the engine: inside Shuyi Crew |
| ibasho-corp/shuyi-crew#41 | Tickets 0052-0056 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#42 | `land`'s `pr_state` tests on a loaded machine | nothing for the engine: Shuyi Crew's tests |
| ibasho-corp/shuyi-crew#43 | The rules on CodeRabbit's free plan | nothing for the engine: Shuyi Crew's own rules; the engine's are ADR-0233 |
| ibasho-corp/shuyi-crew#44 | `plan` says when its inputs look wrong | nothing for the engine: the profile gives `items_none`, so an empty `items` is an error, which `tickets ready` never prints |
| ibasho-corp/shuyi-crew#45 | The watcher's base, and conflicts in regenerated resources are mechanical | nothing for the engine: the profile names no `resources` command, so nothing is marked `regenerated` |
| ibasho-corp/shuyi-crew#46 | Deadlines on network git calls, commands and the store's lock | nothing for the engine: the defaults were measured on the engine's own commands, so the profile sets no `deadlines` |
| ibasho-corp/shuyi-crew#47 | Ticket 0060: release 0.2.0 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#48 | Free text refuses a credential | nothing for the engine: Shuyi Crew's journal and files |
| ibasho-corp/shuyi-crew#49 | The help says when to use each subcommand; a refusal has its own exit code | nothing for the engine: no engine script branches on Shuyi Crew's exit code (CI's `crew` job needs only 0) |
| ibasho-corp/shuyi-crew#50 | The watcher keeps watching | nothing for the engine: inside `watch` |
| ibasho-corp/shuyi-crew#51 | Network calls leave the store's lock | nothing for the engine: inside `claim` |
| ibasho-corp/shuyi-crew#52 | A refused problem or resolve exits with the refusal code | nothing for the engine: no engine script runs them |
| ibasho-corp/shuyi-crew#53 | A call that timed out exits 1 | nothing for the engine: no engine script branches on the code |
| ibasho-corp/shuyi-crew#55 | A crash test kills Shuyi Crew first | nothing for the engine: Shuyi Crew's tests |
| ibasho-corp/shuyi-crew#56 | A release reaches the engine that pins it | nothing for the engine: the engine's half, `crew-watch.yml` and `crew-status`, is on `main`, and this issue came by it |
| ibasho-corp/shuyi-crew#57 | The watcher sees other clones' runs | nothing for the engine: inside `watch` |
| ibasho-corp/shuyi-crew#58 | A command's standard error is kept in the store | nothing for the engine: the engine's commands write to standard error as before, and Shuyi Crew keeps it |
| ibasho-corp/shuyi-crew#59 | `land` returns at once when the lock is held, and reads the target's config | nothing for the engine: the engine lands by pull request and keeps one `shuyi-crew.ron` on `main` |
| ibasho-corp/shuyi-crew#60 | The engine's context packs come from the engine's commands | nothing for the engine: the profile named them already (tickets 4046 and 4047), and a pack of 4106 reads each |
| ibasho-corp/shuyi-crew#61 | An item's headings nest under its section | nothing for the engine: inside `context` |
| ibasho-corp/shuyi-crew#62 | Prepare the 0.2.0 release | nothing for the engine: the release this pin moves to |
