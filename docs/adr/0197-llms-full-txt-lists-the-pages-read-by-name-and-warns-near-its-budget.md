# ADR-0197: llms-full.txt lists the pages read by name, the problem codes, and warns within a margin of its budget

- **Status:** Accepted
- **Date:** 2026-12-04
- **Related tickets:** 2876 (this), 2808 (`llms-full.txt` and its
  budget), 2823 (ADR-0090), 2509 (the problem codes), 3580 (a red `main`)
- **Amends:** ADR-0090 §5 (`llms-full.txt` lists the problem codes' pages
  rather than holding them)
- **Governs:** `crates/xtask/src/llms.rs`, `site/errors.sh`

## Context

`llms-full.txt` is every Learn page an agent needs in one file, under
`FULL_BUDGET_BYTES`: 400 000 bytes, about 100 000 tokens (2808). The
budget keeps the file an agent reads first small enough to read whole
and still have room to work in its context. ADR-0090 §5 says what the
file leaves out: the book's projects, and the pages and passages for a
newcomer to programming, to making games or to Rust. It "takes every
page it takes today", the problem codes' pages among them.

On 2026-12-04 three book PRs merged close together, each under the
budget on its own base, and left `main` at 401 167 bytes. Every open PR's
`site` job failed until it was fixed. The file had grown from 104 400
bytes (2026-10-28) in five weeks, and it sat a few hundred bytes under
the budget with nothing saying so.

The 54 problem codes' pages were 46 469 bytes of it. Each is what `cargo
shuyi explain <code>` prints (`site/errors.sh` writes them from
`crates/cli/errors/`), and an agent reads one through the MCP server's
`explain` tool when an answer carries its code. The file held, whole,
text that the agent's own tools give it by name, and that grows with
each new code.

## Decision

1. **A section read by name.** A Learn section whose `_index.md` sets
   `extra.lookup = true` keeps its own page in `llms-full.txt`, followed
   by a list of its pages, each title linked to its twin, in `llms.txt`'s
   order. Its pages keep their twins and their `llms.txt` lines. The
   file's first lines, and `llms.txt`'s sentence about it, say so.
   `site/errors.sh` sets it on the problem codes' section; a test reads
   the script for it.
2. **A margin.** `FULL_MARGIN_BYTES`, 20 000 bytes (about one chapter):
   when the file is under its budget by less than that, `cargo xtask
   llms` warns, and on GitHub Actions the warning is an annotation on the
   PR. It still passes. Over the budget it fails, as before.
3. **The budget stays** at 400 000 bytes.

## Consequences

- The file went from 401 167 bytes to 361 019, 38 981 under its budget,
  and a new problem code adds a line to it instead of a page.
- An agent that reads only `llms-full.txt` sees each code's title and
  where its page is, not what to do about it: it reads the page, or asks
  `explain`, when it meets the code.
- A PR that leaves the file within the margin is told while there is
  room to trim. Two PRs merged beside each other can still pass the
  budget together: a merge queue was declined (decision of 2026-11-28),
  and 3580 reports a red `main`.

## Alternatives considered

- **Raise the budget.** The file grew fourfold in five weeks, so a raise
  buys weeks and gives up the 100 000 tokens for good. Kept as the last
  resort, in a PR that says why.
- **Trim the chapters by 20 000 bytes or more.** Their text is held
  nowhere else, unlike a problem code's.
- **Leave the problem codes out with no list.** The agent would not know
  which codes exist or what each is called; the list costs about 5 400
  bytes.
- **Fail within the margin.** That is a smaller budget by another name,
  and the same race would hit it.
