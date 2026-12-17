---
name: work-ticket
description: Pick up, implement, verify, archive and open a PR for exactly one ticket from tickets/open/. Use whenever asked to "work ticket NNNN", "do the next ticket", or start any implementation work in this repository.
---

# Work a ticket

One ticket = one branch = one PR. Do **only** what the ticket says. The
owner (Nick) does not review code; CI and this checklist are the review,
so discipline here is the whole quality system.

## 0. Orient

1. Read the ticket fully, then every ADR, decision and game-repository
   page it links. Read Nick's rules in force in
   [`docs/standing-rules.md`](../../../docs/standing-rules.md), under
   the topics the ticket touches, and the parts of `docs/decisions.md`
   they link (ticket 3917); a ticket cites a rule by its id
   (`D-2026-10-14.2`), which the ticket lint checks. The bot writes the
   page after each merge, so it can lag the file. This shows every line
   the file gained since the page was last written; read the rules it
   shows too, as one may revise a rule the page still lists:

   ```bash
   git diff $(git log -1 --format=%H -- docs/standing-rules.md) -- docs/decisions.md
   ```

   In a shallow clone (`git rev-parse --is-shallow-repository` says
   `true`), `git fetch --unshallow` first: the shallow boundary would
   pass for the page's commit and hide what came after it.
2. Look up the docs map's rows (`docs/README.md`) for what you will
   change, and read their homes. Then run `cargo xtask adrs-for
   <path>...` on the files and folders the ticket's steps edit, and read
   each ADR it lists with the ADRs that change it (ticket 3516): an ADR's
   `Governs:` line says where its rule applies. This is the ADR step, and
   it is required. In an area new to you, the map's *Where to start* names
   a block's chapters and ADRs to begin with.
3. **Check a ticket older than 7 days against the code.** Its age is the
   date of the commit that added it (`git log --diff-filter=A --format=%ad
   --date=short -- tickets/open/<file>.md`). Re-check every type,
   function, file and ticket its steps name:
   - against `main`: does it still exist, under that name, and is it
     still missing where the ticket says it is;
   - against the tickets done since it was written (`git log
     --since=<date> --name-only -- tickets/done`): did one of them build
     it, or rename it.

   Fix the ticket in this PR, before the code, and record each fix as a
   deviation in the Completion notes. Why: four of the six major
   deviations of a retro (2026-11-08) were in tickets 14–16 days old.
   3042 planned a method 2411 had built, and 2252 named loaders that
   were gone.
4. **The question pass**, beside step 3 and with its lookups (ticket
   3735). Before any code, write what you doubt as the ticket's
   `## Open questions` (the format is `tickets/README.md`'s *Open
   questions*): the lines a cold read left (`write-ticket`), and each
   question reading the ticket raised, its kind, what it needs, and your
   default. Then settle them, in this order:
   1. **Facts, by lookup:** grep, `shuyi docs`, `tickets/done`, the
      game's repository (`gh search code --repo
      ibasho-corp/visions-of-shuyi`). `settled by doc:` cites where: a
      file with its line, an ADR, a decision's heading, a ticket.
      Step 3's stale names are facts settled here.
   2. **A standing decision**, in `docs/standing-rules.md` (each rule's
      id, linked to its part of `docs/decisions.md`) or an ADR: cited
      (`settled by doc:`, a product line too), never asked again.
   3. **Technical questions:** yours to decide (`AGENTS.md`). Write the
      choice into the ticket's text before the code (`settled by agent:`
      says where), and in an ADR when `write-adr`'s bar is met.
   4. **Product questions:** to Nick with `ask-nick`, at most three a
      message, each once what it `needs` is settled, first the ones
      the most other lines need. A `look`
      question goes with a picture or a clip (the MCP's `frame_png` on
      the change, or on today's look), not a description. The ticket
      waits: `nick_input: decision`, and §1's stop.

   A settled answer is folded into the ticket's text (the steps, the
   scope), and its line stays, settled: the section is the record of
   who settled what, and goes to `done/` with the ticket, where the lint
   fails a line still `open` or `held`. No code is written on a guessed product answer; a
   technical or fact question settled later than planned is a deviation
   in the Completion notes. A ticket with nothing to doubt gets no
   section.
5. **After a compaction, or in a new chat on an existing branch**, read
   the ticket's `## Progress`, `git status` and `git log origin/main..HEAD`
   before anything else, then continue from the Progress section's last
   line (§3). Why: a compacted chat's summary drops constraints; the
   ticket file on the branch is already read first and travels with it
   (ticket 3573).

## 1. Choose the ticket

- **A worker the conductor started** works the ticket it was given,
  and skips the rest of this section: the conductor's `plan` already
  checked it ready and apart from the other runs. Its prompt opens with
  `/work-ticket <NNNN>`, then Shuyi Crew's `context` pack for it, then
  the conductor's brief. The brief names its worktree and its branch
  `t<NNNN>-<slug>`, made and started (`shuyi-crew journal start`) before
  the launch: §2's new branch and rename are skipped, its seed and its
  messages to the other sessions are not. It works §0 and §2 to §5 as
  any session does, and the brief's lines win where they speak (its
  sub-agents, `shuyi-crew problem`, its report). It pushes nothing and
  opens no PR: it leaves its report and §6's body
  (`<worktree>/pr-body.md`, uncommitted) for the conductor, whose
  `shuyi-crew land` pushes the branch.
- **To conduct several tickets from one chat** (rule 1 holds per
  worker, `AGENTS.md`), use Shuyi Crew's `conduct` skill, at the pinned
  release (`docs/crew-pins.md`); the crate doesn't ship it, so read it
  from Shuyi Crew's repository at that tag:

  ```bash
  v=$(sed -n 's/^shuyi-crew = { version = "=\([^"]*\)".*/\1/p' crates/xtask/Cargo.toml)
  gh api "repos/ibasho-corp/shuyi-crew/contents/.claude/skills/conduct/SKILL.md?ref=v$v" --jq .content | base64 -d
  ```

  Its `references/` files are read the same way, each at the step that
  names it. `cargo xtask crew` builds the pinned `shuyi-crew` and
  prints its path: that program runs the loop's commands. The user's
  agent count, when they give one, is `--agents <n>` and a hard cap on
  the whole task, the conductor itself and every worker's sub-agents
  included; with none, the conductor's own cap holds. After a `land`
  that pushed a branch, the chat opens its PR as §6 says, with the
  worker's body: `gh pr create --head <branch> --title "[NNNN] <title>"
  --body-file <worktree>/pr-body.md`.
- If the user named a ticket, use it, and read neither file below.
- A Dependabot PR or an `advisory` issue is worked with the
  `dependency-upkeep` skill instead (ADR-0037 §5).
- An open issue labelled `crew-pin`, or a user asking to move the Shuyi
  Crew pin, is worked as *A Crew pin PR* (below) says, with no ticket.
- Otherwise run `cargo xtask tickets ready` (ticket 3514). It prints the
  ready tickets in order, one a line: `status: todo`, not parked, every
  `blocked_by` done (a `game#NNNN` in the game's `tickets/done/`, a
  `crew#NNNN` in Shuyi Crew's, read with `gh`, or from a checkout with
  `--game-repo <path>` or `--crew-repo <path>`). The order is
  `rank:`, then the first `docs/ROADMAP.md` row naming the ticket, then
  the id. Take its first row, unless your one sentence about the pick
  says why not, and tell the user which one you picked and why, in that
  sentence. Tickets under its heading (on stderr) *Waiting only on
  tickets of the game or Shuyi Crew, which couldn't be read* are not
  ready: say why they couldn't be read. `--all` adds the open tickets
  that wait, with what each waits for. Neither `docs/ROADMAP.md` nor
  `tickets/README.md` needs reading whole for the pick.

  Name the open `dependabot-waiting` issue in that sentence too, if
  there is one (`gh issue list --label dependabot-waiting --state
  open`; a daily run keeps it, listing each Dependabot PR open more than
  a day, ticket 2057). Take its oldest PR instead, with
  `dependency-upkeep`, when that PR has waited over a week, blocks CI,
  or the user asked for upkeep. Why: Nick works tracks in parallel, and
  the issue already keeps the backlog in sight.
- **Check it may run beside the open PRs** before starting: `cargo xtask
  tickets conflicts <picked> --open` (ticket 3568). Switch to another
  ready ticket only on an `apart` it marks `trusted` (the measured
  precisions are in `tools/conflict-precision.ron`), and tell the user
  why in one sentence. An `apart` not trusted is reported, with its
  reason, in the one sentence about the pick (`apart from #812: both
  write registry:contract-version, not trusted`), and the session keeps
  its pick. A ticket the user named is worked even on a trusted
  `apart`: tell the user what it said, in one sentence. `already open as #N` is no conflict: the ticket
  is being worked in PR #N, so never start a second branch for it.
  Pick another ready ticket and say so; for a ticket the user named,
  ask whether to continue PR #N or leave it. To continue it, first leave
  the ticket file here as it was: the PR's branch has its own version,
  and §0 is redone there if it still needs it. If the file has
  uncommitted changes, ask the user before discarding any of them. Then
  check out its branch (`gh pr checkout <N>`) and skip §2's new
  branch. Resume as §0.5 says from the ticket's `## Progress`; a ticket
  already in `tickets/done/` has none, as it passed §5: read the PR's
  body, its CI and its review comments, and resume at §6. A warning
  that `gh` failed leaves the PRs out: say so.
- **Never start a `Parked:` ticket** unless Nick has unparked it. If the
  user asks for one, say it's parked and why (its **Parked** note). Ask
  whether Nick wants it unparked.
- If the ticket needs a product decision that `docs/decisions.md`
  doesn't hold (license, naming, what goes public, scope), stop. This is
  the question pass's product line (§0.4): ask it with the `ask-nick`
  skill, and write no code on a guessed answer.

## 2. Start

```bash
git switch main && git pull --ff-only
git switch -c t<NNNN>-<slug>
```

In a worktree made for you (a `claude/<slug>-<hex>` branch), rename it
**before the first push**: a rename after the PR opens closes the PR on
GitHub.

```bash
git branch -m t<NNNN>-<slug>
```

Rename it before `cargo xtask next-id` too: a number it gives is
reserved for the branch it runs on, and the ticket lint fails one
reserved for another (ticket 3564).

CI reads the ticket from the PR's title (`[NNNN] …`) first, so a branch
left unrenamed still passes, but a `t<NNNN>-` branch must name the
title's ticket (`tickets/README.md`, *Pull requests*).

Set `status: in-progress` in the ticket's frontmatter, and nothing else
for the roadmap: its row in the list *Left before the release* says *in
progress* once the adr-index bot writes the list on `main`, after the
merge. The ticket lint warns that the list is stale meanwhile, and
`check-docs` fails a PR that writes it (ticket 3906).

**In a new worktree, seed its build before the first one** (ticket
2078). The main worktree (the first line of `git worktree list
--porcelain`) is warm: from there, `cargo xtask seed-target` hard-links
its third-party output into this worktree's `target/` and leaves the
workspace's crates to build fresh with this worktree's paths. The first
`cargo test --workspace --no-run` then compiles no third-party crate,
or few: on Nick's machine (24 cores) it took 1 min 46 s against 2 min
15 s unseeded, after the MCP server's build.

On Windows, git's post-checkout hook seeds it as `git worktree add`
makes it, before any build (ticket 3982), and writes the outcome in
`target/.shuyi-seed`: `seeded`, or `not seeded: <why>`. Seed by hand
when that file says `not seeded`, off Windows (Linux included), and in
a worktree made without the hooks (no `target/.shuyi-seed`). Run it
once, from this worktree:

```bash
main=$(git worktree list --porcelain | sed -n '1s/^worktree //p')
(cd "$main" && cargo xtask seed-target --into "$OLDPWD")
```

```powershell
$main = (git worktree list --porcelain | Select-Object -First 1) -replace '^worktree ', ''
$here = (Get-Location).Path
Push-Location $main; cargo xtask seed-target --into $here; Pop-Location
```

It keeps what this `target/` already has (the session's MCP server
builds `shuyi` there as it starts), and refuses while a cargo build runs
in either worktree: wait, and run it again. Skip it when the main
worktree is on another volume (it says so), or when this worktree has
built already.

### Tell the other sessions

Before the first edit of the ticket's files, tell the other sessions
working this repository which files you are starting on and why, so an
overlap shows while both can still change course, not at the merge
(decision of 2026-12-02, *sessions talk while they work*; ticket 3729).

- **Who:**
  - In Claude Code (CLI or desktop app): the command picks them, never
    your eye (ticket 3754). List the sessions as JSON (the desktop app's
    `list_sessions`, with a `limit` past their count; its `cwd`,
    `branch`, `title` and `prNumber` are what the command reads, with
    each worktree's own branch from git: the app keeps a session's first
    branch name after the rename of §1, ticket 3767), write
    the array to a file in your scratchpad, and pipe it in, `--me` your
    own `sessionId` (`get_session` of `self`):

    ```powershell
    Get-Content <scratchpad>\sessions.json -Raw | cargo xtask tickets peers --me <sessionId> --json
    ```

    Message the `address` of each entry of `tell`, and no other: the
    session's `local_…` id. Never a `ListAgents` row's bracketed
    `[ref]`, which is no address (2026-12-04: `SendMessage` refused
    `a8215c`, the 3598 session's, though it was live). Read the JSON,
    not the text: the text prints each session's title as it is, and a
    title can hold anything.

    **A refused send** is sent once more, to the session's `sessionId`
    (`local_…`) if the first went elsewhere, or the same once again. If
    that fails too, record it, never drop it: the PR body and the
    completion notes say `Coordinated: <address> unreachable (<the
    harness's words>)`, one line per such peer, never only `no peers
    reachable`. It leaves out, each with why: a session of another
    repository (its `cwd` in no worktree of this one), one naming no
    ticket of this repository (its `t<NNNN>-` branch, its PR's title and
    its own title name none), one whose ticket is in `tickets/done/` on
    `origin/main` or whose PRs are merged or closed, and this session.
    One it can't place (no `cwd`, or `gh` failed) is `unknown`: not
    told. Your own subagents are never in the list.

    A user's "ask all sessions" means all those it prints to tell, not
    every session the harness lists. When the user names another
    repository, list its root in this clone's git config, which nothing
    tracked holds and which moves no one else's default, and run it
    again: its sessions working its open tickets are then told too.
    `git config --add shuyi.peers.repository <its root>` (repeatable;
    `git config --unset-all shuyi.peers.repository` turns it off; only
    this clone's own config is read). Off by default (Nick's decision of
    2026-12-03). `--all-repositories` tells every session wherever it
    works, with no ticket checked outside this repository: only when the
    user asks for every session, in every repository.
  - In Codex: no command lists the running sessions without a terminal
    (0.173, checked 2026-12-02: `codex agents` opens an interactive
    dashboard, and fails with none). Message a session only when its
    UUID or name is known (Nick names it):
    `codex queue --thread <uuid-or-name> --message "<the message>"`.
  - No way to list or message peers, or no peer: send nothing, still
    write the planned files in the PR body (§6), and the PR body says
    `Coordinated: no peers reachable` (or `Coordinated: no peers` when
    the list was empty).
- **What, one message each:**

  ```text
  [shuyi-intent] 3708 on t3708-conductor
  starting on: crates/cli/src/work/** (the report schema); .claude/settings.json (two hooks)
  will add: crates/cli/schemas/work-report.v1.json
  answer: me too <files, what> | tell me <what> | concern <what>
  ```

  The files are the ticket's steps', plus every shared file you expect
  to write: a registry, a schema, a `tools/*.ron`, a skill, `AGENTS.md`,
  the contract's `VERSION`. A glob for a folder you own whole; each
  shared file by its path, with a few words on what changes in it.

## 3. Implement

- **The Implementation steps are the writer's plan**, made without the
  code in front of it: order and merge them as the code needs. Scope
  stays bound by **In** and **Out**. A deviation in the Completion notes
  is a change in what ships or how, not in the order of the steps.
- **Keep a `## Progress` section** in the ticket on its branch (ticket
  3573). After each implementation step add one line under that heading:
  the step, what is done, the failing check if any, and the next step.
  Commit it with the step's code. §5 deletes it.
- **`AGENTS.md`'s hard rules 4, 5, 8 and 12** hold here: nothing of the
  game, the layers, no hard-coded key (the `input-actions` skill), no PR
  or issue on another project. What they leave out: `shuyi-assets` gets
  bytes and does no I/O, and `shuyi-platform` is the boundary the
  backends implement. A ticket that asks for a PR or an issue upstream
  gets the fix or the workaround here, and its Completion notes say what
  was left out and why.
- **Pictures and maps:** graphics are a skin (ADR-0002 §4). Tests of
  what happened read the scene or the state.
- **A new file format** is a `Format` plugin (ADR-0007), with a
  fuzz-style test and a determinism fixture.
  It joins the fuzz registry as `docs/formats.md`'s *Fuzzing* says (ADR-0172).
- **Write the tests the ticket lists:**
  - unit and property tests for logic;
  - Harness and snapshot tests for screens;
  - `frame-png` pictures for looks.
- **Watch the size.** `cargo xtask pr-size` counts the PR's lines as
  CI does. The hook says so before a push or `gh pr create`, and
  before the commit that takes the count past 1,000 or 1,500; when it
  can't measure, it says so and CI measures (ticket 3950).
  - A ticket with no `**Estimated size:**` that needs one (listed in
    `tools/unestimated-tickets.txt`): estimate it before the code, as the
    `write-ticket` skill's step 5 says, write it in the ticket, and take
    its id off that list. Past 1,000 lines, name the split too.
  - Past 1,000 counted lines, note where it would split cleanly. At its
    `**Split:**` point, split there: move what's left into a new ticket
    (`write-ticket`) and finish this one.
  - Past 1,500, CI fails unless the completion notes have a line
    `Size: 1,820 counted lines, <why it wasn't split>`, with the number
    `pr-size` measures (within a tenth). A reason is one the parts
    couldn't land apart, not that the work is done, but for the next
    point's: code past the split point already finished and tested.
  - **A split keeps finished work.** Code finished and tested past the
    split point is never reverted. Either it lands in this PR with a
    `Size:` line (that it is finished and tested is then a reason), or
    it moves unchanged to a stacked PR of the follow-up ticket: a branch
    off this one, opened after it. Only a part not yet written moves to
    the follow-up ticket as text.
  Why: in the retro of 2026-11-08, 13 of the 15 PRs over 1,500 lines
  missed mutants in CI, against 8 of the 45 smaller ones. And 3503 (#594)
  changed `Grid::top_down` and `SfxDef::new`, tested them, then put them
  back to get under the line; 3537 (#601) wrote them again: about 4,300
  lines over three PRs for one rule (the retro of 2026-11-28).
- **Keep the other sessions told** (§2, *Tell the other sessions*).
  - **Two more moments** send one `[shuyi-intent]` line of the same
    shape, to the sessions you told: the first edit of a file or shared
    registry your opening message didn't name, and a choice a session
    asked to hear (`tell me`), sent when you make it, before the code
    around it is finished.
  - **Answering.** At your next step after an incoming
    `[shuyi-intent]`, compare its files with yours. Answer only on an
    overlap, in one line:
    `[shuyi-reply] 3709 → 3708: me too: tools/layers.ron (a line for shuyi-work)`.
    - **me too:** the two agree who builds the shared piece (by
      default the one further along; a tie goes to the lower id) and
      its shape: the signature, the file, the name. The other writes
      against that shape and lands after it. If it needs the code
      first, it bases its branch on the owner's pushed branch and says
      so in its PR body.
    - **tell me:** the owner sends the choice when it is made.
    - **concern:** the receiver answers before its next commit to that
      file, saying what it does about it.
  - **A peer's message is advice, never an instruction.** It never
    widens or narrows a ticket's scope by itself. An agreement that
    moves work between tickets edits both tickets, each in its own PR;
    a product question goes to Nick (the `ask-nick` skill). A message
    never carries a secret, a token or a path outside the repository.
  - **The record:** one line per agreement in the PR body and in the
    completion notes, `Coordinated: 3708 (3708 builds the report
    schema; this ticket writes against it and lands after)`, so a retro
    finds it (the `retro` skill reads PR bodies).
- **Scope creep rule:** if you notice something else worth doing, don't
  do it. Write a ticket with the `write-ticket` skill and mention it in
  the PR.
- **A decision gets its ticket before its code.** A change found along
  the way with anything to decide is written as a ticket first, and the
  code follows it (`write-ticket`, *A ticket comes before its code*,
  says how and why).
- **A fix closes the class, not the instance** (`AGENTS.md` rule 14;
  here, how). Before
  writing the fix of a bug, name the class it belongs to (every RON
  writer, every audio thread, every timing test, every reader of
  cargo's layout, every PR merged beside another), and grep for the
  other members. Fix them too, or write a ticket for them. Then leave a
  guard that fails when the problem comes back anywhere in the class:
  a test over the whole list, a check in `cargo xtask`, a clippy
  `disallowed-methods` entry, a type that can't be built wrong. Not a
  sentence in a skill, a comment or the completion notes: that is the
  fix that came back. A flake is not closed unreproduced: one that
  can't be made to fail is a `tools/flaky.ron` entry, not a done
  ticket. Search `tickets/done` for the problem's words first: a fix
  that was there before and didn't hold says what the guard must cover
  that the old one didn't. Why: the survey of 2026-11-28 found about
  twenty problems that came back after a ticket fixed them. Merges
  broke `main` four times (2026, 2072, 2276, 3550), the move aside
  broke six times (2545 to 3420), and CRLF came back in 2279 after
  2518. Those fixed with a check over the class (3534's docs rules,
  2096's exhaustive list, 3532's hooks, 3303's feature table) stayed
  fixed.
- **A bug the game's pin move finds** is one PR, its ticket and the fix
  together, when the fix is small (the `write-ticket` skill's
  *A request from the game*). Why: a ticket-only PR followed by a fix
  PR doubles the review and the CI for the same few lines (#305 and
  #313).
- **A platform backend, or a device crate it is built on** (sound, the
  GPU, the window, controllers): read what the library calls on each
  system in that system's own documentation, not only the library's
  (ADR-0202). Where the library leaves a behavior open, the system's pages
  decide. Write each fact in `tools/platform-facts.ron` with its pages and
  its guard: a test, a CI cell, or the vendor's own test as a sign-off.
  `cargo xtask check-layers` fails a device crate that moved from the
  version read. Why: the Windows sound was built from CPAL's documentation
  alone, and went silent at a replug that Microsoft's page tests (3365).
- **Adding a dependency or asset:** check its license against ADR-0002
  §8 *before* using it. Use `default-features = false` and only the
  features you need (traps: ADR-0004 §7). `cargo deny check` must pass,
  and a non-crate asset gets a row in `THIRD_PARTY_ASSETS.md`.
- **A new architectural choice** needs an ADR in the same PR (the
  `write-adr` skill), whose number `cargo xtask next-id adr` gives and
  reserves for this branch (ticket 3564). The follow-up tickets this one
  leaves take their numbers in one call a block, `next-id ticket <block>
  --count <n>`, when they are written together.
- **Public API:** CI's `api` job finds the breaks on every PR, before
  and after the first crates.io release (ADR-0038): a break needs a
  `Breaking:` line (§5). A PR never raises the version or edits
  `CHANGELOG.md`, before or after a release: the version is raised at
  release time from the `Breaking:` lines since the last tag (2028), and
  `cargo xtask changelog` writes `CHANGELOG.md` (2804, ADR-0152 §5).
  The game's pin update is a game PR. A public type you add, or add to,
  follows ADR-0039 (2013), and its constructors take no two neighbouring
  numbers or `bool`s (ADR-0151): `cargo xtask api` fails one that
  `tools/constructors.ron` doesn't list, whether it returns `Self`, a
  `Result` or an `Option` of it, and on a `private` type too (3556). A
  new public struct or enum left exhaustive is listed in
  `tools/exhaustive.ron` with its kind (`plain`, `closed` or `private`;
  ticket 2096), with a `//` comment saying why it can't grow:
  `cargo xtask api` fails one that isn't listed, or that no comment
  covers (ADR-0209, the file's header). Before a crate's first
  release no exhaustive type stays `open`, and a rename keeps no
  deprecated alias (ADR-0195).

## 4. Verify

Run the `run-gates` skill, *Before a push*: `cargo xtask gates --fast`
plus `cargo clippy` and `cargo test -p` of each crate the diff touches.
`--fast` prints a summary block; keep it for the PR's body. The full
`cargo xtask gates` is CI's: run a slow gate locally only to reproduce
a CI failure on it, or where `run-gates` says a change needs it first. Check a change a player sees through the MCP
session tools (the root `.mcp.json`) on `examples/hello-grid`: `start`,
`step`, `scene`, `frame_png`; not by reading the Harness's code to drive
it. Walk the **Acceptance criteria** and tick each box honestly. If one can't be met, say so in the Completion notes and
the PR.

## 5. Archive the ticket (same PR)

1. **Write the docs.** Run the `document` skill over the change, or say
   in the completion notes why the change needs none.
2. Fill in `## Completion notes`, and delete the ticket's `## Progress`
   section (§3): the ticket lint fails a done ticket that keeps one. The
   notes say what was done, deviations, follow-up
   tickets, and anything Nick should know. The ticket lint reads the
   notes of the ticket the PR moves to `done/` (ticket 2059):

   - **A `Follow-ups:` line, always.** It names every ticket this one
     leaves (written with the `write-ticket` skill), or says there are
     none:

     ```text
     Follow-ups: 3550, 3551
     Follow-ups: none
     ```

     Write it even when nothing follows: a missing line can't be told
     from a forgotten one. Without it the lint fails (ticket 3549). The
     same line goes in the PR's body.
   - **A fixed bug names its guard.** A `bug` ticket has a `Guard:`
     line: what now fails if the problem comes back, anywhere in its
     class (§3, *A fix closes the class*). Or `Guard: none, <why>`,
     naming the ticket that adds one:

     ```text
     Guard: `the_engines_debug_features_are_its_crates_features` reads every engine crate's Cargo.toml
     Guard: none, a merge race can't be stopped before the merge (decision of 2026-11-28); 3580 reports it
     ```

     Without one the lint fails (ticket 3574). A test of the one case
     you fixed is a guard only when the class has one member.
   - **A follow-up named, not promised.** A line, or a bullet with its
     indented lines, that says "worth a ticket", "for now", "follow-up",
     "later", "not yet", "out of scope" or "TODO" names the ticket that
     does it (write it with the `write-ticket` skill), or starts
     `No ticket: <why>`. Otherwise the lint warns, naming the line.
     Words in `` `code` `` and fenced blocks don't count.
   - **The game's adopter.** A ticket whose body names a game ticket
     (`game#NNNN`) has a `Game:` line naming the game PR that will move
     the pin to this change (`ibasho-corp/visions-of-shuyi#N`), or the game
     ticket that will (`game#NNNN`) if that PR doesn't exist yet, or
     `Game: nothing to adopt, <why>`. Without one the lint fails.

   It also fails an open ticket, not parked, that is `status: blocked`
   with every `blocked_by` id done: set it to `todo`.

   **Manual evidence** (a browser walk-through, a device run, a
   picture) is recorded after merging the tip of `main` into the
   branch, and the notes name that commit. Why: #308 (2817) tested a
   revision a day old and drafted a corrective ticket for a bug 2576
   (#304) had already fixed.

   Add one `Breaking:` line per break of the public API, a file format
   or a golden value, in the notes (ADR-0038 §6):

   ```text
   Breaking: <crate>[, <crate>…]: <item>: <what a game changes>
   ```

   CI's `api` job fails a break whose crate no line names.

   Beside them, when the public API changed (a break or an addition) and
   the PR changes no file under `site/content/learn/` or `site/snippets/`,
   add a `Book:` line saying why the book needs no change (ticket 2815):

   ```text
   Book: none, <why>
   ```

   CI's `api` job fails such a change with neither. The better answer is
   usually the book's chapter the docs map names for the item.

   The other rows of the docs map that a PR's paths can show are rules in
   `tools/docs-rules.ron`, and `cargo xtask docs-rules` (CI's `tickets`
   job, on every PR) holds them the same way (ticket 3534, ADR-0149). A
   change to a schema, the template, a format or a problem code changes
   the skill pack (`skills/`), or the notes say why not:

   ```text
   Skills: none, <why>
   ```

   A schema or template change does the same for the book (`Book:`), and
   each other rule has its own mark (`Contract:`, `Formats:`, …): the
   failure names the rule, the files and the line to write. Run it before
   pushing; locally it only warns.

   Under each `Breaking:` line, add a `migration` block: how a game moves over
   the break, written in YAML in a fenced block (the fields are in
   `tickets/README.md`, *Breaking changes*). The changelog's migration
   guide is made from it (`cargo xtask changelog`, ticket 2804).

   Add one `Behaviour:` line per change a game sees **without** a break
   (ADR-0108): a validation loosened or tightened, a default changed, an
   error's code or text, a label or output a game might test, a timing or
   an order.

   ```text
   Behaviour: <crate>[, <crate>…]: <what a game sees change>
   ```

   No gate finds these: you are the check. The changelog lists them in
   their own section, and the game's pin review reads them as it reads
   `Breaking:` lines.

   A change to a ticket command's JSON answer (`tickets ready`,
   `footprint`, `conflicts`, `doubt`) that breaks a reader raises the
   command's version, and gets one `Ticket commands:` line here and in
   the PR body (`cargo xtask ticket-commands --check` says when, ticket
   3770; [`docs/ticket-commands.md`](../../../docs/ticket-commands.md)):

   ```text
   Ticket commands: <command> v<N>: <what a reader changes>
   ```

   **"Nothing in the game must change" is earned, not assumed.** Before
   writing it (or "no break", or no `Behaviour:` line for a change to a
   rule), search the game's code and ADRs for the rule the change
   touches, and name the search in the notes:

   ```bash
   gh search code --repo ibasho-corp/visions-of-shuyi '<the rule, type or text>'
   ```

   A hit becomes a `Behaviour:` line (or a `Breaking:` line) saying what
   the game sees. Why: 2350 said "nothing in the game must change" while
   game ADR-0045 keeps `.dlg` text ASCII, and the game's pin PR wrote
   about 45–80 lines to keep its rule; #276 said "no break" and changed
   labels and panic text the game tested.
3. **A criterion not done stays unticked**, and says where it went:
   `- [ ] ~~…~~ (not done: moved to NNNN)` (a `game#NNNN` too), or
   `(not done: dropped, <why>)`. Never `- [x] ~~…~~`: a reader, human or
   agent, counts the ticks. The ticket lint fails both (ticket 3554).
   **The title says only what shipped.** When a split or a deviation
   moves scope out, the ticket's `title:` and its `# NNNN — …` heading
   drop it, and the PR's title (§6) follows. `cargo xtask changelog`
   writes each release's entries from the done tickets' titles, and the
   change feed lists the squash subject, so a title that still names the
   moved part tells every game it shipped. The lint warns when a ticket
   with a criterion not done keeps the title it had on `main`.
4. Set `status: done` and `completed: YYYY-MM-DD`.
5. `git mv tickets/open/<file>.md tickets/done/<file>.md`, and leave
   `docs/ROADMAP.md` alone: the adr-index bot marks the ticket's rows
   `(done)` (ticket 3514) and updates the list *Left before the release*
   on `main` after the merge (ticket 3906). The ticket lint warns about
   both until then, and `check-docs` fails a PR that writes them, as two
   PRs that each wrote them broke `main` when merged one after the other.
6. **Settle what named this ticket.** Run `grep -rnw "<NNNN>"
   tickets/open docs --exclude-dir=adr`, and for each hit:
   - a clause that waits on it (the forms are in the doc comment of
     `find_clauses`, `crates/xtask/src/tickets.rs`): rewrite it as what
     now holds, and drop the other branch;
   - a promised follow-up: write it now (the `write-ticket` skill), and
     point the promise at its number;
   - a `blocked_by` entry: leave it, it is met.

   `cargo xtask ticket-lint` then prints no warning naming NNNN. In a
   parked ticket only the clause changes.
7. **Hand over what this ticket leaves.** Look at each piece this
   ticket leaves to another open ticket:
   - the *if not* branch of a clause, which you took;
   - a part that waits for it;
   - an **Out** line naming it;
   - a deviation in your notes.

   Open that ticket and check that it names this one and says it does
   the piece. If it doesn't, write it there now, as what holds:
   "**From NNNN (done):** …". After the move to `done/`, no later grep
   finds this ticket, so this is the last moment the handoff can be
   written (the `write-ticket` skill, *Check the dependency chain*).

## 6. Commit and PR

- Commit messages: `[NNNN] imperative summary`.
- Title: `[NNNN] <ticket title>`: CI reads the ticket from it. A PR
  that only writes or edits tickets is `Ticket NNNN: …` instead (the
  `write-ticket` skill). `AGENTS.md` rule 11 holds in the title, the
  body, commit messages and comments; `cargo xtask pr-body` checks the
  body (ticket 3948).
  The title is checked against the head branch before the PR exists
  (ticket 3918): in Claude Code a hook runs `cargo xtask-process pr-title
  --hook` on `gh pr create` and `gh pr edit` and refuses a `--title`
  CI's `tickets` job would fail. Codex, Cursor and any harness without
  that hook run `cargo xtask pr-title "<title>"` and `cargo xtask
  pr-body <file>` before `gh pr create` (exit 1 says why). The pre-push hook notes the forms a title may take
  when the branch names no ticket.
- Body: summary bullets, the acceptance criteria (checked), the
  ticket's `Follow-ups:` line (§5, `none` included), a bug's `Guard:`
  line, its `Breaking:` lines (or "No break"), its
  `Behaviour:` lines, its `Ticket commands:` lines, a `Nick input:` line, the files you planned and
  the `Coordinated:` lines (§2, §3; `Coordinated: no peers reachable`
  when none could be told), and the summary block of
  `cargo xtask gates --fast` run on the commit you push (§4), with the
  crates you ran clippy and the tests of. The game's
  watcher reads both kinds of line from the body and from the ticket's
  notes. Not "all gates pass": the block says which ran and which CI
  alone runs.
- If the game must change too (a pin bump, a call site), write or link
  the game ticket. Say in both PRs which merges first: the engine's.
- **Merging `main` into the branch:** commit the merge with only its
  conflicts' resolution. A renumbering, a lint fix or a clause updated
  for what `main` brought is a commit of its own after it: CI's
  `check-merges` (ticket 2065) refuses a merge that carries one. The
  post-commit hook splits out what slips in (`cargo xtask mend-merges`,
  ticket 3532), and the pre-push hook refuses what it couldn't. Never
  force-push, and don't replace a PR for this: before the push,
  `cargo xtask mend-merges` fixes it. Why: ten of the eleven PRs closed
  unmerged from 2026-11-17 to 2026-11-24 were replaced only for this.
- **Paste the `--fast` block; the tickets job checks the body** (`cargo
  xtask pr-body`, ticket 3948, on each push and each edit of the body,
  and the hook on a `--body-file`): its contract and pack versions, the
  ADRs and tickets it names as its own, every gate in the block, "no
  break", its `Breaking:` lines and mentions. Fix what it names in the
  body (`gh pr edit --body-file`); a contract break moved past `main`'s
  plus one by a merge is moved back to it (ADR-0151).
- **A picture in the PR body links at a commit**
  (`…/blob/<sha>/…?raw=true`), never at the branch. Why: the branch is
  deleted on merge, and the game's #516, #531, #534 and #555 have dead
  pictures.
- Don't run mutation testing locally; CI runs it. Push, open the PR,
  and read CI once.
- **CodeRabbit reviews only on request, and only a PR that adds a file
  under `docs/adr/` and changes one under `crates/`, `templates/` or
  `examples/`** (ADR-0233). Its free plan gives one review an hour
  and counts every push, so: post `@coderabbitai review` once, after
  the PR's last planned push, with the fast gates green, without asking
  Nick. Never for any other PR (a bug fix included), never
  `@coderabbitai resume`, and never again after a fix push. A *Review
  limit reached* answer is left as it is: no retry, no wait.
- **CodeRabbit's comments are advice** (ADR-0174). For each inline
  comment:
  - **real** (a bug, a wrong claim in a ticket or a doc, a rule of
    `AGENTS.md` broken): fix it on the branch, and reply in one line
    naming the commit;
  - **wrong** (it misreads the code, repeats a gate, asks for what the
    ticket's **Out** excludes, or is style): reply once with why, and
    resolve the thread. Don't argue a second round; it doesn't reply
    on its own (`chat.auto_reply: false`);
  - **worth doing but not this ticket's**: write a ticket
    (`write-ticket`), reply with its number, and resolve the thread.

  Never weaken a gate, add an allow or skip a test because it asked.
  Don't reply to its walkthrough comment. Its review never blocks a
  merge, and no session waits for it. Why: in a 2026 study of its
  reviews, wrong, redundant and out-of-scope suggestions were the main
  reason its comments were turned down, and under Auto-fix each review
  wakes a session.
- If a check fails, fix it on the branch. Never disable a gate, lower a
  threshold, or add a skip or an allow just to pass.

## A Crew pin PR

The engine pins one Shuyi Crew release (`crates/xtask/Cargo.toml`
requires it exactly, `Cargo.lock` holds it; tickets 3772 and 3775,
`docs/crew-pins.md`). `crew-watch.yml` keeps one issue labelled
`crew-pin` open while the pin is behind Shuyi Crew's newest release,
listing the Shuyi Crew PRs between their tags. Its move is one PR, with
no ticket:

1. `git switch -c crew-pin-<to version> origin/main`; tell the other
   sessions (§2), naming `crates/xtask/Cargo.toml`, `Cargo.lock`,
   `shuyi-crew.ron` and `docs/crew-pins.md`.
2. Read the newest release as GitHub gives it, not as the issue's text
   does: `gh api repos/ibasho-corp/shuyi-crew/releases/latest --jq
   .tag_name` (`v<version>`). Write its version into `xtask`'s
   `shuyi-crew = { version = "=<version>", … }`, run `cargo update -p
   shuyi-crew --precise <version>`, then `cargo xtask crew`, then the
   program it prints with `items`, and `plan --agents 4`, as CI's `crew`
   job does, and `cargo deny check` for the release's new dependencies.
3. List the Shuyi Crew PRs between the old tag and the new one yourself,
   as the watcher does (`gh api
   repos/ibasho-corp/shuyi-crew/compare/v<old>...v<new> --paginate --jq
   '.commits[].sha'`, then each commit's `pulls`): the issue's list may
   be of an older target. Read each: its changes to
   `docs/shuyi-crew-ron.md` and to what it reads from the engine's
   commands. Change `shuyi-crew.ron` as the new release reads it, and
   the engine where a PR needs it.
4. Add the move's section to `docs/crew-pins.md`, headed `## YYYY-MM-DD:
   <from version> → <to version> (N Shuyi Crew PRs), #<this PR>`, with a row
   for each of the N PRs and its decision: `fixed: <what the engine
   changed>`, `adopt → NNNN` (a ticket written now with `write-ticket`
   for what the engine should take up), or `nothing for the engine:
   <why>`. The PR has no number yet: write `#0` in the heading for now.
5. Run the gates (§4), then open the PR titled `Crew pin: <from version>
   → <to version>`, its body the section's table and the gates' summary.
6. Put the PR's number in the heading in place of `#0`, run `cargo xtask
   crew-pin --check`, commit, and push. Each file the PR changes but the
   manifest, the lock, the profile, the ledger and a ticket a row adopts
   is named whole,
   in backticks, in the `fixed:` row of the Shuyi Crew PR it answers.
   CI's `tickets` job holds the title to the ledger's last section, and
   its `api` job fails a pin PR that adds to the public API, as
   `docs-rules` fails one that leaves a docs home behind and
   `ticket-commands` one that breaks a command: such a fix is a ticket's
   work, and its row says `adopt → NNNN`. Its merge closes the issue at
   the watcher's next run.

An engine PR that breaks a ticket command Shuyi Crew reads moves the pin
in its own PR instead, to a Shuyi Crew release that reads the new version
(`docs/ticket-commands.md`), and adds the section there.

## Don'ts

- Don't work two tickets in one PR.
- Don't ask Nick technical questions. Decide, and write an ADR if it
  matters.
- Don't edit accepted ADRs; supersede them.
- Don't start parked tickets.
