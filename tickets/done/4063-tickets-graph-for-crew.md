---
id: "4063"
title: "Shuyi Crew can run a course on an engine milestone: `cargo xtask tickets graph --json` lists every open ticket as its graph v1"
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-20
---

# 4063 — Shuyi Crew's course gets the engine's ticket graph

## Context

A request from Shuyi Crew: crew#0074
([`tickets/open/0074-a-recorded-course-on-an-engine-milestone.md`](https://github.com/ibasho-corp/shuyi-crew/blob/main/tickets/open/0074-a-recorded-course-on-an-engine-milestone.md)),
which waits on this ticket (`engine#?graph-command` in its
`blocked_by` until Shuyi Crew writes this id there). This ticket
doesn't wait on it.

**The job:** Nick says "let's work on 3D today", and a course on the
engine's milestone `Engine: 3D` starts: Shuyi Crew unfolds the goal into
its tickets and their blockers, plans waves, and knows before it starts
a ticket whether it needs Nick (a decision, a setup, a sign-off).

**The generic shape:** a read-only command a work orchestrator runs on
any checkout: every open work item, ready or not, as JSON, each with its
milestone, what it still waits for, what it needs of a person, whether
it is parked, and how a worker starts it.

**An example outside games:** a docs site whose agents work issues by
release would answer the same question: "which open pages belong to the
2.0 release, which wait on which, and which need the editor's call".

**Why the engine must answer it.** `shuyi-crew course <goal>` reads the
graph from the command `commands.graph` in the project's
`shuyi-crew.ron` and refuses to start without one (Shuyi Crew's
`crates/shuyi-crew/src/course.rs`, *`course` needs `commands.graph`*).
`plan`, `status` and `land` run it too when it is given: `plan` reads
each ready item's need of the user from it, and `land` whether an item
is a sign-off one. The engine's profile ([`shuyi-crew.ron`](../../shuyi-crew.ron))
names no `graph`, so no course can run here, and every engine ticket
looks to Shuyi Crew as if it needed no one. Shuyi Crew parses no ticket
file (its `AGENTS.md`, rule 4), so the answer is the engine's to give,
as 4046 and 4047 gave the context pack's.

`cargo xtask tickets ready --all --json` comes close, but its `waiting`
rows fold the wait, the park and the rest into one `reason` string, and
neither they nor `ready` carry the milestone or `nick_input`.

**The format Shuyi Crew reads**, `shuyi-crew/graph/v1` (Shuyi Crew's
[`docs/shuyi-crew-ron.md`](https://github.com/ibasho-corp/shuyi-crew/blob/main/docs/shuyi-crew-ron.md),
*The graph JSON, version 1*, and its schema
[`docs/schemas/graph.v1.json`](https://github.com/ibasho-corp/shuyi-crew/blob/main/docs/schemas/graph.v1.json)):
one object with `items`, an array, each item an object:

- `id` (string, required): the ticket id, as `tickets ready` and
  `tickets footprint` name it.
- `title` (string or null), `milestone` (string or null): what a
  course's goal may name. Shuyi Crew matches a goal word against the
  whole milestone, ignoring case (its `goal_ids`), so `shuyi-crew course
  "Engine: 3D"` takes the 71 open tickets of that milestone (count of
  2026-12-20).
- `waits_for` (array of strings, default empty): the ids it still waits
  for, not done, whatever repository they are in (`2100`, `game#1300`,
  `crew#0073`).
- `human` (`"decision"`, `"setup"`, `"sign-off"` or null): the ticket's
  `nick_input` when it isn't `none`. On 2026-12-20, 31 open tickets are
  `decision`, 27 `setup` and 19 `sign-off`.
- `parked` (bool, default false).
- `reason` (string or null): why it isn't ready when that is neither a
  wait nor parked, in the project's words (`in progress`).
- `branch`, `model`, `effort` (string or null), `agents` (integer ≥ 1
  or null): how Shuyi Crew's `step` starts it (crew#0102): the branch,
  the model pair `<claude word> / <openai word>` and the effort word.
  An item without `model` and `effort` is planned but not started by
  `step`.

Shuyi Crew's `GraphV1` and `GraphItem` don't deny unknown fields
(`crates/shuyi-crew/src/answers.rs`), so this repository's `schema`
field (3770) may stay at the top, as `tickets show` keeps it.

**The pin.** The pinned Shuyi Crew, 0.2.0 (`crates/xtask/Cargo.toml`,
[`docs/crew-pins.md`](../../docs/crew-pins.md)), has no
`commands.graph`, and its `shuyi-crew.ron` reader denies unknown fields:
naming `graph` in the profile while the pin is 0.2.0 fails every
subcommand of CI's `crew` job. Shuyi Crew's `main` reads it; its next
release is crew#0073 (0.3.0). So this ticket ships the command whatever
the pin, and names it in the profile only when the pin reads it (Scope).

## Nick input

None.

## Scope

**In:**
- `cargo xtask tickets graph --json`, with the `--game-repo <path>` and
  `--crew-repo <path>` of `tickets ready`: every ticket in
  `tickets/open/`, in `tickets ready`'s order (ready ones first, as it
  ranks them, then the rest), as `shuyi-crew/graph/v1` with this
  repository's `schema` field first (`shuyi-tickets/graph/v1`):
  - `id`, `title` (the front matter's), `milestone` (the front matter's,
    as written: `Engine: 3D`, `After MVP`);
  - `waits_for`: the ids of its `blocked_by` not done, read as `tickets
    ready --all` reads them (`crates/xtask/src/tickets/ready.rs`'s
    `all_waits` and its siblings' reading): an engine id not in
    `tickets/done/`, a `game#` or `crew#` id not done in its repository.
    A sibling's ticket that couldn't be read stays in `waits_for`, with
    `tickets ready`'s stderr warning;
  - `human`: `nick_input` when it isn't `none`, the same word;
  - `parked`: `true` for a `Parked:` title, left out otherwise;
  - `reason`, for a ticket not parked and with no wait left: `in
    progress` for `status: in-progress`, `status: blocked` for
    `status: blocked`, the lint failure `tickets ready` prints for one
    that fails the ticket lint, else left out;
  - `branch`: `t<id>-<slug>`, the slug the file name's after its id
    (`t4063-tickets-graph-for-crew`); `model` and `effort`: the front
    matter's, as written; `agents`: left out (the engine's tickets have
    no `agents:` line; Shuyi Crew reads one).
  Without `--json`: the same as text, one ticket a line (id, milestone,
  then what holds it), for a person; it promises nothing.
- Its schema, generated from the report's type, as
  `tools/ticket-commands/graph.v1.schema.json`, and the report in
  `crates/xtask/src/ticket_commands.rs`'s `Report` impls, so
  `ticket-commands --check` guards it like the other answers.
- A row and a paragraph in [`docs/ticket-commands.md`](../../docs/ticket-commands.md),
  as the other commands Shuyi Crew reads have.
- The profile's line, `graph: Some("cargo xtask-process tickets graph
  --json")` in [`shuyi-crew.ron`](../../shuyi-crew.ron)'s `commands`:
  **if the pinned Shuyi Crew reads `commands.graph`** when this ticket
  is worked (`cargo xtask crew` then `"$(cargo xtask crew)" plan
  --agents 4` passes with the line in), add it, and CI's `crew` job's
  `plan` step runs it from then on; **if not**, leave the profile as it
  is and write it in the completion notes: the `Crew pin:` PR that
  moves the pin to a release reading `commands.graph` adds the line, as
  its step 2 writes the profile "as the new release reads it"
  ([`docs/crew-pins.md`](../../docs/crew-pins.md), *How a pin moves*).

**Out (do not do):**
- Any change to `tickets ready`'s answer or its schema: `graph` is a
  new command beside it, so `ready.v1` doesn't move.
- Matching a short goal (`3D`) to a milestone (`Engine: 3D`): Shuyi
  Crew's `goal_ids` decides how a goal names a milestone; the engine
  prints the milestone as the ticket writes it.
- Writing `engine#4063` into crew#0074's `blocked_by`, and the recorded
  course itself: Shuyi Crew's, in its repository.
- A move of the Shuyi Crew pin: the `crew-pin` issue's PR.
- An `agents:` front-matter line for engine tickets.

## Implementation steps

1. `crates/xtask/src/tickets/graph.rs`: a `Report` (`items:
   Vec<Item>`) with `serde` and `schemars` like `ready.rs`'s, its
   optional fields `skip_serializing_if` so a field with no value is
   left out. Build it from `ready::ready`'s `Listing` with `all` true
   (its ready rows, its waiting rows and its unread rows, each ticket
   once), taking `waits`, the park and the other reasons apart rather
   than from the text `why`: the frontmatter (`Ticket::fields`) gives
   `milestone`, `nick_input`, `model`, `effort` and the title's
   `Parked:`. If `Row` doesn't keep what is needed apart, add the
   fields to `Row`; `tickets ready`'s output doesn't change.
2. `crates/xtask/src/main.rs`'s `tickets_command`: `graph` beside
   `ready`, with the same `--game-repo`/`--crew-repo` reading
   (`tickets_ready`).
3. `crates/xtask/src/ticket_commands.rs`: `impl Report for
   graph::Report` (`COMMAND = "graph"`, `VERSION = 1`); `cargo xtask
   ticket-commands --write` writes the schema.
4. `docs/ticket-commands.md`: the row and the paragraph.
5. The profile's line, as the Scope's either-or says.
6. By hand, with Shuyi Crew's `main` built (`shuyi-crew`, the one Shuyi
   Studio installs, or `cargo build -p shuyi-crew` in a checkout of
   it), the profile line in (locally only if the pin doesn't read it
   yet): `shuyi-crew course "Engine: 3D" --ack R<n>` (the `R<n>` its
   refusal names) prints a course. Write what it printed, shortened, in
   the completion notes.

## Acceptance criteria

- [x] `cargo xtask tickets graph --json` prints one JSON object whose
      `schema` is `shuyi-tickets/graph/v1` and whose `items` holds one
      entry per file in `tickets/open/`, no other.
- [x] A ticket blocked by an open engine ticket and by a done one has
      only the open one in `waits_for`; a parked ticket has `parked:
      true`; a `nick_input: sign-off` ticket has `human: "sign-off"`; a
      `status: in-progress` ticket with nothing to wait for has
      `reason: "in progress"`; a ticket with `nick_input: none` has no
      `human`.
- [x] Each item's `branch` is `t<id>-<slug>` from its file name, and its
      `model` and `effort` are its front matter's.
- [x] `tools/ticket-commands/graph.v1.schema.json` exists, and
      `cargo xtask ticket-commands --check` passes.
- [x] `docs/ticket-commands.md` lists `tickets graph --json`.
- [x] Either the profile names `graph` and CI's `crew` job passes with
      it, or the completion notes say the pin doesn't read it yet and
      the `Crew pin:` PR adds it.
- [x] By hand, Shuyi Crew's `main` starts a course on `Engine: 3D` in
      this checkout (step 6), written in the completion notes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit, in `crates/xtask/src/tickets/graph.rs`, on fixture tickets as
  `ready.rs`'s tests build them: each case of the second criterion,
  plus a ticket waiting on `game#NNNN` and `crew#NNNN` read as done and
  as not done (the `SiblingTickets` the tests of `ready` use).
- The output's shape pinned: one fixture's whole answer compared as
  JSON with a written expected value (not pasted from the output), so
  a renamed or dropped field fails.
- The schema test `ticket_commands` already runs for every `Report`.

## Completion notes

- `cargo xtask tickets graph [--json] [--game-repo <path>] [--crew-repo
  <path>]` (`crates/xtask/src/tickets/graph.rs`) reads `tickets ready
  --all`'s listing, each ticket once: ready, then the unread, then the
  rest. `Row` keeps the ticket's frontmatter and path so the wait, the
  park and the reason come apart; `ready`'s text and JSON don't change.
  `TicketFields` gains `model`, read as written. `reason` is `ready`'s
  own why, given only when the ticket is neither parked nor waiting.
- On this checkout (2026-12-20): 949 items for 949 files in
  `tickets/open/`, 71 of `Engine: 3D`, `human` 31 `decision`, 27
  `setup`, 19 `sign-off`, as the ticket counted.
- Deviation: `docs/crew-pins.md`'s *The pin* gains a paragraph saying
  `graph` waits outside the profile until the pin reads it, so the pin
  PR that moves past 0.2.0 finds the line to add.
- Two files with the same id in `tickets/open/` give one item:
  `tickets ready` reads open tickets by id. Such a pair fails the ticket
  lint, so it never reaches `main`.
- Profile: the pinned Shuyi Crew, 0.2.0, is still its newest release
  (`gh api repos/ibasho-corp/shuyi-crew/releases/latest`: `v0.2.0`), and
  its reader denies `commands.graph`, so `shuyi-crew.ron` is unchanged.
  The `Crew pin:` PR that moves the pin to a release reading
  `commands.graph` (crew#0073's 0.3.0) adds
  `graph: Some("cargo xtask-process tickets graph --json")`, as its
  step 2 writes the profile as the new release reads it.
- By hand (step 6), on this branch at its first commit, with Shuyi
  Crew's `main` (`52ce0920`) built and the profile line in locally
  only: `shuyi-crew course "Engine: 3D" --ack R37` printed course E39 on
  `Engine: 3D`, 109 items (its 71 and the tickets they wait on), nothing
  off it run (no `--fill`), then ten waves: wave 1 runs 1123, 2335, 2337, 2340, 2721,
  3079 and 3807, holds 2363, 3227 and 3238 at the cap of 8 and 1119,
  3017 and 3101 as parked; waves 2 to 10 hold the rest on their
  blockers (wave 10: 3156, after 2122, 3115 and 3155); `parked in it (a
  question to the user: only they unpark one): 1119, 3017, 3101, 1122,
  3102, 1120, 3103`.
- Book: none, `cargo xtask` is the engine's own tooling, not a game's
  API; its readers' page is `docs/ticket-commands.md`.
- Skills: none, the new schema is a ticket command's, which no shipped
  skill reads; `docs/ticket-commands.md` is its home.
- No ticket command breaks: `graph` v1 is a new command, and
  `ready.v1` is unchanged.
- No break: `xtask` is not published, and no public item changed.
- Game: nothing to adopt, the command is the engine's tooling for its
  own tickets.

Follow-ups: none
