---
id: "4524"
title: "shuyi repos writes to no private repository that has commits, a failed key change repairs itself, and its report says what isn't there"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/repos.rs", "crates/cli/src/repos/**"]
---

# 4524 — `shuyi repos` leaves no half-made state and reports none as made

## Context

`shuyi repos` (`crates/cli/src/repos.rs`, ADR-0112) makes a game's
repositories, keys and secrets. ADR-0112's Consequences promise that "a
run that stopped half-way is repaired by running it again", and the
`shuyi-private-files` skill (§7) promises of a private repository: "One
that has commits is never written to." Four cases break this. All were
read from the code on 2026-12-22, none was run against GitHub.

1. **A private repository with commits and no `main` is written to.**
   `observe_private` (:1083) sets `seeded` from `branches/main` alone, and
   `gh_get` (:742) reads both 404 (no such branch) and 409 (an empty
   repository) as `Got::Missing`. So a repository whose only branch is
   `trunk` counts as empty. `plan` (:597) adds `PrivateCommit`, and
   `push_private_commit` (:1610) pushes an unrelated `main` with the
   skeleton files. If `private.rev` is missing or empty, `make_pin` then
   pins the game to that skeleton.
2. **A failed key change stays broken.** `make_key` (:1682) deletes the
   old deploy keys, adds the new public half, then sets the secret. When
   an old secret is there (`--new-keys`, or a deploy key deleted by hand)
   and `gh secret set` fails, GitHub holds the new public half and the old
   private half. `plan` (:602-607) only sees that both names exist, so the
   next run says `there`, and each CI checkout of the private files fails
   until someone thinks of `--new-keys`.
3. **A refused ruleset and a failed checkout are reported `made`.** `make`
   answers `Ok(Some(warning))` for both (:1503, :1748), and `repos` maps
   every `Ok` to `Status::Made` (:1802-1806). `--json` says `made` for
   what doesn't exist.
4. **A pin that is only local is reported as pushed.** `GameRepo::pushed`
   is whether the branch exists on GitHub (:1053). A pushed game that
   gains private files later gets a local "Pin the private files" commit,
   the line "main pushed to origin" as `there`, and a `next` that points
   at a CI run with no pin. Not pushing is decided (ADR-0112 §2 step 8:
   "A branch already pushed is never pushed by `repos`"). Saying nothing
   about it isn't.

**Last fixed:** 4054 (done 2026-12-21) seeded an empty private
repository, and brought case 1: before it, the run failed at the pin and
wrote nothing there. Its own **Out** says "Seeding a repository that has
commits", but its tests cover only missing, empty and seeded ones. Case 2
is as old as 2591, whose failure test
(`a_failure_at_any_step_stops_and_a_second_run_finishes`,
`repos/tests.rs`:756) starts only from nothing, where no old secret is
there.

## Nick input

None.

## Scope

**In:**
- `PrivateRepo::seeded: bool` becomes an enum of three: empty, has a
  `main`, has commits and no `main`. The module is private, so no public
  API changes.
- The third case fails in `observe`, before any step, with
  `codes::GITHUB`: the message names the branches found, and the help says
  to rename the default one to `main`, which the pin and
  `private-assets --pin` need. It fails even when the game has a pin.
- `make_key` sets the secret before it adds the deploy key.
- A new `Status::NotMade` (`not-made` in JSON, "not made" in text) for a
  step whose `make` answered with a warning. `ok` stays true and the exit
  code 0, as ADR-0112 decides for both.
- The `push` line and `next` say how many commits are only local, with
  the `git push` that sends them.
- ADR-0112 is amended: §2 step 4 (the repository with no `main`), step 6
  (the order) and step 8 (what is said), and §3's last sentence, which
  today says the key's folder goes "before `gh secret set` runs".

**Out (do not do):**
- Pushing a branch that is on GitHub already. It would send the
  developer's other commits too, and may meet a protected `main`.
- Reading GitHub to learn whether the pin's commit is there: the local
  `origin/<branch>` is enough.
- The files of the first commit and first push (4055 does it), and where
  releases publish (3410 does it).

## Implementation steps

1. `observe_private`: keep the read of `branches/main`. Only when it is
   `Got::Missing`, read `repos/<r>/branches?per_page=100`. `Missing` or an
   empty list is empty; a list with names is "no `main`". Don't tell the
   two apart by 409 against 404 on `branches/main`: 4054 saw the 409 on
   `commits/main` only.
2. The fake (`repos/fake.rs`, `get`) gains `["branches"]`: `repo.branches`
   and `main` when `repo.main` is set, or `empty()` for an empty one. Keep
   a second test for an empty one answering `[]`.
3. `make_key`: delete the old keys, `ssh-keygen`, `gh secret set` on
   stdin, then `gh repo deploy-key add`. `temp` must now live until
   `deploy-key add` has read `key.pub`; it still goes on drop. After any
   failure past the delete there is no deploy key of that title, so `plan`
   makes the pair again.
4. `repos`: `Ok(None)` is `Made`, `Ok(Some(_))` is `NotMade`.
5. `local_git` or `observe`: for a pushed branch, count
   `git rev-list --count origin/<branch>..HEAD`; a failure (no such
   tracking ref) is "unknown" and says nothing. Add `git rev-list` to the
   fake's answers and to `is_read`, or the dry-run test fails. The pin
   commit this run makes adds one. `about` for `Thing::Push` then reads
   "main is on origin; 2 commits here aren't: `git push` sends them", and
   `next` starts with that command.
6. Amend the ADR (`write-adr` skill) and the skill's §7: a private
   repository with commits and no `main` is refused and left alone.

## Acceptance criteria

- [ ] Over the fake, a private repository with the branch `trunk` and no
      `main` fails with `SH3014`, the error names `trunk`, and
      `fake.changes()` is empty, with an empty pin and with a set one.
- [ ] Guard, case 2: the failure test runs from a second start, everything
      made and then `--new-keys`, and fails in turn the `DELETE`,
      `ssh-keygen`, `secret set` and `deploy-key add`. After a plain
      rerun, the number in the secret's `PRIVATE-HALF-n` equals the one in
      the deploy key's `PUBLIC-HALF-n`.
- [ ] Guard, case 1: the test of 4054 that walks every kind of step also
      covers the state "commits, no `main`": no step makes a first commit.
- [ ] A refused ruleset and a failed checkout are `not-made`, with `ok`
      true and exit code 0.
- [ ] A pushed game that gains private files: the `push` line and `next`
      say the pin's commit is only local and give `git push`; the fake
      records no push.
- [ ] The run from nothing makes the same calls as before but for the
      order of `secret set` and `deploy-key add`.
- [ ] The completion notes have a `Behaviour:` line (`shuyi-cli`: the new
      status, the refusal, the push line) and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `plan` for the three states of the private repository; the `push`
  line for 0, 1, 2 and unknown local commits.
- Integration, over the fake host: the four cases above. No test reaches
  GitHub.

## Completion notes

*(Filled in by the session that completes the ticket.)*
