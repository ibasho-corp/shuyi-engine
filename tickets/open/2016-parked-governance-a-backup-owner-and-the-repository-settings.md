---
id: "2016"
title: "Parked: Governance: a short GOVERNANCE.md, and a command that reads the repository's settings and names each one that isn't as Nick chose"
type: infra
milestone: "Parked: governance"
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: []
nick_input: setup
completed:
---

# 2016 — GOVERNANCE.md, and the repository's settings checked by a command

> **Parked** (Nick, 2026-11-01: "why is 2016 MVP tbh I don't get it I would rather park it altogether"): the release no longer waits for it. 2005 turns on private vulnerability reporting and the release's guards, and `SECURITY.md` exists (4248). Nobody starts this until Nick says so. Whoever unparks it sets `status: todo` and drops `Parked:` from the title.

## Context

The comparison of 2026-10-20 with Bevy, Godot, Unity and Unreal found
that the open engines say in writing who runs them. The OpenSSF Best
Practices silver level asks for the same
(https://www.bestpractices.dev/en/criteria/1). Here `AGENTS.md`, *Who
decides what*, gives two roles, Nick for the product and the agent for
everything technical, and nothing says what happens in his absence.

**What Nick has decided since,** so this ticket doesn't ask it again:

- no backup, no account successor and no second crates.io owner
  (`D-2026-11-28.10`, as `D-2026-11-01.11`);
- `docs/continuity.md` lists the services by name only
  (`D-2026-11-28.11`), and 2869 writes it;
- `main` keeps a pull request rule and no required status check
  (`D-2026-11-28.47`), and a release needs a green `main` instead
  (`D-2026-11-28.48`, 3551's `cargo xtask game-green`);
- security reports get a best-effort answer with no promised time
  (`D-2026-11-01.10`; `SECURITY.md` says it);
- the repository is hosted in Ibasho Corp.'s organization, for Actions'
  concurrency alone, and the engine stays Nick's (`D-2026-11-30.1`).

**What is left** is a short page that says so, and a check of the
settings. They are read by hand today: 2005's step 3 lists `gh api`
calls for a release. A setting turned off by accident shows nowhere. A
command that reads them all names the one that changed.

Amended 2026-12-22 (audit): cut to what Nick's later decisions leave: no backup question, no required checks, no list of accounts.

## Nick input

**Setup,** after the command exists and only for what it prints as `off`:
the session gives Nick the page and the click, and he makes it. An agent
never changes the repository's settings, its secrets or anyone's account.
One of them is known not to be 2005's: Dependabot alerts, at
`https://github.com/ibasho-corp/shuyi-engine/settings/security_analysis`.
"Dependabot security updates" stays off there (ADR-0037).

## Scope

**In:**
- **`GOVERNANCE.md`** at the root, about a page. It links instead of
  restating, and adds only what no page says:
  - the roles: `AGENTS.md`, *Who decides what*. Coding agents never
    change settings, rulesets, secrets or accounts, and never publish
    without the owner's sign-off. No other maintainer, and how one is
    added is open (the game's ticket 0059, `docs/decisions.md`);
  - where decisions live: `docs/decisions.md`, `docs/adr/`, `tickets/`;
  - how a change reaches `main`: through a pull request, with CI as the
    review and no check required. Who releases: `docs/releasing.md`;
  - when the owner can't be reached: the work waits. No backup is named;
  - security reports: `SECURITY.md`.
- **`cargo xtask repo-settings [--repo <owner>/<name>]`**
  (`crates/xtask/src/repo_settings.rs`), the repository
  `ibasho-corp/shuyi-engine` unless told. It reads with
  `game_green::gh_api`, GET only, and prints one line per check: `ok`;
  `off`, with what is wrong and the page that fixes it; or `can't read`,
  with `gh`'s message (most need an admin's sign-in). It exits 1 unless
  every check is `ok`:
  1. the rules in force on `main` (`repos/{repo}/rules/branches/main`)
     hold `pull_request`, `deletion` and `non_fast_forward`. A
     `required_status_checks` rule is `off`: Nick chose none;
  2. a tag ruleset covers `v*` and refuses to move or delete a tag;
  3. immutable releases are on;
  4. the `release` environment has a required reviewer;
  5. private vulnerability reporting is on
     (`repos/{repo}/private-vulnerability-reporting`);
  6. secret scanning and push protection are on
     (`security_and_analysis` in `repos/{repo}`);
  7. Dependabot alerts are on (`repos/{repo}/vulnerability-alerts`
     answers 204; a 404 saying they are disabled is `off`, any other
     failure `can't read`), and Dependabot security updates are off
     (ADR-0037).

  Under them it prints who may bypass the ruleset on `main`, as a fact
  and never a failure: Nick hasn't been asked about it.
- It isn't a CI job: these reads want an admin's token, which CI doesn't
  hold and shouldn't.
- **`docs/releasing.md`**, *Before a release*: a step that runs the
  command. For the first release, 2005's step 3 reads most of these
  settings by hand.
- **`AGENTS.md`**, under *Who decides what*: a link to `GOVERNANCE.md`.
  `docs/repository.md`'s map: its row. The website's Community page
  (`site/content/community.md`): a link.
- **Either order with 2806:** nothing here if 2806 is done; if not,
  nothing either: the lines of `docs/continuity.md` are 2869's and
  2806's.

**Out (do not do):**
- changing any setting, ruleset, secret or account, from code or with a
  `gh api` call that writes;
- how `main` is guarded and merged day to day (2060);
- `docs/continuity.md` (2869), `SECURITY.md` (4248, done), trusted
  publishing and the release's own setup (2005, 4250);
- the contribution policy (1132 asks Nick), a foundation, a trademark,
  and the OpenSSF badge.

## Implementation steps

1. Read each endpoint once with `gh api`, and save the answers, cut to
   the fields the checks read, as fixtures beside the code. They hold no
   secret. Check the paths of immutable releases, environments and tag
   rulesets against GitHub's REST docs first.
2. Write `repo_settings.rs`: one small function runs `gh`, and pure
   functions judge its answers. Wire it into `main.rs` and `usage.txt`.
3. Write `GOVERNANCE.md` and the links.
4. Run the command, give Nick the click for each `off`, and run it again
   after his "done". Put both outputs in the completion notes.

## Acceptance criteria

- [ ] `GOVERNANCE.md` names no person but the owner, says that no backup
      is named, and links `AGENTS.md`, `docs/decisions.md`, `docs/adr/`,
      `docs/releasing.md` and `SECURITY.md`.
- [ ] On fixtures, each check gives `ok`, `off` and `can't read` where
      its rule says so, and a required status check on `main` is `off`.
- [ ] `cargo xtask repo-settings` exits 0 on the day the pull request
      opens, or its notes name each click Nick declined.
- [ ] A unit test checks that no argument list the command builds holds
      `-X`, `--method`, `-f`, `-F`, `--field`, `--raw-field` or
      `--input`.
- [ ] `docs/releasing.md` names the command.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each check on its fixtures, a missing field as `can't read`, a
  bypass actor printed and not failed, the exit code, and the argument
  lists.
- CLI: `cargo xtask repo-settings --bogus` prints the usage and fails.
- `cargo xtask check-links` over `GOVERNANCE.md`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
