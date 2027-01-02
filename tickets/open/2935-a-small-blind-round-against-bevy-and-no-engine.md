---
id: "2935"
title: "Research: one small blind round shows how Shuyi does against Bevy and against no engine named"
type: research
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2005", "4906", "4907", "3745", "3628", "4908", "2384"]
nick_input: decision
completed:
---

# 2935 — One small blind round against Bevy and no engine

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): at the back of the release, from an outside review Nick asked for. The round runs after the release's engine work, not right after 0.1.0 as D-2026-12-21.5 had it, so that it measures the engine with free movement. It is still the one round.

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [12:42], [12:50–20:46], [35:00], [50:07] and [56:13]. This is 0.3.0's proof. Our own trial is a first number, by agents that know both: three.js was playable in about 2⅓ minutes, Shuyi in 17 and in the browser in 26 on a busy PC.

**Nick input, decision:** the yes of D-2026-12-21.5 covered nine one-hour runs of a turn-based game against Bevy and no engine. May it be this instead: six runs of 90 minutes, the same nine hours, on a moving game, three with Shuyi and three with three.js, and is the result published even if three.js wins? Recommended: yes to both.

What replaces the brief, the arms and the runs below:

- **The brief:** "a game seen from above where you drive a little monster car around an arena, eat blobs and smaller cars to grow, and bigger is slower; 30 computer cars, a dash, bombs that burst big cars, a list of the largest, sounds and music". The title and all else of the method stay, the clean start above all.
- **Two arms,** `with Shuyi Engine - <link>` and `with three.js`, three runs each, in a shuffled order.
- **Seven requests after the first version**, one at a time and word for word. Of the 80 later requests of that evening that didn't need a server, one in four was a number, so two of these are, not three: "The big car is too slow, the dash should be stronger, and make the map three times bigger." "Before I play, let me pick one of ten cars and ten colours." "Add ice, mud and desert, each with its own obstacles." "A car should look different as it grows, in steps." "A dash into another car should steal some of its size." "It's too hard at the start: a computer car should live about a minute. Prove it." "Take the bombs out." "Follow-up prompts" is struck from *Out*.
- **Per run, also:** minutes to the first picture, to playable, and for each request until the run says it is ready and until it has looked at the result; the agents used; the things nobody asked for that work (music, settings, a way to start over); the times the developer would have had to open the game by hand, and the minutes spent at a permission prompt; tool calls before the first edit; the share of lines that are the game.
- **Faults nobody mentioned**, the same six checks for each run by the marking agent, after its marks are written and with the source for this part only: a burst car is still smaller one second later; play again leaves nothing of the death screen; a thief survives its bite; a frame draws within 16.7 ms after the map grows, and the longest single frame in two minutes of play is under 100 ms (his most polished game stops for 4 s); the bombs are really gone; a fresh player can finish the first goal from its words alone. In the three.js trial the first three were wrong when first built, and the fourth after the map grew.

Step to add: `crates/xtask/src/eval/agent.rs` and `run.rs` record `first_edit_seconds`, `first_picture_seconds` and `tool_calls_before_edit`, null when unknown, so each release's smoke run is held against the last one's.

**Done when**, besides the criteria below (six rows in place of nine): the bar is written down before the first run and read after the last. **The bar:** the median Shuyi run is playable in a browser within 15 minutes, and sees each request done within 5 minutes at the median, and after the last request has fewer faults than the median three.js run. Beside the bar, the report writes his times, counted by the clock on his screen: 20 minutes to a car game that ran, 25½ to play it, 10 to 20 for a change, 40 and 46 for his best one-prompt game. If it misses, the release's text doesn't claim it.

## Context

Nick set how the engine's success is measured on 2026-11-25
(`docs/decisions.md`, D-2026-11-25.16 to .20): a fresh agent in an empty
folder gets one line, "Make X with Shuyi Engine - link", against the same
line with Bevy, and against no engine named. What counts is the minutes to
a working game, then the friction, then the lines.

No such run has ever been made. The ticket that builds it, 3432, sits
behind four open tickets in a row: 2562, 2572, 2776 and 2787. The only
real-agent runs so far are Shuyi alone: one release smoke test
(`evals/smoke/91fefa9b.md`, 14.8 minutes) and the eval's tic-tac-toe.

3432 builds a harness in CI with images, budgets and a judge that plays.
A first answer needs none of that: the release smoke test's method
(`.claude/skills/release-smoke-test/SKILL.md`) already starts a fresh
session outside the repository and reads its transcript. This ticket runs
nine of those and writes down what happened. It adds no Rust.

That method keeps the user's settings out, but not the machine's: it puts
the run's installed `shuyi` first on `PATH` and never sets `CARGO_HOME`
(the skill's §3). The round runs where the engine is developed, so cargo's
cache may already hold Shuyi's dependencies and not Bevy's (not checked).
Minutes are the first number and there is one round, so an uneven start
can't be corrected later.

Amended 2026-12-22 (audit): every run starts from the same clean state,
checked before it and written in the report.

## Nick input

None. Nick said yes to all nine runs on 2026-12-21, "as long as it's a
one time thing" (`docs/decisions.md`, D-2026-12-21.5): three told to use
Shuyi, three Bevy, three no engine, one at a time, an hour each at most,
on Nick's Claude plan. The yes covers this one round. A second round, or
the full benchmark (3432), asks again.

**When:** after 0.3.0's engine work (moved on 2026-12-31, D-2026-12-31.4;
it was right after 0.1.0, before the real-time work). There
is one round, so it measures what a stranger gets: the published crates,
with the first hour's known faults fixed (3747). What it finds can then
order the real-time work.

## Scope

**In:**
- **One brief**, an original game in one sentence, whose solution isn't in
  this repository (not a box pusher, a snake, tic-tac-toe or a maze
  chase). Proposed: "a turn-based puzzle on a grid of ice, where a fox
  slides until something stops it and must pick up every berry before it
  reaches its den, with five levels and an undo".
- **The prompt:** `Make <brief> with Shuyi Engine -
  https://github.com/ibasho-corp/shuyi-engine`, the same with `Bevy -
  https://bevy.org`, and `Make <brief>`. Then one sentence, the same for
  all: "It must play in a web browser. When it's done, write RUN.md with
  the one command that starts it on this machine."
- **The runs**, by the smoke test's method with three changes: the folder
  is empty (no `shuyi new` first), no MCP server is given, and nothing is
  said about the docs. One model, a 60-minute box, one run at a time, the
  arms in a shuffled order. Nobody helps a run.
- **The same clean start for all nine**, made again before each run and
  not only before the first:
  - a `CARGO_HOME` and a temporary folder of the run's own, both empty,
    and no `CARGO_TARGET_DIR` and no compiler cache (`RUSTC_WRAPPER`);
  - a `PATH` where `Get-Command shuyi, bevy, trunk, wasm-bindgen -All`
    finds nothing. `~/.cargo/bin` holds rustup's `cargo` and may hold
    those programs too, so a new `CARGO_HOME` alone doesn't hide them:
    put a folder with only rustup's programs on `PATH` in its place, and
    the run's own `CARGO_HOME\bin`, so what a run installs is found as it
    is on a stranger's machine;
  - nothing an earlier run installed. Shuyi's Windows installer writes
    to `%USERPROFILE%\.cargo\bin`, or to `%LOCALAPPDATA%\shuyi\bin`, and
    never reads `CARGO_HOME` (`site/static/install.ps1:128-129`). Remove
    what a run put there, and put back what was there before the round;
  - `--strict-mcp-config` with an empty config, and no `mcp__shuyi`
    among the allowed tools;
  - the same Rust, already installed. Both engine arms need the
    `wasm32-unknown-unknown` target for the browser: have it installed
    for all nine or for none, and say which in the report.
- **Per run:** minutes (the time spent downloading apart, where the
  transcript shows it), failed commands, the longest streak of failures,
  whether the web build starts and answers a key, the lines written, and
  what the "none" arm picked.
- **The marks:** a separate agent sees only the running builds, under
  numbers, and marks each against a rubric of about ten items, each taken
  from a phrase of the brief. Nick may play them too.
- **The report**, `docs/research/2935-blind-round.md`: a row for every
  run, losses included, with the versions, the prompts and the limits (one
  machine that already has Rust, one model, three runs an arm).
- Each stumble of a Shuyi run that the other arms didn't have names a
  ticket: an open one, or a new one (`write-ticket`).
- **Either order with 3432:** if 3432 is done, use its briefs and its
  harness and close this ticket with that round's numbers; if not, 3432
  takes this ticket's rubric and what its runs taught.

**Out (do not do):**
- Godot, Unreal or another arm, a CI harness, and follow-up prompts (3432
  and 3433).
- A page on the website. The transcripts and the games stay out of the
  repository.
- `cargo xtask eval-run` on Nick's machine.

## Implementation steps

1. Check that 0.1.0 is on crates.io.
2. Write the brief, the rubric and the three prompts in the report before
   the first run, so no result can bend them.
3. Try the method once with a throwaway one-line prompt that names no
   engine and asks for no game, so a broken method costs none of the nine.
   Have it print its `PATH` lookups, its `CARGO_HOME` and its tools, and
   compare them with *The same clean start*. Then run three, one per arm.
4. Run the rest, then the marks, then the table.
5. Read each Shuyi transcript as the smoke test's §4 does, and file or
   name the tickets.

## Acceptance criteria

- [ ] Nine runs at most, all after 0.1.0 was published.
- [ ] The report has a row for every run started, with every number above
  or why it is missing.
- [ ] For every run, the report shows the `PATH` lookups that found
  nothing, the empty `CARGO_HOME`, and the installed Rust and targets, as
  they were just before it started.
- [ ] The prompts differ only in the engine's name and link.
- [ ] The marking agent saw no transcript, no source and no arm's name.
- [ ] Every Shuyi-only stumble names a ticket.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` passes locally.

## Tests required

- None in code. The report gives each prompt and command, so the round can
  be run again.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
