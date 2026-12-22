---
id: "4207"
title: "The examples' web releases are built once: drop the wasm job's duplicate build loop and its unread artifact"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4207 — The examples' web releases are built once: drop the wasm job's duplicate build loop and its unread artifact

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).
This one is fluff: work done twice, and an artifact nobody reads.

Two jobs of `.github/workflows/ci.yml` loop over the same
`examples/*/shuyi.ron` with a `web:` section and run `(cd "$dir" && cargo
shuyi web --release)`:

- `wasm`, *Build each example for the web* (`ci.yml:326-341`), which then
  greps each build's `NOTICES.txt` for three needles and copies it to
  `target/web-builds/`, uploaded as the artifact `examples-web`
  (`:342-345`);
- `web-render`, *Every example's web build boots* (`:582-597`), which
  builds the same examples and boots each one.

Both run on `needs.changes.outputs.code == 'true'` (`:279`, `:552`). A
search of `.github`, `crates/xtask/src`, `tools` and `scripts` finds no
reader of `examples-web` (2739's completion notes said so too: "nothing
reads" it). So every code run pays three release wasm links twice, about
4.7 job-minutes.

**Either order with 3909:** if 3909 is done, `web-render` still feeds the
coverage job as 3909 left it, with the needle checks added here; if not,
3909 keeps the needle checks in `web-render`'s loop when it moves
coverage.

## Nick input

None.

## Scope

**In:**
- Delete the `wasm` job's *Build each example for the web* step and the
  `examples-web` upload.
- Move the three `NOTICES.txt` needle checks into `web-render`'s loop,
  right after its `cargo shuyi web --release`.
- Keep `wasm`'s check, verify and wasm clippy steps.

Before (`wasm`, 23 lines):

```yaml
      - name: Build each example for the web
        run: |
          for ron in examples/*/shuyi.ron; do
            ...
            (cd "$dir" && cargo shuyi web --release)
            for needle in "- macroquad " "Terminus" "- mq_js_bundle.js, from macroquad"; do
              grep -qF -- "$needle" "$dir/dist/web/NOTICES.txt" || { ...; exit 1; }
            done
            mkdir -p target/web-builds
            ...
          done
      - uses: actions/upload-artifact@... # v7.0.2
        with:
          name: examples-web
          path: target/web-builds
```

After: nothing in `wasm`; in `web-render`'s loop, after its build:

```yaml
            for needle in "- macroquad " "Terminus" "- mq_js_bundle.js, from macroquad"; do
              grep -qF -- "$needle" "$dir/dist/web/NOTICES.txt" || { echo "$dir: NOTICES.txt lacks: $needle"; exit 1; }
            done
```

About 25 lines removed, 3 added, and the comment above the step (ticket
3039's notices) moves with the needles.

**Out (do not do):**
- A faster `ci-web` profile (no LTO, more codegen units) for boot-only
  checks: a separate, measured change if wanted; not here.
- `pages.yml`'s own build.

## Implementation steps

1. `ci.yml`: delete `:323-345` (the comment, the step and the upload).
2. `ci.yml` `web-render` loop: add the needle loop after the build.
3. If the `wasm` job's row in `tools/ci-jobs.ron` changes by more than
   the ledger's tolerance, `cargo xtask ci-jobs --measure` after merge
   updates it (note it in the completion notes).

## Acceptance criteria

- [ ] `grep -n "examples-web\|web-builds" .github/workflows/ci.yml` finds
      nothing.
- [ ] `web-render` still fails when a build's `NOTICES.txt` lacks a
      needle (shown once on a scratch branch with a needle changed, or
      argued in the notes from the moved lines).
- [ ] **Guard:** a `check-workflows` rule (`crates/xtask/src/workflows.rs`):
      two jobs of one workflow may not both run `cargo shuyi web
      --release` over the same example glob, and an uploaded artifact must
      have a downloader in the repository's workflows or a `# kept for
      people:` comment on the upload step (fixture tests for both).
- [ ] The completion notes give the lines removed and the `wasm` job's
      minutes before and after (jobs API, this PR's run and the last
      `main` run).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Fixture tests of the two `check-workflows` rules.
- CI itself: `wasm` and `web-render` pass on this PR.

## Completion notes

*(Filled in by the session that completes the ticket.)*
