---
name: ask-nick
description: Ask Nick (the owner) a product decision about Shuyi Engine and record his answer in docs/decisions.md — the name, licenses, going public, contributions, what is parked or unparked, what the game gets, anything costing money or legal duties. Never use for technical questions.
---

# Ask Nick a product decision

Nick decides the **product**. The agent decides **everything technical** and
never asks Nick about languages, libraries, architecture or code. Nick
likes questions with options drawn from real projects, a
recommendation, and room to describe his own.

## What counts as his

- The engine's name and branding.
- Licenses, and anything touching the game's `LICENSE`.
- What goes public, and when.
- Who may contribute.
- Which parked tickets start.
- Anything that changes what the game gets or when.
- Anything that costs money or brings legal duties: servers, accounts,
  chat, a trademark.

## Format for each question

Ask at most **3 questions per message**. Ask a question only once every
question in its `needs` is settled (the ticket's `## Open questions`,
`tickets/README.md`); of those, first the ones the most other questions
need. Use `AskUserQuestion` when it's available; the
picker's buttons and its "Other" answer are how he replies best, so it
stays (his questions are choices between options with costs; the
research report `docs/research/2925-skills-as-glue.md` §4). For each
question:

```
### Q<n> (<category>): <Question in plain words>

**1. <Name> — like <real project>** (default)
What it means here: <1–2 sentences, concrete>.

**2. …** (2–4 options, genuinely different)

**Default:** 1 — <one sentence tied to what Nick already decided>.

**Or describe your own.**
```

- **`Q<n>`** is the question's id in the ticket's `## Open questions`,
  the same in every message about it, so an answer is tied to its line.
  A question asked outside a ticket takes the next free id of the
  message.
- **`<category>`** is the one of *What counts as his* (above) that makes
  it his: `name`, `licenses`, `public`, `contributors`, `parked`, `the
  game`, or `money or legal`; or `look`, for a `look` question of the
  section (how something a player or a reader sees looks or feels),
  asked with a picture or a clip (`frame_png`) instead of words. A
  question that fits none is the agent's: don't ask it.
- **Options are numbered**, and the recommendation is the **default**,
  first and marked. End the message with one line: `Reply "yes" to
  take every default, or answer by id ("Q4: 2").` A one-word yes
  ("yes", "ok", "defaults") takes the default of every question in the
  message; recording it is the same as his choosing each.
- In the picker, the default is the first option, its label ending
  "(Recommended)", and the question's header is its id.

Rules:

- Say plainly what each option costs: time, money, the game's velocity.
- Name facts you checked and where (a crate's license, a price page,
  dated). Flag what you couldn't check.
- Nothing legal is advice. Say when a lawyer's look is worth it.
- If he answers vaguely, take the default, say exactly what you're
  recording, and let him veto.
- **An outcome behind a parked chain: cutting the dependency comes
  first.** When Nick wants an outcome that waits on parked tickets, the
  first option is cutting the dependency: the outcome without the chain,
  and what it loses. The second is unparking the chain, with its size:
  the chain's tickets by id and their estimated lines, added up. Never
  "costs nothing". Why: Nick unparked 2602, the hosted preview
  (2026-11-23), to reach the removal of the research scripts (2093, after
  3083, after 2602), told building it cost nothing. About 4,200 lines
  later 2093 was cut loose from 3083 (2026-11-25), and the server has no
  consumer.

## Recording the answer

1. Add a dated part to `docs/decisions.md` with his words **verbatim**,
   then the rule that follows from them.
   - **Each rule gets its id and topics** after its bold lead
     (ADR-0221): ``- **Bold lead.** `D-2026-12-14.5` (parking, money) …``
     or ``**Rule:** `D-2026-12-14.5` (scope) …``. The id is the part's
     date and the next number of that day's rules, counting the day's
     earlier parts. Topics come from the file's `**Topics:**` list; a
     new one joins the list in the same PR.
   - **A rule the answer replaces** gets, at the end of its text,
     `**Revised by:** D-….` (replaced whole: it leaves
     `docs/standing-rules.md`) or `**Narrowed by:** D-….` (changed in
     part: it stays there, with the link). Find them in
     `docs/standing-rules.md` under the rule's topics, and in what the
     file gained since the page was last written (the bot writes it after
     each merge). Nothing else of an older part changes: not his words,
     not a heading.

     ```bash
     git diff $(git log -1 --format=%H -- docs/standing-rules.md) -- docs/decisions.md
     ```

     In a shallow clone, `git fetch --unshallow` first, or the shallow
     boundary passes for the page's commit.
   - **A release that may go out with a named bug open** gets
     `**Ships without:** NNNN in X.Y.Z.` at the end of the rule: that
     ticket, that version only (`docs/releasing.md`).
   - Leave `docs/standing-rules.md` alone: the adr-index bot writes it on
     `main` after the merge, and `check-docs` fails a PR that edits it.
2. In the ticket's `## Open questions`, each answered line becomes
   `settled by nick: <the heading>` (`2026-12-03: …`), and its answer is
   folded into the ticket's text; the ticket lint fails a product line
   settled any other way but a doc's. When no product line is left
   open or held, set the ticket's `nick_input` back to what it still
   needs.
3. Update the tickets the answer changes (unpark, re-scope, drop) in the
   same PR, and `docs/ROADMAP.md` if phases change.
4. If the answer changes the game, write or update the game repository's
   ticket and link it.
