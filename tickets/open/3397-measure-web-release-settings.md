---
id: "3397"
title: "Research: which opt-level, LTO and wasm-opt settings give a web release the smallest download at the same frame time"
type: research
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3397 — Research: the web release's compiler settings, measured

## Context

Found by the audit of 2026-12-22, by three auditors.

A release web build uses the desktop's profile: no `opt-level` (so 3),
thin LTO, one codegen unit (`Cargo.toml:81`,
`templates/shuyi-default/base/Cargo.toml.tmpl:43`). `web::run` changes
only `strip` and the path flags (`crates/cli/src/web.rs:285-290`). Then
`wasm-opt -Oz` runs (`web.rs:707`). So the compiler works for speed and
the tool after it for size. A search of the repository for `opt-level`
finds no size level (`"s"`, `"z"`) ever tried for the web.

Two old measurements hint that the settings don't fit a download:

- Research 2916 (`docs/research/2916-code-pad.md:71-72`), one tutorial
  step, before `wasm-opt`:

  | Build | Raw | Gzipped | Rebuild |
  | ----- | --: | ------: | ------: |
  | thin LTO, 1 unit | 2,931,788 | 960,495 | about 17 s |
  | no LTO, 16 units | 3,125,481 | 920,649 | about 4.9 s |

  Without LTO the build is bigger raw, 4 % smaller compressed, and
  rebuilds 3.5 times faster (17.0 ÷ 4.88).
- Research 3034 (line 485): `-Oz` cut the raw `.wasm` by about 14 % and
  left the Brotli size where it was. That sentence is about its wgpu
  prototypes; for our games it is not measured.

What a size level gives here is unknown. Size levels often make a Wasm
program 10 to 30 % smaller; that is general experience, not a number of
ours. On Hello, Grid's 808,162 Brotli bytes (3034) it would be 80 to
240 KB, 25 to 78 ms at 25 Mbit/s: small. The faster rebuild may be the
bigger gain. So this ticket measures first and changes a setting only if
the table says so.

Binaryen is whatever `apt` gives the runner
(`.github/workflows/export.yml:102`), and the research used 133.

## Nick input

None.

## Scope

**In:**
- **The table**, in `docs/research/`, measured on a CI runner in a
  workflow run by hand on a scratch branch (on Nick's machine
  `wasm-opt` needs the tools to give it its library, 4076, done). For Hello, Grid and a new grid
  game:
  - `opt-level` 3, 2, `"s"`, `"z"`, each with thin LTO;
  - with the best two: LTO off with 16 units, and fat;
  - with the best two of all: `wasm-opt` off, `-O2`, `-Os` and `-Oz`, and
    a current Binaryen beside the runner's.
- **Each row:** raw, gzip and Brotli bytes; seconds of a clean build and
  of a rebuild after one line of the game changes; `wasm-opt`'s seconds;
  the median and p99 time of a fixed run of 600 frames in headless
  Chromium (`tools/web-check` drives one), sound playing, three runs.
- **The rule to choose by**, fixed here before the numbers are seen: the
  smallest Brotli size whose p99 frame time is within 10 % of today's. It
  replaces today's settings only if it is at least 5 % smaller, or no
  bigger with a rebuild at least twice as fast.
- **An ADR** with the choice, "keep today's" included. A change of the
  `-Oz` flag amends ADR-0094 §5.
- **The setting itself**, when the rule picks one and the change is under
  150 lines. `web::run` sets `CARGO_PROFILE_RELEASE_OPT_LEVEL` and
  `CARGO_PROFILE_RELEASE_LTO` beside `STRIP`, so desktop releases keep
  theirs. Cargo takes such a variable over the manifest, so `web::run`
  leaves out the variable for a key that the workspace's own
  `[profile.release]` states differently from the template's. Say in the
  ADR how that is told apart.

**Out (do not do):**
- The `dev` profile (3384).
- `wasm-opt`'s crash and its messages (4076, done), and `wasm-opt` for the
  site's demos (4207).
- The cap on the size (3396), and what the program links (4602, 3875).
- `opt-level` for single crates: generic engine code is compiled in the
  game's crate, which such an override doesn't reach. Name it in the ADR
  if the frame time of a size level fails by a little.

## Implementation steps

1. Write the workflow and a script that builds one row and prints one line
   of JSON. Keep both on the scratch branch, linked from the report.
2. Measure today's row three times, to know the noise of its times.
3. Measure the first group. If no level is 3 % smaller in Brotli than
   level 3, skip the size levels in the later groups.
4. The other groups; the report; the ADR; the setting if it passes.

## Acceptance criteria

- [ ] The report has the table for both games, the runner, the Rust and
      Binaryen versions, and the commands that made a row.
- [ ] It says whether `wasm-opt -Oz` makes Hello, Grid smaller in gzip and
      in Brotli, and by how much.
- [ ] The ADR applies the rule above, with the two numbers that decide.
- [ ] If a setting changed: a unit test holds the variables `web::run`
      passes for a game that says nothing and for one that sets its own
      `opt-level`, and Hello, Grid's web pictures in CI are unchanged.
- [ ] If none changed: a comment at `web.rs`'s `STRIP` line names the ADR,
      so the question isn't measured again without a reason.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- None for the measurement. The unit test above, if a setting changes.

## Completion notes

*(Filled in by the session that completes the ticket.)*
