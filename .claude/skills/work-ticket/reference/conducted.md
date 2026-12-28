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
- lands its own item as soon as it has reported, `shuyi-crew land`, and
  opens its PR at once with §6's body. It never waits for another item's
  PR: finished tickets run their CI side by side, and only the merge keeps
  an order (`D-2026-12-23.4`);
- stays until its PR's checks are green, fixing what fails. The PR is
  watched (`D-2026-12-28.1`), and is called ready only on
  `shuyi-crew pr <item>`'s word.

## A chat that conducts

Use Shuyi Crew's `conduct` skill at the pinned release
(`docs/crew-pins.md`). The crate doesn't ship it, so read it from Shuyi
Crew's repository at that tag:

```bash
v=$(sed -n 's/^shuyi-crew = { version = "=\([^"]*\)".*/\1/p' tools/crew/Cargo.toml)
gh api "repos/ibasho-corp/shuyi-crew/contents/studio/skills/conduct/SKILL.md?ref=v$v" --jq .content | base64 -d
```

Its `references/` files are read the same way, each at the step that
names it. `cargo xtask crew` builds the pinned `shuyi-crew` and prints
its path: that program runs the loop's commands.

The user's agent count, when they give one, is `--agents <n>` and a hard
cap on the whole task, the conductor itself and every worker's
sub-agents included; with none, the conductor's own cap holds.

The chat calls a PR ready only on `shuyi-crew pr <item>`'s word, never on
a check list of its own, and runs no merge: the user merges. A worker that
ended with its branch pushed and no PR open is the one case the chat opens
one, with the worker's body:

```bash
gh pr create --head <branch> --title "[NNNN] <title>" --body-file <worktree>/pr-body.md
```
