---
id: "4599"
title: "The translation page shows a picture of where a line is used, and sends the work as pull requests"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4598", "4073"]
nick_input: none
completed:
---

# 4599 — The translation page shows a picture of where a line is used, and sends the work as pull requests

> **For 0.2.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.6): translation is in this release.

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle), the second half of 4598.
2. **The job:** a translator sees the button a word stands on, and hands in
   the work with one press.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** which text keys a drawn frame used, where they
   lie on it, and a change of files in one or two repositories sent for
   review.
5. **An example from another genre:** in a farming game "Water" is a
   button on one screen and a noun on another. Chinese has two words.

**What there is:**
- `Ctx`'s text calls know the key, and all but `Ctx::text` go through
  `text_styled_with_keys` (`crates/ui/src/ctx.rs`). None is recorded.
- A drawn text run keeps its words and rectangle (`TextRun`,
  `crates/ui/src/frame/glyph_buffer/runs.rs`), not its key. Text in cells
  keeps neither: it has to be found in the cells.
- 4073 draws every screen a game lists, with a collector in `Ctx`, and
  hands each to its caller. `play.ron`'s scenarios reach screens that need
  play.
- `private-assets --pin` writes the private checkout's commit into the
  pin file, once it is on that repository's `main` (ADR-0111).

## Nick input

None.

## Scope

**In:**
- **Keys, recorded.** 4073's collector also notes each key asked for and
  the words it became. Off, it costs nothing more.
- **`lang-edit <tag> --pictures`** draws the listed screens and plays the
  scenarios, headless, in the language edited. For each key it keeps up to
  three frames, of different screens.
- **The box.** The words are looked for in the frame's text runs, then in
  its cells, a wrapped text over several rows. Found once, it is boxed.
  Found twice, each is boxed. Not found, the frame is shown with "on this
  screen", and never with a guessed box.
- A line nobody asked for says "no picture of this line yet". The text a
  game reads without `Ctx` has none, and the docs say so.
- **Pictures stay on the machine:** in `target/`, git-ignored, served by
  the page's own address. No picture is put in a commit or a pull request,
  since a frame may show private art.
- **Send.** The button first lists what will go where, then acts on a
  second press, with the machine's own `git` and `gh`:
  - It commits only the pack's files and the glossary, on a new branch from
    the remote's `main`, in a worktree of its own, so the checkout's branch
    and other changes are untouched. It pushes and opens a pull request. It
    never merges, never forces a push, and skips no hook.
  - `check-leaks` runs before the public commit. A finding stops it.
  - **Two repositories:** the private pull request comes first. The page
    then says it waits. When that one is merged, *Send* opens the public
    one, with the public lines and the moved pin together.
  - Pressed again with new lines, it adds a commit to the open pull request
    of this language.
  - No `gh`, not signed in, or no right to push: the page says so in plain
    words, and the saved lines stay on disk.
- *Send* is offered on loopback only. With `--bind` it needs
  `--allow-send`, since it acts with the account of the machine's owner.

**Out (do not do):**
- Pictures in the pull request, or a hosted service.
- Merging, or watching for the merge while the page is closed.
- Hosts other than GitHub.
- A picture of a state no listed screen or scenario shows. The stops of
  2353's walk are written in a game's tests, where no tool reads them.

**Estimated size:** about 1,100 lines (code 550, tests 450, docs 100).

**Split:** past 1,000 lines, split off *Send* into a new ticket.

## Implementation steps

1. The keys in the collector, and a pure function from a frame and a text
   to its rectangles.
2. `--pictures`: the frames, their boxes, and an index by key.
3. The page's picture beside the line.
4. *Send* as a pure plan (what goes where, in which order) and a runner
   behind a trait, as `repos.rs`'s `Host` is, so tests run no `gh`.
5. The docs.

## Acceptance criteria

- [ ] In the toy, a key drawn in a text run and one drawn in cells over two
      rows each give a frame with the right rectangle.
- [ ] A key whose words aren't found gives a frame and no box.
- [ ] No picture is ever in the list of files to commit.
- [ ] Against two local bare repositories: the private change is planned
      and sent first, the public one is refused until it is on `main`, and
      then holds the moved pin.
- [ ] The checkout's branch, index and other changed files are the same
      before and after *Send*.
- [ ] A public file that quotes private text stops *Send* before a commit.
- [ ] With `--bind` and no `--allow-send`, *Send* is refused by the server.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the rectangles (twice on a frame, wrapped, wide characters, not
  there), and the plan of *Send* in each state.
- Integration: `--pictures` on the toy, *Send* on local repositories with a
  stand-in for `gh`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
