# ADR-0251: The release workflow: every file in a draft first, the crates by trusted publishing, and a rehearsal that can't publish

- **Status:** Accepted
- **Date:** 2026-12-21
- **Related tickets:** 4250, 2005 (the first release), 3562 (the
  prebuilt `shuyi`), 3551 (`game-green`), 2804 (the changelog), 2808
  (`llms-full.txt`), 3050 (`export.yml`), 4247 (each crate builds from its
  package), 3079 (quad-snd goes)
- **Extends:** ADR-0037 §6 (the workflow that publishes with no stored
  token)
- **Amends:** ADR-0152 §1 (the workspace's `publish` is on before 2005),
  §3 (CI packages the crates with no change to its checkout), §5
  (`CHANGELOG.md` is a file of the GitHub Release, not of the repository)
- **Governs:** `.github/workflows/release.yml`,
  `.github/workflows/binaries.yml`, `site/fetch-released-docs.sh`,
  `docs/releasing.md`

## Context

A version on crates.io can never be replaced, and a file of a public
Release may be downloaded the moment it is there. Before this, a pushed
tag ran `binaries.yml` alone, which uploaded with `--clobber`, attested
nothing, and had never made a release. The crates were to be published by
a workflow nobody had written.

Measured on 2026-12-21:

- The first release's section of the changelog is about 900 KB: it holds
  every ticket since the start. GitHub refuses a Release whose text is
  over 125,000 characters.
- `cargo publish --dry-run --workspace` runs over the 16 crates that are
  neither `shuyi-app` nor `shuyi`, given `--no-verify`. Those two can't be
  resolved from their packages while quad-snd is there (ADR-0152).
- `cargo publish --workspace` refuses the whole run when one crate is
  already on crates.io at the version (ADR-0152), and a tag's workflow
  can't be edited once the tag is pushed.

## Decision

1. **One workflow, `release.yml`, on a tag `vX.Y.Z`.** Its order is:
   the greens and the version, every file in a draft, the crates, then
   the draft made public and read as a stranger reads it. Everything that
   can fail before the publish runs before it. `docs/releasing.md` says
   what each job does.
2. **The full gates are `main`'s CI.** `game-green` requires `ci.yml`'s
   push run on the tagged commit to be green, so the workflow runs only
   the checks whose answer can change with no change here: the advisories
   and the names held on crates.io.
3. **No file is replaced.** The draft is made in one job, which fails
   when a release or a draft of the name exists. No workflow passes
   `--clobber`. One `SHA256SUMS` covers every file, and each is attested.
   Before the draft is made public, its files are checked against that
   `SHA256SUMS`: the publish waits for a person, and any writer can change
   a draft. The site serves a release's `llms-full.txt` only when
   `release.yml` attested it for the tag.
4. **The crates go out through trusted publishing,** in the `release`
   environment, with a token for that run alone. The job's `if:` reads the
   event itself: a pushed tag, never a run started by hand. When it is run
   again after a stop, it leaves out the crates the index shows at the
   version.
5. **`binaries.yml` is called, never pushed to.** `check-install` fails a
   `push` trigger there. A run started by hand still makes a draft of the
   archives alone.
6. **A rehearsal is the same workflow, started by hand.** It stops at the
   draft, named `v<version>-pre.<commit>`.
7. **The workspace's `publish` is on.** ADR-0152 §1 kept it off until
   2005, so that nobody publishes by accident. Now the rehearsal runs the
   manifests as they will be published, and CI packages the crates without
   changing its checkout.
8. **The changelog is attached to the Release,** whole, as
   `CHANGELOG.md`. The Release's text is the version's section, cut after a
   whole line at 120,000 bytes, with a line that names the file.

## Consequences

- The whole path but the upload to crates.io runs before the first tag.
- `cargo publish`, run by hand on a machine signed in to crates.io, is no
  longer stopped by the manifests. No workflow holds a token, and
  crates.io's setting that refuses tokens for these crates stops the rest,
  once 2005 has it turned on.
- A rehearsal's attestations stay in GitHub's list and Sigstore's public
  log after its draft is deleted.
- The call of `binaries.yml` grants `contents: write`, which only a job
  the call skips asks for: GitHub refuses the call otherwise.
- A run that stopped while it made its draft needs what is there deleted
  by hand before it goes on. One that stopped later keeps the draft. When
  a draft is lost, even after the crates went out, running every job again
  makes it anew: the crates already live are left out.

## Alternatives considered

- **The full gates again in the workflow.** Calling `ci.yml` runs its
  forty jobs twice on one commit, and `cargo xtask gates` in one job takes
  hours. `game-green` already reads the first run.
- **The Release made public before the crates.** Its archives would name a
  version crates.io doesn't have if the publish failed.
- **`CHANGELOG.md` committed at release time.** The tag it is written from
  doesn't exist until after that commit, and every release would add a
  commit that no CI run of the game has seen.
- **A crates.io token as a secret.** ADR-0037 §6 rules it out.
