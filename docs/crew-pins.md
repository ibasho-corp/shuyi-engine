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

## 2026-12-22: 0.2.0 → 0.3.0 (92 Shuyi Crew PRs), #1124

Shuyi Crew's `v0.3.0` (`393d6262`). The profile gains one line, `graph`,
which 0.2.0 refuses and `course` needs. Its other optional commands stay
out: `sessions` is for a session that looks for its peers outside the
journal (the engine's `cargo xtask tickets peers` does that until 3778),
`resources` as before, and `retry` keeps its default.

| Shuyi Crew PR | What | Decision |
| --- | --- | --- |
| ibasho-corp/shuyi-crew#54 | Tickets 0064-0066 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#63 | 0.2.0 archived | nothing for the engine: Shuyi Crew's own ticket: the pin was on 0.2.0 already |
| ibasho-corp/shuyi-crew#64 | Ticket 0073: release 0.3.0 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#65 | A ticket's steps are a suggested plan | nothing for the engine: Shuyi Crew's own process and skills |
| ibasho-corp/shuyi-crew#66 | Shuyi Crew plans its own tickets | nothing for the engine: Shuyi Crew's own profile and tickets |
| ibasho-corp/shuyi-crew#67 | A course runs a goal's tickets until nothing is ready | fixed: `shuyi-crew.ron` names `graph`, `cargo xtask-process tickets graph --json` (ticket 4063 made the command), which `course` can't run without |
| ibasho-corp/shuyi-crew#68 | Shuyi Crew runs its own build on itself | nothing for the engine: Shuyi Crew's own checkout; the profile leaves `crew` out |
| ibasho-corp/shuyi-crew#69 | Its sessions tell each other what they start on | nothing for the engine: Shuyi Crew's own process and skills, as the engine's do already |
| ibasho-corp/shuyi-crew#70 | An overlapping start waits (ticket 0076) | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#71 | Its own profile names a `graph` command | nothing for the engine: Shuyi Crew's own profile; the engine's is the row of ibasho-corp/shuyi-crew#67 |
| ibasho-corp/shuyi-crew#72 | `announce` picks the peers and writes the messages | adopt → 3778 |
| ibasho-corp/shuyi-crew#73 | A released changelog entry stays as released | nothing for the engine: Shuyi Crew's own process and skills |
| ibasho-corp/shuyi-crew#74 | One `hook` command for every studio hook | nothing for the engine: the hooks are Shuyi Studio's, and the profile names no `resources`, so a claim reads plain paths |
| ibasho-corp/shuyi-crew#75 | `status --pane` answers from the store alone | nothing for the engine: the studio pane and its map, which the profile has no part in |
| ibasho-corp/shuyi-crew#76 | Time windows of tests don't fail under load | nothing for the engine: Shuyi Crew's own CI and tests |
| ibasho-corp/shuyi-crew#77 | A done bug names its `Guard:` | nothing for the engine: Shuyi Crew's own process and skills; the engine's ticket lint is its own |
| ibasho-corp/shuyi-crew#78 | When merge order matters | nothing for the engine: Shuyi Crew's own process and skills |
| ibasho-corp/shuyi-crew#79 | Either-order clauses name each other | nothing for the engine: Shuyi Crew's own process and skills; the engine's ticket lint is its own |
| ibasho-corp/shuyi-crew#80 | `write-ticket` searches the work in flight | nothing for the engine: Shuyi Crew's own process and skills |
| ibasho-corp/shuyi-crew#81 | `cargo xtask ticket start`, `claim` and `done` | nothing for the engine: Shuyi Crew's own commands; the engine's `work-ticket` is its own |
| ibasho-corp/shuyi-crew#82 | `status --json` fits its schema whatever holds an item | nothing for the engine: no engine script reads it |
| ibasho-corp/shuyi-crew#83 | A session that waits on an overlap subscribes to the other | nothing for the engine: Shuyi Crew's own process and skills |
| ibasho-corp/shuyi-crew#84 | CI on `main` never cancels a run | nothing for the engine: Shuyi Crew's own CI and tests |
| ibasho-corp/shuyi-crew#85 | Tickets 0078-0079 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#86 | Stopping a command walks only its real children | nothing for the engine: inside Shuyi Crew |
| ibasho-corp/shuyi-crew#87 | Shuyi Studio for Claude Code | nothing for the engine: a plugin each developer installs, which the engine's repository neither ships nor needs (ADR-0248) |
| ibasho-corp/shuyi-crew#88 | A ticket another session has taken is held | nothing for the engine: Shuyi Crew's own `tickets ready` and `graph`; the engine's are its own |
| ibasho-corp/shuyi-crew#89 | `blocked_by` may name a ticket not yet written | nothing for the engine: Shuyi Crew's own process and skills |
| ibasho-corp/shuyi-crew#90 | The pane's snapshot names this worktree's run | nothing for the engine: the studio pane and its map, which the profile has no part in |
| ibasho-corp/shuyi-crew#91 | Tickets 0084-0085 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#92 | The conduct skill copied again | nothing for the engine: Shuyi Crew's own files |
| ibasho-corp/shuyi-crew#93 | Research: opening a run's session from the map | nothing for the engine: Shuyi Crew's own research |
| ibasho-corp/shuyi-crew#94 | No tracked file is a copy of another | nothing for the engine: Shuyi Crew's own files |
| ibasho-corp/shuyi-crew#95 | A landed session stays done, and a red `main` has one owner | nothing for the engine: Shuyi Crew's own process and skills |
| ibasho-corp/shuyi-crew#96 | A click on a worker opens it | nothing for the engine: the studio pane and its map, which the profile has no part in |
| ibasho-corp/shuyi-crew#97 | A session the user started records its own handle | nothing for the engine: Shuyi Crew's journal and the studio pane |
| ibasho-corp/shuyi-crew#98 | The conductor only starts tracks | nothing for the engine: the conductor's skill, in Shuyi Studio |
| ibasho-corp/shuyi-crew#99 | The map opens a run the user's own session works | nothing for the engine: the studio pane and its map, which the profile has no part in |
| ibasho-corp/shuyi-crew#100 | The conductor's turns stay short | nothing for the engine: the conductor's skill, in Shuyi Studio |
| ibasho-corp/shuyi-crew#101 | "How much I ask you" is a slider | nothing for the engine: the studio pane and its map, which the profile has no part in |
| ibasho-corp/shuyi-crew#102 | A worker's claims never make `main` a run | nothing for the engine: Shuyi Crew's journal, for a project that lands on its local main |
| ibasho-corp/shuyi-crew#103 | The conductor's bookkeeping runs off its turn | nothing for the engine: `step` reads the model and effort `tickets graph` gives already |
| ibasho-corp/shuyi-crew#104 | A studio press answers at once | nothing for the engine: the studio pane and its map, which the profile has no part in |
| ibasho-corp/shuyi-crew#105 | Shuyi Studio's mod passes the checker | nothing for the engine: Shuyi Studio's own code |
| ibasho-corp/shuyi-crew#106 | A commit through PowerShell is claimed first | nothing for the engine: Shuyi Studio's hooks |
| ibasho-corp/shuyi-crew#107 | `land` refuses an item with no `report` | nothing for the engine: the conductor's brief has each worker write its report first |
| ibasho-corp/shuyi-crew#108 | Tickets 0109 and 0110 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#109 | The studio shows only the conductor's course | nothing for the engine: the studio pane and its map, which the profile has no part in |
| ibasho-corp/shuyi-crew#110 | A game's work items and decisions, one file each | nothing for the engine: for a game's repository |
| ibasho-corp/shuyi-crew#111 | Ticket 0113 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#112 | The studio pane draws in the desktop app | nothing for the engine: the studio pane and its map, which the profile has no part in |
| ibasho-corp/shuyi-crew#113 | `init` writes a game's profile | nothing for the engine: for a game's repository, and it refuses where a profile is |
| ibasho-corp/shuyi-crew#114 | Ticket 0114 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#115 | A session knows when its pull request merged | nothing for the engine: Shuyi Crew's own process and skills |
| ibasho-corp/shuyi-crew#116 | An agreed second pull request is a draft | nothing for the engine: Shuyi Crew's own process and skills |
| ibasho-corp/shuyi-crew#117 | Shuyi Studio installs in one step | nothing for the engine: Shuyi Studio's installer |
| ibasho-corp/shuyi-crew#118 | `init` offers Shuyi Studio to teammates | nothing for the engine: for a game's repository |
| ibasho-corp/shuyi-crew#119 | Teammates get only released versions of Shuyi Studio | nothing for the engine: Shuyi Studio's installer |
| ibasho-corp/shuyi-crew#120 | The studio pane fits its width | nothing for the engine: the studio pane and its map, which the profile has no part in |
| ibasho-corp/shuyi-crew#121 | A course's run finds its peers in the journal | adopt → 3778 |
| ibasho-corp/shuyi-crew#122 | A speculative item's worker is told what it was scored against | nothing for the engine: Shuyi Crew's brief and `context`, from the footprints it reads already |
| ibasho-corp/shuyi-crew#123 | The watcher sees two runs on one file before either commits | nothing for the engine: inside `watch` |
| ibasho-corp/shuyi-crew#124 | Shuyi Studio for Codex | nothing for the engine: a plugin each developer installs (ADR-0248) |
| ibasho-corp/shuyi-crew#125 | The watcher wakes for the course's conflicts only | nothing for the engine: inside `watch` |
| ibasho-corp/shuyi-crew#126 | A ticket added during a course joins it in one call | nothing for the engine: inside `course`, through the same `graph` |
| ibasho-corp/shuyi-crew#127 | The conductor's hooks, long calls and restarts | nothing for the engine: Shuyi Studio and `land` |
| ibasho-corp/shuyi-crew#128 | `ticket start` in a conductor's worktree | nothing for the engine: Shuyi Crew's own command |
| ibasho-corp/shuyi-crew#129 | A desk on the map keeps a size you can click | nothing for the engine: the studio pane and its map, which the profile has no part in |
| ibasho-corp/shuyi-crew#130 | A path with a shell expansion is never claimed as written | nothing for the engine: inside `claim` and the commit hook |
| ibasho-corp/shuyi-crew#131 | The map's legend and rooms | nothing for the engine: the studio pane and its map, which the profile has no part in |
| ibasho-corp/shuyi-crew#132 | The conductor's unattended workers | nothing for the engine: the allowlist is for each developer's own settings |
| ibasho-corp/shuyi-crew#133 | Shuyi Studio for Grok Build | nothing for the engine: a plugin each developer installs (ADR-0248) |
| ibasho-corp/shuyi-crew#134 | "Up next" keeps its gap | nothing for the engine: the studio pane and its map, which the profile has no part in |
| ibasho-corp/shuyi-crew#135 | A room's title counts its workers | nothing for the engine: the studio pane and its map, which the profile has no part in |
| ibasho-corp/shuyi-crew#136 | The conductor keeps its context small | nothing for the engine: the conductor's skill, in Shuyi Studio |
| ibasho-corp/shuyi-crew#137 | `work say`, `reply` and `inbox` | adopt → 3778 |
| ibasho-corp/shuyi-crew#138 | Tickets: the 0.3.0 blockers from the engine run | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#139 | `step` starts an engine ticket | nothing for the engine: Shuyi Crew learned the model words the tickets use |
| ibasho-corp/shuyi-crew#140 | A run whose pull request merged holds no slot | nothing for the engine: Shuyi Crew reads the merge with `gh` |
| ibasho-corp/shuyi-crew#141 | A detached landing's result belongs to its run | nothing for the engine: inside `land` |
| ibasho-corp/shuyi-crew#142 | `land` pushes only fast-forwards | nothing for the engine: Shuyi Crew's side of the pre-push hook's rule against a forced push, which stays |
| ibasho-corp/shuyi-crew#143 | A landed item is never offered again | nothing for the engine: read from Shuyi Crew's journal |
| ibasho-corp/shuyi-crew#144 | The model list knows Opus 5.6 and Sonnet 5.6 | nothing for the engine: the open tickets name them already |
| ibasho-corp/shuyi-crew#145 | A worker's report is written outside its worktree | nothing for the engine: inside `report` and `land` |
| ibasho-corp/shuyi-crew#146 | A click on any desk opens its worker or says why not | nothing for the engine: the studio pane and its map, which the profile has no part in |
| ibasho-corp/shuyi-crew#147 | A watcher pass leaves the store's lock free | nothing for the engine: inside `watch` |
| ibasho-corp/shuyi-crew#148 | Shuyi Crew asks git each thing once | nothing for the engine: inside Shuyi Crew |
| ibasho-corp/shuyi-crew#149 | A course plans only its own tickets and what is running | nothing for the engine: the same footprint and conflict commands, run for fewer tickets |
| ibasho-corp/shuyi-crew#150 | A course keeps the user's worker limit | nothing for the engine: Shuyi Crew's course |
| ibasho-corp/shuyi-crew#151 | A run that only waits takes no worker slot | nothing for the engine: Shuyi Crew's planner |
| ibasho-corp/shuyi-crew#152 | A recorded conductor run on Shuyi Engine | nothing for the engine: the record is Shuyi Crew's, and what the run found is in the rows above |
| ibasho-corp/shuyi-crew#153 | Release 0.3.0 | nothing for the engine: the release this pin moves to |

## 2026-12-28: 0.3.0 → 0.3.1 (38 Shuyi Crew PRs), #0

Shuyi Crew's `v0.3.1` (`83ef6744`), moved by ticket 4740, which watches
every pull request. The profile gains `land.host_checks`, `pr_ready`,
`pr_state` and `pr_wait`, which 0.3.0 refuses, and loses `deadlines`.

| Shuyi Crew PR | What | Decision |
| --- | --- | --- |
| ibasho-corp/shuyi-crew#154 | Studio's marketplace and the 0.3.0 release ticket | nothing for the engine: Shuyi Crew's own release |
| ibasho-corp/shuyi-crew#155 | The 0.3.1 and 0.4.0 drafts | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#156 | A merge of `main` claims only the branch's own paths | nothing for the engine: inside Shuyi Crew's claims |
| ibasho-corp/shuyi-crew#157 | A push that runs the pre-push hook has a limit of its own | fixed: `shuyi-crew.ron` drops `deadlines.network_git_secs: 300` (ticket 4088): `land`'s push now runs under `push_secs`, 1200 s by default |
| ibasho-corp/shuyi-crew#158 | The band looks for Shuyi Crew again | nothing for the engine: Shuyi Studio's pane, band and map, which the profile has no part in |
| ibasho-corp/shuyi-crew#159 | A conductor's chat past 400K compacts or says so | nothing for the engine: Shuyi Studio's mod |
| ibasho-corp/shuyi-crew#160 | The commit hook checks every commit of a call | nothing for the engine: Shuyi Studio's hooks |
| ibasho-corp/shuyi-crew#161 | A detached landing charges its read id once | nothing for the engine: inside Shuyi Crew's `land` |
| ibasho-corp/shuyi-crew#162 | Standing rules in the repository, each with a guard | nothing for the engine: Shuyi Crew's own process |
| ibasho-corp/shuyi-crew#163 | `ticket start` and `claim` on a branch-only ticket | nothing for the engine: Shuyi Crew's own `xtask` |
| ibasho-corp/shuyi-crew#164 | A usage-window test on a slow machine | nothing for the engine: Shuyi Crew's own tests |
| ibasho-corp/shuyi-crew#165 | The versioning rule enforced | nothing for the engine: Shuyi Crew's own process |
| ibasho-corp/shuyi-crew#166 | A `context.item` command for its own packs | nothing for the engine: its profile names `context.item` already (ticket 4046) |
| ibasho-corp/shuyi-crew#167 | A file name holding `$` or a backtick can be claimed | nothing for the engine: inside Shuyi Crew's claims |
| ibasho-corp/shuyi-crew#168 | No overlap read in an unfinished merge's paths | nothing for the engine: inside `watch` |
| ibasho-corp/shuyi-crew#169 | The pane's goal and worker limit keep apart | nothing for the engine: Shuyi Studio's pane, band and map, which the profile has no part in |
| ibasho-corp/shuyi-crew#170 | The band never runs past its width | nothing for the engine: Shuyi Studio's pane, band and map, which the profile has no part in |
| ibasho-corp/shuyi-crew#171 | Tickets 0211 and 0212 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#172 | A changelog entry per ticket | nothing for the engine: Shuyi Crew's own changelog |
| ibasho-corp/shuyi-crew#173 | A run that only waits isn't messaged | nothing for the engine: inside `announce`, which the engine's workers run as before |
| ibasho-corp/shuyi-crew#174 | The pane says how old its reading is | nothing for the engine: Shuyi Studio's pane, band and map, which the profile has no part in |
| ibasho-corp/shuyi-crew#175 | `git merge --continue` claims what it commits | nothing for the engine: Shuyi Studio's hooks |
| ibasho-corp/shuyi-crew#176 | One line says whether a pull request can be merged | fixed: `shuyi-crew.ron` names `land.pr_ready`, `cargo xtask-process tickets pr-ready {branch}` (`crates/xtask/src/tickets/pr_ready.rs`, ticket 4740) |
| ibasho-corp/shuyi-crew#177 | The commit hook follows an absolute `git -C` | nothing for the engine: Shuyi Studio's hooks |
| ibasho-corp/shuyi-crew#178 | The automatic cap counts a running worker once | nothing for the engine: inside the cap; the profile sets no `session` need |
| ibasho-corp/shuyi-crew#179 | The map draws a desk only for a live worker | nothing for the engine: Shuyi Studio's pane, band and map, which the profile has no part in |
| ibasho-corp/shuyi-crew#180 | A Studio hook runs the checkout's build it names | nothing for the engine: Shuyi Studio's hooks |
| ibasho-corp/shuyi-crew#181 | The commit hook reads a Git Bash path | nothing for the engine: Shuyi Studio's hooks |
| ibasho-corp/shuyi-crew#182 | The "needs you" button | nothing for the engine: Shuyi Studio's pane, band and map, which the profile has no part in |
| ibasho-corp/shuyi-crew#183 | Finished items run their CI side by side | fixed: `shuyi-crew.ron` sets `land.host_checks: true`, `cargo xtask crew-pin --check` holds it, and `.claude/skills/work-ticket/reference/conducted.md` says each worker lands at once (ticket 4740) |
| ibasho-corp/shuyi-crew#184 | An old merged pull request never closes a new run | nothing for the engine: inside Shuyi Crew's journal |
| ibasho-corp/shuyi-crew#185 | A landing keeps a second name for its program | nothing for the engine: inside `land`; `pr-wait` does the same for xtask (ticket 4740) |
| ibasho-corp/shuyi-crew#186 | A conductor acts on its own course's runs only | nothing for the engine: the conductor's skill, in Shuyi Studio |
| ibasho-corp/shuyi-crew#187 | The course hears each merge by itself | fixed: `shuyi-crew.ron` names `land.pr_state` and `land.pr_wait`, `cargo xtask-process tickets pr-state` and `pr-wait` (`crates/xtask/src/tickets/hosted.rs`, ticket 4740); `land.landed` is left out |
| ibasho-corp/shuyi-crew#188 | A worker's memory measured | nothing for the engine: Shuyi Crew's own `session` need |
| ibasho-corp/shuyi-crew#189 | A hook-limit test on a loaded machine | nothing for the engine: Shuyi Crew's own tests |
| ibasho-corp/shuyi-crew#190 | Release 0.3.1 | nothing for the engine: the release this pin moves to |
| ibasho-corp/shuyi-crew#191 | Public pages no longer name Nick's game | nothing for the engine: Shuyi Crew's own pages |

## 2027-01-01: 0.3.1 → 0.4.1 (72 Shuyi Crew PRs), #1307

Shuyi Crew's `v0.4.1` (`b67697ee`), past its `v0.4.0`, moved by ticket
4746. Shuyi Crew now reads and hears GitHub's pull requests itself, so the
profile loses `land.pr_state` and `land.pr_wait`. It keeps `land.pr_ready`.

| Shuyi Crew PR | What | Decision |
| --- | --- | --- |
| ibasho-corp/shuyi-crew#192 | Studio's marketplace at v0.3.1 | nothing for the engine: Shuyi Crew's own release |
| ibasho-corp/shuyi-crew#193 | Tickets 0223 to 0225 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#194 | The cap weighs a worker's committed memory on Windows | nothing for the engine: inside the cap; the profile sets no `session` need |
| ibasho-corp/shuyi-crew#195 | `status` and the pane show unread messages | nothing for the engine: inside `status` and Shuyi Studio |
| ibasho-corp/shuyi-crew#196 | A held claim stops a landing, not a commit | nothing for the engine: inside `claim` and the commit hook |
| ibasho-corp/shuyi-crew#197 | Studio's one press updates Shuyi Crew on Windows | nothing for the engine: Shuyi Studio's pane, band and map, which the profile has no part in |
| ibasho-corp/shuyi-crew#198 | A branch whose item is done on `main` holds no live run | nothing for the engine: the optional `commands.done` is for a branch that never had a pull request, and every engine ticket has one |
| ibasho-corp/shuyi-crew#199 | Tickets 0229 to 0234 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#200 | In the desktop app a worker is a chat of its own | nothing for the engine: Shuyi Studio and `course --chats` |
| ibasho-corp/shuyi-crew#201 | A scope change the user types reaches a running worker | nothing for the engine: the optional `context.amend` is left out, and a worker reads the amendment in the journal |
| ibasho-corp/shuyi-crew#202 | Ticket 0236 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#203 | A listener's test never hangs | nothing for the engine: Shuyi Crew's own tests |
| ibasho-corp/shuyi-crew#204 | A dev build keeps file and line only | nothing for the engine: Shuyi Crew's own build |
| ibasho-corp/shuyi-crew#205 | Worktrees sized without opening each file | nothing for the engine: inside `status`, `plan` and `step` |
| ibasho-corp/shuyi-crew#206 | Touched tests before a push, all of them in CI | nothing for the engine: Shuyi Crew's own process; the engine's is ADR-0166 |
| ibasho-corp/shuyi-crew#207 | Studio's pane starts `shuyi-crew` only on a change | nothing for the engine: Shuyi Studio's pane, band and map, which the profile has no part in |
| ibasho-corp/shuyi-crew#208 | A fix claim reaches every live run | nothing for the engine: inside `fix` and the inbox |
| ibasho-corp/shuyi-crew#209 | `shuyi-crew run` keeps a build to its share of the cores | nothing for the engine: a command a worker may run, and no gate calls it |
| ibasho-corp/shuyi-crew#210 | `shuyi-crew run` measures each command's CPU | nothing for the engine: inside `run` |
| ibasho-corp/shuyi-crew#211 | `land` merges a ready pull request where a project opts in | nothing for the engine: `land.merge` is optional and left out: Nick merges each pull request |
| ibasho-corp/shuyi-crew#212 | A run can be paused and resumed | nothing for the engine: the conductor's journal |
| ibasho-corp/shuyi-crew#213 | A run that waits on another hears when it lands | nothing for the engine: inside the journal and `watch` |
| ibasho-corp/shuyi-crew#214 | A waiting pull request runs its CI again only where the merge touched what it rests on | nothing for the engine: `shuyi-crew pr` asks for `main` to be taken in where both sides changed one file, which GitHub never requires (`D-2026-11-28.46`); the optional `land.rerun_on`, which names more files, is left out |
| ibasho-corp/shuyi-crew#215 | What the conductor owes is in the journal | nothing for the engine: the conductor's skill and chat, in Shuyi Studio |
| ibasho-corp/shuyi-crew#216 | A worker's chat takes the course's next ticket | nothing for the engine: `course --chats`, in Shuyi Studio |
| ibasho-corp/shuyi-crew#217 | A worker's follow-up tickets join the course | nothing for the engine: inside `course`, through the same `graph` |
| ibasho-corp/shuyi-crew#218 | A sign-off item is shown as the change itself | nothing for the engine: the optional `land.preview` is left out |
| ibasho-corp/shuyi-crew#219 | Shuyi Crew's own repository opts in to `land.merge` | nothing for the engine: Shuyi Crew's own process |
| ibasho-corp/shuyi-crew#220 | The course reports groups out of balance | nothing for the engine: inside `course` |
| ibasho-corp/shuyi-crew#221 | A follow-up of another milestone stays off the course | nothing for the engine: inside `course`, from the milestones `graph` gives already |
| ibasho-corp/shuyi-crew#222 | Tickets 0236, 0248, 0249, 0250 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#223 | A worker's memory learned from its landings | nothing for the engine: inside the cap; the profile sets no `session` need |
| ibasho-corp/shuyi-crew#224 | A land lock never outlives its pull request | nothing for the engine: inside `land` |
| ibasho-corp/shuyi-crew#225 | Hands-off, a worker's permission prompt is denied | nothing for the engine: Shuyi Studio's hooks |
| ibasho-corp/shuyi-crew#226 | The map draws a room only while it has a desk | nothing for the engine: Shuyi Studio's pane, band and map, which the profile has no part in |
| ibasho-corp/shuyi-crew#227 | The conductor's chat is compacted at 400K in the desktop app | nothing for the engine: the conductor's skill and chat, in Shuyi Studio |
| ibasho-corp/shuyi-crew#228 | Tickets 0254 to 0261 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#229 | Tickets 0262 and 0263 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#230 | Shuyi Crew reads a GitHub pull request itself | fixed: `shuyi-crew.ron` names no `land.pr_state`, and `tickets pr-state` is gone (ticket 4746). `land.pr_ready` stays: Shuyi Crew's own verdict reads no review thread, needs no `ci-result`, and waits without end on a stale test merge |
| ibasho-corp/shuyi-crew#231 | The main chat takes no turn for a notice that needs nothing | nothing for the engine: the conductor's skill and chat, in Shuyi Studio |
| ibasho-corp/shuyi-crew#232 | `watch` hears every open pull request live by itself | fixed: `shuyi-crew.ron` names no `land.pr_wait`, `tickets pr-wait` is gone, and `cargo xtask crew-pin --check` refuses both fields, which would stop these listeners (ticket 4746) |
| ibasho-corp/shuyi-crew#233 | One refused fetch is said once | nothing for the engine: inside `land` and `watch` |
| ibasho-corp/shuyi-crew#234 | Tickets 0245, 0268, 0269 and 0074 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#235 | Shuyi Crew's own `pr-state` and `pr-wait` go | nothing for the engine: Shuyi Crew's own process |
| ibasho-corp/shuyi-crew#236 | `pr --add` registers a pull request with no item | nothing for the engine: a command the conductor runs |
| ibasho-corp/shuyi-crew#237 | `watch --until-event` ends only for something to do | nothing for the engine: inside `watch` |
| ibasho-corp/shuyi-crew#238 | Ticket 0270 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#239 | Ticket 0274 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#240 | Tickets 0271, 0272, 0273 and 0275 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#241 | `step` and `status` name each pull request not watched live | nothing for the engine: inside Shuyi Crew and Shuyi Studio's `Stop` hook |
| ibasho-corp/shuyi-crew#242 | Tickets 0276 and 0277 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#243 | A course of chats is watched live too | nothing for the engine: inside `watch` |
| ibasho-corp/shuyi-crew#244 | The conduct skill runs the one watcher | nothing for the engine: the conductor's skill and chat, in Shuyi Studio |
| ibasho-corp/shuyi-crew#245 | Studio says when a pull request isn't watched live | nothing for the engine: Shuyi Studio's pane, band and map, which the profile has no part in |
| ibasho-corp/shuyi-crew#246 | Tickets 0281 and 0282 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#247 | Listeners of ended pull requests are deleted | nothing for the engine: inside `watch` |
| ibasho-corp/shuyi-crew#248 | A course of chats seen watched in the desktop app | nothing for the engine: Shuyi Crew's own record |
| ibasho-corp/shuyi-crew#249 | Release 0.4.0 | nothing for the engine: Shuyi Crew's own release |
| ibasho-corp/shuyi-crew#250 | Studio's marketplace at v0.4.0 | nothing for the engine: Shuyi Crew's own release |
| ibasho-corp/shuyi-crew#251 | Tickets 0283 to 0289 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#252 | Ticket 0290 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#254 | Tickets 0264 and 0291 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#256 | Tickets 0292, 0294 and 0295 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#257 | Tickets 0296 to 0304 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#258 | A pass over a big course takes seconds | nothing for the engine: inside `watch` |
| ibasho-corp/shuyi-crew#259 | 50 open pull requests are read a few at a time | nothing for the engine: inside Shuyi Crew's reading of GitHub |
| ibasho-corp/shuyi-crew#260 | Ticket 0298 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#261 | Ticket 0307 | nothing for the engine: Shuyi Crew's own tickets |
| ibasho-corp/shuyi-crew#262 | A merge is heard within seconds of the watcher's start | nothing for the engine: inside `watch` |
| ibasho-corp/shuyi-crew#263 | A run only behind what its pull request merged is landed | nothing for the engine: inside Shuyi Crew's journal |
| ibasho-corp/shuyi-crew#264 | A pull request opened during a course joins it | nothing for the engine: inside `watch` |
| ibasho-corp/shuyi-crew#265 | Release 0.4.1 | nothing for the engine: the release this pin moves to |
