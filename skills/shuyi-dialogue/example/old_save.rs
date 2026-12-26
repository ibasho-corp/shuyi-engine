//! An older save, loaded: its story is reconciled with the declarations of
//! today's `files/talk.dlg` before a scene plays over it, and what changed
//! goes to the game's log.

use shuyi::core::prelude::StoryState;

/// The story of a save written by an older build of the game: `$visits`
/// was a true-or-false then, `$lantern` has been cut since, and
/// `$festival_done` wasn't declared yet.
const OLD_SAVE: &str = r#"{"$lantern": Bool(true), "$visits": Bool(true)}"#;

#[test]
fn old_save_is_reconciled() {
    let data = game::game().data().unwrap_or_else(|e| panic!("{e:?}"));
    let decls = &data.own.story;
    let mut story: StoryState = ron::from_str(OLD_SAVE).unwrap_or_else(|e| panic!("{e}"));

    // After loading: what changed is what the game logs.
    let changed = story.reconcile(decls);
    assert_eq!(
        changed.to_string(),
        "added $festival_done; reset $visits; dropped $lantern"
    );
    let reset: Vec<&str> = changed.reset.iter().map(|n| n.as_str()).collect();
    assert_eq!(reset, ["$visits"]);
    assert_eq!(story.get("$visits").and_then(|v| v.as_int()), Some(0));
    assert_eq!(story, decls.start());

    // Loaded again, it already matches.
    assert!(story.reconcile(decls).is_empty());
}
