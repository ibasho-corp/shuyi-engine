---
id: "3515"
title: A monthly sweep flags tickets the code has moved under, and parked tickets keep a short shape
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3515 — A monthly sweep flags tickets the code has moved under, and parked tickets keep a short shape

## Context

The backlog is as heavy as the product, and much of it is plans for work
that may not start for months. Counted by the audit of 2026-12-22 over
`tickets/open/`:

- 971 open tickets, 967 of them with an `## Implementation steps`
  section;
- 78 have a `Parked:` title (214 did on 2026-11-23, before Nick unparked
  most of them on 2026-11-28);
- 104 more are `todo` with a parked ticket somewhere below them through
  `blocked_by`: 68 in 3D, 19 in real-time strategy, 11 in visual novels
  and mysteries, 6 others. They wait as long as the parked ones, and
  nothing says so. 53 of them still carry an **Unparked** note, such as
  3104's "3D moves to tier 2", though 3D stays parked
  (`D-2026-12-21.4`) and new genre work waits (`D-2026-12-16.3`).

Detailed steps that are out of date are worse than none: they read as
settled, and the session that picks the ticket up trusts them.

Ticket 2584 (done) made the `work-ticket` and `write-ticket` skills
check a ticket against the code when it is picked up. That is judgement
at pick-up time. Nothing checks a ticket while it waits, and the lint
knows nothing of how old a ticket's claims are.

A ticket's last commit doesn't say when its claims were checked: 4246
(done) rewrote the `model` line of 951 open tickets in one commit on
2026-12-21, so by that date nothing that vanished before it would show.

This ticket does three things, the first two first:

1. a ticket can say which commit its claims were checked against
   (`verified_against`);
2. a monthly workflow lists the open tickets that name something the
   code no longer has, in one issue, as `dependabot-waiting.yml` lists
   waiting Dependabot PRs;
3. a parked ticket keeps its Context, Scope and Acceptance criteria, and
   its steps are written when it is unparked.

Source: the engine blind-spot audit of 2026-11-23 (proposal 87).

Amended 2026-12-22 (audit): the sweep lands first and the short shape
splits off; a bulk edit no longer resets a ticket's baseline, staleness
is what vanished and never a count of commits, and tickets behind a
parked one are listed with the parked.

## Nick input

None.

## Scope

**In:**
- An optional `verified_against` frontmatter key: a commit id, 7 to 40
  lowercase hex characters. The lint checks the form only. None is
  required to add it.
- `cargo xtask stale-tickets`: a read-only report over `tickets/open/`.
  It never fails a build.
- `.github/workflows/stale-tickets.yml`: monthly, one issue labelled
  `stale-tickets`, rewritten each run and closed when the list is empty.
- **Dormant**: a ticket with a `Parked:` title, or one with a parked
  ticket in its `blocked_by`, directly or through other open tickets.
  One function works it out from the graph, not from the title alone.
- The outdated **Unparked** note of a dormant ticket is replaced by one
  line naming the parked ticket it is behind (53 on 2026-12-22). No
  `Parked:` prefix: the graph holds them already, and unparking the root
  frees them with no edit.
- **The short shape** (*Split* below) of a `Parked:` ticket: no `##
  Implementation steps` and no `## Tests required`. The ticket lint fails
  either heading in one. The `Parked:` note, Context, Nick input, Scope,
  Acceptance criteria and Completion notes stay. Each parked ticket open
  when it lands is compressed to it (78 on 2026-12-22), with a pointer to
  the old steps in git.
- The skills and `tickets/README.md` say when to set `verified_against`
  and that steps are written at unpark.

**Out (do not do):**
- Closing or merging groups of parked tickets (GBA and DS, 3D, consoles)
  into one tracking note. Which parked work to keep is Nick's call, and
  this ticket asks nothing of him.
- Making the lint fail a stale ticket. Code moving under a ticket is not
  a fault of the PR that moves it, so a gate on it would fail unrelated
  PRs. The sweep reports; a person or agent re-checks.
- Taking the steps out of a ticket without a `Parked:` title, a dormant
  one too: it has no unpark of its own at which someone would write them.
- A threshold of commits, on a named file or on `main`. At this
  repository's merge rate 150 commits pass within weeks, so it would list
  most of the backlog, which nobody can act on.
- The roadmap's status cells, the `rank` frontmatter field and
  `cargo xtask tickets ready`: 3514 (done).
- Editing `docs/ROADMAP.md` or `docs/decisions.md`.

**Estimated size:** about 1,150 lines (code 500, tests 430, docs and
skills 220). The rewrite of the tickets is left out of the count:
`cargo xtask pr-size` skips tickets.

**Split:** past 850 lines, so first: split off steps 6 and 7 (the short
shape's lint and the compression) into a new ticket, and land the key,
the sweep and the notes here.

## Implementation steps

1. **The `verified_against` key.** In `crates/xtask/src/tickets.rs`,
   read it in `read_fields` with `scalar_string`. When present and not
   empty, it must match `^[0-9a-f]{7,40}$`; otherwise an error names the
   value. Don't look the commit up: CI checks out shallow clones.
2. **`cargo xtask stale-tickets`.** A new module
   `crates/xtask/src/tickets/stale.rs`, dispatched from `main.rs`. It
   reads history once, with one `git log --first-parent -m --name-status
   --format=%H`, into a map from each path to the commits that added,
   deleted and renamed it, and judges every ticket from that map: no git
   process per path. For each open ticket:
   - **Baseline:** its `verified_against`; without one, the newest commit
     that changed the ticket's file and touched at most 20 files under
     `tickets/open/`; without such a commit (a ticket filed and since
     edited only in bulk), the commit that added the file. The report
     says which of the three.
   - **Named paths:** every token in the body that looks like a repo
     path: it starts with `crates/`, `docs/`, `tools/`, `scripts/`,
     `templates/`, `examples/`, `skills/`, `site/`, `.github/` or
     `.claude/`, and ends in a file extension. Strip backticks, a line
     number (`:35`) and trailing punctuation. Leave out globs (`*`) and
     paths in a `## Completion notes` section.
   - **Stale:** a named path that existed at the baseline and doesn't
     now. A renamed one prints its new path. A path that didn't exist at
     the baseline is a file the ticket plans to make, and isn't counted.

   A `verified_against` that isn't in the clone is a line of its own:
   "verified_against `<id>` is not in this clone".

   The output is Markdown on stdout. First the stale tickets that could
   be picked up soon: ready, or with one open blocker left; most vanished
   first, at most 30, then "and N more". Then one line with the count of
   the other stale ones and of the stale dormant ones, which are checked
   when they are released, not monthly. One line per ticket: its id and
   title in backticks, its baseline, and the vanished paths (at most
   five, then "and N more"). Nothing stale prints nothing and exits 0.
   `--json` prints every stale ticket, the dormant marked, for the
   workflow and later tools.
3. **Dormant.** `fn dormant_behind(ticket, open) -> Option<&str>` in
   `crates/xtask/src/tickets/release.rs`, beside `waits_for`: the id of
   the nearest parked ticket, breadth first over `blockers`, a cycle
   ending it.
4. **The outdated notes.** With a script in a scratch file, replace each
   `> **Unparked** …` note of a dormant ticket without a `Parked:` title
   by `> **Behind a parked ticket:** NNNN.` Leave the notes of tickets
   that aren't dormant. Run it with `\n` line endings.
5. **The workflow, the docs and the skills.**
   `.github/workflows/stale-tickets.yml`, on `schedule` (`0 7 1 * *`, the
   1st of each month) and `workflow_dispatch`:
   - `permissions: contents: read` at the top; the job adds `issues:
     write`, and has a `timeout-minutes`;
   - check out with `fetch-depth: 0` and `persist-credentials: false`,
     pinned as the other workflows pin `actions/checkout`;
   - install the pinned Rust the way `ci.yml` does, then run `cargo
     xtask stale-tickets > list.md`;
   - write, edit or close the one issue labelled `stale-tickets`, with
     the steps of `dependabot-waiting.yml` (`gh label create --force`,
     `gh issue edit` or `gh issue create`, `gh issue close` with the
     run's URL when the list is empty). **Either order with 4707:** if
     4707 is done, write, edit and close the issue through
     `scripts/keep-issue.sh`; if not, write the steps here, as said
     (4707 leaves the planned tickets' workflows alone). The body ends:
     "Re-check each
     against the code with the `write-ticket` skill's *Check the claims
     against the code*, and move its `verified_against`, in a
     ticket-only PR. This issue is rewritten monthly by
     `.github/workflows/stale-tickets.yml`."
   - Run zizmor on it as CI does; a finding that is wrong here goes in
     `.github/zizmor.yml` with why.

   `tickets/README.md`'s *Frontmatter* block and `tickets/TEMPLATE.md`
   get `verified_against:`. `.claude/skills/write-ticket/SKILL.md`: set it
   to `git rev-parse --short origin/main` when the claims are checked.
   `.claude/skills/work-ticket/SKILL.md`: a ticket re-checked against the
   code gets it moved. Add the workflow and the command where the docs map
   puts them. Run `pwsh -File scripts/sync-agent-skills.ps1`, then
   `-Check`, and `cargo xtask check-context` (the three texts have byte
   caps).
6. **(The short shape's lint.)** Extend `check_parked`
   (`crates/xtask/src/tickets.rs`), which checks `status: blocked` and
   the `> **Parked**` note, to push an error for a line `##
   Implementation steps` or `## Tests required`: "a `Parked:` ticket keeps
   Context, Scope and Acceptance criteria only; its steps are written when
   it is unparked (`tickets/README.md`, *Parked tickets*)". Done tickets
   are not checked.
7. **(The compression.)** In the same PR, rewrite every open `Parked:`
   ticket with a script in a scratch file, `\n` line endings, run once:
   - remove its `## Implementation steps` and `## Tests required`
     sections, each up to the next `## ` heading;
   - put one line right before `## Acceptance criteria`:
     `**Steps as first written:** \`git show <commit>:<path>\`` (the
     merge commit on `main` before this PR, and the ticket's path then);
   - fix each acceptance line that names a step ("as in step 4"), found
     with `grep -n -i 'step [0-9]'`, so it stands on its own.

   Count the bytes before and after for the completion notes (the two
   sections were 84,503 bytes in the 78 on 2026-12-22). `tickets/README.md`'s
   *Parked tickets* gives the short shape and why, and says that the
   session that unparks a ticket writes its steps and tests after checking
   the code; `write-ticket` writes a parked ticket in the short shape.

## Acceptance criteria

- [ ] `verified_against: 74736aa` passes the lint; `verified_against:
      main`, `verified_against: 74736A` and a 41-character id fail it,
      naming the value; no key, or an empty one, passes.
- [ ] `cargo xtask stale-tickets` in a test repository: a ticket naming
      a file that existed at its baseline and was deleted after is listed
      with that path as vanished, one naming a renamed file with its new
      path. A ticket naming a file that never existed is not listed, nor
      one whose named file only changed.
- [ ] **A bulk edit hides nothing:** a ticket naming a file deleted after
      it was written, then a commit that edits the `model` line of 30 open
      tickets, is still listed. So is one that was filed in a commit of 30
      tickets.
- [ ] A ticket whose `verified_against` is newer than its file's last
      change uses `verified_against` as its baseline, and the report
      says so. One not in the clone is reported on its own line, and the
      command still exits 0.
- [ ] A dormant stale ticket is counted, not listed, and is in `--json`,
      marked. With 31 stale ready tickets the list holds 30 and says one
      more.
- [ ] Nothing stale prints nothing. Running the command twice prints the
      same thing.
- [ ] No dormant ticket has an **Unparked** note.
- [ ] The completion notes give the first run's counts on `main`'s
      tickets, and ten listed rows checked by hand to name something
      really gone.
- [ ] The workflow passes zizmor and `actionlint` as CI runs them, and
      its first run after the merge writes, or closes, the
      `stale-tickets` issue.
- [ ] `tickets/README.md`, `tickets/TEMPLATE.md`, the `write-ticket` and
      `work-ticket` skills say what steps 5 and 7 say, and
      `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] (The short shape.) `cargo xtask ticket-lint` fails an open
      `Parked:` ticket with either heading, with the error of step 6. A
      done ticket, and an open one not titled `Parked:`, pass with both.
- [ ] (The short shape.) No open `Parked:` ticket has either heading,
      and each has the **Steps as first written** line, whose commit and
      path print the old ticket. The notes give the bytes before and
      after.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`tickets.rs`): each `verified_against` case; the two headings in
  a parked open ticket, a done one and an unparked one.
- Unit (`release.rs`): dormant by title, by a blocker, by a blocker's
  blocker, and in a cycle.
- Unit (`stale.rs`): the path finder over a body with backticked paths,
  a line number, trailing punctuation, globs, a path in `## Completion
  notes` and a word like `docs/` alone; the three baselines.
- Integration: a temporary git repository built in the test (`git init`,
  commits that add, rename and delete files, a bulk edit, a ticket with
  and without `verified_against`), with `stale-tickets` run over it, as
  the other xtask commands' git tests do. Snapshot the Markdown and the
  JSON.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
