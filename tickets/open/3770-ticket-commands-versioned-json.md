---
id: "3770"
title: "The ticket commands other tools read answer in versioned JSON with a schema each, and a PR that breaks one says so on a Ticket commands line"
type: infra
milestone: "Engine: studio"
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3770 — Versioned JSON for the ticket commands

## Context

ADR-0210 §3: a sibling tool reaches the engine only through commands the
engine owns, and adapts to their output. Today those are `cargo xtask
tickets ready`, `tickets footprint <id> --json`, `tickets conflicts
<ids> --json`, `tickets doubt --json` and `cargo xtask next-id ticket
<block>` (`AGENTS.md`, *Sibling repositories*; crew#0002 reads them).
None has a promise about its output:

- `tickets ready` prints lines for a person and has no `--json`
  (`crates/xtask/src/tickets/ready.rs`, `run`);
- `footprint`, `conflicts` and `doubt` print `serde_json` of their
  report types (`Footprint` in `tickets/footprint.rs`, the report in
  `conflicts.rs`'s `run`, `doubt.rs`'s `run`), whose fields change
  whenever their tickets change them, with no version and no schema;
- `next-id` prints one number a line, its form written nowhere.

The engine's public API has a gate and a `Breaking:` line for each
break (ADR-0038), and the tool contract a version that rises only on a
break (ADR-0150). These commands are `xtask`, outside both, so a tool
that pins an engine revision (as the game pins one, `docs/engine/pins.md`
in the game) has nothing to read when it moves its pin but the outputs
themselves. Nick asked on 2026-12-12 for Shuyi Crew to pin the engine as
the game does, before its first release (crew#0005). Crew's side, the pin
and its watcher, is its own ticket (crew#0006); this is the engine's
side, which serves any tool that reads these commands and waits on
nothing of Crew's (ADR-0210 §2).

## Nick input

None.

## Scope

**In:**
- **`tickets ready --json`**: the ready list as JSON, from a new owned
  report type beside the text form (`ready.rs`'s `Row` and `Listing`
  borrow, so they don't serialize): each ready ticket's `id`, `title`,
  `position` (1-based, the order `ready` prints), `rank` (its `rank:`
  field, or null) and `roadmap_row` (the first `docs/ROADMAP.md` row
  naming it, or null); with `--all`, `waiting`, each with `id`, `title`
  and `waits_for` (the ids, and the reason line the text prints); and
  the game-unread section as `unread`. The text form stays as it is.
- **A schema per answer.** Each JSON answer of `ready`, `footprint`,
  `conflicts` and `doubt` gains a first field `"schema":
  "shuyi-tickets/<command>/v<N>"`, starting at `v1`: a field declared
  first in each report type (serde writes fields in declaration order;
  `conflicts` and `doubt` build their reports in `run`, so each gets a
  named report type to derive on). Its JSON Schema is
  `tools/ticket-commands/<command>.v<N>.schema.json`, generated from the
  report types with `schemars::schema_for!` (`schemars` is a workspace
  dependency, MIT OR Apache-2.0: `xtask` takes it with `workspace = true`
  and the `std` feature, so `cargo deny` stays as it is), and a test
  fails when the generated schema differs from the file, naming
  `cargo xtask ticket-commands --write`, as `crates/cli/tests/it/schemas.rs`
  does for the contract's schemas. No JSON Schema validator is added: an
  answer "matches its schema" when it deserializes back into its report
  type and its top-level keys are the schema's `properties`.
- **`next-id`'s form written down**: one id a line, nothing else on
  stdout, warnings on stderr (as `crates/xtask/src/main.rs`'s `next-id`
  arm prints them today); the docs page says it. The printing moves
  from that arm into `ids::print(&Outcome, &mut impl Write, &mut impl
  Write)`, so a test can hold it.
- **What breaks one**, decided by `cargo xtask ticket-commands --check`
  from the schema files at the merge base of the PR's base ref (the ref
  `docs_rules.rs`'s `base_of` names) and `HEAD`, computed with `git
  merge-base` as its `changed_files` does, so a `main` that moved on
  isn't compared: a property removed or renamed, its `type` changed, a
  name added to or removed from `required` (a field no longer always
  written fails a reader that requires it), or an `enum` value added or
  removed (a reader
  validating against the old schema would refuse a new value, such as
  a new `doubt` kind), or a numeric bound or `format` changed
  (`minimum`, `maximum`, `format`: a field that goes from `u16` to `u32`
  stays an `integer` but loses its `maximum`, and an old reader refuses
  a value past it), compared recursively through `properties`,
  `items`, `$defs` and `$ref`, and `anyOf` for an `Option`. A new
  optional property and descriptions are not breaks. A break raises `<N>`: a new `v<N+1>`
  file, compared with the highest older version; the old file stays, so
  a tool can say which it read. A new version identical in shape to the
  one before fails as a version raised with no break.
- **Old versions stay answerable.** The tools that read these commands
  pin the engine, or are pinned by it, several versions apart (Nick,
  2026-12-12: the game a few versions of Shuyi Crew back, the engine
  others, Shuyi Crew at its head), so a reader asks for the version it
  understands: `--json --schema v<N>` answers in version `N` for every
  version whose schema file is in `tools/ticket-commands/`, and plain
  `--json` answers the newest. Each report type keeps a conversion from
  the newest version to each older one it still serves, tested against
  that version's schema file. A version is retired only by deleting its
  file, which `ticket-commands --check` treats as a break of its own,
  with its `Ticket commands:` line (`Ticket commands: conflicts v1
  retired`). `--schema` naming a version not served fails, naming the
  versions that are. With a break,
  the done ticket's `## Completion notes` carry a line starting
  `Ticket commands:` naming the command and what a reader changes:
  `Ticket commands: conflicts v2: verdict.reasons is a list of objects`.
  The line is read with `docs_rules::waived`'s reader of a done
  ticket's marks, from the ticket the PR moves to `tickets/done/`, and
  goes in the PR body too, as `Breaking:` lines do (the squash message is
  the PR body, so a tool reads it from the merged PR). `--check` fails a
  break without its line, and a version raised with no break. It runs in
  CI's `tickets` job, beside `docs-rules`, with its row in
  `tools/ci-jobs.ron`.
- **The docs page** `docs/ticket-commands.md`: each command, its
  arguments, its schema's path and version, the rule above, and how a
  tool reads the `Ticket commands:` lines of merged PRs (the PR body and
  the done ticket carry them, as `Breaking:` lines are). A row in the
  docs map (`docs/README.md`), and `AGENTS.md`'s *Sibling repositories*
  names the page where it lists the commands.

**Out (do not do):**
- Anything of Shuyi Crew's: its pin, its watcher, its ledger (crew#0006).
  Nothing here names Shuyi Crew in a gate, a workflow or a hook
  (`cargo xtask check-siblings`).
- A notice sent to another repository when a command breaks: a tool
  that reads these commands polls the engine's merged PRs itself.
- Changing what any command computes.
- The changelog: `Ticket commands:` lines are for tools, not games, and
  `cargo xtask changelog` doesn't read them.

**Estimated size:** about 1,200 lines (code 550, tests 450, docs 200).

**Split:** past 1,000 lines, split off the old versions answerable
(`--schema`, the conversions and their retirement) into a new ticket.

## Implementation steps

1. `tickets ready --json`, its report type beside its text form.
2. `#[derive(schemars::JsonSchema)]` on the four report types, the
   `schema` field, and `cargo xtask ticket-commands --write` writing
   `tools/ticket-commands/*.v1.schema.json`; the test that they match.
3. `next-id`'s output test.
4. `ticket-commands --check`: the schema diff against the base, the
   `Ticket commands:` line read from the done ticket's notes (the reader
   `docs-rules` uses for its marks), wired into CI's `tickets` job.
5. An ADR (`cargo xtask next-id adr`, the `write-adr` skill) amending
   ADR-0210 §3: the ticket commands' JSON is versioned, and its breaks
   carry a `Ticket commands:` line.
6. `docs/ticket-commands.md`, the docs map row, `AGENTS.md`'s line,
   `tickets/README.md`'s *Completion notes* list of marks, and the
   `work-ticket` skill's §5 and §6, where they list the notes' and the PR
   body's lines.

## Acceptance criteria

- [ ] `cargo xtask tickets ready --json` answers JSON whose `schema` is
      `shuyi-tickets/ready/v1`, and the text form is unchanged.
- [ ] Each of `footprint`, `conflicts`, `doubt` and `ready` has its
      `v1` schema in `tools/ticket-commands/`, and its `--json` answer
      validates against it (a test per command).
- [ ] Removing a field from a report type fails the schema test, and,
      once the schema is rewritten, `ticket-commands --check` fails
      without a `Ticket commands:` line and passes with one and a `v2`
      file; adding an optional field passes with neither.
- [ ] With `v1` and `v2` files present, `--json --schema v1` answers in
      `v1` (it validates against `v1`'s file) and plain `--json` in
      `v2`; deleting `v1`'s file fails `--check` without a `Ticket
      commands:` line, and `--schema v1` then fails naming `v2`.
- [ ] `next-id`'s stdout is one id a line (a test with `--count 3`).
- [ ] `docs/ticket-commands.md` lists the five commands and the rule,
      and an ADR amending ADR-0210 §3 records it.
- [ ] `cargo xtask check-siblings` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the schema diff (a property removed, renamed, retyped, made
  required, dropped from `required` (`conflicts` no longer writing
  `together` when false, its type unchanged), an `enum` value added:
  breaks; a `u16` field become `u32`, its `maximum` gone: breaks; a new
  optional property: not); the base read at the merge base, not at a
  `main` that moved; the `Ticket commands:` line read from notes.
- Integration: each command's `--json` against its schema file, on the
  repository's own tickets (none depends on a block's free numbers);
  `next-id`'s stdout for a ticket in block 37 with a count of 3,
  through `ids::run` on a `Repo` whose `root` is a temporary repository
  seeded with a few 37xx tickets and whose `open_prs` answers an empty
  list (the seam `ids.rs` already has), then `ids::print` into buffers,
  so neither this checkout's reservations, its open PRs nor a full
  block 37 can change the result.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
