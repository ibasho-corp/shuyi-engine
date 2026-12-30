# Releasing

What a release publishes and how, and what to do when a publish stops
part way. Why it works this way is
[ADR-0152](adr/0152-publishing-the-engine-crates-the-workspaces-list-exact-pins.md).
The workflow is `.github/workflows/release.yml`
([ADR-0251](adr/0251-the-release-workflow.md)), below.

## What a release publishes

- Every engine crate (`shuyi` and `shuyi-*`) at one version, the
  workspace's. `cargo xtask check-publish --order` lists them in the
  order they go out. Every other member is `publish = false`.
- Each engine crate's dependencies on the others are pinned exactly to
  that version, through `[workspace.dependencies]`, so a game never
  mixes two releases.
- The release workflow runs `cargo publish --workspace --locked`, and cargo
  publishes the crates in their dependency order.
- A package holds only its crate's folder. What `shuyi-cli` embeds from
  outside it (the template, the skill pack, the docs) is copied into
  `crates/cli/.package/` by `cargo xtask package-files`, before anything
  packages the crates; git ignores the copies. The same command copies the
  module catalog into `crates/shuyi/.package/`, for `shuyi modules` and
  `shuyi add` on a game that has no checkout (ADR-0261).
- The version and `CHANGELOG.md` change at release time only, and
  `cargo xtask changelog` writes `CHANGELOG.md`. A ticket's PR edits
  neither; the release's PR raises the version (*Before a release*,
  step 1). Before 1.0, a break or a new feature since the last tag makes
  a minor release, and bug fixes alone a patch
  ([ADR-0264](adr/0264-a-new-feature-is-a-minor-release.md)): `cargo xtask
  check-publish --bump` prints the next version and the tickets that make
  it so. Nick can count a feature as a fix (`D-2026-12-26.2`), never a
  break.
- `CHANGELOG.md` is a file of the GitHub Release, not of the repository:
  the workflow writes it from the tags and the history. The Release's
  text (`cargo xtask changelog --format keep-a-changelog --release
  <X.Y.Z>`, [ADR-0262](adr/0262-a-releases-text-says-what-it-is.md)) is
  the tag's introduction (`site/content/news/intro/vX.Y.Z.md`), if there
  is one, then the install lines, the archives by system and the News
  post's link, then its section of the tag's version; the first release
  has the count of its tickets for that section. It is cut at 120,000
  bytes with a line naming the file, as GitHub refuses a text over 125,000
  characters. A missing introduction is a warning in the `docs` job and
  stops nothing.
- The changelog is per release; the change feed
  ([`change-feed.md`](change-feed.md)) is per push to `main`, published
  by each build of the site. A release adds one thing to it: the `tag` of
  its commit, which the next build fills in (ADR-0256), and a game on the
  released crates finds its version only by that. A tag starts no build,
  so **once the release is public, run `gh workflow run pages.yml`**.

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
  fresh runner of each OS, and the installed `shuyi` makes a game there. It
  must be on the engine the build is
  ([ADR-0261](adr/0261-a-game-on-the-engine-from-crates-io.md)): the
  version and the commit for a tag, else `main`
  (`scripts/check-new-game.sh`). Its `setup (no Rust)` job takes Rust away
  from a Linux runner, installs `shuyi` with the script, runs `shuyi
  setup` (which must list Rust and change nothing) and `shuyi setup
  --yes`, then `shuyi doctor`, which must pass (ticket 3582).
  `release.yml` calls it; no push starts it. A pull
  request that changes the workflow, a script, `crates/cli`'s `Cargo.toml`
  or build script, or `doctor`'s code (`crates/cli/src/contract/doctor/`)
  runs all of it but the Release, on the form a tag gets.
- `gh workflow run binaries.yml --ref <branch>` makes a draft
  prerelease of the branch's commit (`v<version>-pre.<commit>`), for
  trying the archives before a release; delete it once read. With `-f
  released=true` its `shuyi` is built as a tag's is; `release.yml`'s
  rehearsal always asks for that.
- Hello, Grid's packages, also on the Release: one for each entry of
  `cargo shuyi export --plan` that CI builds, through `export.yml`. Their
  debug files stay out.
- `llms-full.txt`, Learn as it was at the tag. The site's next build
  copies the newest release's of each minor version to
  `/v<x.y>/llms-full.txt` (`site/fetch-released-docs.sh`), and `llms.txt`
  lists it. A release without the file is skipped with a notice, and one
  whose file `release.yml` didn't attest for the tag fails the build. No
  release starts that build: `gh workflow run pages.yml` does (the step
  above, for the change feed's tag too), or the next push to `main`.

A version on crates.io can never be replaced or deleted, only yanked.

## What the workflow does

A pushed tag `vX.Y.Z` runs `release.yml`. A failure stops it there:

1. `plan` runs `cargo xtask game-green` on the commit and `cargo xtask
   check-install --release` on its texts, then checks that the tag is `v`
   and the workspace's version, and that a patch holds no break (`cargo
   xtask check-publish --bump`, which only warns of a new feature in one).
   `gates` checks what can go
   red after `main`'s CI was green: the advisories (`cargo deny`) and the
   crates' names on crates.io. Every other gate ran in that CI, which
   `game-green` requires. `release-api` runs step 7's check, and a
   refusal stops the run before anything is attested (a warning in a
   rehearsal).
2. The files are built from nothing, with no cache, and `package` runs
   `cargo publish --dry-run`, which compiles every crate from its own
   package. `draft` writes one `SHA256SUMS`, attests every
   file it lists, and uploads them to a draft. Anyone can check a file:
   `gh attestation verify <file> --repo ibasho-corp/shuyi-engine`.
3. `publish` waits for the `release` environment's reviewer, gets a
   short-lived token through crates.io's trusted publishing, and uploads
   the crates `package` compiled. It compiles nothing beside the token. No
   crates.io token is stored.
4. `public` checks that the draft still holds the attested files, then
   makes it public. `installs` runs both install scripts and `cargo
   binstall --dry-run` against it. On Linux it also installs `shuyi-cli`
   from crates.io, makes a game with it, builds that game from crates.io and
   runs `check`, `modules` and `add` there.

No file of a release is replaced: a run that finds a release or a draft
of its name fails. When a run stopped:

- **In `draft`:** delete the part of a draft it left, if any (`gh release
  delete <tag>`, which leaves the tag), then run the failed jobs again
  (`gh run rerun <id> --failed`).
- **After `draft`:** keep the draft, and run the failed jobs again. They
  don't make another one.
- **The draft is gone, or `public` says its files aren't the attested
  ones:** delete what is left of it, then run every job again (`gh run
  rerun <id>`). It makes a new draft, and `publish` leaves out the crates
  that are out already.

## Rehearsing a release

`gh workflow run release.yml --ref <branch>` runs the same jobs up to the
draft on the branch's commit, and can't publish: `publish` runs on a
pushed tag alone. A commit that isn't green is a warning. The draft is
named `v<version>-pre.<commit>`. Read it (`gh release view <name>`), check
an archive's attestation, then delete it (`gh release delete <name>`). The
attestations stay, in GitHub's list and Sigstore's public log: they name
the files and their digests.

## A bug a release named

A bug that a release's public text names holds the next release while its
ticket is open (ticket 4730). An introduction lists the ticket of each bug
it speaks of in its front matter (`[extra]`, `bugs = ["NNNN"]`, or `[]`);
a shipped page (a crate's README or docs, a skill) names one with a hidden
`known-bug: NNNN` line. A release's ticket is titled `Release X.Y.Z: …`:
the ticket lint wants each such open bug in its `blocked_by`, and `cargo
xtask check-publish --bump` refuses the tag while one is open. Only Nick
lets one go, for one version: `**Ships without:** NNNN in X.Y.Z.`

## Before a release

A release is cut from a commit that is green twice over (Nick,
2026-11-28, [`decisions.md`](decisions.md)): the game builds and passes
its tests on it, and this repository's own CI passed on it.
`main` has no required checks day to day, so this is where a green
`main` is asked for.

1. **Raise the version**, in the release's pull request, never in a
   ticket's. The first release needed none: the workspace said 0.1.0.
   The number is the one `cargo xtask check-publish --bump` prints
   ([ADR-0264](adr/0264-a-new-feature-is-a-minor-release.md)):

   ```bash
   cargo xtask set-version <X.Y.Z>
   SHUYI_BLESS=1 cargo test -p hello-grid --test golden
   ```

   The first sets the workspace's version, the engine's exact pins, the
   templates' `engine` range at a new minor or major, and every kept lock
   that holds an engine crate. It fails, and changes nothing, when a
   package from outside the repository would move. The second re-stamps
   the golden session
   (`examples/hello-grid/tests/sessions/stage.session.ron`): its diff may
   change only the `engine` and `game` stamps. Merge the pull request.
   Its merge is the release commit, and the one the game reports on.
2. **The game reports on the release commit.** It builds on released
   versions, so no pin of its moves here. Start its report by hand, with
   the commit's 40 hex digits, once the commit is on `main`:

   ```bash
   gh workflow run engine-report.yml -R ibasho-corp/visions-of-shuyi -f commit=<commit>
   ```

   It builds the game's `main` on that commit, runs its tests, and sets
   the commit status `visions-of-shuyi` here to `success` or `failure`
   (game#1766). A report holds for its one commit: a new release commit
   needs a new one. Other games report the same way
   under their own context, and are printed but never waited for: which
   games are listed, and which hold a release, is
   [`tools/games.ron`](../tools/games.ron) (ticket 4241; only Visions of
   Shuyi holds, Nick's decision of 2026-11-28).
3. **`cargo xtask game-green <commit>` passes** (a tag or a branch
   works too). It reads the greens with `gh api`, so `gh` must be
   signed in (`gh auth login`, or `GH_TOKEN` in a workflow), with no
   extra scope. It names each:
   - *the games*, each of `tools/games.ron`: the newest status of its
     context is `success`. A game that holds a release (`visions-of-shuyi`)
     fails the command with none or a red one: run step 2 first.
     A game reported only (`wurmvor-idle`) prints a warning for a red or
     missing report, and the command still passes. Only an account or token
     with write access here can set a status, and the game's token is
     the one set up to; the status links the game's run;
   - *our CI*: the newest push run of `ci.yml` on the commit concluded
     `success`. `ci.yml` cancels a run when a newer push starts, so a
     release commit's run is often `cancelled`: the error gives its
     `gh run rerun <id>` command. A commit with no push run was never
     on `main`, and a release is cut from one that was.
4. **The release smoke test runs at the release commit** (Nick,
   2026-11-28: "Yes, every release"). A fresh agent session, outside
   this repository, makes the box pusher from the website's `llms.txt`
   and the `shuyi` MCP server alone; its log and grade land in
   [`evals/smoke/`](../evals/smoke/), and each miss becomes a ticket.
   The steps are the
   [`release-smoke-test`](../.claude/skills/release-smoke-test/SKILL.md)
   skill. A miss it judges a *break* is an MVP ticket in the release's
   `blocked_by`, and **the release waits until every break it filed is
   done**; a *friction* miss doesn't hold it.
5. **The agent eval runs at the release commit** before the MVP and
   before each minor or major release (Nick, 2026-12-14: "manual and as
   a release gate"; not a patch). With `main` at the release commit:
   Actions, "Agent eval", Run workflow, `runs` 3, no task (every ready
   task), or `gh workflow run agent-eval.yml --ref main -f runs=3`. It
   uses Nick's Claude subscription ([`evals/README.md`](../evals/README.md),
   *The agent runs*). Its records land on the `eval-results` branch. A
   failed check is read as the smoke test's misses are: one the engine
   causes becomes a ticket, and a break holds the release as step 4's
   do.

6. **`cargo xtask check-install --release` passes** at the release
   commit. A tag fixes three copies of the texts: crates.io's pages of
   `shuyi` and `shuyi-cli`, the Learn pages and skills inside `shuyi`, and
   `llms-full.txt`. None may say that the engine isn't released, or
   install `shuyi-cli` from the repository outside the quick start's *Build
   the tools from source*.
7. **`cargo xtask release-api --version <X.Y.Z>` passes** at the release
   commit, with the network: each crate against its last version on
   crates.io, so the version holds its breaks
   ([ADR-0265](adr/0265-release-api-checked-against-crates-io.md)). If the
   tag's run refuses the release, nothing was published: raise the version
   and tag again.

`release.yml` runs step 3's and step 6's commands first, then the
version's check, and step 7's in a job of its own, and stops on a
failure. In a rehearsal each is a warning, but a checkout with no release
tag, which the version's check can't read, still stops it. Steps 4 and 5
are a session's
work, not the workflow's: a release ticket's `blocked_by` holds their
breaks.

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
   the index slow to show a crate): once the index shows every crate that
   went out, run the workflow's failed jobs again
   (`gh run rerun <id> --failed`). On the pinned Rust,
   `cargo publish --workspace` refuses the whole run when a version it
   would publish is already on crates.io ("crate … already exists on
   crates.io index"), before it uploads anything. So the job, run again,
   reads the index and passes one `--exclude` for each crate already
   live. Never publish from a machine: the workflow's trusted publisher is
   the only credential.
3. **A failure that needs a code change** (a package that doesn't
   build, a wrong file in a package, a crate crates.io refuses):
   - Never change a version that is live.
   - Fix it on `main` with a ticket, as any change.
   - Release the next version of **every** engine crate from the fixed
     commit, all at one version: the one `cargo xtask check-publish --bump`
     prints, a minor if a break is on `main` by then. A crate that went out at the
     stopped version goes out again at the new one.
   - The release check compares a crate that went out with its stopped
     version, so it refuses a next patch that removes or changes what
     that version added. Keep it as it was in the fix, or release the next
     minor instead. Decide before the tag, and don't yank first to get
     past the check.
   - Once the new version is live, yank the stopped version of each
     crate that went out (`cargo yank --version <stopped> <crate>`),
     so no new game resolves a half set.
   - The stopped tag stays. Its GitHub release, if it exists, gets a
     note at the top: the version is incomplete and yanked, use the
     next one.
4. **What comes after the crates** waits until every crate is live: the
   GitHub Release stays a draft, its files with it, until `public` runs.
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
