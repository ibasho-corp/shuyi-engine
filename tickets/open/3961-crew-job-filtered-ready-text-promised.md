---
id: "3961"
title: "The `crew` CI job runs on a PR only when the ticket commands, the Crew profile or pin, or the job change, and `tickets ready`'s text answer, which Shuyi Crew's `items` reads, is a promised one"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3961 — The `crew` job runs when its inputs change, and Crew's `items` reads a promised answer

## Context

The retro of PRs #838–#941 (2026-12-14, its finding 8) found two
problems with CI's `crew` job (ticket 3772, #917):

**It runs on every PR, and it is slow.** `.github/workflows/ci.yml:2552-2599`
has no `if:`, and `ci-result` needs it (`ci.yml:2643`). On every PR and
every push, it does three things:
- it installs the pinned Shuyi Crew;
- it runs `items`, `footprint` and `conflicts`;
- it runs `plan --agents 4`, which reads the footprint of every ready
  ticket.

These are the numbers from `gh run view <id> --json jobs` over the runs
between 2026-12-13 22:43 and 2026-12-14 04:35 UTC:
- 110 `crew` jobs ran: 83 succeeded and 27 were cancelled;
- they held runners for 457 minutes;
- a job that succeeded took 5.1 minutes, on average.

In run 49212461762, the job's 5 min 8 s were spent like this: *Install
the pinned Shuyi Crew* 50 s, *Items, then footprint and conflicts* 7 s,
and *Plan what can run now* 3 min 48 s. In four runs the audit of
2026-12-22 read, the job took up to 6.5 minutes, up to 4.0 of them in
*Plan what can run now*.

What the job checks is that the pinned Shuyi Crew can still run the
engine's ticket commands on the engine's profile, `shuyi-crew.ron`. The
`tickets` job already does two related checks:
- it lints the tickets themselves;
- `cargo xtask ticket-commands --check` holds the JSON schemas
  (`docs/ticket-commands.md`, *What breaks one*).

A path filter on `tickets/**` would save nothing. Of the last 100
merged PRs (`gh pr list --state merged --limit 100 --json
number,files`, 2026-12-04 to 2026-12-14), 98 change a file under
`tickets/`, because each `[NNNN]` PR moves its ticket to `done/`.

The filter this ticket adds instead covers what the job runs or reads
the shape of. That is the ticket commands' code and data, the profile,
the pin, what builds them, and the job itself (the list is in *Scope*).
In those 100 PRs, more than a third change one of these: 38 by the same
`gh` query (33 without `main.rs`). Most of them change `ci.yml`.

On `main`, and on every event that is not a pull request, the job runs
as it does today.

**A docs-only push must not hide a red `crew` job.** Such a push reuses
the code jobs of the pull request's earlier run (ADR-0226), one that
failed too, and `changes.yml` then sets every output but `crates` to
false. The `reuse` job reads only the jobs in its `JOBS`, and `crew` isn't
one, because it reads `tickets/`. So a `crew` output that went false there
would turn a pull request green over a `crew` job that failed. `main`'s
run would show it only after the merge. The output keeps the pull
request's own value instead, as `crates` does. Rule 5 of
`check-workflows` (`crates/xtask/src/workflows/reuse.rs`) wouldn't notice
the mistake: it knows only the terms in `SKIPS_ON_REUSE`.

**Shuyi Crew reads the one answer the engine doesn't promise.** Line 9
of `shuyi-crew.ron` is `items: "cargo xtask-process tickets ready"`, which
is the text form. Here is how each side reads it:
- **Shuyi Crew's profile schema, version 1**, reads `items` as lines:
  each line's first word is the id, and an output whose only line is
  `items_none` means no item is ready. This is in Shuyi Crew's
  `docs/shuyi-crew-ron.md` at the pin, `92715055`:
  `gh api "repos/ibasho-corp/shuyi-crew/contents/docs/shuyi-crew-ron.md?ref=92715055081244bd90110a63fd83cf6d541f0b01"`.
  Shuyi Crew has no JSON form of `items`.
- **The engine's doc** says "Each command's text form, without
  `--json`, is for a person and promises nothing"
  (`docs/ticket-commands.md:28-29`). Its versioned answer, `ready.v1`
  (#896, ticket 3770), is JSON, and Shuyi Crew can't read it.
- **The code** already keeps the form Shuyi Crew reads.
  `crates/xtask/src/tickets/ready.rs:214-229` (`render`) prints one
  ready ticket a line, as `<id>  <milestone>  <title>`, and prints
  `No ticket is ready.` alone when none is. Its doc comment names
  Shuyi Crew's `items`. Two tests assert the empty line
  (`ready.rs:578`, `:658`).

So a change to the text form that a person wouldn't notice could break
Shuyi Crew. Only the `crew` job would catch it, and once this ticket
filters that job, it runs only when `ready.rs` changes.

The technical choice, settled here: the engine **promises** the text
form of `tickets ready`, as it already promises `next-id`'s text. There
are three reasons:
- it is the only form that Shuyi Crew's schema version 1 can read;
- the code already keeps it;
- nothing in Shuyi Crew waits on it. Shuyi Crew's `tickets/open` was
  read on 2026-12-14, and no ticket plans a JSON `items`.

For a JSON `items`, Shuyi Crew would need a profile schema version 2,
with an `items` that names a JSON command and where its ids are (for
example `.ready[].id` of `cargo xtask tickets ready --json`). If Shuyi
Crew ever ships that, the profile moves to it with a `Crew pin:` PR
(`docs/crew-pins.md`). That isn't this ticket's work, and nothing here
waits on it.

Amended 2026-12-22 (audit): the `crew` output keeps the pull request's own
value on a reused run, a check classes every new output, and the steps of
the removed sound give-up are gone.

## Nick input

None.

## Scope

**In:**
- **A `crew` output of the `changes` job**, classified by `ci_classify` in
  `scripts/ci-changes.sh` and declared in
  `.github/workflows/changes.yml`. It is `'true'`
  on every event that is not a pull request. On a pull request, it is
  `'true'` when the PR changes one of these paths:
  - `crates/xtask/src/tickets.rs`, `crates/xtask/src/tickets/*`,
    `crates/xtask/src/ticket_commands*`, `crates/xtask/src/crew.rs`,
    `crates/xtask/src/crew/*`, and what reads the commands' arguments and
    dispatches them: `crates/xtask/src/main.rs` (`tickets_command`,
    `tickets_ready`), `crates/xtask/src/usage.rs` and
    `crates/xtask/src/usage.txt`;
  - `tools/ticket-commands/*`, `tools/resources.ron`,
    `tools/vocabulary.ron`, `tools/moved-tickets.ron`,
    `tools/conflict-weights.ron`, `tools/conflict-precision.ron` (the
    data those commands read: `grep -rn 'tools/' crates/xtask/src/tickets*`);
  - `tools/crew/*` (the pin and its lock, since 4259),
    `shuyi-crew.ron`;
  - `deny.toml`, `.github/actions/cargo-deny/*`: the job also runs `cargo
    deny` on the pin's lock (4259), which no other pull request job does,
    and these with the pin are all it reads. A new advisory with none of
    them changed is `security.yml`'s to find, weekly;
  - `Cargo.lock`, `rust-toolchain.toml`, and `.cargo/config.toml`, which
    defines `cargo xtask-process`, the profile's commands;
  - `.github/workflows/ci.yml`, `.github/workflows/changes.yml`,
    `scripts/ci-changes.sh`.

  The script's header comment gets a paragraph saying what the output holds and
  why `tickets/**` isn't in it. Three reasons go in that paragraph:
  - 98 of 100 PRs change `tickets/`;
  - a ticket the engine's commands can't read fails the ticket lint;
  - `main` runs the job on every push.
- **On a reused run the output keeps the pull request's own value**, as
  `crates` does (*Context*). `changes.yml`'s header says so of both.
- **A guard over the class.** `check-workflows`' rule 5 gains
  `KEPT_ON_REUSE` (`crates` and `crew`). A job whose `if:` has a term
  `needs.changes.outputs.<name>=='true'`, spaces aside, in neither that
  list nor `SKIPS_ON_REUSE` fails, so each new output is classed. Other
  terms (`crates!='true'`, `reuse!=''`) are left alone.
- **The job reads it.** `crew` in `ci.yml` gets `needs: changes` and
  `if: needs.changes.outputs.crew == 'true'`. Its comment says when it
  runs. `ci-result` already passes a skipped job: it fails only on
  `failure` or `cancelled` (`ci.yml:2678`).
- **The local gate follows.** In `crates/xtask/src/gates.rs:732`, the
  `crew` gate's filter becomes `Filter::Output("crew")`. The test
  `every_ci_job_is_a_gate_with_its_filter` holds a gate's filter to its
  job's.
- **The promise.** `docs/ticket-commands.md` makes these changes:
  - a section `### tickets ready, as text`, written like *`next-id`*'s.
    It says that stdout holds one ready ticket a line, in the order of
    `--json`'s `position`, each line `<id>  <milestone>  <title>` with
    the id first; that it holds `No ticket is ready.` alone when none
    is; that the tickets waiting on unread siblings go to stderr; and
    that `--all`'s *Not ready:* part comes after a blank line, which
    Shuyi Crew's `items` stops at;
  - the table's last column for `tickets ready` names that section, as
    well as `ready.v1`;
  - the sentence at lines 28-29 then excepts `tickets ready`.

  `ready.rs`'s doc comment on `render` points to that section.
- **The guard** of the promise is a test in
  `crates/xtask/src/ticket_commands/tests.rs`. It reads `shuyi-crew.ron`
  with `ron` (already a dependency of xtask) into a struct of the two
  fields it needs, and asserts four things:
  - `items` is `cargo xtask-process tickets ready`;
  - `items_none` is `render` of an empty listing, trimmed;
  - each line `render` prints for a listing of two tickets starts with
    the ticket's id, then two spaces;
  - with `all`, the waiting tickets come after a blank line.

  A change to the text form, or to the profile, fails it on every PR,
  whether or not the `crew` job runs.

**Out (do not do):**
- Pointing the profile's `items` at `--json`. Shuyi Crew's schema
  version 1 can't read it (*Context*).
- Removing `ready.v1`, or changing any JSON answer or its schema.
- Changing what the job runs (`plan --agents 4` stays), or moving it
  into a workflow of its own.
- 3553's `eval` output in `changes.yml` is that ticket's work.
  Whichever of the two lands second merges `main` and keeps both.
- 3905's `concurrency`.

**Estimated size:** about 350 lines (code 80, tests 180, docs 90).

## Implementation steps

1. The classifier is `ci_classify` in `scripts/ci-changes.sh`: set
   `crew=false` after `macos=false`, add a `case` block for the paths of
   *Scope* beside `macos`'s, and name `crew` in the header comment and in
   `ci_touches_code`. Then `.github/workflows/changes.yml` declares the
   output (its `description`, `detect`'s outputs), sets it true where it
   sets `macos` true, prints it on the debug `echo` line that has
   `macos=`, and writes it to `GITHUB_OUTPUT`. The reuse branch (`if [ -n
   "$reuse" ]`) doesn't touch it, and the header's "every other output but
   `crates`" becomes "but `crates` and `crew`".
2. Edit `.github/workflows/ci.yml`'s `crew` job: add `needs: changes`
   and the `if:`, and update its comment (lines 2543-2551). Leave it out
   of the `reuse` job's `JOBS`. In `workflows/reuse.rs`, add
   `KEPT_ON_REUSE` and its check.
3. In `crates/xtask/src/gates.rs:732`, the `crew` gate gets
   `Filter::Output("crew")`. Add a `classify` case to `gates.rs`'s
   tests: on a pull request, `tickets/open/1234-a.md` alone gives
   `crew == false`; `crates/xtask/src/tickets/ready.rs` gives `true`;
   `shuyi-crew.ron` gives `true`.
4. Write `docs/ticket-commands.md`'s section and the comment in
   `ready.rs`.
5. Write the test of *Scope*'s guard.
6. Run `cargo xtask check-workflows`, `cargo xtask ci-jobs --check` and
   `cargo test -p xtask`.

## Acceptance criteria

- [ ] On this PR, the `detect` job's log shows `crew=true`, because the
      PR changes `changes.yml`.
- [ ] A `classify` test over a PR that changes only
      `tickets/open/1234-a.md` gives `crew == false`, and one over
      `shuyi-crew.ron` gives `crew == true`.
- [ ] `ci.yml`'s `crew` job has `if: needs.changes.outputs.crew ==
      'true'`, and `every_ci_job_is_a_gate_with_its_filter` passes with
      the gate's `Filter::Output("crew")`.
- [ ] Guard: a fixture workflow with a job gated on an output in neither
      `SKIPS_ON_REUSE` nor `KEPT_ON_REUSE` fails `check-workflows`, one
      gated on `crew` passes unlisted in `JOBS`, and the repository's
      `ci.yml` passes.
- [ ] `changes.yml`'s reuse branch doesn't set `crew`.
- [ ] `docs/ticket-commands.md` promises `tickets ready`'s text form in
      its own section, and no longer says that every text form promises
      nothing.
- [ ] The new test fails when `render`'s empty line changes, when the
      profile's `items_none` changes alone, and when a line stops
      starting with the id. Check each by hand and write it in the
      notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`gates.rs`): `classify` of the three paths in step 3, and the
  existing test of each job's filter.
- Unit (`workflows/reuse.rs`): the classed and the unclassed output.
- Unit (`ticket_commands/tests.rs`): the profile against `render`, as
  *Scope* says.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
