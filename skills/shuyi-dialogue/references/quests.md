# A quest a scene starts

The `shuyi-dialogue` skill's *Quests a scene starts*, worked: a scene
sets a variable with `@set`, and a quest that tests it starts. The quest
counts nothing itself.

```text
@var $has_letter false
@var $letter_delivered false

@scene mayor_letter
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
  `StoryState`. After applying a scene's `player.story_changes()`, call
  `log.update(&quests, &story)`: it gives back each `QuestEvent` once
  (`Started`, `ObjectiveDone`, `Done`, `Failed`), for a toast or a sound.
- Its title, summary and objective texts are text keys, which the quest
  screen looks up in the game's text.
- `QuestEvent::Done` names the quest's sequence, if it has one
  (`with_sequence`): start a `SequenceRunner` for it.
- Declare every variable a quest reads with `@var`, as a scene's own
  tests do. A quest's tests read variables only: a character's id in one
  reads as nobody there.
