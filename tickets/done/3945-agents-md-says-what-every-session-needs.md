---
id: "3945"
title: AGENTS.md keeps what every session needs, and each task reads its docs when it needs them
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 3945 — AGENTS.md keeps what every session needs

## Context

An audit of the repository's agent harness on 2026-12-13, against
Anthropic's *Unhobbling agent harnesses* (claude.dev, 2026-12-08) and the
`claude-api` skill's `prompt-audit` guide. Every Claude Code and Codex
session loads `AGENTS.md` whole (2,453 words, through `CLAUDE.md`), and
then reads a fixed list before its task starts:

- `AGENTS.md` lines 9–10: "Read `README.md`, then `docs/ROADMAP.md`":
  2,960 + 23,369 words, in every session. The docs map itself says
  sessions read the roadmap "only to choose a ticket", and `work-ticket`
  §0 says it needn't be read whole even for that. The two contradict.
- `work-ticket` §0 step 1: "Read `AGENTS.md` and `docs/README.md`".
  `AGENTS.md` is already in context. The map is 5,310 words and a task
  needs one to three of its rows. Its per-block table then names a fixed
  set of book chapters and ADRs, which `cargo xtask adrs-for <path>`
  (the next step) finds for the files actually changed.
- Rows 35, 36 and 152 of `docs/README.md` are about 1,100 words of
  how-to (tutorial steps, shortcodes, the code pad) whose declared home
  is `site/README.md`. The map's own rule 1 ("One home") says a pointer
  never carries detail that could drift.
- *Environment* is 608 words, a quarter of the file. Most of it
  describes automation the agent never acts on: the post-commit merge
  split, NTFS compression, trimming idle targets, the guard's full
  refusal list (the guard names the allowed form when it refuses, and
  the list drifts with each new refusal: 3939 added one). The GNU, MSYS2
  and `--locked` facts are also in `run-gates`' *Environment facts*.
- Task-only process always loaded: the skill-loader sync and its
  no-symlink aside (lines 23–30, 40–46), the `crew#` id syntax,
  `moved-tickets.ron`, ticket-command versioning and the 3772/3775 pin
  plan (*Sibling repositories*, about 450 words), the carve history and
  `blocked_by` spelling (*Working with the game repository*), the
  model-pair rule (lines 19–21, which `tickets/README.md` holds), the
  `pr-size`/`pr-title` hook bullet (which `work-ticket` §6 covers for
  harnesses without hooks), and CI's scanner inventory in rule 6.
- Rule 11 (no bare `@word` on GitHub) is restated in `work-ticket`,
  `write-ticket` and `sonar-fix`; 3948 gives it a guard.
- Nothing says what to do when the task or the setup is broken (a
  missing tool, a failed credential, a tool that fails silently, a
  ticket that contradicts the code). Sessions that run unattended work
  around it silently or stall; the post recommends a stated way to
  report it.

The audit found no capitalised boosters and judged every hard rule a
real boundary. Nothing here removes a rule: rules move to the one place
they are needed, keep their why, and lose their copies.

## Nick input

None. The rules themselves (one ticket = one PR, the layers, licenses,
no upstream PRs, the guard) are kept word for word or moved with their
why; only their copies and the automation's descriptions go.

## Scope

**In:**
- `AGENTS.md`:
  - Lines 9–10 become a pointer: what the engine is (`README.md`); the
    plan in product terms (`docs/ROADMAP.md`), read for a product
    question; `cargo xtask tickets ready` reads its order.
  - *Environment* to about 200 words: the machine (Windows, GNU, MSYS2
    on `PATH`, no MSVC because it isn't installed) in one line with a
    pointer to `run-gates`' *Environment facts*, which gets the
    `winget`/`pacman` lines; the one-time `core.hooksPath` setup, the
    WIP push form and "never `--no-verify`"; the guard in two sentences
    (it reads every shell command; its refusal names the allowed form)
    plus the hooks-off fallback list, which only `AGENTS.md` can say;
    "never run mutation testing locally"; the toolchain pin's skill.
    The hook, trim and compression mechanics move to `run-gates`
    (*Hooks*), where they are already partly written.
  - *Sibling repositories* to about 100 words: what Shuyi Crew is, the
    rule (required to develop, optional to use) with its why and its
    decision, `check-siblings` holding the shipped side, and that rule
    12 doesn't cover our own projects. The `crew#` syntax and
    `moved-tickets.ron` move to `write-ticket`; ticket-command
    versioning stays in `docs/ticket-commands.md`; the pin-plan sentence
    goes (3772 and 3775 hold it).
  - *Working with the game repository*: keep the pin and the
    `Breaking:` line, and how to read a four-digit id and "game
    ADR-NNNN"; move the `blocked_by` spelling to `write-ticket`; the
    carve history becomes "Origins: `docs/carve.md`".
  - *Shared instructions and skills* to two sentences; the model-pair
    lines become one line pointing to `tickets/README.md`'s *Model and
    effort guidance*, which holds them.
  - Rule 6 keeps the boundary and its why, about 50 words, and points
    to `run-gates` and `sonar-triage` for the scanners.
  - Delete the `pr-size`/`pr-title` hook bullet (`work-ticket` §6
    keeps the step for harnesses without hooks).
  - Add a short paragraph: when the task or the setup is broken, stop
    that step, report the exact command and error to the user, and
    write it into the ticket's completion notes or a new ticket
    (`write-ticket`) as evidence. A broken setup is never a reason to
    route around a gate.
- `work-ticket` §0: drop "Read `AGENTS.md`"; "read the docs map" becomes
  "look up the map's rows for what you will change"; `adrs-for` is the
  required ADR step; the block table is where to start in an area new
  to you.
- `docs/README.md`: the per-block table is reworded as that starting
  point; rows 35, 36 and 152 (and any row over about 80 words) keep
  their fact, home and trigger, and their mechanism moves to the home
  they already cite.
- `work-ticket`, `write-ticket`, `sonar-fix`: rule 11 cited by number,
  not restated.

- **Either order with 3949:** if 3949 is done, the model-pair lines
  are already a pointer to `tickets/README.md`; keep it. If not, make
  them that pointer here.
- **From 3947 (done):** `write-ticket`'s *Check the dependency chain*
  holds the `crew#`/`game#` spelling (*Another repository's ids*):
  delete it from `AGENTS.md` and point there.
- **Either order with 3950:** if 3950 is done, keep its wording of the
  `pr-size` hook's reason wherever this moves it; if not, nothing to do.

**Out (do not do):**
- Changing any rule's meaning, or any gate.
- The workflow skills' own process (3947) and `run-gates`' structure
  (3946), beyond receiving the text moved here.
- The game's template `AGENTS.md` (3792).

## Implementation steps

1. Measure: `AGENTS.md`'s words per section, and the docs map's rows by
   length. Write the numbers in the completion notes.
2. Edit `AGENTS.md` section by section as the Scope says; for each
   piece moved, add it to its new home in the same commit, and grep
   that the new home didn't already say it.
3. Edit `work-ticket` §0 and the docs map.
4. `cargo xtask check-docs`, `cargo xtask docs-rules`,
   `cargo xtask check-links`, the ticket lint and
   `pwsh -File scripts/sync-agent-skills.ps1 -Check`.
5. Measure again; write before and after in the completion notes.

## Acceptance criteria

- [x] `AGENTS.md` is at most 1,400 words and still states every hard
      rule, each with its why or its decision link.
- [x] No always-loaded text tells a session to read `docs/ROADMAP.md`
      or the whole docs map.
- [x] Every fact moved out of `AGENTS.md` is in exactly one home, which
      `AGENTS.md` or the docs map points to.
- [x] `AGENTS.md` says what to do when the task or the setup is broken.
- [x] The docs map has no row over about 80 words.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- The docs gates above (`check-docs`, `docs-rules`, `check-links`) and
  the skill-loader check. No code changes.

## Completion notes

Measured with `wc -w`, and per section by words between headings:

| | Before | After |
| --- | --- | --- |
| `AGENTS.md` | 2,513 | 1,395 |
| intro | 81 | 97 |
| *Shared instructions and skills* | 263 | 55 |
| *Who decides what* | 70 | 70 |
| *Hard rules* | 803 | 715 |
| *When the task or the setup is broken* | (none) | 56 |
| *Working with the game repository* | 260 | 130 |
| *Sibling repositories* | 365 | 73 |
| *Environment* | 646 | 165 |
| `docs/README.md` | 5,383 | 4,733 |
| its longest row (words, pipes left out) | 284 (the box pusher) | 83 |
| its rows over 80 words | 10 | 2 (82 and 83) |

What moved where, each piece grepped first in its new home:

- The hook mechanics (pre-push, post-commit, post-checkout), the WIP
  push and the guard's harness wiring and gaps: `run-gates`' new
  `reference/hooks.md`, built from the paragraph that was in its
  `SKILL.md`, which now points there under *Hooks and scanners* (3513
  caps `SKILL.md` at 8,000 bytes). The compression and the trim were
  already in its `build-folders.md`.
- The `winget`/`pacman` lines, `cargo-binstall` and `setup-linux.sh`:
  `run-gates`' new `reference/setup.md`.
- Zizmor, CodeQL, SonarCloud and the `// NOSONAR` rule: *Scanners* in
  `run-gates`' `reference/coverage.md` (zizmor's `.github/zizmor.yml`
  rule had no home but `AGENTS.md`).
- The guard's full refusal list: its crate doc (`crates/guard/src/lib.rs`)
  already held it; `README.md`'s guard row now points there.
- The skill-loader sync and its no-symlink aside: the `document` skill,
  step 6.
- The model pairs: `tickets/README.md`'s *Model and effort guidance*,
  which already held them (3949 not done: made the pointer here).
- The `crew#`/`game#`/`engine#` spelling, `moved-tickets.ron`, and a
  request from Shuyi Crew: `write-ticket`. 3947 landed first with
  *Another repository's ids*; this PR keeps that bullet, adds that a
  `crew#` id may be a blocker (ADR-0214 §4), and drops the stale "never a
  blocker" one.
- The carve's study links and the game's `cargo xtask engine`:
  `docs/carve.md`. The web build's `wasm-bindgen` fact:
  `crates/cli/web/README.md`.
- The Shuyi Crew install: `docs/crew-pins.md` already held it. Ticket
  commands' versioning: `docs/ticket-commands.md` (the map's row). The
  pin-plan sentence went (3772 and 3775 hold it). The shared settings:
  the map's MCP row already held them.
- The `pr-size`/`pr-title` hook bullet: deleted. 3950, done first,
  reworded it; this PR's merge of `main` kept it deleted, as agreed, and
  3950's reason lives in `work-ticket` §3 (§6 has `pr-title`).

Deviations:

- `write-ticket`'s bullet "A `crew#NNNN` id is never a blocker
  (ADR-0210)" was stale since ADR-0214 §4; the moved spelling replaces
  it with what holds.
- Rule 6 and rule 14 dropped their copies of process (the local gate
  commands, the scanner inventory, the `Guard:` line's lint) for
  pointers; each rule keeps its boundary and its why.
- The map's *What each task reads* is now *Where to start*; `retro` and
  2844 name it so. Open tickets whose steps edit or cite moved text
  (2782, 3058, 3330, 3332, 3333, 3725 on `wasm-bindgen`; 3776, 3779,
  3780, 3962 on the hooks; 3956 on the guard's list; 3775 on the pin;
  3972's clause) now name the new homes. 3947 and 3950 (both done
  before this one) and 3949 settle their clauses naming this ticket on
  their own branches (agreed with each).
- The map's site row links the shortcodes folder, as `check-docs` asked
  once the book's rows stopped linking each shortcode.

Book: none, no public item, operation or format changed; this is the
repository's own process.
Skills: none, no schema, template, format or problem code changed (only
this repository's `.claude/skills/`).
Guides: none needed, no direction, module or move added.

Coordinated: told 3513, 3783, 3792, 3796, 3818, 3947, 3949, 3950 and 3951 (`cargo xtask tickets peers`).
Coordinated: 3950 (AGENTS.md's pr-size bullet: 3950, done first, reworded it, and this PR keeps it deleted; the reason lives in `work-ticket` §3)
Coordinated: 3947 (both wrote `write-ticket`'s sibling-id spelling; 3947 landed first, and this PR keeps its bullet, completed)
Coordinated: 3948 (rule 11's copies in `write-ticket`, `sonar-fix` and `work-ticket` §6: this PR already cites it by number)
Coordinated: 3949 (`AGENTS.md`'s model-pair lines are one pointer to `tickets/README.md` in both PRs; on a conflict keep the pointer. 3949 settles its own clause naming 3945)
Coordinated: 3982 (landed first: its post-checkout clause left `AGENTS.md` at this PR's merge of `main`, and `reference/hooks.md`'s post-checkout bullet says the hook seeds `target/`; the detail is in its `build-folders.md`)
Coordinated: 3980 (its `mingw-w64-x86_64-lld` and the sentence on linking with lld go in `run-gates`' `reference/setup.md`; if it lands first, this PR's merge of `main` moves them there from AGENTS.md)
Coordinated: 3975 (#974 changes when `setup-linux.sh` sets the hooks; if it lands first, this PR's merge of `main` words `reference/setup.md`'s and `reference/hooks.md`'s lines as "sets the hooks, unless the clone has its own, which it keeps and names"; if this lands first, 3975 fixes them)
Coordinated: 3513 (landed first: its generated table of gates kept, its short hooks paragraph replaced by this PR's pointer to `reference/hooks.md`; the caps of `AGENTS.md` (10,900), `docs/README.md` (43,000) and the total (150,700) lowered to what `check-context` printed. The `document` skill's sync step was shortened to fit its 3,000-byte cap, the no-symlinks note moving to `scripts/sync-agent-skills.ps1`'s header)

Follow-ups: none
