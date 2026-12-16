---
id: "3956"
title: "The command guard reads every quoting form as bash and PowerShell do, `$\"` and `$'` inside double quotes included, and a PowerShell group keeps its `Set-Location`"
type: bug
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3956 — The command guard reads quotes as the shells do

## Context

The command guard, `shuyi-guard` (`crates/guard`, ticket 3741), reads
every shell command an agent runs and refuses a forced push, a bare
`git stash pop`/`drop`/`clear`, `git reset --hard` or `git clean -f`
outside a scratch folder, and the rest of the list in its crate doc
(`crates/guard/src/lib.rs`). It reads the command with its own splitters,
`crates/guard/src/bash.rs` and `crates/guard/src/powershell.rs`, and
"what it can't read is an error: the guard then refuses, never passes"
(`bash.rs`'s module doc). Where a splitter reads a command differently
from the shell, it can pass what the shell runs as a refused command.

The retro of PRs #838–#941 (2026-12-14) found one such misreading, and
this ticket's checks found more. Each line below was fed to the built
guard (`target/guard/debug/shuyi-guard.exe`, built from
`crates/guard` as of 8817ad49b, the last commit to change it) as hook
JSON on stdin; none of the commands was run.

| Command | Guard | What the shell runs |
| ------- | ----- | ------------------- |
| `echo "a" ; git stash drop ; echo "b"` | exit 2, refused | `git stash drop` |
| `echo "a$" ; git stash drop ; echo "b"` (Bash) | **exit 0, passed** | `git stash drop` |
| `echo "a$'" ; git stash drop ; echo "'b"` (Bash) | **exit 0, passed** | `git stash drop` |
| `$'\x67it' stash drop` (Bash) | **exit 0, passed** | `git stash drop` |
| `g$'\151't stash drop` (Bash) | **exit 0, passed** | `git stash drop` |
| `git stash ‘drop’` (PowerShell) | **exit 0, passed** | `git stash drop` |
| `git reset “--hard”` (PowerShell) | **exit 0, passed** | `git reset --hard` |
| ``& "gi`u{74}" stash drop`` (PowerShell) | **exit 0, passed** | `git stash drop` |
| ``git stash "dr`u{6f}p"`` (PowerShell) | **exit 0, passed** | `git stash drop` |
| `Set-Location <temp>\x && (Set-Location D:\shuyi-engine) && git reset --hard` (PowerShell, cwd the repository) | **exit 0, passed** | `git reset --hard` in the repository |
| `grep "foo$" file.txt` (Bash) | exit 2, refused: "a `"` is never closed" | a harmless `grep` |
| `cat <<EOF` / `a$"` / `EOF` / `echo hi` (Bash) | exit 2, refused: "a `"` is never closed" | a harmless `cat` and `echo` |

What the shells do was checked the same day: `printf '%s\n' $'\x67it'
g$'\151't "a$'" "a$"` in Git Bash prints `git`, `git`, `a$'`, `a$`;
PowerShell 7.7.1 reads `‘drop’`, `“drop”`, `„drop”`, ``"gi`u{74}"`` and
the bare word ``gi`u{74}`` as `drop`, `drop`, `drop`, `git`, `git`; and
`(Set-Location $env:USERPROFILE) && (Get-Location).Path` prints the
user's folder: a location set inside parentheses holds after them.
(The guard refused this ticket's own probe command too, a third false
refusal, `a `$'` is never closed`, when the probe was typed inline.)

The causes, in the code:

- **Bash, `$` inside double quotes and here-doc bodies.** `double()`
  (`bash.rs:317`) hands every `$` to `dollar()` (`bash.rs:337`), which
  reads `$'…'` (`bash.rs:378`) and `$"…"` (`bash.rs:396-399`) as they
  are read unquoted. Inside `"…"` and an unquoted here-doc's body, bash
  reads `$'` and `$"` as a plain `$` followed by the quote: `$"` there
  closes the string. `double(…, heredoc: true)` reads here-doc bodies,
  so they misread the same way.
- **Bash, `$'…'`'s escapes.** `dollar()`'s `$'…'` branch decodes only
  `\n` and `\t`; any other escape becomes its letter (`\x67` is `x67`).
  Bash decodes `\a \b \e \E \f \n \r \t \v \\ \' \" \? \nnn \xHH
  \uHHHH \UHHHHHHHH \cX`.
- **PowerShell, typographic quotes.** `word()` (`powershell.rs:288`)
  reads only `'` and `"` as quotes. PowerShell also reads `‘ ’ ‚ ‛`
  (U+2018–U+201B) as single quotes and `“ ” „` (U+201C–U+201E) as
  double ones. `crates/xtask/src/pr_title.rs`'s reader knows this already
  and goes silent on them (its `tokens` doc).
- **PowerShell, backtick escapes.** In a word and inside `"…"`,
  `powershell.rs:312` and `:386` push the escaped letter itself.
  PowerShell decodes `` `0 `a `b `e `f `n `r `t `v `` and `` `u{X} ``
  there, so ``gi`u{74}`` is `git`.
- **PowerShell, a group's location.** `group()` (`powershell.rs:279`)
  pushes `Item::Push`/`Item::Pop` around every group, and the rules'
  `Walk::items` (`crates/guard/src/rules.rs`) restores the place at the
  `Pop`, as for a bash subshell. PowerShell's location belongs to the
  session, not a scope: a `Set-Location` inside `(…)`, `$(…)` or a
  script block holds after it.

**The last time it was fixed.** Never: `tickets/done` holds no guard
quoting fix, and `git log -- crates/guard` has two commits, 3741's (#841)
and 3939's (#882). 3741's tests (`crates/guard/tests/forms.rs`, the
splitters' unit tests) have no `$"`, no `$'` inside double quotes, no
escape beyond `\n` and `\t`, and no typographic quote. So this is the
first fix, and it fixes the class: every place where a splitter's
reading of a word or of a location differs from its shell's, held by a
test that compares the splitter with the shell itself.

Rule 14 (`AGENTS.md`): the fix covers the class and leaves a guard that
fails when it comes back.

## Nick input

None.

## Scope

**In:**
- **Bash** (`crates/guard/src/bash.rs`):
  - inside `"…"` and an unquoted here-doc's body, `$'` and `$"` are a
    literal `$` and the quote is read by the context (closing `"…"`, or
    text in a body); `$(`, `${`, `$name` and `` ` `` still expand;
  - `$'…'` decodes every escape bash does (the list above, with bash's
    digit counts: `\nnn` one to three octal digits, `\xH` one or two
    hex, `\u` up to four, `\U` up to eight), so a word built from
    escapes is read as the word bash runs. An escape whose result isn't
    a Unicode scalar value, or is a NUL (which ends the word in bash) or
    a lone byte past `\x7f` (not UTF-8 alone), makes the word
    `Part::Sub` (only known when it runs), never a guess;
  - a here-doc delimiter written `$'EOF'` or `$"EOF"` is read as bash
    reads it (`unquote`, `bash.rs:573`).
- **PowerShell** (`crates/guard/src/powershell.rs`):
  - `‘ ’ ‚ ‛` open and close a single-quoted string and `“ ” „` a
    double-quoted one, each closing on any of its kind, as PowerShell
    does; a doubled one inside is one quote, as `''` and `""` are;
  - the backtick escapes `` `0 `a `b `e `f `n `r `t `v `` and
    `` `u{X} `` are decoded in a bare word and inside double quotes,
    and in a `@"…"@` here-string's body; any other `` `c `` is `c`;
  - a location move inside a group holds after it: inside `(…)` and
    `$(…)`, which always run, the place is where the move left it;
    inside a script block or a statement's block (`{…}`), which may
    not run, the place is unknown after it. Only a new process
    (`pwsh -Command`, `Start-Process`, `Start-Job`) keeps its own
    location, and the rules already read those as nested commands.
- **The guard, for the class:** a test that compares each splitter with
  its shell over a corpus of quoting cases:
  - a **hand-written corpus** in `crates/guard/tests/quoting.rs`: each
    case a command line, its shell, and the simple commands the shell
    runs, each a list of words, `Some("text")` for a literal word and
    `None` for one only known when it runs (`Part::Var`, `Part::Sub`;
    the oracle compares only the literal ones), one row per quoting form and
    context: unquoted, `'…'`, `"…"`, `$'…'`, `$"…"`, a backslash in each,
    a backtick inside `"…"`, here-docs with quoted and unquoted
    delimiters; and for PowerShell `'…'`, `"…"`, each typographic quote,
    each backtick escape, `@'…'@` and `@"…"@`;
  - a **generated corpus** beside it: each special sequence (`$"`, `$'`,
    `$`, `\`, `\$`, `` ` ``, `'`, `"`, `''`, `""`, and the typographic
    quotes for PowerShell) placed in each context, followed by
    `; git stash drop` (PowerShell: `; git stash drop` too). For each
    case, the splitter either reads exactly the commands the shell runs
    or errors; an error on a case the shell reads counts as a false
    refusal;
  - **the oracle:** the expected rows are checked against the real
    shells by a second test. Bash: one `bash --noprofile --norc` run
    over a script that defines a recording function for every program
    the corpus names and `command_not_found_handle` (functions run
    before builtins, so nothing else runs), with the environment
    cleared but `PATH` and `LC_ALL=C.UTF-8` (bash decodes `\u` by the
    locale); it writes each command's words to stdout, NUL-separated,
    with a record mark between cases (never a file: Git Bash rewrites
    paths), and the test compares. Cases `bash -n` rejects are left out
    of the comparison. PowerShell: `pwsh -NoProfile -NonInteractive`
    parses each case with
    `[System.Management.Automation.Language.Parser]::ParseInput` and
    prints one JSON line per `CommandAst`: its name, and each argument's
    value when it is a `StringConstantExpressionAst` or an
    `ExpandableStringExpressionAst` with no nested expression, else
    `null`. That parses only and runs nothing. Where the oracle and a
    row disagree, the oracle is right (the typographic quotes' closing
    rule included) and the row and the splitter are fixed;
  - the oracle test fails when `bash` or `pwsh` is missing and the
    `CI` variable is set; elsewhere it prints that it was skipped.
    GitHub's Linux, Windows and macOS runners have both, and so does
    Nick's machine (Git Bash, PowerShell 7). The hand-written table's
    test needs neither and runs everywhere.
- The guard's location rule for PowerShell groups gets a case in
  `crates/guard/tests/rules.rs`: the `Set-Location` line in the
  Context is refused, and `Set-Location <temp>\x && git reset --hard`
  still passes.
- `crates/guard/src/bash.rs`'s and `powershell.rs`'s module docs say
  which forms they read and that the corpus test holds them to their
  shell.

**Either order with 3971:** if 3971 is done, `pr-title --hook` reads
commands with this crate's splitters: remove its silence on a
typographic quote (`crates/xtask/src/pr_title.rs`, added by 3971 to
wait for this ticket) and run `cargo test -p xtask pr_title`; if not,
nothing to do (3971 reads this ticket's state when it lands).

**Either order with 4037:** if 4037 is done, add this ticket's quoting
forms (`$"…"`, `$'…'`) as spellings of the path in its worktree
property's generator; if not, nothing to do (4037 generates them when
it lands).

**Out (do not do):**
- New rules, or a change to what the rules refuse: only how a command
  is read changes.
- Reading a script file a command runs (`bash x.sh`), which the guard
  doesn't read today (3741's notes).
- The hook's speed and how it is built: 3962.
- `cmd.exe`'s quoting: no harness hands the guard a `cmd` command.

**Estimated size:** about 900 lines (code 200, tests and the corpus
650, docs 50).

## Implementation steps

1. `bash.rs`: give `dollar()` the context it is read in (unquoted,
   double-quoted, here-doc body); in the last two, `$'` and `$"` push a
   `$` and return without reading the quote. Decode `$'…'`'s escapes in
   a function of its own, with a unit test per escape. Fix `unquote` for
   `$'…'` and `$"…"` delimiters.
2. `powershell.rs`: a `fn quote_kind(c: char) -> Option<Quote>` that
   `word()`, `single()`, `double()` and `here_string()` share, for the
   ASCII and the typographic quotes; a `fn escape(c) -> …` for the
   backtick escapes, used in `word()` and `double()`.
3. The PowerShell location rule: in `crates/guard/src/words.rs`, a
   new item `Item::Enter(Runs)`, `Runs::Always` for `(…)`, `$(…)` and
   `@(…)` and `Runs::Maybe` for any `{…}`, closed by the same
   `Item::Pop`; `Item::Push` stays the bash subshell's, with today's
   restore. The PowerShell splitter emits `Enter` instead of `Push`.
   `Walk::items` keeps the place at the `Pop` of an `Always` group, and
   sets it to `Place::Unknown` at the `Pop` of a `Maybe` group whose
   commands moved it (`Place` and `moved` exist in `rules.rs` already).
   Every `match` on `Item` handles the new variant.
4. `crates/guard/tests/quoting.rs`: the hand-written table and the
   generated corpus, compared with `shuyi_guard::bash::split` and
   `shuyi_guard::powershell::split`.
5. The oracle test (bash recorder script, `pwsh` parser), run once per
   shell over all cases in one process each, so the test takes seconds.
6. The rules case for the PowerShell location (step 3), and the
   Context's table as hook JSON in `crates/guard/tests/forms.rs`: each
   passed line now refused, the two false refusals now passed.
7. The module docs.

## Acceptance criteria

- [ ] Each line of the Context's table that passed is refused, with
      the same refusal as its plain form (`git stash drop`, `git reset
      --hard`).
- [ ] `grep "foo$" file.txt` and the here-doc whose body holds `a$"`
      pass.
- [ ] The hand-written corpus test passes: every case reads as its
      table row says, in both shells.
- [ ] The generated corpus has no case where a splitter reads commands
      other than its shell's, and no false refusal of a case its shell
      reads.
- [ ] The oracle test passes against Git Bash and PowerShell 7 on
      Nick's machine and on CI's Linux and Windows test jobs, and fails
      when a row of the table is changed to a wrong reading (checked
      once by hand, said in the notes).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `$'…'`'s escape decoder, one case per escape; PowerShell's
  quote kinds and backtick escapes.
- Corpus: the hand-written table and the generated cross product
  (`crates/guard/tests/quoting.rs`), and the oracle test against bash
  and `pwsh`.
- Integration: the Context's table as hook JSON (`tests/forms.rs`) and
  the PowerShell location case (`tests/rules.rs`).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
