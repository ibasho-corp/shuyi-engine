# work/

The game's backlog: one file per work item, so sessions working at once
each add a file instead of editing one list. A new game's backlog is
empty.

A work item is `W-NNNN.md`, four digits (`W-0012.md`). Any other file
here, this README included, is no item. Its id is one past the highest
id any item ever had: an id once given is never given again, even once
its file is gone.

## The format

A `---` frontmatter, then a free body: why the item exists, and its
steps.

```markdown
---
id: "W-0012"
title: "The crop calendar screen"
blocked_by: ["W-0010"]
touches: ["crates/game/src/calendar.rs", "crates/game/files/calendar/**"]
assumes: ["D-0004"]
rank: 0
model: ""
effort: "medium"
agents: 1
done:
---

## Why

The player can't see when each crop ripens, so they plant blind.

## Steps

1. ...
```

| Field | What it is |
|---|---|
| `id` | the item's id, its file's name: `W-0012` |
| `title` | what it does, one line, not blank |
| `blocked_by` | the items it waits for, each `W-NNNN` |
| `touches` | the paths and globs it is expected to change |
| `assumes` | the decisions it builds on, each `D-NNNN` (`decisions/`) |
| `rank` | lower starts first, 0 to 65535 |
| `model` | the model it asks for; empty is any |
| `effort` | `low`, `medium`, `high`, `xhigh` or `max`; empty is any |
| `agents` | how many agents it runs with, 1 or more |
| `done` | empty while open; the day it landed, `YYYY-MM-DD` |

Every field is there, and no other. A value is quoted (`"..."`, with
`\"` and `\\` inside) or bare; a list is `["a", "b"]`. A line starting
with `#` in the frontmatter is a comment.

**`done:` is the only status.** Only the item's own landing writes it.
Whether someone has claimed an item, is working it or has set it aside
is not written here: a status field would be a second copy, and soon a
stale one.

An item is ready when it isn't done and every item it is `blocked_by`
is. Items that wait for each other, a `blocked_by` or an `assumes` that
names no entry, and `agents: 0` are mistakes.
