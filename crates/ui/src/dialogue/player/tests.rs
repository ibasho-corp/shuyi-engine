//! The dialogue player on scenes of the `.dlg` format, with no lines of a
//! game's own ([`Plain`]) and with a toy game's `@lamp` lines and `{who}`
//! token ([`Lamps`]).

use alloc::collections::BTreeSet;

use proptest::prelude::*;
use shuyi_assets::names::Names;

use shuyi_assets::dialogue::{
    CharacterId, ChoiceOption, DialogueLimits, Directive, LineId, MusicLine, NoDirective, NoTokens,
    Parsed, Present, Scene, SceneRules, Side, Step, check_scene, parse_dlg, token_problems,
};

use super::*;

/// A toy game's own line: `@lamp on` or `@lamp off`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Lamp(bool);

impl Directive for Lamp {
    fn parse(name: &str, args: &str) -> Option<Parsed<Self>> {
        (name == "lamp").then(|| Parsed::step(Lamp(args == "on")))
    }

    fn print(&self) -> String {
        format!("lamp {}", if self.0 { "on" } else { "off" })
    }
}

/// The toy game's hooks: `{who}` is the hero's name, and the lamp lines
/// light the lamp and count how many times it was switched.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Lamps {
    hero: &'static str,
}

/// What the lamp lines set.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Lit {
    on: bool,
    switched: u32,
}

impl DialogueHooks for Lamps {
    type Directive = Lamp;
    type Stage = Lit;

    fn fill<'a>(&self, text: &'a str) -> Cow<'a, str> {
        if text.contains("{who}") {
            Cow::Owned(text.replace("{who}", self.hero))
        } else {
            Cow::Borrowed(text)
        }
    }

    fn direct(&self, stage: &mut Lit, lamp: &Lamp) {
        stage.on = lamp.0;
        stage.switched += 1;
    }
}

fn id(s: &str) -> CharacterId {
    CharacterId(s.to_owned())
}

/// The scenes of `src`, which must parse.
fn scenes<D: Directive>(src: &str) -> Vec<Scene<D>> {
    let (parsed, errors) = parse_dlg::<D>("t.dlg", src);
    assert!(errors.is_empty(), "{errors:?}");
    parsed.into_iter().map(|p| p.scene).collect()
}

fn plain(src: &str) -> DialoguePlayer<Plain> {
    let scene = scenes::<NoDirective>(src).remove(0);
    DialoguePlayer::new(&scene, Plain, &Present::Everyone)
}

fn lamps(src: &str, present: &Present) -> DialoguePlayer<Lamps> {
    let scene = scenes::<Lamp>(src).remove(0);
    DialoguePlayer::new(&scene, Lamps { hero: "Mei" }, present)
}

/// The text on screen now.
fn text<H: DialogueHooks>(p: &DialoguePlayer<H>) -> Option<String> {
    p.current().text.map(Cow::into_owned)
}

const HALL: &str = "\
@scene hall
@caption The hall, at dusk
@left guide neutral
@right scout worried
> The hall is quiet.
guide: Welcome in.
scout[smile]: Thanks.
@right clear
guide[sad]: Alone again.
@end
";

#[test]
fn it_plays_each_text_box_with_the_portraits_and_the_caption_before_it() {
    let mut p = plain(HALL);
    assert_eq!(p.scene_id(), "hall");
    assert_eq!(p.scene().id, "hall");
    let view = p.current();
    assert_eq!(view.text.as_deref(), Some("The hall is quiet."));
    assert!(view.narration);
    assert_eq!(view.speaker, None);
    assert_eq!(view.caption.as_deref(), Some("The hall, at dusk"));
    let left = view.left.unwrap();
    assert_eq!((left.character, left.expression), (&id("guide"), "neutral"));
    assert_eq!(view.right.map(|r| r.expression), Some("worried"));
    assert_eq!(view.choices, None);
    assert_eq!(*view.stage, ());
    p.advance();
    let view = p.current();
    assert_eq!(view.text.as_deref(), Some("Welcome in."));
    assert_eq!(view.speaker, Some(Side::Left));
    assert!(!view.narration);
    // A new expression comes with the line.
    p.advance();
    let view = p.current();
    assert_eq!(view.speaker, Some(Side::Right));
    assert_eq!(view.right.map(|r| r.expression), Some("smile"));
    assert_eq!(view.left.map(|l| l.expression), Some("neutral"));
    // The right side empties; the left changes expression as it speaks.
    p.advance();
    let view = p.current();
    assert_eq!(view.right, None);
    assert_eq!(view.left.map(|l| l.expression), Some("sad"));
    assert!(!p.is_finished());
    p.advance();
    assert!(p.is_finished());
    assert_eq!(text(&p), None);
    assert_eq!(p.line(), None);
    assert_eq!(p.current().speaker, None);
    // Advancing a finished scene does nothing.
    let finished = p.clone();
    p.advance();
    assert_eq!(p, finished);
}

#[test]
fn a_speaker_who_isnt_on_screen_speaks_from_no_side() {
    let mut p = plain("@scene a\n@left guide neutral\nscout: Psst.\n@end\n");
    assert_eq!(text(&p).as_deref(), Some("Psst."));
    assert_eq!(p.current().speaker, None);
    assert!(!p.current().narration);
    p.advance();
    assert!(p.is_finished());
}

#[test]
fn each_line_has_its_id_and_the_hooks_fill_the_text() {
    let src = "@scene a\n@caption {who}'s room\n> {who} wakes.\n> Rain.\n@end\n";
    let mut p = lamps(src, &Present::Everyone);
    assert_eq!(text(&p).as_deref(), Some("Mei wakes."));
    assert_eq!(p.current().caption.as_deref(), Some("Mei's room"));
    // The scene keeps the token.
    assert!(matches!(&p.scene().steps[1], Step::Narrate { text, .. } if text.contains("{who}")));
    let lines: Vec<LineId> = p.scene().lines().iter().map(|l| l.id.clone()).collect();
    assert_eq!(p.line(), Some(&lines[0]));
    p.advance();
    assert_eq!(p.line(), Some(&lines[1]));
    assert!(matches!(p.current().text, Some(Cow::Borrowed("Rain."))));
    assert_eq!(p.hooks().hero, "Mei");
    assert_eq!(Plain.fill("{who}"), "{who}");
}

const ASK: &str = "\
@scene ask
@left hero neutral
@right guide neutral
guide: Ready?
@choice
* yes: Yes.
  guide[smile]: Good.
  > She nods.
* no: Not yet.
* quiet: ...
  guide: Fine.
@endchoice
guide: Let's go.
@end
";

#[test]
fn a_choice_waits_for_a_reply_plays_its_reaction_then_rejoins_the_scene() {
    let mut p = plain(ASK);
    assert_eq!(text(&p).as_deref(), Some("Ready?"));
    assert!(!p.is_choosing());
    assert_eq!(p.reply_line(0), None, "no choice is open");
    p.advance();
    assert!(p.is_choosing());
    let view = p.current();
    let replies: Vec<_> = view
        .choices
        .unwrap()
        .into_iter()
        .map(Cow::into_owned)
        .collect();
    assert_eq!(replies, ["Yes.", "Not yet.", "..."]);
    // The line being answered stays up.
    assert_eq!(view.text.as_deref(), Some("Ready?"));
    let asked = p.line().cloned();
    assert!(asked.is_some());
    // Advancing doesn't answer; nor does a reply that isn't there.
    p.advance();
    p.choose(3);
    assert!(p.is_choosing());
    assert!(p.reply_line(0).is_some() && p.reply_line(3).is_none());
    assert_ne!(p.reply_line(0), p.reply_line(1));
    p.choose(0);
    assert!(!p.is_choosing());
    assert_eq!(text(&p).as_deref(), Some("Good."));
    assert_eq!(p.current().right.map(|r| r.expression), Some("smile"));
    p.advance();
    assert_eq!(text(&p).as_deref(), Some("She nods."));
    p.advance();
    assert_eq!(text(&p).as_deref(), Some("Let's go."));
    // The reaction's expression stays for the rejoin.
    assert_eq!(p.current().right.map(|r| r.expression), Some("smile"));
    // Choosing again, with no choice open, does nothing.
    p.choose(1);
    assert_eq!(text(&p).as_deref(), Some("Let's go."));
    p.advance();
    assert!(p.is_finished());
    // A reply with no reaction goes straight on.
    let mut p = plain(ASK);
    p.advance();
    p.choose(1);
    assert_eq!(text(&p).as_deref(), Some("Let's go."));
}

#[test]
fn skipping_stops_at_each_choice_and_at_the_end() {
    let mut p = plain(ASK);
    p.skip_to_choice();
    assert!(p.is_choosing());
    p.skip_to_choice();
    assert!(p.is_choosing(), "it waits for a reply");
    p.choose(2);
    assert_eq!(text(&p).as_deref(), Some("Fine."));
    p.skip_to_choice();
    assert!(p.is_finished());
}

#[test]
fn a_choice_with_no_replies_is_passed_over() {
    let scene = Scene::<NoDirective>::new(
        "odd",
        vec![
            Step::Choice {
                options: Vec::<ChoiceOption>::new(),
            },
            Step::Narrate {
                text: "After.".into(),
                direction: None,
                line: LineId::default(),
            },
        ],
    );
    let p = DialoguePlayer::new(&scene, Plain, &Present::Everyone);
    assert!(!p.is_choosing());
    assert_eq!(text(&p).as_deref(), Some("After."));
}

#[test]
fn a_scene_without_text_starts_finished() {
    let p = plain("@scene none\n@caption The hall\n@left guide sad\n@end\n");
    assert!(p.is_finished());
    let view = p.current();
    assert_eq!(view.caption.as_deref(), Some("The hall"));
    let guide = id("guide");
    assert_eq!(view.left, Some(Portrait::new(&guide, "sad")));
    assert_eq!((view.right, view.speaker), (None, None));
    assert_eq!((view.text, view.choices), (None, None));
    assert!(!view.narration);
}

#[test]
fn the_reaction_leaves_the_portraits_as_they_are() {
    let mut p = plain(
        "@scene s
@left guide sad
@right scout angry
> Before.
@choice
* yes: Yes.
  @left scout happy
  @right smith surprised
  > Reaction.
@endchoice
> After.
@end
",
    );
    p.advance();
    p.choose(0);
    p.advance();
    assert_eq!(text(&p).as_deref(), Some("After."));
    let (scout, smith) = (id("scout"), id("smith"));
    let view = p.current();
    assert_eq!(view.left, Some(Portrait::new(&scout, "happy")));
    assert_eq!(view.right, Some(Portrait::new(&smith, "surprised")));
}

#[test]
fn every_reply_rejoins_the_same_way() {
    let mut asked = plain(
        "@scene s
@left guide neutral
guide: Ready?
@choice
* yes: Yes.
  guide: Good.
  > They nod.
* no: Not yet.
* quiet: ...
  guide: Fine.
@endchoice
guide: Let's go.
> The end.
@end
",
    );
    asked.advance();
    assert!(asked.is_choosing());
    let rejoined: Vec<_> = [2, 0, 1]
        .into_iter()
        .enumerate()
        .map(|(reply, reaction_texts)| {
            let mut p = asked.clone();
            p.choose(reply);
            for _ in 0..reaction_texts {
                p.advance();
            }
            assert_eq!(text(&p).as_deref(), Some("Let's go."), "reply {reply}");
            p
        })
        .collect();
    // The whole player is the same, so every view from here on is too.
    assert_eq!(rejoined[0], rejoined[1]);
    assert_eq!(rejoined[0], rejoined[2]);
}

#[test]
fn music_in_a_reaction_plays_only_for_that_reply() {
    let mut asked = plain(
        "@scene m
> Well?
@choice
* yes: Yes.
  @music storm
  > Oh.
* no: No.
  > Good.
@endchoice
> After.
@end
",
    );
    asked.advance();
    assert_eq!(asked.take_music(), None);
    let mut yes = asked.clone();
    yes.choose(0);
    assert_eq!(yes.take_music(), Some(MusicLine::Cue("storm".into())));
    let mut no = asked;
    no.choose(1);
    no.skip_to_choice();
    assert!(no.is_finished());
    assert_eq!(no.take_music(), None);
}

#[test]
fn the_music_asked_for_is_kept_until_taken_and_the_last_wins() {
    let src = "@scene m\n@music calm\n> One.\n@music storm\n@music stop\n> Two.\n> Three.\n@music end\n@end\n";
    let mut p = plain(src);
    assert_eq!(p.pending_music(), Some(&MusicLine::Cue("calm".into())));
    assert_eq!(p.take_music(), Some(MusicLine::Cue("calm".into())));
    assert_eq!(p.take_music(), None);
    p.advance();
    // Skipped or read, the last line reached is what plays.
    assert_eq!(p.take_music(), Some(MusicLine::Stop));
    p.advance();
    assert_eq!(p.pending_music(), None);
    // A line after the last text box is reached as the scene ends.
    p.advance();
    assert!(p.is_finished());
    assert_eq!(p.take_music(), Some(MusicLine::Cue("end".into())));
}

#[test]
fn the_scene_plays_for_those_present() {
    let src = "\
@scene who
@if scout
> The scout is here.
@else
> Nobody came.
@endif
> End.
@end
";
    let p = lamps(src, &Present::Everyone);
    assert_eq!(text(&p).as_deref(), Some("The scout is here."));
    let p = lamps(src, &Present::Only(BTreeSet::new()));
    assert_eq!(text(&p).as_deref(), Some("Nobody came."));
    // The scene played has no `@if` left.
    assert!(!p.scene().steps.iter().any(|s| matches!(s, Step::If { .. })));
    let p = lamps(src, &Present::only([id("scout")]));
    assert_eq!(text(&p).as_deref(), Some("The scout is here."));
}

/// A block for the scout (with an `@else`), one for the smith in a reply's
/// reaction, and a choice inside a block.
const BLOCKS: &str = "\
@scene s
@left guide neutral
> Dawn.
@if scout
@right scout worried
@music calm
scout: You're late.
@right clear
@else
@music storm
> Nobody waits at the gate.
@endif
@choice
* earnest: Sorry.
  @if smith
  @right smith happy
  smith: Forgiven.
  @right clear
  @else
  > Nobody answers.
  @endif
* blunt: Move.
@endchoice
@if smith
> They have a question.
@choice
* earnest: Yes.
* blunt: No.
@endchoice
@endif
guide: On we go.
@end
";

/// Those of `who`, and no one else.
fn there(who: &[&str]) -> Present {
    Present::only(who.iter().map(|w| id(w)))
}

/// The open choice's replies, in one line.
fn replies(p: &DialoguePlayer<Plain>) -> Option<String> {
    p.current().choices.map(|c| c.join(" / "))
}

/// [`BLOCKS`] as it plays for `who`.
fn blocks(who: &Present) -> DialoguePlayer<Plain> {
    let scene = scenes::<NoDirective>(BLOCKS).remove(0);
    DialoguePlayer::new(&scene, Plain, who)
}

#[test]
fn a_block_plays_the_part_for_who_is_there() {
    /// Each text box and each choice's replies, taking `reply` at each.
    fn shown(mut p: DialoguePlayer<Plain>, reply: usize) -> Vec<String> {
        let mut shown = Vec::new();
        for _ in 0..MAX_BOXES {
            if p.is_finished() {
                return shown;
            }
            if let Some(replies) = replies(&p) {
                shown.push(replies);
                p.choose(reply);
            } else {
                shown.extend(text(&p));
                p.advance();
            }
        }
        panic!("the scene never finished: {shown:?}");
    }

    let both = [
        "Dawn.",
        "You're late.",
        "Sorry. / Move.",
        "Forgiven.",
        "They have a question.",
        "Yes. / No.",
        "On we go.",
    ];
    assert_eq!(shown(blocks(&there(&["scout", "smith"])), 0), both);
    assert_eq!(shown(blocks(&Present::Everyone), 0), both);
    assert_eq!(
        shown(blocks(&there(&["scout"])), 0),
        [
            "Dawn.",
            "You're late.",
            "Sorry. / Move.",
            "Nobody answers.",
            "On we go."
        ]
    );
    assert_eq!(
        shown(blocks(&there(&["smith"])), 1),
        [
            "Dawn.",
            "Nobody waits at the gate.",
            "Sorry. / Move.",
            "They have a question.",
            "Yes. / No.",
            "On we go."
        ]
    );
    assert_eq!(
        shown(blocks(&there(&[])), 1),
        [
            "Dawn.",
            "Nobody waits at the gate.",
            "Sorry. / Move.",
            "On we go."
        ]
    );
}

#[test]
fn the_part_not_played_leaves_no_trace() {
    let mut p = blocks(&there(&["smith"]));
    assert_eq!(p.take_music(), None);
    let mut seen = BTreeSet::new();
    for _ in 0..MAX_BOXES {
        let view = p.current();
        let portraits = [view.left, view.right].into_iter().flatten();
        seen.extend(portraits.map(|portrait| portrait.character.clone()));
        if p.is_choosing() {
            p.choose(0);
        } else {
            p.advance();
        }
    }
    assert!(p.is_finished());
    assert_eq!(seen, BTreeSet::from([id("guide"), id("smith")]));
    // Only the music of the part played is asked for.
    for (who, cue) in [(there(&[]), "storm"), (there(&["scout"]), "calm")] {
        let mut p = blocks(&who);
        p.advance();
        assert_eq!(p.take_music(), Some(MusicLine::Cue(cue.into())));
    }
}

#[test]
fn skipping_follows_the_parts_played() {
    let mut p = blocks(&there(&["smith"]));
    p.skip_to_choice();
    assert_eq!(p.take_music(), Some(MusicLine::Cue("storm".into())));
    assert_eq!(replies(&p).as_deref(), Some("Sorry. / Move."));
    p.choose(1);
    p.skip_to_choice();
    assert_eq!(replies(&p).as_deref(), Some("Yes. / No."));
    p.choose(0);
    p.skip_to_choice();
    assert!(p.is_finished());
    // Without the smith there is no second choice to stop at.
    let mut p = blocks(&there(&[]));
    p.skip_to_choice();
    p.choose(0);
    assert_eq!(text(&p).as_deref(), Some("Nobody answers."));
    p.skip_to_choice();
    assert!(p.is_finished());
    assert_eq!(p.take_music(), Some(MusicLine::Cue("storm".into())));
}

#[test]
fn a_scene_with_nothing_to_say_for_those_there_starts_finished() {
    let src = "@scene s\n@left guide neutral\n@if scout\n> Hello.\n@endif\n@end\n";
    let scene = scenes::<NoDirective>(src).remove(0);
    let p = DialoguePlayer::new(&scene, Plain, &there(&[]));
    assert!(p.is_finished());
    assert_eq!(text(&p), None);
    let p = DialoguePlayer::new(&scene, Plain, &there(&["scout"]));
    assert_eq!(text(&p).as_deref(), Some("Hello."));
}

#[test]
fn the_games_lines_play_on_its_stage_read_or_skipped() {
    let src = "@scene l\n@lamp on\n> Light.\n@lamp off\n@lamp on\n> Again.\n@end\n";
    let mut p = lamps(src, &Present::Everyone);
    assert_eq!(
        *p.stage(),
        Lit {
            on: true,
            switched: 1
        }
    );
    assert_eq!(*p.current().stage, *p.stage());
    p.skip_to_choice();
    assert!(p.is_finished());
    assert_eq!(
        *p.stage(),
        Lit {
            on: true,
            switched: 3
        }
    );
    // The game may take what it has played.
    p.stage_mut().switched = 0;
    assert_eq!(p.stage().switched, 0);
    // A copy keeps the scene as it was.
    let mut a = lamps(src, &Present::Everyone);
    let kept = a.clone();
    a.advance();
    assert_ne!(a, kept);
    assert_eq!(text(&kept).as_deref(), Some("Light."));
}

fn smith() -> Arc<Names> {
    let mut names = Names::default();
    names
        .names
        .insert("smith".to_owned(), "ada brook".to_owned());
    Arc::new(names)
}

#[test]
fn named_fills_name_tokens_and_leaves_the_rest_as_written() {
    let hooks = Named::new(smith());
    assert_eq!(hooks.fill("Hello, {n:smith}."), "Hello, ada brook.");
    assert_eq!(hooks.fill("{N:smith} waves."), "Ada brook waves.");
    assert_eq!(hooks.fill("{n:nobody} {hero}"), "{n:nobody} {hero}");
    assert_eq!(Plain.fill("{n:smith}"), "{n:smith}");
}

/// Texts of words, braces, name tokens (of an id a table of
/// [`arb_names`] may have, or of none) and other tokens.
fn arb_tokened() -> impl Strategy<Value = String> {
    let part = proptest::prop_oneof![
        3 => "[a-zあ ,.:}]{1,6}",
        4 => "\\{[nN]:[ab]\\}",
        1 => "\\{[nN]:[a-c.A ]{0,2}\\}?",
        1 => proptest::sample::select(vec!["{hero}", "{", "{n", "{{n:a}"]).prop_map(str::to_owned),
    ];
    proptest::collection::vec(part, 0..6).prop_map(|parts| parts.concat())
}

/// Tables with a name for `a`, `b`, both or neither; no name has a brace,
/// as a names file is checked to have none.
fn arb_names() -> impl Strategy<Value = Names> {
    proptest::collection::btree_map("[ab]", "[a-zßあ:]{1,5}( [A-Zn:]{1,4})?", 0..=2)
        .prop_map(Names::new)
}

proptest::proptest! {
    #![proptest_config(ProptestConfig {
        cases: 1024,
        // Most texts have a token the check refuses.
        max_global_rejects: 16_384,
        ..ProptestConfig::default()
    })]

    /// The check and the player agree on what a name token is: no token
    /// the check passes is shown as written.
    #[test]
    fn a_text_the_check_passes_is_shown_with_no_name_token_left(
        text in arb_tokened(),
        names in arb_names(),
    ) {
        proptest::prop_assume!(token_problems(&text, &NoTokens, Some(&names)).is_empty());
        let hooks = Named::new(Arc::new(names));
        let shown = hooks.fill(&text);
        proptest::prop_assert!(!shown.contains("{n:") && !shown.contains("{N:"), "{shown}");
    }
}

const NAMED: &str = "\
@scene named
@left guide neutral
@caption The house of {n:smith}
guide: Hello, {n:smith}.
@choice
* yes: Thank you, {n:smith}.
  guide: {N:smith} waves.
* no: Not yet.
@endchoice
guide: {N:smith} leaves.
@end
";

struct NamedRules(Names);

impl SceneRules<NoDirective> for NamedRules {
    fn limits(&self) -> &DialogueLimits {
        const LIMITS: DialogueLimits = DialogueLimits::new(40, 2)
            .with_max_options(3)
            .with_max_reaction_texts(4);
        &LIMITS
    }

    fn tokens(&self) -> &dyn shuyi_assets::dialogue::Tokens {
        &NoTokens
    }

    fn names(&self) -> Option<&Names> {
        Some(&self.0)
    }
}

#[test]
fn a_scene_with_name_tokens_checks_and_plays_with_none_left_on_screen() {
    let names = smith();
    let (parsed, errors) = parse_dlg::<NoDirective>("named.dlg", NAMED);
    assert!(errors.is_empty(), "{errors:?}");
    let rules = NamedRules(Names::clone(&names));
    for p in &parsed {
        assert_eq!(check_scene(p, &rules), vec![]);
    }
    let mut p = DialoguePlayer::new(&parsed[0].scene, Named::new(names), &Present::Everyone);
    let mut seen = 0;
    while !p.is_finished() {
        let v = p.current();
        let shown = [
            v.text.as_deref().map(str::to_owned),
            v.caption.as_deref().map(str::to_owned),
        ]
        .into_iter()
        .flatten()
        .chain(v.choices.iter().flatten().map(ToString::to_string))
        .collect::<Vec<_>>();
        for s in &shown {
            assert!(!s.contains("{n:") && !s.contains("{N:"), "{s}");
        }
        seen += shown.len();
        if p.is_choosing() {
            p.choose(0);
        } else {
            p.advance();
        }
    }
    assert!(seen > 4);
}

#[test]
fn the_direction_is_the_lines_own_or_the_delivery_in_force() {
    let src = "@scene d\n@left guide calm\nguide (softly): One.\n@delivery out of breath\n> Two.\nguide: Three?\n@choice\n* a: Yes.\n@endchoice\n@delivery clear\nguide: Four.\n@end\n";
    let mut p = plain(src);
    let mut seen = Vec::new();
    while !p.is_finished() {
        seen.push(p.direction().map(str::to_owned));
        if p.is_choosing() {
            p.choose(0);
        } else {
            p.advance();
        }
    }
    let breath = Some("out of breath".to_owned());
    assert_eq!(
        seen,
        [
            Some("softly".to_owned()),
            breath.clone(),
            breath.clone(),
            // The choice answers the line before it.
            breath,
            None,
        ]
    );
    assert_eq!(p.direction(), None, "finished");
}

#[test]
fn a_player_started_at_a_text_box_takes_the_replies_it_is_given() {
    let scene = scenes::<NoDirective>(ASK).remove(0);
    let at = |text_box, replies: &[usize]| {
        DialoguePlayer::from_text_box(&scene, Plain, &Present::Everyone, text_box, replies)
    };
    assert_eq!(text(&at(0, &[])).as_deref(), Some("Ready?"));
    assert_eq!(
        at(0, &[]),
        DialoguePlayer::new(&scene, Plain, &Present::Everyone)
    );
    assert_eq!(text(&at(1, &[])).as_deref(), Some("Good."));
    assert_eq!(text(&at(2, &[])).as_deref(), Some("She nods."));
    assert_eq!(text(&at(1, &[2])).as_deref(), Some("Fine."));
    assert_eq!(text(&at(1, &[1])).as_deref(), Some("Let's go."));
    // A reply that isn't there takes the first.
    assert_eq!(at(1, &[9]), at(1, &[0]));
    assert_eq!(
        at(3, &[0]).current().right.map(|r| r.expression),
        Some("smile")
    );
    assert!(at(4, &[]).is_finished());
    assert!(at(2, &[1]).is_finished());
    // A choice before the first text box is answered too.
    let opens = scenes::<NoDirective>(
        "@scene o
@choice
* a: A.
  > Took a.
* b: B.
  > Took b.
@endchoice
@end
",
    )
    .remove(0);
    let first = DialoguePlayer::from_text_box(&opens, Plain, &Present::Everyone, 0, &[1]);
    assert_eq!(text(&first).as_deref(), Some("Took b."));
}

/// The speakers and those tested in the generated scenes.
const WHO: [&str; 3] = ["guide", "scout", "smith"];

fn arb_who() -> impl Strategy<Value = CharacterId> {
    proptest::sample::select(&WHO[..]).prop_map(id)
}

fn arb_text() -> impl Strategy<Value = String> {
    "[A-Z][a-z]{0,8}[.?!]"
}

/// A step of a generated scene that is no block and no game's line.
fn arb_plain<D: Directive + Clone + Debug + 'static>() -> impl Strategy<Value = Step<D>> {
    let say = (
        arb_who(),
        proptest::option::of("[a-z]{1,6}"),
        arb_text(),
        proptest::option::of("[a-z]{1,6}"),
    )
        .prop_map(|(speaker, expression, text, direction)| Step::Say {
            speaker,
            expression,
            text,
            direction,
            line: LineId::default(),
        });
    let narrate = arb_text().prop_map(|text| Step::Narrate {
        text,
        direction: None,
        line: LineId::default(),
    });
    let side = prop_oneof![Just(Side::Left), Just(Side::Right)];
    prop_oneof![
        3 => say,
        2 => narrate,
        1 => arb_text().prop_map(|text| Step::Caption { text }),
        1 => (side.clone(), arb_who(), "[a-z]{1,6}").prop_map(|(side, character, expression)| {
            Step::Place {
                side,
                character,
                expression,
            }
        }),
        1 => side.prop_map(|side| Step::Clear { side }),
        1 => "[a-z]{1,6}".prop_map(|cue| Step::Music(MusicLine::Cue(cue))),
        1 => Just(Step::Music(MusicLine::Stop)),
    ]
}

/// A step of a generated scene that is no block.
fn arb_simple() -> impl Strategy<Value = Step<Lamp>> {
    prop_oneof![
        10 => arb_plain(),
        1 => proptest::bool::ANY.prop_map(|on| Step::Directive(Lamp(on))),
    ]
}

/// A step with `@if` blocks in it.
fn arb_with_ifs() -> impl Strategy<Value = Step<Lamp>> {
    arb_simple().prop_recursive(2, 8, 3, |inner| {
        let steps = || proptest::collection::vec(inner.clone(), 0..3);
        (arb_who(), steps(), steps()).prop_map(|(character, then, otherwise)| Step::If {
            character,
            then,
            otherwise,
        })
    })
}

/// Any step: a reply choice, each reply with a reaction, among them.
fn arb_step() -> impl Strategy<Value = Step<Lamp>> {
    let option = (
        "[a-z]{1,6}",
        arb_text(),
        proptest::collection::vec(arb_with_ifs(), 0..3),
    )
        .prop_map(|(tone, text, steps)| ChoiceOption::new(tone, text, steps));
    let choice =
        proptest::collection::vec(option, 1..4).prop_map(|options| Step::Choice { options });
    prop_oneof![4 => arb_with_ifs(), 1 => choice]
}

fn arb_present() -> impl Strategy<Value = Present> {
    prop_oneof![
        Just(Present::Everyone),
        proptest::sample::subsequence(WHO.to_vec(), 0..=WHO.len())
            .prop_map(|who| Present::only(who.into_iter().map(id))),
    ]
}

/// A step of a generated scene of [`Plain`]'s, or a choice of up to 3
/// replies whose reactions are such steps.
fn arb_step_or_choice() -> impl Strategy<Value = Step<NoDirective>> {
    let reply = (
        "[a-z]{1,6}",
        arb_text(),
        proptest::collection::vec(arb_plain(), 0..4),
    )
        .prop_map(|(tone, text, steps)| ChoiceOption::new(tone, text, steps));
    prop_oneof![
        3 => arb_plain(),
        1 => proptest::collection::vec(reply, 1..4).prop_map(|options| Step::Choice { options }),
    ]
}

/// More moves than any generated scene needs: a walk that takes them all
/// is of a player that never finishes.
const MAX_BOXES: usize = 100;

/// The reply taken at the `choice`-th choice of `count` replies.
fn pick(picks: &[usize], choice: usize, count: usize) -> usize {
    picks[choice % picks.len()] % count
}

/// The steps a reading of `steps` plays, with the picked reactions in
/// place of each choice.
fn played<'a>(steps: &'a [Step<NoDirective>], picks: &[usize]) -> Vec<&'a Step<NoDirective>> {
    let mut choice = 0;
    let mut played = Vec::new();
    for step in steps {
        if let Step::Choice { options } = step {
            played.extend(&options[pick(picks, choice, options.len())].steps);
            choice += 1;
        } else {
            played.push(step);
        }
    }
    played
}

/// The text and whether it is narration of each text box of `steps`.
fn expected_texts(steps: &[&Step<NoDirective>]) -> Vec<(String, bool)> {
    steps
        .iter()
        .filter_map(|s| Some((s.text()?.to_owned(), matches!(s, Step::Narrate { .. }))))
        .collect()
}

/// The last `@music` line of `steps`, if any.
fn last_music(steps: &[&Step<NoDirective>]) -> Option<MusicLine> {
    steps.iter().rev().find_map(|s| match s {
        Step::Music(music) => Some(music.clone()),
        _ => None,
    })
}

/// What reading a scene showed and asked for.
struct Reading {
    texts: Vec<(String, bool)>,
    choices: usize,
    music: Option<MusicLine>,
}

/// Reads `p` to its end, or for [`MAX_BOXES`] moves.
fn read_through(p: &mut DialoguePlayer<Plain>, picks: &[usize]) -> Reading {
    let mut read = Reading {
        texts: Vec::new(),
        choices: 0,
        music: p.take_music(),
    };
    for _ in 0..MAX_BOXES {
        if p.is_finished() {
            break;
        }
        let view = p.current();
        if let Some(replies) = view.choices {
            let reply = pick(picks, read.choices, replies.len());
            read.choices += 1;
            p.choose(reply);
        } else {
            let shown = view.text.unwrap_or_default().into_owned();
            read.texts.push((shown, view.narration));
            p.advance();
        }
        read.music = p.take_music().or(read.music);
    }
    read
}

fn play(steps: Vec<Step<NoDirective>>) -> DialoguePlayer<Plain> {
    DialoguePlayer::new(&Scene::new("gen", steps), Plain, &Present::Everyone)
}

proptest::proptest! {
    /// Whatever replies are picked, every text box outside the choices is
    /// shown once, in order, with the picked reactions between.
    #[test]
    fn every_reply_path_shows_the_rest_once_in_order(
        steps in proptest::collection::vec(arb_step_or_choice(), 0..16),
        picks in proptest::collection::vec(0..3_usize, 1..6),
    ) {
        let expected = expected_texts(&played(&steps, &picks));
        let choices = steps.iter().filter(|s| matches!(s, Step::Choice { .. })).count();
        let mut player = play(steps);
        let read = read_through(&mut player, &picks);
        proptest::prop_assert!(player.is_finished());
        proptest::prop_assert_eq!(read.choices, choices);
        proptest::prop_assert_eq!(read.texts, expected);
    }

    /// Read or skipped, a scene leaves the same music: the last `@music`
    /// line it played.
    #[test]
    fn read_or_skipped_a_scene_leaves_its_last_music(
        steps in proptest::collection::vec(arb_step_or_choice(), 0..16),
        picks in proptest::collection::vec(0..3_usize, 1..6),
    ) {
        let expected = last_music(&played(&steps, &picks));
        let mut read = play(steps.clone());
        let heard = read_through(&mut read, &picks).music;
        proptest::prop_assert!(read.is_finished());
        proptest::prop_assert_eq!(&heard, &expected);
        let mut skipped = play(steps);
        for choice in 0..MAX_BOXES {
            skipped.skip_to_choice();
            let Some(count) = skipped.current().choices.map(|c| c.len()) else {
                break;
            };
            skipped.choose(pick(&picks, choice, count));
        }
        proptest::prop_assert!(skipped.is_finished());
        proptest::prop_assert_eq!(skipped.take_music(), expected);
    }

    /// Advancing until finished shows every speech and narration once, in
    /// script order, then no text.
    #[test]
    fn advancing_shows_every_text_box_once_in_script_order(
        steps in proptest::collection::vec(arb_plain::<NoDirective>(), 0..20),
    ) {
        let expected = expected_texts(&steps.iter().collect::<Vec<_>>());
        let mut player = play(steps);
        let read = read_through(&mut player, &[0]);
        proptest::prop_assert!(player.is_finished());
        proptest::prop_assert_eq!(player.current().text, None);
        proptest::prop_assert_eq!(read.texts, expected);
    }
}

proptest::proptest! {
    /// A player started at a text box is the one read up to it, and shows
    /// the text box `ParsedScene::text_boxes` says is there.
    #[test]
    fn starting_at_a_text_box_equals_reading_up_to_it(
        steps in proptest::collection::vec(arb_step(), 0..10),
        present in arb_present(),
        replies in proptest::collection::vec(0..4_usize, 0..4),
        text_box in 0..10_usize,
    ) {
        use shuyi_assets::dialogue::print_scene;
        let written = Scene::new("gen", steps);
        let (parsed, errors) = parse_dlg::<Lamp>("gen.dlg", &print_scene(&written));
        proptest::prop_assert_eq!(errors, vec![]);
        let parsed = &parsed[0];
        let hooks = Lamps { hero: "Mei" };
        let started =
            DialoguePlayer::from_text_box(&parsed.scene, hooks.clone(), &present, text_box, &replies);
        let mut read = DialoguePlayer::new(&parsed.scene, hooks, &present);
        let mut given = replies.iter().copied();
        let on_text = |p: &DialoguePlayer<Lamps>| !p.is_choosing() && !p.is_finished();
        let mut shown = usize::from(on_text(&read));
        while !(read.is_finished() || on_text(&read) && shown > text_box) {
            if read.is_choosing() {
                let count = read.current().choices.map_or(0, |c| c.len());
                read.choose(given.next().filter(|&r| r < count).unwrap_or(0));
            } else {
                read.advance();
            }
            if on_text(&read) {
                shown += 1;
            }
        }
        proptest::prop_assert_eq!(started.current(), read.current());
        proptest::prop_assert_eq!(started.pending_music(), read.pending_music());
        proptest::prop_assert_eq!(started.line(), read.line());
        proptest::prop_assert_eq!(started.direction(), read.direction());
        let boxes = parsed.text_boxes(&present, &replies);
        match boxes.get(text_box) {
            Some(b) => {
                let shown = text(&started);
                proptest::prop_assert_eq!(shown.as_deref(), b.step.text());
                let line = match b.step {
                    Step::Say { line, .. } | Step::Narrate { line, .. } => Some(line),
                    _ => None,
                };
                proptest::prop_assert_eq!(started.line(), line);
            }
            None => proptest::prop_assert!(started.is_finished()),
        }
    }
}

mod story {
    //! The player over a story's variables: `@set` lines set them as the
    //! scene reaches them, and `@if <test>` blocks test them then.

    use shuyi_assets::dialogue::{ParsedScene, parse_dlg_file};
    use shuyi_core::story::{StoryDecls, Value, VarName};

    use super::*;

    /// The ticket's example: `$paid` set in one reply's reaction, and
    /// tested after the choice.
    const TOLL: &str = "\
@var $paid false
@var $coins 0
@scene toll
@left guide neutral
guide: The ferry costs a coin.
@choice
* earnest: Here it is.
  @set $paid = true
  guide: Aboard, then.
* wry: I'll swim.
  guide: Suit yourself.
@endchoice
@set $coins = $coins + 1
@if $paid
guide: Mind the rail.
@else
guide: Mind the current.
@endif
@end
";

    fn toll() -> (ParsedScene, StoryDecls) {
        let (file, errors) = parse_dlg_file::<NoDirective>("toll.dlg", TOLL);
        assert_eq!(errors, []);
        let scene = file.scenes.into_iter().next().unwrap();
        (scene, file.story)
    }

    fn name(n: &str) -> VarName {
        VarName::new(n).unwrap()
    }

    /// Every text box the player shows, taking `reply` at the choice.
    fn read_all(p: &mut DialoguePlayer<Plain>, reply: usize) -> Vec<String> {
        let mut shown = Vec::new();
        while !p.is_finished() {
            if p.is_choosing() {
                p.choose(reply);
            } else {
                shown.push(text(p).unwrap());
                p.advance();
            }
        }
        shown
    }

    #[test]
    fn a_reply_that_sets_a_variable_plays_the_then_part_and_the_other_the_else() {
        let (parsed, decls) = toll();
        let start = decls.start();
        let play = |reply| {
            let mut p =
                DialoguePlayer::with_story(&parsed.scene, Plain, &Present::Everyone, &start);
            let shown = read_all(&mut p, reply);
            (shown, p)
        };
        let (paid, p) = play(0);
        assert_eq!(
            paid,
            ["The ferry costs a coin.", "Aboard, then.", "Mind the rail."]
        );
        assert_eq!(p.story().get("$paid"), Some(&Value::Bool(true)));
        assert_eq!(p.story().get("$coins"), Some(&Value::Int(1)));
        let (swam, p) = play(1);
        assert_eq!(
            swam,
            [
                "The ferry costs a coin.",
                "Suit yourself.",
                "Mind the current."
            ]
        );
        assert_eq!(p.story().get("$paid"), Some(&Value::Bool(false)));
        // What the scene set, applied to where it started, is where it ended.
        for reply in [0, 1] {
            let (_, p) = play(reply);
            let mut replayed = start.clone();
            replayed.apply(&p.story_changes());
            assert_eq!(&replayed, p.story());
        }
        assert_eq!(play(1).1.story_changes().len(), 1, "only $coins changed");
    }

    #[test]
    fn the_player_shows_the_text_boxes_the_walk_lists_for_each_value() {
        let (parsed, decls) = toll();
        for paid in [false, true] {
            let mut story = decls.start();
            story.set(name("$paid"), Value::Bool(paid));
            for reply in [0, 1] {
                let walked: Vec<String> = parsed
                    .text_boxes_with(&Present::Everyone, &story, &[reply])
                    .iter()
                    .map(|b| b.step.text().unwrap().to_owned())
                    .collect();
                let mut p =
                    DialoguePlayer::with_story(&parsed.scene, Plain, &Present::Everyone, &story);
                assert_eq!(
                    read_all(&mut p, reply),
                    walked,
                    "paid {paid}, reply {reply}"
                );
            }
        }
    }

    #[test]
    fn a_player_started_past_a_set_has_the_story_of_reading_to_it() {
        let (parsed, decls) = toll();
        let start = decls.start();
        let mut read = DialoguePlayer::with_story(&parsed.scene, Plain, &Present::Everyone, &start);
        read.advance();
        read.choose(0);
        read.advance();
        assert_eq!(text(&read).as_deref(), Some("Mind the rail."));
        let jumped = DialoguePlayer::from_text_box_with(
            &parsed.scene,
            Plain,
            &Present::Everyone,
            &start,
            2,
            &[0],
        );
        assert_eq!(text(&jumped).as_deref(), Some("Mind the rail."));
        assert_eq!(jumped.story(), read.story());
        assert_eq!(jumped.story().get("$coins"), Some(&Value::Int(1)));
    }

    #[test]
    fn an_if_of_a_lone_character_is_settled_at_the_start_whatever_is_set() {
        let src = "\
@var $here false
@scene s
@left guide neutral
@set $here = true
@if scout
guide: Scout?
@else
guide: Nobody.
@endif
@if scout or $here
guide: Someone.
@endif
@end
";
        let (file, errors) = parse_dlg_file::<NoDirective>("t.dlg", src);
        assert_eq!(errors, []);
        let scene = &file.scenes[0].scene;
        let present = Present::only([]);
        let mut p = DialoguePlayer::with_story(scene, Plain, &present, &file.story.start());
        assert_eq!(read_all(&mut p, 0), ["Nobody.", "Someone."]);
        // With the scout there, the first part plays.
        let mut p = DialoguePlayer::new(scene, Plain, &Present::Everyone);
        assert_eq!(read_all(&mut p, 0), ["Scout?", "Someone."]);
    }

    #[test]
    fn a_test_inside_a_reaction_is_tested_as_the_reaction_reaches_it() {
        let src = "@var $met false
@scene s
@left guide neutral
guide: Hello.
@choice
* earnest: Hi.
  @set $met = true
  @if $met
  guide: Nice to meet you.
  @else
  guide: Who are you?
  @endif
* wry: Bye.
  @if $met
  guide: See you.
  @endif
@endchoice
> The end.
@end
";
        let (file, errors) = parse_dlg_file::<NoDirective>("t.dlg", src);
        assert_eq!(errors, []);
        let scene = &file.scenes[0].scene;
        let start = file.story.start();
        let play = |reply| {
            let mut p = DialoguePlayer::with_story(scene, Plain, &Present::Everyone, &start);
            read_all(&mut p, reply)
        };
        assert_eq!(play(0), ["Hello.", "Nice to meet you.", "The end."]);
        assert_eq!(play(1), ["Hello.", "The end."]);
    }

    #[test]
    fn a_test_whose_part_starts_with_another_tests_that_one_too() {
        let src = "@var $a true
@var $b true
@scene s
@left guide neutral
@choice
* earnest: Go on.
  @if $a
  @if $b
  guide: Both, in the reply.
  @endif
  @endif
* wry: Stop.
@endchoice
@if $a
@if not $b
guide: Only a.
@else
guide: Both.
@endif
@endif
> End.
@end
";
        let (file, errors) = parse_dlg_file::<NoDirective>("t.dlg", src);
        assert_eq!(errors, []);
        let scene = &file.scenes[0].scene;
        let mut p =
            DialoguePlayer::with_story(scene, Plain, &Present::Everyone, &file.story.start());
        assert_eq!(
            read_all(&mut p, 0),
            ["Both, in the reply.", "Both.", "End."]
        );
    }

    #[test]
    fn a_set_past_the_largest_number_stays_at_it() {
        let src = "@var $gold 0
@scene s
@set $gold = $gold + 1
> Rich.
@end
";
        let (file, errors) = parse_dlg_file::<NoDirective>("t.dlg", src);
        assert_eq!(errors, []);
        let mut story = file.story.start();
        story.set(name("$gold"), Value::Int(i64::MAX));
        let p =
            DialoguePlayer::with_story(&file.scenes[0].scene, Plain, &Present::Everyone, &story);
        assert_eq!(p.story().get("$gold"), Some(&Value::Int(i64::MAX)));
        assert_eq!(p.story_changes(), []);
    }

    #[test]
    fn a_new_player_starts_from_no_variables_and_a_missing_one_tests_false() {
        let (parsed, _) = toll();
        let mut p = DialoguePlayer::new(&parsed.scene, Plain, &Present::Everyone);
        assert_eq!(
            read_all(&mut p, 1),
            [
                "The ferry costs a coin.",
                "Suit yourself.",
                "Mind the current."
            ]
        );
        // `$coins` was never in the story: it counted from 0.
        assert_eq!(p.story().get("$coins"), Some(&Value::Int(1)));
        assert_eq!(p.story().get("$paid"), None);
    }
}

/// The text of the lines [`DialoguePlayer::coming_lines`] gives.
fn coming(p: &DialoguePlayer<Plain>, ahead: usize) -> Vec<String> {
    let lines = p.scene().lines();
    let text = |id| lines.iter().find(|l| *l.id == id).unwrap().text.to_string();
    p.coming_lines(ahead).into_iter().map(text).collect()
}

#[test]
fn the_coming_lines_are_the_next_text_boxes_up_to_as_many_as_asked() {
    let mut p = plain(HALL);
    let before = p.clone();
    assert_eq!(coming(&p, 0), [""; 0]);
    assert_eq!(coming(&p, 2), ["Welcome in.", "Thanks."]);
    assert_eq!(coming(&p, 9), ["Welcome in.", "Thanks.", "Alone again."]);
    assert_eq!(p, before, "looking ahead plays nothing");
    p.skip_to_choice();
    assert!(p.is_finished());
    assert_eq!(coming(&p, 3), [""; 0]);
}

#[test]
fn at_a_choice_the_coming_lines_are_the_first_after_each_reply() {
    let src = "\
@scene ask
> Ready?
@choice
* yes: Yes.
  > Good.
  > She nods.
* no: Not yet.
  > Fine.
@endchoice
> Rain.
@end
";
    let mut p = plain(src);
    // The line the choice answers is on screen; its replies' come next.
    assert_eq!(coming(&p, 3), ["Good.", "Fine."]);
    p.advance();
    assert!(p.is_choosing());
    assert_eq!(coming(&p, 3), ["Good.", "Fine."]);
    assert_eq!(
        coming(&p, 1),
        ["Good.", "Fine."],
        "each reply's, all of them"
    );
    p.choose(0);
    assert_eq!(coming(&p, 3), ["She nods.", "Rain."]);
}

#[test]
fn a_reply_with_no_reaction_leads_to_the_line_after_the_choice() {
    let mut p = plain(ASK);
    p.advance();
    assert_eq!(coming(&p, 3), ["Good.", "Let's go.", "Fine."]);
    // Two such replies lead to one line, named once.
    let src = "@scene a\n> A?\n@choice\n* x: X.\n* y: Y.\n@endchoice\n> B.\n@end\n";
    assert_eq!(coming(&plain(src), 3), ["B."]);
    // A reply that leads to another choice, or to the end, has none.
    let src = "@scene a\n> A?\n@choice\n* x: X.\n* y: Y.\n  > B.\n@endchoice\n@end\n";
    assert_eq!(coming(&plain(src), 3), ["B."]);
}

/// A portrait a game builds, through its constructor.
#[test]
fn a_portrait_is_who_and_their_expression() {
    let who = CharacterId("ada".to_owned());
    let literal = Portrait {
        character: &who,
        expression: "smile",
    };
    assert_eq!(Portrait::new(&who, "smile"), literal);
}
