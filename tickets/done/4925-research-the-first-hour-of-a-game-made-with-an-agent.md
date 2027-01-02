---
id: "4925"
title: "Research: the first hour of a browser game made with an agent from one prompt, beside the same game made with Shuyi, and the tickets that close the gap"
type: research
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: decision
completed: 2027-01-02
---

# 4925 — Research: the first hour of a game made with an agent

## Context

Nick, 2027-01-01, on a recording of a one-prompt three.js game: 0.3.0 must give
an agent an environment that helps it build a game and doesn't slow it down
(`docs/decisions.md`, D-2027-01-01.2). On 2027-01-02 he added the same maker's
live games and uncut streams, and then said which release each planned feature
belongs to (D-2027-01-02.1, D-2027-01-02.2).

## Nick input

**Decision:** which features 0.3.0 and 0.4.0 hold. Answered on 2027-01-02.

## Scope

**In:**
- The recording and the streams, timed: first play, each change, what failed.
- The same game made by agents in bare three.js and with Shuyi, timed.
- A ticket for each gap, or a change to the one there is, with its evidence.
- Both releases' order in `docs/ROADMAP.md`.

**Out (do not do):**
- Any code. A public comparison: 2935 makes the one to publish.

## Implementation steps

1. Ten agents on the recording, then twenty on the games and the streams.
2. The report, [`docs/research/first-hour.md`](../../docs/research/first-hour.md).
3. The tickets, the roadmap and the decisions.

## Acceptance criteria

- [x] The report gives the times with their sources and their limits.
- [x] Each ticket names the moment or the trial it answers.
- [x] The roadmap has both releases in the order Nick agreed.

## Tests required

- None (research): the ticket lint and the link check read the files.

## Completion notes

First play took 7 min 02 s in bare three.js, 11 min 47 s with Shuyi 0.1.1, and
8 min 38 s with 0.1.1 and a stand-in for the planned arena start (3628). One run
each, on different machines, so 2935 measures it properly. Nobody has played or
listened to those three games.

Book: none, research only.
Skills: none, research only.
Follow-ups: 3628, 4347, 4658, 4752, 4906, 4907, 4908, 4909, 4910, 4911, 4912, 4913, 4914, 4915, 4916, 4917, 4918, 4919, 4920, 4921, 4922, 4923, 4924.
