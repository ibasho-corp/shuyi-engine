---
id: "3568"
title: "cargo xtask tickets conflicts says which tickets may run together, against each other and against open PRs, and why"
type: infra
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3567"]
nick_input: none
completed: 2026-12-03
---

# 3568 — Which tickets may run together

## Context

Nick runs several ticket sessions at once. `blocked_by` says what must
finish first and caught none of the 61 real conflicts in the history
(the study of 2026-11-28). 3567 predicts each ticket's files and
resources. This ticket turns two predictions into a verdict: together, or
apart with a reason, such as "apart: both write
`registry:contract-version`". An open PR's real diff counts as its
footprint, read the way `open_pr_paths` in `crates/xtask/src/ids.rs`
already reads `gh pr list --json number,files`.

**From 3567 (done):** a ticket's footprint is
`tickets::footprint::predict(id, touches, body, &resources, &repo) ->
Footprint { paths, resources, lift_words }` (`crates/xtask/src/tickets/footprint.rs`),
each resource entry with its `Kind` (`Exclusive`, `Append`,
`Ordinary(permille)`). `tools/resources.ron` is read with
`deny_unknown_fields` into `footprint::Resources`, so `hold_at_permille`
and `hold_lift_permille` are new fields of that struct, and its lint
(`Resources::check`) is the place to bound them. `LiftWord` already holds
`lift_permille` and `support`.

The score, from the study's conflict model, in whole numbers
(permille): apart when a shared resource is `Exclusive`; apart when both
tickets name a `lift_words` word whose lift is at or above
`hold_lift_permille` (default 3000: `sprite` and `skin`, about 29 of the
history's 762 pairs, 3.8%), so Nick's example "two tickets that mention
sprites" is held apart even when neither names a file; else `1000 −
Π(1000 − p)` over shared paths and shared lower-lift words, with `p` the
resource's `prior_permille`, a word's measured `P(conflict)`, or a
default by file kind (`.rs` 350, Markdown 300, `ci.yml` 100, `Append`
0), apart at or above `hold_at_permille` (default 500). Both thresholds
live in `tools/resources.ron`. Baselines from the held-out half of the
history: named files alone caught 57% of conflicts flagging 22% of
pairs; with co-change, 78% flagging 49%. No up-front predictor is good
enough alone; 3703's watcher and 3704's queue catch the rest.

## Nick input

None.

## Scope

**In:**
- `crates/xtask/src/tickets/conflicts.rs`: `pair(a, b, resources) ->
  Verdict { together: bool, score_permille: u16, reasons: Vec<String> }`,
  a pure function (no I/O, no clock, no floats: whole permille) over two
  footprints, so 3701 moves it into `shuyi-work` unchanged.
- `cargo xtask tickets conflicts NNNN MMMM … [--json]`: every pair among
  the named tickets.
- `--open`: each named ticket against every open PR, a PR's ticket read
  from its title with `pr::pr_kind`, its files from `gh`. When `gh`
  fails, a warning, as `next-id` does.
- `hold_at_permille` and `hold_lift_permille` in `tools/resources.ron`.
- Docs: the `work-ticket` skill's §1 says to run `tickets conflicts
  <picked> --open` before starting, and to pick another ticket when it
  says apart, saying why in one sentence.

**Out (do not do):**
- `tickets ready --parallel`: 3569.
- Learned per-file weights: 3571 adds them and this score reads them.
- Claims before a PR exists: 3572.

**Estimated size:** about 900 lines (code 380, tests 420, docs 100).

## Implementation steps

1. `conflicts.rs`: `pair` with the exclusive rule first, then the score;
   reasons sorted.
2. Generalise `open_pr_paths` in `ids.rs` into `open_prs(root) ->
   Vec<OpenPr { number, title, files }>` and keep its old callers.
3. `main.rs`: the command, `--open`, `--json`.
4. The `work-ticket` skill's §1 line; `pwsh -File
   scripts/sync-agent-skills.ps1 -Check`.
5. Run it on the ten ready tickets `tickets ready` would list (or the
   first ten `status: todo` with no open blocker, if 3514 isn't done);
   paste the matrix in the completion notes.

## Acceptance criteria

- [x] Two tickets both naming `crates/cli/src/contract.rs` are apart, the
      reason naming `registry:contract-version`.
- [x] Two tickets sharing only `docs/adr/README.md` are together.
- [x] Two tickets that both say "sprite" and name no file in common are
      apart, the reason `both say "sprite" (lift 4.8)`.
- [x] Two tickets that both say "book" and name no file in common are
      together.
- [x] Two tickets that both say "schema" (lift 2.8, P 220) and share one
      `.rs` file score 493 and are together; with a second shared `.rs`
      file they score 671 and are apart (terms folded in ascending `p`,
      ADR-0187 §2, floored to whole permille after each step).
- [x] Two tickets sharing three `.rs` files score 726 permille (the
      product of the `1000 − p` terms floored to whole permille after
      each step: 422, then 274) and are apart at the default hold.
- [x] Two tickets sharing one `.rs` file score 350 and are together.
- [x] A ticket against an open PR that touches `versions.json` is apart
      when the ticket predicts it.
- [x] `--json` output is stable across runs.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each acceptance case; the score at the hold's edge on both sides;
  a PR title that names no ticket.
- Unit: `open_prs` parsing a fixed `gh` answer.

## Completion notes

- **`crates/xtask/src/tickets/conflicts.rs`:** `pair(a, b, resources) ->
  Verdict { together, score_permille, reasons }`, pure and in whole
  permille. An `Exclusive` resource both write, or a lift word both say
  at or over `hold_lift_permille`, holds the pair apart (score 1000, the
  holds as reasons). Else `1000 − Π(1000 − p)` over: each resource both
  write (its `Ordinary` rate, 0 when `Append`, its files then counted
  once as the resource), each file both name by its kind (`.rs` 350,
  Markdown 300, `ci.yml` 100, any other 200), each folder or glob one
  names and the other writes in (50, the outermost once, and not over a
  file both name), and each lower-lift word both say (its `p_permille`).
  `pr_footprint` makes an open PR's footprint from its diff; `report`
  compares every named ticket pair and each ticket with each open PR,
  sorted whatever the input order.
- **`cargo xtask tickets conflicts NNNN MMMM … [--open] [--json]`:** text
  prints the tickets' matrix (`*` apart), then one line a pair with its
  reasons. With `--open`, a PR's ticket comes from its title
  (`pr::pr_kind`), and a ticket's own open PR is apart, `already open as
  #N`. When `gh` fails, a warning, and the tickets alone.
- **`tools/resources.ron`:** `hold_at_permille: 500` and
  `hold_lift_permille: 3000`, bounded by `Resources::check` (1 to 1000,
  and over 1000); each lift word's `p_permille`, at most 1000.
- **Docs:** the `work-ticket` skill's §1 runs `tickets conflicts
  <picked> --open` and picks another ticket when it says apart from a
  PR; `tickets/README.md` and the docs map's `tools/resources.ron` row
  name the command.

**The ten ready tickets** (`tickets ready` isn't built, 3514 is open:
the first ten `status: todo`, not parked, every blocker done), run on
2026-12-03 with `--open` against the 50 open PRs: 17 of the 45 pairs
apart, and none of the 500 ticket-and-PR pairs. 2035 and 2097 are the
one pair held by a rule (both write `registry:api-listing`).

```text
        2029  2032  2033  2035  2055  2060  2097  2102  2107
  1140  562*  590*  676*  677*  487   369   654*  877*  914*
  2029        267   468   438   513*   50   611*  267   567*
  2032              315   487   267    98   267   383   228
  2033                    239   460    50   365   341   468
  2035                          267   335  1000*  513*  520*
  2055                                 98   473   267   513*
  2060                                       50   369   335
  2097                                            538*  567*
  2102                                                  891*
```

**Deviations:**

- **Step 2:** `ids.rs` already had `OpenPr` and `gh_open_prs` (from
  3564's `next-id`), with the files and the head. Only `title` was
  added, to the struct and to `gh pr list --json`; the old callers are
  unchanged. Its parsing test reads the title.
- **A word's P:** `LiftWord` had `lift_permille` and `support` and no
  rate, so each lift word has a new `p_permille`: its lift times the
  study's base rate, about 78.6 permille, which gives the ticket's
  "schema" P of 220.
- **The fold's order:** the criterion said "terms multiplied in
  ascending order"; ADR-0187 §2 (accepted) says 3568 folds each term in
  ascending `p`. `score` follows the ADR, and the criterion's
  parenthetical now says so. Every acceptance value is the same either
  way; a test holds a case where the order changes the floor.
- **A file both name counts as its resource even when the footprints
  don't list it.** Co-change adds paths after `predict` maps paths to
  resources, so `docs/ROADMAP.md` came in as a bare Markdown file (300)
  where its resource, `index:roadmap`, is `Append`. The first run on the
  ten tickets held 32 of 45 pairs apart this way and with folders at 100.
- **Priors not in the ticket:** any other file 200 and a folder 50, both
  unmeasured. And `Cargo.lock` is a new `Append` resource,
  `index:cargo-lock`, from the recount's "almost never conflicted"
  (docs/research/2923-studio-architecture.md §3.1). 3571's weights
  replace these; its ticket says so.
- `Resources.resources` is now `Resources.entries` (the file's key is
  still `resources`): clippy's `struct_field_names` applies at four
  fields.
- `footprint::read_ticket` is the lookup `footprint::run` had inline,
  for both commands.

Size: 1,176 counted lines (the estimate was about 900). The clean split
was `pair` and its holds alone, with the command, `--open` and `report`
after; the criteria need both, so it stayed one PR.

Follow-ups: none
Book: none, `xtask` is the repository's own tool and ships no public API
Skills: none, no schema, template, format or problem code changed
Guides: none, `docs/guides/` holds the game genres, and this is a repository tool
Coordinated: 3459 (it adds rows to docs/README.md; this ticket edits only the `tools/resources.ron` row)
No break: `xtask` is not published; nothing in the game reads it.
