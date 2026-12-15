---
id: "3972"
title: A worker's required reading has a word budget a gate holds
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3945", "3946", "3947"]
nick_input: none
completed:
---

# 3972 — A worker's required reading has a word budget a gate holds

## Context

Found by the retro of PRs #838–#941 (2026-12-14). A session that works a
ticket reads these files whole before its first edit or its first push:

- `AGENTS.md`, which every Claude Code and Codex session loads (through
  `CLAUDE.md`);
- `.claude/skills/work-ticket/SKILL.md`, and the docs map
  `docs/README.md`, which its §0 step 1 says to read;
- `.claude/skills/run-gates/SKILL.md`, which `work-ticket` §4 runs
  before every push.

Their size in words (`wc -w`), at `d67df23f5` (the last retro's filing,
2026-12-04) and at `18d91cffd` (2026-12-14):

| File | 2026-12-04 | 2026-12-14 | Growth |
| --- | --- | --- | --- |
| `AGENTS.md` | 1,803 | 2,513 | +39% |
| `work-ticket` | 5,525 | 6,648 | +20% |
| `run-gates` | 7,302 | 7,892 | +8% |
| `docs/README.md` | 4,824 | 5,383 | +12% |
| Together | 19,454 | 22,436 | +15% |

(`git show d67df23f5:<file> | wc -w` against `wc -w <file>`.) Of
`AGENTS.md`'s 710 new words, 368 are the new *Sibling repositories*
section and 342 the *Environment* section's growth (306 to 648 words);
its commits are #841, #867, #882, #890, #896, #906 and #917 (`git log
--since=2026-12-04 -- AGENTS.md`). `tickets/README.md` grew from 2,884
to 3,272 too, but `work-ticket` §1 says it needn't be read whole.

Three open tickets cut the text, and none keeps it cut:

- **3945** cuts `AGENTS.md` (*Environment* to about 200 words, *Sibling
  repositories* to about 100, moving the rest to the homes it names) and
  makes `work-ticket` §0 look up the docs map's rows instead of reading
  it whole.
- **3946** splits `run-gates` to at most 1,500 words, its CI-job
  reproductions read on demand.
- **3947** gives each rule of the workflow skills one home, which cuts
  `work-ticket`.

Without a guard the files grow back as they grew this window: each PR
adds a paragraph its own change needs, and no check sees the total
(`AGENTS.md` rule 14: a fix leaves a guard). This ticket is that guard,
set on the cut text, so it waits for the three cuts. Whether the
*Sibling repositories* section moves to `docs/` is 3945's (it keeps
about 100 words of it in `AGENTS.md`), not this ticket's.

**From 3513 (done):** `tools/context-budget.ron` and `cargo xtask
check-context` (CI's `tickets` job and the `tickets' checks` gate,
ADR-0220) already cap these files: `AGENTS.md`, `CLAUDE.md`,
`docs/README.md`, `tickets/README.md`, and the `SKILL.md` of
`work-ticket`, `run-gates`, `write-ticket` and `document`, in bytes with
CRLF read as LF, each at its size times 1.05 rounded up to the next 100,
with a total. A cap left more than 5 % above its file fails where the PR
changed the file or the cap. Build on it, not on a second budget: what
this ticket adds is the `Reading:` line a raised cap needs, and
`check-context` in `--fast`. Rewrite the scope below for that before the
code (`work-ticket` §0.3), keeping ADR-0220's unit (bytes), or
superseding it with an ADR that says why words.

## Nick input

None.

## Scope

**In:**
- **`tools/reading-budget.ron`**: each file a worker reads whole, with
  why (which step of which skill or harness loads it) and its budget in
  words, and a budget for their total. The files are those the skills
  name as read whole (3945, 3946 and 3947 are done; since 3945,
  `work-ticket` §0 reads only the docs map's rows): at least
  `AGENTS.md`, `CLAUDE.md`, `work-ticket`'s and `run-gates`'
  `SKILL.md`; `docs/README.md` only if `work-ticket` still reads it
  whole. Re-read `work-ticket` §0–§6 and the harness files
  (`CLAUDE.md`, `.codex/config.toml`) for the list; a file read only on
  demand (a reference file of 3946, a skill a task may load) is not on
  it.
- **Words** are counted as `wc -w` counts them in the C locale: runs of
  characters between ASCII whitespace (`str::split_ascii_whitespace`),
  in the whole file, front matter included.
- **The file's shape**: `(total: <words>, files: [(path: "…", why:
  "…", budget: <words>)])`, read with `deny_unknown_fields`, as
  `tools/line-budget.ron` is read.
- **`cargo xtask reading-budget`** (a new command, in `usage.txt`):
  - fails a file over its budget, and the total over its budget,
    naming the file, its count and its budget;
  - fails a budget more than 100 words above its file's count, and the
    total more than 100 above the files' sum, so a cut lowers the budget
    in the same PR (the failure names the number to write);
  - with `--base <rev> --pr-branch <branch> --pr-title <title>` (as
    `docs-rules` takes them), fails a budget raised from the base's
    unless the PR's done ticket has a `Reading:` line in its completion
    notes saying why the text must be read by every worker. It reads the
    PR's ticket and its notes as `docs_rules` does
    (`docs_rules::ticket_text`, `crates/xtask/src/docs_rules.rs:388`).
    A file new to the list counts as raised (more to read); a lowered
    budget or a removed file passes. A PR whose title names no ticket
    can't raise a budget: the failure says so.
  - The failure says what to do: move the detail to the home the docs
    map names and point to it, or raise the budget with a `Reading:`
    line. The file's header comment says the same; no skill gains a
    paragraph for it.
- **Where it runs:** a fast gate in `crates/xtask/src/gates.rs`'s
  `GATES` (`.fast(Fast::Yes)`: it reads a few files), and a step of
  CI's `tickets` job with the PR's base, branch and title, beside
  `docs-rules`.
- **The first budgets:** each file's count when this lands, rounded up
  to a multiple of 100 words (1,400 stays 1,400); the total is the sum
  of the files' counts, rounded up the same way, not the sum of their
  budgets (which could be more than 100 above the counts). `CLAUDE.md` is its own entry (it imports
  `AGENTS.md`, which is counted once, as its own entry).
- A row of `docs/README.md` for the budget file, if the `document`
  skill's map asks for one.

**Out (do not do):**
- Cutting any of the files: 3945, 3946 and 3947. If one of them has
  left a file longer than its own acceptance says, that is its bug, not
  a budget to set high.
- A budget for every skill or doc: only the text every worker reads.
- Counting tokens instead of words.

## Implementation steps

1. Confirm 3945, 3946 and 3947 are in `tickets/done/`; read
   `work-ticket` and the harness files for the list of files read whole.
2. `crates/xtask/src/reading_budget.rs`: read `tools/reading-budget.ron`
   (serde, `deny_unknown_fields`), count each file, check the budgets
   and the 100-word slack; then the `--base` comparison and the
   `Reading:` line. Wire it in `main.rs`, `usage.txt` and `GATES`.
3. Write `tools/reading-budget.ron` with the first budgets and a header
   saying what the file is, how words are counted and how a budget is
   raised.
4. Add the step to CI's `tickets` job; `cargo xtask check-workflows`.
5. Run it, then `cargo xtask gates --fast`.

## Acceptance criteria

- [ ] `cargo xtask reading-budget` passes on `main` and fails, naming
      the file, when 101 words are added to any listed file (a test, on
      fixture files).
- [ ] It fails a budget more than 100 words above its file's count, and
      names the number to write (a test).
- [ ] With `--base`, a raised budget fails without a `Reading:` line in
      the PR's done ticket and passes with one (tests).
- [ ] The listed files are each read whole by a step the file's entry
      names, and their total is at most 22,436 words (2026-12-14's).
- [ ] `gates --fast` runs it, and CI's `tickets` job runs it with the
      PR's base, branch and title.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the word count against `wc -w`'s rule (tabs, newlines, a
  Markdown table, front matter); over budget; slack over 100; a total
  over budget; a raised budget with and without a `Reading:` line.
- Unit: `tools/reading-budget.ron` parses, and each listed file exists.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
