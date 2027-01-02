---
id: "4907"
title: "A new game starts light, and `shuyi add ship` brings the release files and the strict checks when the game is worth keeping"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 4907 — A new game starts light, and `shuyi add ship` brings the release files and the strict checks when the game is worth keeping

> **For 0.3.0** (Nick, 2027-01-01, `docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md).

## Context

In the video nobody asked about code, tests or rules in two hours, only for
looks, numbers and content (`docs/research/first-hour.md`). In our last
recorded run (`evals/smoke/0.1.1.md`), 39 % of an agent's time came after
the first look at its game, on tests, lint and exports, and 55 % of the lines
it wrote were not the game. In the trial, clippy gave 158 warnings on a
working game: 98 on number casts and 39 on one-letter names. None was a bug.

The rules pay from about the fifth change on, when old things start to
break: in our own trial of the same prompt in three.js, six changes left
three faults nobody had seen. So the rules arrive later, by one command.

## Nick input

**Decision:** may a new game start without the release files and the strict
checks, and get them when its author says it is worth keeping? Recommended:
yes. A game that exists changes nothing, and `shuyi new --set ship=yes`
starts as today.

## Scope

**In:**
- A question `ship` in the template, `no` by default, and a part `ship`
  holding what moves: `.github/`, `work/`, `decisions/`, the strict lints, and the sections of `AGENTS.md` about gates, saves, the
  backlog and tags.
- `shuyi add ship`, which adds that part to a game made without it.
- A light `AGENTS.md` that says to play first.

**Out (do not do):**
- The engine's own gates, which stay as they are.
- Changing a game that is already made.
- `deny(unsafe_code)`, clippy's default list, actions instead of keys, and
  fixed steps with seeded luck: a light game keeps all four.

**Estimated size:** about 900 lines (code 350, tests 250, docs 300).

## Implementation steps

1. `templates/shuyi-default/template.ron`: the question `ship` (`yes`, `no`, default `no`) and the part `ship` (`files: "ship"`, `requires: ["base"]`, when `ship` or `private-files` is `yes`, since private files need the workflows).
2. `git mv` `.github/`, `work/` and `decisions/` from `base/` to `ship/`. `.devcontainer/` stays: a cloud machine sets itself up from it. The grid stage's own workflow stays with the stage.
3. `base/Cargo.toml.tmpl`: take out `missing_docs`, `pedantic`, `unwrap_used` and `expect_used`, and put them in `ship/Cargo.toml.tmpl`. There, allow `cast_precision_loss`, `cast_possible_truncation`, `cast_sign_loss`, `cast_possible_wrap`, `cast_lossless` and `many_single_char_names`. The grid stage's rules crate turns the cast lints on again in its `lib.rs`.
4. `base/AGENTS.md`: replace *The gates* with *Play first*:
   > Get something moving, look at it, change it. One thing to do and one way to lose, before a second mechanic. The first play waits for nothing: no account, key, payment or server, and no scenario, test or doc comment. It has music, a sound for each event, a score and a way to start over, asked for or not. While the developer plays it, play it once to its goal yourself (`--pilot`), and say so if the goal can't be reached.
   >
   > When a request can be read two ways, say in one line how you read it, and build that. End each answer with what can be played now and what is still being made. A number the developer set is theirs: change it only when asked.
   >
   > Commit each version the developer plays. From the second request on, add one scenario to `play.ron` for each thing asked for, also for a thing taken out. Before you hand a version over, `cargo shuyi check`, `cargo clippy` and `cargo shuyi verify` pass; if one fails, say which. When the developer wants to keep, share widely or release the game, run `cargo shuyi add ship`.

   Move *The gates*, *Saves*, *The backlog and the decisions* and the tag rules to `ship/AGENTS.md`.
5. `base/crates/game/tests/it/main.rs`: delete the two tests that pin the title's rows, which break when the title is redrawn.
6. `crates/cli/src/contract/add/ship.rs`, modelled on `add/rules.rs`: write the missing files, merge the lints with `toml_edit`, append the sections, record the answer, and never overwrite. A second run says nothing changed. Document it in `docs/contract.md`.
7. `crates/cli/src/template/tests.rs`: `AGENTS_WORDS` becomes 650 for a light game and stays 1,200 with `ship=yes`.
8. `.github/workflows/ci.yml`, job `templates`: today's legs pass `--set ship=yes`. A new light leg runs `check` and clippy, then `add ship`, then every gate.
9. `crates/cli/src/contract/new.rs`: the text says to commit, and nothing makes a repository (only `crates/cli/src/repos.rs` runs `git init`). Run `git init -b main` when the new folder is in none; without git, warn and go on. Test both.
10. The light `check` warns on a tracked file over 50 MB, with a planted file as its test.
11. Bless `plans.golden`, and update the `shuyi-new-game` and `shuyi-gates` skills.

## Acceptance criteria

- [ ] `shuyi new` then `add ship` gives the same files, byte for byte, as `shuyi new --set ship=yes` (test).
- [ ] A light `blank` game has at most 35 files, and its `AGENTS.md` at most 650 words (tests).
- [ ] A planted `as` cast fails clippy in the grid stage's rules crate and not in its game crate.
- [ ] The light CI leg passes before and after `add ship`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `add ship` on a light game, twice, and over an edited file.
- Integration: the byte-for-byte test and the light CI leg.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
