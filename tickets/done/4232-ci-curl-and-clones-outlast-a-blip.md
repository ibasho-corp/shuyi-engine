---
id: "4232"
title: "CI's downloads by curl and by cargo-deny outlast a runner's network blip"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-18
---

# 4232 — CI's downloads by curl and by cargo-deny outlast a runner's network blip

## Context

4226 made cargo's downloads retry for several minutes (`CARGO_NET_RETRY`
at every workflow's top `env:`, held by `check-workflows` rule 7), and
4231 does rustup's install. Two other downloads failed on #1049's own
runs (2026-12-18) on a runner that couldn't reach github.com for a
moment, and neither is covered:

- `fuzz / fuzz (pack)`, step `EmbarkStudios/cargo-deny-action`: cargo-deny
  couldn't clone `https://github.com/rustsec/advisory-db` ("Failed to
  connect to github.com port 443 after 3 ms"). The same step passed in
  `lint` and in the other three fuzz legs of that run.
- `templates (grid)`, step `engine-changes publishes a report and stops
  on an error`: `curl -fsSL` of yq's release from github.com exited 7
  ("Failed to connect to github.com port 443 after 40 ms").

`curl` retries nothing by default. The workflows' `curl` downloads
(`git grep -nE '\bcurl\s' -- .github templates`, on 2026-12-18): yq and
actionlint in `ci.yml`, butler in the template's `release.yml`; the
template's `engine-changes.yml` has `--retry 3`, whose waits (1, 2, 4 s)
cover seconds, not minutes, and `--retry` alone doesn't retry a refused
connection (`--retry-connrefused` does). cargo-deny's advisory-db fetch
has its own path (git, or gix with `use-git-cli: false`).

## Nick input

None.

## Scope

**In:**
- Every `curl` that downloads in `.github/workflows/` and
  `templates/shuyi-default/**/.github/workflows/` retries for at least
  six minutes, refused connections included (`--retry`,
  `--retry-connrefused`, `--retry-max-time`, or one shared form).
- cargo-deny's advisory-db fetch outlasts a blip: read what the pinned
  `cargo-deny-action` and cargo-deny do on a failed fetch, and choose
  (a retry of its own setting, a fetch done before it with retries, or
  `--disable-fetch` after one).
- A `check-workflows` rule that fails a downloading `curl` without the
  retry, with a failing fixture.

**Out (do not do):**
- Retrying a whole step or job (2064's one re-run stays).
- cargo's and rustup's downloads (4226, 4231).

## Implementation steps

1. List every download by `curl`, `wget` or a tool's own fetch in the
   workflows, the engine's and the template's.
2. Give each a retry of at least six minutes.
3. Add the rule beside rule 7 in `crates/xtask/src/workflows/`, with
   fixtures.

## Acceptance criteria

- [x] Every downloading `curl` in a workflow retries for at least six
      minutes, refused connections included.
- [x] cargo-deny's advisory-db fetch outlasts a blip of a few minutes.
- [x] Guard: `check-workflows` fails a downloading `curl` without it,
      and passes on the repository.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the new rule, over the repository and fixtures.

## Completion notes

- **curl:** the four downloading `curl`s (yq and actionlint in `ci.yml`,
  butler in the template's `release.yml`, the feed in its
  `engine-changes.yml`) carry `--retry 40 --retry-delay 10
  --retry-all-errors`: 400 seconds of waits. Not `--retry-connrefused`:
  curl's `src/tool_operate.c` (read 2026-12-18) retries a failed
  connection with it only on `ECONNREFUSED`, and a runner off its network
  can say *unreachable*; `--retry-all-errors` covers both. ci.yml's
  `curl`s of `127.0.0.1` are no download.
- **cargo-deny:** the pinned `cargo-deny-action` (v2.1.5) builds a Docker
  image with cargo-deny 0.22.2 and runs the fetch and the check in one
  `cargo-deny` call; cargo-deny 0.22 fetches the advisory database once,
  with no retry setting (`src/cargo-deny/check.rs`: one `--offline` flag
  for every network access). So the action is gone: the new composite
  action `.github/actions/cargo-deny` installs cargo-deny 0.22.2 from its
  release by `curl` (the retry form, the release's SHA-256), then runs
  `cargo-deny fetch db` and `fetch index` per manifest in a loop, 15
  seconds apart, for up to seven minutes. The checks (ci.yml's `lint`
  and its tutorial steps, fuzz.yml, security.yml) run `cargo deny
  --offline … check`. Tried locally (cargo-deny 0.20.2): `fetch db`, then
  `--offline --all-features check` of the workspace and of `fuzz/`, both
  `ok`. The image's own `curl` of cargo-deny, untried too, is gone with it.
- **Deviation:** rule 8 also reads composite actions' steps
  (`.github/actions/*/action.yml`), as the new action downloads there;
  and it fails a downloading `wget` and a `cargo deny … check` without
  `--offline`, so the cargo-deny fix holds too. There is no rule 6 in
  `workflows.rs` on `main`: #1043 (4202) adds rule 6, and this one and
  #1052 (4231) are both 8 until one merges (Coordinated, below).
- **Left:** a `curl` in a script a workflow runs (`scripts/setup-zola.sh`,
  `site/fetch-changes.sh`, …) is outside what rule 8 reads, and
  `taiki-e/install-action` retries a download for about 55 seconds: 4233.
- No ADR: a CI step's form, under ADR-0037's dependency upkeep; the
  composite action's header says why it exists.

Coordinated: 4231 (both PRs number their rule 8; whichever merges second renumbers its own rule 9 in its merge, and keeps both rules and both tickets.md clauses; once #1052 is on `main`, this branch puts `bash scripts/install-rust.sh` before the cargo-deny action in security.yml, which now reaches rustup through cargo on the host)
Coordinated: 4202 (#1043 adds rule 6; this one is numbered past it)
Coordinated: 3385, 4223, 3363 told, no overlap

Guard: `cargo xtask check-workflows` rule 8 (`crates/xtask/src/workflows/downloads.rs`) fails a downloading `curl` without six minutes of retries after any error, a downloading `wget`, `EmbarkStudios/cargo-deny-action`, and an online `cargo deny … check`, in every workflow and composite action; on this branch's base it names the 8 sites fixed here
Book: none, CI's workflows only: no public API, no page of the book describes them
Skills: none, no schema, template format or problem code changed; the template's two workflow lines carry retries
Follow-ups: 4233
