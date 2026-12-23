---
id: "3396"
title: "CI fails a PR that grows Hello, Grid's .wasm past a cap in the repository, and the growth since November is accounted for"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3396 — The web program's size has a cap, and its growth is accounted for

## Context

Found by the audit of 2026-12-22, by two auditors.

Every first visitor of a web game downloads its `.wasm`. The only check on
its size is the web profile's `package_bytes`, 25 MB
(`targets/web.ron:39`), which `shuyi bench` compares with the whole
package (`crates/cli/src/bench/report.rs:263`). Hello, Grid could grow
about five times and pass.

It has grown. Hello, Grid's release `.wasm`, stripped, files embedded,
before `wasm-opt`, as the repository recorded it:

| Date | Bytes | Where |
| ---- | ----: | ----- |
| 2026-11-11 | 3,436,862 | `docs/formats.md:1979` |
| November | 3,797,318 (1,214,966 gzipped, 808,162 Brotli) | `docs/research/3034-replacing-macroquad.md:461` |
| December | 4,931,064 | the published demo, ticket 4207 |

That is 43 % (4,931,064 ÷ 3,436,862 = 1.435). The numbers come from
different machines and commits. One step between them is known: 3084 made
the in-house sound the default, which added 459,264 bytes to a native
Snake; its cost on the web was never measured. The rest is unexplained.

What it costs a player is modest: at the 3 to 1 of the table's gzip, the
1.49 MB are about 0.5 MB sent, some 0.15 s at 25 Mbit/s (estimate), plus
the browser's compile time. The point of the cap is that the next half
megabyte is noticed in the PR that adds it.

3319 compares each frame's instructions with `main`'s and leaves packages
out, "a follow-up if a rise in them slips through". This is that
follow-up. It uses a number in the repository and not `main`'s last
report, because many small rises each under a margin add up unseen in a
comparison with yesterday. `tools/compile-budget.ron` and
`tools/book-budget.ron` are the pattern.

`docs/targets/web.md:27` still says the package is 993.4 KB, of
2026-11-05.

## Nick input

None.

## Scope

**In:**
- **`tools/web-size.ron`:** for the `.wasm` of Hello, Grid's release web
  export, after `wasm-opt`, a cap in raw bytes and one in gzip bytes. A
  comment says when and why each was last moved, and from which CI run.
  The first caps are what the `export-web` job makes on the PR, plus 1 %.
- **`cargo xtask web-size <export folder>`:** finds the one `.wasm` in the
  package's folder, measures both sizes, prints them beside the caps, and
  fails over a cap. The message gives the file to edit, the measured
  numbers, and that the PR says why. More than 5 % under a cap, it prints
  the lower cap to write, and passes.
- **CI:** the `bench` job runs it right after it downloads `package-web`
  (`.github/workflows/ci.yml:1861-1865`), and puts the line in the job's
  summary. No new job, no new build.
- **The account of the growth**, once, in the completion notes: Hello,
  Grid built unstripped at the last commit of 2026-11-11 and at today's
  `main`, on one machine, with each commit's own pinned Rust. A table by
  crate of both, and the 20 largest functions. A new ticket for each piece
  over 100 KB that a small game doesn't use.
- **Docs:** `docs/targets/web.md`'s row refreshed from CI, with the
  `.wasm`'s two sizes beside the package's; the `run-gates` reference for
  the `bench` gate; a line in the `bump-rust` skill, since a new Rust
  moves the number.

**Out (do not do):**
- Making the program smaller: 3397 (the compiler's settings), 4602 (the
  sound decoders) and 3875 (the formats linked) do parts of it.
- Comparing with `main`'s report (3319), and the drift of frames and of a
  game's rebuild since a release (4720).
- A cap for each example or each step of the tutorial.
- A size tool of our own. The account may use a published one, run from
  outside the repository after its license is checked, as no dependency.

## Implementation steps

1. Download `package-web` from a recent run of `main`, look at how the
   folder and the `.wasm` lie in it, and measure.
2. Write the command with its parsing of the RON and its comparison as
   plain functions. `flate2` is in the lock (`shuyi-cli` uses it); check
   what adding it to `xtask` does to its light build, and call the `gzip`
   program in CI instead if it costs a build noticeably.
3. The CI step, the caps, the docs.
4. Two CI runs of one commit: note whether the bytes are the same, and
   widen the 1 % only if they are not. The runner's Binaryen comes
   unpinned from `apt`, so print `wasm-opt --version` in `export.yml`'s
   log (it does today) and name it in the caps' comment.
5. The account. Two builds and one table by crate are enough: what they
   leave unexplained is written down as unexplained.

## Acceptance criteria

- [ ] **Guard:** unit tests of the comparison: 1 byte over the raw cap
      fails, over the gzip cap fails, at the cap passes, 6 % under passes
      and names the lower cap.
- [ ] A folder with no `.wasm`, or two, is an error that says so.
- [ ] The `bench` job of this PR prints both sizes and caps. A scratch
      commit with a cap 1 % too low failed it (the run is linked).
- [ ] The completion notes hold the table of the growth by crate, say how
      much of it 3084's sound is, and name the tickets filed.
- [ ] `docs/targets/web.md` has December's numbers and their run.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the comparison, the search for the `.wasm`, the RON's reading.
- CI: the step on this PR.

## Completion notes

*(Filled in by the session that completes the ticket.)*
