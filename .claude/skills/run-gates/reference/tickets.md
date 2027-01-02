# The repository's own checks (CI's `tickets` job)

They run on every PR, docs-only ones too; CI runs them with the light
xtask, `cargo xtask-process` (ADR-0236), but those that need the engine,
which run in `checks`, on every change of a code path (each says so):

```bash
cargo xtask ticket-lint --pr-branch "$(git branch --show-current)" --pr-title "[NNNN] <title>"   # the title the PR will have, as CI does; without them on main
cargo xtask changelog > /dev/null   # every done ticket's Breaking: block parses (ticket 2804)
cargo xtask check-links   # relative links in every *.md (but the ADR index's table, the bot's), and the docs/ paths Rust comments name under crates/ and examples/, resolve (no network); no crate's rustdoc but xtask's names a ticket, a game ADR or Nick (docs/README.md rule 4)
cargo xtask template-lines --check   # a new `blank` game's code within tools/line-budget.ron's cap, and less than 10 under it (ticket 2512); prints each template's and example's code, tests, data and setup; CI: in `checks`
cargo xtask check-pins    # actions pinned by SHA, one SHA each, templates' workflows in dependabot.yml, templates' requirements = the root's; no matrix `include` adds back what its `exclude` drops (ticket 3928); both lines of `deny.toml` (4057)
cargo xtask check-workflows   # every cache saved from the default branch only: each rust-cache step's save-if, no actions/cache, each actions/cache/save's if, a key naming each matrix value of workspaces: (ticket 3923, ADR-0207); a job after a job whose if: calls always()/cancelled()/failure() calls one too (ticket 3953); a workflow running cargo or rustup sets CARGO_NET_RETRY and RUSTUP_MAX_RETRIES at its top env: (ticket 4226); no more macOS runners on a pull request than tools/ci-jobs.ron's macos_per_pr, over ci.yml and the workflows it calls (ticket 4202, ADR-0239); each job installs Rust with `bash scripts/install-rust.sh` (retried through a network blip) before its first cargo or rustup, and every rustup download goes through it (ticket 4231); a downloading curl carries `--retry 40 --retry-delay 10 --retry-all-errors`, no wget, and `cargo deny --offline … check` after `.github/actions/cargo-deny` fetches with retries (ticket 4232); the same for the scripts a workflow runs by path, and no taiki-e/install-action: CI's tools come from `bash scripts/install-tool.sh <tool>@<version>` (ticket 4233); a downloading apt-get carries `-o Acquire::Retries=20`, a pip install `--retries 12`, and a `playwright install` runs under `bash scripts/retry.sh` (ticket 4235); the scripts followed include one a reusable workflow's input names and one under a script's own folder, `$here/` (ticket 4238); no long option (`--check`, `--strict`) to `sha256sum` or its kin, which a macOS runner's refuse: a script checks a download with `check_sha256` of `scripts/sha256.sh` (ticket 4243)
cargo xtask check-toolchain   # one pinned Rust: the templates' channels, rust-version, Dependabot (the bump-rust skill)
cargo xtask ci-jobs --check   # each job of ci.yml has a row of tools/ci-jobs.ron, and one under 90 seconds is a step of `lint` or `checks` or says why it stands alone (ticket 3593, ADR-0188); `--measure` writes the medians of the last runs
cargo xtask check-devcontainers   # the book's dev container builds every step of site/tutorial/ and keeps the root's image and setup (ticket 2837); the steps resolve one set of features, native and web (`cargo tree`, ticket 2839)
cargo xtask check-docs    # every *.md has a row in the docs map, docs/README.md; no two ADRs share a number
cargo xtask check-platform-facts   # tools/platform-facts.ron: each locked device crate read at its version, each fact's pages and guard, a sign-off's ticket there, what waits naming an open ticket (ticket 3365); apart from check-layers, as it reads tickets/ (ticket 4239)
cargo xtask check-games   # tools/games.ron, the games `game-green` reads: a context written once, a repository as `owner/name` (ticket 4241)
cargo xtask check-guides  # docs/guides/ against docs/modules.ron: each answer covered, links and tickets there, the README's list (ticket 2004); apart from check-modules (ticket 4239)
cargo xtask check-paths   # no tracked path over 150 characters: a game's Windows checkout by Cargo adds about 80 (ticket 2071)
cargo xtask check-readme  # the README's Rust block is its site/snippets/ anchor, its picture and site links are there, it names no game ADR or ticket, and its block for a coding agent is site/llms-header.md's last paragraph (ticket 2843)
cargo xtask check-merges  # no merge commit in origin/main..HEAD changes a file or line beyond resolving its parents (ticket 2065); CI: --base HEAD^1 --head HEAD^2
cargo xtask check-license-text  # no line the branch adds holds license text (a license's name, an SPDX header, a copyright notice) outside a notice file, a snapshot, tickets/, docs/ and the paths tools/license-text-allow.txt lists (ticket 2847, ADR-0250); CI: --base HEAD^1
cargo xtask pr-body <file>   # the PR's body against the diff (ticket 3948): the contract and pack versions it names, the ADRs and tickets it names as its own, a gates block with every gate, "no break" and `Breaking:` lines against the done ticket's notes, no bare `@word`; CI: --base HEAD^1 on the body as it is now (Dependabot's PRs skipped by author), and pr-body.yml on each edit
cargo xtask docs-rules    # each rule of tools/docs-rules.ron whose paths changed has a home changed or its mark's line in the ticket's notes (`Skills: none, <why>`, ticket 3534); locally it warns; CI: --base HEAD^1 --pr-branch --pr-title fails
cargo xtask sound-parity budget --base origin/main   # a limit of tools/sound-parity/budget.ron loosened (a ceiling up, a floor down, a limit gone) against where HEAD left the base needs a higher `version` and a `raises` entry of its path and values, two sightings and a ticket (ticket 3364); CI: --base HEAD^1, in `xtask-tests`, as it looks the ticket up (ticket 4239)
cargo xtask mend-merges   # splits each such merge no remote has yet into the merge and a commit of its own changes, same files (ticket 3532); the post-commit hook runs it
typos                     # install with `cargo install --locked typos-cli`; words to allow go in _typos.toml
```

The PR's ticket comes from the title first (`tickets/README.md`, *Pull
requests*): `[NNNN] …` must be in `done/`; `Ticket NNNN: …` changes only
tickets, read against where the branch left `origin/main` (or `--base
<rev>`). A title naming no ticket on a branch naming none fails.

The ticket lint checks `game#NNNN` and `crew#NNNN` ids in `blocked_by`
against the game's and Shuyi Crew's tickets with `gh api`, or against a
local checkout with `--game-repo <path>` or `--crew-repo <path>`. With
neither it warns and skips them; CI has no access to the game
repository, so check a `game#` id locally when you add one.
It also warns on a clause in an open ticket, or in a doc under `docs/`
(not `docs/adr/` or `docs/ROADMAP.md`), that waits on a done one ("if
NNNN is done", "once NNNN lands", "either order with NNNN", "waits for
NNNN"; the forms are in `find_clauses`' doc comment); the PR closing a
ticket settles the clauses that name it (the `work-ticket` skill, §5).
On CI the warnings show on the PR. It fails a done ticket with a `- [ ]`
box under *Acceptance criteria* that has no `(not done: why)`, or a
`- [x] ~~…~~` one: a criterion not done is `- [ ] ~~…~~ (not done:
why)`, unticked (ticket 3554). It fails a clause in an
open ticket that names another open ticket, not in its `blocked_by`,
whose text never names it back: write the other side there (the
`write-ticket` skill, *Check the dependency chain*). It fails an open,
non-parked `status: blocked` ticket whose blockers are all done. In the
ticket the PR moves to `done/`, it warns on a promise of later work that
names no ticket, fails a `game#NNNN` with no `Game:` line, fails a
`(not done: …)` that names no ticket and says no `dropped,`, and warns
when it has one and keeps the title it had on the base (the
`work-ticket` skill, §5).

## A new CI job, or a step of one (ticket 3593)

Most of `ci.yml`'s jobs start together, right after `changes`, and the
account runs a fixed number at once. A check that takes seconds is a
step of a host job with the same `needs`, not a job of its own: `lint`
for one that builds nothing (fmt, machete, zizmor, cargo-deny), `checks`
for one that builds the workspace (the docs, docs.rs, the compiler's
messages, the layers). Give a new job its row in `tools/ci-jobs.ron`
with the seconds you expect of it; `cargo xtask ci-jobs --check` fails
one under 90 seconds whose row says no reason to stand alone (another
runner, another token, a reusable workflow's contract, a result job:
ADR-0188). Once it has run, `cargo xtask ci-jobs --measure` (or
`--branch <yours>` on the PR's own runs) writes the measured medians.

A new `Swatinem/rust-cache` step carries the `save-if` of every other
(`workflows.rs`' `SAVE_IF`), so only the default branch saves a cache: a
pull request's caches would evict the default branch's, which every
pull request restores (ticket 3923, ADR-0207). A job that runs only on a
pull request shares a default-branch job's cache by its `shared-key`
when the two build the same thing. `cargo xtask check-workflows` fails a
step without it.

`main`'s runs are never cancelled: each run of `ci.yml`, and of each
workflow it calls, is a concurrency group of its own (`github.run_id`),
so every merge gets a verdict that names it when `main` turns red, and
the release check finds a finished run on the tagged commit (ticket
3905, ADR-0235); `cargo xtask ci-jobs --check` fails a shared group.

## A new check over repo-wide state (ticket 3906)

No PR re-runs on its base before it merges (no up-to-date rule, no merge
queue: Nick, 2026-11-28). So a check whose answer can change when
another PR merges, one that reads every ticket, every ADR, a whole
file's size or a list made from them, breaks `main` on the next merge of
two PRs that each passed it: four times in the retro of 2026-12-04. Such
a check is one of three kinds, and its PR says which, and why:

1. **Written by the bot on `main`.** The adr-index bot
   (`.github/workflows/adr-index.yml`) writes it after each merge, a PR
   leaves it as its base has it (`check-docs`, `--untouched`), and the
   ticket lint only warns that it is stale: the ADR index (ADR-0182), the
   roadmap's `(done)` marks and its list *Left before the release*
   (3906). Add its step to that workflow, and its paths to its `push`.
2. **Tolerant of a parallel merge.** It fails only the branch that made it
   worse than its base, and warns on `main` and on any other, as every
   text's budget does (`text_budget::hold`, ADR-0291): a new cap on a text
   calls it.
3. **One only a person can settle.** It stays an error, and a red
   `main` reports it (3580's issue): `check_blockers`, where one PR adds a
   ticket to 2005's chain and another moves its milestone to `After MVP`,
   and only a person chooses between the milestone and the blocker.

A check of the PR's own diff (its ticket, its files) is none of these:
two PRs can't break it together.
