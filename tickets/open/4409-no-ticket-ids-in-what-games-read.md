---
id: "4409"
title: "The contract, the formats and every other page a game's agent reads name none of this repository's tickets, and check-links holds them to it"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/xtask/src/links.rs", "docs/contract.md", "docs/formats.md", "docs/README.md"]
---

# 4409 — What a game's agent reads names none of this repository's tickets

## Context

Found by the audit of 2026-12-22. Rule 4 of the docs map
(`docs/README.md:139`) says that nothing of this repository's process goes
in what people making games read: rustdoc, the templates, `contract.md`, the
error pages, the skill pack and the book. "`cargo xtask check-links` holds
rustdoc to it", and `check-readme` holds the README. Nothing holds the rest.

**The last time:** 2034 (done) cleaned and checked rustdoc, and left
Markdown for later. No ticket took it up.

Lines that name a ticket of four digits, Nick or the game's ADRs (counted
with a search on 2026-12-22):

| File | Lines |
| ---- | ----: |
| `docs/formats.md` | 46 |
| `docs/contract.md` | 28 |
| `docs/platform-backends.md` | 12 |
| `docs/targets/*.md` | 10 |
| `docs/templates.md` | 8 |
| `docs/crash-reports.md`, `crates/cli/errors/SH3026.md`, `skills/shuyi-animate/SKILL.md` | 1 each |

107 in all. The book's pages have them only in front matter, which no reader
sees. `llms.txt` links `contract.md` for agents making games
(`crates/xtask/src/llms.rs:1733`). In a game's repository a bare "ticket
2078" reads as one of the game's own tickets. `formats.md:1968` and `:2025`
say "Measured … on Nick's machine".

This is about a wrong reading, not about speed: few bytes go.

## Nick input

None.

## Scope

**In:**
- **The check.** `cargo xtask check-links` also reads the prose of the files
  in the table, `crates/cli/errors/*.md`, `skills/**/*.md`,
  `templates/**/*.md` and `site/content/learn/**/*.md` (but its generated
  folders), and fails a word that names the process, with file, line and
  the rule.
- **The lines.** Most are "(ticket NNNN)" after a statement that stands
  without it: delete the parenthesis. Where the reason matters, link the
  ADR. The machine is "a Windows 11 x86-64 PC".
- **Lines that carry a status** are rewritten and not cut: `until`
  "reserved" (`contract.md:574`), the copy of the skills kept the same
  (`contract.md:2321`), and formats still to come (`formats.md:1161`,
  `:1760-1761`). Say what is there today, and check it against the code: the
  JPEG XL, FLAC and MP3 formats that `:1760` calls planned are described as
  built at `:855`.
- **Rule 4 names** `formats.md`, `crash-reports.md`, `platform-backends.md`,
  `templates.md` and `targets/`, which the map already lists under *People
  making games*, and says that `check-links` holds them all.

**Out (do not do):**
- `docs/guides/` and `docs/modules.md`: a ticket's id is data there, and
  `check-guides` reads it.
- `docs/targets/README.md`'s budgets, and any number or claim beside a
  deleted id.
- The worked example of the animate skill, whose line names 3759: that
  ticket writes it. Until then the line says that there is none yet.
- Stale statements in other files: 2883.

## Implementation steps

1. `process_words` (`crates/xtask/src/links.rs:126`) reads only `//!` and
   `///` lines, so it can't be used as it is. Split its scan from its line
   filter: a second function feeds `process_matches` the prose of a Markdown
   text, joined across two lines as rustdoc's is.
2. For Markdown, leave out front matter, fenced blocks and link targets, and
   HTML comments, which a generated page may carry.
3. For Markdown, drop `AGENTS.md` from the words: `contract.md`, the gates
   and new-game skills and the templates name the game's own file. Take
   `Ticket NNNN` with a capital too, in both readers.
4. See the check fail on about 107 lines, then clean them file by file.
5. Rule 4, and the module docs of `links.rs`.

## Acceptance criteria

- [ ] `cargo xtask check-links` passes, and reads every file named above.
- [ ] Guard: it fails on `(ticket 1234)`, `Ticket 1234`, `Nick` and `game
      ADR-0014` in a fixture's prose, and passes them in a fence, in front
      matter and in a link's target.
- [ ] No statement about what the engine does is lost: the PR's diff of
      `contract.md` and `formats.md` removes only references, but for the
      status lines named above.
- [ ] `docs/README.md` rule 4 lists what the check reads.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the Markdown reader on each case of the guard, on a word split
  across two lines, and on `AGENTS.md`.
- Unit: the existing `process_words` cases, unchanged but for the capital.
- Integration: `run` on a scratch repository with one bad line in a skill
  and one in an error page.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
