//! [`Keymap`]: the lookup from key chords and controller buttons to a
//! game's actions, plus the key-repeat timings.
//! Generic over the game's [`ActionSet`].

use crate::prelude::*;
use alloc::collections::BTreeMap;
use shuyi_assets::keymap::KeymapDef;
use shuyi_assets::keymap::{
    ActionSet, Button, ButtonChord, Chord, ChordDef, Key, Layout, RepeatDef, UiAction,
};

use super::pad::{self, ButtonSet, PadKind};
use super::state::Device;

/// Lookup from chord, and from controller button or
/// [button chord](ButtonChord), to actions, plus repeat and chord timings.
/// A chord or button is on at most one action of each
/// [group](ActionSet::Group), so one press can give an action of
/// each group: the screen on top reacts to the ones it uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keymap<A: ActionSet> {
    /// Every chord that does something, fixed keys included, with its
    /// actions in group order.
    bindings: BTreeMap<Chord, Vec<A>>,
    /// Each action's own chords (not the fixed keys), in the order given.
    chords: BTreeMap<A, Vec<Chord>>,
    /// Every controller button or button chord that does something, with
    /// its actions in group order.
    pad: BTreeMap<ButtonChord, Vec<A>>,
    /// Each action's buttons and button chords, in the order given.
    buttons: BTreeMap<A, Vec<ButtonChord>>,
    repeat: RepeatDef,
    chord: ChordDef,
    /// The layer buttons: see [`chord_wait`](Self::chord_wait).
    layer_buttons: ButtonSet,
}

/// How long a controller button that is in a [button chord](ButtonChord)
/// holds back its own actions, so that pressing its partner can fire the
/// chord instead. See [`Keymap::chord_wait`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordWait {
    /// Not at all: it acts on press, like any button. A button in no chord,
    /// or one whose own action repeats (the cursor never lags). A chord
    /// with it fires only when it is pressed while its partner waits.
    None,
    /// For the chord window or until it is let go, whichever is first: its
    /// partner may come just after it.
    Window,
    /// Until it is let go: a partner that acts on press may come any time
    /// while it is held. A layer button always waits so.
    Release,
}

impl<A: ActionSet> Keymap<A> {
    /// A keymap with `bindings` plus the game's
    /// [fixed keys](ActionSet::fixed_keys). A chord listed twice for one
    /// group keeps its last action of that group;
    /// [reserved](Chord::is_reserved) chords (plain `Escape` and `Delete`)
    /// are left out.
    pub fn new(bindings: impl IntoIterator<Item = (Chord, A)>, repeat: RepeatDef) -> Self {
        let mut lookup = BTreeMap::new();
        let mut chords: BTreeMap<A, Vec<Chord>> = BTreeMap::new();
        for (chord, action) in bindings {
            if chord.is_reserved() {
                continue;
            }
            if let Some(old) = put(&mut lookup, chord, action)
                && let Some(list) = chords.get_mut(&old)
            {
                list.retain(|&c| c != chord);
            }
            chords.entry(action).or_default().push(chord);
        }
        for &(chord, action) in A::fixed_keys() {
            put(&mut lookup, chord, action);
        }
        Self {
            bindings: lookup,
            chords,
            pad: BTreeMap::new(),
            buttons: BTreeMap::new(),
            repeat,
            chord: ChordDef::default(),
            layer_buttons: ButtonSet::EMPTY,
        }
    }

    /// This keymap with `pad` as its controller buttons and button chords,
    /// replacing any it had. A button or chord listed twice for one group
    /// keeps its last action of that group.
    #[must_use]
    pub fn with_pad<B: Into<ButtonChord>>(mut self, pad: impl IntoIterator<Item = (B, A)>) -> Self {
        self.pad.clear();
        self.buttons.clear();
        for (button, action) in pad {
            let button = button.into();
            if let Some(old) = put(&mut self.pad, button, action)
                && let Some(list) = self.buttons.get_mut(&old)
            {
                list.retain(|&b| b != button);
            }
            self.buttons.entry(action).or_default().push(button);
        }
        self
    }

    /// This keymap with `chord` as its button chords' timing.
    #[must_use]
    pub fn with_chord(mut self, chord: ChordDef) -> Self {
        self.chord = chord;
        self
    }

    /// This keymap with `buttons` as its *layer buttons*, replacing any it
    /// had: each, held, gives the buttons it is in a chord with a second
    /// meaning for as long as it is held ([`chord_wait`](Self::chord_wait)).
    #[must_use]
    pub fn with_layer_buttons(mut self, buttons: impl IntoIterator<Item = Button>) -> Self {
        self.layer_buttons = buttons.into_iter().collect();
        self
    }

    /// Whether `button` is a layer button
    /// ([`with_layer_buttons`](Self::with_layer_buttons)).
    pub fn is_layer_button(&self, button: Button) -> bool {
        self.layer_buttons.contains(button)
    }

    /// This keymap with the default controller buttons from a validated
    /// keymap definition (the same in every layout and the layout picker),
    /// its chord timing and its layer buttons.
    #[must_use]
    pub fn with_default_pad(self, def: &KeymapDef<A>) -> Self {
        let pad = def.pad.iter();
        self.with_pad(pad.flat_map(|(&a, buttons)| buttons.iter().map(move |&b| (b, a))))
            .with_def_chords(def)
    }

    /// This keymap with a validated keymap definition's chord timing and
    /// layer buttons.
    #[must_use]
    pub fn with_def_chords(self, def: &KeymapDef<A>) -> Self {
        self.with_chord(def.chord)
            .with_layer_buttons(def.layer_buttons.iter().copied())
    }

    /// `layout`'s default bindings from a validated keymap definition (no
    /// player changes; for those see
    /// [`PlayerKeys`](super::bindings::PlayerKeys)), with its repeat
    /// timings and the default controller buttons. A definition without
    /// that layout gives a keymap with only the fixed keys and the buttons.
    pub fn for_layout(def: &KeymapDef<A>, layout: Layout) -> Self {
        let keys = def.layouts.get(&layout).into_iter().flatten();
        let bindings = keys.flat_map(|(&a, chords)| chords.iter().map(move |&c| (c, a)));
        Self::new(bindings, def.repeat).with_default_pad(def)
    }

    /// The keys that work before any layout is chosen, from the keymap
    /// definition's `layout_picker` section, so the layout picker can be
    /// used whichever hand the player types with. Actions it doesn't list
    /// have no key. The controller buttons are the default ones, as in
    /// every layout.
    pub fn layout_picker(def: &KeymapDef<A>) -> Self {
        let bindings = def.layout_picker.iter().map(|(&c, &a)| (c, a));
        Self::new(bindings, def.repeat).with_default_pad(def)
    }

    /// The actions bound to `chord`, one at most of each group, in group
    /// order. `Shift+h` and `h` are distinct: there is no fallback from a
    /// shifted chord to the plain one.
    pub fn actions(&self, chord: Chord) -> &[A] {
        self.bindings.get(&chord).map_or(&[], Vec::as_slice)
    }

    /// The first of [`actions`](Self::actions), if any: the only one for a
    /// chord of a single group.
    pub fn action(&self, chord: Chord) -> Option<A> {
        self.actions(chord).first().copied()
    }

    /// The actions bound to the controller button `button` on its own, as
    /// [`actions`](Self::actions).
    pub fn pad_actions(&self, button: Button) -> &[A] {
        self.chord_actions(ButtonChord::single(button))
    }

    /// The first of [`pad_actions`](Self::pad_actions), if any.
    pub fn pad_action(&self, button: Button) -> Option<A> {
        self.pad_actions(button).first().copied()
    }

    /// The actions bound to `chord` (a button chord, or one button), as
    /// [`actions`](Self::actions).
    pub fn chord_actions(&self, chord: ButtonChord) -> &[A] {
        self.pad.get(&chord).map_or(&[], Vec::as_slice)
    }

    /// Every controller button and button chord bound to `action`, in the
    /// order they were given (file order for the keymap file).
    pub fn buttons_for(&self, action: A) -> Vec<ButtonChord> {
        self.buttons.get(&action).cloned().unwrap_or_default()
    }

    /// Key-repeat timings.
    pub fn repeat(&self) -> RepeatDef {
        self.repeat
    }

    /// Button chords' timing.
    pub fn chord(&self) -> ChordDef {
        self.chord
    }

    /// How long `button` holds back its own actions when pressed, so that
    /// a [button chord](ButtonChord) with it can fire instead.
    /// A button in no chord, or whose own action
    /// [repeats](ActionSet::is_repeatable) (the D-pad on the cursor), acts
    /// on press. A [layer button](Self::with_layer_buttons) in a chord
    /// waits until it is let go, and a button whose every partner is a
    /// layer button acts on press: the layer button is held first, as
    /// long as you like (`RightTrigger` held, then `West`). Otherwise it
    /// waits until it is let go if a partner of its acts on press (`B` in
    /// `B+←`: hold it as long as you like before `←`) or it has no action
    /// of its own; else for the chord window or its release, whichever is
    /// first (`A` in `A+B`). A pad with no chords acts on press
    /// throughout, exactly as before chords.
    pub fn chord_wait(&self, button: Button) -> ChordWait {
        let repeats = |b| self.pad_actions(b).iter().any(|a| a.is_repeatable());
        let mut partners = self.pad.keys().filter_map(|c| c.partner(button)).peekable();
        if partners.peek().is_none() {
            ChordWait::None
        } else if self.is_layer_button(button) {
            ChordWait::Release
        } else if repeats(button) || partners.all(|b| self.is_layer_button(b)) {
            ChordWait::None
        } else if self.pad_actions(button).is_empty() || self.partners(button).any(repeats) {
            ChordWait::Release
        } else {
            ChordWait::Window
        }
    }

    /// The buttons `button` is in a bound [chord](ButtonChord) with.
    fn partners(&self, button: Button) -> impl Iterator<Item = Button> + '_ {
        self.pad.keys().filter_map(move |c| c.partner(button))
    }

    /// Each bound [chord](ButtonChord) `button` is in, as its other button
    /// and the chord's actions, in [`Button::ALL`] order of the other
    /// button: what a guide shown while a [layer
    /// button](Self::with_layer_buttons) is held lists.
    pub fn chords_with(&self, button: Button) -> Vec<(Button, &[A])> {
        let mut chords: Vec<(Button, &[A])> = self
            .pad
            .iter()
            .filter_map(|(c, actions)| Some((c.partner(button)?, actions.as_slice())))
            .collect();
        chords.sort_by_key(|&(partner, _)| partner);
        chords
    }

    /// Every chord bound to `action` (its key slots), in the order they
    /// were given: slot order for the player's bindings, file order for
    /// the keymap file. Leaves out the fixed keys (see
    /// [`fixed_chords_for`](Self::fixed_chords_for)).
    pub fn chords_for(&self, action: A) -> Vec<Chord> {
        self.chords.get(&action).cloned().unwrap_or_default()
    }

    /// The [fixed chords](ActionSet::fixed_keys) that also trigger
    /// `action` in every keymap and can't be rebound.
    pub fn fixed_chords_for(action: A) -> Vec<Chord> {
        A::fixed_keys()
            .iter()
            .filter(|&&(_, a)| a == action)
            .map(|&(c, _)| c)
            .collect()
    }

    /// What moves the cursor, for help text: `arrows` (the language's word
    /// for them) when the primary chords of the actions the game takes for
    /// [up, left, down and right](ActionSet::ui) are the plain arrow keys,
    /// otherwise those chords in up-left-down-right order (`wasd`). `None`
    /// if any of them is unbound, or the game has no such action. Lives
    /// here, not with the help text, because it names keys.
    pub fn cursor_keys_name(&self, arrows_name: &str) -> Option<String> {
        let (chords, arrows) = self.cursor_chords()?;
        Some(if arrows {
            arrows_name.to_owned()
        } else {
            chords.iter().map(ToString::to_string).collect()
        })
    }

    /// The primary chords of the actions the game takes for up, left,
    /// down and right, in that order, and whether they are the plain arrow
    /// keys. `None` if any of them is unbound, or the game has no such
    /// action.
    pub(crate) fn cursor_chords(&self) -> Option<([Chord; 4], bool)> {
        let order = [
            (UiAction::Up, Key::Up),
            (UiAction::Left, Key::Left),
            (UiAction::Down, Key::Down),
            (UiAction::Right, Key::Right),
        ];
        let mut chords = [Chord::plain(Key::Up); 4];
        for (chord, &(ui, _)) in chords.iter_mut().zip(&order) {
            *chord = self.primary(A::for_ui(ui)?)?;
        }
        let arrows = chords
            .iter()
            .zip(order)
            .all(|(chord, (_, arrow))| *chord == Chord::plain(arrow));
        Some((chords, arrows))
    }

    /// What moves the cursor on a pad of `kind`, for help text: the whole
    /// sets of direction buttons the four cursor actions are on, joined
    /// with `/` (`D-pad/L-stick` with this game's defaults); if they are on
    /// no whole set, each one's [`primary_button`](Self::primary_button)'s
    /// name in up-left-down-right order. `None` if any cursor action has no
    /// button.
    pub fn cursor_buttons_name(&self, kind: PadKind) -> Option<String> {
        let mut bound: [Vec<Button>; 4] = Default::default();
        let order = [
            UiAction::Up,
            UiAction::Down,
            UiAction::Left,
            UiAction::Right,
        ];
        for (buttons, ui) in bound.iter_mut().zip(order) {
            let all = self.buttons_for(A::for_ui(ui)?);
            *buttons = all.iter().filter_map(|c| c.single_button()).collect();
        }
        pad::cursor_buttons_name(kind, &bound)
    }

    /// The button (or button chord) help text names for `action`: the
    /// first of [`buttons_for`](Self::buttons_for), or `None` if it has
    /// none.
    pub fn primary_button(&self, action: A) -> Option<ButtonChord> {
        self.buttons_for(action).into_iter().next()
    }

    /// The chord help text names for `action`: the first of
    /// [`chords_for`](Self::chords_for), or `None` if it has none.
    pub fn primary(&self, action: A) -> Option<Chord> {
        self.chords_for(action).into_iter().next()
    }

    /// Whether `action` has a key (keyboard) or a button (pad) for `device`.
    pub fn has_input(&self, action: A, device: Device) -> bool {
        match device {
            Device::Keyboard => self.primary(action).is_some(),
            Device::Pad(_) => self.primary_button(action).is_some(),
        }
    }
}

/// Binds `item` to `action` in `lookup`, replacing (and returning) the
/// action of the same group it had; its actions stay in group order.
fn put<T: Copy + Ord, A: ActionSet>(
    lookup: &mut BTreeMap<T, Vec<A>>,
    item: T,
    action: A,
) -> Option<A> {
    let actions = lookup.entry(item).or_default();
    let old = actions
        .iter()
        .position(|a| a.group() == action.group())
        .map(|i| actions.remove(i));
    actions.push(action);
    actions.sort_by_key(|a| a.group());
    old
}
