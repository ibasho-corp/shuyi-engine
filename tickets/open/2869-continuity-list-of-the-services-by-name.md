---
id: "2869"
title: "docs/continuity.md lists the services the project runs on, by name only, and the tickets that would add rows add one line each"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: sign-off
completed:
---

# 2869 — docs/continuity.md lists the services, by name only

## Context

On 2026-11-28 (`docs/decisions.md`, *the first release's guards*, 3528's
question 5), Nick named no backup and no account successor. Asked whether a
short list of the project's accounts should be written now, he said:

> "list but do not mention emails or usernames. i.e. you can list we
> have Sonar, we have Crates, we have GitHub, etc but do not mention
> anything beyond that"

Before that answer, tickets planned a richer `docs/continuity.md`, a table
with holders, second holders and recovery. That table is planned nowhere
now. Some open tickets still add more to the file than Nick allows: 2806
(who holds Sponsors and Ko-fi, and their settings pages), 3051 (parked: a
row for each signing secret) and 3986 (a line for Codex's secret).

This ticket writes the file, and brings those clauses to the same limit.

Amended 2026-12-22 (audit): no line names a secret, the domain and CodeRabbit are listed as services in use, and 3986 joins the clauses to rewrite.

## Nick input

**Sign-off:** before the PR merges, Nick reads `docs/continuity.md` and
says whether even the few words of what each service is for are too much
(his rule allows names only, and he may want just those).

## Scope

**In:**
- **`docs/continuity.md`**, public, short:
  - one line on what it is: the services the project runs on, so that
    whoever must act knows what exists;
  - one line per service: its name, and in a few words what the project
    uses it for. Read what exists on the day, from the workflows
    (`.github/workflows/`), `sonar-project.properties`, `site/` and the
    crates' metadata. Today at least: GitHub (the repository, Actions,
    Pages), crates.io (the crates), SonarCloud (code scanning), CodeRabbit
    (reviews of some pull requests, `.coderabbit.yaml`), Claude Code (the
    agent eval's runs) and the domain's registrar (the website's address,
    2807). Add others that exist on the day;
  - **never** a username, an email, a login, an organization or project
    name, a holder, a secret's name or value, a settings URL that names
    an account, a phone number or anything about recovery;
  - one closing line: no backup or successor is named (Nick, 2026-11-28).
- **The rule, at the top of the file, as a comment for agents:** a
  ticket that adds a service adds one line here, by the same limit.
- **The other tickets' clauses**, rewritten to that one-line rule (each a
  short edit, keeping the rest of the ticket): 2806's rows for Sponsors
  and Ko-fi, in its scope and its criterion; 3051's rows (parked: only the
  clause); 3986's line for its new secret.
  Each now says "a line in `docs/continuity.md` (2869) naming the
  service", with no holder, secret, settings page or recovery.
- **Either order with 2005:** if 2005 is done, the crates.io line says
  what the release uses it for; if not, write the line as it stands
  (2005 checks it on the day).
- **From 2525 (done):** the agent eval's line names Claude Code and what it
  is for. Its token's name and how it is made stay in `evals/README.md`.
- The docs map (`docs/README.md`): a row for the file (the `document`
  skill).

**Out (do not do):**
- `GOVERNANCE.md`, the repository's settings and `cargo xtask
  repo-settings`: 2016 (parked).
- A successor or a second owner: Nick named none.
- `SECURITY.md`: 4248; the community files: 1132 (parked).

## Implementation steps

1. List the services that exist today (Scope).
2. Write `docs/continuity.md`, and the docs map row.
3. Rewrite the other tickets' clauses.
4. Ask Nick for the sign-off (`ask-nick`).
5. `cargo xtask ticket-lint`, then the `run-gates` skill.

## Acceptance criteria

- [ ] `docs/continuity.md` exists, names each service in use with what
      it is for, and has no username, email, login, organization,
      holder, secret or recovery detail.
- [ ] The file holds none of the secrets' names that
      `.github/workflows/` reads (`grep -rhoE "secrets\.[A-Z_]+"`).
- [ ] No open ticket plans a holder, a secret, a settings page or
      recovery in `docs/continuity.md` (`grep -rn "continuity"
      tickets/open`).
- [ ] Nick signed off on the file's wording.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (a document). `cargo xtask check-docs` passes with the new row.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
