---
id: "3587"
title: "A mutant that eats memory fails as a mutant, not as a lost runner: cap the mutants shards' test memory"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-30
---

# 3587 — Cap the mutants shards' test memory

## Context

Found by 2286 (#734). Its `.tsx` reader moved through its text by adding
up places, and some mutants of those sums made a loop stand still while
pushing to a `Vec` or a `String`. The test then grew without end, and the
shard running it died with "The runner has received a shutdown signal"
(shards 1 and 2 of `mutants (diff)` at 3 minutes, shard 7 after 49
minutes with no log), three runs in a row. The job reports a lost runner,
not the mutant, and every other mutant of the shard goes untested.
2286 rewrote its reader so no single mutant stops a loop; any other loop
in the engine can do the same.

`.github/workflows/mutants.yml` already gives each mutant 720 seconds
(`--timeout 720`), which turns a loop that only spins into a `TIMEOUT`.
A loop that allocates fills the runner's memory long before that.

## Nick input

None.

## Scope

**In:**
- Cap the memory of the tests a mutants shard runs, so a mutant that
  grows without end makes its test fail (and so is caught), and the
  shard goes on to its next mutant. One way: run `cargo mutants` (or its
  nextest test command) under `prlimit --as=<bytes>` or `ulimit -v`, on
  the Linux runners, with a cap well above the largest test's need
  (measure it from the `baseline` job) and below the runner's memory.
  The diff shards and the weekly full shards alike.
- A note in the workflow's comment saying why, naming this ticket.

**Out (do not do):**
- Changing the 720-second timeout, the sharding or the mutants' list.
- The game's mutants workflow (the game's own ticket, if it wants one).

## Implementation steps

1. Read `.github/workflows/mutants.yml` and `.config/nextest.toml`'s
   `mutants` profile.
2. Measure the largest resident memory of the baseline's tests (the
   `baseline` job, `/usr/bin/time -v` or nextest's own report).
3. Cap the shards' test processes (address space or a cgroup) with room
   to spare; check that a build under `cargo mutants` isn't capped too
   low (the build runs in the same job).
4. Prove it on a branch: a deliberate test that allocates in a loop is
   reported as failed by nextest under the cap, and the shard finishes.
   Remove the test before merging.

## Acceptance criteria

- [x] A test that allocates without end, run as a shard runs its tests,
      fails within the cap instead of ending the runner (shown on a
      branch, its run linked in the completion notes).
- [x] The diff and weekly shards run under the cap, and the baseline's
      tests pass under it.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- The branch run in step 4; no test stays in the repository.

## Completion notes

Every test binary the mutants workflow runs now runs through
`.github/mutants-memory-cap.sh`, cargo's and nextest's target runner
(`CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER`, set at the workflow's
top, so the diff shards, the weekly shards, the adapters jobs and both
baselines alike, and any job added later). The script caps the binary's
data segment at 4 GiB (`ulimit -d`) and runs it. rustc, the linker and
the build scripts don't go through the runner and stay uncapped; a
process a test spawns inherits the cap, each one on its own. The
workflow's comment says why, naming this ticket.

Each `cargo mutants` step also runs in a cgroup of its own whose
processes together are capped at 12 GiB, with no swap
(`.github/mutants-total-memory.sh`, a review's point on #755): a diff
shard runs two mutants at once with four tests each, and eight tests
each under 4 GiB could still hold more than the runner's 16 GB. Past
the total, the kernel ends the cgroup's largest process, a growing
test, and nextest reports its test as killed. The sound give-up
footprint (`tools/sound-parity/footprint.ron`) quotes the two weekly
steps this changes, and quotes them anew. The weekly jobs check the
cgroup in a step of their own first: their mutants step keeps
`continue-on-error`, which would otherwise hide a cgroup that can't be
set up. The kernel's choice past the total is the largest process, not
the leaking mutant's own: in a rare shard past 12 GiB it could end
another mutant's build or test instead. No ticket: such a shard lost
its whole runner before this change.

The branch run, on the scratch draft PR #750 (closed unmerged; its
proof commits never reached this branch):

- A temporary `cap_proof_filled` in `shuyi-embed`, whose `i *= 1` mutant
  pushes to a `Vec` without end, run by the diff shard as it runs any
  mutant: the test aborted with "memory allocation of 2147483648 bytes
  failed" (under the first, 2 GiB cap) and the mutant was **caught**, in
  8 s of test; the shard went on and finished, 8 mutants, 8 caught
  (https://github.com/ibasho-corp/shuyi-engine/actions/runs/46566417560).
  Under the final 4 GiB cap: caught in 12 s, 8 of 8 caught
  (https://github.com/ibasho-corp/shuyi-engine/actions/runs/46568070548/job/142372551513).
- The baseline, under the final cap: `cargo nextest run --workspace
  --exclude shuyi-app --profile mutants`, 7157 passed; `cargo test
  --workspace --exclude shuyi-app`, as the weekly shards run tests,
  passed; a bare test that pushes forever aborted with "memory
  allocation of 4294967296 bytes failed", exit 134
  (https://github.com/ibasho-corp/shuyi-engine/actions/runs/46568070548/job/142372551521).
- The total: a mutant that makes four tests at once each fill written
  memory (`Vec`s of MiB chunks), 16 GiB together, past the 12 GiB
  total before any test reaches its own 4 GiB. The kernel killed one
  (`SIGKILL` at 4.2 s), the mutant was **caught**, and the shard
  finished, 9 of 9 caught; scratch draft PR #758, closed unmerged
  (https://github.com/ibasho-corp/shuyi-engine/actions/runs/46573887979/job/142394591373).
- Measured (step 2, GNU `time` as the runner): the baseline's largest
  resident set was 1.4 GB, `shuyi-cli`'s
  `mcp::an_agent_starts_hello_grid`, which builds `hello-grid` with
  cargo; the next were 0.3 GB and below.

Deviations:

- The cap is on the data segment (`ulimit -d`, RLIMIT_DATA), not the
  address space the ticket suggested (`prlimit --as`, `ulimit -v`).
  Under a 2 GiB address space four of the preview server's tests failed
  (`past_64_connections_at_once_a_connection_is_answered_503` and three
  more under `cargo test`): they hold about 65 threads, and each
  thread's malloc arena and stack is reserved in the address space,
  used or not. The data limit counts writable private memory only, and
  the baseline passed under it.
- 4 GiB rather than "near the runner's memory over 8": a test that
  builds with cargo needs room for its rustc (1.4 GB resident), and a
  leaking test is stopped holding between half the cap and all of it
  (a `Vec` doubles). Nextest's `mutants` profile ends the other tests
  of a mutant at its first failure, so four leaking tests at once stay
  within the runner's 16 GB.
- `shuyi-app`, which the nextest baseline leaves out, was checked on
  its own: `cargo test -p shuyi-app` under the cap, 277 passed
  (https://github.com/ibasho-corp/shuyi-engine/actions/runs/46570149285).
- The ticket's `nick_input: none` holds; nothing for the game.

Docs: none beyond the workflow's comment and the script's: no other
doc describes the mutants workflow's settings.

Follow-ups: none
