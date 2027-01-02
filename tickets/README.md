# Tickets

The backlog lives here as Markdown files. One ticket = one branch = one
PR; the PR moves the ticket from `open/` to `done/` (the `work-ticket`
skill).

```
tickets/
  README.md     ← you are here
  TEMPLATE.md   ← copy for new tickets (see the write-ticket skill)
  open/         ← todo / in-progress / blocked / parked
  done/         ← archived; moved here by the PR that completes the ticket
```

## Numbering

`NNNN-short-kebab-title.md`. Numbers are never reused. The slug is a few
words, not the whole title: no tracked path may be over 150 characters
(`cargo xtask check-paths`, ticket 2071; the `write-ticket` skill says why).

A number comes from `cargo xtask next-id ticket <block>` (`--count <n>`
for several), which reserves it for the branch's PR as the ref
`refs/shuyi/ids/ticket/NNNN` on `origin` (ticket 3564; ADRs the same, as
`refs/shuyi/ids/adr/NNNN`). **The guard:** the ticket lint fails a PR
that adds a ticket or an ADR whose number is neither on its base nor
reserved for the PR's head (`<owner>/<repo>:<branch>`), naming the fix,
`cargo xtask next-id reserve ticket NNNN`. Locally it warns.

| Ids | What |
| --- | ---- |
| `1119`–`1150` | Moved here from the game repository on 2026-10-14, keeping their numbers so links from the game still make sense |
| `20xx` | Repository and foundation: setup, CI, gates, releases |
| `21xx` | Core and simulation |
| `22xx` | Assets and formats |
| `23xx` | Frame, screens and skins |
| `24xx` | Input |
| `25xx` | Tools and AI support (CLI, MCP, skills) |
| `26xx` | Networking (new tickets; the first ones are 1140–1150) |
| `27xx` | Game styles and examples (new tickets; the first ones are 1119–1128) |
| `28xx` | Docs and community |
| `29xx` | Research |
| `30xx` | Export targets: platforms, devices, stores and performance budgets (ADR-0008, ADR-0012) |
| `31xx` | 3D and HD-2D: the fixed-point 3D space, meshes, the 3D view, cameras, the diorama skin, and their examples (ADR-0011) |
| `32xx` | Frame, screens and skins, continued: `23xx` filled up on 2026-11-03 |
| `33xx` | Export targets, continued: `30xx` filled up on 2026-11-08 |
| `34xx` | Tools and AI support, continued: `25xx` filled up on 2026-11-14 |
| `35xx` | Repository and foundation, continued: `20xx` filled up on 2026-11-17 |
| `36xx` | Game styles and examples, continued: `27xx` filled up on 2026-11-28 |
| `37xx` | Tools and AI support, continued: `34xx` filled up on 2026-11-28 |
| `38xx` | Assets and formats, continued: `22xx` filled up on 2026-11-28 |
| `39xx` | Repository and foundation, continued: `35xx` filled up on 2026-12-03 |
| `40xx` | Tools and AI support, continued: `37xx` filled up on 2026-12-14 |
| `41xx` | Frame, screens and skins, continued: `32xx` filled up on 2026-12-14 |
| `42xx` | Repository and foundation, continued: `39xx` filled up on 2026-12-16 |
| `43xx` | Core and simulation, continued: `21xx` filled up on 2026-12-20 |
| `44xx` | Docs and community, continued from `28xx` since 2026-12-22 |
| `45xx` | Tools and AI support, continued from `40xx` since 2026-12-22 |
| `46xx` | Frame, screens and skins, continued from `41xx` since 2026-12-22 |
| `47xx` | Repository and foundation, continued from `42xx` since 2026-12-22 |
| `48xx` | Export targets, continued from `33xx` since 2026-12-22 |
| `49xx` | Tools and AI support, continued: `45xx` filled up on 2026-12-31 |
| `37xx` in `tools/moved-tickets.ron` | Moved to Shuyi Crew on 2026-12-12 (3758), keeping their numbers: written `crew#NNNN` here (3702, listed `retired`, was deleted as replaced) |

Any other four-digit id in a ticket's text is the **game repository's**
ticket (`github.com/ibasho-corp/visions-of-shuyi/tree/main/tickets`): for
example 0804 (Nick's Chapter 1 playtest), 1102–1118 (the carve) and 1131
(the code moving here).

**Ticket ids of other repositories** are written with their prefix:
`game#NNNN` for the game's, and `crew#NNNN` for Shuyi Crew's
(`github.com/ibasho-corp/shuyi-crew`, ADR-0210). Either may be a
blocker (ADR-0214): developing the engine requires Shuyi Crew, so an
engine ticket may wait on a `crew#` one, done when Shuyi Crew's `main`
has it in `tickets/done/`. The tickets that moved to Shuyi Crew kept their
numbers and are listed in
[`tools/moved-tickets.ron`](../tools/moved-tickets.ron); an open ticket
writes them `crew#NNNN`, and the lint fails a bare one. Done tickets
are history and keep their bare ids.

## Model and effort guidance

This section is the one home of the pairing rule; `AGENTS.md` and the
`write-ticket` skill point here.

Each ticket's `model` line names both recommended alternatives, Claude first
and OpenAI second. Choose the model for your current harness; do not run both.

| Recommendation (`model` value) | Use for |
| ------------------------------ | ------- |
| `sonnet-5.6 / gpt-6.1-terra` | Specified changes, existing patterns, clear bug fixes, mechanical renames, file moves, small data edits |
| `opus-5.6 / gpt-6.2-sol` | Architecture, tricky invariants, work across crates, design facilitation, story, dialogue, character voice, art direction |

These are Nick's paired routing preferences (decision of 2026-12-21), not
benchmark equivalence or guaranteed availability. They are recommendations,
not a requirement to switch providers. Use the available member of the pair,
or an explicitly chosen override. The `model` field is a human-readable pair,
not a single API model id. A done ticket keeps the pair it was worked on,
and the ticket lint accepts the older pairs in `done/` only.

`effort` is the session's effort setting, chosen by whoever starts the
session; skills and tickets add no "be careful" wording on top of it. It is
separate from the model: high effort alone never moves a ticket from
Sonnet/Terra to Opus/Sol. Use the closest supported effort setting in the current harness.

## Frontmatter

```yaml
---
id: "2201"
title: Short imperative title
type: feature        # feature | infra | decision | bug | research
milestone: MVP       # MVP | After MVP | Parked: styles | Parked: networking | Parked: 3D | …
tier: 1              # 0 | 1 | 2 | 3: the tiers below
model: opus-5.6 / gpt-6.2-sol # choose one complete pair above
effort: high         # low | medium | high | xhigh | max
status: todo         # todo | in-progress | blocked | done
blocked_by: ["2002", "game#1131"]  # this repo's ids, game#NNNN for the game's, crew#NNNN for Shuyi Crew's
nick_input: none     # none | decision | setup | sign-off
completed:           # YYYY-MM-DD when done
touches: ["registry:pack-version", "crates/ui/**"]  # optional
rank: 3              # optional: a positive integer, lower first
---
```

`rank:` is optional: a positive integer, lower first, for a ticket whose
place in `cargo xtask tickets ready`'s order the roadmap doesn't give
(*Picking the next ticket*). The ticket lint fails a value that isn't a
positive integer (ticket 3514). No ticket needs one.

`touches:` is optional: the files and shared resources the ticket's
author knows it will change and its text doesn't name. Each entry is a
glob or a path matching a tracked file or folder, or a resource id of
[`tools/resources.ron`](../tools/resources.ron); the ticket lint fails one
that is neither. `cargo xtask tickets footprint NNNN` always includes it
in the ticket's predicted footprint, beside the paths, crates, skills and
words its text names and the areas that changed with them (ticket 3567).
The footprint is computed on demand and never written into the ticket.
`cargo xtask tickets conflicts NNNN MMMM [--open]` compares footprints,
two tickets or a ticket and each open PR's diff, and says which may run
together and why (ticket 3568; the `work-ticket` skill's §1 runs it).
`cargo xtask tickets doubt [NNNN] [--json]` doubts the open tickets'
`blocked_by`, warnings only: a ticket naming a backticked name another
one's steps create, with no edge or clause between them; two tickets
creating one name; a blocker the blocked ticket names nothing of; and a
second word for a word of the book's glossary, from
[`tools/vocabulary.ron`](../tools/vocabulary.ron) (ticket 3570; the
`write-ticket` skill's *Check the dependency chain* runs it). One name
under two qualifiers (`GizmoRole::Alert` and `State::Alert`), or
in two crates neither of which can use the other's, is two things and
no doubt (ticket 3596).

## Tiers

Nick set four tiers on 2026-11-28 ([`docs/decisions.md`](../docs/decisions.md),
*the tiers*). A ticket's `tier` says which it serves:

| Tier | What |
| ---- | ---- |
| `0` | It affects Visions of Shuyi: the game needs it, or it changes what the game gets |
| `1` | The MVP: the first release (2005) waits for it |
| `2` | Parity with the other engines, agentic and mainstream: what keeps Shuyi from being the first choice. 3D and the genre packs are here |
| `3` | Past parity: the one-pane studio's overhaul (the north star in `docs/ROADMAP.md`) and the consoles |

A lower tier comes first. These are the work's tiers, not the export
targets' tiers of 2026-11-08 (3338). The tickets written or unparked on
2026-11-28 have a tier. 3563 gives one to every other open ticket and makes the
ticket lint require it.

## Open questions

A ticket's questions go in a `## Open questions` section, after
`## Nick input`: the *question pass* (ticket 3735). A `write-ticket`
cold read, when one runs, writes the first lines, and `work-ticket` §0
settles them before any code. One line per question (a long one wraps onto indented lines):

```text
- Q<n> [<kind>] (needs Q<a>, Q<b>) <question> | default: <answer> | <state>
```

| Part | What |
| ---- | ---- |
| `Q<n>` | Its id, unique in the section; `ask-nick` asks it under the same id |
| `<kind>` | `fact` (a lookup answers it), `technical` (the agent decides), `product` (Nick decides, `ask-nick`), `look` (how it looks or feels: asked with a picture) |
| `(needs …)` | Optional: the questions to settle first, each in the section |
| `default:` | The answer the writer would give: the agent's for a fact or a technical choice, the recommendation Nick takes with a "yes" |
| `<state>` | `open`; `held: <why>`; `settled by doc: <ref>`; `settled by agent: <where it is written>`; `settled by nick: <decisions.md heading>` |

A doc's `<ref>` cites where: a file with its line
(`crates/xtask/src/tickets.rs:205`), an ADR (`ADR-0187`), a heading of
`docs/decisions.md`, or a ticket (`3712`, `game#1131`). A `product` line
is settled by Nick, or by a doc citing his standing decision.

A settled answer is folded into the ticket's text, and its line stays,
settled: the section is the record of who settled what, and moves to
`done/` with the ticket (ticket 3947). The ticket lint fails:

- a line still `open` or `held` in a ticket in `done/`;
- a second section in one ticket;
- a line that doesn't parse (its shape, its kind, its state, the text
  each state but `open` carries), and an id twice;
- a `product` line `settled by agent`: only Nick settles one;
- a line `settled by nick` that names no heading of `docs/decisions.md`
  (its date and title, or `docs/decisions.md#…`);
- an open or held `product` line on a ticket without
  `nick_input: decision`;
- a `needs` id not in the section, or the line's own.

## Breaking changes

A ticket that breaks the public API, a file format or a golden value
(ADR-0038) says so in its `## Completion notes`, and `cargo xtask changelog`
(ticket 2804) lists it at the top of its release's notes. Two things go
there, in the PR that breaks:

1. A `Breaking:` line, one for each break:

   ```text
   Breaking: <crate>[, <crate>…]: <item>: <what a game changes>
   ```

2. Under it, a fenced block whose info string is `migration`, in YAML. It
   becomes the release's *Migration guide*, and a game's agent reads it.

   ````text
   ```migration
   since: <workspace version>
   what: A timer takes its step as a Step, not a number.
   old: Timer::new(u32)
   new: Timer::new(Step)
   before: |
     let t = Timer::new(60);
   after: |
     let t = Timer::new(Step::from_ticks(60));
   find: ["Timer::new(60)"]
   ```
   ````

   | Field | What |
   | ----- | ---- |
   | `since` | `X.Y.Z`, the workspace `version` of the root `Cargo.toml` on the PR's branch ([ADR-0254](../docs/adr/0254-version-policy.md) §3). `cargo xtask changelog` fails a ticket the PR moves to `done/` whose `since` is any other value, and names the placeholder `<workspace version>` |
   | `what` | One sentence |
   | `old`, `new` | The old and new path or signature |
   | `before`, `after` | A game's code before and after |
   | `find` | Optional. Literal strings that occur in `before` and not in `after`, so each marks a call site in a game's code |

   A ticket may have several blocks. A block that doesn't parse fails the
   changelog with its file and line.

A change a game sees **without** a break gets a `Behaviour:` line in the
same place, one for each change ([ADR-0108](../docs/adr/0108-a-behaviour-line-for-a-change-a-game-sees-without-a-break.md)):

```text
Behaviour: <crate>[, <crate>…]: <what a game sees change>
```

It is for a validation loosened or tightened, a changed default, an
error's code or text, a label or output a game might test, and a changed
timing or order. No gate finds one, and none needs a `migration` block.
`cargo xtask changelog` lists them in a *Behaviour changes* section
after the breaking changes, and the game's pin review reads them from
the PR body and the ticket's notes as it reads `Breaking:` lines.

A feature that joins or leaves a crate's default features gets one line in
a fixed form, one line per feature, which `cargo xtask api` asks for and
`shuyi changes` reads: it names the line of a game's `Cargo.toml` that
turns the defaults off without the new feature (ticket 3798).

```text
Behaviour: shuyi, shuyi-app: default features gain `in-house-sound`
Behaviour: shuyi-core: default features lose `bots`: name it to keep the bots
```

Only `: <more>` may follow the feature's name.

A change that breaks a reader of a ticket command's JSON answer (`tickets
ready`, `footprint`, `conflicts` or `doubt`) raises that command's
version and gets a `Ticket commands:` line, in the notes and the PR body
([`docs/ticket-commands.md`](../docs/ticket-commands.md), ticket 3770):

```text
Ticket commands: <command> v<N>: <what a reader changes>
```

`cargo xtask ticket-commands --check` (CI's `tickets` job) fails a break
without one. The changelog doesn't read it: it is for tools, not games.

### Security lines

A fix of a security hole in the engine's own crates (the
`security-release` skill) gets one `Security:` line per hole in its
notes ([ADR-0244](../docs/adr/0244-security-releases.md) §6):

```text
Security: <crate>[, <crate>…]: <what was fixed, and the GHSA id>
```

An ordinary bug, even a crash, gets none. `cargo xtask changelog` lists
them first, in a *Security* section.

## Pull requests

CI reads the ticket a PR is for from its **title** first, then its branch
(ticket 2051, [ADR-0092](../docs/adr/0092-the-ticket-a-pr-is-for-is-read-from-its-title-and-a-pr-that-names-none-fails.md)):

| Title | The PR | What CI checks |
| ----- | ------ | -------------- |
| `[NNNN] …` | ticket NNNN's work | NNNN is in `done/`; its `Follow-ups:`, `Breaking:` and `Book:` lines, a bug's `Guard:` line, and where each criterion not done went |
| `Ticket NNNN: …`, `Tickets NNNN, MMMM and KKKK: …` (a range `NNNN-MMMM` too) | writes or edits tickets only | it changes only `tickets/`, `docs/ROADMAP.md`, `docs/decisions.md` and `tools/flaky.ron` (a flake's fix ticket with its entry), and each named ticket is in `open/` |
| `Game NNNN: …` | a game ticket's small change (the `write-ticket` skill) | it neither breaks nor adds to the public API |
| `Post: …` | a post for the website's News, by hand or with the `write-post` skill (ticket 2805) | it changes only `site/content/news/` and `THIRD_PARTY_ASSETS.md` |
| `Crew pin: <from version> → <to version>` | a move of the Shuyi Crew pin, from the `crew-pin` issue (the `work-ticket` skill's *A Crew pin PR*, tickets 3772 and 3775) | it changes `tools/crew/`'s manifest and lock and `docs/crew-pins.md`, which keeps the base's sections and adds the title's move from the base's pin, naming each other file the PR changes in a `fixed:` row or adopting it as a new ticket; it adds nothing to the public API, breaks no ticket command, leaves no docs home a rule names behind, and past 1,500 lines its fixes are a ticket's work |
| `sonar(…)`, `[advisory #N] …`, `engine-pin…`, a `dependabot/` branch | the bots' and the Sonar batches' | as before: a break fails |

A ticket in `open/` may keep a `## Progress` section: one line per step
(done, failing check, next), so a compacted or new chat continues from it.
The PR deletes it with the completion notes, and the lint fails a done
ticket that keeps one (ticket 3573).

A done ticket's criterion that was done is ticked, `- [x] …`. One that
wasn't stays unticked and says why: `- [ ] ~~…~~ (not done: moved to
NNNN)`, a `game#NNNN` too, or `(not done: dropped, <why>)` (ticket 3554).
The lint fails a ticked struck criterion (`- [x] ~~…~~`) in any done
ticket, and, in the ticket the PR moves to `done/`, a `(not done: …)`
that names no ticket and says no `dropped,`. A split that moves scope out
takes it out of the ticket's `title:` and its heading too, and so out of
the PR's title, the change feed and the changelog: the lint warns when
such a ticket keeps the title it had on the base.

The branch may be anything: a desktop worktree's `claude/<slug>-<hex>`
passes when the title names the ticket. A `t<NNNN>-<slug>` branch must
name the title's ticket. A PR whose title names no ticket on a branch
that names none fails, but for the kinds in the last row. A local run
has no title (the pre-push hook's `cargo xtask gates --fast`), so it
reads a `t<NNNN>-` branch by its diff too: while NNNN is in `open/` and
the diff changes only the ticket-only paths, it is a ticket-only PR;
otherwise NNNN's work (ticket 3753).

The title is checked before the PR opens too (ticket 3918): `cargo xtask
pr-title "<title>" [--branch <b>]` runs CI's check on a title and the
head branch, Claude Code's hook runs it on `gh pr create` and `gh pr
edit`, and the pre-push hook notes the forms a title may take when the
branch names no ticket.

CI's `tickets` job also measures every PR with `cargo xtask pr-size`
(ticket 2053): the lines added plus removed of code, tests, docs and
hand-written data, with snapshots, golden tables, schemas, lock files,
generated files and tickets counted apart. Past 1,000 it warns. Past
1,500 a `[NNNN] …` PR fails unless the ticket's completion notes have a
line `Size: <the measured number> counted lines, <why it wasn't split>`;
a ticket-only, bot or Sonar PR is only reported. An open `feature` or
`infra` ticket of effort `high` or above has an `**Estimated size:**`
line, and past 1,000 estimated lines a `**Split:**` line (the
`write-ticket` skill, step 5); the ids in
[`tools/unestimated-tickets.txt`](../tools/unestimated-tickets.txt) were
written before the rule and are let off until their session estimates
them.

Name the branch before the **first push**: renaming it after the PR opens
closes the PR on GitHub. A retitle is safe, and re-runs CI's ticket
checks (`pr-title.yml`).

## Parked tickets

A ticket whose title starts with `Parked:` has `status: blocked` and a
**Parked** note under its heading saying when it may start. Nobody starts
it until Nick unparks it (`docs/ROADMAP.md`, *Parked*). Unparking sets
`status: todo` and removes `Parked:` from the title, in the PR that
starts the work or in a small PR of its own.

## Picking the next ticket

A ticket is **ready** when `status: todo` and every id in `blocked_by` is
done: this repository's in `done/`, a `game#NNNN` in the game
repository's `tickets/done/`, a `crew#NNNN` in Shuyi Crew's. A parked
ticket never is.
`cargo xtask tickets ready` lists them, one a line (id, milestone,
title), in the order to take them: a ticket with a `rank:` first, lower
first; then by the first row of `docs/ROADMAP.md` whose first cell names
it; then by id. `--game-repo <path>` and `--crew-repo <path>` read the
game's and Shuyi Crew's tickets from a checkout instead of with `gh`;
when one can't be read, the tickets waiting only on its tickets are
printed after the rest, under a heading that says why, and never counted
ready. `--all` adds the open tickets
that wait, each with what it waits for (ticket 3514). The roadmap's
`(done)` marks are written by `cargo xtask roadmap`, never by hand. What
the first release still needs is its list *Left before the release*, at
the top of phase 2, which `cargo xtask roadmap` writes from `tickets/`:
one place to see it, not an order to work in. Only the adr-index bot
runs it, on `main` after each merge (ticket 3906): a PR leaves both as
its base has them (`check-docs` fails one that doesn't), and the ticket
lint only warns that they are stale until the bot's run.

## Nick input legend

- `none`: no Nick involvement.
- `decision`: the ticket *is* a question for Nick (the `ask-nick` skill).
- `setup`: Nick must create an account, a key or a repository; the
  ticket lists the exact steps.
- `sign-off`: Nick looks at the result and approves or comments.
