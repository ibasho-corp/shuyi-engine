# A failure your change didn't cause

A failure every session sees (`main` red, a gate broken by two merges)
gets one owner (ticket 3755). A failed gate's row in the summary, and
its `gate <name>:` lines on stderr (the pre-push hook's too), give each
failure's key and who fixes it:

- `fixing: <branch> (#<pr>); wait with cargo xtask fix wait <key>`:
  run `cargo xtask fix wait <key>` in the background and go on with your
  ticket; it returns with the next step (`git merge origin/main`, or
  claim it);
- `won't fix: <why>`: accepted, for a ticket or `tools/flaky.ron`;
  nothing to wait for;
- `nobody fixes it yet`: `cargo xtask fix claim <key> --why <text>`,
  then fix it. A `taken` answer (status 3) names the owner: wait.

Never ask the user who fixes it, and never fix what another holds. When
it says `the base fails too`, `origin/main` fails the same way: it is
not your change's. `cargo xtask fix who <key>` reads a claim, and
`cargo xtask fix key <gate> --from <file>` a failure's keys. The owner
ends it with `cargo xtask fix release <key> --landed <sha>` once the
fix is on `main`, or `--gave-up`. A claim is renewed by every `fix`
command and push of its branch; one left 2 hours with no open PR, or 24
hours whatever its PR, goes stale, and the next `claim` takes it over.
`wontfix` is for a flake already in `tools/flaky.ron` or a known failure
a ticket owns (its id in the reason), never for a failure `main` still
needs fixed. The commands' usage: `cargo xtask fix <subcommand> --help`.

## Whom to tell

Tell the sessions the `work-ticket` skill's §2 `tickets peers` prints to
tell, one line each: `[shuyi-fix] mine <key> on <branch>: <why>` when
you claim it (`claim` prints it), `[shuyi-fix] fixed <key> in <sha>`
when you release it. A takeover's line goes to the old owner too,
whatever `peers` prints: the session on the claim's branch (the
harness's list, its `branch` or `prNumber`); none found, the claim's ref
tells it at its next `fix` command, push or gate run. The ref is the
truth, and a message is a courtesy: a session that never got one still
finds the claim.
