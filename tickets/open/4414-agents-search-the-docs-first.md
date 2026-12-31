---
id: "4414"
title: "A new game's agent is sent to shuyi docs and the docs' index, never to one 400,000-byte file, and the eval counts what it read before its first edit"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4071", "4072", "4413"]
nick_input: none
completed:
touches: ["templates/shuyi-default/base/AGENTS.md", "crates/cli/src/contract/new.rs", "crates/cli/src/contract/new/tests.rs", "site/content/learn/book/tools-for-agents.md", "site/llms-header.md", "README.md", "docs/templates.md", "crates/xtask/src/eval/agent.rs", "crates/xtask/src/eval/run.rs", "evals/README.md"]
---

# 4414 — A new game's agent searches the docs first

## Context

Nick, 2026-12-31: "100,000 pre-fill is too much, we should be partitioning
and having search strategies better than this". 4413 made the index and the
topics' files. This ticket stops pointing agents at `llms-full.txt`. It waits
for 4071 (plain questions find the right page) and 4072 (what `docs` finds,
it opens), because they make the search good enough to be the way in.

What names the big file today:
- `engine_docs` (`crates/cli/src/contract/new.rs:405`), which writes the docs
  list of a new game's `AGENTS.md`: for a release,
  `v<x.y>/llms-full.txt`; for `main`, `llms.txt` and `llms-full.txt`.
- `site/content/learn/book/tools-for-agents.md:383`, and the
  `{{engine.docs}}` row of `docs/templates.md`.
- `llms.txt`'s sentence that a game on a release reads its version's copy
  (`llms_txt`, `crates/xtask/src/llms.rs`).

**A game on a release must not be sent to `llms.txt`:** that index follows
`main`, and no release has a frozen one. `cargo shuyi docs` answers from the
docs of the engine the game pins (ADR-0154), so it is the right pointer.

**What is known of what agents read.** In the two release smoke runs
(`evals/smoke/91fefa9b.md`, `evals/smoke/0.1.1.md`) the agent read 0 bytes of
the docs, and opened the engine's source in 23 and 17 calls. So fewer bytes of docs
alone is no success: the source reads are counted beside them.

## Nick input

None.

## Scope

**In:**
- **`engine_docs`** names no `llms-full.txt`: for `main`, `llms.txt` alone
  ("the docs' index, a file per topic"); for a release, the book's Markdown
  and the guides at its tag, as today.
- **The `docs` line of the game's `AGENTS.md`**
  (`templates/shuyi-default/base/AGENTS.md`, *Looking things up*) also says
  that `docs --read <path>` opens what it found, and the introduction's
  sentence above the list says to search before opening a link. The file
  stays within `AGENTS_WORDS`.
- **The same in words** in *Tools for agents*, `docs/templates.md`,
  `llms.txt`'s sentence for a game on a release, and step 3 of the header's
  agent block, with the README's copy of it (`cargo xtask check-readme`).
- **Two counts in the eval's record** (`Stream` and `record`,
  `crates/xtask/src/eval/`): `docs_bytes_before_edit` and
  `source_bytes_before_edit`, the bytes of the tool results the agent got
  before its first successful edit of a file. Docs are a `docs` call, a
  `shuyi://` or `skill://` read, and a fetch from the engine's site; source
  is a call whose input names cargo's checkout. An adapter that can't count
  them leaves `null`. `evals/README.md` says what they are.
- **The questions reach the right topic:** a test in xtask over
  `evals/discovery.ron` (4071's table; no second list). For each case
  answered by a page in a part, the parts' `title` and `answers` lines are
  ranked by `shuyi-cli`'s own `Index`, and the case passes when its part is
  in the first three. It prints the misses, and the bytes of the index and
  that part: what one right pick costs, not a wrong pick before it. Words missing from an `answers` line are added
  there.
- **Either order with 3745:** if 3745 is done, the `docs` line is in its
  *Before you write code*: change it there; if not, change it where it is,
  and 3745 moves it.

**Out (do not do):**
- Removing `llms-full.txt`, or changing a released copy (4413 says why it
  stays).
- The search itself: 4071 and 4072.
- A new eval, or a run on Nick's machine. The agent eval runs in CI on
  `main`, before the MVP and each minor or major release
  (`docs/releasing.md`), and fills the counts.

**Estimated size:** about 380 lines (code 130, tests 160, docs 90).

## Implementation steps

1. `engine_docs`, its tests in `new/tests.rs`, and the template's
   `AGENTS.md`; bless `shuyi-cli`'s `plans.golden`.
2. The pages and the header listed in the scope.
3. `ClaudeCode::read` counts from the `tool_use` and `tool_result` events,
   with a fixture stream; `record` writes both fields.
4. The test over `evals/discovery.ron`.

## Acceptance criteria

- [ ] A new game's `AGENTS.md` names no `llms-full.txt`, for `main`, a
      release, a commit and a checkout; a release's names no file that
      follows `main`.
- [ ] `git grep llms-full.txt` finds no text that tells an agent to read it,
      outside history, ADRs and `tickets/done`.
- [ ] A fixture stream with two `docs` calls, a source read, an edit and a
      third `docs` call records the first two calls' bytes and the source's;
      one with no edit records all of them.
- [ ] At least 9 in 10 of the cases reach their part in the first three
      lines, and the test fails below that. The notes give the figure.
- [ ] In no case do the index and the right part pass 50,000 bytes, against the 435,143 of
      `llms.txt` and `llms-full.txt` on 2026-12-31.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `engine_docs` for each engine; the two counts.
- Integration: the cases of `evals/discovery.ron` over the parts' lines.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
