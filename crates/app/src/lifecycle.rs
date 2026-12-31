//! Whether the page is shown, on the web: [`SystemEvent::Suspend`] when its
//! tab is hidden or it is left, and [`SystemEvent::Resume`] when it is
//! shown again, from the codes `crates/cli/web/lifecycle.js` queues. The
//! plugin runs a frame inside the browser's event, so the game's hook has
//! saved when the event returns: a hidden tab runs no other frame, and may
//! never come back. No other platform sends codes.

#[cfg(target_arch = "wasm32")]
mod web;

use shuyi_platform::SystemEvent;

/// The page was hidden or left (`lifecycle.js`'s `SUSPEND`).
const SUSPEND: u32 = 1;
/// The page is shown again (`lifecycle.js`'s `RESUME`).
const RESUME: u32 = 2;

/// What the page queued since the last call, in order, into `out`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn events(out: &mut Vec<SystemEvent>) {
    out.extend(read(web::poll));
}

/// The events of the codes `next` gives, up to its first 0 (none left). A
/// code this build doesn't know is dropped.
#[cfg(any(target_arch = "wasm32", test))]
fn read(next: impl FnMut() -> u32) -> impl Iterator<Item = SystemEvent> {
    core::iter::repeat_with(next)
        .take_while(|&code| code != 0)
        .filter_map(|code| match code {
            SUSPEND => Some(SystemEvent::Suspend),
            RESUME => Some(SystemEvent::Resume),
            _ => None,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the codes queued in the page give, and how many stay queued.
    fn heard(codes: &[u32]) -> (Vec<SystemEvent>, usize) {
        let mut queue = codes.iter().copied();
        let events = read(|| queue.next().unwrap_or(0)).collect();
        (events, queue.len())
    }

    #[test]
    fn the_codes_give_suspend_and_resume_in_the_order_queued() {
        use SystemEvent::{Resume, Suspend};
        assert_eq!(heard(&[SUSPEND]), (vec![Suspend], 0));
        assert_eq!(heard(&[RESUME]), (vec![Resume], 0));
        // Hidden and shown while the game loaded: both wait.
        assert_eq!(
            heard(&[SUSPEND, RESUME, SUSPEND]),
            (vec![Suspend, Resume, Suspend], 0)
        );
    }

    #[test]
    fn no_code_and_unknown_codes_give_nothing() {
        assert_eq!(heard(&[]), (vec![], 0));
        assert_eq!(heard(&[3, u32::MAX]), (vec![], 0));
        assert_eq!(heard(&[3, RESUME]), (vec![SystemEvent::Resume], 0));
        // A 0 ends the read.
        assert_eq!(heard(&[0, SUSPEND]), (vec![], 1));
    }
}
