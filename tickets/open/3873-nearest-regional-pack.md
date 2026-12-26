---
id: "3873"
title: "A player whose region has no pack starts in the nearest pack of their own language, not in English"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3873 — The nearest pack of the player's language

## Context

Found by the audit of 2026-12-22, read in the code.

At the first start `Ctx::pick_lang` (`crates/ui/src/ctx.rs:1266`) asks
`best_match` (`crates/assets/src/lang/matching.rs:70`) for the game's
language that fits the system's. When neither the player's tag nor a
parent of it is offered, `match_one` takes a pack of the same language
only if it is the only one:

```rust
let only = same.next()?;
if same.next().is_some() {
    return None;
}
```

So a second regional pack makes the pick worse for everyone else:

| Player | Offered | Starts in |
| --- | --- | --- |
| `es-MX` | `en`, `es-ES`, `es-419` | English |
| `pt-AO` | `en`, `pt-BR`, `pt-PT` | English |
| `fr-BE` | `en`, `fr-CA`, `fr-FR` | English |

The first is an expected setup: stores offer Spanish as Spain's and Latin
America's.

Ticket 2253 (done) chose this rule and tests it (`pt-PT` over `pt-BR` and
`pt-AO` is `None`). Its notes give no reason but to keep Unicode's CLDR
data out. It was an agent's choice, with no ADR and no decision of
Nick's. This ticket keeps CLDR data out too: one short list stays in the
code, as the five Chinese regions do.

## Nick input

None.

## Scope

**In:** `match_one`'s last step, when several offered tags have the wanted
language.

- **Scripts first.** Candidates whose script differs from the wanted one
  are dropped, by today's rule. When the wanted tag gives no script and
  the candidates' scripts differ from each other (`zh`, `sr`), the answer
  stays `None`: a guess there could give text the player can't read.
- **The player's own list next.** If a later tag of the same language in
  `preferred` matches exactly or by a parent, that match wins. With
  `[pt-AO, pt-PT]` the answer is the `pt-PT` pack.
- **Then a fixed order:**
  1. `es-419`, for a Spanish tag of the Americas (the list below);
  2. the source, if it is of that language;
  3. the tag whose region is the language's own code: `fr-FR`, `es-ES`,
     `pt-PT`, `de-DE`;
  4. the first by tag.
- **The regions for `es-419`:** those Unicode CLDR gives `es-419` as their
  parent (`parentLocales` in its supplemental data). The worker copies the
  list into a constant and names the CLDR version in a comment.
- `best_match` has to know which offered tag is the source. Its doc says
  `offered` is "the source's tag and the packs'" and `pick_lang` puts the
  source first. Say in the doc that the first one is the source, and rely
  on it. The signature doesn't change.
- The docs of `best_match` and of the `lang` module, and the book's words
  on the first language, say the order.

**Out (do not do):**
- Which text shows when a pack lacks a key: `Lang::chain` is not touched.
- A language the player picked: `pick_lang` keeps it as it is.
- Likely scripts, aliases or language distances from CLDR.

## Implementation steps

1. Write the table of cases below as tests. Change the one that pins the
   old answer (`matching.rs:137`): `pt-PT` over `en`, `pt-BR` and `pt-AO`
   becomes `pt-AO`, the first by tag.
2. Split `match_one` into its exact and parent steps and its loose step.
   `best_match` tries, for each preferred tag, the exact steps, then the
   exact steps of the later tags of the same language, then the loose one.
3. Write the order as one sort key, so that one place holds it.

## Acceptance criteria

- [ ] `es-MX` over `en`, `es-ES`, `es-419` gives `es-419`; `es-GQ` gives
      `es-ES`.
- [ ] `fr-BE` over `en`, `fr-CA`, `fr-FR` gives `fr-FR`. `pt-AO` over `en`,
      `pt-BR`, `pt-PT` gives `pt-PT`.
- [ ] `en-AU` over a Japanese source with `en-GB` and `en-US` gives
      `en-GB`; with a source of `en-US` and a pack `en-GB` it gives
      `en-US`.
- [ ] `[fr-BE, en]` over `en`, `fr-CA`, `fr-FR` gives `fr-FR`.
- [ ] `zh-MY` over `zh-Hans` and `zh-Hant`, and `sr` over `sr-Cyrl` and
      `sr-Latn`, still give `None`. Every other existing case passes
      unchanged.
- [ ] **Guard:** a property test over random tags: when an offered tag has
      the first preferred tag's language and no candidate's script differs
      from another's or from the wanted one's, the answer is of that
      language.
- [ ] The completion notes have a `Behaviour:` line, naming the order.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- Unit: the cases above, and the answer when `offered` is shuffled after
  its first entry, which must not change.
- Property: the guard.

## Completion notes
