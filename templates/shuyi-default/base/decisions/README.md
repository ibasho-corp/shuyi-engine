# decisions/

The game's decisions: one file per decision, someone's words kept
verbatim beside the rule they make, so every later session follows the
rule and can read why. Sessions working at once each add a file instead
of editing one list. A new game has none.

A decision is `D-NNNN.ron`, four digits (`D-0004.ron`). Any other file
here, this README included, is no decision. Its id is one past the
highest id any decision ever had: an id once given is never given
again.

## The format

```ron
(
    id: "D-0004",
    words: "The well should be full every morning, I hate waiting on it.",
    by: "Sam",
    rule: "The well refills at dawn.",
    scope: ["crates/rules/src/well.rs"],
    supersedes: ["D-0002"],
    standing: true,
    provisional: false,
)
```

| Field | What it is |
|---|---|
| `id` | the decision's id, its file's name: `D-0004` |
| `words` | the words it was given in, verbatim; not blank |
| `by` | who gave them; not blank |
| `rule` | the rule they make, as the agents follow it; not blank |
| `scope` | the paths and globs it governs; `[]` is the whole game |
| `supersedes` | the decisions it replaces, each `D-NNNN` |
| `standing` | whether it holds now: `false` once another supersedes it |
| `provisional` | whether it holds only until someone confirms it |

Every field is there, and no other.

**A decision is never deleted.** One that no longer holds is superseded:
a new decision names it in `supersedes`, and its own `standing` is set
to `false`. A work item that builds on a decision names it in its
`assumes` (`work/`): a platformer's items that time a jump assume the
decision "a jump's apex hangs 0.25 s".
