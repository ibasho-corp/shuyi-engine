# ADR-0282: With the private files checked out, a gate's output is withheld, and a failure names only what failed

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 3784, 3407, 2595
- **Extends:** ADR-0111 §5 (the gates' log is public); ADR-0130 §1 (the log, beside artifacts and caches)
- **Governs:** `templates/shuyi-default/base/scripts/gate.sh`,
  `templates/shuyi-default/base/.github/workflows/ci.yml`

## Context

A game with private files checks them out before its gates, and a
public repository's logs are anyone's. `check-leaks` names places only,
but a failing `cargo test` prints values and frames, `check` a message
that quotes the file, and `verify` the value found and the frame as
text. So an ordinary regression could publish private writing. A gate
added later, or a new line in a tool's answer, would do the same.

## Decision

1. The base's `ci.yml` runs every gate that reads the game's files
   (`cargo test`, `shuyi verify`, `check`, `check --target all`,
   `check-keys`, `lint`) as `bash scripts/gate.sh <command>`.
2. Without `private/files/` (a game with no private files, a fork's or
   Dependabot's pull request) the script runs the command as it is.
3. With it, the script sends the command's stdout and stderr to a
   temporary folder, deletes it when it ends, and prints only what it
   picks out, keeping the command's exit status. It picks, never
   removes, so what it doesn't know stays out of the log:
   - `cargo test`: the failed tests' names, and the binary to rerun;
   - a `shuyi` operation, asked for `--json`: the problem's code, the
     failed scenarios' names, each error's and finding's code, file and
     line, and each target error's target, check and setting. Never a
     message, a value or a frame;
   - `check-keys`: each file and line.
4. `cargo fmt`, `clippy` and `check-leaks` run bare: the first two print
   only the code, which is public, and the last names places only.
5. Two guards. `no_gate_prints_the_private_files` (the `new` tests)
   fails a `cargo` step of the game's `ci.yml` after the checkout that
   isn't one of those three and doesn't run through the script. The
   `templates` job lays a marker in a private file, breaks a test, a
   scenario and `check` on it, and fails if the script's output holds it.

## Consequences

- A failure on a keyed run says less: its author runs the gate on their
  own machine, with the private files, to see why.
- Warnings of a passing gate aren't shown on such a run.
- The names of files, tests and scenarios are still public. A game
  keeps secrets out of them, as out of its file names today.
- A game made before this keeps its old `ci.yml`.
- The engine's reusable workflows that check the files out
  (`playtest.yml`, `export.yml`, `mutants.yml`) are not covered here.

## Alternatives considered

- **Redact inside `shuyi`** (a `--private-run` mode): a panic in the
  game's own tool program, or `cargo test`, would still print. A mode
  every tool must honour is one a new tool forgets.
- **Replace the private strings in the output** — a frame wraps and
  cuts them, and a value can be a number or a part of a line.
- **Upload the full output as an artifact** — a public repository's
  artifacts are anyone's (ADR-0130).
- **Keep the file on the runner** — the runner is thrown away with the
  job, so nobody reads it.
