---
id: "3562"
title: "One command installs shuyi from a link: prebuilt binaries on each release, install scripts on the site, cargo-binstall metadata, and one install line in every doc"
type: infra
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 3562 — One-command install for a stranger's agent

## Context

The blind race (3432) starts a fresh agent on a bare `ubuntu:24.04` with only a link, and
counts the minutes. A5 adds `minutes_to_engine`, the minutes before the engine's first command
works. Today Shuyi's path (`site/content/learn/book/quick-start.md`) is:
1. rustup;
2. a C linker: on Windows, MSVC's Build Tools or MSYS2 through winget plus `pacman` plus a
   `PATH` edit;
3. `cargo install --locked --git https://github.com/Zafnok/shuyi-engine shuyi-cli`, "some
   minutes", about 159 crates (`tools/compile-budget.ron`);
4. `shuyi new`.

The field:
- Godot is one download.
- Wanaka and Rosebud are a browser tab.
- Arcane is `cargo install` (Shuyi's cost).
- Vitric ships binaries for Linux and Windows. ForgeAX is an npm install.

On top of the cost, the docs disagree on the path:
- the quick start says `cargo install --git`;
- `skills/shuyi-new-game/SKILL.md` step 1 says `git clone` the engine and run `cargo shuyi
  doctor` in it;
- `README.md` says `cargo shuyi new` "from this repository".

`grep -rliE "prebuilt|binstall|install\.sh|cargo-dist" tickets/` finds no ticket for any of
this. 2005 publishes the crates and writes `.github/workflows/release.yml`, so after it the
line is `cargo install shuyi-cli`, a compile still.

A prebuilt `shuyi` doesn't remove Rust: a game is a Rust crate, and its first build stays
(40–120 s). It does remove the CLI's compile. And `shuyi setup` can install what `doctor`
reports missing, which today the agent works out from prose.

## Nick input

None. Nick decided on 2026-11-28 (`docs/decisions.md`, *the analysis of
other engines*): the binaries are unsigned, with `SHA256SUMS`, and this
ticket is in the MVP, so 3459's smoke test and the first strangers get
the one-command install.

## Scope

**In:**
- **Binaries:** `.github/workflows/binaries.yml`, reusable (`workflow_call`) and runnable by
  hand (`workflow_dispatch`, which makes a draft prerelease at a commit):
  - It builds `shuyi` (`crates/cli`, `--locked`, release profile) for
    `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-pc-windows-msvc`
    (GitHub's runners may use MSVC), `aarch64-apple-darwin` and `x86_64-apple-darwin`.
  - Each archive is `shuyi-<version>-<target>.tar.gz` (a `.zip` on Windows) and holds the
    binary, both licenses and `NOTICES.txt` (from `crates/cli/src/notices`, as `export` writes
    them for games).
  - It writes `SHA256SUMS` and attaches everything to the tag's GitHub Release.
  - The usual rules: `permissions: {}` at the top, and `contents: write` only on the upload
    job. Actions pinned by SHA. Inputs through `env:`.
  - 2005 waits for this ticket (its `blocked_by`, since 2026-11-28): `binaries.yml` runs on
    a pushed `v*` tag itself, and 2005's `release.yml` calls it after its publish step.
- **Install scripts**, served on the site:
  - `site/static/install.sh` (POSIX `sh`) and `site/static/install.ps1`;
  - each finds the OS and CPU, downloads the latest release's archive (or `--version X.Y.Z`)
    from GitHub Releases, and checks it against `SHA256SUMS`, refusing on a mismatch;
  - each puts `shuyi` in `~/.cargo/bin` if it exists, else `~/.local/bin` (Windows:
    `%USERPROFILE%\.cargo\bin`, else `%LOCALAPPDATA%\shuyi\bin`). No `sudo` and no admin;
  - each prints the `PATH` line if it is needed, then `shuyi setup`, then the next command.
  - Before the first release, they say so and print the `cargo install --git` line.
- **`cargo binstall` metadata**: `[package.metadata.binstall]` in `crates/cli/Cargo.toml`,
  pointing at the same archives, so `cargo binstall shuyi-cli` works for users. It is never
  needed on Nick's machine (AGENTS.md, *Environment*).
- **`shuyi setup [--yes]`**:
  - It runs `doctor`'s checks, then lists each missing piece with the exact command that
    installs it, and with `--yes` runs them in order. Without `--yes` it changes nothing.
  - Rust: rustup's own installer, non-interactive (`-y`), with the toolchain the game's
    `rust-toolchain.toml` names when run in a game.
  - Linux: what `scripts/setup-linux.sh` installs. It needs `sudo`, so it says so, and runs
    the script when it is there.
  - Windows: one linker. Pick the default on the day after timing both on a GitHub runner:
    MSYS2's (`winget install -e --id MSYS2.MSYS2`, then `pacman -S --noconfirm
    mingw-w64-x86_64-gcc`, with the `.cargo/config.toml` linker lines the template already
    has), or MSVC's Build Tools through winget. Record the times in the completion notes.
  - macOS: `xcode-select --install` opens a dialog, so it prints it and says a person must
    click.
  - Each step checks its result again with `doctor`'s check.
- **One install line everywhere:**
  - The line is the install script's one-liner (`curl -fsSL <site>/install.sh | sh`, or
    PowerShell's `irm <site>/install.ps1 | iex`), then `shuyi setup --yes`.
  - It appears in `site/content/learn/book/quick-start.md` (with the `cargo install` line kept
    as the from-source way), `site/llms-header.md`, `README.md` and
    `skills/shuyi-new-game/SKILL.md` step 1, which stops telling the agent to clone the engine.
  - `cargo xtask check-install` (`crates/xtask/src/install_lines.rs`, in the docs gate) fails
    when the line differs in any of them.
  - **Either order with 2843:** if 2843 is done, also update the README's *For a coding agent*
    block; if not, nothing to do (2843's A1 uses this line).
- **Tests of the scripts** in CI: on `ubuntu-24.04`, `windows-latest` and `macos-latest`, run
  each script against the newest draft prerelease, then `shuyi --version`.

**Out (do not do):**
- The MCP server's own build from the game's engine (ADR-0035): a prebuilt server for a game
  pinned to a release is a follow-up, named in the completion notes.
- Signing, unless Nick picks it (then a ticket of its own, with his setup).
- A package manager listing (Homebrew, winget, Scoop): a follow-up each, since a PR on another
  project's repository is forbidden (rule 12), and only self-hosted manifests fit.
- Changing what a game needs to build: its first compile stays.

**Estimated size:** about 1,400 lines (code 550, tests 350, workflow and scripts 300, docs 200).

**Split:** past 1,000 lines, split off `shuyi setup` into a new ticket, keeping the binaries,
the scripts, binstall and the one line here.

## Implementation steps

1. Ask Nick (P6); record his answers.
2. Write `binaries.yml`, and run it by hand at a commit to a draft prerelease.
3. Write `install.sh` and `install.ps1` with their checksum check, and the three-OS test job.
4. Add the binstall metadata, and test it with `cargo binstall --dry-run` on a GitHub runner,
   never locally.
5. Add `shuyi setup` in `crates/cli/src/contract/doctor.rs`'s module (or a sibling): each
   missing check gets an `install` field holding the command, and `setup` runs those fields.
   Register it in `COMMANDS`.
6. Write the one install line, `install_lines.rs` and its gate.
7. Update the docs map, the book, and `docs/releasing.md` (the archives in a release), then
   `run-gates`.

## Acceptance criteria

- [x] Nick's answers are in `docs/decisions.md`.
- [ ] ~~A draft prerelease made by hand carries five archives and `SHA256SUMS`, each archive with
      `NOTICES.txt` and both licenses.~~ (not done: GitHub dispatches only a workflow on the
      default branch, so the draft waits for the merge; this PR's `binaries.yml` run builds the
      same five archives and `SHA256SUMS`, its `release-files` artifact)
- [ ] ~~On a fresh GitHub runner of each OS, the install script puts a `shuyi` that runs
      `--version`, with no `sudo` or admin, and refuses an archive whose sum differs (a test
      with a corrupted copy).~~ (not done: yet, this PR's `binaries.yml` run is the test)
- [ ] ~~`shuyi setup` without `--yes` changes nothing and lists each missing piece with its
      command; on a Linux runner with no Rust, `shuyi setup --yes` installs it and `doctor`
      then passes its Rust check.~~ (not done: split off as 3582, at the ticket's Split line)
- [x] `cargo xtask check-install` fails when one of the five files has a different line.
- [x] `skills/shuyi-new-game/SKILL.md` no longer tells an agent to clone the engine.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the platform-to-target mapping in `setup`; each missing check's command;
  `install_lines.rs` on files that differ.
- Integration (CI, three OSes): each install script against the prerelease; the workflow read
  as YAML with 2525's checks (triggers, permissions).

## Completion notes

Done on 2026-11-28.

**What was done:**
- `.github/workflows/binaries.yml`: `crates/cli` built in release
  (`--locked`) for the five targets (Linux on `ubuntu-22.04` and
  `ubuntu-22.04-arm`, for an older glibc; Windows MSVC; both Macs on
  `macos-latest`). Each archive, `shuyi-<version>-<target>.tar.gz` (a
  `.zip` on Windows), holds a folder of that name with `shuyi`, both
  licenses and `NOTICES.txt`, written by a new `cargo xtask cli-notices
  --target <triple> --out <dir>` through `shuyi_cli::notices` as
  `export` writes a game's (83 crates for Linux, none without a license
  text). A `sums` job writes `SHA256SUMS` and fails on any count but
  five; the `release` job, the only one with `contents: write`, attaches
  them. A `v*` tag and `workflow_call` (input `tag`, checked against the
  workspace's version) upload to the tag's Release; `workflow_dispatch`
  makes a draft prerelease `v<version>-pre.<commit>`. `permissions: {}`
  at the top, every job naming its own, actions pinned by SHA, inputs
  through `env:`, no cache.
- `site/static/install.sh` (POSIX `sh`, tried under dash in WSL) and
  `install.ps1` (run by `irm | iex`, so it throws, never exits): OS and
  CPU, the latest release (from GitHub's `releases/latest` redirect;
  the API in PowerShell) or `--version`/`-Version`, `SHA256SUMS` checked
  (the `*` binary mark too) and a mismatch refused with nothing
  installed, `~/.cargo/bin` else `~/.local/bin`
  (`%USERPROFILE%\.cargo\bin` else `%LOCALAPPDATA%\shuyi\bin`), no
  `sudo`, the `PATH` line when needed, then the next command. Before a
  release: says so and prints the `cargo install --git` line.
  `SHUYI_INSTALL_FROM` (a folder or URL) replaces the release's address,
  for the tests. Tried here on fake archives, both scripts: an install,
  a refused corrupted copy, and "no release yet".
- Tests in CI: `binaries.yml`'s `install` job runs each script on
  `ubuntu-24.04`, `windows-latest` and `macos-latest` against the run's
  own files, then `shuyi --version`, and against a corrupted copy (it
  must fail on the SHA-256 and leave no `shuyi`); on a tag, also against
  the published Release, and `cargo binstall --dry-run
  --disable-strategies compile`.
- `[package.metadata.binstall]` in `crates/cli/Cargo.toml`, pointing at
  the same archives.
- `shuyi --version` (and `-V`): `shuyi 0.1.0`. It didn't exist, and the
  tests and the scripts' check need it.
- The one install line: the install script's one-liner for Linux and
  macOS, PowerShell's for Windows, then `shuyi doctor`, in the quick
  start, Before you start, `site/llms-header.md`, the README and
  `skills/shuyi-new-game/SKILL.md` (which no longer clones the engine;
  its step 2 runs `shuyi new` anywhere). The quick start keeps
  `cargo install --locked --git` under *Build the tools from source*.
  `cargo xtask check-install` (`crates/xtask/src/install_lines.rs`, in
  the `tickets` job and the gates' *tickets' checks*) fails a page that
  lacks a line or runs a script any other way, a script whose header
  lacks its line, and `binaries.yml` without its three triggers, with
  permissions at the top, or with `contents: write` on another job than
  `release`.
- Docs: the docs map's new row, `docs/releasing.md` (the archives, the
  draft by hand), the book.

**Deviations:**
- **`shuyi setup` is split off, as 3582,** at the ticket's own
  **Split** line: with it the PR was 2,171 counted lines, without it
  1,063. The code is written and tested (doctor's `install` field, the
  Linux one-line install, macOS's `xcode-tools` check, the steps and
  their re-checks, a `setup (no Rust)` CI job) on the local branch
  `t3582-shuyi-setup` of this checkout, whose one commit restores it on
  top of this branch's `6b3181bc`; from any clone, `git fetch origin pull/706/head` then `git diff 6b3181bc 27145482`; 3582 says how to land it. Until then the install line ends
  with `shuyi doctor`, not `shuyi setup --yes`, and 3582 changes it in
  every page (`install_lines.rs`'s `NEXT`). So the acceptance line on
  `setup` is 3582's.
- **The Windows linker** (3582's): MSYS2's. Not timed on a runner:
  `windows-latest` has MSYS2 and Visual Studio's Build Tools installed
  already, so a fresh install of either can't be timed there. MSYS2 is
  what a new game's `.cargo/config.toml` and `doctor` name, and the
  Build Tools' installer asks for an administrator.
- **The scripts are tested against the run's own files,** not the
  draft's: a draft's files need a token to download. A tag's run also
  tests the published Release.
- **The draft prerelease by hand waits for the merge:** GitHub
  dispatches a workflow only from a file on the default branch. So
  `binaries.yml` also runs on a pull request that changes it, a script
  or `crates/cli/Cargo.toml`, everything but the Release: this PR's run
  builds the five archives and `SHA256SUMS` (the `release-files`
  artifact) and runs the install tests on them.
  No ticket: the dispatch after the merge is one command, `gh workflow
  run binaries.yml`, in `docs/releasing.md`.
- **2525's YAML checks don't exist** (2525 is open): `install_lines.rs`
  reads `binaries.yml` as YAML and checks its triggers and permissions
  itself.
- **The site's pages give the line through a shortcode:** a file under
  `site/` may not name the Pages host (`site/check-build.sh`, so that a
  custom domain, 2807, changes only the base URL). The book's pages and
  `site/llms-header.md` call `install_line(shell="sh")` and
  `install_line(shell="powershell")`
  (`site/templates/shortcodes/install_line.md`, built with `get_url`);
  `cargo xtask llms` expands it with the build's base URL in the twins
  and in llms.txt's header, and the docs search (`shuyi docs`) with
  `ENGINE_SITE`. `check-install` holds the shortcode to the same lines.
  The scripts' headers say `<the site>` instead of the address.
- **A fifth page:** the book's *Before you start* gave the
  `cargo install` path too, so it has the line and is checked.
- **3551** was `status: blocked` with its blocker (game#1426) done,
  which failed the ticket lint on every PR: set to `todo`.
- **shuyi-assets' docs.rs list** lacked the `fuzz` feature that 2020
  (#685) added to its `API_CRATES` entry, as 2872's list merged beside
  it: `main`'s `test` job failed on every PR (`api::tests::each_crates_
  docs_rs_list_is_its_entry`). Added to `crates/assets/Cargo.toml`'s
  `[package.metadata.docs.rs]`, the list that follows the entry.

**From the PR's review:** the scripts read HTTPS only, redirects
included (curl's `--proto`, which limits redirects too, and
`--proto-redir`; no `wget`; in PowerShell, every redirect followed by
hand with `HttpClient` and a hop to anything but HTTPS refused before it
is requested, since Windows PowerShell 5.1 follows HTTPS to plain HTTP and
back). Held by `binaries.yml`'s plain-HTTP steps and
`scripts/install-redirect-test.sh` and `.ps1`, on
`scripts/install-redirect-servers.py`'s chain of HTTPS, plain HTTP and
HTTPS again: the script must fail, under 5.1 and 7 on Windows, and never
reach the HTTP server. A failed Windows copy keeps the installed `shuyi.exe`,
held by a step that locks the staging file. A caller's tag picks the
commit that is built and the Release; the PATH lines follow the shell.

**The Out's follow-ups:** 3581, a game pinned to a released engine runs
the prebuilt `shuyi` as its MCP server. The package managers (Homebrew,
winget, Scoop): No ticket: Nick hasn't asked for one, and each would be
a self-hosted manifest with its own upkeep.

Follow-ups: 3581, 3582

Size: 1,795 counted lines, the review's security fixes to the install scripts (HTTPS through every redirect, the staged Windows replacement) and the CI tests that hold them, which can't land after the scripts they fix without shipping the scripts unfixed

**Handoffs:** 2005 gets a **From 3562** note (take `binaries.yml`'s tag
trigger out when `release.yml` calls it) and 3582 in its `blocked_by`;
2843's either-order clause now says the line is this one and adds the
README's *For a coding agent* block to `check-install`'s pages; 3718
names 3582's `shuyi setup`.

Behaviour: shuyi-cli: `shuyi --version` and `shuyi -V` print `shuyi <version>` and exit 0, with or without a project; before, they were an unknown command.

Searched the game for it (`gh search code --repo Zafnok/visions-of-shuyi`
with `"shuyi --version"` and `"cargo shuyi doctor"`): no hit.

No break.

Book: the quick start's *Install the tools* and *Before you start*
give the install line.

Skills: `shuyi-new-game`'s steps 1 and 2 (no clone, `shuyi new`
anywhere); no schema, template, format or problem code changed.

Game: nothing to adopt, the game builds the engine from its pin and
never runs the install scripts.
