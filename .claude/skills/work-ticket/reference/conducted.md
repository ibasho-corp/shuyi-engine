# Conducted work

Rule 1 holds per worker (`AGENTS.md`, `D-2026-11-28.40`): each worker
works one ticket, one branch, one PR, and one chat may conduct several
through Shuyi Crew's conductor (ticket 3777).

## A worker the conductor started

Its prompt opens with `/work-ticket <NNNN>`, then Shuyi Crew's
`context` pack for it, then the conductor's brief. It:

- works the ticket it was given and skips the rest of §1: the
  conductor's `plan` already found it ready and apart from the other
  runs;
- skips §2's new branch and rename: the brief names its worktree and
  its branch `t<NNNN>-<slug>`, made and started (`shuyi-crew journal
  start`) before the launch. §2's seed and its messages to the other
  sessions still hold;
- works §0 and §2 to §5 as any session does, and the brief's lines win
  where they speak (its sub-agents, `shuyi-crew problem`, its report);
- pushes nothing and opens no PR: it leaves its report and §6's body
  (`<worktree>/pr-body.md`, uncommitted) for the conductor, whose
  `shuyi-crew land` pushes the branch.

## A chat that conducts

Use Shuyi Crew's `conduct` skill at the pinned release
(`docs/crew-pins.md`). The crate doesn't ship it, so read it from Shuyi
Crew's repository at that tag:

```bash
v=$(sed -n 's/^shuyi-crew = { version = "=\([^"]*\)".*/\1/p' crates/xtask/Cargo.toml)
gh api "repos/ibasho-corp/shuyi-crew/contents/.claude/skills/conduct/SKILL.md?ref=v$v" --jq .content | base64 -d
```

Its `references/` files are read the same way, each at the step that
names it. `cargo xtask crew` builds the pinned `shuyi-crew` and prints
its path: that program runs the loop's commands.

The user's agent count, when they give one, is `--agents <n>` and a hard
cap on the whole task, the conductor itself and every worker's
sub-agents included; with none, the conductor's own cap holds.

After a `land` that pushed a branch, the chat opens its PR as §6 says,
with the worker's body:

```bash
gh pr create --head <branch> --title "[NNNN] <title>" --body-file <worktree>/pr-body.md
```
