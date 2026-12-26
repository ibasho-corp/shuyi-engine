---
id: "4511"
title: "The README's and llms.txt's install lines work in one terminal on a bare machine, and CI runs those lines through to a game that runs"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["README.md", "site/llms-header.md", "crates/xtask/src/install_lines.rs", ".github/workflows/binaries.yml"]
---

# 4511 — The install lines work in one terminal

## Context

Found by the audit of 2026-12-22, by reading. The README's block
(`README.md:38-43`) is the install script, `shuyi setup --yes`, `shuyi
new moon-garden --template blank`, then `cd moon-garden && cargo run`. On a
machine with nothing installed it stops twice:

- `site/static/install.sh:152-157` puts `shuyi` in `~/.local/bin` when
  there is no `~/.cargo/bin`. Off the `PATH`, the next line is `shuyi:
  command not found`. The script prints the line that adds the folder, but
  the block goes on without it.
- `setup` puts cargo in `~/.cargo/bin` and ends with "Open a new terminal"
  (`crates/cli/src/contract/doctor/setup.rs:414`). In this one, `cargo
  run` isn't found.

A person can open a new terminal. A coding agent mostly can't: each of its
shell calls starts from its harness's environment. Neither `README.md` nor
`site/llms-header.md` names `PATH`. The Quick start and the
`shuyi-new-game` skill do, but an agent gets the skill only from `shuyi
new`. A machine that has `~/.cargo/bin` on its `PATH` already meets
neither stop.

**CI can't see it.** `binaries.yml` adds both folders to `GITHUB_PATH`
(`:277-284`), and its `setup` job runs `export PATH=…` by hand between the
steps (`:430`, `:445`). That job ends at `shuyi doctor`: nothing goes from
the published install line to a game that runs.

**The last time:** 3562 (done) and 3582 (done) each tested their own
script, with the `PATH` set for it. No test runs the page's lines in
order.

## Nick input

None.

## Scope

**In:**
- **One line in each block**, right after the install line. The folders
  need not exist yet when it runs. For `sh`:

  ```bash
  export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
  ```

  For PowerShell the same with `$env:Path`: `%USERPROFILE%\.cargo\bin`,
  `%LOCALAPPDATA%\shuyi\bin` and `C:\msys64\mingw64\bin`.
- `README.md`'s two blocks and its *For a coding agent* block, and
  `site/llms-header.md`'s, which `cargo xtask check-readme` holds equal to
  the README's. The agents' text adds a sentence: a shell that starts
  fresh for each command needs the line in front of each command.
- `crates/xtask/src/install_lines.rs`: the two lines are constants beside
  `SH` and `PS`, and `check-install` asks for them in each page of `DOCS`.
  The Quick start, *Before you start* and the skill keep their words on a
  new terminal, and give the line too.
- `setup`'s last words give the line for this terminal, then say that a
  new one has it.
- **CI runs the page.** A script, `scripts/install-readme-test.sh`, takes
  the first block out of `README.md` and runs it in one `bash` under `env
  -i`, with a new empty `HOME` and the system's `PATH` alone. It swaps
  three things, each a fixed text it must find or it fails: the install
  line runs the checkout's `install.sh` on this run's archives, `shuyi
  new` gets `--engine-path "$GITHUB_WORKSPACE"`, and `cargo run` becomes
  `cargo shuyi run --frames 30`. `binaries.yml`'s `setup` job runs it as a
  step after today's.

- **Either order with 4266** (a new game's window is behind a feature, and
  `cargo play` opens it): if 4266 is done, the line the script swaps is
  `cargo play`; if not, `cargo run`, and 4266 changes it.

**Out (do not do):**
- The sentence that there is no release yet (2887 does it).
- `shuyi` finding cargo when it isn't on the `PATH`. What `doctor` and
  `setup` say then is 4554's.
- What the install scripts say when GitHub can't be reached (4556 does
  it).
- The README's lines on macOS in CI: Apple's linker needs a click.

## Implementation steps

1. Write the script and run it on today's README. See it fail at the
   second line.
2. Add the constants and the check, then the lines to the five pages.
3. Change `setup.rs`' last words and their test.
4. Add the step to `binaries.yml`. `install_lines::workflow` checks the
   file's permissions and checkouts: keep them. Start the workflow by hand
   on the branch, since no PR runs it.

## Acceptance criteria

- [ ] `scripts/install-readme-test.sh` passes on a runner with no Rust and
      ends with the game's `run` answer, and fails on the README of today
      (said in the notes, with the line it stopped at).
- [ ] The script sets no `PATH` of its own beyond the system's.
- [ ] `cargo xtask check-install` fails a page of `DOCS` without its
      `PATH` line, and `cargo xtask check-readme` passes.
- [ ] `setup --yes` ends with a line that makes `cargo` work in the same
      terminal, on each system.
- [ ] The PowerShell block's line is run once by hand in a fresh Windows
      session, or by the `install` job's Windows leg, and the notes say
      which.
- [ ] The completion notes have a `Guard:` line naming the script's step.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`install_lines.rs`): a page without the line, a page with it.
- Integration: the `setup` job's new step.

## Completion notes

*(Filled in by the session that completes the ticket.)*
