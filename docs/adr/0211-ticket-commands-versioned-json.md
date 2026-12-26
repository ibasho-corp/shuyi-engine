# ADR-0211: The ticket commands' JSON is versioned, and a break says so on a `Ticket commands:` line

- **Status:** Accepted
- **Date:** 2026-12-12
- **Related tickets:** 3770 (this), 3772 (the engine pins the Shuyi Crew
  that reads these commands)
- **Amends:** ADR-0210 §3 (the commands' JSON is versioned, each with a schema, and a break is announced)
- **Governs:** `crates/xtask/src/ticket_commands.rs`,
  `crates/xtask/src/tickets/ready.rs`, `crates/xtask/src/ids.rs`,
  `tools/ticket-commands/`, `docs/ticket-commands.md`

## Context

ADR-0210 §3 made the engine's ticket commands the seam a sibling tool
reads: `cargo xtask tickets ready`, `tickets footprint --json`,
`tickets conflicts --json`, `tickets doubt --json` and `cargo xtask
next-id`. It said the engine owns their JSON and the tool adapts, but
promised nothing about it: `footprint`, `conflicts` and `doubt` printed
`serde_json` of report types whose fields change with their tickets,
`ready` had no JSON, and `next-id`'s form was written nowhere.

The engine's public API has a gate and a `Breaking:` line for each break
(ADR-0038), and the tool contract a version that rises only on a break
(ADR-0150). These commands are `xtask`, outside both. A tool that pins an
engine revision, as the game does and as Nick asked Shuyi Crew to on
2026-12-12, had nothing to read when moving its pin but the outputs
themselves.

## Decision

**1. Each answer names its schema.** Every `--json` answer of `ready`,
`footprint`, `conflicts` and `doubt` is a `ticket_commands::Answer`: a
first field `"schema": "shuyi-tickets/<command>/v<N>"`, then the report's
fields (`#[serde(flatten)]`). `ready --json` is new, from an owned
`ready::Report` beside the text form; `doubt`'s answer becomes an object,
`{"schema": …, "doubts": [...]}`, so it can carry the tag. Each report
type's version is its `ticket_commands::Report::VERSION`, in one file.

**2. Each version has a schema file.** `cargo xtask ticket-commands
--write` writes `tools/ticket-commands/<command>.v<N>.schema.json` from
the type with `schemars` (serialize-side settings: a field always
written is `required`; `schema` is a `const`). A test, and `--check`,
fail when a file differs from what its type generates, naming `--write`.
No JSON Schema validator is added: an answer keeps to its schema when it
reads back into its type and its top-level keys are the schema's
properties, the required ones among them.

**3. What breaks one.** `cargo xtask ticket-commands --check` compares
each command's highest schema at `HEAD` with its highest at the merge
base of the PR's base and `HEAD` (as `docs-rules` finds it), so a `main`
that moved on is not compared. It reads them as a reader that validates
against the schema it knows: `contract::compat`'s walk with a third
side, `Side::Validated`. A field gone or renamed, a type gained or lost,
a name added to or gone from `required`, an `enum` value or a variant
added or gone, and any other keyword changed (`format`, `minimum`,
`maximum`) is a break, recursively through properties, items, `$defs`,
`$ref` and `anyOf`. A new optional field and new words (`description`)
are not. The `schema` property itself is left out, since its `const`
names the version.

**4. A break raises `<N>` by one,** in a new file: the old file stays as
the base has it, the record of what that version was. A version raised
with no break fails, and so does a raise of two or a lowered version.

**5. Each engine commit answers one version.** The engine pins the Shuyi
Crew that reads these commands and CI runs the two together (3772
builds the pin), so
no reader needs an older version than the engine's own: a PR that breaks
a command moves that pin, in the same PR, to a Shuyi Crew commit that
reads the new version. The engine keeps no code for answering an older
version.

**6. The line.** With a break, the done ticket's `## Completion notes`
carry `Ticket commands: <command> v<N>: <what a reader changes>`, read
with the reader `docs-rules` uses for its marks
(`tickets::notes_lines`), and the PR body carries it too, as a
`Breaking:` line is carried (the squash message is the PR body). In CI
(`--pr-branch`), a break without its line fails; locally it warns; a PR
that is no ticket's work is reported, not failed. `--check` is a step of
CI's `tickets` job.

**7. `next-id`'s form.** One id a line on stdout and nothing else;
warnings on stderr as `warning: …`. `ids::print` is the one printer, so
a test holds it.

**8. Not a changelog entry.** `Ticket commands:` lines are for tools,
not games; `cargo xtask changelog` doesn't read them.

## Consequences

- A tool reads `schema` first and knows what it holds; moving its pin, it
  reads the `Ticket commands:` lines of the merged PRs in between.
- A field a ticket adds to a report is free if optional; anything else
  is a version, a file and a line, so a careless rename can't slip past.
- Validating readers are strict: even a new `doubt` kind is a break. A
  tool that tolerates new values pays for the strictest reader.
- `doubt --json` changed shape (an array became an object) as it got its
  first version; crew#0002, its only reader, adapts with its pin.
- The schemas live in `tools/`, not in `crates/cli/schemas/`: they are
  `xtask`'s, outside the tool contract and its `VERSION`.

## Alternatives considered

- **A `schema` field declared in each report type.** `Footprint` is also
  built for every PR's footprint in `conflicts`, and its tests build it;
  the `Answer` wrapper gives the same JSON, the tag first, without a
  field every builder must fill.
- **A JSON Schema validator crate** to check the answers. A round trip
  through the type and the keys against the schema's properties holds
  the same promise, and adds no dependency.
- **`contract::compat`'s answer side as it is.** It lets an answer gain
  enum values and variants, as the contract's clients tolerate them; a
  reader of these commands that validates would refuse a new `doubt`
  kind.
- **Keeping old versions answerable** (`--schema v1`). The engine pins
  its reader, so no reader needs one; the old file is kept as a record.
- **The schemas under `crates/cli/schemas/`.** That folder is the tool
  contract's, whose `VERSION` these commands must not move (ADR-0210 §1).
