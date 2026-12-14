---
id: "3952"
title: "A third-party apt source that fails, such as the runner image's packages.microsoft.com, no longer stops Linux setup or any CI step that installs packages"
type: bug
milestone: MVP
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
---

# 3952 — A failing third-party apt source no longer stops Linux setup

## Context

GitHub's `ubuntu-latest` runners are now Ubuntu 26.04 (image
`ubuntu-26.04`, version 20261129.15.1). The image carries a third-party
apt source, `https://packages.microsoft.com/ubuntu/26.04/prod`, that the
engine never installs anything from. That source answers `403 Forbidden`
and apt calls it "no longer signed". `apt-get update` then exits 100, even
though it refreshed every Ubuntu source:

```text
Err:6 https://packages.microsoft.com/ubuntu/26.04/prod resolute InRelease
  403  Forbidden [IP: 13.107.213.40 443]
E: Failed to fetch https://packages.microsoft.com/ubuntu/26.04/prod/dists/resolute/InRelease  403  Forbidden [IP: 13.107.213.40 443]
E: The repository 'https://packages.microsoft.com/ubuntu/26.04/prod resolute InRelease' is no longer signed.
```

`scripts/setup-linux.sh`'s apt branch (`add`) runs `apt-get update &&
apt-get install …` and treats the update's failure as its own. So it
fails all three of its tries and the job dies before it builds anything.
Seen:

- PR #912 (ticket 2419), job `coverage`, run 49145139646, job
  151190135040, 2026-12-13. The PR's own code was not involved.
- Before that, ticket 3925's run (`tickets/done/3925-test-job-on-nextest.md`,
  its *Deviations*). There the Linux setup failed on the same 403, the
  tests step was skipped, and the doctests ran and failed to link without
  `libudev`. 3925 fixed the doctest step's condition and left the setup
  as it was.

This is not the problem 2094 fixed. Ticket 2094
(`tickets/done/2094-setup-linux-retries-a-failed-package-fetch.md`) added
the three tries for a race in apt's cache at a new Codespace's first
boot, which a later try gets past. A source that always refuses fails
every try, ten seconds apart, so the tries only make the failure slower.
2094's fix stays: it covers its race.

**The class** is every `apt-get update` the engine runs, or ships to
games, on a machine whose apt sources it doesn't own. A runner image or
a developer's machine may carry any number of third-party sources, and
any of them may break on a day the engine can't choose. Today that is:

- `scripts/setup-linux.sh` and its byte-for-byte copy
  `templates/shuyi-default/base/scripts/setup-linux.sh`, which every game
  made by `shuyi new` gets (the test
  `every_setup_script_is_the_engines_and_installs_doctors_table` in
  `crates/cli/src/contract/new/tests.rs` keeps them equal). The engine's
  workflows run the script in 30 jobs:
  - `ci.yml`: `api`, `bench`, `checks`, `clippy`, `coverage`, `eval`,
    `exercises`, `mcp-client`, `modules`, `perspectives`, `render`,
    `skills`, `sound-give-up`, `templates` (two runs: the engine's
    script and the new game's), `test`, `tutorial`, `tutorial-tries`,
    `wasm`, `web-render`;
  - `compile-times.yml`, `export.yml`, `long-run.yml`, `pages.yml`;
  - `mutants.yml`: `adapters`, `baseline`, `pr`, `weekly`,
    `weekly-adapters`, `weekly-baseline`;
  - `sound-parity.yml`: `sound-parity`, `sound-linux-floor`.

  Every one of them on `ubuntu-latest` fails the same way while the
  Microsoft source refuses. `templates` runs in `container: ubuntu:24.04`
  and the Steam runtime jobs in the Steam runtime's container, which
  carry no such source, so today they pass.
- The workflow steps that run their own `apt-get update` for packages the
  script doesn't install (found with `grep -rn "apt-get update" .github
  templates`):
  - `.github/workflows/ci.yml`: line 416 in `render` (xvfb, Mesa), line
    622 in `wasm`'s packed web export (`binaryen`), lines 1605 and 1682
    in `bench` (valgrind; xvfb, `libasound2t64`, strace), line 1365 in
    the Steam runtime container (git, jq), and line 963 in `templates`,
    which runs `apt-get install` with no update of its own;
  - `.github/workflows/export.yml:96` and its template copy
    `templates/shuyi-default/base/.github/workflows/export.yml:96`
    (`binaryen`);
  - `.github/workflows/sound-parity.yml:57` (PulseAudio, vorbis-tools);
  - `.github/workflows/playtest.yml:209`, the reusable workflow's
    `system-packages` (`sudo apt-get update && sudo apt-get install`);
  - `templates/shuyi-default/private-files/.github/actions/private-files/action.yml:96`
    (`openssh-client`).

  Each of the `ubuntu-latest` ones fails on the same 403 today, or would
  if the script before it didn't fail first.
- `shuyi setup --yes`'s fallback, for a folder with no
  `scripts/setup-linux.sh`: `linux::install_all` in
  `crates/cli/src/contract/doctor/linux.rs` (about line 172) gives
  `{sudo}apt-get update && {sudo}env DEBIAN_FRONTEND=noninteractive
  apt-get install -y --no-install-recommends …`, so a 403 skips the
  install and setup fails (found by CodeRabbit on this ticket's PR).
  The tests that pin that string are in
  `crates/cli/src/contract/doctor/setup.rs` (about lines 483 and 521).
- The shell scripts that run their own (`grep -rn "apt-get update"
  scripts tools`): `tools/export-check/identity.sh:57`
  (`desktop-file-utils`, through `sudo` on a runner) and
  `tools/export-check/recipient.sh:29` (`openssh-client`, as root in the
  Steam runtime's container, `apt-get update -qq && apt-get install …`).

## Nick input

None.

## Scope

**In:**
- **The rule, for the whole class:** a failed `apt-get update` is a
  warning, never the failure. apt still refreshes every source that
  answered, so the install that follows finds the distribution's
  packages. If a package the engine needs really can't be fetched,
  `apt-get install` fails, and that is the error the reader sees.
- `scripts/setup-linux.sh`, `add` in the apt branch: run `apt-get
  update`. When it fails, print on stderr
  `setup-linux: apt-get update failed for some source (above); installing from the lists it could refresh`,
  and go on to `apt-get install` in the same try. Only the install's
  failure counts against 2094's three tries, and each try runs the update
  again first. The `dnf` and `pacman` branches don't change.
- The template's copy gets the same bytes (the equality test above holds
  it).
- `linux::install_all`'s apt command becomes
  `{sudo}apt-get update || true; {sudo}env DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends …`:
  the install runs whatever the update did, and the command's status is
  the install's. `doctor`'s help text for a person (`linux.rs` about line
  134, `apt-get install -y …`) runs no update and doesn't change. The
  `dnf` and `pacman` lines don't change.
- **Every workflow step keeps its own update, in the tolerant form.**
  A step after the script can't count on the script's refresh: the
  script runs `apt-get update` only when one of its packages is missing
  (`install_missing` calls `add` only then), so on an image that has
  them all it refreshes nothing. That is `ci.yml`'s `render` (416),
  `wasm` (622), `bench` (1605 and 1682), and `sound-parity.yml`'s
  `sound-parity` (57), as well as the steps below.
- **Each workflow step writes the update as**
  `sudo apt-get update || echo "::warning::apt-get update failed for some source; installing from the lists it could refresh"`,
  then the install on its own line. This is `playtest.yml:209`, the
  private-files action (`$sudo apt-get update || …`), the Steam
  runtime container's step (`ci.yml:1365`, no `sudo`), and `export.yml:96`
  in the engine and in the template (its setup step has `if: runner.os
  == 'Linux'` and its Binaryen step `if: inputs.target == 'web'`, so
  keep the update and make it tolerant rather than reason about which
  hosts run both). In the two `tools/export-check/` scripts, the same
  form with `>&2` and no `::warning::`
  (`$as_root apt-get update -qq || echo "identity: apt-get update failed for some source; installing anyway" >&2`).
- **The guard** (AGENTS.md rule 14), three tests that fail when the class
  comes back:
  1. A workflow scan, beside the existing one in
     `crates/cli/src/contract/new/tests.rs` that fails a workflow
     installing the doctor table's packages by hand (it collects
     `.github/workflows/*.yml` and every made game's workflows). Extend
     it to the engine's `.github/actions/**`, the template's
     private-files action (read from
     `templates/shuyi-default/private-files/…` on disk: a plain game's
     plan has no such file), and every `*.sh` under `scripts/`, `tools/`
     and `templates/`. Keep this as its own test, so the existing
     "installs by hand" check doesn't start reading actions and scripts.
     It fails any line where `apt-get update`, after its own flags
     (`-qq`), isn't followed directly by `||`: so `apt-get update && apt-get
     install …` fails, and so does `apt-get update && apt-get install foo
     || echo failed`, whose `||` would also swallow a failed install. A
     line ending at the update fails too: the next line's install would
     never run under `set -e` or a step's default `bash -e`. The message names the file,
     the line, and the form to write.
  2. A test in `crates/cli/src/contract/doctor/linux.rs`: for an
     Ubuntu `os-release` with no script in the folder, `install_all`'s
     command has `apt-get update` followed directly by `|| true;`, and
     the install after it is not joined by `&&`, as root and through
     `sudo`. The pinned strings in `setup.rs`'s tests follow.
  3. A `#[cfg(unix)]` test that runs the engine's `scripts/setup-linux.sh`
     with `PATH` holding a scratch folder of fake commands first, `HOME`
     a scratch folder and `CI=1`. The fakes:
     `apt-get` (update exits 100 and prints the 403 lines above; install
     records its arguments and exits 0), `sudo` (runs its arguments),
     `dpkg-query` (says no package is installed), and `rustup`
     (`--version` says `rustup 1.28.2`, `toolchain list` and `target list
     --installed` print the pinned toolchain and `wasm32-unknown-unknown`,
     and any other call exits 0), and `sleep` (exits 0 at once, so the
     three failed tries don't wait 20 s). With `HOME` a scratch folder
     there is no `$HOME/.cargo/bin`, so the script's `PATH` export still
     finds the fake `rustup`; `as_root` runs `apt-get` directly as root
     and through the fake `sudo` otherwise, and both reach the fake.
     The script exits 0, `apt-get install` got the `APT` list, and stderr
     holds the warning. A second case, where install exits 100 three
     times, exits 1 with the "failed on try 3 of 3" message, so the tries
     still guard the install. It lives in `crates/cli/src/contract/new/tests.rs`
     beside the equality test, or a `tests/` file of the same crate.
- `docs/contract.md`'s `doctor` section gains one sentence:
  the script goes on when one apt source fails, and the install says
  what is really missing.

**Out (do not do):**
- Deleting, disabling or editing any apt source, the Microsoft list
  included, on CI or on a developer's machine. The script also runs on
  people's own machines, where that source may be one they use. A
  CI-only branch in the script would make CI test a path that no
  developer runs.
- Running `apt-get update` against the distribution's sources only
  (`-o Dir::Etc::SourceParts=…`). Which files are "the distribution's"
  differs across Ubuntu, Debian and derivatives, and the old
  `sources.list` and deb822 `.sources` layouts. Tolerating the update's
  failure covers them all.
- Pinning `runs-on` to `ubuntu-24.04` to dodge the image. That defers
  the problem to the next image and the next source.
- Retrying the update more, or waiting longer between tries.
- `dnf` and `pacman`: their failure modes aren't this one, and nothing
  has failed there.
- 3591's work (which script `shuyi setup --yes` runs). 3591 compares a
  game's script with the template's copy, so it holds whichever lands
  first: both copies change together here. 3591 also edits
  `install_all`, its script check and its pacman line; this ticket
  changes only its apt line, so the two meet only as a textual merge.

## Implementation steps

1. `scripts/setup-linux.sh`, `add` in the apt branch: split `as_root
   apt-get update && as_root env … apt-get install …` into an update
   whose failure prints the warning above, then the install, whose
   failure alone fails the try. Keep the comment on 2094's race, and add
   one line naming this ticket and the runner image's Microsoft source.
2. Copy the file over `templates/shuyi-default/base/scripts/setup-linux.sh`,
   and re-bless `crates/cli/src/template/plans.golden`: its three
   `scripts/setup-linux.sh` rows (lines 43, 94 and 136, hash
   `bc1bd62c158563b5` today) and the template's `export.yml` and
   private-files action rows move, and nothing else.
3. The workflow steps listed in *Scope*: each keeps its update, in the
   `|| echo "::warning::…"` form, with the install on its own line. Same
   in the template's `export.yml` and private-files action, and the
   `>&2` form in `tools/export-check/`.
4. `linux::install_all`'s apt command, as *Scope* says, and the pinned
   strings in `doctor/setup.rs`'s tests.
5. The three tests of the guard (*Scope*).
6. The one sentence of docs, in `docs/contract.md`'s `doctor` section
   (about line 1027, where it names the game's `scripts/setup-linux.sh`).
   The quick start (`site/content/learn/book/quick-start.md`) only tells
   the reader to run the script, so the book likely needs no change: say
   so on the `Book:` line.
7. The completion notes: a `Behaviour:` line for the template (a new
   game's `setup-linux.sh` goes on when one apt source fails), as 2094's
   did; no `Breaking:` line (no Rust API changes); a `Guard:` line naming
   the three tests.

## Acceptance criteria

- [x] `scripts/setup-linux.sh` and its template copy are equal, and an
      `apt-get update` that exits non-zero no longer fails them: the
      fake-`apt-get` test passes, and its install-fails case still exits
      1 after three tries.
- [x] No workflow, action or shell script in `.github/`, `scripts/`,
      `tools/` or `templates/` has an `apt-get update` not followed
      directly by `||`, and the scan test fails one that does, including
      `apt-get update && apt-get install foo || echo failed` (checked by
      adding such a line, seeing the test fail, and removing it).
- [x] Every workflow step that ran `apt-get update` still runs it, in
      the tolerant form, before its install.
- [x] `shuyi setup --yes`'s apt fallback (no script in the folder) runs
      the install after a failed update, and its exit status is the
      install's: the `linux.rs` test passes.
- [x] On this ticket's PR, every Linux job that runs `setup-linux.sh`
      gets past it. If `packages.microsoft.com` still refuses then, a job's
      log shows the warning and the job goes on; if it has recovered, the
      notes say so and the fake-`apt-get` test is what proves the path.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/cli`, `#[cfg(unix)]`): `setup-linux.sh` with fake
  commands, an update that fails and an install that passes (exit 0, the
  warning, the `APT` list installed), and an install that fails three
  times (exit 1, the message).
- Unit (`crates/cli/src/contract/new/tests.rs`): the workflow scan fails
  an `apt-get update` not followed directly by `||` (the `&& install ||
  echo` form included), across the engine's workflows, actions and shell
  scripts and every made game's.
- Unit (`crates/cli/src/contract/doctor/linux.rs`): `install_all`'s apt
  command, as root and through `sudo`.

## Completion notes

- `scripts/setup-linux.sh` (and the template's copy, byte for byte):
  `add` runs `apt-get update`, and on its failure prints
  `setup-linux: apt-get update failed for some source (above); installing from the lists it could refresh`
  and goes on to the install in the same try. Only the install's failure
  counts against 2094's three tries; each try runs the update again.
- `linux::install_all`'s apt command is now
  `{sudo}apt-get update || true; {sudo}env DEBIAN_FRONTEND=noninteractive apt-get install …`
  (it runs under `sh -c`, so its status is the install's); the two
  pinned strings in `doctor/setup.rs`'s tests follow.
- Every workflow step that ran its own update keeps it, in the
  `|| echo "::warning::…"` form, with the install on its own line:
  `ci.yml` (`render`, `wasm`, both `bench` steps, the Steam runtime's
  container), `export.yml` and its template copy, `sound-parity.yml`,
  `playtest.yml`'s `system-packages` (split from `&&`), and the
  template's private-files action. `tools/export-check/identity.sh` and
  `recipient.sh` use the `>&2` form (`recipient.sh` was `&&`-joined).
- Deviation (from CodeRabbit's review): Playwright's
  `install --with-deps`, in `ci.yml`'s `web-render` and `sound-parity.yml`,
  runs its own `apt-get update && apt-get install` (Playwright 1.65.2's
  `transformCommandsForRoot`), a member of the class the ticket missed.
  Both now run `tools/web-check/install-browser.sh <python> [browser]`:
  the tolerant update, the packages Playwright's `install-deps --dry-run`
  lists as missing, the browser, then a last dry run that fails the step
  if any is still missing. 3507, which planned `--with-deps` for Firefox
  and WebKit, now names the script.
- Deviation: the scan also reads extensionless shell scripts by their
  `#!` line (`scripts/git-hooks/*`), and fails `--with-deps` and an
  `install-deps` without `--dry-run`. A line added to
  `scripts/git-hooks/pre-push` made it fail; removed again.
- `ci.yml`'s `templates` job runs `apt-get install` with no update of
  its own in `ubuntu:24.04`; left as it was, as *Scope* says.
- `plans.golden` re-blessed: the three `scripts/setup-linux.sh` rows, the
  template's `export.yml` rows and the private-files action's row moved,
  and nothing else.
- Docs: `docs/contract.md`'s `doctor` section has the sentence.
- Checked by hand before the test ran on Linux: the script under Git
  Bash with the same fakes as the test gave exit 0, the warning and one
  install of the `APT` list; with the install failing, three tries and
  exit 1. Proving the scan: a line
  `sudo apt-get update && sudo apt-get install foo || echo failed`
  added to `scripts/setup-linux.sh` made
  `every_apt_update_lets_the_install_run_after_it_fails` fail naming the
  file and line; removed again.
- `packages.microsoft.com` had recovered by this PR's CI: run
  49174838642's `coverage` job, on image `ubuntu-26.04` 20261129.15.1,
  fetched its `InRelease` and lists with no error, so no job showed the
  warning. The fake-`apt-get` tests are what prove the failing path.
- The first attempt of that run failed `sound-parity` on one timing
  cell, `linux-in-house old-new:latency_ms` (median ratio 0.640 against
  its limit 0.64; calibrated 0.420 to 0.509), with no sound code
  changed and the same packages installed. Its re-run passed. No
  earlier sighting, so no `tools/flaky.ron` entry (one comes at the
  second).
- The game's own workflows (`ibasho-corp/visions-of-shuyi`: `ci.yml`,
  `mutants.yml`, `proptest-explore.yml`, `playtest.yml`,
  `private-land.yml`, `long-run.yml`, `release.yml`) run
  `apt-get update && apt-get install` by hand, the same class in the
  game's repository, which this PR can't edit. No ticket: a game ticket
  belongs to the game's repository; told to Nick in the PR to file
  there.
- Behaviour: templates: a new game's `scripts/setup-linux.sh`, its
  `export.yml`'s Binaryen step and its private-files action go on when
  one apt source fails `apt-get update`, with a warning.
- Behaviour: shuyi-cli: `shuyi setup --yes`'s apt command (no script in
  the folder) is `apt-get update || true; … apt-get install …`.
- Behaviour: the engine's reusable `playtest.yml`: its
  `system-packages` step installs after a failed update, with a warning.
- No break: no public Rust API changed.
- Book: none, the quick start only tells the reader to run the script,
  which now goes on by itself.
- Skills: none, no schema, format or problem code changed, and the skill
  pack says nothing of the script's apt steps.
- Guard: `every_apt_update_lets_the_install_run_after_it_fails` (with
  `an_apt_update_is_followed_by_or_alone`) scans every workflow, action
  and shell script under `.github/`, `scripts/`, `tools/` and
  `templates/` (git hooks included), and every made game's files, for an
  `apt-get update` not followed directly by `||` and for Playwright's
  `--with-deps`;
  `the_apt_fallback_installs_after_a_failed_update` pins `install_all`'s
  apt command as root and through `sudo`; and
  `setup_linux_installs_after_a_failed_apt_update` with
  `setup_linux_still_gives_up_on_an_install_that_fails_three_times` run
  the script with a fake `apt-get` whose update exits 100.
- Coordinated: 3773 (#919 also edits `docs/contract.md`, in other sections; whoever lands second merges `main` and keeps both)
- Coordinated: 3790 (#929 edits only the `step` row of `docs/contract.md`; no conflict expected, either order)
- Coordinated: 3785 (also edits `docs/contract.md`, its Tasks section; whoever lands second merges `main` and keeps both)
- Coordinated: 3781 (its template `tools.rs` edit moves `plans.golden` too; whoever lands second merges `main` and re-blesses it)
- Coordinated: 3953 (also edits `.github/workflows/ci.yml`, the `crew-status` job only; whoever lands second merges `main` and keeps both)
- Follow-ups: none
