//! Whether a frame is drawn or shown again, without a window: a frame that
//! changed is painted straight into the window, the first one equal to it
//! into a texture that is kept and shown, and each further equal one is that
//! texture alone (ADR-0326). A moving game so pays nothing, and a still
//! one a single quad a frame.

/// What to do with a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    /// Paint it straight into the window.
    Direct,
    /// Paint it into the kept texture, and show that.
    Keep,
    /// Show the kept texture: it holds this frame.
    Shown,
}

/// The frame drawn last, by what else than its buffer its pixels hang on
/// (`K`: the window's side of it), and whether the texture holds it.
#[derive(Debug)]
pub(crate) struct Repeats<K> {
    last: Option<K>,
    kept: bool,
}

impl<K> Default for Repeats<K> {
    fn default() -> Self {
        Self {
            last: None,
            kept: false,
        }
    }
}

impl<K: PartialEq> Repeats<K> {
    /// The step of a frame drawn on `on`, whose buffer is the last one's
    /// if `same`.
    pub(crate) fn next(&mut self, same: bool, on: K) -> Step {
        let same = same && self.last.as_ref() == Some(&on);
        self.last = Some(on);
        let step = match (same, self.kept) {
            (false, _) => Step::Direct,
            (true, false) => Step::Keep,
            (true, true) => Step::Shown,
        };
        self.kept = same;
        step
    }

    /// Whether the last frame was shown from the texture.
    #[cfg(any(test, feature = "capture"))]
    pub(crate) fn is_kept(&self) -> bool {
        self.kept
    }

    /// The last frame was painted straight into the window, whatever its
    /// step said: the texture doesn't hold it.
    pub(crate) fn not_kept(&mut self) {
        self.kept = false;
    }

    /// The next frame is a change, whatever it shows: a texture it draws
    /// was made again, or the last one lacked a picture.
    pub(crate) fn forget(&mut self) {
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn the_first_repeat_is_kept_and_the_further_ones_shown() {
        let mut repeats = Repeats::default();
        let steps = [false, true, true, true, false].map(|same| repeats.next(same, ()));
        let (direct, shown) = (Step::Direct, Step::Shown);
        assert_eq!(steps, [direct, Step::Keep, shown, shown, direct]);
    }

    #[test]
    fn a_frame_that_changes_each_time_is_never_kept() {
        let mut repeats = Repeats::default();
        assert!((0..100).all(|_| repeats.next(false, ()) == Step::Direct));
        assert!(!repeats.is_kept());
    }

    #[test]
    fn a_first_frame_another_window_or_a_forgotten_frame_is_a_change() {
        let mut repeats = Repeats::default();
        assert_eq!(repeats.next(true, 1), Step::Direct, "nothing before it");
        assert_eq!(repeats.next(true, 1), Step::Keep);
        assert_eq!(repeats.next(true, 1), Step::Shown);
        assert_eq!(repeats.next(true, 2), Step::Direct, "another window");
        assert_eq!(repeats.next(true, 2), Step::Keep);
        repeats.forget();
        assert_eq!(repeats.next(true, 2), Step::Direct, "forgotten");
        assert_eq!(repeats.next(true, 2), Step::Keep);
    }

    /// Where no texture can be shown, each repeat is painted, and none
    /// says it was shown from one.
    #[test]
    fn a_repeat_painted_straight_is_not_kept() {
        let mut repeats = Repeats::default();
        repeats.next(false, ());
        for _ in 0..3 {
            assert_eq!(repeats.next(true, ()), Step::Keep);
            assert!(repeats.is_kept());
            repeats.not_kept();
            assert!(!repeats.is_kept());
        }
    }

    proptest! {
        /// Over any frames (a buffer, a window, and whether a texture was
        /// made again before it, which changes what a buffer looks like),
        /// the window shows what painting each would.
        #[test]
        fn what_is_shown_is_what_painting_each_frame_would_show(
            frames in prop::collection::vec((0..2_u8, 0..2_u8, prop::bool::weighted(0.1)), 0..60),
        ) {
            let mut repeats = Repeats::default();
            let (mut last, mut textures, mut texture) = (None, 0, None);
            for (buffer, window, remade) in frames {
                if remade {
                    textures += 1;
                    repeats.forget();
                }
                let painted = Some((buffer, window, textures));
                let same = last.replace(buffer) == Some(buffer);
                let shown = match repeats.next(same, window) {
                    Step::Direct => painted,
                    Step::Keep => {
                        texture = painted;
                        texture
                    }
                    Step::Shown => texture,
                };
                prop_assert_eq!(shown, painted);
            }
        }
    }
}
