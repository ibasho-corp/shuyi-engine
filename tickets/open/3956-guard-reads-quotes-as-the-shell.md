---
id: "3956"
title: "The command hooks pass the ordinary commands they refuse today"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3956 — The command hooks pass the ordinary commands they refuse today

## Context

Two hooks read each shell command an agent runs, before it runs:

- the command guard, `shuyi-guard` (`crates/guard`, ticket 3741), refuses a
  forced push, a bare `git stash drop`, `git reset --hard` outside a scratch
  folder and the rest of the list in `crates/guard/src/lib.rs`. A command it
  can't read, it refuses;
- `cargo xtask pr-title --hook` (`crates/xtask/src/pr_title.rs`, 3918) checks
  the title and body of a `gh pr create` or `gh pr edit`.

They refuse commands that are fine. Each line below was fed to the built
guard as hook JSON on 2026-12-14 or 2026-12-21. None was run.

| Command | Today | Should |
| ------- | ----- | ------ |
| `grep "foo$" file.txt` | refused: "a `"` is never closed" | pass |
| `cat <<EOF` with `a$"` in its body | refused, the same | pass |
| `done < <(ls)` | refused | pass |
| `for ((i=0; i<3; i++)); do echo $i; done` | refused | pass |
| `cd <path>; git branch -m x`, neither folder with an open PR | refused | pass |
| `gh pr create --repo ibasho-corp/visions-of-shuyi --title "[ticket] 0938: …"` | refused by `pr-title` | pass |
| `echo "a$" ; git stash drop ; echo "b"` | **passed** | refused |
| `Set-Location <temp>\x && (Set-Location D:\shuyi-engine) && git reset --hard` (PowerShell) | **passed** | refused |

The last two are the same misreadings from the other side: a command that
must be refused gets through.

The causes, in the code:

- **`$` before a quote.** `double()` (`bash.rs:317`) hands every `$` to
  `dollar()` (`bash.rs:350`), which reads `$'…'` and `$"…"` as they are read
  outside quotes. Inside `"…"` and an unquoted here-doc's body, bash reads a
  plain `$`, and then the quote.
- **`<(…)` after a redirection, and `for ((…))`**, are forms the splitter
  doesn't know.
- **`cd x;`.** After it the guard calls the folder unknown, as the `cd` may
  have failed, and a branch's rename in an unknown folder is refused
  (`rules.rs`). With `cd x &&` it passes.
- **Another repository's PR.** `pr_title.rs:697` skips the body when
  `--repo` is given (`elsewhere`), but still checks the title.
- **PowerShell's location** belongs to the session, not to a group. A
  `Set-Location` inside `(…)` holds after it. The guard puts the old folder
  back.

This ticket was planned at 900 lines, with a generated corpus checked
against live shells. The audit of 2026-12-21 cut it to what agents really
type, and took in 4037.

## Nick input

None.

## Scope

**In:**
- **Bash:** `$'` and `$"` inside `"…"` and a here-doc's body are a plain
  `$`, and the quote is read by its context. `$(`, `${`, `$name` and a
  backtick still expand there.
- **Bash:** `< <(…)` and `> >(…)` are read, and the commands inside are
  judged. `for ((…; …; …))` is read as a loop's head.
- **Bash and PowerShell:** after `cd <literal>;` (and `Set-Location
  <literal>;`) a branch's rename is judged in both folders it could run in:
  the new one, and the one before. It is refused when either refuses it, and
  the refusal says to use `&&`. Every other rule keeps reading that place as
  unknown.
- **PowerShell:** a move inside `(…)` or `$(…)` holds after it. After a
  `{…}` block that moved, the folder is unknown.
- **`pr-title --hook`** gives no answer for a PR of another repository:
  neither its title nor its body is checked.
- **The test is what agents typed:** about 40 real commands the hooks
  refused and shouldn't have, collected from this machine's session
  transcripts, with paths and names made plain, and one line each on what
  they do. Beside them, the lines of the table that must be refused.

**Either order with 3971:** if 3971 is done, `pr-title --hook` reads
commands with this crate's splitters: keep the other-repository rule in what
replaced `pr_title.rs:697`; if not, 3971 keeps it when it moves the reader.

**Out (do not do):**
- A generated corpus, or a test that runs the real shells.
- `$'…'`'s hex and octal escapes, PowerShell's typographic quotes and its
  `` `u{…} `` escapes: nobody types a command that way by accident.
- New rules, or a rule that refuses less.
- The hook's speed and how it is built: 3962.

**Estimated size:** about 450 lines (code 180, tests 250, docs 20).

## Implementation steps

1. `bash.rs`: give `dollar()` the context it is read in. Add the two forms.
2. `rules.rs`: a `Place` that holds two folders after `cd <literal>;`, read
   by the rename's rule alone; and the PowerShell group.
3. `pr_title.rs`: `elsewhere` makes the hook silent.
4. Collect the refused commands: each harness keeps its transcripts under
   the user's folder. Keep no ticket text, name or secret in a fixture.
5. Write them into `crates/guard/tests/forms.rs` and
   `crates/xtask/src/pr_title/tests.rs`. `bash.rs`'s and `powershell.rs`'s
   module docs list the forms they read.

## Acceptance criteria

- [ ] Each line of the Context's table gets the answer in its last column.
- [ ] The real refused commands pass, about 40 of them, in one table that a
      new false refusal is added to.
- [ ] `cd <literal>; git branch -m x` is refused when either folder's branch
      has an open PR, and the message says to use `&&`.
- [ ] Every existing test of the guard passes unchanged, but one whose
      expectation this Scope changes, listed in the notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the table and the real commands, as hook JSON. They are this
  ticket's guard, over both splitters and both hooks.
- Unit: `$` before a quote in each context; the two-folder place.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
