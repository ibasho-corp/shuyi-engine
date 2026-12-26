# The repository

What a maintainer of the engine, or of a game that depends on it, needs
and a newcomer doesn't: where each part of the repository is, the
upkeep that runs on it, and how a game follows its changes. What the
engine is, and where to start: the [README](../README.md).

## Map of the repository

| Path | What |
| ---- | ---- |
| `AGENTS.md` | How to work here (people and agents). `CLAUDE.md` points to it |
| `CONTRIBUTING.md` | Issues, discussions and pull requests: what is welcome while the engine is early |
| `docs/ROADMAP.md` | Phases: what comes first, what is parked |
| `docs/decisions.md` | The owner's product decisions: name, license, scope, what is parked |
| `docs/adr/` | Technical decisions |
| `tickets/` | The backlog, one ticket per pull request |
| `docs/README.md` | The docs map: where each kind of fact is written, and who reads it |
| `docs/contract.md` | The tool contract: every operation, its JSON answer and its schema |
| `docs/formats.md` | Asset kinds and file formats: the built-in formats, and how to write a format plugin |
| `docs/modules.md` | The modules' catalog, by concern, each with its status |
| `.claude/skills/`, `.agents/skills/` | Skills for developing the engine, with Codex's loaders (see `AGENTS.md`) |
| `crates/` | The engine's crates (the README's [*The crates*](../README.md#the-crates)) |
| `examples/` | Games made from the engine's crates alone, each with a README that says how it is laid out |
| `templates/` | The engine's template, made of parts that `shuyi new`'s answers pick; `--template grid` (a turn-based grid stage) and `--template blank` (one screen, on the short path) name two sets of answers ([`templates.md`](templates.md)) |
| `skills/` | The skill pack: Agent Skills for making games on the engine, each with a worked example CI runs. `shuyi new` copies them into every game, `.claude-plugin/` makes them a Claude Code plugin, and the website shows each as a how-to page ([`skills/README.md`](../skills/README.md)) |
| `evals/` | The agent eval: tasks an agent makes a game for, graded through the contract ([`evals/README.md`](../evals/README.md)) |
| `site/` | The website on GitHub Pages: the book, the how-to pages, the API docs and the examples in the browser ([`site/README.md`](../site/README.md)) |
| `scripts/setup-linux.sh`, `.devcontainer/` | Linux set up in one command, as `shuyi doctor` checks it; the dev containers and CI run it |
| `.github/`, `sonar-project.properties`, `tools/sonar-triage/` | CI, Dependabot, the weekly advisory check, CodeQL, Scorecard, and SonarCloud with its findings filed as `sonar` issues ([ADR-0017](adr/0017-sonar-backlog-becomes-batched-github-issues.md), [ADR-0037](adr/0037-dependency-upkeep-dependabot-a-weekly-advisory-check-workflow-audits-and-bot-work-as-its-own-ticket.md)); the engine's traction, counted weekly ([`traction.md`](traction.md)) |
| `THIRD_PARTY_ASSETS.md` | Every file here that isn't the engine's own, with its license |

## Working on the engine

In a clone of this repository on Linux, `bash scripts/setup-linux.sh`
installs the C linker, `pkg-config`, the system libraries and the pinned
Rust. [Open in GitHub Codespaces](https://codespaces.new/ibasho-corp/shuyi-engine?quickstart=1)
sets up the same, with the MCP server registered with your coding
agents; Codespaces bills whoever opens it.

`cargo shuyi` runs the engine's tools from this repository, so a game
can be made beside it, pinned to a commit:

```text
cargo shuyi new ../moon-garden --template grid --engine-rev <commit>
```

The examples run from the repository's root, or build for the web from
their folder (the page goes to `dist/web/`; serve that folder over HTTP):

```text
cargo run -p hello-grid
cd examples/hello-grid && cargo shuyi web --release
```

The engine builds on Rust 1.98 or later, its crates' `rust-version`.
That is older than the Rust the repository pins for its own work, and
moves only when the engine needs a newer one
([ADR-0238](adr/0238-the-published-minimum-rust-trails-the-pin.md)).

## A game that follows the engine

A game depends on `shuyi` by its version on crates.io or, to follow `main`
ahead of a release, by git revision:

```toml
[dependencies]
shuyi = { git = "https://github.com/ibasho-corp/shuyi-engine", rev = "<commit>" }
```

Each merged PR says what it did to the public API in one label, `api:
none`, `api: added` or `api: breaking`, which anyone can read without a
token (`gh pr view <N> --json labels -R ibasho-corp/shuyi-engine`). A game
pinned by revision moves its pin when a PR past it isn't `api: none`,
and reads the ticket's `Breaking:` lines when it is `api: breaking`
([ADR-0038](adr/0038-the-public-api-gate-a-listing-diff-and-semver-checks-on-every-pr-and-a-breaking-line-for-each-break.md)).

Or be told: a push to `main` starts each workflow listed in the
repository variable `DEPENDENT_WORKFLOWS` with the new commit as its
`engine_sha` input. Give yours a `workflow_dispatch` trigger with that
input and open an issue here naming the repository and the file; keep a
slow scheduled poll as a backstop
([ADR-0045](adr/0045-a-push-to-main-starts-dependents-watchers-workflow-dispatch-with-an-actions-only-token-kept-in-an-environment-for-main.md)).
