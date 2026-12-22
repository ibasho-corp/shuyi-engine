# ADR-0250: Agent-written code: the human part is the recorded decisions, the gates accept the code, and copied code is refused

- **Status:** Accepted
- **Date:** 2026-12-21
- **Related tickets:** 2847 (this), 3529 (Nick's answers), 1132 (parked:
  how outside contributors' AI-assisted work is judged)
- **Extends:** ADR-0002 §8 (license text a branch adds outside a notice file fails); ADR-0021 §2 (no copyleft source in a session that edits this repository)
- **Governs:** `crates/xtask/src/license_text.rs`,
  `crates/xtask/src/license_text/`, `tools/license-text-allow.txt`,
  `crates/xtask/src/gates.rs`, `.github/workflows/ci.yml`,
  `THIRD_PARTY_ASSETS.md`, `LICENSE-MIT`, `LICENSE-APACHE`

This page is for anyone who wants to use the engine and asks who wrote
it. It is not legal advice, and no lawyer wrote or read it
(`D-2026-12-19.3`).

## Context

Coding agents write almost all of the engine's code, and no person
reviews it. That raises two questions.

**Who is the author?** In the United States, a work needs a human one:

- The Copyright Office's report *Copyright and Artificial Intelligence,
  Part 2: Copyrightability* (January 2025, <https://www.copyright.gov/ai/>)
  finds that what an AI generates is protected only where a person
  determined enough of its expression, and that prompts alone, as the
  tools work today, don't. A person's own selection and arrangement of
  the output, and their changes to it, can be protected.
- *Thaler v. Perlmutter* (D.C. Circuit, March 2025) holds that a work
  whose only named author is a machine can't be registered.

So parts of the engine may have no copyright at all.

**Is any of it someone else's?** A model can repeat code it was trained
on. Under the GPL or a license like it, such code would bind every game
that ships the engine. `cargo deny` reads the licenses of crates
(ADR-0002 §8), not code pasted into ours.

Nick decided on 2026-12-19 ([`decisions.md`](../decisions.md), the legal
stance, §2): "I want Shuyi Engine to be loose on purpose, very permissive
license, FOSS, etc." Of the options, he chose none by name, so the
default was recorded as `D-2026-12-19.4`:

> **Agent-written code gets a one-page policy and a check.** 2847 writes
> it as an ADR: Nick's decisions and plans are the human part, agent code
> is accepted when the gates pass, the license is MIT OR Apache-2.0, and
> code copied under another license is refused; CI fails license text
> pasted into a PR. `LICENSE-MIT`'s line stays `Copyright (c) 2026 Nick
> Wentz`.

## Decision

1. **The human part is the decisions, and they are written down.** Nick
   decides what the engine is, what goes into it and in what order. The
   record is [`decisions.md`](../decisions.md) in his own words, and the
   selection and arrangement in the tickets (`tickets/`) and the ADRs.
   Each PR's `[NNNN]` title names its ticket (ADR-0092), so a line of
   code leads back to the decision behind it.
2. **Agent output is accepted by the gates.** The tests, the lints and
   the checks of CI are the review (`AGENTS.md` rule 6). An agent's commit
   says so in its `Co-Authored-By:` trailer; the trailers stay as they
   are, and history isn't rewritten.
3. **The copyright line stays** `Copyright (c) 2026 Nick Wentz`, and the
   license stays MIT OR Apache-2.0. Code with no human author is at worst
   in the public domain, which is looser than the license: whoever keeps
   the license's terms has every right they need either way, so the line
   costs a user nothing.
4. **Code copied under another license is refused**, whoever or whatever
   wrote it down. A file taken on purpose is a third-party asset: a
   license ADR-0002 §8 allows, its text beside it, and a row in
   [`THIRD_PARTY_ASSETS.md`](../../THIRD_PARTY_ASSETS.md).
5. **GPL, LGPL, AGPL or MPL source is never pasted into, or kept open in,
   a session that edits this repository.** Work on a copyleft program (the
   DOOM port) is done in sessions of its own repository, and this
   repository's side in another. Its documentation may be read, and the
   program run as a black box.

   ADR-0021 §2 already bars reading another implementation's source for
   the pieces it covers (sound, controllers, the web's glue, the window).
   Both rules govern what an agent *reads*. Neither governs what its model
   remembers from training, so this isn't a clean room in the legal sense,
   where one team reads and another, that never has, writes.
6. **A check looks for license text.** `cargo xtask check-license-text`
   reads each line a branch adds, in CI's `tickets` job on every pull
   request and in the full local gates, and fails one that holds a phrase
   of its list (the copyleft licenses' names, MIT's and Apache-2.0's
   opening words, "All rights reserved", an SPDX header), or starts with a
   copyright notice. License text belongs in a notice file
   (`LICENSE-*` at the root, `*LICENSE*.txt`, `*NOTICE*`); snapshots,
   `tickets/` and `docs/` aren't read.
   [`tools/license-text-allow.txt`](../../tools/license-text-allow.txt)
   lists every other path that may hold some, each with why, and for a
   file that only names one license, that phrase alone. Our own files
   carry no SPDX header: the licenses at the root cover them.

## Consequences

- Code pasted with its notice, the common careless copy, doesn't merge.
- **The check can't see** a snippet whose notice was stripped, one a
  model repeats from memory without it, code renamed or translated from
  another language, a license its list doesn't name (`BSD 3-Clause`
  alone), a phrase broken over two lines, or a file git diffs as binary.
  §5 lowers that risk and nothing here removes it. Whoever recognises
  their code can report it, and it comes out.
- A new comment that names a refused license ("left out: it is under
  …") needs a line in the allow file.
- If a court finds that a part has no copyright, its MIT and Apache-2.0
  conditions (keeping the notice, the patent terms) may not bind there.
  Nick accepts that: the engine is meant to be loose.

## Alternatives considered

- **The check alone, with no page.** It would leave anyone adopting the
  engine to guess at the first question.
- **Matching snippets against a database of open-source code** (SCANOSS,
  ScanCode's index). It would find copies without a notice, but it sends
  our code to an outside service or needs a very large index, and
  reports short common code as copies.
- **An SPDX header in every file.** Common elsewhere, but it adds a line
  to every file that says what the root's licenses say, and it would hide
  a pasted header among ours.
- **Another copyright line** ("and contributors", or none). It changes
  nothing for a user, and Nick keeps his (`D-2026-11-30.2`).
- **A lawyer's opinion.** Nick wants none (`D-2026-12-19.3`).
