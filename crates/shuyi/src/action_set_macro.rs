//! [`action_set!`](crate::action_set): a game's actions in a few lines,
//! the engine's six moves and the game's own, with their `ActionSet` impl
//! written for them (ADR-0237). The impl by hand stays the long form, for
//! a set the macro doesn't write: actions that share a key, that the
//! player can't rebind, or that the six aren't part of. An action the
//! player may leave with no key is the macro's `optional` flag (ADR-0246).

/// A game's action set: `UiAction`'s six moves (`Up`, `Down`, `Left`,
/// `Right`, `Confirm`, `Cancel`), then the game's own actions, as an enum
/// with its [`ActionSet`](crate::assets::keymap::ActionSet) impl.
///
/// ```
/// shuyi::action_set! {
///     /// Everything a player can ask for.
///     pub enum Action: UiAction + {
///         /// Take back the last move.
///         Undo: repeat,
///         /// Look at the whole level.
///         Overview,
///         /// Show or hide the grid's lines: a shortcut a player may
///         /// leave with no key.
///         ToggleGrid: optional,
///     }
/// }
///
/// use shuyi::prelude::{ActionSet, UiAction};
///
/// assert_eq!(Action::ALL.len(), 9);
/// assert_eq!(Action::from_name("Undo"), Some(Action::Undo));
/// assert_eq!(Action::for_ui(UiAction::Cancel), Some(Action::Cancel));
/// assert!(Action::Undo.is_repeatable() && !Action::Overview.is_repeatable());
/// assert!(Action::Overview.is_required() && !Action::ToggleGrid.is_required());
/// assert_eq!(Action::Overview.label_key(), Some("key_bindings.action.overview"));
/// ```
///
/// It writes:
///
/// - the enum, deriving what an action needs (`Debug`, `Clone`, `Copy`,
///   `PartialEq`, `Eq`, `PartialOrd`, `Ord` and `Hash`), with the
///   attributes and docs written above it and above each action. A game
///   that saves its actions writes `#[derive(Serialize, Deserialize)]`
///   above the enum;
/// - `ALL`, the six and then the game's actions in the order written, and
///   `name`, each action's own name (`Undo`), which the keymap file names;
/// - for the six, what `UiAction` says: `ui` is the move itself, the four
///   directions repeat while held, and plain `Escape` cancels
///   (`fixed_keys`);
/// - for the game's: `ui` is `None`, and an action's line may end in its
///   flags. `: repeat` repeats it while held. `: optional` lets the
///   player leave it with no key (and no button): the Key bindings screen
///   lists it under its *Optional* heading and never holds the player for
///   it. `: optional repeat` is both, in that order;
/// - every action without `optional` is required, the six among them;
///   every action is rebindable, in one `Group` (`()`), and its
///   `label_key` is `key_bindings.action.<its name in snake case>`
///   (`key_bindings.action.undo`), which the Key bindings screen's
///   `KeyBindingsScreen::all` reads.
///
/// The game's text files give each label key its words, and its keymap
/// file each action its keys. A set the macro doesn't write (actions that
/// share a key or can't be rebound) writes the impl by hand
/// (`ActionSet`'s own example).
///
/// An attribute above an action goes on its variant alone, and one above
/// the enum on the enum alone, so neither may be a `#[cfg]`: the impl
/// would still name what it took away. A set that changes with a feature
/// puts the `#[cfg]` above the whole `action_set!` call, once for each
/// version, or writes the impl by hand.
#[macro_export]
macro_rules! action_set {
    // An action's flags, read twice. Whether it repeats while held: this
    // reading refuses what is no flag.
    (@repeat) => {
        false
    };
    (@repeat repeat) => {
        true
    };
    (@repeat optional) => {
        false
    };
    (@repeat optional repeat) => {
        true
    };
    (@repeat $($other:ident)+) => {
        ::core::compile_error!(::core::concat!(
            "`",
            ::core::stringify!($($other)+),
            "` is no flag of an action in `action_set!`: write `repeat` (it repeats while held), `optional` (the player may leave it with no key), `optional repeat` (both, in that order), or nothing"
        ))
    };
    // Whether it must keep a key: all but `optional` and `optional
    // repeat`. What is no flag counts as required here, so it is refused
    // once, above.
    (@required optional) => {
        false
    };
    (@required optional repeat) => {
        false
    };
    (@required $($other:ident)*) => {
        true
    };
    // The enum and its impl, from every action: its attributes, its name,
    // what it is to the engine's widgets, whether it repeats and whether
    // it must keep a key.
    (@build [$(#[$meta:meta])*] [$vis:vis] $name:ident [$(
        [$(#[$vmeta:meta])*] $variant:ident, $ui:expr, $repeat:expr, $required:expr;
    )*]) => {
        $(#[$meta])*
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::marker::Copy,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::core::cmp::PartialOrd,
            ::core::cmp::Ord,
            ::core::hash::Hash,
        )]
        $vis enum $name {
            $($(#[$vmeta])* $variant,)*
        }

        impl $crate::assets::keymap::ActionSet for $name {
            /// No two actions share a key.
            type Group = ();

            const ALL: &'static [Self] = &[$(Self::$variant,)*];

            fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => ::core::stringify!($variant),)*
                }
            }

            fn is_repeatable(self) -> bool {
                match self {
                    $(Self::$variant => $repeat,)*
                }
            }

            /// Every action must keep a key, but those written
            /// `optional`: the game can be played without them.
            fn is_required(self) -> bool {
                match self {
                    $(Self::$variant => $required,)*
                }
            }

            fn is_rebindable(self) -> bool {
                true
            }

            fn group(self) {}

            fn ui(self) -> ::core::option::Option<$crate::assets::keymap::UiAction> {
                match self {
                    $(Self::$variant => $ui,)*
                }
            }

            /// Plain `Escape` cancels, as with `UiAction`.
            fn fixed_keys() -> &'static [($crate::assets::keymap::Chord, Self)] {
                const FIXED: &[($crate::assets::keymap::Chord, $name)] =
                    &[($crate::__action_set::ESCAPE, $name::Cancel)];
                FIXED
            }

            fn label_key(self) -> ::core::option::Option<&'static str> {
                match self {
                    $(Self::$variant => {
                        const NAME: &str = ::core::stringify!($variant);
                        const LEN: usize = $crate::__action_set::label_key_len(NAME);
                        const BYTES: [u8; LEN] = $crate::__action_set::label_key_bytes(NAME);
                        const KEY: &str = $crate::__action_set::utf8(&BYTES);
                        ::core::option::Option::Some(KEY)
                    })*
                }
            }
        }
    };
    // What a game writes: the six, then its own.
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident : UiAction + {
            $(
                $(#[$vmeta:meta])*
                $variant:ident $(: $($flag:ident)+)?
            ),* $(,)?
        }
    ) => {
        $crate::action_set! {
            @build [$(#[$meta])*] [$vis] $name [
                [#[doc = "Move up: a menu's focus, a cursor (the engine's `UiAction::Up`). Repeats while held."]]
                Up, ::core::option::Option::Some($crate::assets::keymap::UiAction::Up), true, true;
                [#[doc = "Move down (`UiAction::Down`). Repeats while held."]]
                Down, ::core::option::Option::Some($crate::assets::keymap::UiAction::Down), true, true;
                [#[doc = "Move left (`UiAction::Left`). Repeats while held."]]
                Left, ::core::option::Option::Some($crate::assets::keymap::UiAction::Left), true, true;
                [#[doc = "Move right (`UiAction::Right`). Repeats while held."]]
                Right, ::core::option::Option::Some($crate::assets::keymap::UiAction::Right), true, true;
                [#[doc = "Confirm, choose (`UiAction::Confirm`)."]]
                Confirm, ::core::option::Option::Some($crate::assets::keymap::UiAction::Confirm), false, true;
                [#[doc = "Cancel, go back (`UiAction::Cancel`); plain Escape too, which no player can rebind."]]
                Cancel, ::core::option::Option::Some($crate::assets::keymap::UiAction::Cancel), false, true;
                $(
                    [$(#[$vmeta])*] $variant, ::core::option::Option::None,
                    $crate::action_set!(@repeat $($($flag)+)?),
                    $crate::action_set!(@required $($($flag)+)?);
                )*
            ]
        }
    };
}

/// What [`action_set!`](crate::action_set) expands to names: not part of
/// the API, which semver doesn't cover (ADR-0119).
#[doc(hidden)]
pub mod __action_set {
    use crate::assets::keymap::{Chord, Key};

    /// What starts every label key.
    const PREFIX: &str = "key_bindings.action.";

    /// The key every keymap of a set the macro wrote has on top of its
    /// own, as `UiAction`'s: plain `Escape`, which cancels.
    pub const ESCAPE: Chord = Chord::plain(Key::Escape);

    /// The length of `name`'s label key: the prefix, and the name in snake
    /// case (an `_` before each capital but the first).
    #[must_use]
    pub const fn label_key_len(name: &str) -> usize {
        let bytes = name.as_bytes();
        let mut len = PREFIX.len() + bytes.len();
        let mut i = 1;
        while i < bytes.len() {
            if bytes[i].is_ascii_uppercase() {
                len += 1;
            }
            i += 1;
        }
        len
    }

    /// `name`'s label key, `N` bytes long ([`label_key_len`]):
    /// `key_bindings.action.` and the name in snake case.
    ///
    /// # Panics
    ///
    /// At compile time, if `N` isn't [`label_key_len`] of `name`.
    #[must_use]
    pub const fn label_key_bytes<const N: usize>(name: &str) -> [u8; N] {
        let mut out = [0u8; N];
        let prefix = PREFIX.as_bytes();
        let mut at = 0;
        while at < prefix.len() {
            out[at] = prefix[at];
            at += 1;
        }
        let bytes = name.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let b = bytes[i];
            if b.is_ascii_uppercase() {
                if i > 0 {
                    out[at] = b'_';
                    at += 1;
                }
                out[at] = b.to_ascii_lowercase();
            } else {
                out[at] = b;
            }
            at += 1;
            i += 1;
        }
        assert!(at == N, "a label key's length");
        out
    }

    /// `bytes` as text: a label key, made from an identifier.
    ///
    /// # Panics
    ///
    /// At compile time, if they aren't UTF-8, which no identifier makes.
    #[must_use]
    pub const fn utf8(bytes: &'static [u8]) -> &'static str {
        match core::str::from_utf8(bytes) {
            Ok(text) => text,
            Err(_) => panic!("a label key is UTF-8"),
        }
    }
}

#[cfg(test)]
mod tests {
    use core::hint::black_box;

    use super::__action_set::{label_key_bytes, label_key_len, utf8};

    /// `name`'s label key, made at run time as the macro makes it at
    /// compile time.
    fn label_key<const N: usize>(name: &str) -> [u8; N] {
        assert_eq!(label_key_len(black_box(name)), N, "{name}");
        label_key_bytes::<N>(black_box(name))
    }

    #[test]
    fn a_label_key_is_the_name_in_snake_case_after_the_prefix() {
        assert_eq!(&label_key::<24>("Undo"), b"key_bindings.action.undo");
        assert_eq!(
            &label_key::<29>("NextUnit"),
            b"key_bindings.action.next_unit"
        );
        assert_eq!(&label_key::<21>("X"), b"key_bindings.action.x");
        assert_eq!(&label_key::<23>("Up2"), b"key_bindings.action.up2");
        assert_eq!(
            utf8(b"key_bindings.action.undo"),
            "key_bindings.action.undo"
        );
    }

    #[test]
    #[should_panic(expected = "a label key's length")]
    fn a_label_key_of_the_wrong_length_is_refused() {
        let _ = label_key_bytes::<30>(black_box("Undo"));
    }

    #[test]
    #[should_panic(expected = "a label key is UTF-8")]
    fn bytes_that_are_not_utf8_are_refused() {
        let _ = utf8(black_box(&[0xff]));
    }
}
