---
id: "3770"
title: "The ticket commands other tools read answer in versioned JSON with a schema each, and a PR that breaks one says so on a Ticket commands line"
type: infra
milestone: "Engine: studio"
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-12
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
- **Each engine commit answers one version.** The engine pins the Shuyi
  Crew that reads these commands (3772), and CI runs the two together,
  so no reader ever needs an older version than the engine's own: a PR
  that breaks a command moves the pin, in the same PR, to a Shuyi Crew
  commit that reads the new version (Nick, 2026-12-12: "it will just
  speak the schema it knows on that commit or release tag"). The old
  file stays only as the record of what the version was. With a break,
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

**Estimated size:** about 1,000 lines (code 450, tests 350, docs 200).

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

- [x] `cargo xtask tickets ready --json` answers JSON whose `schema` is
      `shuyi-tickets/ready/v1`, and the text form is unchanged.
- [x] Each of `footprint`, `conflicts`, `doubt` and `ready` has its
      `v1` schema in `tools/ticket-commands/`, and its `--json` answer
      validates against it (a test per command).
- [x] Removing a field from a report type fails the schema test, and,
      once the schema is rewritten, `ticket-commands --check` fails
      without a `Ticket commands:` line and passes with one and a `v2`
      file; adding an optional field passes with neither.
- [x] `next-id`'s stdout is one id a line (a test with `--count 3`).
- [x] `docs/ticket-commands.md` lists the five commands and the rule,
      and an ADR amending ADR-0210 §3 records it.
- [x] `cargo xtask check-siblings` passes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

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

What was done:

- `tickets ready --json`, from an owned `ready::Report` beside the
  text form (which is unchanged): `ready` (`id`, `title`, `position`,
  `rank`, `roadmap_row`), `unread` when the game couldn't be read, and,
  with `--all`, `waiting` (`id`, `title`, `waits_for`, `reason`).
- `ticket_commands::Answer` puts `"schema": "shuyi-tickets/<command>/v<N>"`
  first in each `--json` answer of `ready`, `footprint`, `conflicts`
  and `doubt`; each report type's version is its
  `ticket_commands::Report::VERSION`, all four in one file.
- `tools/ticket-commands/<command>.v1.schema.json`, generated by
  `cargo xtask ticket-commands --write` with `schemars` (serialize-side
  settings, so a field always written is `required`); a test fails when
  a file differs, naming `--write`, and a test per command reads the
  repository's own tickets through the command and holds the answer to
  its file.
- `cargo xtask ticket-commands --check`, a step of CI's `tickets` job:
  the files against the types, then each command's highest schema
  against the highest at the merge base, the `Ticket commands:` line
  read with `tickets::notes_lines` (the reader `docs_rules::waived`
  uses), strict with `--pr-branch`.
- `ids::print`, `next-id`'s one printer, and its tests (block 37,
  `--count 3`, through `ids::run` on a temporary repository with no open
  PRs).
- ADR-0211, amending ADR-0210 §3; `docs/ticket-commands.md`, its row in
  the docs map, `AGENTS.md`'s *Sibling repositories*, `tickets/README.md`
  and the `work-ticket` skill's §5 and §6.

Deviations:

- The `schema` field is the first field of a wrapper, `Answer<T>`, with
  the report flattened after it, not a field declared in each report
  type: `Footprint` is also built for each open PR in `conflicts` and by
  its tests, and the JSON is the same (ADR-0211, *Alternatives*).
- `doubt --json` was a bare array; it is now `{"schema": …, "doubts":
  [...]}`, as an array can't carry the tag. Its reader, crew#0002,
  adapts when it next moves to this engine.
- The schema diff is `contract::compat`'s walk with a third side,
  `Side::Validated`, rather than a second walk: the contract's answer
  side lets an answer gain enum values and variants, which a validating
  reader refuses. The `schema` property is left out of the diff, as its
  `const` names the version.
- `tools/ci-jobs.ron` lists jobs, not steps: the check is a step of the
  `tickets` job, whose row is there already, so no row changed. On a
  push (no PR), the step runs `--check --base HEAD`: the files against
  the types alone. `pr_title_rerun`'s count of the title's reads in
  `ci.yml` goes from 4 to 5 (the new step records its read).
- `roadmap_row` is the 1-based line of the first `docs/ROADMAP.md` row
  naming the ticket, the place `ready` orders by.
- `docs_rules`'s `git`, `base_of` and `ticket_text` are now
  `pub(crate)`, for `ticket-commands --check`.
- `footprint::read_repo` skips a tracked crate manifest the working tree
  deleted, as `doubt`'s reader already did: CI's `sound-give-up` job
  deletes crates without committing, and the new tests run
  `footprint`, `conflicts` and `doubt` there. Before, all three failed
  in such a checkout. The two readers of `crates/*/Cargo.toml` in these
  commands now agree. Each skipped manifest is a warning, and `conflict-report`,
  which writes what it learns, refuses such a checkout as it did before
  (found in review).
- `contract::compat`'s walk keyed its memo of compared references on
  the reference's name paired with `""` for an inline node, so two
  inline nodes paired with one reference were compared once (found in
  review). It now keys on the resolved nodes themselves; the contract's
  check gains the fix too.

Size: 1,888 counted lines, the schema check, its tests and the docs
could not land apart from the versioned answers they hold, and all of it
was finished and tested before the size was measured; the estimate's
1,000 missed the 16 tests the check needs.

Breaking: none: `xtask` is no public crate, and the game reads none of
these commands (`gh search code --repo ibasho-corp/visions-of-shuyi`
for `tickets doubt` and `next-id`: only its own `next-id`).

Ticket commands: none: each command's first version, v1; there was no
earlier schema to break.

Book: none, the book teaches making games, and these commands are the
engine repository's own tooling.

Skills: none, the skill pack (`skills/`) is for games; these commands
are `xtask`'s, documented in `docs/ticket-commands.md` and the
`work-ticket` skill.

Coordinated: no peers (`tickets peers` listed no session working this
repository's open tickets)

Follow-ups: none
