---
id: "3591"
title: "shuyi setup --yes runs a game's scripts/setup-linux.sh only when it is the engine's own, else the distribution's package manager"
type: infra
milestone: MVP
tier: 1
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["3582"]
nick_input: none
completed: 2026-12-20
---

# 3591 — `shuyi setup --yes` runs only the engine's own Linux script

## Context

3582 made `shuyi setup --yes` run each command `doctor` names. On Linux,
when a system library row is missing, that command is the working
folder's `scripts/setup-linux.sh` whenever the file is there
(`linux::install_all` in `crates/cli/src/contract/doctor/linux.rs`),
else one `apt-get`/`dnf`/`pacman` line. The script installs packages
through `sudo`, so `setup --yes` hands whatever that file holds the
caller's password prompt, or root when setup runs as root. Before
3582, `doctor` only suggested the script for a person to run.

CodeRabbit raised this three times on 3582's PR (#770). There, the
script was left as the ticket designed it, since building a game
already runs that game's own code (`build.rs`, its tests). But `setup`
is the step an agent runs first, in a folder it may not have read, and
the one that asks for `sudo`. A cheap check closes it: `shuyi new`
writes the engine's own script into every game, byte for byte (the test
`every_setup_script_is_the_engines_and_installs_doctors_table`,
`crates/cli/src/contract/new/tests.rs`), and the `shuyi` binary embeds
the template (`BUILT_IN` in `crates/cli/src/template.rs`, holding
`templates/shuyi-default/base/scripts/setup-linux.sh`). So `setup` can
run the script only when it is that file, and otherwise use the
distribution's package manager, which installs the same rows.

## Nick input

None.

## Scope

**In:**
- `linux::install_all` picks `bash scripts/setup-linux.sh` only when the
  working folder's file equals the embedded template's
  `base/scripts/setup-linux.sh`, its line endings made `\n` on both
  sides first (a Windows checkout's CRLF is the same script). Any other
  file, or one that can't be read, gets the package manager's line, as a
  folder without the script does.
- **Setup runs the bytes it compared, never the file again.** When the
  step's command is that script line, `setup --yes` runs the embedded
  template's script (LF) as `bash -c <the script> scripts/setup-linux.sh`
  in the working folder, not `bash scripts/setup-linux.sh`: the script
  goes to its own folder's parent through `$0` (`cd "$(dirname "$0")/.."`),
  so `$0` is the path it would have had. So a file changed between the check and
  the run never runs, and a CRLF copy, which bash would stop on at its
  first `then\r`, runs as the engine's LF script. The `install` field and
  `shuyi setup`'s listing keep `bash scripts/setup-linux.sh`, the line a
  person runs, and the listing adds that setup runs its own copy.
- `shuyi setup` (without `--yes`) says, when it passes over a script
  that differs, that it did and why, in one line under the step: the
  file isn't the engine's, so setup installs the same packages with the
  package manager, and a person may run the script by hand.
- `doctor`'s help text (`SCRIPT_HINT`) is unchanged: it is for a
  person, who reads the script before running it.
- `docs/contract.md`'s `doctor` section and the quick start's *Install
  Rust* say that setup runs only the engine's copy of the script.
- **No partial upgrade through pacman** (from the retro of PRs
  #720–#830, 2026-12-04, reviewing #770). The MSYS2 steps run `pacman
  -Sy --noconfirm --needed <packages>`
  (`crates/cli/src/contract/doctor/install.rs:101` and `:105`): that
  refreshes the package lists and installs against them without
  upgrading what is installed, a partial upgrade that Arch's and MSYS2's
  pacman don't support. The engine's own script already does it right
  (`scripts/setup-linux.sh:67`, `pacman -Syu --needed --noconfirm`).
  The Linux package-manager line this ticket makes setup run more often
  has the opposite gap: `pacman -S --needed --noconfirm` with no
  refresh at all (`crates/cli/src/contract/doctor/linux.rs:177`). Both
  become `pacman -Syu --needed --noconfirm <packages>`. On MSYS2 a
  `-Syu` that updated its core runtime may need a second run, as MSYS2's
  own update steps say, so the MSYS2 step runs `-Syu --noconfirm`
  twice and then installs; the work checks this on a fresh MSYS2 install
  and writes down what it found. The tests that pin the command
  (`install.rs:191`, `linux.rs`'s Arch rows) follow, and a test fails
  any command `install` or `linux` gives that holds `-Sy ` without `u`
  or a pacman `-S` with no `y`.
- Hashes or signatures of scripts from other engine versions: a game
  made by an older `shuyi` whose script differs gets the package
  manager's line, which installs the same rows.
- Any change to `scripts/setup-linux.sh` itself, to the dev containers,
  or to the Windows and macOS steps beyond the pacman flags above.
- A prompt that asks before running the script: `--yes` stays one
  answer for every step.

**Estimated size:** about 460 lines (code 130, tests 240, docs 90).

## Implementation steps

1. In `crates/cli/src/template.rs`, a `pub(crate)` function that
   returns the embedded built-in template's file at a path under
   `base/` (from `BUILT_IN`), or `None`.
2. In `linux::install_all`, read the working folder's
   `scripts/setup-linux.sh` through the `Probe` (`probe.read`), compare
   it, `\r\n` made `\n`, with the template's, and return the script's
   line only when they are equal. Keep the package manager's line
   otherwise, with `sudo` unless root, as now.
3. `install::fill` and `setup::listed`: carry whether a script was
   passed over (a field of `DoctorOutput` that isn't serialized, or a
   second return of `install_all`), and print the one line under the
   Linux step.
4. In `crates/cli/src/contract/doctor/setup.rs`, `Machine` gains a
   method that runs a script's bytes (`run_script(&mut self, script:
   &[u8]) -> bool`): `Here` spawns `bash -c <script>
   scripts/setup-linux.sh` (the script as one argument, `$0` its path)
   with the same `PATH` as `run`. `run_steps` calls it
   with the embedded template's script when a step's command is
   `linux::install_all`'s script line, and `run` for every other step.
5. The docs the **In** bullet on `docs/contract.md` names.
6. The pacman flags: `install.rs`'s two MSYS2 commands and `linux.rs`'s
   Arch line, as the **In** bullet on partial upgrades says, with the
   test that fails a `-Sy` without `u` or an `-S` without `y`.

## Acceptance criteria

- [x] With the engine's script in the working folder (LF or CRLF), a
      missing Linux row's `install` is `bash scripts/setup-linux.sh`.
- [x] With a changed script (one byte added), the `install` is the
      distribution's package manager line, and `shuyi setup` says it
      passed over the script.
- [x] With an absent or unreadable script, the package manager's line,
      as now.
- [x] `setup --yes` on a matching script runs the embedded template's
      bytes through `run_script`, never `bash scripts/setup-linux.sh`
      through `run`: on a fake machine whose folder's script is replaced
      after the checks, the bytes run are still the engine's, and a CRLF
      copy runs LF bytes.
- [x] `docs/contract.md` and the quick start say setup runs only the
      engine's copy.
- [x] Every pacman command `setup --yes` may run (MSYS2's two, the Arch
      line of `linux.rs:177`) runs `-Syu --needed --noconfirm`, and a
      test fails a `-Sy` without `u` or an `-S` without `y` in any of
      them. `doctor`'s help text for a person (`linux.rs:136`) may stay
      `-S --needed`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`doctor/linux.rs`, on the `Fake` probe): the engine's script,
  its CRLF copy, a changed copy, an absent and an unreadable one, each
  with the command `install_all` gives.
- Unit (`doctor/setup.rs`): `listed` on a machine with a changed script
  says it passed over it, and the step's command is the package
  manager's.
- The existing `a_games_linux_script_installs_every_missing_row_once`
  gives the fake machine the engine's script's text, not an empty file,
  and checks that its step ran through `run_script` with the template's
  bytes.
- Unit (`doctor/setup.rs`): the folder's script swapped for other bytes
  after the first checks; the bytes `run_script` got are the template's.

## Open questions

- Q1 [technical] Where does `listed` learn that a script was passed
  over? | default: a `passed_over` argument of `setup::listed`, computed
  in `setup::main` with `linux::script_is_engines`, leaving the public,
  serialized `DoctorOutput` as it is | settled by agent: Completion notes
- Q2 [fact] Does the `lld` step, which 3980 added after this ticket was
  written, run the same `-Sy`? | default: yes, same class, it changes too
  | settled by doc: crates/cli/src/contract/doctor/install.rs:118
- Q3 [fact] Does a fresh MSYS2's first `-Syu` stop after updating its
  own core? | default: it may, so run `-Syu` twice before the install |
  settled by doc: MSYS2's Updating MSYS2 page (msys2.org/docs/updating)
- Q4 [technical] Do the CI workflows' `pacman -Sy` (the engine's and the
  template's `export.yml`) change here? | default: no, this ticket is
  `setup`'s commands | settled by agent: ticket 4242

## Completion notes

What was done:
- `template::built_in_base_file` returns the embedded template's file
  under `base/`. `linux::engine_script` gives its
  `scripts/setup-linux.sh` with `\n` endings, and
  `linux::script_is_engines` compares the working folder's file (its
  `\r\n` made `\n`) with it: `None` absent, `Some(false)` different or
  unreadable. `install_all` gives `bash scripts/setup-linux.sh` only on
  `Some(true)`, else the package manager's line.
- `Machine::run_script(&[u8])`: `Here` runs `bash -c <script>
  scripts/setup-linux.sh` with the same `PATH` as `run` (checked in Git
  Bash that `$0` and the script's `cd "$(dirname "$0")/.."` land in the
  working folder). `run_steps` runs the embedded LF script for the
  script's line, and `run` for every other step.
- `shuyi setup`'s listing adds, under the script's step, that `--yes`
  runs setup's own copy, and under the Linux step, when the folder's
  script isn't the engine's, that it was passed over, why, and that a
  person may run it by hand. `SCRIPT_HINT` is unchanged.
- pacman: the Arch line is `pacman -Syu --needed --noconfirm`; each
  MSYS2 step (gcc, `lld`, binutils) runs `-Syu --noconfirm` twice, then
  `-Syu --needed --noconfirm <packages>`.
- Docs: `docs/contract.md`'s `doctor` section, the quick start's
  *Install Rust*.

Deviations:
- The `lld` step (3980, after this ticket was written) changed with the
  two MSYS2 steps the ticket names: same class (`AGENTS.md` rule 14).
- The fresh MSYS2 install check was not run: Nick's machine has MSYS2 in
  use, and no clean Windows machine was at hand. The two `-Syu` runs
  follow MSYS2's own update page. No CI job runs setup's MSYS2 step, so
  a fresh-install failure would first show to a person running `shuyi
  setup --yes` on a new Windows machine.
- The other sessions were told of the files after the first edits, not
  before (the build was stalled by a full paging file, and the step was
  missed until then).

Guard: `no_pacman_command_is_a_partial_upgrade`
(`crates/cli/src/contract/doctor/install.rs`) collects every command
`install::command` gives, for every check and OS, and the Arch
`install_all` line as root and not, and fails a pacman `-S` run without
`y` and `u`; `a_script_swapped_after_the_checks_never_runs_and_a_crlf_copy_runs_lf`
and `only_the_engines_script_is_the_install_else_the_package_manager`
hold the script's side.

Follow-ups: 4242

No break.

Behaviour: shuyi-cli: `doctor`'s `install` for the Linux rows is `bash scripts/setup-linux.sh` only when the working folder's script is the engine's (CRLF allowed); a changed or unreadable one gets the package manager's line, and `shuyi setup` says it passed over the script.
Behaviour: shuyi-cli: `shuyi setup --yes` runs the engine's embedded copy of `scripts/setup-linux.sh` (`bash -c <script> scripts/setup-linux.sh`), never the working folder's file.
Behaviour: shuyi-cli: every pacman `install` is `-Syu`: Arch's `pacman -Syu --needed --noconfirm <packages>`; MSYS2's gcc, `lld` and binutils steps run `pacman.exe -Syu --noconfirm` twice, then `-Syu --needed --noconfirm <packages>`.

Game: nothing to adopt, the game has no `scripts/setup-linux.sh` and runs no `shuyi setup` in its code or CI (`gh search code --repo ibasho-corp/visions-of-shuyi setup-linux`, `pacman`: only help text for a person, `pacman -S`).

Book: the quick start's *Install Rust* says setup runs only the engine's copy.

Templates: none, `template.rs` gains only a crate-private reader of the embedded template's files; the format and the composer are unchanged.

Skills: none, no schema, template, format or problem code changed (the template's script is read, not changed).

Coordinated: told 4236, 3529, 3761, 2288, 2843, 3512 and 3289.
Coordinated: 3761 (both edit docs/contract.md: 3591 the `doctor` section, 3761 "The MCP server"; no shared lines, whichever lands second merges main as is)
