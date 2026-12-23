---
id: "4285"
title: "`cargo xtask golden --bless` names every file it rewrote, and can bless one crate"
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

# 4285 — `golden --bless` names every file it rewrote

## Context

From the audit of 2026-12-22, read from the code, not run.

`cargo xtask golden --bless` (ticket 2116, done;
`crates/xtask/src/golden.rs`) runs every test with `golden` in its name with
`SHUYI_BLESS=1`. It learns what changed only from the tables that failed
tests print (`tables`, `:46`). Two of those tests write their file
themselves and print no table:

- `the_engine_templates_plans_are_golden`
  (`crates/cli/src/template/tests.rs:1508`) writes
  `src/template/plans.golden`, then passes;
- `the_golden_session_plays_with_no_difference`
  (`examples/hello-grid/tests/golden.rs:54`) goes through `assert_session`
  (`crates/platform/src/harness/kept.rs:24`), which with `SHUYI_BLESS=1`
  writes `stage.session.ron` again and doesn't compare it.

So the tool says something false, or nothing:

- a template's edit moves `plans.golden`: the file is rewritten, no table is
  found, and it prints `every golden table matches: nothing to bless.`
  (`:116-129`), with no second run;
- an agent blesses one asset's table while its change also altered how
  Hello, Grid plays: the session is recorded again, and the printed `git
  diff --stat` is limited to the tables (`:147-151`), so the changed play is
  never mentioned.

The file still shows in `git status` and in the PR's diff. What is missing
is a word from the tool that did it, at the moment the agent decides whether
the change was meant. `reference/determinism.md` says to find what moved a
value you didn't mean to move, and nothing here says one moved.

It is also slow for one crate. `--workspace` builds the test binaries of
every crate, the examples and xtask, and both runs do. Golden tests are in 8
crates and 3 examples (counted by name). The time wasn't measured.

**Either order with 2035:** if 2035 is done, `--breaks` and `-p` are refused
together, and its reader of `usage.txt`'s `golden` entry stays; if not, 2035
adds `--breaks` beside `-p` the same way.

## Nick input

None.

## Scope

**In:**
- **What changed is read from the tree.** Before the first run and after it,
  take every changed or untracked file (`git status --porcelain=v1 -z -uall`)
  with a hash of its bytes. A file that is new in the second list, gone from
  it, or whose bytes differ was rewritten by the run. Files already changed
  before are handled by their hash.
- Each is printed as `wrote <path>` beside the tables, joins the `git diff
  --stat`, and makes the second run happen. `nothing to bless` is printed
  only when no table was found and no file changed.
- A rewritten `*.session.ron` gets a line of its own: `<path>: a recorded
  play changed: what the game does moved, not only a value. Play it with
  cargo shuyi replay before you keep it.`
- **`--bless [-p <crate>]…`** passes the crates to both runs in place of
  `--workspace`.
- `usage.txt`, `main.rs`'s command list, the module doc and
  `reference/determinism.md`.

**Out (do not do):**
- A `Breaking:` line for a moved value: 2035.
- What `plans.golden` holds: 4254.
- The tests that bless themselves and have no `golden` in their names
  (identity, reveal, text-font): this command doesn't run them.
- Changing `assert_session`: games use it with `SHUYI_BLESS=1 cargo test
  golden`, and it writes one file they named.

## Implementation steps

1. A test with the fake `Runner`, seen failing: the first run passes, prints
   no table, and changes a file of the scratch root. The outcome must name
   the file and run the tests again.
2. `golden.rs`: `fn changed(root, runner) -> Result<BTreeMap<String, u64>,
   String>`, called before and after; `bless` over both lists. The fake
   answers `git status` from a list, and `git diff` as today.
3. `-p`: `TEST_ARGS` becomes a function of the crates, with its test.
4. The session's line. Check the replay command's exact words with `cargo
   shuyi replay --help`.
5. The usage, the docs.
6. By hand: edit a template file, run `--bless -p shuyi-cli`, and write the
   output and both times (with `-p` and without, warm) in the notes.

## Acceptance criteria

- [ ] A run that passes, prints no table and changes a file reports the file
      and runs the tests again (the test of step 1: the guard).
- [ ] A file already changed before the run and left alone isn't reported;
      one changed before and rewritten is.
- [ ] A rewritten `*.session.ron` gets its line.
- [ ] `nothing to bless` appears only when nothing changed.
- [ ] `-p shuyi-assets -p shuyi-cli` reaches both cargo runs, and
      `--workspace` doesn't.
- [ ] The notes give the time of a bless with `-p` and without.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`golden/tests.rs`): the cases above with the fake runner and a
  scratch root; the three existing tests, their commands updated.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*
