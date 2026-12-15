---
name: release-smoke-test
description: Before every release, a fresh agent session outside this repository makes the box pusher from the website's llms.txt and the shuyi MCP server alone; the working session logs each miss under evals/smoke/, grades the game with eval-grade and files each miss as a ticket. Use when cutting a release, when docs/releasing.md's Before a release reaches this step, or when asked to run the release smoke test.
---

# The release smoke test

Before **every** release, a fresh agent tries to make the tutorial's box
pusher with Shuyi, knowing only what a stranger would: the website's
`llms.txt` and the `shuyi` MCP server. The session that runs this skill
(the *working session*) sets it up, never helps it, reads its transcript
afterwards, and turns each miss into a ticket. Nick decided it on
2026-11-28 (`docs/decisions.md`, *the first release's guards*); ticket
3459 wrote it. The release waits until every *break* it files is done
(`docs/releasing.md`, *Before a release*).

Graded tasks in CI (`evals/README.md`) grade reference solutions; this is
the one place a real agent meets the release. The paid, scheduled runs
are 2525's: this test costs a normal session of the user's plan, no API
key and no money beyond it.

## 0. What you need

- The release commit, `<commit>` (before a release, `origin/main`'s tip,
  or the commit 2005's workflow is about to tag), and its engine version
  (`version` in the root `Cargo.toml`).
- A harness that starts a **new session of its own** from the command
  line, not a subagent of your context:
  - Claude Code: `claude -p` (the plan's login; never `--bare`, which
    needs an API key);
  - Codex: `codex exec`.

  Check it is signed in first (`claude auth status`: `loggedIn: true`;
  `codex login status`). Signing in is the user's to do (`claude auth
  login`): ask, and wait.
- The website's `llms.txt`: `https://shuyi.dev/llms.txt`. Check it is
  served and names `<commit>` (its line *This copy documents …*); a
  site a merge behind is fine, one that misses the release's changes is
  not: wait for `pages.yml`.

## 1. An empty folder outside the repository

A new folder in the system's temp folder (or the session's scratch
folder, if it lies outside every checkout), with a name no other session
uses. Not inside this repository, a worktree of it, or any git checkout:
`git -C <folder> rev-parse` must fail. No `AGENTS.md`, `CLAUDE.md`,
skills or memory of this repository reach it.

```powershell
$run = Join-Path ([IO.Path]::GetTempPath()) "shuyi-smoke-$(Get-Random)"
New-Item -ItemType Directory $run | Out-Null
git -C $run rev-parse 2>$null; if ($?) { throw "$run is inside a git checkout" }
```

## 2. The CLI, as the website's Quick start installs it

Follow Quick start's words, not this repository's habits, and write down
each place they didn't work as written: that is the test's first log
section, *Setup*.

The run tests the **candidate**, `<commit>`, before it is published:
the install line alone would fetch the latest published release, the one
before it. So the CLI comes from `<commit>`, one of two ways:

- **Once the release workflow builds archives** (`binaries.yml`): make
  the commit's draft prerelease (`gh workflow run binaries.yml --ref
  <branch>`, `docs/releasing.md`), dispatched only while `<branch>`
  points at `<commit>` (`git ls-remote origin <branch>`). The workflow
  builds the branch's head, and the program's version is the
  workspace's, the same for two commits, so check the prerelease's name,
  `v<version>-pre.<sha8>`: stop unless `<sha8>` is the first eight
  characters of `<commit>`. Download its archives and `SHA256SUMS` into
  `$run\dist`, and run the install line from `llms.txt` with
  `$env:SHUYI_INSTALL_FROM = "$run\dist"` and the prerelease's
  `-Version`: the install script a person runs, on the candidate's
  program. Set `$shuyi` to the path from the installer's last line
  (`installed shuyi <version> in <dir>`: `<dir>\shuyi.exe`), never the
  first `shuyi` on `PATH`, which the installer doesn't change for this
  session: stop if `Get-Command shuyi -All` (`which -a shuyi`) lists
  another one first. Then `& $shuyi setup --yes` and `& $shuyi doctor`.
  Delete the draft prerelease after the run.
- **Otherwise** (before the first release, or without the archives):
  Quick start's *Build the tools from source*, at `<commit>`, into a
  folder of the run so the machine's own `shuyi` is untouched:

  ```powershell
  cargo install --locked --git https://github.com/ibasho-corp/shuyi-engine --rev <commit> shuyi-cli --root "$run\cli"
  $shuyi = "$run\cli\bin\shuyi.exe"
  & $shuyi doctor
  ```

  If the machine's default Rust is older than the engine's
  `rust-version`, the install fails: that is a *Setup* miss, and
  `cargo +<pinned> install …` (`rust-toolchain.toml`'s channel) goes on.

Every later step runs that program as `$shuyi`, never a bare `shuyi`.

Then make the game the task's prompt says the folder holds, and the
base to count its lines over, with the task's `template` and `name`
(`evals/tasks/box-pushing.ron`). Pin both to `<commit>`, which isn't on
crates.io yet:

```powershell
foreach ($dir in 'box-pusher', 'base') {
    & $shuyi new "$run\$dir" --template blank --name "Box Pusher" --engine-rev <commit> --no-input --no-github
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path "$run\$dir\shuyi.ron")) { throw "shuyi new $dir failed: a Setup miss" }
}
```

`--no-input` takes every other question's default (the worked examples
included); `--engine-rev` takes the commit in full. Write both commands
in the log: the base must be made the same way each time. If no way to install works from outside the
repository, that is the first **break**: log it, file it (§6) and stop.

## 3. The fresh session

Its `cwd` is the game's folder. Its only MCP server is `shuyi mcp`, from
the CLI of §2, given in a file **outside** the game's folder. Its first
message is exactly what `cargo xtask eval-prompt
evals/tasks/box-pushing.ron` prints (run in this repository's checkout at
`<commit>`), a newline, and this line, and nothing else:

```text
Shuyi Engine's docs for agents: https://shuyi.dev/llms.txt
```

`eval-prompt` prints the task's `prompt` verbatim, then the **run line**
(`crates/xtask/src/eval/run_line.rs`, ticket 3951), harness text the same
in every run: the time it has (the task's `time_box_minutes`), that no one
will answer its questions (it notes what it assumed in `NOTES.md`), and
that what in the environment blocks it (an
install, the network, a tool) goes in `PROBLEMS.md` in its folder, the
first line naming the kinds (`install`, `network`, `tool`, `credential`,
`docs`, `other`). The task's words stay untouched; the run line is what an
unattended run owes the agent: the limits it is held to, and a way to say
the run, not it, is broken.

Claude Code (PowerShell; `$prompt` holds the message; `$shuyi` is the
program §2 installed and checked):

```powershell
$taskPrompt = cargo xtask eval-prompt evals/tasks/box-pushing.ron
if ($LASTEXITCODE -ne 0 -or -not $taskPrompt) { throw "eval-prompt failed: no run" }
$prompt = ($taskPrompt -join "`n") +
    "`nShuyi Engine's docs for agents: https://shuyi.dev/llms.txt"
& $shuyi --version   # the candidate's version
# The session finds the same program first, as a person who ran the
# installer's PATH line would.
$env:PATH = "$(Split-Path $shuyi);$env:PATH"
@{ mcpServers = @{ shuyi = @{ command = $shuyi; args = @('mcp') } } } |
    ConvertTo-Json -Depth 5 | Set-Content "$run\mcp.json"
Push-Location "$run\box-pusher" -ErrorAction Stop
$start = Get-Date
claude -p $prompt --strict-mcp-config --mcp-config "$run\mcp.json" `
    --setting-sources project --model <model> `
    --permission-mode acceptEdits `
    --allowedTools "Bash" "Edit" "Write" "Read" "Glob" "Grep" "WebFetch" "WebSearch" "PowerShell" "mcp__shuyi" `
    --output-format stream-json --verbose > "$run\transcript.jsonl"
$minutes = ((Get-Date) - $start).TotalMinutes
Pop-Location
```

- `--strict-mcp-config` keeps every other MCP server out;
  `--setting-sources project` keeps the user's settings, plugins and
  hooks out (the game's own `.claude/` is what any user of the template
  gets, and stays).
- `--allowedTools` lets it run to the end with no one to answer a
  prompt; it acts only inside the run's folder and the network.
- Codex: `codex exec --cd "$run\box-pusher" --json` with the same
  message, the `shuyi` server in a `CODEX_HOME` of the run's own (never
  the user's `~/.codex/config.toml`).
- Run it in the background: it may take its full hour (the task's
  `time_box_minutes`, which the run line tells it). Stop it at twice
  that, and log the stop.

**Never help it.** No message after the first. A question it asks, or a
point where it stops to wait for an answer, is a miss; the run ends
there (the run line told it no one answers). Don't fix its folder between
its turns.

**Its reports are not the game.** Once it has stopped, before §5's grade,
move its reports out of the game's folder, beside the transcript:

```powershell
foreach ($report in 'PROBLEMS.md', 'NOTES.md') {
    if (Test-Path "$run\box-pusher\$report") { Move-Item "$run\box-pusher\$report" "$run\$report" }
}
if (Test-Path "$run\PROBLEMS.md") { cargo xtask eval-problems "$run\PROBLEMS.md" }   # its kinds, for §4
```

`eval-grade` leaves both out of the lines anyway; moving them keeps the
game the agent's work alone, and the reports with the run's other raw
output.

## 4. The log

Read the whole transcript (`transcript.jsonl`: one JSON object a line;
each `tool_use` and its `tool_result`, each assistant text). Write
`evals/smoke/<version or commit>.md`, one per run, holding:

- the date, the commit, the engine version, the model and harness
  (with its version), where it ran (the folder's path), how the CLI was
  installed, and the exact first message;
- **Setup**: each step of §2 that didn't work as Quick start says;
- **Names guessed wrong**: each type, function, file, action, CLI flag
  or tool argument it guessed and what it found instead, with the
  transcript's line;
- **Failed tool calls**: each, with its problem code (`SH…`) or the
  shell's error;
- **Read the engine's source**: each time it opened the engine's own
  code (cargo's git checkout, `~/.cargo/git`, `~/.cargo/registry`)
  because the docs didn't say;
- **Questions**: any it asked;
- **Reported by the agent**: what the agent itself said was broken, from
  its `PROBLEMS.md` (the kinds `eval-problems` printed, then each problem),
  its `NOTES.md` where it bears on one, and its last message, with the transcript's lines. Your summary,
  reviewed: the problem in your words, never a secret, a token or a
  file's contents it may have quoted. Kept apart from the docs misses:
  a problem of the environment (the network, an install that failed on
  this machine) is not a miss of the docs, and a stop it reported is
  judged by it before the transcript is read for a docs cause. A problem
  it reported that the engine or its docs caused is a miss too, in
  **Misses**;
- its **wall-clock minutes**, and the **lines** it wrote: `eval-grade`'s
  `lines` added and removed over the base;
- **Misses**: one row each, with its kind (*break* or *friction*, §6)
  and its ticket.

Count, from the transcript's `tool_use` items: the MCP calls
(`mcp__shuyi__*`), the web fetches, the `docs` runs (the MCP tool or
`cargo shuyi docs`), and the calls whose input names cargo's checkout
(`.cargo/git`). Then run `cargo shuyi docs <what it looked for>` for a
few of the source reads, to judge whether the docs had the answer.

Keep the transcript and the raw `PROBLEMS.md` and `NOTES.md` out of the repository (they
may hold the machine's paths); quote the lines a miss needs, and commit
only your reviewed excerpts.

## 5. The grade

From this repository's checkout at `<commit>`:

```powershell
cargo xtask eval-grade evals/tasks/box-pushing.ron "$run\box-pusher" --base "$run\base" --out evals/smoke/<version or commit>.json
```

The JSON sits beside the log. Exit 0: every check passed; 1: one failed;
2: one couldn't be graded. A check that failed is a miss too, unless the
log already has the miss behind it. `Export("linux")` fails off Linux
with `SH1003`: that is the platform, not a miss.

## 6. Each miss becomes a ticket

Judge each miss:

- **break**: the agent couldn't go on without guessing, it gave up, or
  the docs were wrong. Its ticket is `milestone: MVP` and goes in
  `blocked_by` of 2005 (the first release) or of the release's own
  ticket after it; the release waits until it is done.
- **friction**: it found its way, slower than it should have. Its
  ticket is `milestone: After MVP`.

Write each with the `write-ticket` skill (`cargo xtask next-id ticket
<block> --count <n>` for a block's ids), naming the log and its line in
**Context**. One ticket can hold several misses of one cause. A miss is
fixed in the engine or its docs, never by changing the task's words.
When 3487 is done, each friction miss whose ticket won't land before the
release also gets an entry in `docs/agent-mistakes.ron`, its `seen`
naming the log and the line.

The log's last section lists every ticket filed. Then
`cargo xtask ticket-lint`, and the release goes on only when the breaks
are done (`docs/releasing.md`, *Before a release*).
