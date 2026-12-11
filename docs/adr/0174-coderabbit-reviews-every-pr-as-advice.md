# ADR-0174: CodeRabbit reviews every PR, quietly, and its comments are advice

- **Status:** Accepted
- **Date:** 2026-11-29
- **Related tickets:** 3584, 3585
- **Governs:** `.coderabbit.yaml`, `crates/xtask/src/pr_size.rs`

## Context

No person reads the engine's code before it merges. Tests are the
review (`AGENTS.md` rule 6), and CI adds SonarCloud (ADR-0017), CodeQL,
zizmor, actionlint, clippy pedantic, the API check (ADR-0038) and
mutation testing. Each of those checks a rule. None of them reads a
diff and asks whether it does what its ticket says.

CodeRabbit is an AI reviewer that does read the diff. It comments on a
PR's lines and is free for public repositories. Nick installed its
GitHub App on this repository on 2026-11-29, as a trial
([`decisions.md`](../decisions.md), *2026-11-29*).

Its defaults clash with how this repository works:

1. **Its summary edits the PR's body.** The body is the squash message
   and holds the `Follow-ups:`, `Breaking:` and `Behaviour:` lines that
   the changelog and the game's watcher read.
2. **It replies on its own in its threads.** The sessions run with
   Auto-fix and *address comments* on, so a bot reply wakes a session,
   the session's answer wakes the bot, and the two loop.
3. **It runs its own linters:** clippy, actionlint, markdownlint,
   yamllint and LanguageTool. Those repeat CI's pinned tools, or
   contradict the docs' own style.
4. **It reviews files a tool writes**, and Dependabot's bumps.
5. **It plans GitHub issues on its own**, including the weekly `sonar`
   and `advisory` issues, which have their own skills.

Independent measures put its false positives low among AI reviewers
(Signal65, 2026). A 2026 study of developers' replies to its comments
found that wrong, redundant and out-of-scope suggestions were the main
reason comments were turned down. So some comments will be wrong, and
the agents need a rule for those.

## Decision

1. **`.coderabbit.yaml` at the root** holds every setting, each with
   why. It is checked against CodeRabbit's V2 schema, which rejects
   unknown keys:
   - **No summary in the body:** `reviews.high_level_summary: false`.
   - **The `chill` profile, with nothing decorative:** no poem,
     sequence diagram, effort estimate, related issues or PRs, labels,
     reviewers or fortune.
   - **No thread replies on its own:** `chat.auto_reply: false`.
   - **No linters that duplicate CI's:** clippy, actionlint,
     markdownlint, yamllint and LanguageTool are off. Gitleaks,
     shellcheck and the GitHub checks stay on.
   - **No review of tool-written files:** `reviews.path_filters` leaves
     out what `cargo xtask pr-size` leaves out as written by a tool.
   - **No review of Dependabot's PRs or Nick's News posts:**
     `auto_review.ignore_usernames` and `ignore_title_keywords`.
   - **No issue planning or enrichment.**
   - **Learnings stay local to this repository.** It reads `AGENTS.md`,
     `CLAUDE.md` and the skills as its guidelines by default, so they
     are not copied into the file.
2. **Its comments are advice.** A real one is fixed. A wrong one gets
   one reply saying why, and its thread is resolved. One worth doing
   that is outside the ticket becomes a ticket. The procedure is in
   `AGENTS.md` rule 6 and the `work-ticket` skill §6.
3. **It is never a gate.** No required check and no auto-approval. A
   session never waits for its review.
4. **Ticket 3585 judges the trial after three weeks.** It counts the
   comments that led to a fix, the comments turned down, and the
   agent turns its reviews woke. Then it keeps, tunes or removes the bot.

## Consequences

- Every PR gets a second reading of its logic, at no cost.
- Each review wakes the PR's session once under Auto-fix, with all
  of that review's comments (seen on #714). The `chill` profile
  and the filters keep the count down, and 3585 measures it.
- A wrong comment costs one reply. A gate is never weakened for one.
- Two files must agree when the generated paths change: the path
  filters and `pr-size`'s `classify`. Nothing checks that they agree.
  A missed path only costs a review of a generated file.
- The game repository is private, so it is not covered. Its own
  repository would decide that.

## Alternatives considered

- **CodeRabbit at its defaults:** it would rewrite the squash message,
  and its replies would loop under Auto-fix.
- **The `quiet` profile:** it posts only the most important comments
  and puts the rest in its summary, which no session reads. For a trial
  that measures usefulness, too little would reach the agents.
- **A required check on its review:** a wrong comment would block a
  merge, and tests are the review.
- **No AI reviewer (CI's gates only):** no check reads a diff against
  its ticket. A free trial is cheap to undo.
- **A Claude review job in CI:** it would cost API money each PR, and
  CodeRabbit is free here.
