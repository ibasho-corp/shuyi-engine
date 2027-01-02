---
id: "3894"
title: A file new in a folder a loader listed, or asked about, reloads it
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3894 — A file new in a folder a loader listed, or asked about, reloads it

## Context

`Hot<T>` (ADR-0071 §3) and `Loaded::reload` (ADR-0322, ticket 3891) read a
value again when a file it asked `Bundle::bytes` for changes, found or not.
A loader that lists a folder (`Bundle::files_in`, `files_under`,
`load_each`, `load_each_file`, a `TableSet`'s `folder`) never asks for a
file that isn't there yet, and one that asks `Bundle::has` first notes
nothing. So a map added to `maps/`, or an optional file that appears, is
read only after a restart. `BasicData::reload` (`crates/ui/src/basic.rs`)
works around it by hand for its languages, themes and fonts (`new_in`,
`new_text`).

## Nick input

None.

## Scope

**In:**
- The per-thread read log of `crates/assets/src/bundle.rs` (`Reads`,
  `note_read`, `reads_of`) also notes the folders listed, each with whether
  it was listed deep, and the paths `has` was asked about.
- One question on it, used by `Hot::refresh` and `Loaded::reload`: does a
  list of changed paths touch these reads? A changed path inside a listed
  folder does, as `table_list` decides what is inside.
- `bundle::recording` and `bundle::watch` answer as they do today.
- The sentence in `Loaded::reload`'s doc that says a new file isn't seen
  goes. ADR-0322 isn't edited: if its decision changes, a new ADR amends it.

**Out (do not do):**
- A deleted file, which keeps its last bytes (ADR-0071 §1).
- `BasicData::reload`, unless its workaround becomes dead code: then it
  goes in the same PR.

## Implementation steps

1. `Reads` gets the folders and the paths asked about; `files_in`,
   `files_under` and `has` note them.
2. `Reads::touched_by(changed)`, and `Hot` and `content_parts` keep the
   `Reads` in place of the `asked` set.
3. Look at `BasicData::reload`.

## Acceptance criteria

- [ ] A `Hot` value and a part that listed a folder are read again when a file appears in it, and not when one appears elsewhere.
- [ ] One that asked `has` for a file is read again when it appears.
- [ ] `bundle::recording` gives what it gave.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a folder listed shallow and deep; the root; `has` of a file that
  isn't there; the nesting of `reads_of`.
- Integration: a part over a folder of maps, with a map added.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
