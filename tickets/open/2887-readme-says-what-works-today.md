---
id: "2887"
title: "The README says which kinds of game work today, written from the catalog"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2887 — The README says which kinds of game work today, written from the catalog

## Context

An outside review of the engine (2026-12-16) said that free movement,
isometric, side view, 3D and networking are "all parked". The tickets
say otherwise. The README is what said it:

- `README.md`, *Game styles*: free movement, isometric and
  side-scrolling "come after Visions of Shuyi launches". *3D, later*:
  "All of it is parked until the engine reaches parity with the game".
  *More kinds of game, later*: "parked until after Visions of Shuyi
  launches". *Networking*: "It is parked until the engine reaches parity
  with the game."
- The facts: Nick unparked all of these to tier 2 on 2026-11-28
  (D-2026-11-28.28). Free movement and a 3D slice are in the sprint of
  2026-12-15 (`docs/ROADMAP.md`: 1119, 1120, 1122, 3610, 3101, 3103,
  4101). Online rooms are built: 2614, 2615, 2616 and 2621 are done, and
  `examples/trails` ships a `trails-server` whose test client follows
  300 steps over WebSocket.
- `README.md:11` says "so do two examples", and
  `site/content/_index.md` says "one example". `examples/` holds three:
  hello-grid, snake and trails.

**The last time:** no ticket ever fixed these sentences. 2924's PR
(c3ae58b92) unparked 181 tickets and changed no line of `README.md`.
2614's (ce8da6e2d) and 2616's (e0d72d04e) built the rooms and the
server and left "It is parked". The class is a status written by hand
in prose outside `docs/modules.ron`, with nothing to check it. 3797
fixes the same drift inside `docs/modules.ron` and `docs/modules.md`,
whose statuses the adr-index bot will write from `tickets/`. This
ticket makes the README read those statuses instead of restating them.

The home page already makes each feature card's status from its
tickets at every build (`site/data/features.toml`, ticket 2815), but
no card says which kinds of game work.

Filed After MVP: 4215's Q4 asks Nick whether it joins the first
release.

## Nick input

None. This states facts the catalog and the tickets already hold; it
changes no decision.

## Scope

**In:**
- **The block.** `README.md` gains a section *What it makes today*,
  after *What it will be like*. It holds a block between the marker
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
  - If it isn't, the block shows the file's statuses as they are. Add a
    line to 3797's Scope in this PR saying that its rewrite runs before
    the block is written, in the same run.
- **The prose.** Every status claim the block now states leaves
  `README.md`. The design sentences and their ADR links stay:
  - the status note: "and so do two examples" becomes "and so do the
    examples in `examples/`", that folder name a link to it;
  - *Game styles*: "come after Visions of Shuyi launches, unless the
    game needs them sooner" becomes a pointer to *What it makes today*;
  - *3D, later*: drop "All of it is parked until the engine reaches
    parity with the game";
  - *More kinds of game, later*: drop "Each is a module or an example,
    parked until after Visions of Shuyi launches";
  - *Networking*: drop "It is parked until the engine reaches parity
    with the game".
- **The home page.** In `site/content/_index.md`, "and one example"
  becomes "and [the examples](@/examples/_index.md)". Add four cards to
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
- The crates' own READMEs, and the existing home cards' rows (the
  *Bevy's homepage* pair in `docs/ROADMAP.md`).
- A test that the block equals `what_it_makes` of the repository's
  `docs/modules.ron`. A PR that adds an answer would fail it before the
  bot runs. Staleness is `roadmap --check`'s job on `main`, as for the
  roadmap's marks.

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
5. Edit `README.md`: add the section, the markers and the prose
   changes, then run `cargo xtask roadmap` to fill the block.
6. Edit the home page and add the cards, then run `cargo xtask
   site-data` and `site/check-build.sh`.
7. Add the line to 3797's Scope, if 3797 is not done.

## Acceptance criteria

- [ ] `README.md` has the block. A second run of `cargo xtask roadmap`
      changes nothing.
- [ ] With one answer's status changed in a scratch copy of
      `docs/modules.ron`, `cargo xtask roadmap --check` fails, naming
      `README.md`. A unit test covers it on fixture texts.
- [ ] `grep -n -i -E 'parked|after Visions of Shuyi launches'
      README.md` finds only the block's `Parked:` line, if it has one.
- [ ] The README names no count of examples.
- [ ] `adr-index.yml` commits `README.md`, and runs on a change to
      `docs/modules.ron` or `crates/xtask/src/modules/readme.rs`.
- [ ] The built home page shows the four new cards with statuses made
      from their tickets. Its hero names no count of examples.
- [ ] An unknown status word in `docs/modules.ron` fails `cargo xtask
      check-modules`, naming the answer.
- [ ] The completion notes have a `Guard:` line naming `cargo xtask
      roadmap --check` and the bot's run.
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
