---
id: "4730"
title: "A release can't be planned or tagged while a bug that an earlier release named is still open, unless Nick said so"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["2654"]
nick_input: none
completed: 2026-12-27
---

# 4730 — A release can't be planned or tagged while a bug that an earlier release named is still open

## Context

0.1.0's introduction (`site/content/news/intro/v0.1.0.md`, *A known bug in
online play*) named exactly one bug, 2654. When 0.1.1 was planned, its
release ticket (4727, on its own branch until the release is out) didn't
list 2654, though it was open. No check noticed. The draft of 0.1.1's
introduction (pull request 1162) repeated the warning, and Nick met it
there. In chat, 2026-12-27:

> "wait why, fix it"

> "this is so dumb, we named exactly one bug in 0.1.0 release and aren't
> gonna fix in 0.1.1?"

> "dont let that happen again"

2654 is on 4727's list now. This ticket is the guard for the class
(`AGENTS.md` rule 14): a bug that a release's public text names holds the
next release, from the moment its ticket is written.

**What exists, and why none of it caught this:**

- The ticket lint knows one release ticket, 2005, by its number
  (`RELEASE`, `crates/xtask/src/tickets/release.rs`), and that one is done.
- `cargo xtask check-publish --bump` (`changelog::bump::check`), which
  `release.yml`'s `plan` job runs on the tag, reads done tickets only.
- `cargo xtask changelog` drops an introduction's front matter
  (`strip_front_matter`) and reads nothing in it. Nothing ties the text to
  a ticket.
- The same bug was named in five more places that ship: the crate docs and
  the `README.md` of `crates/net` and `crates/server`, and
  `skills/shuyi-net/SKILL.md`. All five say "until the release that fixes
  this", and name no ticket.

**Why it waits for 2654:** that ticket takes those five warnings out. Done
first, this one would have to mark them, and 2654 would have to take the
marks out again.

## Nick input

None.

## Scope

**In:**

- **An introduction declares its bugs,** in its front matter:

  ```toml
  [extra]
  bugs = ["2654"]
  ```

  The ticket of each bug the text speaks of, fixed or not; `bugs = []` when
  there is none. The ticket lint fails an introduction without the key, an
  id that is in neither `tickets/` folder, and an empty list under a text
  with the word "bug" or "bugs" ("bug fix" and "bug fixes" don't count) or
  "known issue".
- **A shipped page declares its own.** The pages read: the root `README.md`,
  each `crates/*/README.md` and `crates/*/src/lib.rs`, and `skills/**/*.md`.
  One that names an open bug has a line `known-bug: NNNN` that a reader
  doesn't see: an HTML comment in Markdown, a plain `//` comment in Rust
  (rustdoc's text names no ticket, `docs/README.md` rule 4). The lint fails
  a page that says "release that fixes" or "release fixes" (any case, over
  a line's end too) with no such line, and a line whose ticket is done:
  take the warning out.
- **The plan.** An open ticket whose title starts `Release X.Y.Z` fails the
  ticket lint while its `blocked_by` misses an open ticket that is named by
  an introduction of a version below X.Y.Z, or by a shipped page. All
  earlier introductions count, not the last alone, so a release without an
  introduction doesn't hide a bug. The error names the bug, the file that
  names it, and both ways out: add it to `blocked_by`, or ask Nick.
- **The tag.** `check-publish --bump` refuses the workspace's version for
  the same reason, on the same function, minor releases included. An open
  bug is an error there whatever a release ticket lists. In a rehearsal it
  is a warning, as a break is. A version that is out already isn't checked.
- **Nick's word is the only exception.** A rule in `docs/decisions.md` ends
  with `**Ships without:** 2654 in 0.1.1.`, read as `Revised by:` is. It
  covers that bug in that version only, so the next release asks again. A
  rule that a later one revised doesn't count.
- **The introductions on `main`** get the key: `v0.1.0.md` names 2654.
  **Whichever of this and pull request 1162 merges second:** if `v0.1.1.md`
  is on `main`, add its key here. If not, push the key to that pull
  request's branch before this one merges (nothing reads it until then), so
  that `main` never turns red on it and 0.1.1 isn't held.
- **Docs,** a line or two each: `docs/releasing.md` (the title of a release
  ticket, the key, the check), the `write-post` skill (the key) and the
  `ask-nick` skill's *Recording the answer* (`Ships without:`), and
  `check-publish`'s text in `usage.txt`. The `security-release` skill's §5.1
  says that a patch for a hole meets this check too, and that Nick's go
  there can carry the exception.

**Out (do not do):**

- Holding 0.1.1. This is worked beside it and never joins 4727's
  `blocked_by`.
- Any bug that no public text names: what else a release holds is Nick's
  pick.
- Finding a bug described in other words with no key and no mark. The
  required key makes the writer of an introduction answer; a shipped page
  is caught only by the wording above.
- The rules for the first release's list (2005, done; 3913).
- A change to `release.yml`: its `plan` job runs `--bump` already.
- Text already on crates.io, docs.rs or a GitHub Release.

**Estimated size:** about 650 lines (code 280, tests 310, docs 60).

## Implementation steps

1. Write the failing test first: a scratch repository with 0.1.0's
   introduction and its key, 2654 in `tickets/open/`, and an open ticket
   "Release 0.1.1: …" whose `blocked_by` lacks 2654.
2. A new `crates/xtask/src/known_bugs.rs`, light (no `engine` feature, as
   `ticket-lint` and `check-publish` are):
   - `named(root) -> Result<Vec<Named>, Vec<String>>`, where `Named` has the
     ticket's id, the file, and the introduction's version (`None` for a
     shipped page). It reads the front matter with `toml`, CRLF and a BOM
     allowed, as `changelog::strip_front_matter` does;
   - `holding(named, open_ids, version, exceptions) -> Vec<&Named>`, which
     both checks call. Versions are compared as numbers: share `numbers` of
     `changelog/bump.rs`.
3. `decisions.rs`: `Rule` gains `ships_without: Vec<(String, String)>`, the
   ticket and the version, parsed in `push_rule` beside `marked`. A
   malformed one is a problem that `check-docs` reports. Cut it from the
   summary, as `Narrowed by:` is.
4. `tickets.rs`'s `run` calls the lint after `release::lint`: the
   declarations, then each open release ticket.
5. `changelog::bump::check` adds its errors, or a rehearsal's warnings,
   before the early return that lets a new minor through, and after the case
   of a version that is out.
6. The keys, then the docs. `cargo xtask check-context` holds the capped
   files.

## Acceptance criteria

- [x] Step 1's repository fails the ticket lint, with 2654, `v0.1.0.md` and
      4727's stand-in named in the error.
- [x] It passes when 2654 is in `blocked_by`; when 2654 is in
      `tickets/done/`; and with a rule that says `**Ships without:** 2654 in
      0.1.1.` The same rule doesn't let "Release 0.1.2" pass.
- [x] With a workspace at 0.1.1 after `v0.1.0` and 2654 open,
      `check-publish --bump` fails at the tag even when a release ticket
      lists 2654, and warns with `--rehearsal`. A workspace at 0.2.0 fails
      the same way, and one still at 0.1.0 doesn't.
- [x] A bug that `v0.1.0.md` names holds "Release 0.1.2" when `v0.1.1.md`
      is missing or doesn't name it.
- [x] 0.1.0's own text fails with no `bugs` key, and with `bugs = []`. A
      text that says only "bug fixes" passes with `bugs = []`.
- [x] The warning `crates/net/README.md` had at `v0.1.0`, used as a fixture,
      fails without its `known-bug:` line. With the line it holds a release
      ticket while 2654 is open, and fails as out of date once it is done.
- [x] The ticket lint passes on the repository.
- [ ] `main` stayed green over the merges of this and pull request 1162
      (not done: dropped, it can only be read after this merges; 1162 merged
      first, and the lint passes on a tree that holds its introduction).
- [x] The completion notes have a `Guard:` line naming the tests of the plan
      and of the tag (`AGENTS.md` rule 14).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and `xtask`'s clippy and tests pass locally.

## Tests required

- Unit (`known_bugs`): the key (missing, empty, an unknown id, CRLF), the
  words, the mark in Markdown and in Rust, a phrase split over two lines,
  and versions compared as numbers (0.1.10 is above 0.1.9).
- Unit (`decisions`): `Ships without:` read, malformed, and on a revised
  rule.
- Integration: the ticket lint on step 1's repository and its variants;
  `changelog/bump/tests.rs` for the tag, a rehearsal and a new minor; the
  ticket lint on the repository itself.

## Completion notes

The check is `crates/xtask/src/known_bugs.rs`: the ticket lint asks it for
the declarations and each open release ticket, and `check-publish --bump`
for the workspace's version. `**Ships without:**` is read in
`decisions.rs`. `v0.1.0.md` has its key; `v0.1.1.md` came to `main` with
its own (pull request 1162, merged first).

Differences from the plan:

- A `known-bug:` line that a reader would see (in rustdoc, or outside an
  HTML comment) fails the lint too, so that no mark is silently skipped.
- No edit to `docs/ROADMAP.md`: the ticket's row was there already.
- No ADR: the rules are this ticket's, and `docs/releasing.md` states them.

Guard: `the_plan_of_a_release_waits_for_a_bug_an_earlier_one_named` (the
plan) and `a_bug_an_earlier_release_named_holds_the_tag` (the tag)

Book: none, a repository tool that games never run.

Skills: none, no game-facing schema, template, format or problem code.

Coordinated: told 4727 (its new worker) the files before the first edit;
4727 also edits `docs/releasing.md` (other lines), and whichever merges
second resolves it.

Follow-ups: none
