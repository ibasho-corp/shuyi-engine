---
id: "3754"
title: "A session's `[shuyi-intent]` reaches only sessions on this repository whose ticket is still open, picked by `cargo xtask tickets peers`, with other repositories behind a toggle that is off by default"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 3754 — Sessions are told only of their own repository's open work

## Context

3729 (done) made a session tell the others which files it starts on,
through the harness's own messaging: the `work-ticket` skill's §2 *Tell
the other sessions* says to message "each local session whose title or
branch names a ticket id of this repository", and "not one whose ticket
is already in `tickets/done/` on `main`". Nothing checks it: the session
reads `ListAgents` and picks by eye.

On 2026-12-03, working 3556, Claude was asked to "ask all running
sessions" whether they had added to a growable type. It messaged all 32
local Claude Desktop sessions:

- **merged sessions:** several whose PR had already merged on `main`
  (3361 at #808, 3596 at #810, 3751 at #812), which answered `no` about
  work that was done;
- **other repositories:** the game's (`ibasho-corp/visions-of-shuyi`)
  chats (game tickets 0265, 0334, 0528, 0537, 0877, 0935, 1311, 1333,
  1382, 1278) and chats with no ticket at all (overviews, research).

Nick, on the same day: asking the merged sessions was wrong, and asking
sessions of another folder or organization "shouldn't be enabled by
default". It is useful at times, "if someone wants a highly modular
game" (a game split over several repositories, or a game and its
engine worked at once). He wants it off for himself, and the whole of it
filed on the orchestrator's path (*Engine: studio*, `docs/ROADMAP.md`,
*The north star*).

On 2026-12-04, working 2231 on `main`'s skill, a session picked the
3598 session from `ListAgents` and sent to its row's `[a8215c]`:
`SendMessage` refused it ("No agent named 'a8215c' is reachable"),
though the peer was live, and the skill said neither what to address nor
what to do with a refused send, so it was dropped unrecorded. Nick asked
for that case here too.

The rule lived in a sentence, and a sentence is not a guard (`AGENTS.md`
rule 14). The class is "who a session's message reaches", and it has
three members: the harness push of today (the skill), `shuyi work
say`'s computed addressing (3730), and the hooks that deliver it (3731).

## Nick input

None. Nick decided on 2026-12-03 that other repositories are off by
default and can be turned on.

## Scope

**In:**

- **`cargo xtask tickets peers`**, in `crates/xtask/src/tickets/`
  beside `conflicts` (3568): it reads the harness's session list as
  JSON on stdin, one object a session (`name`, `cwd`, `branch`,
  `title`, `state`; any of them may be missing), and prints the
  sessions to tell, each with why, then those left out, each with why:
  - **another repository:** a session whose `cwd` is not this
    repository's root or one of its worktrees (`git worktree list
    --porcelain`), compared as paths after resolving case and slashes
    on Windows;
  - **no ticket:** a session whose branch and title name no ticket id
    of this repository (`t<NNNN>-`, `[NNNN]`, `NNNN` in the title; a
    `game#NNNN` or a game branch is not one);
  - **done:** a session whose ticket is in `tickets/done/` on
    `origin/main`, or whose branch's PR is merged or closed. `gh pr list
    --head` takes one branch, so one paged call lists every PR of the
    repository (`gh api --paginate
    'repos/<owner>/<repo>/pulls?state=all&per_page=100'`), and each
    session's branch is matched against them. A session in a listed
    repository is matched against that repository's own PRs, read the
    same way, never this one's. A branch with no PR in the list has none:
    its ticket alone says whether it is done, so an active session with
    no PR yet is told;
  - **itself:** the session named by `--me`.
  A session it can't place (no `cwd`, `gh` failing) is printed under
  its own heading, `unknown`, never told by default, and the run warns
  once.
- **The toggle: other repositories.** Off by default. A clone turns it
  on with git's own config, per user and per clone, so nothing tracked
  changes and nobody else's default moves:
  `git config --add shuyi.peers.repository <path>` (repeatable, each a
  repository's root). A session in a listed repository is told when its
  branch or title names one of that repository's open tickets (its own
  `tickets/open/`, read with `git -C <path>`), and the same three
  filters apply to it. `--all-repositories` turns the filter off for one
  run, and the output says it did.
- **`--json`** for the skill and for 3731's hooks, and the same ordering
  every run (by name, then by ref).
- **The `work-ticket` skill's §2:** *Who* uses the command: list the
  sessions (`ListAgents` in Claude Code), pipe them to `cargo xtask
  tickets peers --me <this session>`, and message only those it prints
  to tell. A user's "ask all sessions" means all of those, not every
  session `ListAgents` shows, unless they name another repository; the
  skill says so, and says how to turn the toggle on.
- **Either order with 3730:** if 3730 is done, its addressing reads
  `shuyi.peers.repository` too, and a run in a listed repository is
  addressed by the same filters; if not, write the filter as a pure
  function 3730 can call (`peers::eligible`), and add this clause's
  other side to 3730.
- **Either order with 3731:** if 3731 is done, its push through
  `SendMessage` picks its recipients with this command; if not, nothing
  to do (3731 reads this ticket's command, and gains the other side of
  this clause in this PR).

- **Either order with 3755:** if 3755 is done, its `[shuyi-fix]` lines
  go to the sessions this command prints, and the skill's text says so;
  if not, nothing to do (3755 sends them to this command's sessions).

**Out (do not do):**

- Messages between machines or clones: 3730's **Out** keeps them out.
- Changing who may message this session: a harness setting, not ours.
- A setting file in the repository for the toggle: the toggle is the
  user's and the clone's, never `main`'s.

**Estimated size:** about 700 lines (code 300, tests 280, the skill and
docs 120).

## Implementation steps

1. The filter, pure, in `crates/xtask/src/tickets/peers.rs`: the
   sessions, this repository's worktrees, its open and done ticket ids,
   the merged or closed branches and the listed repositories in; the
   verdict for each session out. No I/O in it.
2. The command around it: stdin, `git worktree list --porcelain`, `git
   config --get-all shuyi.peers.repository`, the ticket folders on
   `origin/main`, one `gh pr list` call; `--me`, `--json` and
   `--all-repositories`; its line in `cargo xtask help`.
3. The `work-ticket` skill's §2 and §3, then `pwsh -File
   scripts/sync-agent-skills.ps1`.
4. The other side of the clauses in 3730 and 3731.

## Acceptance criteria

- [x] Given the 32 sessions of 2026-12-03 (a fixture written from this
      ticket's Context: names, folders, branches), `cargo xtask tickets
      peers` tells only those on this repository whose ticket is open,
      and lists each merged one under `done` and each of the game's under
      `another repository`.
- [x] With `shuyi.peers.repository` set to a second repository, its
      sessions on open tickets are told, and its merged ones are not.
- [x] A session with no `cwd`, or `gh` failing, is `unknown` and not
      told, with one warning.
- [x] The `work-ticket` skill's §2 tells a session to pick its peers
      with the command, and says how to turn the toggle on.
- [x] Every `tell` entry's `address` is the session's `local_…` id when
      the input has a `sessionId`, and an entry with neither an id nor a
      name comes out `unknown`, never `tell` with an empty address (a
      test, `the_address_is_the_session_id_and_never_empty`).
- [x] The `work-ticket` skill's §2 sends a refused message once more to
      the session's `sessionId`, and if that fails too writes
      `Coordinated: <address> unreachable (<the harness's words>)` in the
      PR body and the notes.
- [x] 3730 and 3731 each name this ticket in an **Either order** clause.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`peers::eligible`): one case per reason (another repository,
  no ticket, done by folder, done by a merged PR, closed PR, itself,
  unknown), a session on an open ticket told, a listed repository's
  session told and its done one not, and the order of the output.
- Unit: paths compared on Windows (`D:\a\b` and `d:/a/b` are one).
- Integration: the command over a fake `git` and `gh` (the `Fake`
  runner of `crates/xtask/src/api/tests.rs`), with the fixture above on
  stdin.

## Completion notes

`cargo xtask tickets peers [--me <session>] [--json]
[--all-repositories]` reads the harness's sessions as JSON on stdin and
prints those to tell, each with why, then those left out under
`another repository`, `no ticket`, `done` and `itself`, then `unknown`.
The rule is `peers::eligible` in `crates/xtask/src/tickets/peers.rs`,
pure; the command reads `git worktree list --porcelain`, `git config
--local --get-all shuyi.peers.repository`, `git ls-tree` of `origin/main`'s
`tickets/open` and `tickets/done`, and one paged `gh api` call for the PRs
of each repository some session works in. The `work-ticket` skill's §2
picks its peers with it and says how to turn the toggle on. Tested over
the 32 sessions of 2026-12-03 (`peers/sessions-2026-12-03.json`), and run
on 2026-12-04 over 15 of the desktop app's live sessions: it told the six
working this repository's open tickets (2170, 3282, 3514, 3598, 1142 and
3756's ticket-writing PR #825), and left out two game sessions, two with
no ticket, four done (PRs #812, #817 merged; 2616, 3596 done) and itself:
15, each once. (A first run, before the `claude/t<NNNN>-` and `Tickets
NNNN…:` readings below, had put 3598's and #825's sessions under `no
ticket`.)
I sent this ticket's `[shuyi-intent]` to those six.

Deviations:

- **The session list is the desktop app's `list_sessions`, not
  `ListAgents`.** `ListAgents` prints titles and states only, no `cwd` or
  branch. `list_sessions` gives JSON with `sessionId`, `cwd`, `branch`,
  `title`, `state` and `prNumber`; the command reads `sessionId` as the
  address (`id` too), and ignores other fields.
- **`prNumber` finds a session's PR too.** The harness keeps a session's
  first branch name (`claude/<slug>-<hex>`) after `git branch -m`, so the
  branch alone finds no PR for most sessions. A session's PRs are its
  branch's and the one `prNumber` names.
- **More places name a ticket.** Besides `t<NNNN>-` and the title, the
  newest of the session's PRs names one by its title (`[NNNN] …`, `Ticket
  NNNN: …`, `Tickets NNNN, MMMM …: …`, the last for a session writing
  tickets, which works this repository too), and `t<NNNN>-` counts after a
  `claude/` prefix. An id from a branch counts though its ticket isn't on
  `main` yet (a ticket written on that branch); an id from a title only
  when it is a ticket of that repository, open or done, so a game id never
  passes for an engine one.
- **The toggle is read from the clone's own config** (`--local`), so a
  global or system entry never turns another repository on, and `git
  config --unset-all shuyi.peers.repository` turns it off whole.
- **The skill reads `--json`,** and messages each `tell` entry's
  `address`: a session's title is printed raw in the text, so a title
  with a line break could pass for a line of the report.
- **Folded in at Nick's word (2026-12-04), from the 2231 session's
  report:** the address is never a `ListAgents` `[ref]`, a session with
  no `sessionId` or name is `unknown` (it had come out under `tell` with
  an empty address), and §2 retries a refused send once and records one
  that fails twice.
- **`unknown` covers one more case:** a session whose branch and title
  name no ticket while its repository's PRs could not be read.
- **The fake runner is the tests' own,** keyed on the directory, as
  `api/tests.rs`'s `Fake` is private there and keyed on `head`/`base`;
  both implement `api::Runner`.
- **3730 can't call xtask.** `peers::eligible` calls nothing of xtask
  outside its file, and 3730's handoff now says it ports the rule into
  its own code (Shuyi Crew after 3758), while the engine's command keeps
  its own copy and runs no Crew binary. 3730, 3731 and 3755 name this ticket in a **From 3754 (done)**
  line, the form a clause takes once its ticket is done (`work-ticket`
  §5.6), and 3755's criterion no longer asks this ticket for a clause.

Docs: the command's facts are in its `cargo xtask help` text and the
`work-ticket` skill's §2, the place the docs map gives the sessions'
messaging; no other page names who a session messages.

Book: none, xtask is the repository's own tool and no public item changed.
Skills: none, no schema, template, format or problem code changed; the
repository's own `work-ticket` skill is updated and synced.
Guard: `the_32_sessions_of_2026_12_03_tell_only_open_engine_tickets` and
`the_command_tells_the_32_sessions_apart` fail if a merged or game session
is told again; the skill now runs the command instead of reading a list.
Nick input: none (his decision of 2026-12-03 is the default, off).
Coordinated: 3514 (#819 lands first; this branch merges main after it, adjacent lines in `tickets.rs`'s mod list, `main.rs`'s usage and `tickets_command`)
Coordinated: 3756 (#825 adds a line under 3730's and 3731's headings; this ticket stays engine-only, its command and §2 run no Shuyi Crew binary)
Size: 1,539 counted lines, the 2231 session's refused-send case was folded in at Nick's word after the PR stood at 1,499 with every other part finished and tested; it shares the command and §2, so a second PR would touch the same ticket, code and skill lines.
Follow-ups: none
