---
id: "3448"
title: "A light shuyi-process crate: the ticket lint, set up per repository, run by the engine's xtask and by a game's"
type: infra
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: decision
completed:
---

# 3448 — A light `shuyi-process` crate: the ticket lint, set up per repository

## Context

Found by the redundancy sweep of 2026-11-28. The game keeps its own
forks of the engine's repository-process tools, and has been porting more
of them one ticket at a time. The game's pin is `230080db`
(`gh api repos/ibasho-corp/visions-of-shuyi/contents/shuyi-engine.rev`).

**What the game has today**, in its light process crate (game#0188,
done):
- `crates/xtask/src/tickets.rs`: 1,193 lines, 516 before its tests.
- `pr_size.rs`: 968 lines, 446 before its tests.
- `mentions.rs`: 94 lines.

They share about 40 functions with the engine's copies, by name and by
body: `check_enum`, `scalar_string`, `string_list`, `parse_ticket`,
`check_unique_ids` and `check_blocked_by_exists` in the lint, and
`numstat`, `untracked_lines` and `hook_json` in pr-size (the engine's
`runs_a_pr_step` became `pr_step` in `pr_size/command.rs`, ticket 3950). The engine's `crates/xtask/src/tickets.rs` says it was ported
from the game's lint, and `pr_size.rs` from the game's ADR-0101 tool.
They have drifted apart since.

**What the game plans to port.** Each ticket says it ports a done
engine twin rather than designing one:
- game#0131 (done): ticket numbers and blockers across parallel PRs.
- game#0144 (done): next-id across open PRs (engine 2052).
- game#0143 (open): the ticket a PR is for, read from its title (engine
  2051).
- game#0147 (open): done boxes, stale blockers and follow-ups left in prose
  (engine 2023 and 2059).
- game#0181 (open): stub and parked tickets and estimates (engine
  `tickets/size.rs`).

Those were about 2,000 planned lines, on top of the 2,161 the game kept
on 2026-11-28; the done ones are in it now (checked 2026-12-21).
game#0145 (the gates runner, done) is 3449's, and game#1423 (open) takes
the shared crate in place of the copies.

**What stopped this before.** game#0145, 0147 and 0181 put "an engine
command for every game" **Out**, as an engine step that needs Nick's OK.
That is this ticket's Nick input. The precedent is 3403, which shipped
`trim-targets` and `seed-target` to games through `shuyi-cli`.

**Ids are reserved in one place, and it is not this crate** (the retro
of PRs #838–#941, 2026-12-14). Three programs now pick and reserve
ticket numbers, each its own way:
- the engine's `cargo xtask next-id` (`crates/xtask/src/ids.rs`, 1,342
  lines; reservations as refs `refs/shuyi/ids/<kind>/<n>` on `origin`,
  tickets 2052 and 3564);
- Shuyi Crew's `shuyi-crew id new|reserve|check` (crew#0034, done;
  `crates/shuyi-crew/src/ids.rs` in `ibasho-corp/shuyi-crew`, 2,138
  lines; refs `refs/shuyi-crew/ids/<kind>/<number>`, its
  `docs/ids.md`), for any project whose `shuyi-crew.ron` has an `ids`
  section;
- the game's `cargo xtask next-id` (its `crates/xtask/src/ids.rs`,
  game#0144), which reads `origin/main` and the open PRs and reserves
  nothing; game#1423 plans to take the engine's from this crate.

The engine's profile for Shuyi Crew, `shuyi-crew.ron`, has no `ids`
section, and its line 14 points Crew's `id new` at the engine's own
allocator (`new_id: Some("cargo xtask next-id ticket {block}")`), so the
engine uses one of them today. Moving the engine's `next-id` into this
crate for games would add a fourth home for the same job. Since
2026-12-12 developing the engine and the game requires Shuyi Crew, and
the game pins its own Shuyi Crew (`D-2026-12-20.2`, which revised the
decision of 2026-12-12 that it ran the one its engine pins). So a game
reserves ids through Shuyi Crew's `id`, and `next-id` stays out of this
crate. What the engine
ships never needs Shuyi Crew (`AGENTS.md`, *Sibling repositories*),
which is one more reason it can't carry a `next-id` that calls it.

**A light crate, not `shuyi-cli`.** The game's process crate was split
out of its xtask (game#0188) so that the commit hooks build in seconds.
`shuyi-cli` is too heavy for it. So the shared code goes in a new crate
whose only dependencies are `serde`, `serde_norway` and `serde_json`.

**Either order with 4203:** if 4203 is done, `shuyi-cli-base` (the engine lint and the other engine-free modules of `shuyi-cli`) stays a separate light crate from `shuyi-process`; if not, nothing to do.

Amended 2026-12-22 (audit): the names of pr-size's function and 4203's crate follow the code and that ticket.

## Nick input

**Decision:** may the engine ship its repository-process tools to every
game? These are the ticket lint here, and pr-size and the gates runner
in 3449 (ids come from Shuyi Crew's `id`, above). A game made with `shuyi new` would get them as
`cargo shuyi tickets …`, and the game would drop its copies. Ask with
the `ask-nick` skill before step 2. The options:

1. **Yes, in the engine:** a light crate here, and a command for every
   game, as this ticket is written.
2. **Shuyi Crew has them, beside its `ticket_lint.rs`.** Since
   2026-12-12 developing the engine and the game requires Shuyi Crew, and
   it lints tickets already. The engine ships nothing more, and a game that
   doesn't use Shuyi Crew gets nothing. This ticket and 3449 are then
   deleted, once game#1423 waits on the Shuyi Crew ticket instead.
3. **No:** the crate is still the engine's own, and the game keeps its
   copies.

*Recommended:* 2. Both repositories run Shuyi Crew already, so one lint
replaces three, and the engine ships nothing its games don't play with.

## Open questions

- Q1 [product] May the engine ship its repository-process tools (the
  ticket lint here, pr-size and the gates runner in 3449) to every game?
  Or do they go to Shuyi Crew, or stay the engine's own?
  | default: Shuyi Crew (option 2) | open
- Q2 [fact] Does Shuyi Crew already offer a ticket lint to the projects
  that use it? | default: yes, as option 2 says | settled by doc:
  Shuyi Crew's `xtask/src/ticket_lint.rs`: no. It is that repository's
  own development tool, and the `shuyi-crew` program has no command for
  it, so option 2 is new work there
- Q3 [fact] Does the game mark a parked ticket with `status: parked`?
  | default: yes, as Scope says | settled by doc: game#1423: no. It uses
  a `Parked:` title with `status: blocked`, as the engine does

## Progress

- Orientation done (2026-12-30), no code written. Every branch of the
  work depends on Q1 (option 2 deletes this ticket), so it waits for
  Nick. Next: record his answer in `docs/decisions.md` (`ask-nick`),
  then for 1 or 3 size the move again (the lint is 3,910 lines in
  `crates/xtask/src/tickets.rs` with its tests, and more in `tickets/*.rs`;
  the 1,400 estimate looks low), run `shuyi-crew announce 3448 --json`,
  and start step 1. For 2, write the Shuyi Crew ticket and follow 3449's
  note on deleting both.

## Scope

**In:**
- **A new crate, `crates/process` (`shuyi-process`)**, with its line in
  `tools/layers.ron`. It is pure apart from reading files and running
  `git` and `gh`, both behind a trait so the tests reach no network.
- **The engine's ticket lint core moves into it**:
  - the front matter and its checks;
  - ids, blocks and the `blocked_by` existence;
  - the either-order clauses and their names back;
  - done boxes, stale blockers and estimates (`tickets/size.rs`);
  - the PR title rules (`tickets/pr.rs`);
  - not the reservation guard (`tickets/reserved.rs`): a hook, below.
- **A repository's rules become config**, read from one RON file
  (`tools/process.ron` here):
  - the id blocks, the types and statuses;
  - the other repository's prefix (`game#` here, `engine#` in a game);
  - whether a parked ticket is marked by a `Parked:` title or by
    `status: parked`;
  - whether a blocked ticket may have an empty `blocked_by`;
  - the size thresholds.
- **A repository's own rules stay as hooks** it passes in: for the game,
  the Nick-quote warning and the playtest headings; for the engine, the
  lint's check that a new ticket's number is reserved
  (`crates/xtask/src/tickets/reserved.rs`, which reads `refs/shuyi/ids/`
  through `crates/xtask/src/ids.rs`; both stay in xtask). A game that reserves through Shuyi Crew checks with
  `shuyi-crew id check` in its own CI, not through this crate. The
  engine's `cargo xtask ticket-lint` and `next-id` keep every message
  and exit code they have today.
- **`cargo shuyi tickets lint`** for a game, through `shuyi-cli` as 3403
  did, if Nick says yes.
- **The API is additive:** a new crate. The xtask is not public.
- **Estimated size:** about 1,400 lines (code 500, tests 500, docs and
  config 400). Most of the code is moved, not written.
- **Split:** past 1,500 lines, split the `cargo shuyi tickets` commands
  and their docs off into a new ticket. Keep the crate and the engine's
  use of it here.

**Out (do not do):**
- pr-size and the gates runner: 3449.
- The game's adoption: game#1423. It deletes the game's `tickets.rs`
  and its ports.
- Changing any engine lint rule: the engine's tickets must pass exactly
  as before.
- `next-id` and id reservations: Shuyi Crew's `id` (crew#0034) is the
  one place. The engine's `next-id` stays in xtask, and 3973 moves it
  and the reservation guard onto Shuyi Crew's `id`. The game's half
  (taking Shuyi Crew's `id` instead of a port) is game#1423's to
  settle. **Either order with 3973's follow-up** (3973 keeps
  `tickets/reserved.rs` as the guard while old branches still reserve,
  and files the follow-up that removes it): if that follow-up is done,
  the engine's reservation hook is its call of `shuyi-crew id check`, and
  `tickets/reserved.rs` is gone; if not, the hook is
  `tickets/reserved.rs`, and the follow-up replaces the hook's body.
- **From 3963 (done):** xtask has a light build (`cargo xtask-process`,
  ADR-0236), which the lint's new crate joins, and `refs` is in
  `crates/xtask/src/refs.rs`: leave it in xtask. xtask's one git runner
  and `changed` are 4213's. **Either order with 4213:** if 4213 is done,
  its one git runner and `changed` sit in `crates/xtask/src/git.rs`:
  move them into `shuyi-process` with the lint (behind the crate's git
  trait); if not, nothing to do (4213 puts them beside the lint in
  `shuyi-process`).

## Implementation steps

1. Create the crate. Move the lint's parsing and checks from
   `crates/xtask/src/tickets.rs` (and `tickets/*.rs`), with their
   tests. `ids.rs` stays in xtask. The xtask keeps thin callers.
2. Ask Nick (the `ask-nick` skill). Record his answer in
   `docs/decisions.md`.
3. Turn every engine-specific constant into a `Config` field read from
   `tools/process.ron`. Defaults are the engine's values.
4. Read the game's `tickets.rs` (public repository) for the rules it
   has and the engine lacks. Make each one a config field or a hook,
   and port its test cases.
5. If Nick said yes, add `tickets lint` to the `shuyi-cli` tool program
   and the template's alias, and document it in the skill pack
   (`skills/`).
6. Write an ADR (the `write-adr` skill): one process crate for every
   repository.

## Acceptance criteria

- [ ] `cargo xtask ticket-lint` passes and fails on exactly the same
      tickets as before the move.
- [ ] A test repository with the game's config (`engine#` prefix,
      `status: parked`) lints with the game's rules.
- [ ] `shuyi-process` builds with only `serde`, `serde_norway` and
      `serde_json` (`cargo tree -p shuyi-process`).
- [ ] Nick's answer is in `docs/decisions.md`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the moved tests, plus config parsing and the game-shaped
  config's cases.
- Integration: the lint over a fixture `tickets/` folder for each
  config.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
