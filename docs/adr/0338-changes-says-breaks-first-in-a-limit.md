# ADR-0338: `changes` says what a game must act on first, fits its text in a limit, and the feed's cut lines are made whole

- **Status:** Accepted
- **Date:** 2027-01-02
- **Related tickets:** 4084; 4571 (the API lines a game names); 4572 (the issue kept by `changes` itself)
- **Amends:** ADR-0171 §6 (the workflow passes a limit and cuts nothing itself); ADR-0169 §4 (an earlier entry is written again when a line of it was published cut)
- **Governs:** `crates/cli/src/contract/changes/`,
  `crates/xtask/src/changes.rs`, `crates/xtask/src/tickets.rs`,
  `templates/shuyi-default/base/.github/workflows/engine-changes.yml`

## Context

A new game's weekly issue held the first 60,000 bytes of `changes`'s
text. The text listed each entry's API lines before its `Breaking:` and
`Behaviour:` lines, so on the live feed a week's issue held none of
either. The lines themselves ended where the ticket's notes wrapped:
`tickets::notes_lines` read one physical line, and the feed published
half sentences.

## Decision

1. **The text is in order of weight**, over the whole range and not entry
   by entry: `Breaking:` lines; the default features this game misses
   (ADR-0336); migrations with a call site; `Behaviour:` lines; the other
   migrations; then `## API`. A missed default feature comes second, as it
   names a line of the game's own `Cargo.toml` to decide on, and is one
   line where a migration is twenty. The lines of one pull request stand
   under its number and subject (`subjects`, a new field of an entry).
2. **Quiet API lines are counted in the text**, one count a crate:
   derived and automatic impls, their methods, and repeats. The JSON has
   every line.
3. **`--max-bytes`** (2,000 or more) bounds all the command prints. The
   text is a list of units, each a line or a migration; the longest start
   of the list that fits is kept, then a line says how many of each kind
   were left out and the command that prints them. It is a field of
   `ChangesInput` that no schema has: the JSON answer, which MCP serves,
   is never cut.
4. **A marked line is read to its end** by `tickets::notes_lines`, for
   every reader of it: to a blank line, a list marker, a fence, a heading
   or the next mark.
5. **The feed mends itself.** Each `cargo xtask changes` compares the
   published lines with their done tickets. One that is exactly the first
   physical line of a longer one is replaced by the whole line, with the
   names `unnamed` keeps out scrubbed. Any other is kept as published.

## Consequences

- The breaks are always first in a game's issue, and the body always fits
  GitHub's limit, even when the breaks alone pass it.
- The published entries are mended by the first build of the site after
  the merge; the builds after it find nothing to change.
- A game that copied the workflow keeps its own cut until it takes the new
  file, and the new file needs an engine with `--max-bytes`.
- A wrapped line that happens to start with a capitalized word and a colon
  ends the line above it early.

## Alternatives considered

- **A script run once over the live feed.** The live site is the feed's
  only store, and only its build writes it.
- **Marks from a fixed list.** The done tickets have dozens, and one not
  listed would publish internal notes as part of a break.
- **A limit in MCP's answer.** An agent reads the JSON, and 4571 makes
  that smaller by what the game names.
