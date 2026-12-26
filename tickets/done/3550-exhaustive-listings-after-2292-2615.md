---
id: "3550"
title: List the exhaustive types 2292 and 2615 added in tools/exhaustive.ron, and drop the three 2292 removed
type: bug
milestone: MVP
model: haiku-4.5 / gpt-6-luna
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 3550 — List the exhaustive types 2292 and 2615 added in tools/exhaustive.ron, and drop the three 2292 removed

## Context

Ticket 2096 (#672) made `cargo xtask api` fail a public struct or enum
that is exhaustive and missing from `tools/exhaustive.ron` (ADR-0039), and
a listed path the head no longer shows. Ticket 2292 (#666) and ticket 2615
(#669) merged beside it, each written before the check existed, so `main`
fails CI's `api` job, and so does every open PR:

- `shuyi_assets::audio::Track` (2292's one generic music-track format) is
  exhaustive and not listed.
- `shuyi_assets::audio::FlacTrack`, `Mp3Track` and `OggVorbisTrack` are
  listed, but 2292 made them type aliases of `Track`, which the listing
  doesn't show as structs.
- `shuyi_net::director::Director` and `shuyi_net::director::RoomId`
  (2615's quick play) are exhaustive and not listed.

## Nick input

None.

## Scope

**In:**
- `tools/exhaustive.ron` only. Each type keeps its shape, under the kind
  the file's header gives it:
  - `shuyi_assets::audio::Track<F>(pub F)` is a newtype over its sound
    format: `plain`.
  - `shuyi_net::director::RoomId(pub u16)` is a newtype, like
    `shuyi_net::PeerId`: `plain`.
  - `shuyi_net::director::Director` has only private fields, and is built
    by `Director::new`: `private`.
- Take out the three stale `…Track` paths.

**Out (do not do):**
- No `#[non_exhaustive]` on any of them: none of the three may grow a
  field a game would build by literal, and the change would break the API
  for nothing.
- No change to the check itself (`crates/xtask/src/api/exhaustive.rs`).

## Implementation steps

1. In `tools/exhaustive.ron`, under `shuyi-assets` `plain`, remove
   `shuyi_assets::audio::FlacTrack`, `Mp3Track` and `OggVorbisTrack`, and
   add `shuyi_assets::audio::Track`.
2. Under `shuyi-net`, add `shuyi_net::director::RoomId` to `plain` and
   `shuyi_net::director::Director` to `private`.
3. Run `cargo xtask api --base origin/main`: its exhaustive section reports
   nothing.

## Acceptance criteria

- [x] `cargo xtask api` reports no unlisted or stale exhaustive type.
- [x] CI's `api` job passes on the PR.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none; the check's own tests cover it (2096).
- Snapshot / integration: `cargo xtask api` on the branch.

## Completion notes

- `tools/exhaustive.ron`: `shuyi_assets::audio::Track` and
  `shuyi_net::director::RoomId` listed as `plain` (newtypes),
  `shuyi_net::director::Director` as `private` (private fields, built by
  `Director::new`); the stale `FlacTrack`, `Mp3Track` and `OggVorbisTrack`
  paths (type aliases of `Track` since 2292) taken out.
- Deviations: none.

No break: no type changed; only the check's list did.

Book: none, the public API is unchanged.

Skills: none, no schema, template, format or problem code changed.

Docs: none, the list is the check's data and its header already says
how each kind is chosen.

Follow-ups: none.
