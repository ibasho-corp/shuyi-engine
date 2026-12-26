//! Walking a scene's steps with their lines ([`ParsedScene::walk`]),
//! changing its texts ([`Scene::texts_mut`]), and the character policy of
//! its text ([`TextChars`]).

use super::*;

/// A short name of `step`'s kind.
fn kind<D>(step: &Step<D>) -> &'static str {
    match step {
        Step::Caption { .. } => "caption",
        Step::Place { .. } => "place",
        Step::Clear { .. } => "clear",
        Step::Say { .. } => "say",
        Step::Narrate { .. } => "narrate",
        Step::Choice { .. } => "choice",
        Step::Music(_) => "music",
        Step::Directive(_) => "directive",
        Step::If { .. } => "if",
        Step::Set { .. } => "set",
        Step::IfTest { .. } => "if_test",
    }
}

/// A scene with a reply's `@if <test>` (holding a `@set` in its `@else`)
/// inside a `@choice` inside an `@if <character>` with an `@else`.
const NESTED: &str = "\
@scene s
@left guide neutral
@right scout neutral
@if scout
@choice
* earnest: Yes.
  @if $paid
  scout: Paid.
  @else
  @set $paid = true
  @endif
* wry: No.
  > Silence.
@endchoice
@else
> Nobody.
@endif
@end
";

#[test]
fn walk_visits_every_step_once_in_file_order_with_its_line_and_what_it_is_in() {
    let (scenes, errors) = parse_dlg::<Cue>("t.dlg", NESTED);
    assert_eq!(errors, []);
    let mut seen = Vec::new();
    scenes[0].walk(|at| {
        seen.push((kind(at.step), at.line, at.depth, at.in_reply, at.in_if));
    });
    assert_eq!(
        seen,
        [
            ("place", 2, 0, false, false),
            ("place", 3, 0, false, false),
            ("if", 4, 0, false, false),
            ("choice", 5, 1, false, true),
            ("if_test", 7, 2, true, true),
            ("say", 8, 3, true, true),
            ("set", 10, 3, true, true),
            ("narrate", 13, 2, true, true),
            ("narrate", 16, 1, false, true),
        ]
    );
}

#[test]
fn walk_tells_which_part_of_its_innermost_block_each_step_is_in() {
    let (scenes, _) = parse_dlg::<Cue>("t.dlg", NESTED);
    let mut seen = Vec::new();
    scenes[0].walk(|at| seen.push((kind(at.step), at.line, at.part)));
    assert_eq!(
        seen,
        [
            ("place", 2, None),
            ("place", 3, None),
            ("if", 4, None),
            ("choice", 5, Some(0)),
            ("if_test", 7, Some(0)),
            ("say", 8, Some(0)),
            ("set", 10, Some(1)),
            ("narrate", 13, Some(1)),
            ("narrate", 16, Some(1)),
        ]
    );
}

#[test]
fn walk_gives_a_block_the_lines_of_its_parts() {
    let (scenes, _) = parse_dlg::<Cue>("t.dlg", NESTED);
    let mut parts = Vec::new();
    scenes[0].walk(|at| {
        let lines: Vec<u32> = at.parts.iter().map(|p| p.line).collect();
        parts.push((kind(at.step), lines));
    });
    let blocks: Vec<_> = parts.into_iter().filter(|(_, l)| !l.is_empty()).collect();
    assert_eq!(
        blocks,
        [
            ("if", vec![4, 15]),
            ("choice", vec![6, 12]),
            ("if_test", vec![7, 9]),
        ]
    );
}

#[test]
fn walk_over_a_scene_built_in_code_gives_line_zero() {
    let scene = ParsedScene::<Cue> {
        scene: Scene {
            id: "s".into(),
            steps: vec![Step::If {
                character: id("scout"),
                then: vec![narrate("Here.")],
                otherwise: vec![narrate("Gone.")],
            }],
        },
        file: "t.dlg".into(),
        line: 1,
        lines: Lines::default(),
    };
    let mut seen = Vec::new();
    scene.walk(|at| seen.push((kind(at.step), at.line, at.depth, at.parts.len())));
    assert_eq!(
        seen,
        [("if", 0, 0, 0), ("narrate", 0, 1, 0), ("narrate", 0, 1, 0)]
    );
}

#[test]
fn texts_mut_changes_every_text_a_player_reads_and_nothing_else() {
    let src = "\
@scene s
@caption the gate
@left guide neutral
guide (quietly): hello
> (slow): rain
@choice
* earnest: yes
  > good
  @if scout
  guide: and you
  @endif
* wry: no
@endchoice
@if $paid
@set $paid = false
guide: paid
@else
> unpaid
@endif
@music storm
@weather fog
@end
";
    let (mut scenes, errors) = parse_dlg::<Cue>("t.dlg", src);
    assert_eq!(errors, []);
    let scene = &mut scenes[0].scene;
    let mut seen = Vec::new();
    scene.texts_mut(|text| {
        seen.push(text.clone());
        text.make_ascii_uppercase();
    });
    assert_eq!(
        seen,
        [
            "the gate", "hello", "rain", "yes", "good", "and you", "no", "paid", "unpaid"
        ]
    );
    let expected = "\
@scene s
@caption THE GATE
@left guide neutral
guide (quietly): HELLO
> (slow): RAIN
@choice
* earnest: YES
  > GOOD
  @if scout
  guide: AND YOU
  @endif
* wry: NO
@endchoice
@if $paid
@set $paid = false
guide: PAID
@else
> UNPAID
@endif
@music storm
@weather fog
@end
";
    assert_eq!(print_scene(scene), expected);
}

#[test]
fn texts_mut_keeps_the_line_ids_until_they_are_assigned_again() {
    let (mut scenes, _) = parse_dlg::<Cue>("t.dlg", "@scene s\n> rain\n@end\n");
    let scene = &mut scenes[0].scene;
    let before = scene.lines()[0].id.clone();
    scene.texts_mut(|text| text.push('!'));
    assert_eq!(scene.lines()[0].id, &before);
    scene.assign_line_ids();
    assert_ne!(scene.lines()[0].id, &before);
}

#[test]
fn texts_with_ids_mut_gives_each_line_its_id_in_the_order_of_lines_and_a_caption_none() {
    let src = "\
@scene s
@caption rain
> rain
@choice
* earnest: rain
  @caption rain
  > rain
@endchoice
@end
";
    let (mut scenes, errors) = parse_dlg::<Cue>("t.dlg", src);
    assert_eq!(errors, []);
    let scene = &mut scenes[0].scene;
    let ids: Vec<LineId> = scene.lines().iter().map(|l| l.id.clone()).collect();
    let mut seen = Vec::new();
    scene.texts_with_ids_mut(|id, text| {
        seen.push(id.cloned());
        if id.is_some() {
            text.push('!');
        }
    });
    let lines: Vec<Option<LineId>> = ids.into_iter().map(Some).collect();
    assert_eq!(
        seen,
        [
            None,
            lines[0].clone(),
            lines[1].clone(),
            None,
            lines[2].clone()
        ]
    );
    let texts: Vec<&str> = scene.lines().iter().map(|l| l.text).collect();
    assert_eq!(texts, ["rain!", "rain!", "rain!"]);
    let mut captions = Vec::new();
    scene.texts_mut(|text| captions.push(text.clone()));
    assert_eq!(captions, ["rain", "rain!", "rain!", "rain", "rain!"]);
}

// --- The character policy ---------------------------------------------------

/// The errors of `src` read with `text_chars`, as `file:line:column: message`.
fn char_errors(src: &str, text_chars: TextChars) -> Vec<String> {
    let (_, errors) = parse_dlg_file_with::<Cue>("t.dlg", src, text_chars);
    errors.iter().map(ToString::to_string).collect()
}

#[test]
fn ascii_refuses_typographic_punctuation_at_its_column_suggesting_its_spelling() {
    let src = "@scene a\n> It\u{2019}s late\u{2026}\n@end\n";
    assert_eq!(
        char_errors(src, TextChars::Ascii),
        [
            "t.dlg:2:5: '\u{2019}' (U+2019) in dialogue text isn't plain ASCII; write ' instead",
            "t.dlg:2:12: '\u{2026}' (U+2026) in dialogue text isn't plain ASCII; write ... instead",
        ]
    );
    assert_eq!(char_errors(src, TextChars::Any), Vec::<String>::new());
}

#[test]
fn ascii_leaves_comments_alone() {
    let src = "# It\u{2019}s late\u{2026}\n@scene a\n  # caf\u{e9}\u{2026}\n> Fine.\n@end\n";
    assert_eq!(char_errors(src, TextChars::Ascii), Vec::<String>::new());
}

#[test]
fn ascii_checks_every_kind_of_text() {
    let src = "\
@scene a
@left guide neutral
@caption Caf\u{e9}
guide (\u{e9}): Caf\u{e9}
  caf\u{e9}
> Caf\u{e9}
@delivery \u{e9}
@choice
* earnest: Caf\u{e9}
  > Caf\u{e9}
* wry: No.
@endchoice
@end
";
    let errors = char_errors(src, TextChars::Ascii);
    let at: Vec<&str> = errors
        .iter()
        .map(|e| e.split_once(": ").map_or("", |(at, _)| at))
        .collect();
    assert_eq!(
        at,
        [
            "t.dlg:3:13",
            "t.dlg:4:15",
            "t.dlg:4:8",
            "t.dlg:5:6",
            "t.dlg:6:6",
            "t.dlg:7:11",
            "t.dlg:9:15",
            "t.dlg:10:8",
        ]
    );
    // A character with no ASCII spelling suggests none.
    assert!(errors[0].ends_with("(U+00E9) in dialogue text isn't plain ASCII"));
}

#[test]
fn ascii_still_names_a_control_character_as_any_does() {
    let src = "@scene a\n> It\u{7}s\n@end\n";
    assert_eq!(
        char_errors(src, TextChars::Ascii),
        char_errors(src, TextChars::Any)
    );
    for c in [' ', '~', 'a', '\''] {
        assert_eq!(TextChars::Ascii.problem(c), None, "{c:?}");
    }
    for c in ['\u{7f}', '\u{a0}', '\u{e9}'] {
        assert!(TextChars::Ascii.problem(c).is_some(), "{c:?}");
    }
}

#[test]
fn the_limits_policy_reaches_the_scripts_loaders() {
    let src = scene("guide: It\u{2019}s late.");
    assert_eq!(errors(&src), Vec::<String>::new());
    let rules = Rules {
        limits: LIMITS.with_text_chars(TextChars::Ascii),
        ..Rules::default()
    };
    assert_eq!(
        errors_with(&src, &rules),
        ["t.dlg:4:10: '\u{2019}' (U+2019) in dialogue text isn't plain ASCII; write ' instead"]
    );
    let files = [("t.dlg".to_owned(), Some(src.as_str()))];
    let from_files = scripts_from_files(&files, &rules).err().unwrap_or_default();
    assert_eq!(from_files.len(), 1);
    assert_eq!(DialogueLimits::new(40, 3).text_chars, TextChars::Any);
}

// --- The property -----------------------------------------------------------

/// How many steps `steps` holds, its blocks' steps counted too.
fn count<D>(steps: &[Step<D>]) -> usize {
    steps
        .iter()
        .map(|step| {
            1 + match step {
                Step::Choice { options } => options.iter().map(|o| count(&o.steps)).sum(),
                Step::If {
                    then, otherwise, ..
                }
                | Step::IfTest {
                    then, otherwise, ..
                } => count(then) + count(otherwise),
                _ => 0,
            }
        })
        .sum()
}

proptest! {
    /// `walk` visits as many steps as the scene has, each with its own line
    /// of the file, in file order.
    #[test]
    fn walk_visits_every_step(id in arb_id(), steps in proptest::collection::vec(arb_step(), 0..12)) {
        let scene = Scene { id, steps };
        let (parsed, errors) = parse_dlg::<Cue>("t.dlg", &print_scene(&scene));
        prop_assert_eq!(errors, vec![]);
        let mut lines = Vec::new();
        parsed[0].walk(|at| lines.push(at.line));
        prop_assert_eq!(lines.len(), count(&scene.steps));
        prop_assert!(lines.windows(2).all(|w| w[0] < w[1]), "{:?}", lines);
        prop_assert!(lines.first().is_none_or(|&first| first > 1));
    }
}
