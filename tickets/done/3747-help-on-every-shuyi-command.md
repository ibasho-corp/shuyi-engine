---
id: "3747"
title: "A new agent's first hour has none of the small failures the first smoke test hit"
type: bug
milestone: MVP
tier: 1
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-22
---

# 3747 — A new agent's first hour has none of the small failures

## Context

The first release smoke test (3459, its log `evals/smoke/91fefa9b.md`)
gave a fresh agent the website and the tools, and nothing else. It found
small failures that every newcomer meets. Four of them are this ticket,
merged on 2026-12-21 from 3744, 3748 and 3750, so that they land in one
PR. They join the first release's list as follow-ups of 3459
(`D-2026-12-14.3`). 3745, 3746 and 3749 are other work.

**1. `--help` is refused** (miss 4). The fresh agent's first look at a command was `shuyi new --help`, and it
got `new: error[SH0001]: unknown option: --help`, with the usage below it
and exit 2. It read the usage and went on, but a failed call is the
answer every agent and person tries first, and the exit code says it was
wrong.

Some commands take `--help` already, each its own way:
`crates/cli/src/lib.rs` (`frame-png`, line ~977), `preview.rs`,
`repos.rs` and `reveal.rs` (with `-h`). `new` and most others don't.

For `new` it is worse than a refusal. Its parser
(`crates/cli/src/contract/new.rs`, about line 770) refuses only an unknown
argument that starts with `--`. Anything else is a folder's name, so
`shuyi new -h` makes a whole game in a folder called `-h` and exits 0
(read in the code, not run).

**2. `shuyi doctor` says an old Rust is fine** (miss 1). Outside a game,
cargo used the machine's default `stable`, older than the engine's
`rust-version`, and refused to build `shuyi-cli`. Then `shuyi doctor`
said `ok rust: rustc 1.98.1`. The minimum is lower now (1.98, ADR-0238),
but the check still never reads it.

**3. Git Bash rewrites a JSON Pointer** (miss 5). On Windows the agent ran
`cargo shuyi scene … --path /won`, and Git Bash turned `/won` into
`C:/Program Files/Git/won` before cargo saw it:

```text
scene: error[SH0005]: `C:/Program Files/Git/won` is no JSON Pointer: one is empty, or starts with `/` (`/hero/x`)
```

Nothing in the message says that the shell changed it.

**4. The last gate fails on a game that isn't in git** (miss 8). `shuyi
new --no-input --no-github` makes no repository. The new game's
`AGENTS.md` ends its gates with `cargo shuyi trim-targets`, which stops
with SH1010 and exit 3. With no repository there are no other worktrees,
so there is nothing to trim, and nothing went wrong.

## Nick input

`None.`

## Scope

**In:**
- **Help.** One place, before a command's own parser runs, answers `--help` and
  `-h` (as the only argument, or anywhere among them, as the existing
  ones do) by printing the command's usage, the text its SH0001 already
  carries, and exiting 0. The commands that handle it now keep their own
  text, or move to the one place.
- The same through the game's `cargo shuyi <command> --help`.
- A test over **every** command (the class, rule 14): the contract's
  operations (`Op::ALL`, `scene` among them) and the other commands
  (`COMMANDS`, which leaves the operations out), each answering `--help`
  and `-h` with exit 0 and non-empty usage, and writing nothing.
- **`shuyi new` refuses a folder that starts with `-`** with SH0001.
  `./-x` still works.
- **Rust.** `shuyi doctor`'s `rust` check
  (`crates/cli/src/contract/doctor.rs`) compares the default `rustc`
  (outside a game) or the game's toolchain (inside one) with the
  `rust-version` of the `shuyi` it was built from
  (`env!("CARGO_PKG_RUST_VERSION")`). An older one fails, with a help line
  that names `rustup update stable` or the game's pinned toolchain. `shuyi
  setup` then updates it, as it installs a missing piece.
  - Quick start's *Build the tools from source*
    (`site/content/learn/book/quick-start.md`) names the Rust the build
    needs (kept equal to the root's `rust-version` by a check) and says to
    run `rustup update stable` first. Chapter 1 holds 1,791 words against
    its cap of 1,800 (`tools/book-budget.ron`), so trim as many words as
    the sentence adds.
  - **Either order with 4217:** if 4217 is done, a game's `rust-version`
    is the engine's minimum, not its pin: inside a game, compare the
    toolchain with that, and write the test's fakes with it; if not,
    nothing to do (4217 makes the fakes follow the new value).
- **Pointers.** One function parses every pointer argument
  (`at_pointer`'s callers in `crates/cli/src/contract/session.rs` and
  every other reader: grep them). On Windows under Git Bash (`MSYSTEM` is
  set), an argument that starts with Git's own folder (from `EXEPATH`) is
  read back as `/<rest>`, and the answer's `limits` says so. If that
  proves unsafe, SH0005 names Git Bash and the fix
  (`MSYS_NO_PATHCONV=1`) instead. `crates/cli/errors/SH0005.md` says which.
- **`trim-targets`** (`crates/cli/src/worktrees/command.rs`) in a folder
  outside git says there is nothing to trim and exits 0, with a `limits`
  line saying that git wasn't found. `worktrees` and `repos` keep SH1010.

**Out (do not do):**
- Rewriting the usage texts.
- MCP: its tools have schemas.
- What a game's agent asks first (3745), the rules crate of a `blank` game
  (3746) and the crash of a second session (3749).
- The engine's `rust-version` and pin (3511), the pointer syntax, and
  `shuyi new` running `git init`.

**Estimated size:** about 450 lines (code about 190, tests about 200, docs about 60).

## Implementation steps

1. Find where a command's usage is known (`SH0001`'s help line), and
   answer `--help`/`-h` there.
2. The test over `Op::ALL` and `COMMANDS`, then `new`'s folder check.
3. The Rust comparison, with a fake beside the existing ones
   (`Fake::rust`), `setup`'s fix, and the Quick start's sentence.
4. The pointer parser, then `trim-targets` outside git.

## Acceptance criteria

- [x] `shuyi new --help` and `shuyi new -h` print the usage, exit 0 and
      write nothing.
- [x] A test fails any command that doesn't answer both.
- [x] `shuyi new -x` fails with SH0001 and makes no folder. `./-x` works.
- [x] `shuyi doctor` fails `rust` when the `rustc` it reads is older than
      the CLI's `rust-version`, and names the command that fixes it.
      Inside a game it reads the game's toolchain.
- [x] Quick start's build from source says to update Rust first.
- [x] `--path "C:/Program Files/Git/won"` under Git Bash reads `/won` and
      says so, or fails with SH0005 naming Git Bash and the fix. A test
      lists every pointer argument.
- [x] `cargo shuyi trim-targets` in a game outside git exits 0 and says
      why it trimmed nothing.
- [x] The completion notes have a `Guard:` line for each of the four.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit/integration: every command in `Op::ALL` and in `COMMANDS` with
  `--help` and `-h`.
- Unit: the `rust` check with a fake older, equal and newer `rustc`. The
  pointer parser with and without Git Bash's environment.
- Integration: `new` with `-x` and `./-x`. `trim-targets` outside git, and
  inside git unchanged.

## Completion notes

The four failures are fixed.

- **Help** is answered in one place, `crates/cli/src/help.rs`, before any
  command's parser: the text each command's `SH0001` carries
  (`contract::cli::usage_of` for the operations), exit 0. A command whose
  help lists the game's own options runs the game's tool program for them,
  as `frame-png --help` did. `bench --out --help` still names a folder.
  `shuyi new` refuses a folder that starts with `-`.
- **Rust:** `doctor` fails `rust` when the `rustc` it reads is older than
  `CARGO_PKG_RUST_VERSION`; `setup` runs `rustup update stable` or installs
  the game's pin, and offers no command for a pin that is itself too old.
  `check-toolchain` rule 7 holds the Quick start to the root's
  `rust-version`. 4217 isn't done, and its clause now says what holds.
- **Pointers:** `contract/pointer.rs` reads `--path` back under Git Bash and
  says so in `limits`. It refuses, naming Git Bash and
  `MSYS_NO_PATHCONV=1`, what it can't tell: Git's `usr/bin` (Git Bash keeps
  `/bin` there) and a path outside Git's folder (`/tmp`, `/c/x`). Checked
  by hand in Git Bash on `examples/hello-grid`.
- **`trim-targets`** in a game in no repository passes, with `limits`. A
  repository that ignores the game, `seed-target` and `repos` keep `SH1010`.

Docs: `docs/contract.md`, `SH0005.md`, the Quick start (other words trimmed
to keep its cap) and the `shuyi-worktrees` skill.

Follow-ups: none
Guard: help: `every_command_answers_help_and_h_with_its_usage_and_writes_nothing` runs every operation and every entry of `COMMANDS`; `new_dash_h_makes_no_folder_and_a_folder_that_starts_with_a_dash_is_refused`
Guard: Rust: `a_rustc_older_than_the_rust_version_fails_and_names_the_update`, and `cargo xtask check-toolchain` rule 7
Guard: pointers: `every_pointer_argument_is_listed` fails a usage with a `<pointer>` that isn't listed; `a_path_git_bash_rewrote_is_read_back_and_the_answer_says_so`
Guard: trim-targets: `trim_targets_outside_git_passes_and_inside_it_is_as_before`
Behaviour: shuyi-cli: every command answers `--help` and `-h` with its usage and exit 0, where most answered `SH0001`
Behaviour: shuyi-cli: `shuyi new` refuses a folder that starts with `-` (`SH0001`); `./-x` names it
Behaviour: shuyi-cli: `doctor`'s `rust` check fails on a `rustc` older than the engine's `rust-version`, and `setup` updates it
Behaviour: shuyi-cli: under Git Bash, `scene --path` reads a rewritten pointer back and says so in `limits`, or fails with `SH0005` naming Git Bash
Behaviour: shuyi-cli: `trim-targets` in a game in no git repository exits 0, where it answered `SH1010`
Book: the Quick start says the build from source needs an updated Rust; no other chapter says what changed
Coordinated: told 3079, 3240, 4077 and 4250 before the first edit; this merged `main` after 3079, 3240 and 4250 landed, and lands after 4248 and 4077 (`docs/contract.md` shared with 4077 on separate lines)
