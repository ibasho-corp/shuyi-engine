---
id: "3589"
title: The website links its stylesheets and scripts over HTTPS on a custom domain
type: bug
milestone: "Engine: public"
tier: 1
model: haiku-4.5 / gpt-6-luna
effort: low
status: done
blocked_by: ["2807"]
nick_input: none
completed: 2026-12-01
---

# 3589 — The website links its stylesheets and scripts over HTTPS on a custom domain

## Context

After 2807 moved the website to `shuyi.dev`, Nick opened it and saw
the pages without their styling (2026-12-01). `pages.yml` builds the
site with the base URL it reads from the Pages API (`html_url`,
ADR-0048 §4), and for the custom domain the API answered
`http://shuyi.dev/`: the run of `ffaa8ec` logged
"The site's address: http://shuyi.dev/". Every stylesheet, script and
link was built as `http://shuyi.dev/…`, and a browser on
`https://shuyi.dev` blocks a stylesheet or a script from `http://` as
mixed content. On `zafnok.github.io` the API answered `https://`, so
it never showed. No earlier ticket fixed this.

## Nick input

None.

## Scope

**In:**
- `pages.yml`'s *Read the site's address* turns an `http://` address
  into `https://`, and fails the build on an address that still isn't
  HTTPS.

**Out (do not do):**
- Pages' own settings (HTTPS is enforced already).

## Implementation steps

1. In `.github/workflows/pages.yml`, after reading `html_url`, replace
   a leading `http://` with `https://`, then fail unless it starts with
   `https://`.

## Acceptance criteria

- [x] `http://shuyi.dev/` becomes `https://shuyi.dev/`, and
      `https://shuyi.dev` and a Pages address stay as they are, with a
      trailing `/` (checked by running the step's shell on the three).
- [ ] The next Pages run logs "The site's address: https://shuyi.dev/"
      and the site shows its styling (not done: dropped, it runs only
      after the merge; Nick sees it on the site).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- The step's shell on `http://shuyi.dev/`, `https://shuyi.dev` and
  `https://ibasho-corp.github.io/shuyi-engine`.

## Completion notes

The API's `html_url` is the one place the site's address comes from
(`pages.yml` reads it once and every later step takes
`steps.address.outputs.base_url`), so the class is that one reader.

Guard: `pages.yml`'s *Read the site's address* fails the build on a base URL that isn't `https://`.
ADR-0048 is accepted, so it is left as it is: the rule is a fix of how
its §4 reads the address, not a new decision, and the step's comment in
`pages.yml` says why.

Site: none, `site/README.md` names no scheme, and the step's comment says why it is HTTPS.
Follow-ups: none
