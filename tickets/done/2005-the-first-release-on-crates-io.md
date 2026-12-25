---
id: "2005"
title: "The first release: 0.1.0 of the engine's 18 crates on crates.io, with the `shuyi` archives, a changelog and the docs at that version"
type: infra
milestone: MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["2002", "2919", "1129", "1133", "1134", "2801", "2804", "2010", "2011", "2012", "2013", "2509", "2513", "2808", "2812", "2041", "3085", "2577", "2250", "2251", "2823", "2824", "2825", "2826", "2827", "3069", "2814", "2820", "2828", "2817", "2822", "2777", "2576", "2544", "2391", "2388", "2389", "2082", "2083", "2084", "2085", "2086", "2087", "2088", "2089", "2412", "2906", "2347", "2348", "3218", "2405", "2409", "2133", "2136", "2239", "3041", "3044", "2262", "2090", "2095", "2096", "3503", "3537", "3539", "2098", "3406", "3407", "3504", "3510", "3511", "3512", "3442", "3518", "3520", "2020", "2847", "2842", "2872", "2843", "2893", "3459", "3551", "3467", "3471", "3562", "3582", "3591", "2099", "2161", "3529", "3556", "3901", "3902", "3903", "2139", "2170", "2231", "2359", "3282", "3567", "3568", "3723", "3284", "3813", "3289", "3292", "3905", "3906", "2172", "2173", "2176", "3761", "2877", "3933", "3952", "3955", "4212", "4247", "4248", "4249", "4250", "3747", "3079", "3390", "4322", "4514", "3857", "4055", "4704", "4592", "4724"]
nick_input: sign-off
completed: 2026-12-25
---

# 2005 — The first release on crates.io

## Context

Plan B ([`docs/decisions.md`](../../docs/decisions.md), 2026-10-14):
carve, reach parity with the game, and publish with the AI tooling
([`docs/ROADMAP.md`](../../docs/ROADMAP.md), phase 2). The code came here
with the game's ticket 1131 (game#1131), which left publishing out. Until
this ticket, every crate is `publish = false` at version 0.1.0, and games
(the game first) depend on a git revision. Game ADR-0063 §8 says the game
moves to crates.io versions "later": this is that ticket.

A crate name on crates.io is first come, first served, and `shuyi-*` are
the names Nick chose (`docs/decisions.md`, *The name*).

Nick, 2026-10-20 (`docs/decisions.md`, *a second comparison*): the first
release waits for the protections a release needs. Its `blocked_by`
holds the tickets that add them: 2010 (API breaks named on every PR),
2011 (Dependabot, and no publishing token in CI), 2012 (the pinned
Rust), 2013 (public types that can grow), 2509
(problem codes), 2513 (zero setup on Linux) and 2808 (docs agents can
read). On 2026-11-01 Nick parked 2016 (governance) and 1132 (community
files), and kept three small parts here: `main`'s required checks,
private vulnerability reporting and a short `SECURITY.md`. On
2026-11-28 Nick dropped the first (`docs/decisions.md`, *a green `main`
only at a release*): `main` keeps no required check, and the release
refuses a commit whose own CI isn't green instead (3551).

Nick, 2026-11-05 (`docs/decisions.md`, *the first release waits for
everything before going public*): the list above held the protections
only, so 2005 read as ready while the MVP was still open. Its
`blocked_by` now holds every ticket the release waits for, in three
groups:

- **The MVP's open tickets:** 2041 (the API gate sees every feature),
  3085 (an export never ships the live link), 2577 (a gate that holds on
  a busy Windows machine), 2250 and 2251 (the voice cast and plan the
  game moves onto).
- **Everything before going public.** The release is the public launch:
  crates.io, docs.rs and `cargo install shuyi-cli` in the quick start.
  It also freezes a copy of the site and `llms-full.txt` at its version,
  which 2829 compares later ones with, so the book has its final shape
  first. That is the one book (2823–2828), the playground (3069, 2814,
  2820), the tutorial's acceptance and tries (2817, 2822), new games on
  the web (2777) and 2576. Not the blog (2805) or sponsors (2806), which
  the release doesn't touch.
- **The breaks already planned,** cheaper before anyone installs: 2544
  (done: the `bots` operation and MCP tool are gone, folded into
  `playtest`), 2391 (one picture type), and 2389 with 2388 before it
  (the inks go).

Nick, 2026-11-14 (`docs/decisions.md`, *no run of breaking versions
after the MVP*): every planned break a release can't soften comes before
it, so later features ship as compatible releases. An audit of every
open ticket that day added a fourth group:

- **Types that can grow, and shapes that must be right the first time:**
  - 2082–2086 move every exhaustive type an open ticket plans to grow
    under ADR-0039 (the frame and widgets; input and controllers; sound,
    music and cinematics; the assets' and platform's data; the
    contract);
  - 2412 gives each pad event its pad;
  - 2087 takes outside crates' types out of a game's way in;
  - 2089 checks, on each PR, that the public API names no outside crate
    ADR-0119 doesn't list;
  - 2088 (done) decided what the contract's version promises: it rises
    only on a break, which is a breaking release of `shuyi-cli`
    (ADR-0150);
  - 2262 (done) handed out the bundle's reads as `Cow` bytes, not
    `&'static` (ADR-0128 §1, decided by 2919 from what 2906 measured),
    before the bundle's API is published. The other builds of ADR-0128 only add,
    so they come after the release.
- **Breaks no attribute softens,** done before the release: 2347
  (styled text) and 3218 (done, typed label arguments), 2405 and 2409 (mouse
  and touch on the engine's widgets), 2133 (done, the bots' settings files),
  2136 (motions moved onto `ease`), 2239 (a check on translated lines),
  3041 (macroquad's `log-rs`) and 3044 (the window kept as it was left).

The retro of 2026-11-17 (the last 100 PRs) found what the list missed:

- **An MVP ticket outside it:** 2090 (the outside-crate check reads
  the crates a dependency's types come from), which 2089 wrote. The
  rule of 2026-11-05 puts every open MVP ticket here.
- **A blocker's own regression:** 3218 put the game's Playdate frame
  over its budget. Its fix, 3219, was filed after the MVP but done the
  same day (#485), so the release need not wait for it.
- **Types the sweep of 2082–2086 missed:** 2095 (`FontAtlasDef`, the
  `Sound` kind and `DoctorInput` under ADR-0039), and 2096 (`cargo
  xtask api` classifies every new public type, so the next one isn't
  missed), and 3503, 3537 and 3539 (no constructor takes two
  neighbouring numbers, as constructors freeze at 0.1).
- **Public API with no second user,** hidden before 0.1 (2098), since
  hiding it later is a break.
- **What a new game's templates publish.** `shuyi-cli`'s package
  carries the templates, so every game made from the release starts
  with their workflows: 3406 (a public game's tag release publishes
  only what Nick decided, and never a debug file), 3407 (a job that
  checks out private files caches no build and uploads none) and 3504
  (a game with private files exports for Linux).

Nick, 2026-11-25 (`docs/decisions.md`, *the publish list (3510) joins
the MVP*): 3510 joined this list. Its publish list, exact pins and
runbook are what this ticket's release workflow runs on, and without
them `cargo package` refuses every crate that depends on another.

The retro of 2026-12-04 (PRs #720–#830) added eight, as an agent's
choice that Nick may undo (the rule 3913 proposes would ask for his
decision or a split):

- **A `main` whose CI says something:** 3905 (no push to `main` is
  cancelled, so a red one is seen), 3906 (the roadmap's generated
  parts are written by the bot on `main`, so two green PRs can't turn
  it red) and 3580 (a red `main` opens an issue). This ticket's tag
  waits for this repository's CI at the commit (3551), which a
  cancelled run never gives.
- **What 1.0 publishes, right the first time:** 2172 (`Fx` products
  that round toward zero, so a speed slowed by friction stops both
  ways), 2173 (one pixel rectangle and one clock for a clip, Nick's
  "consolidate all similar types we need before mvp" of 2026-12-01),
  3907 (no `#[deprecated]` item ships, held by `api-text --check`)
  and 3761 (a file an MCP tool writes stays inside the project).
- **Docs that match the release:** 2877 (the skill pack, the
  preludes, the module list, the MCP tools and the glossary teach what
  1.0 ships), which the smoke test before the release (3459) builds
  from.

**From 3084 (done):** the in-house backend is the default sound backend,
in `shuyi-app` and in `shuyi` (ADR-0203), and broke no game's code (2084,
ADR-0068). **From 3079 (done):** quad-snd and the `[patch.crates-io]` it
needed are gone (`D-2026-12-21.2`, ADR-0252), so nothing in a published
crate or a new game needs a patch.

**The cut of 2026-12-16** ([`decisions.md`](../../docs/decisions.md),
D-2026-12-16.2 and D-2026-12-16.4): 0.1.0 ships soon, before Shuyi Crew
and Shuyi Studio are ready. Fifteen open blockers left this list as
nothing a game needs at 0.1.0: 2035, 3904, 3907, 3934–3938 (one ticket,
3934, since 2026-12-21) and 3960 (sparing or announcing a later break,
which a 0.x release may make),
3560, 3563, 3580, 3583 and 3916 (this repository's machinery), and the
cookbook 2786. They stay open, `After MVP`.

**The split of 2026-12-21.** An audit found that this ticket held about
ten jobs nobody could pick up, because it can't start before its last
blocker. The work that needs no release is now in tickets of its own,
which join `blocked_by` as splits (`D-2026-12-14.3`):

- 4247: each published crate builds from its own package;
- 4248: the version policy, `SECURITY.md` and what 0.1 promises;
- 4249: a new game, `modules` and `add` on an engine from crates.io;
- 4250: the release workflow and its dry run, `CHANGELOG.md`, the docs at
  a version, Hello, Grid's packages and the `shuyi` archives.

3079, quad-snd's removal, joined the same day by Nick's answer
(`D-2026-12-21.2`).

3747 joined the same day: it holds the small failures the release's smoke
test (3459) found in a new agent's first hour.

Amended 2026-12-22 (audit): the texts that freeze at the tag change before
it, with a guard.

3390, 4322, 4514 and 3857, bugs that audit found, joined on 2026-12-23 by
Nick's answer (`D-2026-12-23.1`). He kept 2654 out (`D-2026-12-23.2`), so
`shuyi-net` ships with that bug named (`D-2026-12-23.3`).

4724 joined on 2026-12-24 as another split (`D-2026-12-14.3`): the texts
that freeze at the tag and their guard, in a pull request of their own,
which can't close this ticket.

## Nick input

**Sign-off:** before `cargo publish` runs, Nick says go. Publishing can't
be undone (a version can be yanked, never deleted), and it is the
engine's first public release. Outside pull requests stay closed
(`CONTRIBUTING.md`) until Nick unparks 1132.

The sign-off also:
- shows Nick the release's two guards (`docs/decisions.md`,
  2026-11-28, *the first release's guards*) as Nick changed the first for
  0.1.0 on 2026-12-24: the smoke test is skipped, and a session has followed
  the website's install steps on Windows instead (`D-2026-12-24.6`); the
  agent eval isn't run again at the release commit, and its run on `main`
  stands in (`D-2026-12-24.5`; Scope, the rehearsal); and the game's green
  report at the release commit (3551, game#1426), without which the tag is
  refused;
- asks how often the engine releases: on a fixed rhythm (Bevy ships
  every three to four months) or when the game needs a release. His
  answer goes in `docs/decisions.md` (the `ask-nick` skill), and
  4248's version ADR follows it. It tells him that fixes go to the latest
  release only (that ADR's rule), so he can say otherwise;
- holds the release's setup, which is Nick's own clicks. The crates
  exist already (the 0.0.0 placeholders, below), so no token is made
  for this release: Nick adds this repository's `release.yml` and the
  `release` environment as the trusted publisher on the settings page
  of each crate he holds that this release publishes (3510's publish list on the day) on crates.io, and turns on the setting that refuses API
  tokens for the crate if crates.io offers it. The session writes the
  clicks here, checked against crates.io on the day, before it asks.
  The setup also has these clicks on GitHub, which Nick may do at any
  time before the release (no status check is required on `main`,
  2026-11-28: a release checks its own commit's CI instead, 3551).
  Checked with `gh api` on 2026-12-21, none of the first three exists:
  - **The `release` environment,** with Nick as its required reviewer, so
    the publish job waits for their click, and only `v*` tags allowed to
    use it. *Prevent self-review* stays off: Nick's account pushes the tag,
    so with it on nobody could approve.
  - **A tag rule** that lets nobody move or delete a `v*` tag. The one
    ruleset today, `protect main`, covers a branch.
  - **Immutable releases,** so a published release's files can't be
    replaced. The workflow uploads to a draft first, as they need (4250).
  - **Private vulnerability reporting.** At
    `https://github.com/ibasho-corp/shuyi-engine/settings/security_analysis`,
    turn it on.

  Private vulnerability reporting was already on on 2026-11-23 (`gh api
  repos/ibasho-corp/shuyi-engine/private-vulnerability-reporting`), so check
  it only.

  One click more, optional: in the repository's settings, limit who may
  open pull requests to collaborators, if GitHub offers it on the day (the
  session checks the setting's current name first). Issues stay open. It
  enforces `D-2026-11-01.12`, which only one line of `CONTRIBUTING.md`
  says today. If it is set, the completion notes say that unparking 1132
  means turning it back.

## Scope

**In:**
- **The rehearsal, before the release commit is chosen:**
  - 4250's dry run is green at a commit of `main`, and its draft holds
    every file the release will. **From 4250 (done):** `gh workflow run
    release.yml --ref main` starts it (`docs/releasing.md`, *Rehearsing a
    release*). Its `package` job packages every crate since 3079.
  - The agent eval runs once on `main`, each ready task one time, so that
    a fault of the harness isn't first met on release day. It has run
    twice so far, once failing. It uses Nick's Claude subscription and is
    started by hand (`D-2026-12-14.14`), so the session asks him first.
    **Done:** [run
    51707737266](https://github.com/ibasho-corp/shuyi-engine/actions/runs/51707737266)
    at `851831563` passed all three tasks. It also stands in for the runs at
    the release commit (`D-2026-12-24.5`). It still counts there because
    what 4724's pull request adds after it is texts, a template's text, and
    an xtask guard with its step in `release.yml`: none changes how the
    engine runs.
- **The install steps, on Windows, before the publish**
  (`D-2026-12-24.6`): a session follows the website's quick start as
  written. Until the publish, the install script finds no release and the
  crates.io line gets the placeholder, so only the repository's line
  installs a working `shuyi`.
- **The tag and the publish,** once Nick says go. A run that stops part
  way follows [`docs/releasing.md`](../../docs/releasing.md).
  `shuyi-net` and `shuyi-server` publish with the rest, with a known hole
  named (`D-2026-12-23.3`): a client that leaves and joins again, or opens
  links again and again, can make a server send a round's whole history
  each step. 2623 (done) bounded resyncs and not joins.
  - **From 4724 (done):** the crate docs and the `README.md` of
    `crates/net` and `crates/server`, and `skills/shuyi-net/SKILL.md`, name
    it. **Either order with 2654:** if 2654 is done, it took them out and
    there is nothing to name; if not, the GitHub Release's text says it too.
  - crates.io lets a crate trust a workflow only once the crate exists.
    They exist since the 0.0.0 placeholders, so the first real version
    goes out through the workflow too, with no publish by hand. Check
    this against crates.io's docs on the day.
  - **Either order with 3517:** if 3517 is done, `shuyi-contract` is one
    more engine crate: give it a 0.0.0 placeholder with the other crates
    and a trusted-publisher click; if not, nothing to do (3517 gives
    `shuyi-contract` its crates.io metadata and its place in the publish
    order).
- **From 3510 (done)** (ADR-0152), how `shuyi-app` is published:
  - **From 3079 (done):** quad-snd is gone, so one crate alone says
    `links = "alsa"` and every package resolves with its lockfile: no
    `--exclude-lockfile` and no crate published without the in-house sound.
    docs.rs builds `shuyi-app` and `shuyi` as they are. Check that `cargo
    package` of both verifies.
- **Owners and the credential:** `Zafnok` stays the crates' one owner,
  and the release's only credential is the trusted publisher's.
  - **Either order with 2869:** if 2869 is done, its list of services,
    `docs/continuity.md`, already names crates.io, so check that the line
    is true on the day; if not, nothing to do (2869 writes the line).
- **From 4248 (done):** the version policy is ADR-0254. Check that the
  repository's Security tab shows `SECURITY.md` as its policy, which
  4248 couldn't see before its merge.
- **From 4724 (done): the texts and their guard.** What the tag freezes
  (crates.io's pages of `shuyi` and `shuyi-cli`, Learn and the skills inside
  the 0.1.0 program, the Release's `llms-full.txt`) says "early, 0.1" and
  gives `cargo install --locked shuyi-cli`, true on both sides of the tag
  but for that line, which gets the empty 0.0.0 placeholder until the
  publish. So 4724's pull request merges last before the release commit, on
  Nick's go. `release.yml`'s `plan` job runs `cargo xtask check-install
  --release`: an error on a tag, a warning in a rehearsal.
  - **Either order with 2887:** if 2887 is done, take out the sentence it
    put beside the install line in the README and `site/llms-header.md`
    ("until a release exists, build from source"); if not, nothing to do
    (2887 writes it only while there is no release).
- **The install scripts, after the publish.** `site/static/install.sh`
  and `install.ps1` print their `--git` line while there is no release,
  and `cargo install --locked shuyi-cli` would reach the empty 0.0.0
  placeholder. Don't change them before the tag, and leave them out of
  the guard. They are served by the site, so change them afterwards, and
  keep the `--git` line in the no-release branch only.
- **After the release, for a reader:** the News post's introduction says
  what 0.1 promises in the words 4248 put there. The post is Nick's
  (`write-post`). The introduction is `site/content/news/intro/v0.1.0.md`,
  written before the tag. **From 4704 (done):** the site's post and the
  GitHub Release's text both open with it, so 2654's bug is named there. If
  the Release the tag made lacks it, edit its text by hand (`gh release edit
  v0.1.0 --notes-file <file>`).
- **The book after the release (2802, done):** Learn adds each crate's
  docs.rs link beside its `/api/` link (`site/templates/learn.html`, over
  `site/data/api.toml`). The released version may be read from
  `site/data/release.toml`, if 4407 has added it.
- **2544 is done** (`bots` folded into `playtest`, which removed the
  `bots` operation and `GameTools::bots`): its break landed before the
  first release, so nothing is left here.
- **From 2919 (done):** ADR-0128's one break, 2262 (done: the bundle's
  and `DecodeCx`'s reads, and `AppConfig::files`), carries its own
  `Breaking:` lines. Paths stay `&'static`; a change to
  them for the parked DS (2264) would come after this release, a 0.x
  break as 4248's policy says.
- The names are held already: on 2026-10-21 Nick had the six crates
  published as empty 0.0.0 placeholders, `shuyi` on 2026-10-22, and
  `shuyi-alloc-count` and `shuyi-playdate` on 2026-11-01, all owned by
  `Zafnok` (`docs/decisions.md`). The other five engine crates
  (`shuyi-embed`, `shuyi-embed-macros`, `shuyi-script`, `shuyi-sound`,
  `shuyi-sound-out`) were held the same way on 2026-11-24. The first release is the
  next version of each and replaces the placeholder's README and
  description. Nick wants no real version until the engine is stable,
  so the placeholders don't hurry this ticket; only a threat to the
  names would, and he is asked first (`docs/decisions.md`, 2026-10-21).
- **From 2003 (done): the front door `shuyi`** (`crates/shuyi`), the
  crate every new game names first (`ENGINE_CRATES`, `{{engine.shuyi}}`
  in the templates). It is released here with the six: its crates.io
  metadata like theirs, the one version, Nick's trusted-publisher and
  owner clicks, and a place in the publish order after `shuyi-app`
  (it re-exports `shuyi-core` to `shuyi-app`). `docs/decisions.md`
  (2026-10-22) had 2003 publish its first real version, when 2003 was
  to land after this release; it landed first, with no publishing set
  up, so this ticket does it, through trusted publishing as that entry
  asks. The sign-off says so to Nick.
- In the game repository: a ticket that moves the game from the git
  revision to the released versions (`shuyi-engine.rev` and `cargo xtask
  engine-pin` retire, or stay for the local checkout only).
  That ticket also keeps the game's pin moves working on versions
  (its watcher on the engine's `main`, game ADR-0096), since they are
  how the game finds what an engine change breaks (2014, a build of the
  game here, was dropped on 2026-10-26: `docs/decisions.md`).

- **The one-command install (3562):** the quick start's install line is
  3562's. Once the release is public, read its workflow's last jobs: each
  install script on three OSes, and `cargo binstall --dry-run`.
- **The MCP session's cost (3467 and 3471, blockers since 2026-11-28):**
  the session answers only what is new, and the tool list is small and
  marks each tool's access, before strangers' agents arrive.

**Out (do not do):**
- The MVP tickets themselves.
- The docs.rs metadata, feature labels and the CI job that imitates a
  docs.rs build: 2872 (done, split from 2842). **From 2872 (done):**
  after the publish, open each crate's docs.rs page, check that its
  build passed and that `shuyi_platform::harness::Harness` shows a
  `harness` label, and write what you saw in the completion notes.
- `shuyi upgrade` and the warnings in `shuyi check` that rest on the
  formats' rule (2517, after this release).
- Checking a release against the last version on crates.io (`cargo
  semver-checks --baseline-version`): 2028 does it for each later
  release, since this one has nothing to compare with. 2010 checks each
  PR against its base.

## Implementation steps

1. Run the rehearsal: 4250's dry run, then the agent eval once Nick
   says yes to its cost.
2. Settle how `shuyi-app` is published (Scope), with the dry run.
3. Read the settings with `gh api`, GET only: `rules/branches/main`
   holds `pull_request`, `private-vulnerability-reporting` and immutable
   releases are on, the `release` environment has its reviewer, and a tag
   rule covers `v*`. `main`'s CI on the release commit is read by 3551's
   `cargo xtask game-green`, not by a ruleset. Anything else goes to Nick
   with its click.
4. Merge 4724's pull request, the last before the release commit.
5. Follow the website's install steps on Windows. No smoke test and no
   second eval for 0.1.0 (`D-2026-12-24.5`, `D-2026-12-24.6`).
6. Ask Nick for the sign-off, then tag and publish.
7. Read what came out: crates.io, docs.rs, the GitHub Release, the
   install scripts, the site.
8. The install scripts, the docs.rs links and the game's ticket for
   moving to versions.

## Acceptance criteria

- [x] `shuyi` and every `shuyi-*` crate this release publishes are on
      crates.io at the first version, with their README, licenses and
      docs: 3510's publish list on the day.
- [x] 2654 is done, or `shuyi-net` and `shuyi-server` name its hole in
      their docs, their READMEs, the skill and the Release's text.
- [x] A tag publishes a release through CI.
- [x] The rehearsal is linked: a green dry run of `release.yml`, and an
      eval run with each ready task once.
- [x] No page still says that the engine isn't released, or that `shuyi`
      must be built from the repository.
- [x] The crates.io pages of `shuyi` and `shuyi-cli`, `shuyi docs` in
      0.1.0 and `/v0.1/llms-full.txt` say none of it, and `cargo xtask
      check-install --release` passes on the release commit, with a unit
      test that fails it on each phrase.
- [x] The game's follow-up ticket exists.
- [x] Private vulnerability reporting and immutable releases are on, a
      tag rule covers `v*`, and `cargo xtask game-green` passes on the release commit (the game's
      report and this repository's CI, 3551).
- [x] After the release, `/v<x.y>/llms-full.txt` is live and
      `/llms.txt` links it.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- `release.yml`'s dry run at the release commit, with `cargo publish
  --dry-run --workspace` over 3510's list.
- The rest is tested in 4247, 4249 and 4250.

## Completion notes

0.1.0 was published on 2026-12-25 at 07:15 UTC, on Nick's go ("Yes, push
it", `D-2026-12-25.1`).

**The release.**

- The tag `v0.1.0` is on `b8ca28e8ce03cc6c914e6eef8ba9c6b5592cf760`. This
  repository's CI was green there ([run
  51722290271](https://github.com/ibasho-corp/shuyi-engine/actions/runs/51722290271)),
  so was the game's status, and `cargo xtask game-green` passed.
- [Run 51741070429](https://github.com/ibasho-corp/shuyi-engine/actions/runs/51741070429)
  published it, green in every job, `installs` on Linux, macOS and Windows
  included. Its `plan` job ran `check-install --release` on the tag.
- All 18 crates of `check-publish --order` read 0.1.0 on crates.io, with
  their README and `MIT OR Apache-2.0`, published by the trusted publisher.
- The rehearsals: [run
  51531766710](https://github.com/ibasho-corp/shuyi-engine/actions/runs/51531766710)
  on `main` and [run
  51639155133](https://github.com/ibasho-corp/shuyi-engine/actions/runs/51639155133)
  on 4724's branch. The eval that stands in for the release commit's: [run
  51707737266](https://github.com/ibasho-corp/shuyi-engine/actions/runs/51707737266),
  each ready task once, all passed (`D-2026-12-24.5`).
- The settings: the `release` environment with its reviewer, the tag ruleset
  *protect release tags*, immutable releases and private vulnerability
  reporting are on. The 18 trusted publishers are set.

**The install on Windows** (`D-2026-12-24.6`). Tried before the publish with
the rehearsal's archives, and after it with `irm
https://shuyi.dev/install.ps1 | iex` into an empty profile folder. `shuyi`
0.1.0 installed, `shuyi new` made a game on `shuyi = "0.1.0"` from
crates.io, and its build, 11 tests, `check`, `run --frames 30` and web build
passed. Not covered: `shuyi setup --yes` on a Windows PC with nothing
installed. CI's no-Rust job does that on Linux.

**docs.rs,** read on 2026-12-25: the 0.1.0 build passed for all 18 crates,
and each crate's page opens. `shuyi_platform::harness::Harness` shows
"Available on crate features `harness` only."

**The site,** rebuilt after the publish ([run
51746727476](https://github.com/ibasho-corp/shuyi-engine/actions/runs/51746727476)):
`/v0.1/llms-full.txt` is live and `/llms.txt` links it.

**After the publish, in this pull request:**

- The install scripts name `cargo install --locked shuyi-cli`. The `--git`
  line is left where GitHub names no latest release. After a release that
  means GitHub or the network failed, so the message says that instead of
  "no release yet". That branch of both scripts was tried with faked
  downloads.
- Learn links each crate's docs.rs page beside its `/api/` one.
- `SECURITY.md`, the agent eval's page, the tutorial's ten `Cargo.toml`, the
  root's `Cargo.toml`, `docs/modules.md` and the smoke test's skill no longer
  speak of a time before the release.
- `check-install --release` now reads `SECURITY.md`, `site/templates/` and
  `site/tutorial/` too, so the next tag refuses such words there.

- The 0.1.0 post was at its address and on no list: `changelog --site` wrote
  the posts into a folder with no `_index.md`, so Zola left them out of News
  and its feed. It writes one now, and the addresses stay. The monthly posts
  of before 0.1.0 show too. The feed carries a post of over 100,000
  characters by its summary, as three months of tickets made it 3.4 MB.
  `site/check-build.sh posts` fails a build whose News or feed lacks a
  generated post, on each pull request and before the site is published.

**The version rule.** Nick's answer (`D-2026-12-25.3`) differs from ADR-0254
§2, which lets a new feature go out in a patch. 4726 changes the ADR, the
runbook and what picks the version.

**For Nick:** one click is left on crates.io, *Require trusted publishing for
all new versions*, in each crate's settings. On 2026-12-25 crates.io showed
it off for all 18. The optional limit on who may open pull requests isn't
set: the repository still lets anyone.

3913 has no work left, as its own text says of the day this ticket is done.

Follow-ups: 4726, game#1766

Game: game#1766 (ibasho-corp/visions-of-shuyi#1106 adds it) moves the game to the released versions; its pin is already the release's commit

Book: Learn's list of crates links docs.rs; no chapter changes

Skills: none, the skill pack was made ready before the tag (4724)

Coordinated: no peers (`cargo xtask tickets peers`: none to tell)
