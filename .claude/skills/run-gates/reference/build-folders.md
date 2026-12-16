# The build folders: compression, seeding and the trim

The post-checkout hook, `scripts/git-hooks/post-checkout`, runs on
`git worktree add` (and a clone), on Windows only: it creates `target/`
and marks it compressed (`compact /c /s:target /i`), so every file a
build writes there is stored about half its size; a branch switch does
nothing, and it never fails the checkout. A full `cargo xtask gates` run
on Windows, not on CI, compresses a `target/` that lacks the attribute
first, saying so (minutes on a large folder, once); a failure there is a
warning, not a failed gate. `--fast` and `--list` skip it.

A new worktree's first build can start from a warm one: `cargo xtask
seed-target --into <worktree>`, run in the warm worktree (the
`work-ticket` skill's §2 has the commands; ticket 2078). It fills only
`target/debug/`, in the cargo layout the warm worktree was last built in
(the pinned Rust's `build/<package>/<hash>/`, or an older cargo's `deps`,
`build` and `.fingerprint`, ticket 3461): third-party output
hard-linked, the files cargo rewrites in place copied with their times,
and no fingerprint of a workspace crate, so each of those builds fresh
with its own worktree's paths. Never share a `target/` between worktrees
another way (`CARGO_TARGET_DIR`, `build-dir`, a junction): workspace
crates hash the same in every worktree, so one would test another's code.

On Windows the post-checkout hook seeds a new worktree itself, after the
compression (ticket 3982): it runs the main checkout's already built
`target/debug/xtask.exe seed-target --keep-lock --into <the new
worktree>` (never `cargo xtask`, which could start a build), before the
session's MCP server starts its first build there. It writes the
outcome in `target/.shuyi-seed`: `seeded`, or `not seeded: <why>` (the
seed's first `error: ` line, `exited <code>`, or `no donor program`).
`--keep-lock` changes nothing but makes a donor program older than it
refuse before running: the seed's `cargo metadata` runs with `--locked`,
so it never rewrites the donor's `Cargo.lock`. A donor whose `target/`
has no third-party units left (cleaned, or trimmed) fails the seed:
`nothing to seed`.

The gates build in these target folders (ticket 2074):

| Folder | What builds there | Incremental cache |
| --- | --- | --- |
| `target/` | the workspace, and `shuyi new` for the skill examples | on: the edit loop is about twice as fast with it |
| `target/process` | the light xtask, `cargo xtask-process` (ADR-0236) | on; the seed and the trim don't reach it yet (4214) |
| `target/gates/games` | the `templates` gate's demo games | off |
| `target/tutorial` | the tutorial tries' renderer | off, unless `CARGO_TARGET_DIR` is set |
| `target/skill-examples-build` | the skill examples' games | off, unless `CARGO_TARGET_DIR` is set |
| `target/compile-times/timed/target` | the timed game | on, as a real game builds |

The games of the last four are made fresh each run and never edited, so
an incremental cache there only costs disk (about half of each folder).
`CARGO_INCREMENTAL` is part of each unit's hash: never set it for one
command in a folder another command writes to, or every unit builds a
second copy. A `CARGO_TARGET_DIR` from the environment is left as it is.

A passing full run, locally (not with `CI` set), ends with `cargo xtask
trim-targets` with its defaults, in one line on stderr (ticket 2076,
[ADR-0121](../../../../docs/adr/0121-a-worktrees-build-output-kept-compressed-and-trimmed.md)):
in every other worktree of the repository (Claude Code's, Codex's,
any) with no build in 3 days and no cargo running, it deletes the
`incremental/` of each profile folder of `target/`, `target/gates/games`,
`target/tutorial` and `target/skill-examples*`. The next build there is
still Fresh; only its first edit is slower. It never removes a worktree,
never touches this one, and never fails the gates. A passing `--fast`
run (the pre-push hook's) starts the same trim too, at most once a day
and in the background, never waited for: over about a hundred worktrees
it takes most of a minute (ticket 3545,
[ADR-0167](../../../../docs/adr/0167-the-trim-after-fast-gates-once-a-day-in-the-background.md)).
Its line says it started, or that it ran in the last day; starting it
costs about a second, once a day. Its output is in `shuyi-trim/last.log`
under the repository's common `.git` folder;
deleting `shuyi-trim/stamp` there makes the next run start it again.
`SHUYI_NO_TRIM=1` turns both off; `--list` never trims. Run it alone with
`--dry-run` to see each worktree's `target/` size and what it would
delete, `--idle-days N`, `--merged` to empty all of `target/` of an
idle worktree whose branch (with commits of its own) or PR is merged, and `--stale-hashes` to
delete, in those profile folders (`deps/`, or a unit's folder in
`build/<package>/`), the older hashes of a crate
not read in the N days before the worktree's last build (ticket 2092,
[ADR-0123](../../../../docs/adr/0123-stale-hashes-in-deps-read-by-last-access-against-the-last-build.md);
skipped, and said, where Windows doesn't update last access). Git Bash's
`ls -l`, `du` and `find` over a `target/` refresh its last access, and the
trim then finds less there.
