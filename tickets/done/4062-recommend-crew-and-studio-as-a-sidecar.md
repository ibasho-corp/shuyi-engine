---
id: "4062"
title: "shuyi new, shuyi doctor, the install script and the install docs recommend Shuyi Crew and Shuyi Studio as a sidecar install, and the engine stops promising its Crew pin to games"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-20
touches: ["crates/cli/src/contract/new.rs", "crates/cli/src/contract/doctor.rs", "crates/cli/src/contract/doctor/sidecar.rs", "crates/xtask/src/siblings.rs", "site/static/install.sh", "site/static/install.ps1", "README.md", "site/content/learn/book/quick-start.md", "docs/crew-pins.md"]
---

# 4062 — The engine recommends Shuyi Crew and Shuyi Studio as a sidecar install

## Context

Nick, on 2026-12-20 ([`docs/decisions.md`](../../docs/decisions.md),
*Shuyi Crew and Shuyi Studio are a sidecar install the engine
recommends, never one it hands on*): "it should be we just recommend it
as a sidecar install, they shouldn't be tied together though, but on
shuyi new or cargo install shuyi engine it should tell them to use Shuyi
Crew / studio for best results".

Its rules:

- `D-2026-12-20.1`: the engine never hands Shuyi Crew on. No project
  reads its Shuyi Crew from the engine's pin or lock. A project installs
  it itself (`cargo install shuyi-crew`) and pins its own release.
  Developing the engine still requires Shuyi Crew at the engine's pin
  (ADR-0214 §1 and §3 stand).
- `D-2026-12-20.2`: Visions of Shuyi pins its own Shuyi Crew
  (`game#1483`, re-scoped in the game's repository).
- `D-2026-12-20.3`: `shuyi new`'s closing lines, an optional check of
  `shuyi doctor` (shown, never a failure), the last lines of the install
  script (`site/static/install.sh` and its PowerShell twin), and the
  install sections of the README, the `shuyi` crate's page and the
  website recommend Shuyi Crew and Shuyi Studio for best results, and
  say how to install them.

Cargo has no post-install step for a package, so `cargo install`
itself can't print anything. The install script and `shuyi setup` are
the install path the README gives, so they carry the message instead.

Two things in the repository say the opposite today:

- **ADR-0214 §2 and §5.** What the engine ships never *names* Shuyi
  Crew or Shuyi Studio. `cargo xtask check-siblings`
  ([`crates/xtask/src/siblings.rs`](../../crates/xtask/src/siblings.rs))
  fails any mention in `crates/` (but `crates/xtask/`) and `templates/`,
  and any sentence of `skills/` without its "If Shuyi Crew is installed,"
  opening. The decision narrows "never names" to "never needs": a
  recommendation may name them, and nothing may depend on them.
- **[`docs/crew-pins.md`](../../docs/crew-pins.md)**, *The pin*:
  "Projects that pin the engine read it there to run the same Shuyi
  Crew, so where it is and its form are a promise: a change to either is
  a `Breaking:` line." That promise ends.

## Nick input

None. The decision of 2026-12-20 settles where the recommendation shows
and that the game pins its own.

## Open questions

- Q1 [fact] What are Shuyi Crew's and Shuyi Studio's install commands?
  | default: `cargo install shuyi-crew --locked`, and Claude Code's plugin install from Shuyi Crew's marketplace
  | settled by doc: Shuyi Crew's `studio/README.md`, *Install* (`claude plugin install shuyi-studio --marketplace ibasho-corp/shuyi-crew`) and *In Codex* (`cargo install shuyi-crew --locked`), read 2026-12-20 at `v0.2.0`
- Q2 [fact] Does `shuyi setup` print a "next" step at its end?
  | default: no
  | settled by doc: `crates/cli/src/contract/doctor/setup.rs`, `main`, ends with "setup: done, every check of doctor passes" and names no next command, so it gains no line (Scope)
- Q3 [fact] Is the README the `shuyi` crate's crates.io page?
  | default: no
  | settled by doc: neither `crates/cli/Cargo.toml` (the package `shuyi-cli`, whose program is `shuyi`) nor `crates/shuyi/Cargo.toml` has a `readme`, and neither folder holds a README, so crates.io shows no page text for either
- Q4 [technical] (needs Q3) How does the `shuyi` crate's page carry the recommendation?
  | default: both manifests point `readme` at the root's `README.md`, which carries it
  | settled by agent: Scope's **In**, the README line
- Q5 [technical] Does `doctor`'s `shuyi-crew` row fill the check's `install` field?
  | default: no: the field is the command `shuyi setup` runs (its doc, in `crates/cli/schemas/doctor.output.json`), and setup never installs Shuyi Crew (Scope's **Out**); the row's `help` names the commands, as every other optional row's does
  | settled by agent: Scope's **In**, the doctor line, and the acceptance criterion
- Q6 [technical] Where does the text live, so that `check-siblings` allows an exact list?
  | default: one module, `crates/cli/src/contract/doctor/sidecar.rs`, holds the text, the doctor's check and their tests; `new` and `doctor` reach it by a path that names neither sibling, and the guard's allowed list is that one file
  | settled by agent: Scope's **In**, the `check-siblings` line; the install scripts, the README and the book are outside the folders the guard reads (`SHIPPED` in `crates/xtask/src/siblings.rs`), so they need no entry
- Q7 [fact] Does the skill pack carry the recommendation too?
  | default: no
  | settled by doc: `D-2026-12-20.3` names `shuyi new`, `shuyi doctor`, the install scripts and the install docs, not the pack

## Scope

**In:**

- A new ADR (`write-adr`) that amends ADR-0214 §2 and §5: shipped code
  may *recommend* Shuyi Crew and Shuyi Studio in the four places the
  decision names, and still never needs them (no Cargo edge, no
  behaviour that changes when they are or aren't installed beyond the
  doctor's optional line).
- `shuyi new`'s text output (`text` in
  [`crates/cli/src/contract/new.rs`](../../crates/cli/src/contract/new.rs)):
  one closing line or two, after the "the same game again" line. Only in
  the text for people: `--json` output and the MCP `new` tool's answer
  gain no field.
- `shuyi doctor`
  ([`crates/cli/src/contract/doctor.rs`](../../crates/cli/src/contract/doctor.rs)):
  one `optional` check, `shuyi-crew`, which passes with the found
  version (`shuyi-crew --version` through the `Probe`) and otherwise
  shows `--` with a help line naming the install commands (Q5: not the
  check's `install` field, which `shuyi setup` runs). It never sets
  `ok` to false and never brings `codes::TOOLCHAIN`.
- The install script's last lines (`site/static/install.sh` and the
  PowerShell script the README names, `install.ps1`), and `shuyi setup`'s
  closing text if it prints a "next" step.
- A short paragraph in the README's install section, and the website's
  quick start (`site/content/learn/book/quick-start.md`). The `shuyi`
  crate's crates.io page is the README: `crates/cli/Cargo.toml` and
  `crates/shuyi/Cargo.toml` gain `readme = "../../README.md"` (Q3, Q4).
- `cargo xtask check-siblings`: allow these mentions and keep failing
  any other. Use an exact list of allowed places, not a loosened word
  match: one file, `crates/cli/src/contract/doctor/sidecar.rs`, which
  holds the text, the doctor's check and their tests (Q6).
- `docs/crew-pins.md`: drop the promise to projects that pin the engine.
  The pin is the engine's alone, and a change to its place or form is
  no longer a `Breaking:` line.

**Out (do not do):**

- No Cargo edge from any shipped crate or template to `shuyi-crew`, and
  no download or install of Shuyi Crew by any engine command. The user
  installs it.
- No change to the engine's own pin, `cargo xtask crew`, the CI `crew`
  job or the watcher: developing the engine still requires Shuyi Crew.
- No text in `templates/`: a new game's files don't name Shuyi Crew
  (the closing lines are output, not files written).
- The game's side: `game#1483` is the game's, in its own repository.

The four places print a fixed text, so a new public type isn't
expected. The doctor's check is a row of the existing `checks` list.

**Estimated size:** about 500 lines (code 200, tests 180, docs 120).

## Implementation steps

1. Read Shuyi Crew's README (`ibasho-corp/shuyi-crew`) for its install
   command and Shuyi Studio's (the `shuyi-studio` plugin in its
   `studio/` folder). Write one recommendation text: what they are in
   one clause, "for best results", and the commands. Keep it in one
   place in `shuyi-cli` (a `const`) so the four outputs can't drift. The
   install script and the docs copy it, and a test compares them.
2. Write the ADR (next ADR number from `cargo xtask next-id adr`),
   amending ADR-0214 §2 and §5 and naming this ticket.
3. Add the closing lines to `new`'s `text`. Update its snapshot or
   tests.
4. Add the `shuyi-crew` optional check to `doctor`'s `checks`, with
   tests through the existing `Fake` probe: found and not found, and in
   both cases `ok` stays as the other checks make it.
5. Add the last lines to `install.sh` and `install.ps1`, and to `shuyi
   setup`'s closing text if it has one. Check the scripts' tests
   (`scripts/install-path-test.sh`) still pass.
6. Write the README's and the book's paragraph.
7. Teach `check-siblings` the allowed places: the recommendation
   `const`'s file, `doctor.rs`'s check, and the install scripts. Keep
   failing a mention anywhere else in `crates/` and `templates/`. Add
   tests for an allowed mention and a refused one.
8. Edit `docs/crew-pins.md`'s *The pin* as the Scope says.

## Acceptance criteria

- [x] `shuyi new` (text) ends with the recommendation. `shuyi new
      --json` and the MCP `new` answer are unchanged.
- [x] `shuyi doctor` shows `shuyi-crew` as `ok` with its version when it
      is on `PATH`, and as `--` with a help line naming the install
      commands when it isn't (Q5). A
      machine without it still passes `doctor`.
- [x] `install.sh` and `install.ps1` print the recommendation last.
- [x] The README's install section and the book's quick start carry it.
- [x] One text, in one place in `shuyi-cli`, with a test that holds the
      script and doc copies equal to it.
- [x] `cargo xtask check-siblings` passes with these mentions and fails
      a new mention elsewhere in `crates/` or `templates/` (tested).
- [x] The new ADR amends ADR-0214 §2 and §5. `docs/crew-pins.md` no
      longer promises the pin to projects.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `new`'s `text` ends with the recommendation; `doctor`'s check
  found and not found, `ok` unchanged by it; `check-siblings` allows the
  listed places and fails another.
- Snapshot / integration: the copies in the install scripts and the docs
  equal the `const`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

**What was done.**

- One text, `RECOMMENDATION`, in
  `crates/cli/src/contract/doctor/sidecar.rs`: "For best results, use
  Shuyi Crew and Shuyi Studio beside the engine", what each is in one
  clause, "no game needs them", then `cargo install shuyi-crew --locked`
  and `claude plugin install shuyi-studio --marketplace
  ibasho-corp/shuyi-crew` (Shuyi Crew's `studio/README.md`, Q1).
- `shuyi new`'s text ends with it, after a blank line; `--json` and the
  MCP `new` answer are unchanged (the text function is the command
  line's alone).
- `shuyi doctor`'s last row, `shuyi-crew`, optional: the first line of
  `shuyi-crew --version` when found, else `--` with the recommendation
  and both commands as its help. Tests: found, not found, and `doctor`'s
  verdict and `SH1003` the same with and without it, on a passing and a
  failing machine.
- `install.sh` and `install.ps1` print it last, line for line; a test
  holds both to it, and the README's and the book's copies (the prose as
  one paragraph, each command as a line).
- `README.md`'s install section and the book's quick start carry it.
  `shuyi-cli`'s and `shuyi`'s manifests set `readme = "../../README.md"`,
  so their crates.io pages are the README (Q3, Q4).
- `check-siblings` lets one file name them, `RECOMMENDS` in
  `crates/xtask/src/siblings.rs`; a test shows that a file beside it, its
  crate's `new.rs`, the same path in another crate and a template still
  fail.
- ADR-0248 amends ADR-0214 §2 and §5. `docs/crew-pins.md`'s *The pin*
  promises projects nothing, and a change to the pin's place or form is
  no `Breaking:` line. `AGENTS.md`'s *Sibling repositories*, the
  roadmap's Shuyi Crew paragraph and ticket 3448's rationale no longer
  say the engine never names it or that the game runs the engine's pin.

**Deviations.**

- `doctor`'s row names the commands in its `help`, not the check's
  `install` field (Q5): that field is what `shuyi setup` runs, as the
  contract's schema documents it, and the ticket's **Out** says no
  engine command installs Shuyi Crew. The acceptance criterion says so.
- The text, the doctor's check and their tests live in one new file,
  `doctor/sidecar.rs`, rather than in `new.rs` and `doctor.rs` (Q6), so
  the guard's list is one file and neither large file may name them.
- `shuyi setup` prints no "next" step, so it gained no line (Q2).
- The `shuyi` crate's page had no text (Q3): the two manifests' `readme`
  was added to give it one.
- The ticket lint read any edit of `docs/crew-pins.md` as a Crew pin
  move and asked for a new section ("the base has 3 sections and this
  has 3: a pin PR adds one"), so step 8 couldn't pass it. `check_kept`
  in `crates/xtask/src/crew/ledger.rs` now passes a ledger that keeps
  every section and adds none (only the words above the moves changed);
  a rewritten section still fails, a pin moved without a section still
  fails `crew-pin --check`, which holds the last section to the pin, and
  a `Crew pin:` PR must add its own section (`check_pin_pr`, as
  CodeRabbit's review asked). Tested in
  `a_pin_pr_keeps_the_bases_sections_and_moves_from_its_pin` and
  `a_pin_prs_other_files_are_fixes_its_rows_name`.
- The copies' test reads `site/static/install.sh` and `install.ps1`,
  which CI classed as site-only, so a push changing only them would have
  reused a run that never read them (`ci_reuse`'s guard,
  `the_paths_the_crates_name_are_code`, failed on it).
  `scripts/ci-changes.sh` now classes both as `code`, and
  `.github/workflows/changes.yml`'s comment lists them.
- The book's quick start went 59 words over its cap of 1,800 with the
  section; `tools/book-budget.ron` raises it to 1,860, its row saying
  why (the decision puts the text where the reader installs).

Behaviour: shuyi-cli: `shuyi doctor`'s answer (text, `--json` and the MCP `doctor` tool) gains a last row, `shuyi-crew`, optional: `ok` with its version when `shuyi-crew` is on `PATH`, else not `ok` with a help line; `doctor`'s own `ok`, code and exit are unchanged by it.
Behaviour: shuyi-cli: `shuyi new`'s text output (not `--json`, not the MCP answer) ends with a blank line and the recommendation.
Behaviour: shuyi-cli, shuyi: the crates' crates.io pages show the engine's README.

No break: no public item changed (`sidecar` is `pub(crate)`), and no schema.

Game: nothing to adopt, no game code reads `doctor`'s rows or `new`'s text (searched the game for `voice-model`, `same game again` and `shuyi doctor`: skills and docs only, and its pin ledger's row for #986 says no game test lists `doctor`'s checks); the game pins its own Shuyi Crew in game#1483, which does not wait on this PR.

Book: updated, `site/content/learn/book/quick-start.md`, *Shuyi Crew and Shuyi Studio*.

Skills: none, no schema, template, format or problem code changed, and the decision (`D-2026-12-20.3`) doesn't name the pack (Q7).

Guides: none, no new direction, module or move.

Follow-ups: none
