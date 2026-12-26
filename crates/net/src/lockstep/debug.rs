//! Lockstep's channel of the debug view (ADR-0085 §10), behind the
//! `debug` feature: [`NET`], what a match's network is doing, as a few
//! lines of text in the frame's bottom-left corner. A game's screen that
//! plays a [`LockstepSession`](super::LockstepSession) offers it by
//! calling [`net_gizmos`] from its
//! [`debug_draw`](shuyi_ui::screen::Screen::debug_draw), with the
//! [`NetRates`] it samples each frame with its clock (this crate keeps
//! none):
//!
//! ```ignore
//! fn update(&mut self, ctx: &mut Ctx<MyGame>, input: &FrameInput<MyAction>) -> Transition<MyGame> {
//!     self.rates.sample(ctx.clock_ms(), &self.link.stats());
//!     // …
//! }
//!
//! fn debug_draw(&self, ctx: &Ctx<MyGame>, out: &mut Gizmos) {
//!     let (_, cell_h) = ctx.console.cell_px();
//!     net_gizmos(self.session.exchange(), &self.link.stats(), &self.rates, cell_h, out);
//! }
//! ```

use serde::Serialize;
use serde::de::DeserializeOwned;
use shuyi_ui::debug::gizmo::{Channel, Gizmo, GizmoRole, Gizmos};

use super::{Exchange, Stop};
use crate::stats::{NetRates, NetStats};
use crate::transport::Channel as Way;

/// Lockstep's channel: the turn, the peers, whether their hashes agree,
/// what the transport carried, and each peer's round trip, loss and bytes
/// a second.
pub const NET: Channel = Channel::new("net", "Network");

/// The [`NET`] channel's lines for `exchange` over a transport that has
/// carried `stats` (its [`stats`](crate::Transport::stats)), at the
/// `rates` the screen sampled, first to last:
///
/// - a banner while it is stopped: `DESYNC at turn 7`, `REFUSED peer 1`,
///   `BROKEN BY peer 1` or `UNHASHABLE STATE`;
/// - `turn 12, seat 0`: the commands played, and this end's seat;
/// - `peers 1 of 1`: the other seats with a peer, of all of them;
/// - `hashes agree` until a desync, then `hashes differ at 7`;
/// - `out 1204 bytes, 31 msgs` and `in 1178 bytes, 30 msgs`;
/// - `lost 0, twice 0`: messages the network lost and sent twice;
/// - then three lines for each peer whose hello passed, by id:
///   - `peer 1 round trip 3 steps, lost 2`: its last round trip in the
///     transport's unit ([`RoundTrip`](crate::RoundTrip)), `none` before
///     one, and the messages to it lost;
///   - `peer 1 reliable out 120, in 80 bytes a second`;
///   - `peer 1 unreliable out 0, in 0 bytes a second`.
///
/// ```
/// use shuyi_core::{ContentHash, Made, StateHash};
/// use shuyi_net::lockstep::debug::net_lines;
/// use shuyi_net::lockstep::{Exchange, Setup};
/// use shuyi_net::{Channel, NetRates, NetStats, PeerId};
///
/// let exchange: Exchange<u8> = Exchange::new(Setup::new(Made::new("demo", ContentHash(0)), 1), StateHash(0));
/// let mut stats = NetStats::new();
/// stats.record_sent(PeerId(1), Channel::Reliable, 40);
/// assert_eq!(
///     net_lines(&exchange, &stats, &NetRates::new()),
///     ["turn 0, seat 0", "peers 0 of 1", "hashes agree", "out 40 bytes, 1 msgs", "in 0 bytes, 0 msgs", "lost 0, twice 0"]
/// );
/// ```
pub fn net_lines<C>(exchange: &Exchange<C>, stats: &NetStats, rates: &NetRates) -> Vec<String>
where
    C: Serialize + DeserializeOwned + Clone,
{
    let mut lines = Vec::new();
    let mut agree = String::from("hashes agree");
    match exchange.stop() {
        None => {}
        Some(Stop::Desync(desync)) => {
            lines.push(format!("DESYNC at turn {}", desync.turn));
            agree = format!("hashes differ at {}", desync.turn);
        }
        Some(Stop::Refused { peer, .. }) => lines.push(format!("REFUSED {peer}")),
        Some(Stop::Broken { peer, .. }) => lines.push(format!("BROKEN BY {peer}")),
        Some(Stop::Unhashable(_)) => lines.push("UNHASHABLE STATE".to_owned()),
    }
    let setup = exchange.setup();
    lines.push(format!("turn {}, {}", exchange.turn(), setup.seat()));
    let others = setup.seats().saturating_sub(1);
    lines.push(format!("peers {} of {others}", exchange.peers().len()));
    lines.push(agree);
    lines.push(format!(
        "out {} bytes, {} msgs",
        stats.bytes_out(),
        stats.messages_out()
    ));
    lines.push(format!(
        "in {} bytes, {} msgs",
        stats.bytes_in(),
        stats.messages_in()
    ));
    lines.push(format!(
        "lost {}, twice {}",
        stats.dropped(),
        stats.duplicated()
    ));
    for (peer, _) in exchange.peers() {
        let counted = stats.peer(peer).copied().unwrap_or_default();
        let round_trip = counted
            .round_trip()
            .map_or_else(|| "none".to_owned(), |trip| trip.to_string());
        lines.push(format!(
            "{peer} round trip {round_trip}, lost {}",
            counted.total().dropped()
        ));
        for (way, name) in [(Way::Reliable, "reliable"), (Way::Unreliable, "unreliable")] {
            let rate = rates.rate(peer, way);
            lines.push(format!(
                "{peer} {name} out {}, in {} bytes a second",
                rate.bytes_out(),
                rate.bytes_in()
            ));
        }
    }
    lines
}

/// Hands in the [`NET`] channel's gizmos: [`net_lines`], each a
/// [`GizmoRole::Note`] label on a row of its own, `cell_h` pixels tall (the
/// console's cell height), the last on the frame's bottom row of cells
/// ([`Gizmos::frame`]). Nothing is built while the channel is off.
///
/// ```
/// use shuyi_core::{ContentHash, Made, StateHash};
/// use shuyi_net::{NetRates, NetStats};
/// use shuyi_net::lockstep::debug::{NET, net_gizmos};
/// use shuyi_net::lockstep::{Exchange, Setup};
/// use shuyi_ui::debug::gizmo::{Gizmo, Gizmos};
/// use shuyi_ui::frame::Rect;
///
/// let exchange: Exchange<u8> = Exchange::new(Setup::new(Made::new("demo", ContentHash(0)), 1), StateHash(0));
/// let mut out = Gizmos::with_on(["net"]).within(Rect::new(0, 0, 320, 240));
/// let (stats, rates) = (NetStats::new(), NetRates::new());
/// net_gizmos(&exchange, &stats, &rates, 8, &mut out);
/// assert_eq!(out.len(), 6);
/// let Gizmo::Label { at, text } = &out.drawn()[5].gizmo else { panic!("a label") };
/// assert_eq!((*at, text.as_str()), ((0, 232), "lost 0, twice 0"));
///
/// let mut off = Gizmos::new();
/// net_gizmos(&exchange, &stats, &rates, 8, &mut off);
/// assert!(off.is_empty());
/// assert_eq!(off.offered(), [NET]);
/// ```
pub fn net_gizmos<C>(
    exchange: &Exchange<C>,
    stats: &NetStats,
    rates: &NetRates,
    cell_h: i32,
    out: &mut Gizmos,
) where
    C: Serialize + DeserializeOwned + Clone,
{
    if !out.channel_on(NET) {
        return;
    }
    let lines = net_lines(exchange, stats, rates);
    let frame = out.frame();
    let rows = i32::try_from(lines.len()).unwrap_or(i32::MAX);
    let mut y = frame
        .y
        .saturating_add(frame.h)
        .saturating_sub(cell_h.saturating_mul(rows));
    for text in lines {
        let at = (frame.x, y);
        out.push(NET, GizmoRole::Note, Gizmo::Label { at, text });
        y = y.saturating_add(cell_h);
    }
}

#[cfg(test)]
mod tests {
    use shuyi_core::{ContentHash, HashError, Made, StateHash};
    use shuyi_ui::debug::gizmo::Drawn;
    use shuyi_ui::frame::Rect;

    use super::*;
    use crate::PeerId;
    use crate::lockstep::{Broken, Desync, Parted, Refusal, Seat, Setup};

    fn exchange() -> Exchange<u8> {
        let setup = Setup::new(Made::new("demo", ContentHash(0)), 1)
            .with_seats(3)
            .with_seat(Seat(2));
        Exchange::new(setup, StateHash(0))
    }

    fn stats() -> NetStats {
        let mut stats = NetStats::new();
        stats.record_sent(PeerId(1), Way::Reliable, 40);
        stats.record_sent(PeerId(1), Way::Unreliable, 2);
        stats.record_received(PeerId(1), Way::Reliable, 7);
        stats.record_dropped(PeerId(1), Way::Unreliable);
        stats.record_duplicated(PeerId(1), Way::Unreliable);
        stats.record_duplicated(PeerId(1), Way::Unreliable);
        stats
    }

    #[test]
    fn the_lines_say_the_turn_the_peers_the_hashes_and_the_traffic() {
        assert_eq!(
            net_lines(&exchange(), &stats(), &NetRates::new()),
            [
                "turn 0, seat 2",
                "peers 0 of 2",
                "hashes agree",
                "out 42 bytes, 2 msgs",
                "in 7 bytes, 1 msgs",
                "lost 1, twice 2",
            ]
        );
    }

    #[test]
    fn a_stopped_exchange_gets_a_banner_and_a_desync_says_where() {
        let desync = Stop::Desync(Desync {
            turn: 7,
            command: None,
            peer: PeerId(1),
            parted: Parted::Told,
        });
        let refused = Stop::Refused {
            peer: PeerId(1),
            why: Refusal::Seat(Seat(2)),
        };
        let broken = Stop::Broken {
            peer: PeerId(4),
            why: Broken::OutOfRange { turn: 0 },
        };
        let unhashable = Stop::Unhashable(HashError("no".to_owned()));
        let cases = [
            (desync, "DESYNC at turn 7", "hashes differ at 7"),
            (refused, "REFUSED peer 1", "hashes agree"),
            (broken, "BROKEN BY peer 4", "hashes agree"),
            (unhashable, "UNHASHABLE STATE", "hashes agree"),
        ];
        for (stop, banner, hashes) in cases {
            let mut stopped = exchange();
            stopped.halt(stop);
            let lines = net_lines(&stopped, &NetStats::new(), &NetRates::new());
            assert_eq!(
                (lines.len(), lines[0].as_str(), lines[3].as_str()),
                (7, banner, hashes)
            );
        }
    }

    #[test]
    fn the_gizmos_are_notes_in_the_bottom_left_rows_and_none_while_off() {
        let mut out = Gizmos::with_on(["net"]).within(Rect::new(16, 8, 320, 240));
        net_gizmos(&exchange(), &stats(), &NetRates::new(), 10, &mut out);
        let at: Vec<(i32, i32)> = out
            .drawn()
            .iter()
            .map(|drawn: &Drawn| match &drawn.gizmo {
                Gizmo::Label { at, .. } => *at,
                other => panic!("not a label: {other:?}"),
            })
            .collect();
        assert_eq!(
            at,
            [
                (16, 188),
                (16, 198),
                (16, 208),
                (16, 218),
                (16, 228),
                (16, 238)
            ]
        );
        assert!(
            out.drawn()
                .iter()
                .all(|d| d.role == GizmoRole::Note && d.channel == NET)
        );

        let mut off = Gizmos::new();
        net_gizmos(&exchange(), &stats(), &NetRates::new(), 10, &mut off);
        assert!(off.is_empty());
        assert_eq!(off.offered(), [NET]);
        assert_eq!((NET.id(), NET.label()), ("net", "Network"));
    }
}
