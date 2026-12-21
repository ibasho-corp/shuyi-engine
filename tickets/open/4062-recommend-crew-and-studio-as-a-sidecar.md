---
id: "4062"
title: "shuyi new, shuyi doctor, the install script and the install docs recommend Shuyi Crew and Shuyi Studio as a sidecar install, and the engine stops promising its Crew pin to games"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/new.rs", "crates/cli/src/contract/doctor.rs", "crates/xtask/src/siblings.rs", "site/static/install.sh", "docs/crew-pins.md"]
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
  shows `--` with an `install:` line. It never sets `ok` to false and
  never brings `codes::TOOLCHAIN`.
- The install script's last lines (`site/static/install.sh` and the
  PowerShell script the README names, `install.ps1`), and `shuyi setup`'s
  closing text if it prints a "next" step.
- A short paragraph in the README's install section (which is the
  `shuyi` crate's crates.io page if `crates/cli/Cargo.toml`'s `readme`
  points there; otherwise that page too) and the website's quick start
  (`site/content/learn/book/`).
- `cargo xtask check-siblings`: allow these mentions and keep failing
  any other. Use an exact list of allowed places, not a loosened word
  match.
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

- [ ] `shuyi new` (text) ends with the recommendation. `shuyi new
      --json` and the MCP `new` answer are unchanged.
- [ ] `shuyi doctor` shows `shuyi-crew` as `ok` with its version when it
      is on `PATH`, and as `--` with an install line when it isn't. A
      machine without it still passes `doctor`.
- [ ] `install.sh` and `install.ps1` print the recommendation last.
- [ ] The README's install section and the book's quick start carry it.
- [ ] One text, in one place in `shuyi-cli`, with a test that holds the
      script and doc copies equal to it.
- [ ] `cargo xtask check-siblings` passes with these mentions and fails
      a new mention elsewhere in `crates/` or `templates/` (tested).
- [ ] The new ADR amends ADR-0214 §2 and §5. `docs/crew-pins.md` no
      longer promises the pin to projects.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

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
