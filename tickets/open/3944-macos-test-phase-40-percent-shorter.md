---
id: "3944"
title: "The slowest test modules do less work, so macOS' test phase is 40% shorter"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3944 — The slowest test modules do less work, so macOS' test phase is 40% shorter

## Context

3932 made the tests that build hello-grid's tools reuse the workspace's
test build, and made every cargo build `shuyi` starts drop the variables
cargo set for it. CI's test phase (nextest's `Summary [` seconds) on
PR #888, three runs of one commit, against 3925's `cargo test`
(Windows 554 s, Linux 312 s, macOS 443 s):

| Leg | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| Windows | 212 s | 287 s | 326 s |
| Linux | 234 s | 145 s | 195 s |
| macOS | 210 s | 287 s | 300 s |

Windows was at least 40% shorter on each run, macOS on run 1 only (53%,
35%, 32%). macOS' three cores are full: on run 3 the summed test time
was 886 s, 295 s a core, against the phase's 300 s. So the phase
shortens only if the tests do less work. The largest shares on run 3,
by binary and module:

- `shuyi-cli` `export`, 95 s (129 s on Windows);
- `xtask` `conflict_report`, 70 s (129 s on Windows), new since 3925
  (3599);
- `trails::it` `props`, 64 s;
- `shuyi-cli` `contract`, 51 s;
- `xtask` `sound_parity`, 35 s;
- `shuyi-server::it` `play`, 34 s;
- `xtask` `ids`, 14 s (135 s on Windows: git).

**Either order with 4251:** if 4251 is done, measure the phases again first: it takes 5 to 7 minutes out of each system's; if not, leave the time of `builds.rs`' test out of the shares above.

## Nick input

None.

## Scope

**In:**
- Measure each module above on a macOS runner: its tests' times, and
  what each spends them on (child processes, `git`, `cargo`, a long
  simulation).
- Make the largest do less of it, without testing less: a fixture built
  once and shared, a smaller history or replay that still reaches each
  branch, a child process replaced by the in-process call it wraps.
- Measure each leg's test phase over three runs, beside the table.

**Out (do not do):**
- Bigger runners, splitting the matrix, moving tests to another job.
- The compile's cache (3923).
- Dropping a test or a case to save time.

**Estimated size:** about 300 lines (code 200, tests 50, docs 50).

## Implementation steps

1. Read the times of each module's tests from three CI runs' logs, and
   profile the slowest locally.
2. Cut the work of the largest until macOS' summed test time is under
   about 780 s (260 s a core).
3. Measure three CI runs.

## Acceptance criteria

- [ ] macOS' test phase is at least 40% shorter than 3925's 443 s
      (under 266 s) on each of three runs, written in the notes, and
      Windows' stays under 332 s.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The changed tests still reach each case they reached (coverage of the
  modules changed is not lower).
- CI: three runs, measured.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
