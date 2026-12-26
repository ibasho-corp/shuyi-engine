---
id: "3967"
title: "A guard that enforces a product rule waits for Nick's answer when the rule goes past his words: an ADR quotes his words on a `Product rule:` line, and check-docs holds the quote"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3967 — A guard for a product rule waits for Nick's words

## Context

From the retro of PRs #838–#941 (2026-12-05 to 2026-12-14), its problem
6, which four reviewers found on their own.

On 2026-12-03 Nick asked that Shuyi Crew leave the engine with "very low
friction with our engine process so it doesnt slow everything down to a
halt" (`docs/decisions.md`, *2026-12-03: the orchestrator and the
studio's mod leave the engine, as Shuyi Crew and Shuyi Studio*). The
part's **Rules:**, which the agent writes under his quoted words
(`ask-nick`, *Recording the answer*: "his words verbatim, then the rule
that follows from them"), went further: "**The engine never waits on
them.** No engine gate, CI job, git hook, tracked harness hook or
required skill step runs Shuyi Crew … and no engine ticket names one of
their tickets in `blocked_by`." Nothing he said names a gate, a hook or
`blocked_by`, and no one read the rule back to him.

That rule was then built as code:

- #890 (3756, merged 2026-12-12): ADR-0210 ("… which never waits on
  them"), `crates/xtask/src/siblings.rs` (757 lines) and
  `crates/xtask/src/tickets/moved.rs` (257), with the lint's ban on a
  `crew#` blocker; +1,458 lines.
- #892 (3758): the studio's tickets moved to Shuyi Crew with their
  engine halves cut, "because no engine hook could run Shuyi Crew then
  (ADR-0210 §2)" (the Context of 3776, since merged into 3779).
- The same day Nick said "ok I think u misunderstood me or smth cuz
  doesnt the engine need crew to be more efficient" (`docs/decisions.md`,
  *2026-12-12: Shuyi Crew is required to develop the engine and the game,
  and optional to use the engine*), which replaced the rule.
- #894 filed 3771 and 3772; #906 (3771, merged 2026-12-13, +1,934 −500)
  wrote ADR-0214, rewrote `siblings.rs` to 1,030 lines, and brought the
  cut halves back as 3776–3780.

About 26 hours and some 3.5k lines over four PRs, for a rule Nick never
gave. The ADR cited the decision, but it cited the agent's rule, not his
words, and nothing compared the two.

What exists today: an ADR's header lines (`Extends:`, `Amends:`,
`Narrows:`, `Supersedes:`, `Governs:`; ADR-0205), parsed by
`crates/xtask/src/adrs.rs` (`bullets`, `parse`, `lint`) and checked by
`cargo xtask check-docs` (`adrs::lint_repo`, from `check_docs` in
`crates/xtask/src/main.rs`). 72 of the 218 ADRs mention `decisions.md`.
`docs/decisions.md`'s parts quote Nick in `>` lines; the agent's rules
follow under `**Rule:**` or `**Rules:**`.

**From 3917 (done):** each rule has an id, `D-YYYY-MM-DD.N`.
`crates/xtask/src/decisions.rs` parses them (`parse`, a `Rule` with its
`id`, `line` and the `anchor` of its part), finds the ids in a text
(`id_refs`) and lists those that exist (`known_ids`). It keeps none of the
part's `>` lines. Eight ADRs cite ids, and nothing checks those: `id_refs`
runs over tickets alone (`tickets.rs`). None was found wrong on
2026-12-22.

Amended 2026-12-22 (audit): the line cites a rule's id, not a heading, so
the grammar of headings and a second reader of `docs/decisions.md` go; and
every ADR's ids are checked.

## Nick input

None. Which of his words a rule rests on is a fact of `docs/decisions.md`;
this ticket only makes the agent quote them, and wait for him when it
can't.

## Scope

**In:**
- **A new ADR header line, `- **Product rule:**`**, beside `Governs:`
  (ADR-0205's lines). Items separated by `;`, each one of:
  - `D-YYYY-MM-DD.N: "<Nick's words>"`: the id names the agent's rule the
    ADR relies on; the quote is words of his from the `>` lines of the
    part that holds that rule, never from the rule. A `…` in the quote
    stands for words left out: each piece must appear, in order.
    Whitespace and line breaks don't count, nor the `>` marks; otherwise
    the match is exact (case and punctuation), and Nick's own `[...]` is
    plain text.
  - `inferred, asked <YYYY-MM-DD>: <the rule, as the ADR states it>`: a
    rule that goes past his words, asked with `ask-nick` and not yet
    answered.

  A quote may hold `;` and `"`, so it ends at the first `"` followed by
  the line's end, `; D-` or `; inferred, asked `. An `inferred` rule runs
  to the same ends.
- **`cargo xtask check-docs`** (in `adrs::lint`):
  - fails an ADR numbered from `PRODUCT_RULE_FROM` on (a constant: the
    number of this ticket's own ADR, so older ADRs are left alone) that
    names `decisions.md` below its header lines and has no `Product
    rule:` line. There is no `none` form: an ADR that cites a decision
    cites the words of it that it relies on, even as background;
  - fails an item whose id no rule has, or whose quote is not in the
    `>` lines of that rule's part, naming the item;
  - fails any ADR, whatever its number, that names a `D-` id no rule has.
    An id whose rule a later one revises still passes: an accepted ADR
    isn't rewritten when a decision changes;
  - fails every `inferred` item, in any ADR: "an inferred product rule
    waits for Nick's answer (ask-nick); once he answers, cite his words".
    So the PR that would build the guard can't merge until he answers.
- **`write-adr`**: the line, when it is needed, and the test the writer
  applies: the quote must say the rule, not only motivate it. "Low
  friction" motivates; it does not say "no gate runs it". A rule the
  quote doesn't say is `inferred`, and is asked before any code that
  enforces it.
- **`ask-nick`**, *Recording the answer*: a rule that says more than
  his words (a mechanism, a "never", "always" or "only" he didn't say)
  is read back to him in the same exchange, as one more question, before
  it is written as a rule. Why: the 2026-12-03 rule above.
- **`write-ticket`**, *Check the claims against the code*: a ticket
  whose steps add a check, a lint or a refusal for a product rule quotes
  his words in its Context; a rule past them is a question for Nick (the
  ticket's `## Nick input` is a **Decision**), not a step.
- **A new ADR** (the `write-adr` skill), `Extends:` ADR-0205 §1 (one
  more header line, which check-docs holds), `Governs:` `crates/xtask/src/adrs.rs`,
  `docs/adr/0000-template.md`, `docs/adr/README.md` and the three
  skills' folders. It carries its own `Product rule:` line if it names
  `decisions.md`. The rule it records is technical (how an ADR cites
  Nick), so it needs no question to him.
- `docs/adr/0000-template.md` gains the line, marked as needed only when
  the ADR names `docs/decisions.md`; `docs/adr/README.md`'s paragraph on
  the header lines names it.

**Out (do not do):**
- Rewriting ADR-0210, ADR-0214 or any accepted ADR (ADR-0001), or adding
  the line to older ADRs.
- Editing Nick's words or the rules already in `docs/decisions.md`.
- Judging by code whether a quote says the rule: the check holds that
  the words are his and where; the comparison is the writer's and the
  review's, made visible by putting the two side by side.

**Estimated size:** about 650 lines (code 150, tests 250, docs and the
ADR 250).

## Implementation steps

1. `crates/xtask/src/adrs.rs`: parse the `Product rule` bullet in
   `parse` into a `Vec<ProductRule>` on `Adr`
   (`Quoted { id, quote, line }` or `Inferred { asked, rule, line }`),
   with its form's errors in `problems`.
2. `crates/xtask/src/decisions.rs`: `parse` keeps the joined text of each
   part's `>` lines, by the part's `anchor`, which each `Rule` has. Load
   the decisions in `adrs::lint_repo` and pass them to `lint`.
3. The four checks of the Scope in `lint`, with `PRODUCT_RULE_FROM`. The
   ids an ADR names come from `id_refs` over its text.
   "Names `decisions.md` below its header lines" is any line after the
   first `## ` heading that contains `decisions.md`.
4. The ADR, the template and `docs/adr/README.md`.
5. The three skills; then `pwsh -File scripts/sync-agent-skills.ps1`
   and `-Check`.

## Acceptance criteria

- [ ] An ADR at or past `PRODUCT_RULE_FROM` that cites `decisions.md`
      with no `Product rule:` line fails `check-docs`; an older one
      doesn't.
- [ ] The item `D-2026-12-03.16: "very low friction with our engine
      process"` passes; the same id quoting "The engine never waits on
      them" (the rule itself) fails, and so does an id no rule has.
- [ ] An ADR older than `PRODUCT_RULE_FROM` whose text names an id no rule
      has fails, and one naming a rule since revised passes.
- [ ] A quote with `…` passes when its pieces appear in order in the
      part's `>` lines, and fails when they don't.
- [ ] An `inferred, asked <date>: …` item fails `check-docs` with the
      message naming `ask-nick`.
- [ ] `write-adr`, `ask-nick` and `write-ticket` say what the Scope
      says, and `scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] `check-docs` passes on the repository, the new ADR included.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`decisions`): a part's `>` lines joined, and two rules of one part
  giving the same text.
- Unit (`adrs`): the line's two forms parsed; a bad form; a quote found, a
  quote taken from the rule, a quote with `…` in and out of order; the
  inferred item; two items whose quote holds `"` and `;`; an unknown id in
  an older ADR's text; the trigger before and after `PRODUCT_RULE_FROM`.
- Integration: `check-docs` over the repository.

## Completion notes
