---
id: "3722"
title: "A new game hears what changed in the engine each week: the template's engine-changes workflow keeps one issue with shuyi changes' answer"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["3456"]
nick_input: none
completed: 2026-11-29
---

# 3722 — A new game's weekly engine-changes workflow

## Context

Split from 3456 at its **Split:** point (the op, its wiring and tests
came to about 1,950 counted lines). 3456 built `shuyi changes`
(`crates/cli/src/contract/changes.rs`, ADR-0171, `docs/contract.md`):
what changed in the engine since a game's pin, from the change feed on
the engine's site (3455, ADR-0169), with each migration's call sites in
the game's code. It exits 0 when the pin is current, 1 when something is
new, and with `--json` answers `ok` and `error`. ADR-0171 §6 decided
this ticket's part: a new game watches its own pin with its own
`GITHUB_TOKEN`, which is how the engine reaches games that hold none of
our tokens (Nick, 2026-11-28).

**From 3456 (done):** a draft of the workflow, written and checked
there, is below. Over 3456's tree, `zizmor --offline` found nothing in
it (at every severity) and `actionlint` passed (no `shellcheck` on that
machine: CI's `templates` job runs actionlint over a new game's
workflows with it). CI's `templates` job already runs `cargo shuyi
changes --feed <fixture> --from <its newest>` in a fresh game.

```yaml
name: Engine changes

# Once a week, what changed in the engine since this game's pin, the
# engine's commit or release in Cargo.lock (`cargo shuyi changes`, the
# engine's ADR-0171): each change past it, and where the game's code holds
# what a migration renames. While there is something, one open issue
# labelled `engine-changes` holds it, edited each week; once the pin is
# current, the issue is closed. An agent or a person moves the pin from it:
# the answer is the plan.
#
# It reads only the engine's public site
# (https://zafnok.github.io/shuyi-engine/changes/changes.json), and writes
# the issue with this repository's own token: the engine holds none of
# yours. Delete this file to turn it off.

on:
  schedule:
    - cron: "17 6 * * 1"
  workflow_dispatch:

permissions:
  contents: read
  issues: write

env:
  CARGO_TERM_COLOR: always

jobs:
  changes:
    name: engine changes
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - run: rustup show
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
      - name: Set up Linux
        run: bash scripts/setup-linux.sh
      # `--json` says whether it ran and whether the pin is current; the
      # text is the issue's body. An error (no network, a feed this game's
      # tools can't read) fails the run and leaves the issue as it was.
      - name: What changed since the pin
        id: changes
        run: |
          cargo shuyi changes --json > "$RUNNER_TEMP/changes.json" || true
          if ! jq -e '.error == null' "$RUNNER_TEMP/changes.json" > /dev/null; then
            cat "$RUNNER_TEMP/changes.json"
            echo "::error::cargo shuyi changes didn't run"
            exit 1
          fi
          current=$(jq -r '.ok' "$RUNNER_TEMP/changes.json")
          echo "current=$current" >> "$GITHUB_OUTPUT"
          if [ "$current" != true ]; then
            {
              echo "What changed in the engine since this game's pin, from \`cargo shuyi changes\`"
              echo "(\`.github/workflows/engine-changes.yml\`, edited each week)."
              echo
              cargo shuyi changes || true
            } > "$RUNNER_TEMP/body.md"
            # An issue's body holds at most 65 536 characters.
            if [ "$(wc -c < "$RUNNER_TEMP/body.md")" -gt 60000 ]; then
              head -c 60000 "$RUNNER_TEMP/body.md" > "$RUNNER_TEMP/cut.md"
              printf '\n\n…cut here: run `cargo shuyi changes` for the rest.\n' >> "$RUNNER_TEMP/cut.md"
              mv "$RUNNER_TEMP/cut.md" "$RUNNER_TEMP/body.md"
            fi
            cat "$RUNNER_TEMP/body.md"
          fi
      - name: Keep the engine-changes issue
        env:
          GH_TOKEN: ${{ github.token }}
          GH_REPO: ${{ github.repository }}
          CURRENT: ${{ steps.changes.outputs.current }}
        run: |
          issue=$(gh issue list --label engine-changes --state open --json number --jq '.[0].number // empty')
          if [ "$CURRENT" = true ]; then
            if [ -n "$issue" ]; then
              gh issue close "$issue" --comment "the engine pin is current"
            fi
            exit 0
          fi
          gh label create engine-changes --force --color 0e8a16 \
            --description "What changed in the engine since this game's pin"
          if [ -n "$issue" ]; then
            gh issue edit "$issue" --body-file "$RUNNER_TEMP/body.md"
          else
            gh issue create --title "Engine changes since this game's pin" \
              --label engine-changes --body-file "$RUNNER_TEMP/body.md"
          fi
```

## Nick input

None.

## Scope

**In:**
- **`templates/shuyi-default/base/.github/workflows/engine-changes.yml`**,
  the draft above, checked again against the template's `ci.yml` (its
  actions' pins and set-up steps may have moved since):
  - on `schedule` (weekly, Monday 06:17 UTC) and `workflow_dispatch`;
    `permissions: contents: read, issues: write`;
  - `cargo shuyi changes --json` says whether it ran (`error`) and
    whether the pin is current (`ok`); an error fails the run and leaves
    the issue as it was;
  - not current: edits the one open issue labelled `engine-changes`, or
    creates it with the label (`gh label create engine-changes --force`
    first), titled "Engine changes since this game's pin", its body the
    text answer (`--body-file`, never the text in the command line), cut
    under GitHub's 65,536 characters with a line saying so;
  - current: closes that issue, if open, with a comment "the engine pin
    is current";
  - its top comment says what it does, that it reads only the engine's
    public site, and that deleting the file turns it off;
  - no input of an event reaches a `run:` line (zizmor's template
    injection rule).
- **The templates' `AGENTS.md`** (`templates/shuyi-default/base/AGENTS.md`):
  a row in the table of tools, "`cargo shuyi changes` | what changed in
  the engine since this game's pin, and where the game's code uses what
  a migration renames: run it before moving the pin", and one line saying
  the weekly workflow keeps an `engine-changes` issue.
- **The tests that list a new game's files:**
  `contract::new::tests::every_games_workflows_are_the_same_and_the_engines_export_is_theirs`
  gains the file, and `src/template/plans.golden` is written again
  (`SHUYI_BLESS=1 cargo test -p shuyi-cli --lib template`).
- **CI's `templates` job:** its step "changes over a fixture feed" also
  checks that the game has `.github/workflows/engine-changes.yml`.
- **The docs:** `docs/change-feed.md`'s *Finding a game's pin* and the
  book's *Tools for agents* (`site/content/learn/book/tools-for-agents.md`,
  the paragraph on `cargo shuyi changes`) say a new game runs it weekly
  and keeps the issue; ADR-0171 §6 drops "(ticket 3722 builds it)".

**Out (do not do):**
- The op itself: 3456.
- A pull request opened by the workflow that moves the pin: an agent or
  a person does that from the issue, with 2523's skill.
- Adding the workflow to Visions of Shuyi or other existing games: each
  game's own choice.

**Estimated size:** about 150 lines (the workflow 90, the tests and the
golden 20, docs 40).

## Implementation steps

1. Write the workflow from the draft; compare its pins and set-up steps
   with the template's `ci.yml`.
2. Add the `AGENTS.md` row and line; update the tests and the golden.
3. Add the check to CI's `templates` job; update the docs.
4. Run `zizmor` and `actionlint` on the workflow, and the gates.

## Acceptance criteria

- [x] A game made by CI's `templates` job has
      `.github/workflows/engine-changes.yml`, and actionlint passes it.
- [x] CI's zizmor job finds nothing in it.
- [x] The templates' `AGENTS.md` names `cargo shuyi changes` and the
      `engine-changes` issue.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the new game's workflows listed; the golden plans.
- CI: the `templates` job's fresh game has the workflow, and actionlint
  and zizmor pass it.

## Completion notes

- `templates/shuyi-default/base/.github/workflows/engine-changes.yml` is
  3456's draft, with the two changes below: its actions' pins (`actions/checkout` v7.0.1,
  `Swatinem/rust-cache` v2.9.3) and set-up (`rustup show`,
  `scripts/setup-linux.sh`) are still the template's `ci.yml`'s. Locally
  `actionlint` passed it (no `shellcheck` on this machine; CI's
  `templates` job has it) and `zizmor --offline --min-severity
  informational` found nothing.
- The templates' `AGENTS.md` has the `cargo shuyi changes` row and a
  line on the weekly `engine-changes` issue; the workflows test lists the
  file and `plans.golden` is blessed again; CI's `templates` job checks
  the fresh game has the file in "changes over a fixture feed".
- Docs: `docs/change-feed.md`, the book's *Tools for agents*, ADR-0171
  §6, and 2523's two mentions of this ticket rewritten as what holds.
- Deviations from the draft, from review on the PR: the feed is fetched
  once (`curl` to a file, both runs read it with `--feed`), and the text
  run must exit 1 with an answer on stdout and no problem code on stderr
  (a feed it cannot read also exits 1), or the run fails and leaves the
  issue as it was; a
  `concurrency` group keeps two runs from each creating an issue. CI's
  `templates` job runs the fresh game's step over a stand-in `cargo`: a
  report becomes the body, and a text run with `SH3004` fails the step
  (checked in WSL: it fails too on the step weakened to the exit alone).

Book: `site/content/learn/book/tools-for-agents.md` says a new game runs it weekly and keeps the issue.
Skills: none, `shuyi-new-game` already says to run `cargo shuyi changes` before moving the pin, and the game's `AGENTS.md` names the workflow; 2523's `shuyi-upgrade` skill reads the issue.
Follow-ups: none
