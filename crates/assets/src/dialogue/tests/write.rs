//! Tests of [`write_scene`] and [`remove_scene`]: Hello, Grid's intro,
//! small hand-written scenes, and random edits of random scenes written
//! into sources with comment and `@delivery` lines between their steps.

use super::*;

/// Hello, Grid's intro scene, as the example ships it.
const INTRO: &str = include_str!("../../../../../examples/hello-grid/files/intro.dlg");

/// The first scene of `source`, which parses with no error.
fn scene_of(source: &str) -> Scene<Cue> {
    let (parsed, errors) = parse_dlg::<Cue>("t.dlg", source);
    assert_eq!(errors, []);
    parsed[0].scene.clone()
}

/// `scene` written into `source`.
fn write(source: &str, scene: &Scene<Cue>) -> String {
    write_scene::<Cue>("t.dlg", source, scene).unwrap()
}

/// Checks that `written` parses with no error, its scene `scene.id` being
/// `scene` (line ids aside).
fn reads_as(written: &str, scene: &Scene<Cue>) {
    let (parsed, errors) = parse_dlg::<Cue>("t.dlg", written);
    assert_eq!(errors, [], "{written}");
    let found = parsed.iter().find(|p| p.scene.id == scene.id).unwrap();
    assert_eq!(bare(&found.scene.steps), bare(&scene.steps), "{written}");
}

/// `steps`'s text step `i` with `text`.
fn retext(steps: &mut [TStep], i: usize, new: &str) {
    match &mut steps[i] {
        Step::Say { text, .. } | Step::Narrate { text, .. } => *text = new.to_owned(),
        other => panic!("not a text step: {other:?}"),
    }
}

#[test]
fn changing_a_line_of_the_intro_changes_only_that_line() {
    let mut scene = scene_of(INTRO);
    retext(&mut scene.steps, 3, "After each move the foe steps closer.");
    let written = write(INTRO, &scene);
    let old = "guide: After each of your moves the foe steps one tile toward you. If it steps onto you, you lose.";
    assert_eq!(
        written,
        INTRO.replace(old, "guide: After each move the foe steps closer.")
    );
    assert!(written.starts_with(&INTRO[..INTRO.find("@scene").unwrap()]));
    reads_as(&written, &scene);
}

#[test]
fn a_narration_added_after_the_portrait_is_one_line_after_it() {
    let mut scene = scene_of(INTRO);
    scene.steps.insert(1, narrate("The wind picks up."));
    let written = write(INTRO, &scene);
    assert_eq!(
        written,
        INTRO.replace(
            "@left guide calm\n",
            "@left guide calm\n> The wind picks up.\n"
        )
    );
    reads_as(&written, &scene);
}

#[test]
fn emptying_the_otherwise_part_takes_out_its_else_and_its_lines() {
    let mut scene = scene_of(INTRO);
    let Step::If { otherwise, .. } = &mut scene.steps[4] else {
        panic!("not an @if");
    };
    otherwise.clear();
    let written = write(INTRO, &scene);
    assert_eq!(
        written,
        INTRO.replace(
            "@else\n> The foe trips now and then. Nobody wishes you luck.\n",
            ""
        )
    );
    assert!(written.contains("@if guide\nguide: It trips now and then. Good luck!\n@endif\n"));
    reads_as(&written, &scene);
}

#[test]
fn an_otherwise_part_added_gets_its_else_before_the_endif() {
    let source = "@scene a\n@if m\n# then\nm: Hi.\n# end of then\n@endif\n@end\n";
    let mut scene = scene_of(source);
    let Step::If { otherwise, .. } = &mut scene.steps[0] else {
        panic!("not an @if");
    };
    otherwise.push(narrate("Nobody."));
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\n@if m\n# then\nm: Hi.\n# end of then\n@else\n> Nobody.\n@endif\n@end\n"
    );
    reads_as(&written, &scene);
}

#[test]
fn a_changed_line_under_a_delivery_names_no_direction_it_has() {
    let source = "@scene a\n@delivery low\nm: One.\nm: Two.\n@end\n";
    let mut scene = scene_of(source);
    retext(&mut scene.steps, 1, "Three.");
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\n@delivery low\nm: One.\nm: Three.\n@end\n"
    );
    reads_as(&written, &scene);
}

#[test]
fn a_line_with_no_direction_under_a_delivery_is_written_clear_of_it() {
    let source = "@scene a\n@delivery low\nm: One.\nm: Two.\n@end\n";
    let mut scene = scene_of(source);
    scene.steps.push(narrate("Plain."));
    if let Step::Say { direction, .. } = &mut scene.steps[0] {
        *direction = Some("loud".into());
    }
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\n@delivery low\nm (loud): One.\nm: Two.\n\
         @delivery clear\n> Plain.\n@delivery low\n@end\n"
    );
    reads_as(&written, &scene);
}

#[test]
fn a_changed_continued_line_is_written_on_one_line_and_its_comment_stays() {
    let source = "@scene a\nm: One\n# between\n  and two.\nm: Three.\n@end\n";
    let mut scene = scene_of(source);
    assert_eq!(scene.steps[0].text(), Some("One and two."));
    retext(&mut scene.steps, 0, "Only one.");
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\nm: Only one.\n# between\nm: Three.\n@end\n"
    );
    reads_as(&written, &scene);
}

#[test]
fn a_kept_continued_line_stays_as_it_is() {
    let source = "@scene a\nm: One\n# between\n  and two.\nm: Three.\n@end\n";
    let mut scene = scene_of(source);
    scene.steps.remove(1);
    let written = write(source, &scene);
    assert_eq!(written, "@scene a\nm: One\n# between\n  and two.\n@end\n");
}

#[test]
fn of_two_same_lines_the_earlier_is_kept() {
    let source = "@scene a\n# one\nm: A.\n# two\nm: A.\n@end\n";
    let mut scene = scene_of(source);
    scene.steps.pop();
    assert_eq!(
        write(source, &scene),
        "@scene a\n# one\nm: A.\n# two\n@end\n"
    );
}

#[test]
fn a_changed_continued_reaction_line_is_written_on_one_line() {
    let source =
        "@scene a\n@choice\n* a: One.\n  m: Yes\n    and yes.\n* b: Two.\n@endchoice\n@end\n";
    let mut scene = scene_of(source);
    let Step::Choice { options } = &mut scene.steps[0] else {
        panic!("not a @choice");
    };
    assert_eq!(options[0].steps[0].text(), Some("Yes and yes."));
    retext(&mut options[0].steps, 0, "No.");
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\n@choice\n* a: One.\n  m: No.\n* b: Two.\n@endchoice\n@end\n"
    );
    reads_as(&written, &scene);
}

#[test]
fn a_test_block_keeps_its_delivery_inside() {
    let source = "@scene a\n@if $met and m\n@delivery low\nm: Again.\n@else\nm: Hello.\n@endif\nm: Bye.\n@end\n";
    let mut scene = scene_of(source);
    assert!(matches!(scene.steps[0], Step::IfTest { .. }));
    let Step::IfTest {
        then, otherwise, ..
    } = &mut scene.steps[0]
    else {
        panic!("not an @if test");
    };
    retext(then, 0, "Once more.");
    then.push(narrate("A nod."));
    retext(otherwise, 0, "Hi.");
    scene.steps.push(say("m", None, "Go."));
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\n@if $met and m\n@delivery low\nm: Once more.\n\
         @delivery clear\n> A nod.\n@delivery low\n@else\nm: Hi.\n@endif\nm: Bye.\nm: Go.\n@end\n"
    );
    reads_as(&written, &scene);
}

#[test]
fn a_scene_built_with_no_line_ids_changes_nothing() {
    let source = "@scene a\n@left m  calm\nm:  Hi there.\n@choice\n*  a:  One.\n  m:  Yes.\n\
                  * b: Two.\n@endchoice\n@if m\n>  Here.\n@endif\n@end\n";
    let mut scene = scene_of(source);
    scene.steps = bare(&scene.steps);
    assert_eq!(write(source, &scene), source);
}

#[test]
fn a_direction_its_line_cant_hold_is_a_delivery_of_its_own() {
    let source = "@scene a\n@delivery a):b\n> Before.\n@delivery c:d\nm: Said.\n@delivery clear\n\
                  > Plain.\n@end\n";
    let mut scene = scene_of(source);
    let (before, said) = (scene.steps[0].clone(), scene.steps[1].clone());
    scene.steps.push(before);
    scene.steps.push(said);
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\n@delivery a):b\n> Before.\n@delivery c:d\nm: Said.\n@delivery clear\n\
         > Plain.\n@delivery a):b\n> Before.\n@delivery clear\n@delivery c:d\nm: Said.\n\
         @delivery clear\n@end\n"
    );
    reads_as(&written, &scene);
    // A scene of its own, written whole, keeps them too.
    let alone = Scene::new("b", scene.steps.clone());
    reads_as(&write(source, &alone), &alone);
    reads_as(&print_scene(&alone), &alone);
}

#[test]
fn a_block_puts_back_the_delivery_it_opened_under() {
    let source = "@scene a\n@if m\n@delivery low\nm: In.\n@endif\nm: Out.\n@end\n";
    let mut scene = scene_of(source);
    scene.steps.push(say("m", None, "Next."));
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\n@if m\n@delivery low\nm: In.\n@endif\nm: Out.\nm: Next.\n@end\n"
    );
    reads_as(&written, &scene);
}

#[test]
fn a_direction_its_line_cant_hold_puts_back_the_delivery_in_force() {
    let source = "@scene a\n@delivery low\nm: One.\nm: Two.\n@end\n";
    let mut scene = scene_of(source);
    let step = Step::Narrate {
        text: "Between.".into(),
        direction: Some("a):b".into()),
        line: LineId::default(),
    };
    scene.steps.insert(1, step);
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\n@delivery low\nm: One.\n@delivery a):b\n> Between.\n@delivery low\nm: Two.\n@end\n"
    );
    reads_as(&written, &scene);
}

#[test]
fn a_narration_names_a_direction_with_a_colon_in_its_own_brackets() {
    let source = "@scene a\n> Before.\n@end\n";
    let mut scene = scene_of(source);
    scene.steps.push(Step::Narrate {
        text: "After.".into(),
        direction: Some("c:d".into()),
        line: LineId::default(),
    });
    let written = write(source, &scene);
    assert_eq!(written, "@scene a\n> Before.\n> (c:d): After.\n@end\n");
    reads_as(&written, &scene);
}

#[test]
fn a_comment_in_a_choice_leaves_its_reply_s_delivery() {
    let source = "@scene a\n@choice\n* a: One.\n  @delivery low\n  m: Yes.\n# about it\n  m: Two.\n\
                  * b: Other.\n@endchoice\n@end\n";
    let mut scene = scene_of(source);
    let Step::Choice { options } = &mut scene.steps[0] else {
        panic!("not a @choice");
    };
    options[0].steps.push(say("m", None, "Three."));
    options[1].steps.push(say("m", None, "New."));
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\n@choice\n* a: One.\n  @delivery low\n  m: Yes.\n# about it\n  m: Two.\n\
         \x20 @delivery clear\n  m: Three.\n  @delivery low\n* b: Other.\n  m: New.\n\
         @endchoice\n@end\n"
    );
    reads_as(&written, &scene);
}

#[test]
fn an_empty_else_stays_when_the_other_part_changes() {
    let source = "@scene a\n@if m\nm: Hi.\n@else\n@endif\n@end\n";
    let mut scene = scene_of(source);
    let Step::If { then, .. } = &mut scene.steps[0] else {
        panic!("not an @if");
    };
    retext(then, 0, "Hello.");
    let written = write(source, &scene);
    assert_eq!(written, "@scene a\n@if m\nm: Hello.\n@else\n@endif\n@end\n");
    reads_as(&written, &scene);
}

#[test]
fn a_choice_built_with_no_line_ids_is_found_where_it_moved() {
    let source = "@scene a\n@choice\n*  a:  One.\n* b: Two.\n@endchoice\n> After.\n@end\n";
    let mut scene = scene_of(source);
    scene.steps = bare(&scene.steps);
    scene.steps.swap(0, 1);
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\n> After.\n@choice\n*  a:  One.\n* b: Two.\n@endchoice\n@end\n"
    );
    reads_as(&written, &scene);
}

#[test]
fn an_if_block_built_with_no_line_ids_is_found_where_it_moved() {
    let source = "@scene a\n@if m\nm:  Hi.\n@else\n>  Nobody.\n@endif\n> After.\n@end\n";
    let mut scene = scene_of(source);
    scene.steps = bare(&scene.steps);
    scene.steps.swap(0, 1);
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\n> After.\n@if m\nm:  Hi.\n@else\n>  Nobody.\n@endif\n@end\n"
    );
    reads_as(&written, &scene);
}

#[test]
fn a_choice_is_lined_up_inside() {
    let source = "@scene a\n@choice\n* earnest: Then we wait.\n  # agreed\n  m: Agreed.\n\
                  *  wry:  Then we pay.\n  @delivery low\n  m: Fine.\n@endchoice\nm: Off we go.\n@end\n";
    let mut scene = scene_of(source);
    let Step::Choice { options } = &mut scene.steps[0] else {
        panic!("not a @choice");
    };
    options[0].text = "We wait.".into();
    options[0].steps.push(say("m", None, "Long."));
    retext(&mut options[1].steps, 0, "Very well.");
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\n@choice\n* earnest: We wait.\n  # agreed\n  m: Agreed.\n  m: Long.\n\
         *  wry:  Then we pay.\n  @delivery low\n  m: Very well.\n@endchoice\nm: Off we go.\n@end\n"
    );
    reads_as(&written, &scene);
}

#[test]
fn a_removed_block_takes_its_deliveries_and_leaves_its_comments() {
    let source = "@scene a\n@delivery soft\n@choice\n* a: One.\n  # why\n  @delivery low\n  m: Yes.\n\
                  * b: Two.\n@endchoice\nm: After.\n@end\n";
    let mut scene = scene_of(source);
    scene.steps.remove(0);
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\n@delivery soft\n  # why\nm: After.\n@end\n"
    );
    reads_as(&written, &scene);
}

#[test]
fn a_block_of_another_shape_is_written_whole_after_its_comments() {
    let source = "@scene a\n@if m\n# inside\nm: Hi.\n@endif\n@end\n";
    let mut scene = scene_of(source);
    scene.steps[0] = Step::If {
        character: id("n"),
        then: vec![say("n", None, "Hey.")],
        otherwise: Vec::new(),
    };
    let written = write(source, &scene);
    assert_eq!(
        written,
        "@scene a\n# inside\n@if n\nn: Hey.\n@endif\n@end\n"
    );
    reads_as(&written, &scene);
}

#[test]
fn new_lines_end_as_the_first_line_does() {
    let source = "# crlf\r\n@scene a\r\nm: One.\r\n@end\r\n";
    let mut scene = scene_of(source);
    scene.steps.push(say("m", None, "Two."));
    let written = write(source, &scene);
    assert_eq!(
        written,
        "# crlf\r\n@scene a\r\nm: One.\r\nm: Two.\r\n@end\r\n"
    );
    let other = Scene::new("b", vec![narrate("B.")]);
    assert_eq!(
        write(source, &other),
        "# crlf\r\n@scene a\r\nm: One.\r\n@end\r\n\r\n@scene b\r\n> B.\r\n@end\r\n"
    );
}

#[test]
fn a_new_scene_is_added_at_the_end_after_one_blank_line() {
    let scene = Scene::new("b", vec![narrate("B.")]);
    let printed = "@scene b\n> B.\n@end\n";
    let source = "@scene a\n@end\n";
    assert_eq!(write(source, &scene), format!("{source}\n{printed}"));
    assert_eq!(
        write("@scene a\n@end", &scene),
        format!("{source}\n{printed}")
    );
    assert_eq!(
        write("@scene a\n@end\n\n", &scene),
        format!("{source}\n{printed}")
    );
    assert_eq!(write("", &scene), printed);
}

#[test]
fn removing_a_scene_keeps_the_scenes_around_it() {
    let before = "# first\n@scene a\nm: A.\n@end\n\n";
    let after = "@scene c\nm: C.\n@end\n";
    let source = format!("{before}# about b\n@scene b\n# inside b\nm: B.\n@end\n\n{after}");
    let removed = remove_scene::<Cue>("t.dlg", &source, "b").unwrap();
    assert_eq!(removed, format!("{before}# about b\n{after}"));
    assert_eq!(
        remove_scene::<Cue>("t.dlg", "@scene a\n@end\n@scene b\n@end", "b").unwrap(),
        "@scene a\n@end\n"
    );
    assert_eq!(
        remove_scene::<Cue>("t.dlg", "@scene a\n@end\n", "a").unwrap(),
        ""
    );
}

#[test]
fn every_write_error() {
    let missing = remove_scene::<Cue>("t.dlg", "@scene a\n@end\n", "b");
    assert_eq!(missing, Err(WriteError::NoScene("b".into())));
    assert_eq!(
        missing.unwrap_err().to_string(),
        "the source has no scene \"b\""
    );
    let broken = "@scene a\nm: One.\n";
    for error in [
        write_scene::<Cue>("t.dlg", broken, &Scene::new("a", Vec::new())).unwrap_err(),
        remove_scene::<Cue>("t.dlg", broken, "a").unwrap_err(),
    ] {
        let WriteError::Parse(errors) = &error else {
            panic!("{error:?}");
        };
        assert_eq!(errors.len(), 1);
        assert!(
            error
                .to_string()
                .starts_with("the source doesn't parse:\n  t.dlg:1")
        );
    }
}

/// `printed` (a file as `print_scene` writes its scenes) with, before line
/// `k` of a scene, a comment line, a `@delivery` line or nothing, as
/// `notes[k]` says.
fn with_notes(printed: &str, notes: &[u8]) -> String {
    let mut out = String::new();
    let mut in_choice = false;
    let mut in_scene = false;
    let mut previous = "";
    for (k, line) in printed.split_terminator('\n').enumerate() {
        let indent = if in_choice { "  " } else { "" };
        let directive = in_scene && previous != "@choice";
        let note = match notes.get(k).copied().unwrap_or(0) % 6 {
            1 => Some(format!("# note {k}")),
            2 if directive => Some("@delivery low".to_owned()),
            3 if directive => Some("@delivery clear".to_owned()),
            4 if directive => Some("@delivery a):b".to_owned()),
            5 if directive => Some("@delivery c:d".to_owned()),
            _ => None,
        };
        // A comment in a `@choice` is anywhere: at no indent too.
        let indent = if k % 3 == 0 && note.as_ref().is_some_and(|n| n.starts_with('#')) {
            ""
        } else {
            indent
        };
        if let Some(note) = note {
            for part in [indent, &note, "\n"] {
                out.push_str(part);
            }
        }
        out.push_str(line);
        out.push('\n');
        match line {
            "@choice" => in_choice = true,
            "@endchoice" => in_choice = false,
            "@end" => in_scene = false,
            _ => in_scene |= line.starts_with("@scene "),
        }
        previous = line;
    }
    out
}

/// The comment lines of `text`, in order.
fn comments(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| line.trim_start().starts_with('#'))
        .collect()
}

/// An edit of a list of steps.
#[derive(Debug, Clone)]
enum Edit {
    /// Adds the step at the place.
    Insert(usize, TStep),
    /// Puts the step in place of the step there.
    Replace(usize, TStep),
    /// Takes the step there out.
    Remove(usize),
    /// Gives the text step there this direction.
    Direct(usize, Option<&'static str>),
    /// Changes the inside of the block there: adds the step to its first
    /// part, empties its last part or adds the step to it.
    Inside(usize, u8, TStep),
}

fn arb_edit() -> impl Strategy<Value = Edit> {
    let at = 0..12_usize;
    let direction = prop_oneof![
        Just(None),
        Just(Some("low")),
        Just(Some("loud")),
        Just(Some("a):b")),
        Just(Some("c:d")),
    ];
    prop_oneof![
        (at.clone(), arb_step()).prop_map(|(at, step)| Edit::Insert(at, step)),
        (at.clone(), arb_step()).prop_map(|(at, step)| Edit::Replace(at, step)),
        at.clone().prop_map(Edit::Remove),
        (at.clone(), direction).prop_map(|(at, direction)| Edit::Direct(at, direction)),
        (at, any::<u8>(), arb_with_ifs(arb_simple_step()))
            .prop_map(|(at, how, step)| Edit::Inside(at, how, step)),
    ]
}

/// `steps` with `edit` made.
fn edited(mut steps: Vec<TStep>, edit: Edit) -> Vec<TStep> {
    let len = steps.len();
    match edit {
        Edit::Insert(at, step) => steps.insert(at % (len + 1), step),
        Edit::Replace(at, step) if len > 0 => steps[at % len] = step,
        Edit::Remove(at) if len > 0 => {
            steps.remove(at % len);
        }
        Edit::Direct(at, to) if len > 0 => {
            if let Step::Say { direction, .. } | Step::Narrate { direction, .. } =
                &mut steps[at % len]
            {
                *direction = to.map(Into::into);
            }
        }
        Edit::Inside(at, how, step) if len > 0 => match &mut steps[at % len] {
            Step::Choice { options } if !options.is_empty() => match how % 3 {
                0 => options[0].steps.push(step),
                1 => options[0].text = "Changed.".into(),
                _ => options.last_mut().unwrap().steps.clear(),
            },
            Step::If {
                then, otherwise, ..
            }
            | Step::IfTest {
                then, otherwise, ..
            } => match how % 3 {
                0 => then.push(step),
                1 => otherwise.clear(),
                _ => otherwise.push(step),
            },
            _ => {}
        },
        _ => {}
    }
    steps
}

/// The source the properties edit: a comment, `scene` printed with
/// comment and `@delivery` lines as `notes` says, and another scene.
fn noted_source(scene: &Scene<Cue>, notes: &[u8]) -> (String, String) {
    let other = print_scene(&Scene::new("zz_other", vec![narrate("Other.")]));
    let mut source = with_notes(&format!("# head\n{}", print_scene(scene)), notes);
    let tail = format!("\n# between\n{other}");
    source.push_str(&tail);
    (source, tail)
}

/// `steps` with the direction `DIRECTIONS[picks[k] % 5]` given to their
/// text step `k`, at every depth.
fn directed(steps: &mut [TStep], picks: &[u8], next: &mut usize) {
    const DIRECTIONS: [Option<&str>; 5] =
        [None, Some("low"), Some("a):b"), Some("c:d"), Some("(x)")];
    for step in steps {
        match step {
            Step::Say { direction, .. } | Step::Narrate { direction, .. } => {
                let pick = picks.get(*next).copied().unwrap_or(0);
                *direction = DIRECTIONS[usize::from(pick) % DIRECTIONS.len()].map(Into::into);
                *next += 1;
            }
            Step::Choice { options } => {
                for option in options {
                    directed(&mut option.steps, picks, next);
                }
            }
            Step::If {
                then, otherwise, ..
            }
            | Step::IfTest {
                then, otherwise, ..
            } => {
                directed(then, picks, next);
                directed(otherwise, picks, next);
            }
            _ => {}
        }
    }
}

/// Text that looks like a `.dlg` file, often parsing as one.
fn arb_dlg_text() -> impl Strategy<Value = String> {
    let line = prop_oneof![
        Just("@scene a".to_owned()),
        Just("@end".to_owned()),
        Just("@if m".to_owned()),
        Just("@else".to_owned()),
        Just("@endif".to_owned()),
        Just("@choice".to_owned()),
        Just("* wry: Hm.".to_owned()),
        Just("@endchoice".to_owned()),
        Just("  m: In a reaction.".to_owned()),
        Just("m: Hello.".to_owned()),
        Just("  continued".to_owned()),
        Just("@delivery low".to_owned()),
        Just("  @delivery clear".to_owned()),
        Just("# note".to_owned()),
        Just(String::new()),
        "[ -~]{0,12}",
    ];
    (
        proptest::collection::vec(line, 0..24),
        prop_oneof![Just("\n"), Just("\r\n")],
    )
        .prop_map(|(lines, eol)| lines.join(eol))
}

proptest! {
    /// Writing back a scene the source holds gives the source back.
    #[test]
    fn writing_back_what_was_read_changes_nothing(
        id in arb_id(),
        steps in proptest::collection::vec(arb_step(), 0..10),
        notes in proptest::collection::vec(any::<u8>(), 0..60),
    ) {
        let (source, _) = noted_source(&Scene::new(id, steps), &notes);
        let (parsed, errors) = parse_dlg::<Cue>("t.dlg", &source);
        prop_assert_eq!(errors, vec![]);
        for scene in &parsed {
            prop_assert_eq!(write(&source, &scene.scene), source.clone());
        }
    }

    /// Whatever the edit, the text written reads as the scene asked for,
    /// every comment of the source stays, and the other scene is kept
    /// byte for byte.
    #[test]
    fn an_edited_scene_reads_back_as_asked(
        id in arb_id(),
        steps in proptest::collection::vec(arb_step(), 0..10),
        notes in proptest::collection::vec(any::<u8>(), 0..60),
        edits in proptest::collection::vec(arb_edit(), 0..4),
    ) {
        let (source, tail) = noted_source(&Scene::new(id, steps), &notes);
        let (parsed, errors) = parse_dlg::<Cue>("t.dlg", &source);
        prop_assert_eq!(errors, vec![]);
        let mut scene = parsed[0].scene.clone();
        for edit in edits {
            scene.steps = edited(scene.steps, edit);
        }
        let written = write(&source, &scene);
        let (again, errors) = parse_dlg::<Cue>("t.dlg", &written);
        prop_assert_eq!(errors, vec![], "{}", written);
        prop_assert_eq!(bare(&again[0].scene.steps), bare(&scene.steps), "{}", written);
        prop_assert_eq!(comments(&written), comments(&source));
        prop_assert!(written.ends_with(&tail), "{}", written);
    }

    /// Neither function panics on any text: each writes into text that
    /// parses, and refuses text that doesn't, and a scene written into it
    /// reads back as asked.
    #[test]
    fn any_text_is_written_into_or_refused(
        source in arb_dlg_text(),
        steps in proptest::collection::vec(arb_step(), 0..6),
    ) {
        let scene = Scene::new("a", steps);
        let (parsed, errors) = parse_dlg::<Cue>("t.dlg", &source);
        let written = write_scene::<Cue>("t.dlg", &source, &scene);
        let removed = remove_scene::<Cue>("t.dlg", &source, "a");
        if !errors.is_empty() {
            prop_assert_eq!(written, Err(WriteError::Parse(errors.clone())));
            prop_assert_eq!(removed, Err(WriteError::Parse(errors)));
            return Ok(());
        }
        let written = written.unwrap();
        let (again, errors) = parse_dlg::<Cue>("t.dlg", &written);
        prop_assert_eq!(errors, vec![], "{:?}", written);
        let found = again.iter().find(|p| p.scene.id == "a").unwrap();
        prop_assert_eq!(bare(&found.scene.steps), bare(&scene.steps), "{:?}", written);
        let had = parsed.iter().filter(|p| p.scene.id == "a").count();
        match removed {
            Ok(removed) => {
                let (left, errors) = parse_dlg::<Cue>("t.dlg", &removed);
                prop_assert_eq!(errors, vec![], "{:?}", removed);
                prop_assert_eq!(left.iter().filter(|p| p.scene.id == "a").count() + 1, had);
            }
            Err(error) => prop_assert!(had == 0 && error == WriteError::NoScene("a".into())),
        }
    }

    /// A scene whose lines have directions of any kind, `(` `)`, `:` and
    /// `):` in them too, prints and writes so that it reads back with them.
    #[test]
    fn every_direction_reads_back(
        steps in proptest::collection::vec(arb_step(), 0..8),
        picks in proptest::collection::vec(any::<u8>(), 0..40),
    ) {
        let mut scene = Scene::new("a", steps);
        directed(&mut scene.steps, &picks, &mut 0);
        let (parsed, errors) = parse_dlg::<Cue>("t.dlg", &print_scene(&scene));
        prop_assert_eq!(errors, vec![]);
        prop_assert_eq!(bare(&parsed[0].scene.steps), bare(&scene.steps));
        let source = "@scene a\n@delivery a):b\n> One.\n@end\n";
        let written = write(source, &scene);
        let (parsed, errors) = parse_dlg::<Cue>("t.dlg", &written);
        prop_assert_eq!(errors, vec![], "{}", written);
        prop_assert_eq!(bare(&parsed[0].scene.steps), bare(&scene.steps), "{}", written);
    }
}
