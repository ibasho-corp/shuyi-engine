# Releasing

What a release publishes and how, and what to do when a publish stops
part way. Why it works this way is
[ADR-0152](adr/0152-publishing-the-engine-crates-the-workspaces-list-exact-pins.md).
The release workflow itself is 2005's.

## What a release publishes

- Every engine crate (`shuyi` and `shuyi-*`) at one version, the
  workspace's. `cargo xtask check-publish --order` lists them in the
  order they go out. Every other member is `publish = false`.
- Each engine crate's dependencies on the others are pinned exactly to
  that version, through `[workspace.dependencies]`, so a game never
  mixes two releases.
- The release workflow runs `cargo publish --workspace`, and cargo
  publishes the crates in their dependency order.
- The version and `CHANGELOG.md` change at release time only: the
  version is chosen from the `Breaking:` lines since the last tag, and
  `cargo xtask changelog` writes `CHANGELOG.md`. A ticket's PR edits
  neither.
- The changelog is per release; the change feed
  ([`change-feed.md`](change-feed.md)) is per push to `main`, published
  by each build of the site, and a release changes nothing in it.

- The prebuilt `shuyi`, on the tag's GitHub Release:
  `.github/workflows/binaries.yml` (ticket 3562) builds `crates/cli` in
  release for `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`,
  `x86_64-pc-windows-msvc` and `aarch64-apple-darwin` (Apple silicon
  alone: no Intel Macs, decision of 2026-11-29, ticket 3359; `install.sh`
  refuses an Intel Mac by name). Each archive, `shuyi-<version>-<target>.tar.gz`
  (a `.zip` on Windows), holds a folder of that name with the program,
  `LICENSE-MIT`, `LICENSE-APACHE` and its `NOTICES.txt` (`cargo xtask
  cli-notices`). `SHA256SUMS` lists every archive's sum. They are
  unsigned (Nick, 2026-11-28). The install scripts
  (`site/static/install.sh` and `install.ps1`) and `cargo binstall
  shuyi-cli` download them; then the workflow runs each script on a
  fresh runner of each OS. Its `setup (no Rust)` job takes Rust away
  from a Linux runner, installs `shuyi` with the script, runs `shuyi
  setup` (which must list Rust and change nothing) and `shuyi setup
  --yes`, then `shuyi doctor`, which must pass (ticket 3582). A pull
  request that changes the workflow, a script, `crates/cli/Cargo.toml`
  or `doctor`'s code (`crates/cli/src/contract/doctor/`) runs all of it
  but the Release.
- `gh workflow run binaries.yml --ref <branch>` makes a draft
  prerelease of the branch's commit (`v<version>-pre.<commit>`), for
  trying the archives before a release; delete it once read.

A version on crates.io can never be replaced or deleted, only yanked.

## Before a release

A release is cut from a commit that is green twice over (Nick,
2026-11-28, [`decisions.md`](decisions.md)): the game builds and passes
its tests pinned to it, and this repository's own CI passed on it.
`main` has no required checks day to day, so this is where a green
`main` is asked for.

1. **The game moves its pin to the release commit**, and its CI passes
   on its `main`. That run sets the commit status `visions-of-shuyi` to
   `success` on the commit here (the game's `engine-status` job,
   game#1426); a red run sets `failure`. Other games report the same way
   under their own context, and are printed but never waited for: which
   games are listed, and which hold a release, is
   [`tools/games.ron`](../tools/games.ron) (ticket 4241; only Visions of
   Shuyi holds, Nick's decision of 2026-11-28).
2. **`cargo xtask game-green <commit>` passes** (a tag or a branch
   works too). It reads the greens with `gh api`, so `gh` must be
   signed in (`gh auth login`, or `GH_TOKEN` in a workflow), with no
   extra scope. It names each:
   - *the games*, each of `tools/games.ron`: the newest status of its
     context is `success`. A game that holds a release (`visions-of-shuyi`)
     fails the command with none or a red one: move its pin there first.
     A game reported only (`wurmvor-idle`) prints a warning for a red or
     missing report, and the command still passes. Only an account or token
     with write access here can set a status, and the game's token is
     the one set up to; the status links the game's run;
   - *our CI*: the newest push run of `ci.yml` on the commit concluded
     `success`. `ci.yml` cancels a run when a newer push starts, so a
     release commit's run is often `cancelled`: the error gives its
     `gh run rerun <id>` command. A commit with no push run was never
     on `main`, and a release is cut from one that was.
3. **The release smoke test runs at the release commit** (Nick,
   2026-11-28: "Yes, every release"). A fresh agent session, outside
   this repository, makes the box pusher from the website's `llms.txt`
   and the `shuyi` MCP server alone; its log and grade land in
   [`evals/smoke/`](../evals/smoke/), and each miss becomes a ticket.
   The steps are the
   [`release-smoke-test`](../.claude/skills/release-smoke-test/SKILL.md)
   skill. A miss it judges a *break* is an MVP ticket in the release's
   `blocked_by`, and **the release waits until every break it filed is
   done**; a *friction* miss doesn't hold it.
4. **The agent eval runs at the release commit** before the MVP and
   before each minor or major release (Nick, 2026-12-14: "manual and as
   a release gate"; not a patch). With `main` at the release commit:
   Actions, "Agent eval", Run workflow, `runs` 3, no task (every ready
   task), or `gh workflow run agent-eval.yml --ref main -f runs=3`. It
   uses Nick's Claude subscription ([`evals/README.md`](../evals/README.md),
   *The agent runs*). Its records land on the `eval-results` branch. A
   failed check is read as the smoke test's misses are: one the engine
   causes becomes a ticket, and a break holds the release as step 3's
   do.

Until 2005 writes the release workflow, these steps are run by hand:
nothing enforces them. 2005's `release.yml` then runs step 2's command
as its first step, before `cargo publish`, and stops on a failure.
Steps 3 and 4 stay a session's work, not the workflow's: a release
ticket's `blocked_by` holds their breaks.

## A publish that stopped part way

The publish job failed after some crates went out. Some are live at the
new version and the rest are not.

1. **Read what is live.** `cargo xtask check-publish --order` prints the
   crates in publish order. For each, read its index entry
   (`https://index.crates.io/sh/uy/<crate>`, one JSON line per version)
   or its page (`https://crates.io/crates/<crate>/versions`), and write
   down which have the new version. The index can take a minute or two
   to show a crate that just went out.
2. **A failure outside the code** (the network, a rate limit, a timeout,
   the index slow to show a crate): publish the rest from the same
   commit, with one `--exclude` for each crate already live:

   ```bash
   cargo publish --workspace --locked --exclude shuyi-alloc-count --exclude shuyi-core
   ```

   Don't just run the job again. On the pinned Rust, `cargo publish
   --workspace` refuses the whole run when a version it would publish
   is already on crates.io ("crate … already exists on crates.io
   index"), before it uploads anything. It doesn't skip it. Run it from
   the release workflow with the same tag, never from a machine: the
   workflow's trusted publisher is the only credential.
3. **A failure that needs a code change** (a package that doesn't
   build, a wrong file in a package, a crate crates.io refuses):
   - Never change a version that is live.
   - Fix it on `main` with a ticket, as any change.
   - Release the next patch version of **every** engine crate from the
     fixed commit, all at one version. A crate that went out at the
     stopped version goes out again at the new one.
   - Once the new version is live, yank the stopped version of each
     crate that went out (`cargo yank --version <stopped> <crate>`),
     so no new game resolves a half set.
   - The stopped tag stays. Its GitHub release, if it exists, gets a
     note at the top: the version is incomplete and yanked, use the
     next one.
4. **What comes after the crates** waits until every crate is live: the
   GitHub release, its `llms-full.txt` and the exported packages.
5. **Never yank to undo a release that worked.** A yank doesn't remove a
   version from games that already locked it. It only keeps new
   resolves off it, and a release that went out whole has nothing to
   undo. A bad release is fixed by the next one. A security release and
   its yank follow the `security-release` skill
   ([`.claude/skills/security-release/`](../.claude/skills/security-release/SKILL.md),
   [ADR-0244](adr/0244-security-releases.md)): the fix in a draft
   advisory's private fork, the next patch of every crate, a GitHub
   advisory with a CVE, and a yank of every crate of each affected
   version.
