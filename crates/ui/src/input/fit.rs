//! Whether a game's controls fit a target (ADR-0008 §3): on each screen,
//! the required actions it declares ([`Screen::actions`]) must bind to
//! *distinct* inputs the target's profile offers.
//!
//! [`controls_fit`] is the check, pure: a target's profile, the default
//! buttons the game plays it with (the keymap file's table named after
//! the target, [`KeymapDef::target_buttons`]) and the screens' actions in,
//! every [`FitProblem`] out. It fails when:
//!
//! - a binding uses an input the profile lacks: a button it doesn't have,
//!   a chord it doesn't list, a system menu item beyond its slots;
//! - a required action a screen declares has no input the profile offers;
//! - two required actions of one screen share an input.
//!
//! **What counts as an input** is the profile's: its `buttons` (a crank's
//! notches among them, `CrankForward` and `CrankBack`), and each chord it
//! lists as one more. **What doesn't:** long and double presses (a keymap
//! can't say them), chords the profile doesn't list, the system's own
//! buttons (no keymap can name them: the Playdate's Menu and Lock, the
//! Deck's Steam and Quick Access), and the system menu's items
//! (`SystemMenu0` and on), which may hold optional actions only.
//! The engine never folds actions onto fewer buttons to make a game fit:
//! the game redesigns the screen.
//!
//! [`GameControls`] holds a game's keymap and screens for `shuyi check
//! --target`, which asks it through the [`Controls`] trait, by target.
//!
//! **A game that takes no controller**
//! ([`GameData::takes_controller`], said to the check with
//! [`GameControls::with_controller`]) plays with its keys alone: the
//! tables of buttons aren't checked, a target with a keyboard passes, and
//! one without is refused ([`FitRule::NoKeyboard`], ADR-0246).
//!
//! **A game that takes no pointer** ([`GameData::takes_pointer`], said with
//! [`GameControls::with_pointer`]) is refused a touch-screen target that has
//! no keyboard and no table of buttons ([`FitRule::TouchOnly`], ADR-0288).
//!
//! **A game played with the pointer alone** ([`GameData::is_pointer_only`],
//! said with [`GameControls::with_pointer_only`]) needs no key and no
//! button: a target with a pointer or a touch screen passes, and one with
//! neither is refused ([`FitRule::NoPointer`], ADR-0332).
//!
//! [`Screen::actions`]: crate::screen::Screen::actions

use crate::prelude::*;
use alloc::collections::BTreeMap;

use shuyi_assets::keymap::{ActionSet, ButtonChord, Chord, KeymapDef, PadKeys};
use shuyi_assets::target::TargetProfile;

use crate::ctx::GameData;
use crate::screen::Screen;

/// One screen's actions, as the check sees them.
///
/// Kind 3 of ADR-0039: build it with [`ScreenActions::of`], [`ScreenActions::declared`] or
/// [`ScreenActions::undeclared`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ScreenActions<A> {
    /// The screen's [`name`](Screen::name).
    pub screen: &'static str,
    /// What it declares ([`Screen::actions`]); `None` if it doesn't, and
    /// then every action counts as its.
    pub actions: Option<Vec<A>>,
}

impl<A: ActionSet> ScreenActions<A> {
    /// `screen`'s name and the actions it declares.
    pub fn of<G: GameData<Action = A>>(screen: &dyn Screen<G>) -> Self {
        Self {
            screen: screen.name(),
            actions: screen.actions(),
        }
    }

    /// The screen named `screen`, declaring `actions`.
    pub fn declared(screen: &'static str, actions: Vec<A>) -> Self {
        Self {
            screen,
            actions: Some(actions),
        }
    }

    /// The screen named `screen`, declaring no actions: every action
    /// counts as its ([`FitRule::Undeclared`]).
    pub fn undeclared(screen: &'static str) -> Self {
        Self {
            screen,
            actions: None,
        }
    }

    /// Its required actions, each once, in [`ActionSet::ALL`] order.
    fn required(&self) -> impl Iterator<Item = A> + '_ {
        A::ALL.iter().copied().filter(|a| {
            a.is_required()
                && self
                    .actions
                    .as_ref()
                    .is_none_or(|declared| declared.contains(a))
        })
    }
}

/// Which rule a [`FitProblem`] breaks.
///
/// Kind 6 of ADR-0039: more rules may come, so a `match` on it has a `_` arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FitRule {
    /// The keymap has no buttons for a target that has no keyboard.
    NoLayout,
    /// A binding uses a button the target doesn't have, or a chord it
    /// doesn't list.
    NotOnTarget,
    /// A binding uses a system menu item beyond the target's slots.
    MenuSlot,
    /// A required action of a screen has no input the target offers.
    Unreachable,
    /// Two required actions of one screen share an input.
    Shared,
    /// A screen doesn't declare its actions, so every action counts as
    /// its: a warning, not an error.
    Undeclared,
    /// The game takes no controller, and the target has no keyboard:
    /// nothing there plays it.
    NoKeyboard,
    /// The game takes no pointer, and the target is a touch screen with no
    /// keyboard and no table of buttons: nothing there plays it.
    TouchOnly,
    /// The game is played with the pointer alone, and the target has
    /// neither a pointer nor a touch screen, or the game says it takes no
    /// pointer: nothing there plays it.
    NoPointer,
}

impl FitRule {
    /// Whether it fails the check (all but [`Undeclared`](Self::Undeclared)).
    pub fn is_error(self) -> bool {
        self != Self::Undeclared
    }
}

/// A way a game's controls don't fit a target, naming what it is about.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FitProblem {
    /// The rule it breaks.
    pub rule: FitRule,
    /// The screen it is about, if one.
    pub screen: Option<&'static str>,
    /// The actions it is about, by name.
    pub actions: Vec<&'static str>,
    /// The inputs it is about, as the keymap file names them (`East`,
    /// `East+West`).
    pub inputs: Vec<String>,
    /// What is wrong, with the names.
    pub message: String,
}

impl FitProblem {
    /// Whether it fails the check ([`FitRule::is_error`]).
    pub fn is_error(&self) -> bool {
        self.rule.is_error()
    }
}

/// What a binding is on a target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Offer {
    /// An input of the target's: a button it has, or a chord it lists.
    Input,
    /// One of the target's system menu items: for optional actions only.
    Menu,
    /// A button the target doesn't have, or a chord it doesn't list.
    Lacking,
    /// A system menu item beyond the target's slots.
    PastMenu,
}

/// What `binding` is on `profile`'s target.
fn offer(profile: &TargetProfile, binding: ButtonChord) -> Offer {
    let input = &profile.input;
    if binding.buttons().is_some() {
        let listed = input
            .chords
            .iter()
            .any(|&[a, b]| ButtonChord::pair(a, b) == Some(binding));
        return if listed { Offer::Input } else { Offer::Lacking };
    }
    let button = binding.first();
    match button.system_menu_slot() {
        Some(slot) if slot < input.system_menu_slots => Offer::Menu,
        Some(_) => Offer::PastMenu,
        None if input.buttons.contains(&button) => Offer::Input,
        None => Offer::Lacking,
    }
}

/// `names` as a sentence: `"a"`, `"a" and "b"`, `"a", "b" and "c"`.
fn quoted_list(names: &[&str]) -> String {
    let quoted: Vec<String> = names.iter().map(|n| format!("\"{n}\"")).collect();
    match quoted.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        Some((last, _)) => last.clone(),
        None => String::new(),
    }
}

/// Whether the controls of `layout` (a target's default buttons) fit
/// `profile` on each of `screens`: every problem, the layout's first (in
/// action order), then each screen's in the order given (see the [module
/// docs](self)).
pub fn controls_fit<A: ActionSet>(
    profile: &TargetProfile,
    layout: &PadKeys<A>,
    screens: &[ScreenActions<A>],
) -> Vec<FitProblem> {
    let target = profile.id.as_str();
    let mut out = Vec::new();
    for (&action, bindings) in layout {
        for &binding in bindings {
            let name = action.name();
            let (rule, message) = match offer(profile, binding) {
                Offer::Input | Offer::Menu => continue,
                Offer::Lacking if binding.buttons().is_some() => (
                    FitRule::NotOnTarget,
                    format!(
                        "action \"{name}\" is bound to the chord {binding}, which {target} \
                         doesn't list"
                    ),
                ),
                Offer::Lacking => (
                    FitRule::NotOnTarget,
                    format!("action \"{name}\" is bound to {binding}, which {target} doesn't have"),
                ),
                Offer::PastMenu => (
                    FitRule::MenuSlot,
                    format!(
                        "action \"{name}\" is bound to {binding}, but {target}'s system menu \
                         holds {} item(s) of the game's",
                        profile.input.system_menu_slots
                    ),
                ),
            };
            out.push(FitProblem {
                rule,
                screen: None,
                actions: vec![name],
                inputs: vec![binding.to_string()],
                message,
            });
        }
    }
    for screen in screens {
        let name = screen.screen;
        let mut on: BTreeMap<ButtonChord, Vec<&'static str>> = BTreeMap::new();
        for action in screen.required() {
            let bindings = layout.get(&action).map_or(&[][..], Vec::as_slice);
            let usable: Vec<ButtonChord> = bindings
                .iter()
                .copied()
                .filter(|&b| offer(profile, b) == Offer::Input)
                .collect();
            if usable.is_empty() {
                let why = if bindings.is_empty() {
                    "it has no button".to_owned()
                } else if bindings.iter().all(|&b| offer(profile, b) == Offer::Menu) {
                    "a system menu item holds optional actions only".to_owned()
                } else {
                    let shown: Vec<String> = bindings.iter().map(ToString::to_string).collect();
                    format!("it is bound to {}", shown.join(", "))
                };
                out.push(FitProblem {
                    rule: FitRule::Unreachable,
                    screen: Some(name),
                    actions: vec![action.name()],
                    inputs: bindings.iter().map(ToString::to_string).collect(),
                    message: format!(
                        "screen \"{name}\": required action \"{}\" has no input {target} offers \
                         ({why})",
                        action.name()
                    ),
                });
            }
            for binding in usable {
                on.entry(binding).or_default().push(action.name());
            }
        }
        for (binding, actions) in on {
            if actions.len() > 1 {
                out.push(FitProblem {
                    rule: FitRule::Shared,
                    screen: Some(name),
                    message: format!(
                        "screen \"{name}\": required actions {} share {binding} on {target}",
                        quoted_list(&actions)
                    ),
                    actions,
                    inputs: vec![binding.to_string()],
                });
            }
        }
    }
    out
}

/// A game's controls as `shuyi check --target` checks them, by target,
/// and as `shuyi verify --guide` lists them (`shuyi_cli::GameTools::controls`).
pub trait Controls {
    /// Every problem of the game's controls on the target `profile`
    /// describes ([`GameControls::fit`]).
    fn fit(&self, profile: &TargetProfile) -> Vec<FitProblem>;

    /// Each screen's actions with their default keys and buttons, from
    /// the keymap file ([`GameControls::listed`]): what a play guide lists,
    /// so it never drifts from the keymap. Empty, the default, when the
    /// controls don't say.
    fn listed(&self) -> Vec<ScreenKeys> {
        Vec::new()
    }

    /// Whether the game is played with the pointer alone
    /// ([`GameControls::is_pointer_only`]): `shuyi verify --complete` lets
    /// only such a game go without a screen that rebinds its keys. `false`,
    /// the default, when the controls don't say.
    fn is_pointer_only(&self) -> bool {
        false
    }
}

/// One screen's actions and their default keys and buttons, for a play
/// guide ([`Controls::listed`]).
///
/// Kind 3 of ADR-0039: build it with [`ScreenKeys::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ScreenKeys {
    /// The screen's [`name`](Screen::name).
    pub screen: &'static str,
    /// Its actions, in [`ActionSet::ALL`] order: those it declares, or
    /// every one if it declares none.
    pub actions: Vec<ActionKeys>,
}

impl ScreenKeys {
    /// The screen named `screen`, with `actions`.
    pub fn new(screen: &'static str, actions: Vec<ActionKeys>) -> Self {
        Self { screen, actions }
    }
}

/// One action's default keys and buttons, by their names in a keymap file
/// (`Enter`, `Shift+Space`, `South`).
///
/// Kind 3 of ADR-0039: build it with [`ActionKeys::new`] and
/// [`ActionKeys::with_buttons`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ActionKeys {
    /// The action's [name](ActionSet::name).
    pub action: &'static str,
    /// Its keys in the keymap's first layout, in file order, then its
    /// [fixed keys](ActionSet::fixed_keys).
    pub keys: Vec<String>,
    /// Its controller buttons and button chords, in file order.
    pub buttons: Vec<String>,
}

impl ActionKeys {
    /// The action named `action`, on `keys`, with no buttons.
    pub fn new(action: &'static str, keys: Vec<String>) -> Self {
        Self {
            action,
            keys,
            buttons: Vec::new(),
        }
    }

    /// The same, on `buttons` too.
    #[must_use]
    pub fn with_buttons(self, buttons: Vec<String>) -> Self {
        Self { buttons, ..self }
    }
}

/// A game's keymap and its screens, for the check on every target.
#[derive(Debug, Clone)]
pub struct GameControls<A: ActionSet> {
    keymap: KeymapDef<A>,
    screens: Vec<ScreenActions<A>>,
    /// Whether the game takes a controller.
    controller: bool,
    /// Whether the game takes a pointer.
    pointer: bool,
    /// Whether the game is played with the pointer alone.
    pointer_only: bool,
}

impl<A: ActionSet> GameControls<A> {
    /// The game whose default bindings are `keymap`, with no screens yet,
    /// taking a controller and a pointer.
    pub fn new(keymap: KeymapDef<A>) -> Self {
        Self {
            keymap,
            screens: Vec::new(),
            controller: true,
            pointer: true,
            pointer_only: false,
        }
    }

    /// The same, taking a controller or not: what the game's data says
    /// ([`GameData::takes_controller`]). A game that takes none is checked
    /// on its keys alone ([`fit`](Self::fit)).
    #[must_use]
    pub fn with_controller(mut self, takes: bool) -> Self {
        self.controller = takes;
        self
    }

    /// Whether the game takes a controller (it does, until
    /// [`with_controller`](Self::with_controller) says otherwise).
    pub fn takes_controller(&self) -> bool {
        self.controller
    }

    /// The same, taking a pointer or not: what the game's data says
    /// ([`GameData::takes_pointer`]). It changes what [`fit`](Self::fit)
    /// says of a touch-screen target.
    #[must_use]
    pub fn with_pointer(mut self, takes: bool) -> Self {
        self.pointer = takes;
        self
    }

    /// Whether the game takes a pointer (it does, until
    /// [`with_pointer`](Self::with_pointer) says otherwise).
    pub fn takes_pointer(&self) -> bool {
        self.pointer
    }

    /// The same, played with the pointer alone or not: what the game's data
    /// says ([`GameData::is_pointer_only`]). Such a game is checked on the
    /// target's pointer alone ([`fit`](Self::fit)).
    #[must_use]
    pub fn with_pointer_only(mut self, only: bool) -> Self {
        self.pointer_only = only;
        self
    }

    /// Whether the game is played with the pointer alone (it isn't, until
    /// [`with_pointer_only`](Self::with_pointer_only) says so).
    pub fn is_pointer_only(&self) -> bool {
        self.pointer_only
    }

    /// The same, with `screen` too. Every screen the game can show is
    /// listed, overlays and popups on their own.
    #[must_use]
    pub fn with(mut self, screen: ScreenActions<A>) -> Self {
        self.screens.push(screen);
        self
    }

    /// The screens listed, in order.
    pub fn screens(&self) -> &[ScreenActions<A>] {
        &self.screens
    }

    /// Each screen listed, in order, with its actions' default keys (the
    /// keymap's first layout, then the fixed keys) and buttons (its `pad`
    /// table), named as the keymap file names them: a play guide's
    /// controls, which change when the file does. A layout's key that a
    /// fixed key of another action of its group takes is left out: the
    /// fixed one is what it does.
    pub fn listed(&self) -> Vec<ScreenKeys> {
        let layout = self.keymap.first_layout();
        let keys_of = |action: A| -> Vec<String> {
            let own = layout.map_or(&[][..], |layout| self.keymap.chords(layout, action));
            let taken = |chord: &Chord| {
                A::fixed_keys().iter().any(|&(fixed, other)| {
                    fixed == *chord && other != action && other.group() == action.group()
                })
            };
            let fixed = A::fixed_keys().iter().filter(|&&(_, a)| a == action);
            own.iter()
                .filter(|chord| !taken(chord))
                .chain(fixed.map(|(chord, _)| chord))
                .map(ToString::to_string)
                .collect()
        };
        let buttons_of = |action: A| -> Vec<String> {
            self.keymap
                .buttons(action)
                .iter()
                .map(ToString::to_string)
                .collect()
        };
        self.screens
            .iter()
            .map(|screen| {
                let actions = A::ALL
                    .iter()
                    .copied()
                    .filter(|a| screen.actions.as_ref().is_none_or(|d| d.contains(a)))
                    .map(|a| ActionKeys::new(a.name(), keys_of(a)).with_buttons(buttons_of(a)))
                    .collect();
                ScreenKeys::new(screen.screen, actions)
            })
            .collect()
    }

    /// Every problem on `profile`'s target: a warning for each screen that
    /// doesn't declare its actions, then [`controls_fit`] on the keymap's
    /// table for the target. A target without a table plays with the keys
    /// if it has a keyboard (the keymap file's own check covers them), and
    /// fails if it hasn't. For a game that takes no controller
    /// ([`with_controller`](Self::with_controller)) no table is checked:
    /// a target with a keyboard passes, and one without fails
    /// ([`FitRule::NoKeyboard`]). For a game that takes no pointer
    /// ([`with_pointer`](Self::with_pointer)) a touch-screen target without
    /// a table or a keyboard fails by [`FitRule::TouchOnly`]. For a game
    /// played with the pointer alone
    /// ([`with_pointer_only`](Self::with_pointer_only)) no key or button is
    /// checked, nor what a screen declares: a target with a pointer or a
    /// touch screen passes, and one with neither fails
    /// ([`FitRule::NoPointer`]), as every target does if the game also says
    /// it takes no pointer.
    pub fn fit(&self, profile: &TargetProfile) -> Vec<FitProblem> {
        let target = profile.id.as_str();
        if self.pointer_only {
            return self.pointer_fit(profile).into_iter().collect();
        }
        let mut out: Vec<FitProblem> = self
            .screens
            .iter()
            .filter(|s| s.actions.is_none())
            .map(|s| FitProblem {
                rule: FitRule::Undeclared,
                screen: Some(s.screen),
                actions: Vec::new(),
                inputs: Vec::new(),
                message: format!(
                    "screen \"{}\" doesn't declare its actions (Screen::actions): every action \
                     counts as its",
                    s.screen
                ),
            })
            .collect();
        if !self.controller {
            if !profile.input.keyboard {
                out.push(FitProblem {
                    rule: FitRule::NoKeyboard,
                    screen: None,
                    actions: Vec::new(),
                    inputs: Vec::new(),
                    message: format!(
                        "the game takes no controller, and {target} has no keyboard: nothing \
                         there plays it"
                    ),
                });
            }
            return out;
        }
        match self.keymap.target_buttons(target) {
            Some(layout) => out.extend(controls_fit(profile, layout, &self.screens)),
            None if profile.input.keyboard => {}
            None if !self.pointer && profile.input.touch => out.push(FitProblem {
                rule: FitRule::TouchOnly,
                screen: None,
                actions: Vec::new(),
                inputs: Vec::new(),
                message: format!(
                    "the game takes no pointer, and {target} is a touch screen with no keyboard: \
                     nothing there plays it unless the keymap file has a table for it in \
                     `targets` (\"{target}\")"
                ),
            }),
            None => out.push(FitProblem {
                rule: FitRule::NoLayout,
                screen: None,
                actions: Vec::new(),
                inputs: Vec::new(),
                message: format!(
                    "the keymap file has no buttons for {target}, which has no keyboard: give \
                     it a table in `targets` (\"{target}\")"
                ),
            }),
        }
        out
    }

    /// Why nothing on `profile`'s target plays a game played with the
    /// pointer alone, if nothing does.
    fn pointer_fit(&self, profile: &TargetProfile) -> Option<FitProblem> {
        let target = profile.id.as_str();
        let message = if !self.pointer {
            "the game says it is played with the pointer alone (GameData::is_pointer_only) and \
             that it takes no pointer (GameData::takes_pointer): nothing plays it; keep one"
                .to_owned()
        } else if profile.input.pointer || profile.input.touch {
            return None;
        } else {
            format!(
                "the game is played with the pointer alone, and {target} has neither a pointer \
                 nor a touch screen: nothing there plays it"
            )
        };
        Some(FitProblem {
            rule: FitRule::NoPointer,
            screen: None,
            actions: Vec::new(),
            inputs: Vec::new(),
            message,
        })
    }
}

impl<A: ActionSet> Controls for GameControls<A> {
    fn fit(&self, profile: &TargetProfile) -> Vec<FitProblem> {
        GameControls::fit(self, profile)
    }

    fn listed(&self) -> Vec<ScreenKeys> {
        GameControls::listed(self)
    }

    fn is_pointer_only(&self) -> bool {
        self.pointer_only
    }
}

#[cfg(test)]
mod tests;
