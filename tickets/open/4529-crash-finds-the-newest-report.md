---
id: "4529"
title: "shuyi crash with no file reads the game's newest crash report, and lists its other reports, logs and sessions with the command that reads each"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/crash.rs", "crates/cli/src/contract/cli.rs", "crates/cli/src/mcp.rs", "crates/cli/schemas/versions.json", "docs/contract.md", "docs/crash-reports.md", "skills/shuyi-debug-replay/SKILL.md"]
---

# 4529 — shuyi crash finds the game's newest report

## Context

Found by the audit of 2026-12-22, by reading the code.

A desktop build writes what an agent needs after a crash into the game's
data folder:

- up to 5 crash reports, `crash-<when>.ron`;
- the logs of this run and the three before, `logs/latest.log` and
  `logs/previous-1.log` to `previous-3.log`
  (`crates/app/src/log_sink.rs:51`);
- in a build with debug tools, the last 10 sessions,
  `sessions/<ms>.session.ron` (`crates/app/src/sessions/disk.rs:21`).

**No command finds any of them.** `CrashInput::report`
(`crates/cli/src/contract/crash.rs:29`) is a path that must be given. A
search of `crates/cli/src` finds no `latest.log`, no `previous-1` and no
`APPDATA`. So "the game crashed" costs an agent four steps: read the
storage's name in `shuyi.ron`, read the folder of each system in
`docs/crash-reports.md`, list it, and work out which number is the newest.
It must also know that the crashed run's log is `previous-1.log` as soon as
the game was started again. The `shuyi-debug-replay` skill says only "in
the game's data folder".

## Nick input

None. It reads files on the developer's own machine, in the folder of the
game's own name, and sends nothing.

## Scope

**In:**
- **`report` becomes optional**, on the command line and in the MCP tool.
  With a file, `crash` works as today, also where there is no project.
- **Without one**, it finds the project from the working folder
  (`Project::find`), takes `AppPart::storage` (`project.rs:333`: the
  `app`'s `storage`, else its id) and reads that game's data folder. It
  picks the newest report with `fatal: true`, and else the newest: a panic
  on another thread writes a report too and doesn't end the game
  (ADR-0083). With no project it answers `NO_PROJECT` (`SH1001`) and names
  both ways: a file, or a game's folder.
- **`--data <folder>`** (`data` in the input) reads another folder: a game
  under *My Games* on Windows (ADR-0109) says so in Rust, which `shuyi`
  can't read, and a player may send a folder.
- **The answer** gains:
  - `file`: the absolute path of the report read;
  - `found`: the other reports (path, `when`, message, `fatal`), the logs
    (path, first line, how many error lines) and the sessions (path,
    start), newest first, at most ten of each. Each has `read_with`, the
    command that reads it: `shuyi crash <path>`,
    `shuyi run --session <path>`, and for a log its path.
- **No report** isn't a failure: `ok` is true and the panic's fields are
  null or empty, `found` still lists what is there, and `limits` says
  where it looked. A folder that isn't there is the same.
- `limits` says what it can't see: a web build's reports are in the
  browser's `localStorage`, and a game with `DesktopFolder::MyGames` needs
  `--data`.
- **The folder rule** is a function of the system's name and its
  environment, written as `voice::qwen::home_in`
  (`crates/cli/src/contract/voice/qwen.rs:52`) is, since `shuyi-cli`
  doesn't depend on `shuyi-app`. It says what `data_dir`
  (`crates/app/src/storage/native.rs:171`) says.
- It reads only names of the three known shapes, and changes nothing.
- **Either order with 4333** (a killed run leaves `<start>.session.part`):
  if 4333 is done, a part file is a session here too; if not, nothing to do
  (4333 adds the name to this list).
- The text for people, `docs/contract.md`, `docs/crash-reports.md`
  (*Reading a report*), and the skill's *From a crash report* and *From a
  session record*, which then start with `cargo shuyi crash`.

**Out (do not do):**
- Which session a report belongs to (3060 writes its name into the
  report). Don't guess it from the times.
- `replay --crash` with no file: `crash` answers the path to give it.
- Reading a log's lines into the answer: the report has the last 200.
- Reports of a web build or a Playdate.

## Implementation steps

1. The folder function, with a table of cases: Windows, macOS, Linux with
   and without `XDG_DATA_HOME`, and no environment. Put the same table in
   `shuyi-app`'s storage tests, each naming the other, so the two rules
   can't part unseen.
2. Listing: pure over a folder. Reuse `report_when`
   (`crates/platform/src/crash.rs:234`) for the reports' names.
3. The input, the answer, `parse_args`, `usage`, the text. `CrashOutput`
   is `#[non_exhaustive]`. A field that can now be missing (`message`,
   `when`, …) keeps its type and is empty or 0 when no report was found,
   so nothing breaks; `file` is null then.
4. The schemas: the input loosens and the answer grows. Let
   `cargo xtask contract` say whether `VERSION` rises (ADR-0150).
5. MCP's `crash`: its description says that `report` may be left out.
6. The docs and the skill.

## Acceptance criteria

- [ ] In a game's folder whose data folder holds three reports, the newest
      one not fatal, `shuyi crash --json` reads the newest fatal one,
      names it in `file` and lists the other two.
- [ ] With no report, one log and one session: `ok` is true, exit code 0,
      both are listed, and each `read_with` runs as it is written.
- [ ] `shuyi crash <file>` outside any project answers as before.
- [ ] `shuyi crash` outside any project answers `SH1001`.
- [ ] A folder with other files (saves, `settings.ron`,
      `crash-offered.ron`) lists none of them.
- [ ] A report that doesn't parse is listed with the reason, and the next
      one is read.
- [ ] By hand: Hello, Grid with `SHUYI_PANIC_AT_FRAME=30`, then
      `shuyi crash` in its folder answers that panic.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the folder's table in both crates; the listing over a temporary
  folder; `parse_args` with nothing, a file, `--data` and both.
- Integration: the boxes above through `contract::cli`, with `--data`, so
  no test reads the machine's own folders.

## Completion notes

*(Filled in by the session that completes the ticket.)*
