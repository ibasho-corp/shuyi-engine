# The hooks, the work-in-progress push and the command guard

Read this when a hook or the guard refuses something, or when a change
adds a hook.

Set git's hooks up once per clone (`scripts/setup-linux.sh` does it on
Linux, unless the clone has hooks of its own, which it keeps and names):

```bash
git config core.hooksPath scripts/git-hooks
```

Git runs them, whatever the harness:

- **pre-push** (`scripts/git-hooks/pre-push`) refuses a forced update of
  any branch and the deletion of `main` (ticket 3741), renews this
  branch's claims on shared failures (`cargo xtask-process fix renew`,
  ticket 3755), then runs `cargo xtask gates --fast` and `cargo
  xtask-process check-merges` over what each ref pushes, and refuses the
  push when one fails, naming each failure's key and who fixes it
  (`run-gates`, *A failure your change didn't cause*). On a branch that
  names no ticket it then notes the titles the PR may take (`cargo
  xtask-process pr-title --note`, ticket 3918).
- **post-commit** (`scripts/git-hooks/post-commit`) runs `cargo
  xtask-process mend-merges` after each merge commit: a merge that changes more than
  resolving its parents is split into the merge alone and a commit of its
  own changes, with the same files, among commits no remote has yet
  (ticket 3532), so a merge of `main` never needs a force-push or a new
  PR. If the pre-push hook refuses a merge anyway, run `cargo xtask
  mend-merges` and push again; never force-push.
- **post-checkout**, on Windows, compresses a new worktree's `target/`
  and seeds it from the main checkout's (ticket 3982;
  [the build folders](build-folders.md), which also say how a passing
  gates run trims the idle worktrees' caches).

`cargo xtask-process` is the light build of xtask (ADR-0236): every
command but those `crates/xtask/src/usage.txt` marks `| engine`, which
it refuses with exit 2 and the `cargo xtask` command to run, built in
`target/process` with none of the engine's crates. The hooks, Claude
Code's `pr-size --hook` and `pr-title --hook`, and `shuyi-crew.ron` run
it; `cargo xtask` runs every command.

On a `tNNNN-…` branch the hook's ticket lint reads the ticket from the
branch, as CI does: until the ticket is in `tickets/done/`, a push is
refused. Archive the ticket first (the `work-ticket` skill, §5), or push
a work-in-progress with `SHUYI_WIP_PUSH=1 git push`. In PowerShell the
flag is cleared after the push, so a later one doesn't inherit it, and a
failed push still fails:

```powershell
$env:SHUYI_WIP_PUSH = '1'; try { git push } finally { Remove-Item Env:SHUYI_WIP_PUSH }; if ($LASTEXITCODE) { throw "git push failed ($LASTEXITCODE)" }
```

Every gate still runs, and the ticket lint skips only its check that the
ticket is done (`gates --fast --wip`, ticket 3741), which CI keeps. Never `--no-verify`: the command guard
refuses it, and it would skip the pre-push hook's refusal of a forced
update too.

The command guard, `shuyi-guard` (`crates/guard`, ticket 3741; its crate
doc lists what it refuses), reads each shell command an agent runs, before
it runs. Claude Code (`.claude/settings.json`), Codex (`.codex/config.toml`,
once the project is trusted) and Cursor (`.cursor/hooks.json`) run it
through `scripts/guard-hook.sh`, which refuses the command too when the
guard can't build or run. Not covered: a bare MCP client or any harness
without a pre-tool hook that can refuse a shell call, and a session with
its hooks off (Claude Code's `disableAllHooks` or `--bare`, Codex's
`[features] hooks = false` or an untrusted project). There only the
pre-push hook's refusal of a forced update holds, and `--no-verify` skips
even that: `AGENTS.md`, *Environment*, lists the rules kept by hand.
