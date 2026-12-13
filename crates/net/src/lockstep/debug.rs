//! Lockstep's channel of the debug view (ADR-0085 §10), behind the
//! `debug` feature: [`NET`], what a match's network is doing, as a few
//! lines of text in the frame's bottom-left corner. A game's screen that
//! plays a [`LockstepSession`](super::LockstepSession) offers it by
//! calling [`net_gizmos`] from its
//! [`debug_draw`](shuyi_ui::screen::Screen::debug_draw):
//!
//! ```ignore
//! fn debug_draw(&self, ctx: &Ctx<MyGame>, out: &mut Gizmos) {
//!     let (_, cell_h) = ctx.console.cell_px();
//!     net_gizmos(self.session.exchange(), self.link.stats(), cell_h, out);
//! }
//! ```

use serde::Serialize;
use serde::de::DeserializeOwned;
use shuyi_ui::debug::gizmo::{Channel, Gizmo, GizmoRole, Gizmos};

use super::{Exchange, Stop};
use crate::transport::NetStats;

/// Lockstep's channel: the turn, the peers, whether their hashes agree,
/// and what the transport carried.
pub const NET: Channel = Channel::new("net", "Network");

/// The [`NET`] channel's lines for `exchange` over a transport that has
/// carried `stats` (its [`stats`](crate::Transport::stats)), first to
/// last:
///
/// - a banner while it is stopped: `DESYNC at turn 7`, `REFUSED peer 1`,
///   `BROKEN BY peer 1` or `UNHASHABLE STATE`;
/// - `turn 12, seat 0`: the commands played, and this end's seat;
/// - `peers 1 of 1`: the other seats with a peer, of all of them;
/// - `hashes agree` until a desync, then `hashes differ at 7`;
/// - `out 1204 bytes, 31 msgs` and `in 1178 bytes, 30 msgs`;
/// - `lost 0, twice 0`: messages the network lost and sent twice.
///
/// ```
/// use shuyi_core::{ContentHash, Made, StateHash};
/// use shuyi_net::NetStats;
/// use shuyi_net::lockstep::debug::net_lines;
/// use shuyi_net::lockstep::{Exchange, Setup};
///
/// let exchange: Exchange<u8> = Exchange::new(Setup::new(Made::new("demo", ContentHash(0)), 1), StateHash(0));
/// let mut stats = NetStats::new();
/// stats.record_sent(40);
/// assert_eq!(
///     net_lines(&exchange, stats),
///     ["turn 0, seat 0", "peers 0 of 1", "hashes agree", "out 40 bytes, 1 msgs", "in 0 bytes, 0 msgs", "lost 0, twice 0"]
/// );
/// ```
pub fn net_lines<C>(exchange: &Exchange<C>, stats: NetStats) -> Vec<String>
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
    lines
}

/// Hands in the [`NET`] channel's gizmos: [`net_lines`], each a
/// [`GizmoRole::Note`] label on a row of its own, `cell_h` pixels tall (the
/// console's cell height), the last on the frame's bottom row of cells
/// ([`Gizmos::frame`]). Nothing is built while the channel is off.
///
/// ```
/// use shuyi_core::{ContentHash, Made, StateHash};
/// use shuyi_net::NetStats;
/// use shuyi_net::lockstep::debug::{NET, net_gizmos};
/// use shuyi_net::lockstep::{Exchange, Setup};
/// use shuyi_ui::debug::gizmo::{Gizmo, Gizmos};
/// use shuyi_ui::frame::Rect;
///
/// let exchange: Exchange<u8> = Exchange::new(Setup::new(Made::new("demo", ContentHash(0)), 1), StateHash(0));
/// let mut out = Gizmos::with_on(["net"]).within(Rect::new(0, 0, 320, 240));
/// net_gizmos(&exchange, NetStats::new(), 8, &mut out);
/// assert_eq!(out.len(), 6);
/// let Gizmo::Label { at, text } = &out.drawn()[5].gizmo else { panic!("a label") };
/// assert_eq!((*at, text.as_str()), ((0, 232), "lost 0, twice 0"));
///
/// let mut off = Gizmos::new();
/// net_gizmos(&exchange, NetStats::new(), 8, &mut off);
/// assert!(off.is_empty());
/// assert_eq!(off.offered(), [NET]);
/// ```
pub fn net_gizmos<C>(exchange: &Exchange<C>, stats: NetStats, cell_h: i32, out: &mut Gizmos)
where
    C: Serialize + DeserializeOwned + Clone,
{
    if !out.channel_on(NET) {
        return;
    }
    let lines = net_lines(exchange, stats);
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
