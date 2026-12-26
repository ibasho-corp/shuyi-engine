---
id: "3564"
title: "next-id reserves each ticket id or ADR number it gives with a git ref no other session can take, and the ticket lint fails a new one that isn't reserved"
type: infra
milestone: MVP
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-01
---

# 3564 — next-id reserves the number it gives

## Context

`cargo xtask next-id` (2052, `crates/xtask/src/ids.rs`) finds a number
neither `origin/main`, this checkout nor an open PR has taken. It reserves
nothing: two sessions that ask before either opens a PR get the same
number. The study of 2026-11-28 counted 69 renumber commits in all of the
history (21 of them ADR renumbers), and 10, 8 and 6 on 2026-11-26, 27 and
28, more than before 2052 landed, as more sessions ran at once. The
`work-ticket` skill's renumber step after each merge of `main` exists
because of this.

**From 3592 (done):** 2164 and 2503 both merged an ADR-0183 on
2026-12-01. Both PRs had renumbered from 0182 a minute apart, each
running `next-id adr` while the other's push still showed 0182, and the
later PR merged on a CI run older than the other's merge. Since 3565 the
ADR index's table no longer conflicts, so nothing makes a PR that adds
an ADR merge `main` again before it lands, and `main` requires no
up-to-date branch (decision of 2026-11-28). The reservation this ticket
builds is the guard 3592 left for ADR numbers: with it, those two
renumbers could not have taken one number.

A git ref is an atomic lock: `git push --force-with-lease=<ref>: origin
<sha>:<ref>` (an empty expected value) fails when the ref already exists.
So a number is reserved by pushing `refs/shuyi/ids/<kind>/<n>`.

**Contract and pack versions are not in this ticket, on purpose.** The
contract gate (`crates/xtask/src/contract.rs`, ADR-0150) requires
`VERSION` to be exactly the base's plus one when the schemas break, and
unchanged otherwise. A version reserved ahead (64 while `main` is 62)
fails it, and whether an item breaks the contract is not known when it
starts. The pack version is a sequence of the same kind. Versions are
assigned when an item lands (3704). Until then the `versions.json`
race (8 of 8 concurrent pairs that touched it conflicted) stays, fixed by
hand as today.

**Reserving is the default, and a lint holds it** (Nick, 2026-12-01).
An opt-in flag leaves the race open for every session that forgets
it, and a session's follow-ups are the numbers it takes in a hurry.
So `next-id` reserves unless asked not to, takes several numbers in
one call (a ticket's follow-ups, written together), and the ticket
lint fails a PR that adds a ticket or an ADR whose number is neither
on its base nor reserved. That lint is the guard: a session that
picks a number by hand, or an older checkout's `next-id`, fails on
its first push instead of on `main` (`AGENTS.md` rule 14).

**Placeholders assigned at merge were weighed and not taken.** A
session would write `new-3592-a` and a bot on `main` would swap in a
number after the merge, as the ADR index's bot (3565) writes the
table. It wastes no number on abandoned work, but the number is
unknown until the merge, so every copy of a placeholder must be
rewritten afterwards: the PR body (the squash message, on `main` for
good), branches that merged `main` while a placeholder was on it, a
game ticket that names `engine#NNNN` before the engine's PR merges,
and a stacked follow-up PR's `[NNNN]` title. A reserved number is
final when it is written, so nothing is rewritten and no bot needs
`main`.

This is the north star's first piece (`docs/ROADMAP.md`, *The north
star*): ids are reserved when work starts.

## Nick input

None.

## Scope

**In:**
- Reserving by default, on both kinds: after choosing the number, push
  `refs/shuyi/ids/<kind>/<n>` (`ticket/3552`, `adr/0170`) with the empty
  lease, at a commit made for this reservation (`git commit-tree` of the
  empty tree, no parent, its message naming the ref, the owner as
  `<owner>/<repo>:<branch>` (the head repository and branch of the PR
  to come; `origin`'s repository by default) and a random nonce), never
  `HEAD` itself: two sessions at one `HEAD` would both see
  the push as up to date. `--porcelain` output that reports the ref up
  to date counts as lost (ADR-0187 §1). A lost race takes the next
  number and tries again, at most five times. `--dry-run` prints the
  number and reserves nothing.
- **A won ref is checked again.** Pruning (below) deletes the ref of a
  number once it is on `main`, so a run that read `main` before that
  merge can create the ref anew. After creating it, the run lists the
  open PRs' files again, then fetches `origin/main` again, in that
  order: a PR that merges between the two reads is still open at the
  first or already on `main` at the second, so it is seen. When the
  number is on `main` or in an open PR other than the owner's own (the
  PR whose head is the reservation's owner), the run deletes its own ref (`delete`, leased on its commit) and
  counts the try as lost.
- `--count <n>` (1 to 9, default 1): `n` numbers, one per line, each
  reserved as above, in increasing order. A ticket's follow-ups are
  taken in one call. A refused push after some succeeded prints the
  reserved ones, then the warning.
- `next-id reserve ticket <id>` and `next-id reserve adr <n>`: reserve
  one given number for the current branch, or fail naming who holds it
  (on `main`, another open PR's file, or a ref naming another owner).
  The owner's own PR (the current branch's, or the one `--for` names),
  and this checkout's files, don't count as holders, in this check and
  in the re-check after the ref is won; `main` always does. A PR open
  when this lands reserves the number it already uses. It is also how
  a number chosen by hand passes the lint below.
  `--for <owner>/<repo>:<branch>` reserves for another PR's head, as a
  maintainer does for a fork's PR, which can't push the ref itself.
- Both kinds read the reserved refs (`git ls-remote origin
  'refs/shuyi/ids/*'`) as taken, `--dry-run` included.
- **The guard:** `cargo xtask ticket-lint --base <rev>` (CI's `tickets`
  job passes `--base HEAD^1`) fails each file the PR adds under
  `tickets/open/`, `tickets/done/` or `docs/adr/` whose number is not on
  the base and has no ref `refs/shuyi/ids/<kind>/<n>` owned by the PR:
  the ref's commit message (fetched with `git fetch origin <ref>`) must
  name the PR's head repository and branch (`--pr-head-repo`, new, from
  `github.event.pull_request.head.repo.full_name`, beside
  `--pr-branch`): two forks' PRs can share a branch name. A ref naming
  another owner fails the file, naming that owner: the number is
  another PR's. A missing ref fails it with the `next-id reserve`
  command that fixes it. So numbers are reserved from the branch that
  opens the PR. A file renamed within the PR (`git diff
  --find-renames`) is checked by its new number. With `--base`, refs
  that can't be read (`ls-remote` or the fetch failing) fail the files
  they would have cleared, so no new number merges unchecked; a re-run
  of the job retries. Without `--base` (the local `gates --fast`), it
  warns instead.
- Pruning: each reserving run deletes the reserved refs of its kind whose
  number is on `origin/main` (a ticket file or an ADR file with it).
  A reserved number never used stays reserved; numbers are never reused
  anyway (`tickets/README.md`).
- A push refused for any reason but a lost race (no rights, offline)
  prints the number with the warning `not reserved: <reason>` and exits 0,
  as `next-id` does today when `gh` fails. The guard then fails the PR
  until `next-id reserve` succeeds from a session that can push.
- A small `crates/cli/src/refs.rs` (`shuyi_cli::refs`, as
  `shuyi_cli::worktrees` is shared; `xtask` already depends on
  `shuyi-cli`): `reserved(root, prefix)`, `create(root, ref) ->
  Result<Created, NotCreated>` (a commit of the empty tree with no
  parent, its message naming the ref, the branch and a nonce: no file is
  published; ADR-0187 §1), where `NotCreated` is `Lost` (the ref exists:
  retry) or `Refused(String)` (no rights, offline: the reason, which the
  caller prints as `not reserved: <reason>` and never retries), and
  `delete(root, ref, own)` (a lease on its own commit), which 3572 and
  3703 reuse.
- Docs: the `write-ticket` skill's step 2 and the `work-ticket` skill's
  ADR step say `next-id` reserves, and that a ticket's follow-ups take
  their numbers with one `--count` call; the `work-ticket` skill's
  renumber step after a merge of `main` keeps only contract and pack
  versions; `tickets/README.md`'s *Numbering* names the guard.

**Out (do not do):**
- Contract and pack versions: assigned at landing, 3704 (ADR-0150).
- Claims on tickets: 3572.
- One file per `versions.json` entry: it removes the textual conflict but
  not the sequence one; 3704 decides with the queue in hand.
- Any change a game sees: `next-id` is the engine repository's tool.
- Placeholders swapped for numbers by a bot after the merge: weighed
  in the Context and not taken.

**Estimated size:** about 1,150 lines (code 400, tests 600, docs 150).

**Split:** past 1,000 lines, split off the guard (the ticket lint's
check and `next-id reserve`, steps 5 and 6) into a new ticket.

## Implementation steps

1. Push one test ref to `origin` by hand and delete it, to check that no
   ruleset refuses `refs/shuyi/*`. Write what happened in the completion
   notes; if refused, stop and write a ticket for a fallback (a GitHub
   issue counter) instead.
2. `crates/cli/src/refs.rs` as **In** says, running `git` with
   `Command`, as `ids.rs` runs `gh`.
3. `ids.rs`: `parse` reads `--dry-run` and `--count <n>`; `run` reads
   the reserved refs into the taken set; `reserve` creates each ref,
   retrying on `Lost`, and prunes.
4. `crates/xtask/src/main.rs`: the usage text names the flags and the
   `reserve` form.
5. `ids.rs`: `next-id reserve <kind> <n> [--for <owner>/<repo>:<branch>]`,
   through `refs::create`, with the holder named on a refusal.
6. The guard in `crates/xtask/src/tickets.rs` (beside the duplicate-id
   check), on the paths the PR adds against `--base`: tickets and ADRs,
   errors with `--base` (unreadable refs included), warnings without
   it. `main.rs` reads `--pr-head-repo`, and `.github/workflows/ci.yml`'s
   `tickets` job passes it from
   `github.event.pull_request.head.repo.full_name` through `env`.
7. The two skills and `tickets/README.md`, then
   `pwsh -File scripts/sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [x] Two `next-id ticket 35` runs against one remote get two different
      numbers, and both refs exist.
- [x] Two `next-id adr` runs get two different numbers.
- [x] `next-id ticket 35 --count 3` prints three increasing numbers and
      leaves three refs; a second such run gets three others.
- [x] A number reserved by a ref is skipped by a later `--dry-run`, which
      creates no ref.
- [x] A lost race retries with the next number; a sixth loss fails with a
      message naming the refs.
- [x] A push refused for lack of rights prints the number and `not
      reserved: <reason>`, exit 0, with no retry (`NotCreated::Refused`).
- [x] A run that wins a ref for a number `main` took after the run read
      it (its ref pruned meanwhile) deletes that ref and takes the next
      number.
- [x] A reserved ref whose number is on `origin/main` is deleted by the
      next reserving run of its kind.
- [x] `next-id --dry-run` with no reserved refs prints what `next-id`
      prints today (a test on a fixed tree).
- [x] `next-id reserve ticket <id>` reserves a free id, and one only the
      current branch's own PR uses; it refuses one on `main`, in another
      open PR or reserved for another branch, naming which.
- [x] `ticket-lint --base <rev>` fails a PR that adds a ticket and one
      that adds an ADR with an unreserved number, naming the `next-id
      reserve` command, and passes both once a ref naming the PR's branch
      exists; a ref naming another branch fails the file, naming that
      branch; a ticket already on the base, moved from `open/` to
      `done/`, passes with no ref.
- [x] With `--base` and `ls-remote` failing, the same files fail; without
      `--base`, they give warnings, not errors.
- [x] A ref naming the PR's branch in another repository fails the file
      (`--pr-head-repo`); `next-id reserve --for` writes the owner given,
      and reserves a number only that owner's open PR uses, keeping the
      ref through the re-check.
- [x] `next-id reserve` of a number only the current branch's own PR
      uses keeps its ref through the re-check.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`ids.rs`): parsing the flags and the `reserve` form; the taken
  set with reserved numbers; `--count` past a block's end fails as a
  full block does today.
- Unit (`tickets.rs`): the guard on fixed lists of added paths and
  reserved refs and the branches they name: a new ticket, a new ADR, a
  move to `done/`, a rename, a ref of another branch.
- Integration (`refs.rs`): a bare repository in a temporary folder as the
  remote, two clones; create, lose a race, retry, prune, delete, a
  refused push (a remote that rejects the ref) as `Refused`, and a
  number merged to the remote's `main` between the read and the create.
  No network.

## Completion notes

- **Step 1, a ref pushed by hand (2026-12-01):** a commit of the empty
  tree pushed to `refs/shuyi/ids/test/0001` on `origin` with the empty
  lease was created (`*`, `[new reference]`); the same push again said
  `=` `[up to date]` with exit 0, as the ticket warned; another commit
  with the empty lease was `[rejected] (stale info)`; `git fetch origin
  <ref>` read it; a delete leased on the wrong commit was refused and one
  on its own commit deleted it. No ruleset refuses `refs/shuyi/*`, so no
  fallback ticket.
- `shuyi_cli::refs` (`crates/cli/src/refs.rs`): `reserved`, `create`
  (`Created` or `NotCreated::Lost`/`Refused`), `delete` (leased on its
  own commit), and `owners`/`owner_in`, which read the `Owner:` line of a
  ref's commit (fetched with `--no-write-fetch-head`). The commit's
  author is a tool's (`shuyi refs`), not the person's, so a reservation
  publishes no address, and `GIT_TERMINAL_PROMPT=0` makes a push that
  needs a password a refusal, not a wait.
- `cargo xtask next-id` (`crates/xtask/src/ids.rs`) reserves by default,
  takes `--count <n>` (1 to 9) and `--dry-run`, reads the reserved refs as
  taken, retries a lost race at most five times, checks a won ref again
  (the open PRs, then `origin/main` fetched anew, the owner's own PR not
  counted), and prunes its kind's refs whose number is on `origin/main`.
  `next-id reserve ticket|adr <n> [--for <owner>/<repo>:<branch>]`
  reserves a given number or names its holder. The PRs come from a
  closure (`Repo::open_prs`), so the tests run against a bare remote with
  no `gh`.
- The guard (`crates/xtask/src/tickets/reserved.rs`, run by
  `ticket-lint` in `main.rs`): CI's `tickets` job passes
  `--pr-head-repo` from `github.event.pull_request.head.repo.full_name`
  through `env`. Locally the head is `origin`'s repository and the
  current branch, and each finding is a warning.
- The pre-push hook skips a push to `refs/shuyi/*`: a reservation carries
  no code, and running the fast gates there would make a session's first
  `next-id` wait on, or fail with, its unfinished work.
- **Deviations:**
  - The guard compares numbers, not paths: the files on disk against the
    base's tree (`git ls-tree`), per kind. A ticket moved to `done/` keeps
    a number the base has, and a file renamed within the PR is checked by
    its new number, as `git diff --find-renames` would give, and an
    untracked new file is seen locally too.
  - The work-ticket skill names no ADR step of its own (the `write-adr`
    skill's step 1 is it): both say `next-id` reserves. The work-ticket
    skill also says to rename a `claude/…` branch before the first
    `next-id`, since a number is reserved for the branch it runs on.
  - `next-id reserve` exits 1 on a refused push (`not reserved:
    <reason>`): reserving is all it does. `next-id` itself exits 0 then,
    printing every number it was asked for, the unreserved ones after the
    reserved ones, and the warning names them.
  - A lost race takes the next number without reading the refs again, as
    the ticket says; the five retries bound it.
- **Found live:** a worktree's `core.hooksPath` may be the main
  checkout's absolute `scripts/git-hooks`, so the hook a push runs can be
  another checkout's, older: the first live `next-id reserve` ran the old
  pre-push hook, whose gates refused it. `refs`' pushes now skip the
  pre-push hook (`--no-verify`; a test sets a refusing one), and the
  hook skips `refs/shuyi/*` too, for a push by hand.
- **A branch renamed after `next-id`:** its numbers are reserved for the
  old name, and the guard fails them, naming the old branch; for another
  branch of the same repository its message says how to move the
  reservation (delete the ref, `next-id reserve`).
- The two open PRs that add a number not on `main` when this was written
  (#776's ADR-0189, #761's ADR-0185) were reserved for their branches
  with `next-id reserve adr <n> --for`, so their next CI run passes the
  guard.

Follow-ups: none

Size: 2,783 counted lines, the guard (the ticket's split point) is
finished and tested, and reserving by default leans on it (Nick,
2026-12-01): without the lint, a number picked by hand or by an older
checkout's `next-id` merges unchecked, so the two halves land together.
About 900 of the lines are tests, most of them against a bare remote.

Book: none, `shuyi_cli::refs` is the engine repository's own tool for
`cargo xtask next-id` (and 3572's claims); no game calls it.

Skills: none, no schema, template, format or problem code changed.

No break. No `Behaviour:` line: `next-id`, the ticket lint and the
pre-push hook are this repository's tools, which no game runs (`gh search
code --repo ibasho-corp/visions-of-shuyi 'refs/shuyi'` finds nothing; the
game's `next-id` hits are its own xtask's).
