//! `action_set!` (ticket 4124, ADR-0237): a set it writes answers every
//! `ActionSet` question as the book's box pusher's hand-written `Action`
//! did, and the Key bindings screen built from it shows the rows that
//! game wrote by hand.

use shuyi::assets::keymap::{ActionSet, Chord, Key, UiAction};
use shuyi::prelude::{AppInfo, BasicData, BasicGame, Layer, Screen};
use shuyi::ui::screens::key_bindings::{KeyBindingsScreen, KeyRow, RowGroup};

shuyi::action_set! {
    /// The box pusher's actions (`site/tutorial/10-ship`).
    pub enum Action: UiAction + {
        /// Take back the last move.
        Undo: repeat,
    }
}

shuyi::action_set! {
    /// The six alone.
    enum Six: UiAction + {}
}

shuyi::action_set! {
    /// Three of a game's own, one of which repeats.
    #[derive(Default)]
    pub(crate) enum Three: UiAction + {
        /// Show the whole map.
        Overview,
        /// Step to the next unit, again and again while held.
        NextUnit: repeat,
        /// End the turn.
        #[default]
        EndTurn
    }
}

shuyi::action_set! {
    /// One action of each form of the flags (ADR-0246).
    enum Flags: UiAction + {
        /// No flag: required, pressed once.
        Plain,
        /// Repeats while held.
        Held: repeat,
        /// The player may leave it with no key.
        Spare: optional,
        /// Both.
        SpareHeld: optional repeat,
    }
}

/// The box pusher's `Action` as `site/tutorial/10-ship` wrote it by hand
/// before the macro (2026-12-16), its impl unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Hand {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Cancel,
    Undo,
}

/// The hand-written set's fixed keys: plain `Escape` cancels.
const HAND_FIXED_KEYS: [(Chord, Hand); 1] = [(Chord::plain(Key::Escape), Hand::Cancel)];

impl ActionSet for Hand {
    type Group = ();

    const ALL: &'static [Self] = &[
        Self::Up,
        Self::Down,
        Self::Left,
        Self::Right,
        Self::Confirm,
        Self::Cancel,
        Self::Undo,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Up => "Up",
            Self::Down => "Down",
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Confirm => "Confirm",
            Self::Cancel => "Cancel",
            Self::Undo => "Undo",
        }
    }

    fn is_repeatable(self) -> bool {
        !matches!(self, Self::Confirm | Self::Cancel)
    }

    fn is_required(self) -> bool {
        true
    }

    fn is_rebindable(self) -> bool {
        true
    }

    fn group(self) {}

    fn ui(self) -> Option<UiAction> {
        match self {
            Self::Up => Some(UiAction::Up),
            Self::Down => Some(UiAction::Down),
            Self::Left => Some(UiAction::Left),
            Self::Right => Some(UiAction::Right),
            Self::Confirm => Some(UiAction::Confirm),
            Self::Cancel => Some(UiAction::Cancel),
            Self::Undo => None,
        }
    }

    fn fixed_keys() -> &'static [(Chord, Self)] {
        &HAND_FIXED_KEYS
    }
}

/// The box pusher's Key bindings rows as it wrote them by hand
/// (`options.rs`' `KEY_ROWS`, 2026-12-16).
const KEY_ROWS: [KeyRow<Action>; 7] = [
    (Action::Up, "key_bindings.action.up", RowGroup::Required),
    (Action::Down, "key_bindings.action.down", RowGroup::Required),
    (Action::Left, "key_bindings.action.left", RowGroup::Required),
    (
        Action::Right,
        "key_bindings.action.right",
        RowGroup::Required,
    ),
    (
        Action::Confirm,
        "key_bindings.action.confirm",
        RowGroup::Required,
    ),
    (
        Action::Cancel,
        "key_bindings.action.cancel",
        RowGroup::Required,
    ),
    (Action::Undo, "key_bindings.action.undo", RowGroup::Required),
];

/// Every question `ActionSet` asks, answered for `a`: its name, the action
/// its name finds, whether it repeats, is required and can be rebound,
/// and what it is to the widgets.
fn answers<A: ActionSet>(
    a: A,
) -> (
    &'static str,
    Option<&'static str>,
    [bool; 3],
    Option<UiAction>,
) {
    (
        a.name(),
        A::from_name(a.name()).map(ActionSet::name),
        [a.is_repeatable(), a.is_required(), a.is_rebindable()],
        a.ui(),
    )
}

/// A set's fixed keys, each with its action's name.
fn fixed<A: ActionSet>() -> Vec<(Chord, &'static str)> {
    A::fixed_keys()
        .iter()
        .map(|&(c, a)| (c, a.name()))
        .collect()
}

#[test]
fn the_macros_action_answers_as_the_hand_written_one_did() {
    assert_eq!(Action::ALL.len(), Hand::ALL.len());
    for (&made, &hand) in Action::ALL.iter().zip(Hand::ALL) {
        assert_eq!(answers(made), answers(hand), "{made:?}");
        if let Some(ui) = hand.ui() {
            assert_eq!(
                Action::for_ui(ui).map(ActionSet::name),
                Hand::for_ui(ui).map(ActionSet::name)
            );
        }
    }
    assert_eq!(fixed::<Action>(), fixed::<Hand>());
    assert_eq!(fixed::<Action>(), fixed::<UiAction>());
}

/// What every set the macro writes holds, over its whole `ALL`: each name
/// finds its action, each of the six is its own move and answers as
/// `UiAction` does, and each action is required, rebindable and labelled.
fn holds_for_every_action<A: ActionSet>(own: &[(&str, bool, &str)]) {
    let six: Vec<&str> = UiAction::ALL.iter().map(|u| u.name()).collect();
    let names: Vec<&str> = A::ALL.iter().map(|a| a.name()).collect();
    let own_names: Vec<&str> = own.iter().map(|&(name, ..)| name).collect();
    assert_eq!(names, [six.as_slice(), own_names.as_slice()].concat());
    for &a in A::ALL {
        assert_eq!(A::from_name(a.name()), Some(a));
        assert!(a.is_required() && a.is_rebindable());
    }
    let (six_actions, own_actions) = A::ALL.split_at(UiAction::ALL.len());
    for (&a, &ui) in six_actions.iter().zip(UiAction::ALL) {
        assert_eq!(a.ui(), Some(ui));
        assert_eq!(A::for_ui(ui), Some(a));
        assert_eq!(a.is_repeatable(), ui.is_repeatable());
        assert_eq!(
            a.label_key().map(str::to_owned),
            Some(format!("key_bindings.action.{}", a.name().to_lowercase()))
        );
    }
    for (&a, &(_, repeat, label)) in own_actions.iter().zip(own) {
        assert_eq!(a.ui(), None);
        assert_eq!(a.is_repeatable(), repeat, "{a:?}");
        assert_eq!(a.label_key(), Some(label));
    }
    assert_eq!(fixed::<A>(), fixed::<UiAction>());
}

#[test]
fn the_macro_writes_the_six_and_none_one_or_three_of_a_games_own() {
    holds_for_every_action::<Six>(&[]);
    holds_for_every_action::<Action>(&[("Undo", true, "key_bindings.action.undo")]);
    holds_for_every_action::<Three>(&[
        ("Overview", false, "key_bindings.action.overview"),
        ("NextUnit", true, "key_bindings.action.next_unit"),
        ("EndTurn", false, "key_bindings.action.end_turn"),
    ]);
    // The enum's own attributes come through.
    assert_eq!(Three::default(), Three::EndTurn);
}

#[test]
fn an_optional_action_is_not_required_and_every_other_one_stays_so() {
    let flags = |a: Flags| (a.is_repeatable(), a.is_required());
    assert_eq!(flags(Flags::Plain), (false, true));
    assert_eq!(flags(Flags::Held), (true, true));
    assert_eq!(flags(Flags::Spare), (false, false));
    assert_eq!(flags(Flags::SpareHeld), (true, false));
    // The six stay required, and an optional action is as rebindable and
    // as labelled as any other.
    let (six, own) = Flags::ALL.split_at(UiAction::ALL.len());
    assert!(six.iter().all(|a| a.is_required()));
    assert_eq!(own.len(), 4);
    assert!(Flags::ALL.iter().all(|a| a.is_rebindable()));
    assert_eq!(
        Flags::SpareHeld.label_key(),
        Some("key_bindings.action.spare_held")
    );
    assert_eq!(Flags::from_name("Spare"), Some(Flags::Spare));
}

/// The box pusher's files the Key bindings screen reads.
static FILES: &[(&str, &[u8])] = &[
    (
        "en.ron",
        include_bytes!("../../../site/tutorial/10-ship/crates/game/files/en.ron"),
    ),
    (
        "font/atlas.png",
        include_bytes!("../../../site/tutorial/10-ship/crates/game/files/font/atlas.png"),
    ),
    (
        "font/atlas.ron",
        include_bytes!("../../../site/tutorial/10-ship/crates/game/files/font/atlas.ron"),
    ),
    (
        "keymap.ron",
        include_bytes!("../../../site/tutorial/10-ship/crates/game/files/keymap.ron"),
    ),
    (
        "palette.ron",
        include_bytes!("../../../site/tutorial/10-ship/crates/game/files/palette.ron"),
    ),
];

#[test]
fn the_key_bindings_screen_lists_every_action_as_the_box_pushers_rows_did() {
    let app = AppInfo::new("Box Pusher", "dev.shuyi.box-pusher", "0.1.0");
    let game: BasicGame<Action> = BasicGame::new(app, Layer::table("files", FILES), |ctx| {
        Box::new(KeyBindingsScreen::all(ctx))
    });
    let ctx = game.ctx().unwrap_or_else(|why| panic!("{why}"));
    let all = KeyBindingsScreen::all(&ctx);
    let by_hand = KeyBindingsScreen::new(&ctx, &KEY_ROWS);
    assert_eq!(all.view(&ctx), by_hand.view(&ctx));
    // The view, as the player reads it: one group, every action labelled.
    let view = all.view(&ctx);
    let groups: Vec<(&str, bool, Vec<&str>)> = view
        .groups
        .iter()
        .map(|g| {
            (
                g.heading.as_str(),
                g.required,
                g.rows.iter().map(|r| r.label.as_str()).collect(),
            )
        })
        .collect();
    assert_eq!(
        groups,
        [(
            "Must have a key",
            true,
            vec!["Up", "Down", "Left", "Right", "Confirm", "Cancel", "Undo"]
        )]
    );
    assert_eq!(all.name(), KeyBindingsScreen::<BasicData<Action>>::NAME);
}
