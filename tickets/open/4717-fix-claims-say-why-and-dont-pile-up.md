---
id: "4717"
title: "A `fix claim` the remote refuses says why, and old claims are deleted, so a push's renewal stays as cheap as today"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4717 — A refused `fix claim` says why, and old claims are deleted

## Context

From the audit of 2026-12-22, two faults of how `cargo xtask fix` (ticket
3755, done; `crates/xtask/src/fix.rs`) keeps its claims as refs under
`refs/shuyi/fixes/` on `origin`. Both were read from the code, not run.

**A refused first claim reads as taken.** When `origin` rejects a push,
`Repo::push` (`fix.rs:727-732`) reads the ref again and calls the claim lost
when `now.first().map(|c| c.commit.as_str()) != Some(lease)`. A first
claim's lease is `""` (`:704`). If a rule or a hook of the remote's refused
it, the ref still doesn't exist, and `None != Some("")` is true. So the
reason is dropped, and `claim` prints `taken <key>: nobody fixes it yet:
cargo xtask fix claim <key>` with status 3 (`:1034-1040`). The agent waits
for an owner who doesn't exist, or claims again for ever. `wontfix` has the
same fault (`:1148-1153`). `refs.rs` has the right rule in `taken_or`
(`:128`). It is rare: a push with no rights or no network prints no line for
the ref, and that already errors rightly.

**Claims are never deleted.** `release --landed` rewrites the ref as landed
(`:1184`), and only `--gave-up` deletes it. The pre-push hook runs `fix
renew` on every push (`scripts/git-hooks/pre-push`). `renew` reads every
claim (`Repo::read`, `:643`): one `ls-remote`, one `fetch` naming every ref,
then one `git cat-file` process per claim. So the cost of a push grows with
every failure ever fixed. `next-id` prunes its own refs (`ids.rs:639`). The
command is only since 2026-12-17, so few refs can exist today. This keeps a
cost from growing; it is no speed-up.

## Nick input

None.

## Scope

**In:**
- **Lost or refused.** `push` compares with `(!lease.is_empty()).then_some(lease)`,
  so a first claim whose ref still doesn't exist is an error that holds the
  remote's reason, for `claim` and `wontfix`.
- **Old claims go.** `claim` and `release`, which already write to `origin`,
  delete each claim they read that landed more than 14 days ago by its
  `renewed` time, and each still `fixing` that wasn't renewed for 14 days
  (its PR merged and nobody released it, or its session is gone). Each
  delete is leased on the commit that was read, and a failed one is left for
  a later run, as `ids::prune` does. A `wontfix` claim stays.
- **Fewer processes per read.** `read` first asks the clone for all the
  listed commits in one `git log --no-walk=unsorted --ignore-missing`, with a
  format that ends each message with a separator. It fetches only the
  commits the clone lacks. A usual push then costs one `ls-remote` and one
  local process, whatever the number of claims.

**Out (do not do):**
- Merging `fix.rs`'s ref code with `refs.rs`: 3973's follow-up deletes
  `refs.rs`, and 4213 owns xtask's git runners.
- The keys themselves: 4283.
- Caching `gh`'s answer about a branch's PR: only claims being fixed ask it,
  and there are seldom two.

## Implementation steps

1. Count the refs today (`git ls-remote origin 'refs/shuyi/fixes/*'`) and
   time `cargo xtask-process fix renew`, warm, five times. Write both in the
   notes. If `renew` is dominated by the network, keep the one-process read
   small, and skip it when the saving is under 50 ms.
2. The refused claim: a test over a bare `origin` whose `update` hook
   declines `refs/shuyi/fixes/*` (`fix/git_tests.rs` has the helpers), seen
   failing, then the comparison.
3. `Repo::prune(&[Claim])`, called by `claim` and `release` after their own
   write, with `const KEPT: u64 = 14 * 24 * 3600`.
4. `read` over the one `git log`, then the fetch of what is missing.
5. The module doc, and one sentence in `reference/shared-failures.md` on how
   long a landed claim is kept.

A branch more than 14 days behind `main` loses the hint `fixed in <sha>: git
merge origin/main` and reads `nobody fixes it yet`. Say so in the module
doc: `git merge origin/main` is the first thing to try there anyway.

## Acceptance criteria

- [ ] With an `origin` that declines the ref, `fix claim` and `fix wontfix`
      fail with the remote's words, and never print `taken` (git tests).
- [ ] A push that loses a race still prints `taken` with the new owner
      (today's tests).
- [ ] A claim landed 15 days ago is deleted by the next `claim`, one landed a
      day ago stays, and so does a `wontfix` of any age.
- [ ] 20 claims already in the clone are read with one local git process and
      no fetch (the fake runner counts).
- [ ] The completion notes' `Guard:` line names the declined ref's test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration (`fix/git_tests.rs`): the declined ref; the deletes, one of
  them raced by a renewal, which must keep the claim.
- Unit (`fix/tests.rs`): the read's processes; a commit the clone lacks.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*
