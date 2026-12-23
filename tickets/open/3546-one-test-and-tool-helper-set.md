---
id: "3546"
title: "One set of tool helpers in shuyi-cli and xtask: argv, cargo calls, programs fed on stdin, front matter, TOML strings, ticket files, dates and gh"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3546 — One set of tool helpers in `shuyi-cli` and xtask

## Context

The redundancy sweep of 2026-11-28 and two retros (PRs #489–#680 and
#720–#830) found the same small helpers written again in each module of
`crates/cli` and `crates/xtask`. The audit of 2026-12-22 checked the
list again and gives the line numbers below.

**Two builds decide where a helper can live.** `shuyi-cli` is an optional
dependency of xtask, behind its `engine` feature. The light build that
the hooks and CI's `tickets` job run (`cargo xtask-process`,
`--no-default-features`, ADR-0236) doesn't have it. `modules`, `book`,
`llms`, `changelog`, `how_to`, `guides` and `tickets` are in the light
build, so none of them can call `shuyi_cli`.

What is written more than once:

- **argv.** 26 copies of a test's `fn args(&[&str]) -> Vec<String>`: 21 in
  `crates/cli/src`, 4 in `crates/xtask/src`, and the integration tests'
  own in `crates/cli/tests/it/main.rs`.
- **git, in `crates/cli`.** `private_assets.rs:71` and
  `worktrees/trim.rs:708` are the same `fn git(dir, args) ->
  Result<String, String>`. `mcp/forward/origin.rs:153` is not a copy: it
  clears `GIT_DIR` and gives the whole `Output`.
- **cargo.** `cargo locate-project --workspace` is run in three places
  (`web.rs:235`, `web.rs:330`, `mcp/forward.rs:249`), and `cargo metadata`
  in five, each with its own arguments and its own error handling
  (`catalog.rs:519`, `export.rs:1265`, `export/paths.rs:63`,
  `notices.rs:310`, `worktrees/seed.rs:290`).
- **A piped child of the MCP server.** `Program` (`mcp/child.rs:379`) and
  `Process` (`mcp/forward.rs`) each start a grouped child with three
  pipes, keep its stderr's tail on a thread, write lines to its stdin,
  and say why it stopped. The two `stopped()` bodies differ only in the
  name and in what they remember.
- **Programs fed on stdin.** Four in `crates/cli` spawn, write and wait:
  `repos/host.rs:63`, `contract/changes.rs:346` (`curl`),
  `export/recipient/ledger.rs:122` (`ssh_keygen`) and
  `contract/voice.rs:391` (`speak`). They differ when the write fails.
  `host.rs` ignores it, so the program's own error comes back. `voice.rs`
  returns at once, so a voice program that ends before it reads gives a
  broken pipe instead of what it said on stderr.
- **Zola front matter.** Four readers of the `+++` block disagree on a
  CRLF file. `book.rs:385` and `llms.rs:674` read it; `changelog.rs:883`
  (`strip_front_matter`) and `crates/cli/src/contract/docs/corpus.rs:125`
  (`split_front`) find no front matter and keep it in the text.
- **TOML strings.** Four writers in xtask. Only `site_data.rs:179`
  (`quoted`) escapes a newline and the other control characters. The
  three `toml_string`s (`changelog.rs:877`, `guides.rs:457`,
  `how_to.rs:171`) escape `"` and `\` alone, so a text with a newline
  would make invalid TOML. Their callers pass one line today: a latent
  bug.
- **One ticket's file, found by reading every ticket.**
  `tickets::read_ticket_files` reads the whole text of a folder.
  `footprint::ticket_file` (`tickets/footprint.rs:895`, behind `tickets
  show`, `footprint`, `docs` and `conflicts`), `docs_rules::ticket_text`
  (`docs_rules.rs:398`, also `ticket_commands.rs:560`) and
  `pr_size::ticket_file` (`pr_size.rs:537`, for the index and the working
  tree) call it to keep the one file whose name starts with `NNNN-`. On
  2026-12-22 that was 971 files in `open/` and about 820 in `done/`.
  `tickets conflicts` does it once for each id. One unreadable file also
  hides the ticket asked for. `api::done_ticket` (`api.rs:1627`) does it
  right: it lists names and reads one file. `work_in_progress`
  (`tickets.rs:1799`) and `site_data::ticket_ids` (`site_data.rs:197`)
  read every file for its name alone; `guides.rs:391` lists names itself.
- **The calendar.** The days-to-date sum is written four times:
  `reveal/kit.rs:191` (`civil`), `contract/playtest/history.rs:128`
  (`utc_stamp`, with loops over the years and months), and in xtask
  `eval/date.rs:29` (`Date::from_days`) and `conflict_report.rs:255`
  (`week_of`, both directions).
- **gh, in xtask.** Eight calls of `Command::new("gh")`:
  `game_green::gh_api`, `ci_jobs::gh`, `ids::gh_open_prs`,
  `tickets::list_on_github`, `pr_title` (`check_body` and `pr_head`),
  `conflict_report::gh` and `conflict_report::replay::gh_force_pushes`.
- **Two readers of the open PRs.** `ids::gh_open_prs` (`gh pr list
  --state open`) and `peers::read_prs` (`tickets/peers.rs:746`). The
  second pages through every PR the repository has had
  (`pulls?state=all`, `--paginate`) each time a session runs `tickets
  peers`. With numbers up to 1120 and 100 a page, that is at most 12
  pages.
- **Two `repo_of` that mean different things:** `ids.rs:752` takes a
  remote's URL and gives `<owner>/<repo>`; `pr_size.rs:513` takes a
  folder and gives its git top level.
- **Dates and numbers, in xtask.** Four private `is this YYYY-MM-DD`
  checks (`decisions.rs:94`, `flaky.rs:193`, `tickets/questions.rs:169`,
  `crew/ledger.rs:127`), one written inline (`llms.rs:778-785`, a name
  that starts with a date), and two `thousands` that differ only in the
  integer type (`context.rs:127`, `pr_size.rs:225`).
- **One date copy has a bug.** `ledger::starts_with_date` checks 10 bytes,
  then slices `&heading[10..12]`. So `## 2026-12-22 → 0.3.0` or `##
  2026-12-22 — moved` in `docs/crew-pins.md` panics inside a character
  (read from the code). That happens in `crew-pin --check`, and in the
  ticket lint of a PR that changes the ledger.

Amended 2026-12-22 (audit): the scratch folders, xtask's git and the
module catalog's types are out, the wrong `cargo locate-project` claim is
corrected, and the missed readers, date checks and `thousands` are in.

## Nick input

None.

## Scope

**In:**
- **`argv(&[&str])`** in a `#[cfg(test)] pub(crate) mod testing` of
  `crates/cli` and one of `crates/xtask`, in place of the 25 copies under
  their `src/`.
- **`crates/cli/src/tools.rs`** (`shuyi_cli::tools`, `pub(crate)`), for
  `crates/cli` only. Each caller keeps its own error wording and trimming:
  - `git(dir, args) -> Result<String, String>`, stdout untrimmed, for the
    two copies above;
  - `workspace_manifest(root) -> Option<PathBuf>`, for the three `cargo
    locate-project` calls;
  - `cargo_metadata(root, args) -> Result<Vec<u8>, String>`, for the five
    `cargo metadata` calls. Each keeps its arguments and its own struct;
  - `feed(command: &mut Command, input: Option<&[u8]>) ->
    io::Result<Output>`: it pipes stdin when there is an input, writes it
    from a thread, ignores a failed write, and always waits. The caller
    sets the environment, the folder, stdout and stderr on the `Command`
    first. The four programs above use it. `host::Ran` and the public
    `contract::lint::Ran` stay as they are.
- **One piped child**, `Piped { child: Option<Grouped>, stdin:
  Option<Box<dyn Write + Send>>, tail, copied: Option<Receiver<()>>,
  code: Option<i32> }` in `mcp/child.rs`, for `Program` and `Process`:
  - `spawn(&mut Command)`, which gives the child's stdout beside it, and
    says a missing pipe apart so each caller keeps its text;
  - a second constructor from a writer and a tail alone, for
    `Process::new`, whose signature stays (its tests pass a fake writer);
  - `write_line`, and `stopped(who)`, which keeps the exit code because
    `Program` can be asked twice.

  The stdout threads, `keep_tail`, `Process`'s early return from `state`
  and both `Drop`s stay where they are. The drops differ on purpose: the
  host is ended before its stdin closes, a forwarded server is given a
  moment after.
- **One front-matter splitter**, `front_matter(text) -> Option<(&str,
  &str)>` (the TOML and the body), in `crates/cli/src/front_matter.rs`.
  The file uses `std` alone, so xtask includes it with `#[path =
  "../../cli/src/front_matter.rs"]`, as its `main.rs` does with
  `test_exe.rs`. It skips a BOM, takes `+++` lines ended by `\n` or
  `\r\n`, and is `None` without a closing `+++`. The four callers keep
  their own errors (book's and llms' `shown:line` messages, the
  changelog's "use the whole text", the corpus's "no title").
- **One TOML string escaper** in xtask, `site_data::quoted`'s body, used
  by `changelog.rs`, `guides.rs` and `how_to.rs` in place of their
  `toml_string`.
- **One ticket's file read by its name**, beside `read_ticket_files` in
  `crates/xtask/src/tickets.rs`:
  - `ticket_ids(dir)`, from the names alone (`list_dir` and
    `ticket_ids_from_names`, already there), for `guides.rs`,
    `site_data.rs` and `work_in_progress`;
  - `ticket_file(dir, id) -> io::Result<Option<(String, String)>>`, the
    name and the text: it lists the names, matches `<id>-*.md`, takes
    the smallest name when two match (`api::done_ticket` takes the first
    in `read_dir` order today), and reads only that file.
    `api::done_ticket`, `docs_rules::ticket_text`, `footprint`'s and
    pr-size's working-tree branch call it. Each keeps the order of
    folders it tries and its own error; a wrapper that stays takes
    another name, so one function is called `ticket_file`. pr-size's
    `Tree::Head` branch reads through git and stays.
  - `pr_size::run_on` reads the ticket only when the count is over the
    limit (the only case where `judge` uses it). A branch or title that
    names no kind keeps today's error at any size.
- **One date check and one `thousands`**, in a new light module of
  xtask, `crates/xtask/src/text.rs`, for the copies above. The date check
  takes a `&str` and never slices inside a character;
  `questions.rs` keeps its trim of a trailing colon at the call.
  In `ledger.rs`, a heading whose `get(..10)` is a date is always read as
  a section's, and `heading_of` takes the rest with `strip_prefix(": ")`,
  so a wrong separator gives the existing `line N: … is not a section's
  heading` error.
- **One calendar a crate.** `history::utc_stamp` calls
  `crate::reveal::civil`. xtask's `eval/date.rs` moves to
  `crates/xtask/src/date.rs`, since `eval` isn't in the light build, and
  `conflict_report::week_of` becomes a few lines over `Date`. `Date::parse`
  refuses a month 13, which `week_of` accepts today: no commit has one.
- **One `gh` runner in xtask**, `crates/xtask/src/gh.rs`: `gh(runner,
  dir, args)` over `api::Runner`, for the calls listed above. Each keeps
  its own error text, and `pr_title`'s two their `None` when `gh` can't
  say. `api::System` reads stdout lossily, but `game_green::gh_api`
  refuses one that isn't UTF-8, and keeps refusing it: the runner says
  when stdout wasn't UTF-8 (how is the worker's choice).
- **One reader of the open PRs:** `ids::gh_open_prs` takes a `Runner` and
  a repository. `tickets peers` reads, for each repository it lists (this
  one and each `shuyi.peers.repository`), that repository's open PRs
  through it, run in that repository's worktree root with `--repo
  <slug>`. Then it reads each other PR a session names from that session's
  repository: its `prNumber` with `gh pr view <n> --repo <slug>`, or its
  branch with `gh pr list --repo <slug> --state all --head <branch>`. It
  never reads every PR.
- `pr_size::repo_of` becomes `toplevel`, and `ids::repo_of` keeps its
  name.
- **Either order with 3911:** if 3911 is done, `ticket_ids` and
  `ticket_file` check a name with its `tickets::is_ticket_id`. If not,
  use `is_four_digits` as it is (3911 renames it and moves its
  callers).
- **Either order with 3398:** if 3398 is done, use its `Workspace`
  (`crates/cli/src/workspace.rs`) and add no `workspace_manifest`; if
  not, add `workspace_manifest(root)` as planned, and 3398 replaces it.
- **Either order with 4025:** 4025 builds `Scratch` in the dev-only crate
  `crates/testkit`, which xtask's light build can use, and converts the
  scratch helpers and teardowns. If 4025 is done, this ticket's new tests
  use its `Scratch`; if not, nothing to do for scratch folders (4025 does
  them). `argv` is done here either way.
- **Either order with 4299:** if 4299 is done, nothing changes here:
  `tools` is `pub(crate)` and no `shuyi_cli::scratch` is built, so the
  public API gains nothing; if not, nothing to do (4299 narrows the
  rest).
- **Behaviour:** none for a game. Only test and tool internals change,
  and a wrong separator in the crew pin ledger is an error, not a panic.

**Out (do not do):**
- Scratch folders and test teardowns (4025 does them).
- xtask's git runners and its lists of changed files (4213 does them).
- `crates/xtask/src/modules.rs`'s own `Concerns` and `Info`: the light
  build can't read `shuyi_cli::catalog`'s, so they stay.
- xtask's process runners, `api::Runner` and `script::Runner`: they stay
  in xtask, and what other tickets plan through them doesn't change.
- `how_to.rs`'s `split_front`: it reads a skill's `---` block, not
  Zola's.
- Sharing `argv` across crates: it would need a test-support feature.
- The flag parsers themselves (3451 does them).
- The readers of a ticket id from a PR title, a branch or a ticket's
  sections, and `is_four_digits` itself (3911 does them).
- Moving pr-size and its `thousands` into `shuyi-process` (3449 does it).

**Estimated size:** about 1,200 lines changed (550 removed, 650 added,
tests included), estimated from the steps.

**Split:** past 900 lines, split off step 7 (the `gh` runner and the
open-PR reader) into a new ticket.

## Implementation steps

1. The `testing` modules with `argv`, and the 25 copies on them.
2. `crates/xtask/src/tickets.rs`: `ticket_ids` and `ticket_file`, with
   their tests, then their callers.
3. `crates/cli/src/tools.rs`: `git`, `workspace_manifest`,
   `cargo_metadata` and `feed`, each with its callers.
4. `Piped` in `mcp/child.rs`, then `Program` and `Process` on it.
5. `crates/cli/src/front_matter.rs`, its tests first, then the four
   callers. The escaper, `pub(crate)`, and the three `toml_string`s
   deleted.
6. `crates/xtask/src/date.rs`, `week_of` and `utc_stamp`. Then
   `crates/xtask/src/text.rs` with the date check and `thousands`, the
   ledger's tests first.
7. xtask's `gh.rs` and its callers; `gh_open_prs` over a `Runner`; then
   `peers.rs` on it, and `repo_of` renamed in `pr_size.rs`.
8. Build and test xtask both ways, with and without
   `--no-default-features`.

## Acceptance criteria

- [ ] `rg -n "fn args\(.*&\[&str\]\) -> Vec<String>" crates/cli/src
      crates/xtask/src` finds nothing.
- [ ] `rg -n '"locate-project"' crates/cli/src` finds `tools.rs` alone
      (with 3398 done: `mcp/forward.rs` and no `tools.rs`).
- [ ] A ledger heading with a date and then ` → `, ` — `, ` - ` or no
      separator gives the `is not a section's heading` error, with no
      panic (tests).
- [ ] `rg -n "fn is_date|fn thousands" crates/xtask/src` finds `text.rs`
      alone.
- [ ] pr-size under the limit reads no ticket file, and a bad branch or
      title fails as before (tests).
- [ ] `rg -n "wait_with_output" crates/cli/src` finds `tools.rs`, and
      `template/tests.rs`'s own.
- [ ] A program that exits before it reads its input gives its own stderr
      through `feed`, and through `speak` (tests).
- [ ] The tests of `mcp/child` and `mcp/forward` pass unchanged.
- [ ] A CRLF page's front matter is read by all four callers: the
      corpus gives its title, and the changelog strips it (tests).
- [ ] A title or description holding a newline is written as TOML that
      the `toml` crate reads back equal, in `changelog.rs`, `guides.rs`
      and `how_to.rs` (tests), and `rg -n "fn toml_string"
      crates/xtask/src` finds nothing.
- [ ] A folder where another ticket's file is not valid UTF-8 still gives
      the ticket asked for (a test). It fails today, so it proves only one
      file is read.
- [ ] `read_ticket_files` is called only where every ticket is needed:
      the lint, `tickets/release.rs`, `tickets/doubt.rs`, `changelog.rs`
      and `changes.rs`.
- [ ] `rg -l "146_097" crates` lists two files, `reveal/kit.rs` and
      xtask's `date.rs`; `utc_stamp`'s and `week_of`'s tests pass
      unchanged.
- [ ] `rg -n 'Command::new\("gh"\)' crates/xtask/src` finds nothing, `rg
      -n "state=all|--paginate" crates/xtask/src/tickets/peers.rs` finds
      nothing, and every `peers/tests.rs` case gives the same answer on
      fakes of the new calls.
- [ ] `rg -n "fn repo_of" crates/xtask/src` finds one definition.
- [ ] `cargo test -p xtask --no-default-features` passes. CI only builds
      the light xtask, so this is run by hand and said in the notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `git` with a bad argument returns the error text; `feed` with an
  input, with none, and with a program that never reads.
- Unit: `front_matter` on LF, CRLF, a BOM and a missing closing line;
  the escaper on `"`, `\`, a newline and a control character, read back
  by `toml`; `ticket_ids` skips `README.md`; `ticket_file` with an
  unreadable neighbour; `game_green`'s error when stdout isn't UTF-8.
- Unit: the date check and `thousands`; the ledger's four wrong
  separators.
- The existing tests are the regression suite.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
