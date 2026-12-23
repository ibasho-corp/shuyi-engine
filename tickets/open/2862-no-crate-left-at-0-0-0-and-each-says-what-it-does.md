---
id: "2862"
title: "No shuyi crate left at 0.0.0 after the release, none with an empty page on crates.io, and the honest page says why the names were held"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2859", "2861", "2005"]
nick_input: none
completed:
---

# 2862 — No crate left at 0.0.0, and none with an empty page

## Context

The engine holds its crates' names on crates.io as empty 0.0.0
placeholders until the first release (`docs/decisions.md`, 2026-10-21,
2026-10-22, 2026-11-01, 2026-11-24, 2026-11-26). Each held name is a
workspace crate, and 2005 publishes the workspace's engine crates (3510:
the publish list is the crates `is_engine` names), so after the release
none should stay empty.

The heat check of 2859 found two ways it can still read as squatting on
r/rust and Hacker News, where readers open crates.io to check:

- a crate left at 0.0.0 by a release that stopped part way, or left out
  of the list;
- a published crate whose page says nothing, or more than it does.

A crate's page shows the README inside the published package, and a
published version can never be replaced (`docs/releasing.md`). So what a
README says has to be right before the first release: a README written
after it stays off crates.io until the next version. That part is 4247's,
which the release waits on. This ticket reads the result on crates.io,
not in the repository.

crates.io's usage policy (RFC 3463,
<https://rust-lang.github.io/rfcs/3463-crates-io-policy-update.html>) is
aimed at names held without real work. 2859 says no launch post goes out
before this ticket is done, and what to do with a crate a release leaves
out.

Amended 2026-12-22 (audit): the READMEs' words moved to 4247, before the release, and this ticket checks the published pages.

## Nick input

`None.` If 2859's answer is "hand the name back" for a crate the release
left out, that is Nick's step on crates.io, listed in the PR.

## Scope

**In:**
- A check, `cargo xtask crates-io-state` (in `crates/xtask/`): for each
  engine crate, the newest version on crates.io. It fails on a crate that
  is missing, still at 0.0.0, or whose newest version has no README
  there. It runs in the release workflow after the publish, and by hand.
- The FAQ line on the honest page (2861): "Yes, the names were held
  before the first release; every one is a crate you can use, and here is
  what each does", linking a table of the crates.

**Out (do not do):**
- What the crates' READMEs say, and the test on their first lines (4247
  does it).
- Holding any new name.
- The release itself (2005) and the publish list (3510, done).
- Any claim that a crate does more than its code does.

## Implementation steps

1. Write `crates-io-state` over the crates.io API (a recorded answer in
   tests; the network only when run). Find the API's path for a version's
   README on the day.
2. Add it to `release.yml` after the `publish` job.
3. Add the FAQ line and the crates table to the honest page.
4. Run it against crates.io after the release, open each crate's page
   once, and note the result.

## Acceptance criteria

- [ ] `cargo xtask crates-io-state` fails a recorded answer with a crate at 0.0.0, one missing and one with no README, and passes one with every crate past it.
- [ ] Run after the first release, it passes (output in the completion notes).
- [ ] The notes list each crate's first README line as crates.io shows it. One that is wrong is a ticket for the next version.
- [ ] The honest page has the FAQ line and the crates table.
- [ ] The completion notes have `Book:` and `Skills:` lines saying why neither changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `crates-io-state` over recorded answers (all published; one at
  0.0.0; one missing; one with no README).

## Completion notes

*(Filled in by the session that completes the ticket.)*
