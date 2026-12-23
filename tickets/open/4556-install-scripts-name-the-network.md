---
id: "4556"
title: "The install scripts say \"no release yet\" only when there is none, and name the network otherwise"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["site/static/install.sh", "site/static/install.ps1", "scripts/install-redirect-*"]
---

# 4556 — The install scripts say why they stopped

## Context

Found by the audit of 2026-12-22, by reading. Without `--version`, each
script first asks GitHub for the latest release. Any failure there reads
as "there is no release":

- `site/static/install.sh:111-121` runs curl with `2> /dev/null || true`.
  A DNS, proxy, TLS or server error leaves the address empty, and the
  `*)` arm prints "Shuyi Engine has no release yet, so there is no
  prebuilt shuyi to install", then how to build from source.
- `site/static/install.ps1:81-89` asks `api.github.com` and catches every
  error with the same words. That endpoint limits requests without a login
  by IP address (60 an hour, by GitHub's documentation), so one office or
  cloud address can run out and be told the same.

Before the first release the message is mostly true. After it, the message
is false each time it shows, and it sends the reader, or an agent, to
`cargo install --git`, which needs Rust and a linker they may not have. In
the release smoke test (`evals/smoke/91fefa9b.md`) that build took 4.5
minutes, against a retry of seconds.

No earlier ticket fixed this: 3562 (done) wrote both scripts, and its
tests always pass a version and `SHUYI_INSTALL_FROM`, so they never reach
these lines.

## Nick input

None.

## Scope

**In:**
- **`install.sh`:** keep curl's exit status and its error. curl failed: stop
  with that error and "check the network, or pass --version X.Y.Z", with
  no build-from-source lines. It ended at `…/releases`: today's "no
  release yet" text. It ended at `…/releases/tag/v…`: the version. Any
  other address: stop, naming it.
- **`install.ps1`:** the same three answers, from the same address,
  `https://github.com/<repo>/releases/latest`, in place of the API. A
  function beside `Save-OverHttps`, sharing its client (HTTPS only, no
  automatic redirect), returns the `Location` of the first redirect. It
  never uses `exit`: the script runs under `iex`.
- **A way to test it.** `SHUYI_INSTALL_LATEST`, an `https://` address that
  replaces the one asked, refused when it isn't HTTPS. The header of each
  script says that it is for CI, as it does for `SHUYI_INSTALL_FROM`.
- The two redirect tests (`scripts/install-redirect-test.sh` and `.ps1`)
  and their servers (`install-redirect-servers.py`) get the cases below.
  The PowerShell one runs under 5.1 and 7, as now.

**Out (do not do):**
- Retries inside the scripts.
- The README's words before the first release (2887 does it).
- The `PATH` lines (4511 does them).

## Implementation steps

1. Add the paths to the test servers: `/latest-none` sends on to
   `/releases`, `/latest-one` to `/releases/tag/v9.9.9`, and each of those
   answers 200.
2. Add the cases to both tests, and see them fail.
3. Change the scripts. Run shellcheck on the POSIX one, as CI does.

## Acceptance criteria

- [ ] With a refused connection, each script exits with an error (the
      PowerShell one throws) that names the failure and `--version` or
      `-Version`, and its output doesn't hold "no release yet" nor
      `cargo install`.
- [ ] With a redirect to `/releases`, each says there is no release yet,
      with the source line, as today.
- [ ] With a redirect to `/releases/tag/v9.9.9`, each goes on with version
      9.9.9.
- [ ] A redirect of the latest-release address to plain HTTP is refused.
- [ ] Neither script names `api.github.com`.
- [ ] The completion notes have a `Guard:` line naming the tests, which
      `binaries.yml` runs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` passes locally.

## Tests required

- Integration: the cases above in both scripts' redirect tests, run by
  starting `binaries.yml` by hand on the branch.

## Completion notes

*(Filled in by the session that completes the ticket.)*
