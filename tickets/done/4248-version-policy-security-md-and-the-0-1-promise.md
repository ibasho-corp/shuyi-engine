---
id: "4248"
title: "The version policy is an ADR, SECURITY.md says how to report, and the README says what 0.1 promises"
type: infra
milestone: MVP
tier: 1
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-22
---

# 4248 — The version policy, SECURITY.md and what 0.1 promises

## Context

Split out of 2005 on 2026-12-21, so that this work can start before the
release does (`D-2026-12-14.3`). It is writing, and it needs no release.

Today nothing states the engine's version policy in one place. Other
ADRs and tickets lean on "2005's version policy": ADR-0152 (publishing),
ADR-0238 (the published minimum Rust), ADR-0192 (the extension traits),
ADR-0244 (security releases), and 2028, 2517, 2523 and 2846.
`SECURITY.md` doesn't exist, though private vulnerability reporting is
on. And an outside review of 2026-12-16 found "the API still changes" and
parts of the engine being replaced, with no page that tells a game maker
which of that reaches them.

## Nick input

None. How often the engine releases is asked at 2005's sign-off. The ADR
says so and leaves it open.

## Scope

**In:**
- **An ADR on versions:** semver, 0.x while the API moves, and one
  version for `shuyi` and every `shuyi-*` crate. It cites the ADRs it
  rests on and restates none of them. It says:
  - **What a breaking change needs:** a `Breaking:` line and its
    `migration` block in the ticket's completion notes (2804), and a pin
    bump in the game. The version is raised at release time from the
    `Breaking:` lines since the last tag (2028), never in a PR. The ADR
    says how those lines decide the next 0.x version. It cites ADR-0152
    (exact pins, the publish list), ADR-0038 (how a break is found) and
    the ADR of 2013 (the shape of public types).
  - **Deprecate where a forwarder is cheap:** a rename, a moved path
    (`pub use`), a new parameter with a default. The old name stays
    behind ``#[deprecated(since = "X.Y.Z", note = "use `New`; see ticket NNNN's migration entry")]``
    for one minor release, then goes. Any other break goes straight in
    with its migration entry.
  - **Fixes go to the latest release only.** No backports, no LTS. It
    cites ADR-0244 on fixes.
  - **The `since` of a `migration` block** is the workspace's version
    after the PR that breaks. 2523's check and the change feed (3455)
    rely on it.
  - **Golden values.** A changed or removed value in a golden table
    (`shuyi_assets::golden`) counts as breaking: in an engine crate's
    table, or in an example's when that example's own `src/`, `files/`,
    `tests/records/` or `Cargo.toml` didn't change in the same PR. A
    replay that plays differently is a break even when no API changed.
    2035 makes CI ask for the line.
  - **Problem codes and exit codes 0 to 3 are public.** A code is never
    reused or renumbered, a retired one keeps its page, and changing what
    an exit code means is a break.
  - **What players keep:** stored records (settings, key bindings, the
    profile list) and saved forms. A change to one raises its version
    and, once 2110 is done, reads the old one through a step. Until then
    a version it can't read is refused, as `PlayerKeys` and `Profiles` do
    today.
  - **Rust versions:** a section that links ADR-0238 and states its
    policy in one sentence.
  - **Outside modules** state the engine versions they support, as
    ADR-0192 says.
- **The same ADR covers the text formats:** each format
  `Formats::standard()` registers, plus keymaps, language packs,
  cinematics, `.map`, `.dlg`, target profiles and `shuyi.ron`.
  1. A field added with `#[serde(default)]` isn't breaking.
  2. A renamed or removed field or value is still read for one more minor
     release, even where the type has `deny_unknown_fields`, and its
     format lists the change so that `shuyi check` can warn and `shuyi
     upgrade` can rewrite it (2517).
  3. A change of meaning always comes with a new name.
  4. Anything else is breaking, and its `Breaking:` line names the format
     and the field.

  Packs stay refused, never migrated (ADR-0023 §5). The `work-ticket`
  skill's *Public API* bullet says the formats count too.
- **`SECURITY.md`** at the root, short: *Supported versions* (the latest
  0.x release only; before the first one, `main`), how to report (the
  Security tab's "Report a vulnerability", never a public issue), the
  response time (best effort, no number), one line on how a fix is
  released with a link to ADR-0244, and a link to `docs/formats.md`,
  *Untrusted files*.
  - **Either order with 2846:** if 2846 is done, `SECURITY.md` links its
    page, `docs/cyber-resilience.md`, in one line, and that page links
    `SECURITY.md`; if not, nothing to do (2846's PR adds both links).
- **What 0.1 promises, for game makers.** The README's status block
  (above its first `##`), under 120 words, says: a minor 0.x release may
  break a game; each break comes with a migration entry that `shuyi
  changes` lists; the sound and window backends change inside the engine
  without a game's code changing (`D-2026-11-14.2`); the oldest Rust a
  game needs; fixes go to the latest release only. It links the ADR.

**Out (do not do):**
- The code of conduct, the issue forms and `CONTRIBUTING.md` (1132,
  parked, `D-2026-12-19.7`). 1132 grows `SECURITY.md` if it lands later.
- `CHANGELOG.md` and the release workflow (4250), and the words "not yet
  released" in the status block, which 2005 takes out.
- Any new check on a pull request.

## Implementation steps

1. Write the ADR (the `write-adr` skill) from the bullets above.
2. Write `SECURITY.md` and add its row to the docs map.
3. Write the README's block, and run `cargo xtask check-readme`.
4. Point ADR-0192's mention of "2005's version-policy ADR" at the new
   ADR (the `write-adr` skill says how an accepted ADR gets a link).

## Acceptance criteria

- [x] The ADR states each point above and cites ADR-0038, ADR-0152,
      ADR-0192, ADR-0238 and ADR-0244.
- [x] `SECURITY.md` exists and is linked from the docs map.
- [ ] ~~GitHub's Security tab shows `SECURITY.md`.~~ (not done: moved to
      2005, as GitHub shows the file only once it is on `main`)
- [x] The README's status block says what 0.1 promises a game in under
      120 words and links the ADR.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: none.
- Property: none.
- Snapshot / integration: `check-readme`, `check-docs` and the link check
  pass.

## Completion notes

Done: ADR-0254 (the version policy), `SECURITY.md` with its row in the
docs map, the README's status block (85 words), and the `work-ticket`
skill's *Public API* bullet, which now counts the text formats.

What the ticket left to the ADR, as decided there:

- **The next version** (§2): one `Breaking:` line or more since the last
  tag raises the 0.x minor once; so does a raise of the oldest Rust, which
  ADR-0238 keeps out of patch releases. Anything else is a patch.
- **When an old name goes** (§4): a release still takes every name that
  was current in any release of the minor before it. 2236's covered
  releases come out the same.
- **`since` after the first release** (§3): the workspace keeps the last
  release's version until the next one is cut, so `since` names the
  release a change came after. `tickets/README.md` said it was the version
  that first has the change; it now says what the check reads.
- **A deprecation** (§4) is a `Behaviour:` line with its `migration`
  block; removing the old name is the `Breaking:` line.

Deviations:

- Step 4: ADR-0192 isn't edited. A pull request may not change an older
  ADR (ADR-0205), so ADR-0254's `Extends:` line names ADR-0192 §1 and the
  adr-index bot writes the link there after the merge.
- The scope says `PlayerKeys` refuses a version it can't read. It falls
  back to the default keys with a warning, and only `Profiles` gives an
  error. The settings have no version number until 2110. The ADR says so.
- The README's promise on the window rests on ADR-0119 (no outside
  crate's type in the public API) beside `D-2026-11-14.2`, which names
  only sound and controllers.
- The README names Rust 1.98, a second copy of `rust-version` that no
  check compares, as this ticket allows no new check. ADR-0254 §8 asks a
  raise to change both.
- `docs/README.md` was 63 bytes under its cap, so its row on releases lost
  a few words that repeated its first column.

2846 is still open, so `SECURITY.md` doesn't link `docs/cyber-resilience.md`
yet: 2846 adds both links. 1132, 2016, 2517, 2846 and 3907 now say what
4248 left them, and 2005 checks that the Security tab shows the file.

Private vulnerability reporting is on (`gh api
repos/ibasho-corp/shuyi-engine/private-vulnerability-reporting`,
2026-12-22).

Follow-ups: 4258 (not of this work: `main`'s sound gate failed once because a macOS runner stalled, and the course put its ticket in this pull request)

Book: none, no public API changed, and the book teaches making a game, not moving one between releases (2523 writes that skill)

Skills: none, no schema, template, format or problem code changed

Coordinated: no message sent; of the course's open runs only 3079 changes a file of this ticket (`docs/README.md`, other rows)
