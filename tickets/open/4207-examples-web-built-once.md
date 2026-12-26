---
id: "4207"
title: "CI builds the examples' web releases once, and the site's demos are optimized as an exported game is"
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

# 4207 — The examples' web releases are built once, and the site's demos are optimized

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

**The site's demos aren't optimized.** `.github/workflows/pages.yml` runs
`cargo shuyi web --release` for the examples (line 174) and the
tutorial's steps (line 193), and never installs Binaryen, as `export.yml`
(lines 98-103) does. Pages run 50916379764's log says `wasm-opt isn't
installed` 13 times: 3 examples and 10 steps. Nobody read it, as a
missing `wasm-opt` fails a build only when the export asks for it
(`require_wasm_opt`, `crates/cli/src/web.rs:492`). So players on the
website download a bigger game than an export gives: Hello, Grid's
published program was 4,931,064 bytes.

**Either order with 3909:** if 3909 is done, `web-render` still feeds the
coverage job as 3909 left it, with the needle checks added here; if not,
3909 keeps the needle checks in `web-render`'s loop when it moves
coverage.

**Either order with 4295:** if 4295 is done, `pages.yml` builds each of the
book's steps through `site/build-step-web.sh`: put the check of the output
for a missing or failed `wasm-opt` round the script's call; if not, put it
in today's loop (`pages.yml:189-200`), and 4295 keeps it round its call.

Amended 2026-12-22 (audit): the guard reads the artifacts only, not the
shell loops.

## Nick input

None.

## Scope

**In:**
- Delete the `wasm` job's *Build each example for the web* step and the
  `examples-web` upload.
- Move the three `NOTICES.txt` needle checks into `web-render`'s loop,
  right after its `cargo shuyi web --release`.
- Keep `wasm`'s check, verify and wasm clippy steps.
- `pages.yml` installs Binaryen as `export.yml` does, before it builds
  the examples, and prints `wasm-opt --version`, which fails the job when
  it is missing.
- The two build steps of `pages.yml` keep the builds' output, and fail
  when it holds `wasm-opt isn't installed` or `wasm-opt failed`. No new
  flag on `shuyi web`.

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
  checks: a separate, measured change if wanted; not here (4295 tries it
  on the book's steps).
- What `pages.yml` builds, or when.

## Implementation steps

1. `ci.yml`: delete `:323-345` (the comment, the step and the upload).
2. `ci.yml` `web-render` loop: add the needle loop after the build.
3. If the `wasm` job's row in `tools/ci-jobs.ron` changes by more than
   the ledger's tolerance, `cargo xtask ci-jobs --measure` after merge
   updates it (note it in the completion notes).

4. `pages.yml`: Binaryen, then the check of the output.

## Acceptance criteria

- [ ] A Pages run's log holds no `wasm-opt` warning (the first run on
      `main` after the merge, or a dispatched one), and the notes give
      Hello, Grid's published size before and after.
- [ ] `grep -n "examples-web\|web-builds" .github/workflows/ci.yml` finds
      nothing.
- [ ] `web-render` still fails when a build's `NOTICES.txt` lacks a
      needle (shown once on a scratch branch with a needle changed, or
      argued in the notes from the moved lines).
- [ ] **Guard:** a `check-workflows` rule (`crates/xtask/src/workflows.rs`):
      an uploaded artifact must have a downloader in the repository's
      workflows or a `# kept for people:` comment on the upload step
      (fixture tests for both). No rule reads what a `run:` script does: a
      loop over the examples is easily reworded, and `examples-web` had no
      reader, which this rule sees.
- [ ] The completion notes give the lines removed and the `wasm` job's
      minutes before and after (jobs API, this PR's run and the last
      `main` run).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Fixture tests of the `check-workflows` rule.
- CI itself: `wasm` and `web-render` pass on this PR.

## Completion notes

*(Filled in by the session that completes the ticket.)*
