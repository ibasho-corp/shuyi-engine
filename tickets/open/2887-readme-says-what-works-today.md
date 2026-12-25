---
id: "2887"
title: "The README is true, and a check keeps its crate table so"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2887 — The README is true, and a check keeps its crate table so

## Context

An outside review of the engine (2026-12-16) said that free movement,
isometric, side view, 3D and networking are "all parked". The tickets
say otherwise. The README said it.

**From 2843 (done):** the short README dropped those sentences. One
sentence of status written by hand is left, in *What it is for*
(`README.md:80-81`): "This release is for turn-based and grid games drawn
as pixel art", with real time and smooth 2D to "come in later releases".
Nothing says which parts are built, being built or parked, and nothing
checks the sentence.

- The facts: Nick unparked all of these to tier 2 on 2026-11-28
  (D-2026-11-28.28). The 3D slice (3101, 3103, 4101) is parked again
  (`D-2026-12-21.4`), and free movement (1119, 1120, 1122, 3610) is open
  and starts after 0.1.0 (`D-2026-12-21.3`), though `docs/modules.ron`
  still calls it parked (3797 fixes the file). Online rooms are built:
  2614, 2615, 2616 and 2621 are done, and `examples/trails` ships a
  `trails-server` whose test client follows 300 steps over WebSocket.

**The last time:** 2843 removed the sentences and left no check. 2924's PR
(c3ae58b92) unparked 181 tickets and changed no line of `README.md`.
2614's (ce8da6e2d) and 2616's (e0d72d04e) built the rooms and the
server and left "It is parked" standing. The class is a status written by hand
in prose outside `docs/modules.ron`, with nothing to check it. 3797
fixes the same drift inside `docs/modules.ron` and `docs/modules.md`,
whose statuses the adr-index bot will write from `tickets/`. This
ticket makes the README read those statuses instead of restating them.

The home page already makes each feature card's status from its
tickets at every build (`site/data/features.toml`, ticket 2815), but
no card says which kinds of game work.

**Merged on 2026-12-21.** Four tickets each planned an edit of the same
page. 2849 (the name's lines), 2880 (the crate table) and 2889 (how the
code is made) are now part of this one, so the page changes once. What
else it gets wrong today:

- **Real time and scrolling.** *What it is for* puts "real time (free
  movement, collision, cameras and scrolling)" in later releases. Snake
  and Trails run in real time on a grid, and the grid map's camera
  already scrolls by tiles (`centered_on` and `follow` in
  `crates/ui/src/grid/camera.rs`).
- **The crate table** lacks four crates: `shuyi-ecs`, `shuyi-procgen`,
  `shuyi-server` and `shuyi-embed-macros`. The `shuyi-net` row names only
  the `Transport` trait, while the crate also holds `room`, `director` and
  `lockstep` (`crates/net/src/lib.rs`, its crate doc). `cargo xtask
  check-docs` holds the docs map's row to the workspace
  (`docs::crate_docs`, 3533), but nothing holds this table, so three
  crates landed in two weeks without a row.
- **The first command fails.** The install script exits 1 with "no
  release yet", since there is no release. Only the book's Quick start
  says to build from source until then.
- **The first example** is Hello, Grid: 3,606 lines of code against
  Snake's 780 (`cargo xtask template-lines`). Its README never says that
  it is the long form.
- **How the code is made.** An outside review of 2026-12-16 called code
  that no person reviews "a real trust question for anyone adopting it".
  The page says nothing about it. No person reads or reviews the code, by
  Nick's choice (`D-2026-12-16.1`).
- **The name.** Nick chose "A few lines on outside modules"
  (`D-2026-12-19.9`), with no lawyer (`D-2026-12-19.3`). They aren't
  written.

**The page's length.** 2843 (done) made it a short front door, and the
docs map still says "under 150 lines" (`docs/README.md:29`), which nothing
checks. It is 163 lines today. This ticket adds about 23, counted from its
scope: the block 8, the crate rows 4, the code's section 5, the name's
lines 4, and one each for the release and the first example. So the cap
is 185 lines, written in one place and checked, and long lists go to
`docs/repository.md`.

Amended 2026-12-22 (audit): the page gets one cap that its additions can meet, the list of checks goes to `docs/repository.md`, and the facts on parked work follow Nick's decisions of 2026-12-21.

## Nick input

None. This states facts the catalog, the tickets and
`docs/decisions.md` already hold. It changes no decision.

**Setup**, Nick's own click, optional: on the repository's main page, the
gear beside "About", add the topics `rust`, `game-engine`, `gamedev` and
`2d` (`D-2026-12-19.8`). The session reads the result (`gh repo view
ibasho-corp/shuyi-engine --json repositoryTopics`) and never changes the
setting itself.

## Scope

**In:**
- **What works, in words.** *What it is for* and the book's introduction
  say: grid games, played in turns or in real time, on maps that scroll by
  tiles with the hero. Free movement, smooth cameras and collision come
  later, with the roadmap's link.
- **The block.** `README.md`'s *What it is for* gains, below that
  sentence, a block between the marker
  lines `<!-- what-it-makes: written by cargo xtask roadmap from
  docs/modules.ron -->` and `<!-- /what-it-makes -->`, made by `pub fn
  what_it_makes(concerns: &Concerns) -> String` in a new
  `crates/xtask/src/modules/readme.rs`:
  - up to four lines, in this order, each left out when it has no
    answer: `**Works today:**` (ready), `**Being built:**` (building),
    `**Planned:**` (planned) and `**Parked:**` (parked);
  - each line lists the concerns in the file's order as `Concern name:
    answer name, answer name`, separated by `; `. For example:
    `**Works today:** Time: turns, fixed ticks; Perspective: top-down
    grid; …`;
  - a last line links `docs/modules.md` (the catalog) and
    `docs/guides/README.md`.
  `Concern` (in `crates/xtask/src/modules.rs`) gains `name`. `Choice`
  gains `name` and `status`, where `status` is a new enum `Status {
  Ready, Building, Planned, Parked }` read from the file's bare words.
  A word outside these four fails `cargo xtask check-modules`, naming
  the answer.
- **The writer.** `cargo xtask roadmap` (`run` in
  `crates/xtask/src/tickets/release.rs`) writes the block with
  `generated::replace_block`. `cargo xtask roadmap --check`
  (`check_fresh`) fails on a stale block, naming `README.md`.
  `.github/workflows/adr-index.yml` adds `README.md` to its
  `files=(…)`, and adds `docs/modules.ron` and
  `crates/xtask/src/modules/readme.rs` to its `paths:`. Its header
  comment says so.
- **Either order with 3797.** 3797 makes the same `cargo xtask roadmap`
  run rewrite the answers' statuses in `docs/modules.ron` from
  `tickets/`.
  - If 3797 is done, the block reads those statuses, and one bot run
    writes both files.
  - If it isn't, the block shows the file's statuses as they are, and
    3797 makes its rewrite run before the block is written.
- **The crate table.** A row each for `shuyi-ecs` and `shuyi-procgen`
  ("A module: …", beside `shuyi-script` and `shuyi-net`),
  `shuyi-server` (after `shuyi-app`) and `shuyi-embed-macros` (after
  `shuyi-embed`), one line long, from each crate's own doc. The
  `shuyi-net` row names rooms, quick play and lockstep.
- **The table's check.** `cargo xtask check-docs` fails when the table
  under `## The crates` and the packages directly under `crates/` differ:
  a crate with no row, a row whose folder isn't its crate's, a row for no
  crate. `xtask` needs none. Add `readme_crates` to
  `crates/xtask/src/docs.rs`, beside `crate_docs`, with
  `workspace_members`. Each failure names the crate and says "add a row to
  README.md's *The crates*". `usage.txt`'s `check-docs` entry and the docs
  map's README row say so.
- **The length.** `cargo xtask check-readme` fails a README of more than
  185 lines, by a constant in `crates/xtask/src/readme.rs`, and the docs
  map's README row names that check instead of a number. To make room, the
  bullets of *What it is for* that repeat the page's opening (no window,
  made for agents) shrink.
  - **Either order with 2866:** if 2866 is done, keep its `mcp-name:` line
    at the page's foot, as visible text; if not, nothing to do (2866 adds
    the line within the cap).
- **`## How the code is made and checked`,** just above `## Working on
  the engine`, is two or three sentences: coding agents write almost all
  the code and Nick decides the product; no person reads or reviews the
  code, by choice (`D-2026-12-16.1`), and the checks stand in for it. It
  links a section of the same name in `docs/repository.md`, which holds:
  - what every change passes, each with a link to its ADR or workflow:
    tests with golden hashes, clippy pedantic, `forbid(unsafe_code)`
    outside the platform backends, the float ban (ADR-0032), the public
    API and semver checks (ADR-0038), mutation testing of the changed
    code, fuzzing (ADR-0172), CodeQL and SonarCloud. Check each name
    against `ci.yml`, and add one link to CI's runs on `main`;
  - what isn't done, each item a link to its ticket or decision: no
    mutation run has covered the whole code. The page and check on
    agent-written code are done (2847, ADR-0250): link the ADR;
  - no count that goes stale: no lines, commits or coverage.

  `crates/shuyi/src/lib.rs`'s crate doc links the README's section, for
  docs.rs.
  - **Either order with 2861:** if 2861 is done, the section links its
    page's *How it is built*, and both say the same; if not, nothing more
    (2861 links this section).
  - **Either order with 3553:** if 3553 is done, the line says there is no
    full mutation run, only each pull request's diff; if not, it says the
    weekly full run hasn't finished yet (3553 changes the line).
- **The name.** *The name* gains a few plain lines: a crate or module by
  someone else may use a `shuyi-*` name, and says in its description that
  it is unofficial, not made or endorsed by the project; "made with" and
  "for Shuyi Engine" are welcome; the name isn't registered, and this is a
  request, not a legal claim.
  - **Either order with 2526:** if 2526 is done, the lines state its
    naming rule and link the README's "Naming your crate" paragraph; if
    not, nothing more (2526 adds its rule here).
  - **Either order with 2874:** if 2874 is done, the lines add the logo's
    terms: shown unchanged to say a game or a tool is made with or for the
    engine, never altered, never another product's logo, never a sign of
    endorsement; if not, nothing more (2874 adds them here).
- **Until there is a release,** one sentence beside the install line, in
  the README and `site/llms-header.md`, says that there is none yet and
  gives the build-from-source line of the Quick start.
  - **Either order with 2005:** if 2005 is done, leave the sentence out;
    if not, write it (2005 takes it out with the first release).
  - **From 4724 (done):** `cargo xtask check-install --release`, whose test
    runs in CI, refuses "first release", "not yet released" and a `--git`
    install in the README and `site/llms-header.md`. So the sentence links
    the Quick start's *Build the tools from source*, which has the line,
    and says neither phrase.
- **The first example.** The section names Snake as the short way in, and
  Hello, Grid as the long form. Hello, Grid's README opens by saying that
  it is the long form and when a game needs that.
  - **Either order with 3615:** if 3615 is done, Snake's picture leads the
    page already, so keep it; if not, the picture stays Hello, Grid's
    (3615 changes it).
- **The home page.** Add four cards to
  `site/data/features.toml`, after the existing rows. Each card has
  `tickets`, so `cargo xtask site-data` makes its status:
  - "Grid games, in turns or in real time": `tickets = ["2739",
    "2787"]`, link `docs/guides/top-down-grid.md`;
  - "Free movement and a camera": `tickets = ["1120", "1122",
    "3610"]`, link `docs/guides/top-down-free.md`;
  - "Side view and isometric": `tickets = ["1126", "1127"]`, link
    `docs/guides/side-view.md`;
  - "Online play": `tickets = ["2614", "2616", "2621", "2790"]`, link
    `examples/trails/README.md`.
  Each card's `text` says in one sentence what it is, never its status.

**Out (do not do):**
- Changing any status in `docs/modules.ron` or `docs/modules.md`
  (3797).
- The guides and the book's contents (2888).
- Moving Hello, Grid's code, or its `asset_memory.rs`.
- `SECURITY.md` and what 0.1 promises (4248), the community files (1132,
  parked), `docs/continuity.md` (2869), a `TRADEMARKS.md` and registering
  the name (`D-2026-12-19.9`).
- 2861's page, launch posts (2859, 2865), and any comparison with another
  engine.
- The crates' own READMEs, and the existing home cards' rows (the
  *Bevy's homepage* pair in `docs/ROADMAP.md`).
- A test that the block equals `what_it_makes` of the repository's
  `docs/modules.ron`. A PR that adds an answer would fail it before the
  bot runs. Staleness is `roadmap --check`'s job on `main`, as for the
  roadmap's marks.

**Estimated size:** about 750 lines (code about 280, tests about 260, docs about 210).

## Implementation steps

1. Read `crates/xtask/src/modules.rs` (`Concerns`, `Concern`,
   `Choice`), `crates/xtask/src/generated.rs`,
   `crates/xtask/src/tickets/release.rs` (`run`, `check_fresh`) and
   `.github/workflows/adr-index.yml`. Then read 3797, and check whether
   it is done.
2. Add `name` and `status` to the reader, and `check-modules`' error on
   an unknown status.
3. Write `what_it_makes` and its tests in
   `crates/xtask/src/modules/readme.rs`.
4. Wire it into `cargo xtask roadmap` and `--check`, then the workflow.
5. Write `readme_crates` and its tests first, and see it name the four
   missing crates. Then edit `README.md` once: the prose, the markers, the
   rows, the section, the name's lines, the install sentence and the first
   example. Run `cargo xtask roadmap` to fill the block. Then
   `docs/repository.md`'s section, and the cap in `check-readme`.
6. Edit the home page and add the cards, then run `cargo xtask
   site-data` and `site/check-build.sh`.
7. The book's introduction, `site/llms-header.md`, Hello, Grid's README,
   and `cargo doc -p shuyi --no-deps` with `RUSTDOCFLAGS=-D warnings`.

## Acceptance criteria

- [ ] `README.md` has the block. A second run of `cargo xtask roadmap`
      changes nothing.
- [ ] With one answer's status changed in a scratch copy of
      `docs/modules.ron`, `cargo xtask roadmap --check` fails, naming
      `README.md`. A unit test covers it on fixture texts.
- [ ] `grep -n -i -E 'parked|after Visions of Shuyi launches'
      README.md` finds only the block's `Parked:` line, if it has one.
- [ ] `adr-index.yml` commits `README.md`, and runs on a change to
      `docs/modules.ron` or `crates/xtask/src/modules/readme.rs`.
- [ ] The built home page shows the four new cards with statuses made
      from their tickets.
- [ ] An unknown status word in `docs/modules.ron` fails `cargo xtask
      check-modules`, naming the answer.
- [ ] The README and the book's introduction say that grid games run in
      real time too and that maps scroll by tiles.
- [ ] The crate table has the four new rows. `cargo xtask check-docs`
      fails, naming the crate, for a crate with no row, a wrong folder and
      a row for no crate, and passes on the new README.
- [ ] `## How the code is made and checked` stands just above `## Working
      on the engine`. It says no person reviews the code, and links the
      section of `docs/repository.md` that links each check, lists what
      isn't done with links, and holds no count of lines, commits or
      coverage.
- [ ] *The name* says that an outside `shuyi-*` module says it is
      unofficial, and that the name isn't registered.
- [ ] While there is no release, the README and `llms.txt` give the
      build-from-source line beside the install line.
- [ ] *The first example* names Snake as the short way in, and Hello,
      Grid's README opens by saying it is the long form.
- [ ] `check-readme` fails a README of 186 lines and passes one of 185,
      and the docs map gives no other number.
- [ ] The completion notes have a `Guard:` line naming `cargo xtask
      roadmap --check`, the bot's run and `check-docs`' crate table, and
      say whether the topics are set.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crates/xtask/src/modules/readme.rs` tests):
  - `what_it_makes` on a fixture `Concerns` with one answer of each
    status gives four lines, in order, with the concerns' and answers'
    names;
  - a fixture with no `building` answer leaves that line out;
  - the block replaced in a fixture README keeps every byte around it,
    and a CRLF README keeps CRLF.
- Unit: `check_fresh` reports a stale block, and a fresh one passes.
- Unit: the reader refuses a status word outside the four.
- Unit: `readme_crates` on a temporary folder: a table that matches
  passes; a crate with no row, a wrong folder, a row for no crate and a
  README without the heading each fail once; `xtask` needs no row. On this
  repository it returns nothing.
- Unit: `check-readme`'s cap, at 185 lines and one more.
- Integration: a test that reads the repository's `README.md` and finds
  each marker line exactly once, in order.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to 2887)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
