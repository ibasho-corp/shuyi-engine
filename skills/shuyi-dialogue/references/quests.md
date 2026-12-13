# A quest a scene starts

The `shuyi-dialogue` skill's *Quests a scene starts*, worked: a scene
sets a variable with `@set`, and a quest that tests it starts. The quest
counts nothing itself.

```text
@var $has_letter false
@var $letter_delivered false

@scene mayor_letter
@left mayor neutral
mayor: Would you take this letter to the smith?
@set $has_letter = true
@end
```

```rust
use shuyi::core::quest::{ObjectiveDef, QuestDef};
use shuyi::core::story::Test;

fn letter() -> Option<QuestDef> {
    let test = |text: &str| Test::parse(text).ok();
    Some(QuestDef::new(
        "letter",
        "quest.letter.title",
        "quest.letter.summary",
        test("$has_letter")?,
        vec![ObjectiveDef::new(
            "deliver",
            "quest.letter.deliver",
            test("$letter_delivered")?,
        )],
    ))
}
```

- The rules keep a `QuestLog` (`shuyi::core::prelude`) beside the
  `StoryState`. Call `log.update(&quests, &story)` once when a game
  starts or loads a save (a quest may start from the story's first
  values, or be new since the save); on a load, after
  `story.reconcile(&decls)`, so a variable the save lacks has its
  default before a quest's test reads it, since a quest that fails
  stays failed. Then call it after anything that changes
  the story: a scene's `player.story_changes()` applied, a
  sequence's `runner.run` (its `Set` steps), the game's own code setting
  a variable. It gives back each `QuestEvent` once (`Started`,
  `ObjectiveDone`, `Done`, `Failed`), for a toast or a sound, whichever
  change it followed. Called where nothing changed, it gives back
  nothing.
- Its title, summary and objective texts are text keys, which the quest
  screen looks up in the game's text.
- `QuestEvent::Done` names the quest's sequence, if it has one
  (`with_sequence`): start a `SequenceRunner` for it.
- Declare every variable a quest reads with `@var`, as a scene's own
  tests do. A quest's tests read variables only: a character's id in one
  reads as nobody there.
