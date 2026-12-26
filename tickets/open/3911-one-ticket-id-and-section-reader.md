---
id: "3911"
title: "One reader of ticket ids, PR titles, branches and ticket sections in xtask"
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

This comes from the retro of PRs #720–#830 (2026-12-04). xtask's ticket
commands all read frontmatter through the same functions
(`tickets::parse_ticket`, `extract_frontmatter`, `read_touches`). The code
that reads ticket ids, PR titles, branches and Markdown sections exists in
several copies that disagree. Each line below was read on 2026-12-22, at
`f19bea265`; paths are under `crates/xtask/src/`.

- **A PR title and a branch.** Ticket 2051 (#323) made
  `tickets::pr::pr_kind` (`tickets/pr.rs:103`, over `title_kind` at `:184`
  and `id_list` at `:219`) the one reader of the ticket a PR is for.
  `ticket_id_from_branch` (`tickets.rs:1818`) reads the branch. #827 went
  round both. It wrote `branch_ticket`, `pr_title_ticket` and
  `four_digits` in `tickets/peers.rs` (`:430`, `:440`, `:497`), and the
  copies disagree with the originals:
  - A `claude/t3598-…` branch: peers reads 3598, while
    `ticket_id_from_branch` reads nothing.
  - `Ticket 3564: …`: peers reads 3564 as the ticket worked.
    `pr_kind` says ticket-only, so `conflicts::pr_ticket`
    (`tickets/conflicts.rs:501`) gives none.
  - `Tickets 2051-2053: …`: peers reads nothing. Its next character
    after the id must be `:`, `,` or a space, and here it is `-`.
    `id_list` reads the range. This is a bug: a session on a range
    ticket-only PR isn't placed by its PR.

  `changelog.rs:421` `subject_ticket` is a third reader of `[NNNN] …`, and
  `gates.rs:1072` `pr_branch_words` a third reader of `t<NNNN>-…`.
- **The four-digit id check** has 13 copies beside `tickets.rs:1172`
  `is_four_digits`: `changelog.rs:423`, `crew.rs:467`,
  `crew/ledger.rs:170`, `flaky.rs:164`, `ids.rs:115` and `:165`,
  `main.rs:915` and `:959`, `pr_body.rs:188`, `tickets/marks.rs:40`,
  `tickets/moved.rs:46` and `:119`, and `tickets/peers.rs:497`. It was
  six on 2026-12-04.
- **Scans for a `## ` section, written ten ways:**
  - `tickets.rs:1851` `notes_lines` and `:1402` `notes_units`;
  - `tickets/criteria.rs:42` `criteria` and `:121` `check_done_progress`;
  - `tickets/doubt.rs:601` `section` and `:626` `without_out`;
  - `tickets/footprint.rs:489` `text_of`;
  - `changelog.rs:162` `migrations`;
  - `tickets/questions.rs:42` `section` and `tickets/show.rs:64`
    `sections`. These two came later and take their fences from
    `tickets::marks::lines`, the shared reader of a line and whether it is
    outside a fence.

  They differ on fenced blocks. `doubt::section`, `check_done_progress`,
  `questions` and `show` skip a heading and a line inside a fence.
  `notes_units` skips a fenced line, but it tests for a heading first, so
  a `# build it` comment inside a fenced shell block ends the notes.
  `notes_lines` and `criteria` read both. `criteria` matches its heading
  ignoring case; most others compare it exactly. And an **Out** list ends
  at the next `**` line in `doubt` but at a `**` line or a heading in
  `footprint`. `notes_lines` feeds `breaking_lines`, `behaviour_lines` and
  `security_lines`. So a `Breaking:` line quoted in a fenced block under
  `## Completion notes` would reach the changelog, the change feed and the
  API gate, and a fenced `# comment` above a real one would hide it. No
  such ticket is known, so both are latent.

This is the class AGENTS.md rule 14 names: 2051's single reader didn't
hold, because a new command wrote its own. The guard here is a test that
fails when a copy comes back, not a sentence.

Amended 2026-12-22 (audit): the copies written since are counted, the
guard names the `## ` readers that read no ticket, the section reader sits
on one fence reader, and check-docs' own Rust scanner is 4022's to
replace.

## Nick input

None.

## Scope

**In:**
- **One id check:** `tickets::is_ticket_id` (four ASCII digits),
  renamed from `is_four_digits`. The 13 copies call it (an ADR number has
  the same shape).
- **One branch reader:** `ticket_id_from_branch` also reads
  `claude/t<NNNN>-…` (a `claude/` prefix only, so `sonar/…` and
  `dependabot/…` still read as none). `peers::branch_ticket` goes, and
  `gates::pr_branch_words` calls it.
  `tickets/README.md`'s *Pull requests* paragraph on branches says that
  a `claude/t<NNNN>-` branch must name the title's ticket, like a
  `t<NNNN>-` branch.
- **One title reader:** peers places a session by
  `pr::pr_kind(Some(title), "")`. Work NNNN gives NNNN, and a
  ticket-only PR gives its first id (a range included); every other kind
  gives none. `peers::pr_title_ticket` goes, and `title_ids` stays,
  since it reads a session's own title, not a PR's. `changelog.rs`
  `subject_ticket` becomes `title_kind`'s Work id.
- **One section reader**, in a new `tickets/sections.rs`, over the shared
  fence reader (see 4032 below); it keeps no fence state of its own:
  - `section_lines(body, heading)` yields each line under `## heading`
    up to the next `# ` or `## ` line, with its 0-based index in `body`
    and whether it is inside a fenced block. A heading inside a fence
    is no boundary. The heading is compared as each caller compares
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
  - The first eight scans above call these. Each keeps its own reading of
    a line, and `migrations` keeps reading fenced lines. Two changes in
    behaviour:
    `notes_lines` and `criteria` stop reading fenced lines, and a heading
    inside a fence ends no section, for `notes_units`, `notes_lines`,
    `criteria` and `migrations`.
  - `questions::section` and `show::sections` stay as they are. The first
    matches its heading in any spacing and reports every heading's line;
    the second takes several sections at once, headings included. Both
    already read their fences from the shared reader. The guard names them.
- **The guard:** see *Tests required*, the title-form table and the
  source scan.
- **Either order with 4032:** if 4032 is done, `section_lines` iterates
  `markdown::lines`; if not, it iterates `marks::lines` where it is, and
  4032 moves that function and this call. Either way 4032 owns the fence
  reader, and the section reader is built here. If 4032 is not done, it
  changes only the fence toggle in `notes_units`,
  `check_done_progress` and `doubt::section` when it lands second, which
  by then read through `section_lines`.
- **Either order with 4022:** if 4022 is done, its `rust_spans::spans`
  is held by a differential property and xtask's light build includes
  it: `docs.rs` reads the crate root through it; if not, nothing to do
  here (4022's property covers `docs.rs` when it is on the shared
  scanner). `docs.rs` is in the light build, which has no `shuyi-cli`,
  so it can't call `shuyi_cli::rust_lines`.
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
- **Either order with 4024:** if 4024 is done, keep its rule for a bare
  year in `title_ids`, and its rows in `peers/tests.rs` green; if not,
  nothing to do (4024 checks the digits with `is_ticket_id`).

**Out (do not do):**
- Writing a reader of Rust spans: 4022 does it. check-docs' own scanner
  (`docs.rs`'s `skip_text`) works on offsets, which `rust_lines::lex`
  doesn't give, so it stays as it is unless 4022's reader exists (the
  clause above).
- `git` and `gh` runners, peers' PR reading, scratch folders, the
  readers of ticket ids from folder names (`guides.rs`, `site_data.rs`,
  `api.rs`): 3546.
- Changing what a ticket-only or `[NNNN]` title means: only who reads it.
- The names and signatures of `ticket_id_from_branch`, `breaking_lines`
  and `notes_lines`: other tickets call them.
- Anything in Shuyi Crew: these readers stay the engine's (decision of
  2026-12-03).

**Estimated size:** about 750 lines (code 350 changed, mostly removed;
tests 350; docs 50).

## Implementation steps

1. Write the guard's two tests first (*Tests required*). Watch them
   fail on today's copies.
2. `is_ticket_id` and its callers.
3. `ticket_id_from_branch` with `claude/`, then peers' placement on
   `pr_kind`. Delete `branch_ticket`, `pr_title_ticket` and
   `four_digits`, and point `subject_ticket` at `title_kind`.
4. The section helpers, then the eight scans on them, one at a time,
   their tests green after each.
5. `tickets/README.md`'s branch line, and peers' module doc.

## Acceptance criteria

- [ ] No four-digit check stands in `crates/xtask/src` outside
      `is_ticket_id`, tests and `license_text.rs`'s year (the source scan
      holds it).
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
- [ ] With a fenced `# comment` above it in the notes, a `Breaking:` line
      is read by `breaking_lines`, a `migration` block by `migrations`,
      and a `Follow-ups:` line by `notes_units` (tests).
- [ ] `tickets doubt` and `tickets footprint` print the same output as
      before on their existing fixtures.
- [ ] `cargo xtask-process ticket-lint` still builds and passes.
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
  `Crew pin: …`, `sonar(…)`, `[advisory #N] …`, `engine-pin…`, a
  `dependabot/` branch, `t<NNNN>-…` and `claude/t<NNNN>-…`. It runs each
  row through every caller: `pr_kind`, peers' placement,
  `conflicts::pr_ticket` and the changelog's subject reader. It asserts
  that each caller agrees with `pr_kind`'s answer under the caller's own
  mapping. The test also reads `tickets/README.md` and fails on a
  backticked title form it has no row for.
- **Guard, the source scan:** a test reads every file of
  `crates/xtask/src/**/*.rs`, test files and `mod tests` blocks left out,
  so a new command is read the day it is written. It fails on a copy, and
  names the helper to call instead. It reads each line with its `//`
  comment and its whitespace dropped, and a one-letter char literal
  read as the same string (`'t'` as `"t"`), so spellings that do the
  same thing match alike. It works on the raw text, not on
  a lexer's `code`, which blanks the strings it must see.
  The copies are:
  - a four-digit check: a length or count compared with 4 (`==4`, `!=4`,
    `4==`, `4!=`) beside a digit test: `is_ascii_digit`, `is_digit(10)`, a
    range of digits (`'0'..='9'`, `b'0'..=b'9'`, with `contains` or a
    `matches!`), or `is_number`, `pr_body.rs`'s own;
  - a section scan: `strip_prefix("##`, `starts_with("##` or `=="##`;
  - a branch reader: `strip_prefix("t")` or `starts_with("t")`, or a
    `rsplit('/')` beside either.
- **The scan's exceptions** are a list in the test, each a file with why,
  and one that no longer matches fails. On 2026-12-22 they are, for the
  id: `license_text.rs` (a year). For `## `, the readers of other files:
  `adrs.rs`, `book.rs`, `decisions.rs`, `modules.rs`, `crew/ledger.rs`,
  `pins/backend.rs` and `flaky.rs` (`##[error]` in a log). And
  `tickets/questions.rs` and `tickets/show.rs`, as the Scope says.

  A table test of the equivalent spellings (both quote styles, with
  and without spaces, `4==` and `==4`, `!=4`, and
  `(b'0'..=b'9').contains(&b)` and `matches!(c, '0'..='9')` as the
  digit test) proves the scan catches each,
  and a line with the text only in a `//` comment passes.
- Unit: `section_lines` on CRLF, a fenced heading, a tilde fence, a
  heading's case under `Exact` and under `AnyCase`, and the last
  section. `breaking_lines` reads no `Breaking:` line under
  `## completion notes` in lower case, as today. `without_out` ends at
  a `**` line and at a heading.
- The existing tests of `tickets.rs`, `criteria.rs`, `doubt`,
  `footprint`, `peers` and `changelog` are the regression suite.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
