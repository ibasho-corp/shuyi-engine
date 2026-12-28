# The ticket commands other tools read

A tool outside the engine (Shuyi Crew, or any other) reaches the engine's
tickets only through the commands below, which the engine owns
([ADR-0210](adr/0210-shuyi-crew-lives-outside-the-engine.md) §3). Their
answers are versioned: each JSON answer names its schema, each schema is
a file checked in here, and a change that breaks a reader raises the
version and says so on a line a tool can read
([ADR-0211](adr/0211-ticket-commands-versioned-json.md), ticket 3770).

Run them from the engine's checkout, at the revision the tool pins.

## The commands

| Command | Arguments | Answer | Schema |
|---|---|---|---|
| `cargo xtask tickets ready --json` | `[--all] [--game-repo <path>] [--crew-repo <path>]` | the tickets that can start, in the order a session takes them | [`ready.v1`](../tools/ticket-commands/ready.v1.schema.json) |
| `cargo xtask tickets footprint <NNNN> --json` | one ticket id, open or done | the files, folders and shared resources the ticket will likely touch, each with why | [`footprint.v1`](../tools/ticket-commands/footprint.v1.schema.json) |
| `cargo xtask tickets conflicts <NNNN> <MMMM>… --json` | two ids or more, or one with `--open` (each open PR too) | each pair: together or apart, its score and why, and whether an `apart` is trusted | [`conflicts.v1`](../tools/ticket-commands/conflicts.v1.schema.json) |
| `cargo xtask tickets doubt [<NNNN>…] --json` | none (every open ticket), or the ids a doubt must name | where the open tickets' graph is probably wrong | [`doubt.v1`](../tools/ticket-commands/doubt.v1.schema.json) |
| `cargo xtask tickets graph --json` | `[--game-repo <path>] [--crew-repo <path>]` | every open ticket, ready or not: its milestone, what it waits for, what it needs of Nick, whether it is parked, and how a worker starts it | [`graph.v1`](../tools/ticket-commands/graph.v1.schema.json) |
| `cargo xtask tickets show <NNNN> --json` | one ticket id, open or done | the ticket as a work item: its title, the sections a worker reads, its acceptance criteria | [`show.v1`](../tools/ticket-commands/show.v1.schema.json) |
| `cargo xtask charter` | none | the standing rules every ticket keeps, short enough for each context pack | none: text, below |
| `cargo xtask outline [<path>…]` | paths, or with none, one a line on stdin | each file's items or headings with their line ranges | none: text, below |
| `cargo xtask tickets docs <NNNN>` | one ticket id, open or done; `[--limit N]` (10) | the docs search's hits for the ticket's title, as `shuyi docs` prints them | none: text, below |
| `cargo xtask tickets pr-state <branch>` | a branch of `origin` | where its pull request stands, one word | none: text, below |
| `cargo xtask tickets pr-wait <branch>` | a branch of `origin` | nothing: it returns when the open pull request changed, or after 15 minutes | none: text, below |
| `cargo xtask tickets pr-ready <branch>` | a branch of `origin` | whether its pull request can be merged now | none: text, below |
| `cargo xtask next-id ticket <block>` or `next-id adr` | `[--count <n>] [--dry-run]` | the next free ids, reserved for the checkout's branch unless `--dry-run` | none: text, below |

Each command's text form, without `--json`, is for a person and promises
nothing.

### The JSON answers

Every answer is one JSON object, pretty-printed, ending in a newline. Its
first field is `schema`, `shuyi-tickets/<command>/v<N>`: the schema the
rest keeps to, [`tools/ticket-commands/<command>.v<N>.schema.json`](../tools/ticket-commands/)
(JSON Schema, draft 2020-12). A field the schema lists as `required` is
always written; any other may be absent. Warnings go to stderr, as
`warning: …`.

- **`ready`**: `ready`, each ready ticket's `id`, `title`, `position`
  (from 1, the order the text prints), `rank` (its `rank:`, or null) and
  `roadmap_row` (the line of the first `docs/ROADMAP.md` row naming it,
  or null). `unread`, when some tickets wait only on game tickets that
  couldn't be read: `why`, and those `tickets`. With `--all`, `waiting`:
  each other open ticket's `id`, `title`, `waits_for` (the ids it waits
  for) and `reason` (as the text prints it: `after 2100, game#1300`,
  `parked`, `in progress`). Without `--all`, no `waiting`.
- **`footprint`**: `ticket`, `paths`, `resources` and `lift_words`.
- **`conflicts`**: `hold_at_permille`, `hold_lift_permille`, and `pairs`.
- **`doubt`**: `doubts`, each with its `kind`, `tickets` and `evidence`.
- **`show`**: Shuyi Crew's `shuyi-crew/item/v1` (its
  `docs/schemas/item.v1.json`), with `schema` and `id` beside it: `title`
  (the frontmatter's), `goal` (always null: the title is the goal),
  `text` (the sections `## Context`, `## Open questions`, `## Scope`,
  `## Implementation steps` and `## Tests required` the ticket has, in its
  order, each with its heading, verbatim; null when it has none) and
  `acceptance` (each box of `## Acceptance criteria`, its words after the
  box, a criterion's lines joined by one space). An unknown id exits 1,
  naming it. Shuyi Crew's `context.item` runs it.
- **`graph`**: Shuyi Crew's `shuyi-crew/graph/v1` (its
  `docs/shuyi-crew-ron.md`, *The graph JSON, version 1*), with `schema`
  beside it: `items`, every file of `tickets/open/` once, in `ready`'s
  order (the ready ones first, then the rest). Each item's `id`;
  `title` and `milestone`, the front matter's as written (`Engine: 3D`);
  `waits_for`, the ids it still waits for as `ready --all` reads them
  (a sibling's that couldn't be read stays, with `ready`'s warning on
  stderr); `human`, its `nick_input` unless `none` (`decision`,
  `setup`, `sign-off`); `parked`, `true` for a `Parked:` title;
  `reason`, for a ticket neither parked nor waiting, as `ready` words it
  (`in progress`, `status: blocked`, the lint's failure); `branch`,
  `t<id>-<slug>` from its file's name; `model` and `effort`, the front
  matter's. A field with no value is absent, and `agents` is never
  written. Shuyi Crew's `commands.graph` runs it (`course`, and `plan`,
  `status` and `land` when the profile names it); the profile names it
  once the pinned Shuyi Crew reads `commands.graph`
  ([`crew-pins.md`](crew-pins.md)).

Each schema's descriptions say what a field means.

### `charter`

Text: one line saying what it is and where the whole is
([`standing-rules.md`](standing-rules.md)), a blank line, then one rule a
line, ``- `D-2026-10-14.1`: <its text>``: the rules in force of the topics
[`tools/charter.ron`](../tools/charter.ron) names, read from
[`decisions.md`](decisions.md), each once, in the standing-rules page's
order, links reduced to their text and the "(narrowed by …)" note left
out. Shuyi Crew's `commands.charter` runs it, and counts each list line led
by a code span as a rule, the span its id. `cargo xtask charter --check`
(CI's `tickets` job) fails an answer over 10,240 bytes, and a topic of
`tools/charter.ron` with no comment above it saying why every ticket needs
it.

### `outline`

Text: for each path, a line `## <path>`, then one line an item, its kind,
its name and its line range (`pub fn draw  L120-L184`), a blank line
after each file. A `.rs` file gives its `pub` items (and `pub(…)` ones) at
its top level and in its `pub mod`s, and each `impl` block there with its
`pub` items indented two spaces under it; a file with none gives its
top-level items whatever their visibility, its `use`s and modules left
out. A Markdown file gives its headings outside fences and front matter,
each to the line before the next heading of its level or higher. A
folder gives each `.rs` and `.md` file right in it, in name order, each
under its own `## ` line. Anything else, and a path that doesn't exist,
gives `(no outline)`. A path is read under the checkout's root. Shuyi
Crew's `context.outlines` runs it, the item's paths on stdin; a pack over
its budget loses its outlines first, a line at a time from the end.

### `tickets docs`

Text: the docs search's answer for the ticket's title (its front
matter's), as `shuyi docs <title> --limit N` prints it: each "how do I"
row, then each hit, its score, title and kind, its path and anchor, its
page's URL and an excerpt. It runs this checkout's `shuyi` (`cargo run -q
-p shuyi-cli`), so the corpus is the checkout's
([ADR-0154](adr/0154-the-docs-search-bm25-over-an-embedded-corpus-at-the-pinned-revision.md)).
An unknown id exits 1, naming it. Shuyi Crew's `context.docs` runs it.

### `tickets pr-state`, `pr-wait` and `pr-ready`

What Shuyi Crew watches a pull request by (`shuyi-crew.ron`'s
`land.pr_state`, `pr_wait` and `pr_ready`, ticket 4740). Each reads the pull
request of a branch of `origin`, never a fork's of the same name: the open
one, else the newest. None changes anything, and a `git` or `gh` that fails
is an exit other than 0 with why on standard error.

- `pr-state` prints `open`, `merged`, `closed` or `none`.
- `pr-wait` prints nothing. It runs `gh event listen` (gh 2.108 or newer)
  for the pull request's state, a push, a conflict, a finished check suite,
  a review and a comment, and returns on the first or after 15 minutes. With
  no open pull request, or a `gh` that can't listen, it fails, and the
  watcher reads on time alone.
- `pr-ready` prints a word and why on its first line, the first row that
  holds:

  | Answer | When |
  |---|---|
  | `not-ready <what>` | no pull request, or it is closed, merged or a draft |
  | `not-ready failed: <checks>` | the newest run of a check on the head commit failed, was cancelled or timed out |
  | `not-ready conflicts with main` | git finds a conflict with the base's tip on `origin` |
  | `not-ready <n> review threads open` | a review thread is unresolved |
  | `pending <what runs>` | a check still runs, `ci-result` hasn't passed on the head commit, or not every check and thread was read |
  | `pending …`, with `settling` alone on the second line | all else holds, and only GitHub's answer on the merge is behind |
  | `ready <a note, or nothing>` | the rest; the note says when `main` moved since the checks ran |

  CodeRabbit's own check never counts.

### `next-id`

One id a line on stdout (`3703`, or `0211` for an ADR), and nothing else
there; warnings on stderr, as `warning: …`. `--count 3` prints three
lines. It exits non-zero on an error, which stderr says; an id printed is
reserved even then, unless `--dry-run`.

An id printed is **not reserved** when the reservation couldn't be made:
a checkout with no branch (a detached `HEAD`), or a push of the
reservation's ref that `origin` refused (no rights, offline). Then
stderr says so (an error, or a warning that it is printed unreserved),
and the tool reserves it before using it: `cargo xtask next-id reserve
ticket <id>` (or `adr <id>`) from the branch that will use it. The ticket
lint fails a PR whose new id isn't reserved for it.

## What breaks one

`cargo xtask ticket-commands --check` (CI's `tickets` job, on every PR)
compares each command's highest schema with the highest at the merge
base of the PR, as a reader that validates each answer against the
schema it knows. A break is:

- a field removed or renamed;
- a field's type changed, wider or narrower;
- a name added to or removed from `required` (a field no longer always
  written fails a reader that requires it);
- an `enum` value or a variant added or removed (a new `doubt` kind is a
  break: a validating reader refuses it);
- a bound or a format changed (`minimum`, `maximum`, `format`: a `u16`
  that becomes a `u32` stays an `integer` but loses its `maximum`);

compared through `properties`, `items`, `$defs`, `$ref` and `anyOf`. A
new field that isn't always written, and new words in a `description`,
break nothing.

A break raises the command's version by one: a new file
`<command>.v<N+1>.schema.json`, and the old one stays as it was, the
record of what that version was. A version raised with no break fails.

**Each engine commit answers one version.** The engine pins the Shuyi
Crew release that reads these commands (`tools/crew/Cargo.toml`), and
CI's `crew` job runs the two together ([`crew-pins.md`](crew-pins.md)):
a PR that breaks a command moves that pin in the same PR to a Shuyi Crew
release that reads the new version. A tool that pins the engine reads `schema`,
and speaks the version its pinned engine answers.

## How a tool finds a break

A PR that breaks a command carries a line, in its done ticket's
`## Completion notes` and in its body:

```text
Ticket commands: conflicts v2: verdict.reasons is a list of objects
```

`Ticket commands:`, the command and its new version, then what a reader
changes. The squash commit's message is the PR's body, so a tool moving
its pin reads the `Ticket commands:` lines of the PRs merged between its
old pin and its new one (`gh pr list --state merged --search
"Ticket commands:"`, or `git log <old>..<new>`), as a game reads the
`Breaking:` lines ([`change-feed.md`](change-feed.md)). `--check` fails a
break without its line. The changelog doesn't list these lines: they are
for tools, not games.

## Changing a command's answer

1. Change the report type (`crates/xtask/src/tickets/`), then run
   `cargo xtask ticket-commands --write`, which rewrites the current
   version's file. The test
   `the_checked_in_schemas_are_what_the_report_types_generate` fails
   until you do.
2. Run `cargo xtask ticket-commands --check`. When it says the change
   breaks a reader, put the old file back as the base has it, raise the
   command's `Report::VERSION` in `crates/xtask/src/ticket_commands.rs`,
   run `--write` again, and write the `Ticket commands:` line in the
   ticket's notes and the PR body.
