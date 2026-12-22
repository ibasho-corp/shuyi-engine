---
id: "3911"
title: "One reader of ticket ids, PR titles, branches and ticket sections in xtask, and check-docs reads a crate root with the shared Rust lexer"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3911 — One reader of ticket ids, titles, branches and sections in xtask

## Context

This comes from the retro of PRs #720–#830 (2026-12-04). The window
added five ticket commands to `crates/xtask`: `tickets footprint`
(#794), `conflicts` (#799), `doubt` (#806, #810), `ready` (#819) and
`peers` (#827). They all read frontmatter through the same functions:
`tickets::parse_ticket`, `extract_frontmatter` and `read_touches`. The
code that reads ticket ids, PR titles, branches and Markdown sections is
a different story. It exists in several copies that disagree. Each line
below was checked at `0839c3e5`.

- **A PR title and a branch.** Ticket 2051 (#323) made
  `tickets::pr::pr_kind` (`crates/xtask/src/tickets/pr.rs:81`, over
  `title_kind` at `:154` and `id_list` at `:182`) the one reader of the
  ticket a PR is for. `ticket_id_from_branch` (`tickets.rs:1480`) reads
  the branch. #827 went round both. It wrote `peers.rs:384`
  `branch_ticket`, `:394` `pr_title_ticket` and `:438` `four_digits`,
  and the copies disagree with the originals:
  - A `claude/t3598-…` branch: peers reads 3598, while
    `ticket_id_from_branch` reads nothing.
  - `Ticket 3564: …`: peers reads 3564 as the ticket worked.
    `pr_kind` says ticket-only, so `conflicts::pr_ticket`
    (`conflicts.rs:342`) gives none.
  - `Tickets 2051-2053: …`: peers reads nothing. Its next character
    after the id must be `:`, `,` or a space, and here it is `-`.
    `id_list` reads the range. This is a bug: a session on a range
    ticket-only PR isn't placed by its PR.

  `changelog.rs:381` `subject_ticket` is a third reader of `[NNNN] …`.
- **The four-digit id check is written six times:** `tickets.rs:953`
  `is_four_digits`, `peers.rs:438`, the closure at `main.rs:856`,
  `ids.rs:113` and `:164`, and `changelog.rs:383`.
- **Scans for a `## ` section, written eight ways:**
  - `tickets.rs:1506` `notes_lines`;
  - `tickets.rs:1125` `notes_units`;
  - `tickets/criteria.rs:42` `criteria`;
  - `criteria.rs:121` `check_done_progress`;
  - `doubt.rs:593` `section` and `:618` `without_out`;
  - `footprint.rs:432` `text_of`;
  - `changelog.rs:141` `migrations`.

  They differ on fenced blocks: `doubt::section`, `notes_units` and
  `check_done_progress` skip a heading or a line inside a fence, while
  `notes_lines` and `criteria` read it. `criteria` matches its heading
  ignoring case; the rest compare it exactly. And an **Out** list ends
  at the next `**` line in `doubt` but at a `**` line or a heading in
  `footprint`. `notes_lines` feeds `breaking_lines` and
  `behaviour_lines`, so a `Breaking:` line quoted in a fenced block
  under `## Completion notes` would reach the changelog
  (`changelog.rs:226`), the change feed (`changes.rs:383`) and the API
  gate (`api.rs:1221`). No ticket in `tickets/done` has one today, so
  the bug is latent.
- **check-docs has a Rust lexer of its own.** #820 (3533) wrote one in
  `crates/xtask/src/docs.rs`: `read_root` (`:170`), `skip_text`
  (`:328`), `line_end`, `bracket_end` and `is_ident` (`:289`), about
  230 lines. `shuyi_cli::rust_lines` (`lex`, `is_ident`) already does
  this job for `check-keys`, `check-text`, `cargo xtask template-lines`
  and `imports.rs`.

This is the class AGENTS.md rule 14 names: 2051's single reader didn't
hold, because a new command wrote its own. The guard here is a test that
fails when a copy comes back, not a sentence.

## Nick input

None.

## Scope

**In:**
- **One id check:** `tickets::is_ticket_id` (four ASCII digits),
  renamed from `is_four_digits`. `peers.rs`, `main.rs`, `ids.rs` (an
  ADR number has the same shape) and `changelog.rs` call it. Their
  copies go.
- **One branch reader:** `ticket_id_from_branch` also reads
  `claude/t<NNNN>-…` (a `claude/` prefix only, so `sonar/…` and
  `dependabot/…` still read as none). `peers::branch_ticket` goes.
  `tickets/README.md`'s *Pull requests* paragraph on branches says that
  a `claude/t<NNNN>-` branch must name the title's ticket, like a
  `t<NNNN>-` branch.
- **One title reader:** peers places a session by
  `pr::pr_kind(Some(title), "")`. Work NNNN gives NNNN, and a
  ticket-only PR gives its first id (a range included); every other kind
  gives none. `peers::pr_title_ticket` goes, and `title_ids` stays,
  since it reads a session's own title, not a PR's. `changelog.rs`
  `subject_ticket` becomes `title_kind`'s Work id.
- **One section reader**, in `crates/xtask/src/tickets.rs` or a new
  `tickets/sections.rs`:
  - `section_lines(body, heading)` yields each line under `## heading`
    up to the next `# ` or `## ` line, with its 0-based index in `body`
    and whether it is inside a fenced block. A heading inside a fence
    is no boundary. A tilde fence or a longer fence counts as `marks.rs`
    already reads them. The heading is compared as each caller compares
    it today, by a `Heading` the caller passes: `Exact` (trimmed, case
    kept: `notes_lines`, `notes_units`, `doubt::section`, `text_of`,
    `migrations`) or `AnyCase` (ASCII case ignored: `criteria` and
    `check_done_progress`). No caller's heading match changes, so
    `## completion notes` in lower case is still no `## Completion
    notes` for the changelog.
  - `after_heading(body, heading)` returns everything from that heading
    on, for `text_of`.
  - `without_out(text)`: the **Out** list ends at the next `**` line or
    heading.
  - The eight scans above call these. Each keeps its own reading of a
    line and its own heading match, and `migrations` keeps reading
    fenced lines. `notes_lines` and `criteria` stop reading fenced
    lines, which is the one change in behaviour.
- **check-docs on the shared lexer:** `docs.rs` `read_root` reads the
  root through `shuyi_cli::rust_lines::lex`:
  - each `//!` doc line comes from a `Line`'s `comment`;
  - an inner `doc = "…"` string comes from its `strings`;
  - the braces and brackets come from `code`.

  `skip_text`, `line_end` and `is_ident` go. The existing `docs.rs`
  tests pass unchanged.
- **The guard:** see *Tests required*, the title-form table and the
  source scan.
- **Either order with 4084:** if 4084 is done, `notes_lines` reads a
  marked line that wraps to its end: move that reading as it is, with its
  tests; if not, nothing to do (4084 writes it in `section_lines`'s
  callers).
- **Either order with 3546:** if 3546 is done, its `ticket_ids` and
  `ticket_file` call `is_ticket_id` in place of the old name. If not,
  nothing to do (3546 calls it).
- `peers.rs`'s module doc (line 25) says today that `eligible` calls
  nothing of xtask outside the file. That stops being true, so the doc
  names the pure readers it now calls: `tickets::pr::pr_kind`,
  `tickets::ticket_id_from_branch` and `tickets::is_ticket_id`.
- **Either order with 3912:** if 3912 is done, its Context warning in
  `tickets/guard.rs` is one more scan this ticket moves onto
  `section_lines`; if not, nothing to do (3912 reads the Context through
  `section_lines`).
- **Either order with 4022:** if 4022 is done, `rust_lines::lex` is
  held by its differential property, and `docs.rs` moves onto it as
  planned; if not, nothing to do (4022 moves `workspace_builds` and
  `no_std` onto `rust_lines` and covers `docs.rs` once it is there).
- **Either order with 4024:** if 4024 is done, keep its title property
  in `peers/tests.rs` green, comparing `title_ids` with the one title
  reader; if not, nothing to do (4024 compares `title_ids` with
  whichever title reader exists when it lands).

**Out (do not do):**
- `git` and `gh` runners, peers' PR reading, scratch folders, the
  readers of ticket ids from folder names (`guides.rs`, `site_data.rs`,
  `api.rs`): 3546.
- Changing what a ticket-only or `[NNNN]` title means: only who reads it.
- 2035 and 3512 call `ticket_id_from_branch`, `breaking_lines` and
  `notes_lines`. Their names and signatures stay, so neither ticket
  changes.
- Anything in Shuyi Crew: these readers stay the engine's (decision of
  2026-12-03).

**Estimated size:** about 900 lines (code 450 changed, mostly removed;
tests 380; docs 70).

## Implementation steps

1. Write the guard's two tests first (*Tests required*). Watch them
   fail on today's copies.
2. `is_ticket_id` and its callers.
3. `ticket_id_from_branch` with `claude/`, then peers' placement on
   `pr_kind`. Delete `branch_ticket`, `pr_title_ticket` and
   `four_digits`, and point `subject_ticket` at `title_kind`.
4. The section helpers, then the eight scans on them, one at a time,
   their tests green after each.
5. `docs.rs` on `rust_lines::lex`.
6. `tickets/README.md`'s branch line, and peers' module doc.

## Acceptance criteria

- [ ] `rg -n "len\(\) == 4 &&.*is_ascii_digit" crates/xtask/src` finds
      only `is_ticket_id`.
- [ ] `branch_ticket`, `pr_title_ticket` and `subject_ticket`'s own
      parsing are gone. peers, conflicts and the changelog read a title
      through `pr_kind` or `title_kind`.
- [ ] `tickets peers` places a session whose PR is titled
      `Tickets 2051-2053: …` at 2051, and one on `claude/t3598-x` at
      3598 (tests).
- [ ] A `Breaking:` line inside a fenced block under
      `## Completion notes` is not read by `breaking_lines`, and a
      fenced `- [x]` under `## Acceptance criteria` is not read by the
      criteria checks (tests).
- [ ] `tickets doubt` and `tickets footprint` print the same output as
      before on their existing fixtures.
- [ ] `docs.rs` has no lexer of its own. `cargo xtask check-docs` passes
      on `main`, and its tests pass unchanged.
- [ ] Guard: the title-form test and the source-scan test pass, and
      each fails when a form or a copy is added (checked by hand once,
      said in the notes).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- **Guard, the title forms:** a test holds a table of titles and
  branches, one row per form of `tickets/README.md`'s *Pull requests*
  table and paragraph: `[NNNN] …`, `Ticket NNNN: …`,
  `Tickets NNNN, MMMM and KKKK: …`, a range, `Game NNNN: …`, `Post: …`,
  `sonar(…)`, `[advisory #N] …`, `engine-pin…`, a `dependabot/` branch,
  `t<NNNN>-…` and `claude/t<NNNN>-…`. It runs each row through every
  caller: `pr_kind`, peers' placement, `conflicts::pr_ticket` and the
  changelog's subject reader. It asserts that each caller agrees with
  `pr_kind`'s answer under the caller's own mapping. The test also
  reads `tickets/README.md` and fails on a backticked title form it has
  no row for.
- **Guard, the source scan:** a test reads `crates/xtask/src/**/*.rs`
  outside the shared helpers and their tests. It fails on a copy, and
  names the helper to call instead. It reads each line with its `//`
  comment and its whitespace dropped, and a one-letter char literal
  read as the same string (`'t'` as `"t"`), so spellings that do the
  same thing match alike. It works on the raw text, not on
  `rust_lines::lex`'s `code`, which blanks the strings it must see.
  The copies are:
  - a four-digit check: `len()==4` or `4==len()` or `count()==4`,
    beside a digit test: `is_ascii_digit`, `is_digit(10)`, or a range
    of digits (`'0'..='9'`, `b'0'..=b'9'`, with `contains` or a
    `matches!`);
  - a section scan: `strip_prefix("##`, `starts_with("##` or `=="##`;
  - a branch reader: `strip_prefix("t")` or `starts_with("t")`, or a
    `rsplit('/')` beside either.

  A table test of the equivalent spellings (both quote styles, with
  and without spaces, `4==` and `==4`, and
  `(b'0'..=b'9').contains(&b)` and `matches!(c, '0'..='9')` as the
  digit test) proves the scan catches each,
  and a line with the text only in a `//` comment passes.
- Unit: `section_lines` on CRLF, a fenced heading, a tilde fence, a
  heading's case under `Exact` and under `AnyCase`, and the last
  section. `breaking_lines` reads no `Breaking:` line under
  `## completion notes` in lower case, as today. `without_out` ends at
  a `**` line and at a heading.
- Unit: `read_root` on a `//!` inside a string, a raw string holding
  `pub mod`, and a `#![cfg_attr(…, doc = "…")]`.
- The existing tests of `tickets.rs`, `criteria.rs`, `doubt`,
  `footprint`, `peers`, `changelog` and `docs.rs` are the regression
  suite.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
