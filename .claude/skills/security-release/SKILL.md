---
name: security-release
description: Take one private vulnerability report against the engine's own crates from the Security tab to a closed advisory - decide whether it counts, fix it in the advisory's temporary private fork, release a patch of every crate, publish the GitHub advisory with a CVE, and yank what is unsafe. Use when a security report or a draft advisory arrives, when asked to make a security release, to yank a version, or to publish an advisory.
---

# Security release

The runbook of
[ADR-0244](../../../docs/adr/0244-security-releases.md): read it first,
for what counts and why. One report is one ticket and one pull request
(`AGENTS.md` rules 1 and 2), made in private and published at the
release. `work-ticket` governs everything this skill doesn't change.

Nick's steps are clicks on GitHub and his go; every other step is the
session's. Never write a detail of the hole in a public place (an issue,
a public PR, a commit on a public branch, a News post, a chat with
another session) before step 6 publishes the advisory.

**No step opens a pull request or an issue on another project**
(`AGENTS.md` rule 12): not on `rustsec/advisory-db`, not on a
dependency's repository.

## 1. A report arrives

Reports arrive privately: the repository's Security tab, *Report a
vulnerability*, at
`https://github.com/ibasho-corp/shuyi-engine/security/advisories`. Each
is a draft advisory there. Never ask a reporter to open a public issue.

1. Read the report and reproduce it on `main`, in a scratch folder
   outside the repository. Write nothing public.
2. Decide with ADR-0244 §1 whether it counts: a hole a hostile file,
   save, pack, map, mod or network message can reach in the engine's own
   published code, or a published file that should never have shipped.
   - **It counts:** answer the reporter in the advisory's comments
     (thanks, that it is confirmed, that a fix is being made), and go on.
   - **It doesn't:** say why in the advisory's comments, ask Nick to close
     the draft (his click: *Close security advisory* at the bottom of the
     draft), and write a normal ticket (`write-ticket`) for the bug, if it
     is one, with no word of it being reported as a hole.
   - **A dependency's advisory** (a RustSec advisory, an `advisory` issue
     from the weekly check): hand it to `dependency-upkeep` (ADR-0037).
     It is ours too only when the engine's own published code is
     exploitable through it: then the bump is `dependency-upkeep`'s, and
     the release, the yank and the advisory are this skill's.
3. **A published file that should never have shipped** (a secret, an
   asset we can't ship): a secret is revoked or rotated first, at once,
   wherever it is used. A yank removes no file (step 7).

## 2. Nick opens the advisory and its fork

Ask Nick for these clicks (`ask-nick` is for product questions; these
are steps, so ask in plain words). For a report, the draft advisory
exists already; for a hole found by a session, he opens one.

1. **Open the draft.** At
   `https://github.com/ibasho-corp/shuyi-engine/security/advisories`,
   the report's draft, or *New draft security advisory*.
2. **Fill the affected products** (the session writes the values for him
   to paste): one product per affected crate, ecosystem *Rust*, the
   crate's name, *Affected versions* `>= <first affected>, < <fixed>`,
   *Patched versions* `<fixed>`. Leave `<fixed>` out until step 4.1 gives
   it. A CWE, a severity, a description and the workaround if one exists.
   Every crate at the version is released (step 5); list as affected
   only the crates whose code holds the hole.
3. **Start the fork.** At the bottom of the draft, *Start a temporary
   private fork*. It is `ibasho-corp/shuyi-engine-ghsa-xxxx-xxxx-xxxx`.
4. **The CVE.** *Request CVE* on the draft (or the form's CVE choice). It
   doesn't publish the advisory, and GitHub usually answers within 72
   hours, so ask early.

## 3. The fix, in the fork

1. Clone the fork into a new folder, and branch from its `main` with a
   name that doesn't describe the hole (`t<NNNN>-fix`). Set the hooks
   (`git config core.hooksPath scripts/git-hooks`).
2. `cargo xtask next-id ticket <block>` for the ticket's id. Its ref on
   `origin` names the id and the branch only, so the branch name matters.
3. Write the ticket there (`write-ticket`), the fix, and a regression
   test that fails without the fix. The rest is `work-ticket` §3 to §5,
   with the ticket archived to `tickets/done/` in the same commit series.
4. **The completion notes** have one `Security:` line per fix, with the
   advisory's id (`tickets/README.md`, *Security lines*):

   ```text
   Security: shuyi-assets: a pack whose index names an offset past its end no longer reads out of bounds (GHSA-xxxx-xxxx-xxxx)
   ```

   Plus `Breaking:` and `Behaviour:` lines as for any change.
5. **CI doesn't run in the fork**, and the merge from the advisory
   enforces no branch rule: run the full `cargo xtask gates` locally
   (`run-gates`), not only `--fast`, and the targeted tests of the
   crates the fix touches. Keep the summary block for step 4.
6. Push the branch to the fork and open its pull request against the
   fork's `main`, titled `[<NNNN>] <ticket title>`, the body as
   `work-ticket` §6 says, with the gates' block. One pull request only:
   GitHub refuses a merge with two against one branch.

## 4. Nick says go, and the fix merges

1. **Work out the version** (step 5.1) before anything is public: in the
   fork's clone, merge the public `main` into the fix's branch and run
   `cargo xtask check-publish --bump`. Nick writes it in the advisory.
   Then ask him for his go, in one line: the release's version, the crates,
   and that the fix's gates passed locally. Stop here until he answers. If
   the command gives another version at the tag, ask for his go again.
2. **Nick merges it.** On the draft advisory, *Merge pull request(s)* at
   the bottom. The fix is now on public `main`, with no word of a hole
   outside the code and the ticket.
3. Watch `main`'s CI on the merge commit (`gh run list --branch main`). A
   red job is fixed before anything is tagged, through a normal ticket
   if it needs one.

## 5. The release

1. **The version.** A ticket's PR never raises it (`work-ticket` §3); the
   release's PR does, with `cargo xtask set-version <X.Y.Z>` and the bless
   (`docs/releasing.md`, *Before a release*, step 1). A security release is
   the next version of every crate, never a backport. The release holds
   everything on `main`, so `cargo xtask check-publish --bump` says which
   (ADR-0264): a patch if `main` and the fix hold bug fixes alone since the
   last tag, else the next 0.x minor. A minor doesn't reach a game that
   asks for the old one: say so to Nick in step 4's go. If only a new
   feature makes it one, ask him there whether to count it as a fix.
   A security release meets the check of bugs that public text names too
   (`docs/releasing.md`, *A bug a release named*): step 4's go can carry
   the `**Ships without:**` exception.
2. **What a release waits for** stays: `docs/releasing.md`, *Before a
   release*, the game's green report at the commit included (`cargo
   xtask game-green <sha>`, ticket 3551), and the release smoke test,
   which Nick asked for before every release (`D-2026-11-28.1`).
3. **Tag and publish** from `main`: the tag `v<version>` runs the release
   workflow, `.github/workflows/release.yml`, which
   publishes every engine crate in order. Nick's go of step 4 covers the
   tag.
4. **A publish that stops part way** follows `docs/releasing.md`, *A
   publish that stopped part way* (3510's runbook). The advisory waits
   for the whole set.
5. Check each crate's fixed version is on crates.io
   (`https://index.crates.io/sh/uy/<crate>`; `cargo xtask check-publish
   --order` lists them).

## 6. Nick publishes the advisory

1. Check the advisory's *Patched versions* match what is live.
2. **Nick publishes it:** *Publish advisory* at the bottom of the draft.
   It deletes the fork. GitHub reviews it into the GitHub Advisory
   Database (up to 72 hours), and Dependabot may alert the games that
   depend on an affected version.
3. Add to the advisory's description, if it isn't there: which games must
   rebuild, and how (`cargo update -p <crate> --precise <fixed>` for each
   affected crate, or `cargo update`, then a new build and a new release
   of the game). If the fix went out in a new minor, a game must first ask
   for that minor in its `Cargo.toml`: `cargo update` alone never takes it.

## 7. The yank

Only now, with the fixed version live and the advisory public: yank
every crate of each affected version (ADR-0244 §4). The crates pin each
other exactly, so a version is yanked whole.

```bash
cargo xtask check-publish --order          # the crates
cargo yank --version <affected> <crate>    # once per crate and version
```

The crates' owner runs it (Nick; it needs his crates.io login, so it is
his step). Never yank for an ordinary bug, or for a break the API gate
missed (that is the next release and a `Breaking:` line), and never to
"remove" a file: a yank keeps every file downloadable. `cargo yank
--undo` reverses a mistake.

## 8. RustSec: nothing

The GHSA is the advisory. Nothing goes to `rustsec/advisory-db`, by pull
request or issue (`AGENTS.md` rule 12; Nick, 2026-11-28, "github advisory
only", `D-2026-11-28.7`). Once the engine has users and stars, ask Nick
again (`D-2026-11-28.8`, with `ask-nick`); never decide it here.

## 9. Close it

1. **The News.** The release's post comes from `cargo xtask changelog`
   (2804): check its *Security* section lists the fix and the GHSA id,
   and its description counts it.
2. **Tell the reporter** in the advisory's comments: the fixed version,
   the advisory and the CVE, and the credit the advisory gives them.
3. Nothing stays open: the advisory is published, the fork gone, the
   ticket in `tickets/done/`, the affected versions yanked.
