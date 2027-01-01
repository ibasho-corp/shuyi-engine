# ADR-0298: Dependents hear of a push to main after the site's deploy, from Pages

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 4056, 2031
- **Amends:** ADR-0045 §1 (the push that notifies is Pages', after its
  deploy, not a workflow of its own; its Consequences' "within a minute"
  goes with it)
- **Governs:** `.github/workflows/pages.yml`,
  `.github/workflows/notify-dependents.yml`, `scripts/notify-dependents.sh`

## Context

A game made with `shuyi new` can be listed in `DEPENDENT_WORKFLOWS`: its
`engine-changes.yml` takes the `engine_sha` the notice sends (ticket 4056).
That run reads the engine's change feed, which holds a commit only once
`pages.yml` has built and deployed the site. The notice started on the push
itself, beside that build, so the run it started read a feed without the
commit it was told of.

## Decision

1. **`pages.yml` sends the notice on a push to `main`**, in a `notify` job
   that needs `build` and `deploy`. Its `if:` is `!cancelled()` on
   `refs/heads/main`, so it also runs when either failed: a watcher that
   pins by git revision doesn't need the site. The job names the
   `dependents` environment, which holds the token.
2. **One script**, `scripts/notify-dependents.sh`, does the dispatches.
   `notify-dependents.yml` keeps its start by hand and runs the same
   script. Both jobs read the repository's content only, to check it out.
3. ADR-0045's list, payload, token and handling of a dependent's problem
   are unchanged.

## Consequences

- A dependent hears once the feed can hold the commit, later than before:
  the length of a site build.
- Pages runs one build at a time, and a waiting run is replaced by a newer
  one, so a commit in between may give no notice. The newest one does, and
  its feed entry covers the others.
- A run of Pages by hand on `main` notifies too.
- The two jobs check out the repository, so each has `contents: read`.

## Alternatives considered

- **A `workflow_run` trigger on Pages** — zizmor flags it as a dangerous
  trigger, and the gates don't allow that.
- **`workflow_call` of `notify-dependents.yml`** — a called workflow gets
  an environment's secret only in ways that are easy to get wrong, and
  `pages.yml`'s job couldn't name the environment itself.
- **The game waits for the feed** — a run that sleeps until the site is
  out, on every game's minutes, with no bound it can know.
