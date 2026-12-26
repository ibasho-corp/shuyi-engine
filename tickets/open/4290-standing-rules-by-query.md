---
id: "4290"
title: "`cargo xtask rules <topic>` prints Nick's rules in force from decisions.md, and a rule whose lead is only a label shows its sentence"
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

# 4290 — `cargo xtask rules <topic>` prints the rules in force

## Context

From the audit of 2026-12-22. `work-ticket` §0.1 sends every session to
`docs/standing-rules.md`, under the topics its ticket touches. Three things
make that reading dearer and weaker than it should be:

- **Most of a line is a link.** `decisions::render`
  (`crates/xtask/src/decisions.rs`) writes each rule as
  ``[`D-…`](decisions.md#<the part's whole heading as a slug>): <lead>``, with
  the slug again for each `narrowed by`, and prints a rule under each of its
  topics. The audit counted 623 rule lines, 513 of them 120 characters or
  longer. The whole page was 98 KB on 2026-12-16 (4046's measure).
- **Many lines say no rule.** `push_rule` takes a bullet's bold lead as the
  whole summary. So the page lists "The token." four times, and "Four
  tiers", "The toolchain" and "If he picks A" with nothing after them. The
  rule itself is in `decisions.md`, right after the lead.
- **The page can lag.** The adr-index bot writes it after a merge, so §0.1
  adds a `git diff` over `decisions.md` and a `git fetch --unshallow` for a
  shallow clone. `ask-nick` carries the same two steps.

`cargo xtask charter` (`crates/xtask/src/charter.rs`, 4046) already prints
rules once each, with links reduced to their text, straight from
`decisions.md`, but only for the topics of `tools/charter.ron`.

**What it saves** (estimates, from line counts): the `process` topic is
about 57 rules, on the order of 12 KB as the page has it and 4 KB as the
charter prints them. Two to four topics go from about 15–35 KB to 4–10 KB.
Nobody measured how many sessions read more than their topics.

[ADR-0221](../../docs/adr/0221-decision-ids-and-the-standing-rules.md) §3
says what a line of the page holds. 3917 (done) built the page.

## Nick input

None.

## Scope

**In:**
- **`Rule` gains `gist`**, what a reader needs to follow the rule: the
  summary as today, and for a bold lead of four words or fewer, or one that
  ends in `:`, the first sentence of the rule's text after it, cut by
  `summary_of` at `SUMMARY_MAX`. `summary` stays as it is, so `charter`
  prints what it does today.
- **`cargo xtask rules`**, in the light build (`xtask-process`) too:
  - with no argument, each topic, its count of rules in force and what it
    covers;
  - `rules <topic>…`: each rule in force of those topics once, in the
    page's order, as ``- `D-…`: <gist>``, links reduced to their text and
    `(narrowed by D-…)` as bare ids;
  - `rules D-…`: that rule's whole text from `decisions.md`, with its
    part's heading, whether it is in force or revised (and by which rule);
  - an unknown topic or id exits 1 and lists the topics.
  It reads the checkout's `docs/decisions.md`, so it can't lag.
- **The page:** under each topic, rules are grouped by their dated part:
  one line with the part's link, then ``- `D-…`: <gist>`` for each rule,
  `narrowed by` as bare ids.
- **The skills:** `work-ticket` §0.1 and §0.4 step 2, and `ask-nick`
  step 1, run the command. The `git diff` block and the shallow-clone
  paragraph go from both.
- **An ADR** (`write-adr`) amending ADR-0221: §3's line shape, and that a
  session reads the rules through the command.
- `usage.txt`; `docs/README.md`'s row for the page names the command.

**Out (do not do):**
- Which rules the charter carries, and its wording: 4291.
- The rest of `work-ticket`'s size, and `adrs-for`: 3972.
- Guessing the topics from a ticket's files: topics such as money, scope or
  parking have no path. The session names them.
- Editing Nick's words, an id or a topic in `docs/decisions.md`.
- Committing `docs/standing-rules.md`: the bot writes it on `main`, and
  `check-docs` fails a PR that edits it.

## Implementation steps

1. In `decisions.rs`, add `gist` in `push_rule`, and a `text_of(source,
   &Rule)` that returns a rule's lines. `rule_end` is private and works on
   lines: keep the rule's end line in `Rule` instead of parsing again.
2. Move the loop of `charter::render` that prints each rule once into a
   function both commands call, with the field to print as its argument.
3. Add `crates/xtask/src/rules.rs`, its entry in `main.rs` and `usage.txt`,
   and allow it in the light build as `charter` is.
4. Group the page in `render`.
5. Render the page before and after to a scratch file, and note both sizes.
   The grouping should pay for the added sentences: if the page grew, lower
   the four-word limit until it doesn't.
6. Change the skills, then `pwsh -File scripts/sync-agent-skills.ps1`.
   `work-ticket` loses about ten lines: lower its cap in
   `tools/context-budget.ron` to what `cargo xtask check-context` prints.

## Acceptance criteria

- [ ] `cargo xtask rules process money` prints a rule of both topics once,
      and no `](` is in its answer (a test).
- [ ] A rule whose lead is "The token." prints its first sentence too, and
      one whose lead is a whole sentence of five words or more prints it
      alone (tests).
- [ ] A rule with `Revised by:` is in no topic's answer, and `rules D-…` on
      it names the rule that replaced it (a test).
- [ ] An unknown topic exits 1 and lists the topics (a test).
- [ ] `cargo xtask charter` prints byte for byte what it printed before.
- [ ] The rendered page is no larger than before. The notes give both sizes,
      and the command's bytes for `process`, `licenses` and `process money
      licenses`.
- [ ] No skill holds the `git log -1 … standing-rules.md` command:
      `grep -rn "standing-rules.md) --" .claude/skills` finds nothing.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`decisions.rs`): `gist` for a label, a label ending in `:`, a whole
  sentence, a rule with no bold lead; the page's grouping, with a part's
  link once under a topic.
- Unit (`rules.rs`): each acceptance case, over a small fixture.
- The repository's own file: every topic of the list prints.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
