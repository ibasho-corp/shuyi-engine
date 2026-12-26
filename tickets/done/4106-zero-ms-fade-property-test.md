---
id: "4106"
title: "The transition property test knows a fade of 0 ms is a cut"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 4106 — The transition property test knows a fade of 0 ms is a cut

## Context

2339 added screen transitions and the property
`a_composite_shows_one_frame_whole_at_every_progress`
(`crates/ui/src/frame/transition/tests.rs`). It draws `ms in 0u16..2000`
and asserts that progress 0 shows the old frame. But a look of 0 ms is a
cut (`TransitionLook::is_cut`, `ms() == 0`), and `compose` returns at
once for a cut: the new frame shows at every progress. So the property
fails whenever it draws `ms = 0` with two frames that differ, about one
run in ten (256 cases, `ms` one value in 2000).

It failed on PR #996's CI (run 49652836904, `test (ubuntu-latest)`),
which changed nothing in `crates/ui`. The minimal input: `from` all
`'a'` with no items; `to` all `'a'` with one `Under` overlay at
`(0, 0, 1, 1)`; `ms = 0`, `permille = 0`. `prop_assert_eq!(shown(&composed(look,
&from, &to, 0)), shown(&from))` fails.

The code is right (a 0 ms look is a cut by design, `progress` says so);
the test is wrong.

## Nick input

None.

## Scope

**In:**
- The property asserts what a cut shows when `ms` is 0 (the new frame
  at every progress), and what a fade shows otherwise, as now.
- The failing input as a fixed case beside it.

**Out (do not do):**
- Changing `compose`, `progress` or what a 0 ms look is.

## Implementation steps

1. In the property, when `look.is_cut()`, assert `shown(&out) ==
   shown(&to)` at every progress; else the current assertions.
2. A unit test: a fade of 0 ms between two frames that differ shows the
   new frame at progress 0 and 1000.

## Acceptance criteria

- [x] The property holds for `ms = 0`.
- [ ] ~~The failing input above is a fixed test~~ (not done: dropped, the
      property covers `ms = 0`, and a unit test holds that a fade of 0 ms is
      a cut).
- [x] `gates --fast` and `shuyi-ui`'s clippy and tests pass (in #993).

## Tests required

- The property, and the fixed case.

## Completion notes

Done by 4105's PR (#993, 2026-12-15), before this ticket was picked up;
closed by the audit of 2026-12-21, which changed no code. The property now
starts from the new frame when `look.is_cut()`, with a comment on `ms = 0`.

Guard: `a_composite_shows_one_frame_whole_at_every_progress`
(`crates/ui/src/frame/transition/tests.rs`) draws `ms` from 0 and takes a
cut's first frame from `look.is_cut()`, and
`a_look_has_a_name_a_length_and_a_colour` holds `fade(0, …)` to be a cut.

Book: none, a test only.

Skills: none, no schema, template, format or problem code changed.

Follow-ups: none
