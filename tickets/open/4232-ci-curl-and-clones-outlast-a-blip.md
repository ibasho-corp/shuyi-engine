---
id: "4232"
title: "CI's downloads by curl and by cargo-deny outlast a runner's network blip"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] Every downloading `curl` in a workflow retries for at least six
      minutes, refused connections included.
- [ ] cargo-deny's advisory-db fetch outlasts a blip of a few minutes.
- [ ] Guard: `check-workflows` fails a downloading `curl` without it,
      and passes on the repository.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the new rule, over the repository and fixtures.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
