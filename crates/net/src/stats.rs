//! What a transport has carried: [`NetStats`], in all, by peer and by
//! channel, with each peer's [`RoundTrip`]; and [`NetRates`], its bytes a
//! second over the time a caller hands in.

use core::fmt;
use std::collections::BTreeMap;

use crate::transport::{Channel, PeerId};

/// Messages and bytes each way, and what the network did to them: a
/// transport's totals ([`NetStats::total`]) or one peer's on one channel
/// ([`PeerStats::channel`]).
///
/// ```
/// use shuyi_net::{Channel, Counts, NetStats, PeerId};
///
/// let mut stats = NetStats::new();
/// stats.record_sent(PeerId(1), Channel::Reliable, 12);
/// let counts: Counts = stats.total();
/// assert_eq!((counts.bytes_out(), counts.messages_out()), (12, 1));
/// assert_eq!(counts, Counts::new().plus(counts));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Counts {
    bytes_out: u64,
    bytes_in: u64,
    messages_out: u64,
    messages_in: u64,
    dropped: u64,
    duplicated: u64,
}

impl Counts {
    /// Nothing counted.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            bytes_out: 0,
            bytes_in: 0,
            messages_out: 0,
            messages_in: 0,
            dropped: 0,
            duplicated: 0,
        }
    }

    /// The bytes of the messages sent.
    pub const fn bytes_out(&self) -> u64 {
        self.bytes_out
    }

    /// The bytes of the messages received.
    pub const fn bytes_in(&self) -> u64 {
        self.bytes_in
    }

    /// How many messages were sent.
    pub const fn messages_out(&self) -> u64 {
        self.messages_out
    }

    /// How many messages were received, each copy of a duplicate counted.
    pub const fn messages_in(&self) -> u64 {
        self.messages_in
    }

    /// How many messages sent the network lost (the in-memory network's
    /// loss fault).
    pub const fn dropped(&self) -> u64 {
        self.dropped
    }

    /// How many messages sent the network delivered twice (the in-memory
    /// network's duplicate fault).
    pub const fn duplicated(&self) -> u64 {
        self.duplicated
    }

    /// These counts and `other`'s added, each count on its own.
    #[must_use]
    pub const fn plus(self, other: Self) -> Self {
        Self {
            bytes_out: self.bytes_out.saturating_add(other.bytes_out),
            bytes_in: self.bytes_in.saturating_add(other.bytes_in),
            messages_out: self.messages_out.saturating_add(other.messages_out),
            messages_in: self.messages_in.saturating_add(other.messages_in),
            dropped: self.dropped.saturating_add(other.dropped),
            duplicated: self.duplicated.saturating_add(other.duplicated),
        }
    }

    fn sent(&mut self, bytes: usize) {
        self.messages_out += 1;
        self.bytes_out += widen(bytes);
    }

    fn received(&mut self, bytes: usize) {
        self.messages_in += 1;
        self.bytes_in += widen(bytes);
    }
}

/// A round trip to a peer, in the unit its transport measures it in: the
/// in-memory network has no clock and counts its steps; a backend over a
/// socket times a WebSocket ping with its clock.
///
/// ```
/// use shuyi_net::RoundTrip;
///
/// assert_eq!(RoundTrip::Steps(3).to_string(), "3 steps");
/// assert_eq!(RoundTrip::Millis(42).to_string(), "42 ms");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RoundTrip {
    /// [`MemoryNetwork`](crate::MemoryNetwork) steps: the last delay of a
    /// delivery to the peer and the last of one from it, added.
    Steps(u64),
    /// Milliseconds from a ping to its pong.
    Millis(u64),
}

impl fmt::Display for RoundTrip {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Steps(steps) => write!(f, "{steps} steps"),
            Self::Millis(millis) => write!(f, "{millis} ms"),
        }
    }
}

/// What a transport carried to and from one peer: its counts on each
/// channel, and its last round trip, when the transport measured one.
///
/// ```
/// use shuyi_net::{Channel, NetStats, PeerId, RoundTrip};
///
/// let mut stats = NetStats::new();
/// stats.record_sent(PeerId(2), Channel::Unreliable, 8);
/// stats.record_dropped(PeerId(2), Channel::Unreliable);
/// stats.record_round_trip(PeerId(2), RoundTrip::Steps(4));
/// let peer = stats.peer(PeerId(2)).expect("counted");
/// assert_eq!(peer.channel(Channel::Unreliable).dropped(), 1);
/// assert_eq!(peer.channel(Channel::Reliable).messages_out(), 0);
/// assert_eq!(peer.round_trip(), Some(RoundTrip::Steps(4)));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct PeerStats {
    reliable: Counts,
    unreliable: Counts,
    round_trip: Option<RoundTrip>,
}

impl PeerStats {
    /// Nothing carried, and no round trip.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            reliable: Counts::new(),
            unreliable: Counts::new(),
            round_trip: None,
        }
    }

    /// The counts on `channel`.
    pub const fn channel(&self, channel: Channel) -> Counts {
        match channel {
            Channel::Reliable => self.reliable,
            Channel::Unreliable => self.unreliable,
        }
    }

    /// Both channels' counts added.
    pub const fn total(&self) -> Counts {
        self.reliable.plus(self.unreliable)
    }

    /// The last round trip measured, if any.
    pub const fn round_trip(&self) -> Option<RoundTrip> {
        self.round_trip
    }

    fn channel_mut(&mut self, channel: Channel) -> &mut Counts {
        match channel {
            Channel::Reliable => &mut self.reliable,
            Channel::Unreliable => &mut self.unreliable,
        }
    }
}

/// What a transport has carried, counted from its start: in all, and by
/// peer and channel ([`peer`](Self::peer)), with each peer's last round
/// trip.
///
/// A backend counts with the `record_*` methods; a game or a tool reads
/// the getters. The totals are the sum of every peer's, a peer gone
/// included.
///
/// ```
/// use shuyi_net::{Channel, NetStats, PeerId};
///
/// let mut stats = NetStats::new();
/// stats.record_sent(PeerId(1), Channel::Reliable, 12);
/// stats.record_received(PeerId(2), Channel::Unreliable, 36);
/// assert_eq!((stats.bytes_out(), stats.messages_out()), (12, 1));
/// assert_eq!((stats.bytes_in(), stats.messages_in()), (36, 1));
/// assert_eq!(stats.dropped(), 0);
/// let two = stats.peer(PeerId(2)).expect("counted");
/// assert_eq!(two.channel(Channel::Unreliable).bytes_in(), 36);
/// assert_eq!(stats.peers().map(|(peer, _)| peer).collect::<Vec<_>>(), [PeerId(1), PeerId(2)]);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct NetStats {
    total: Counts,
    peers: BTreeMap<PeerId, PeerStats>,
}

impl NetStats {
    /// Nothing carried yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            total: Counts::new(),
            peers: BTreeMap::new(),
        }
    }

    /// Every peer's counts on both channels, added.
    pub const fn total(&self) -> Counts {
        self.total
    }

    /// The bytes of the messages sent.
    pub const fn bytes_out(&self) -> u64 {
        self.total.bytes_out
    }

    /// The bytes of the messages received.
    pub const fn bytes_in(&self) -> u64 {
        self.total.bytes_in
    }

    /// How many messages were sent.
    pub const fn messages_out(&self) -> u64 {
        self.total.messages_out
    }

    /// How many messages were received, each copy of a duplicate counted.
    pub const fn messages_in(&self) -> u64 {
        self.total.messages_in
    }

    /// How many messages sent the network lost (the in-memory network's
    /// loss fault).
    pub const fn dropped(&self) -> u64 {
        self.total.dropped
    }

    /// How many messages sent the network delivered twice (the in-memory
    /// network's duplicate fault).
    pub const fn duplicated(&self) -> u64 {
        self.total.duplicated
    }

    /// What was carried to and from `peer`, if anything was or a round
    /// trip was measured.
    pub fn peer(&self, peer: PeerId) -> Option<&PeerStats> {
        self.peers.get(&peer)
    }

    /// Each peer counted, by id.
    pub fn peers(&self) -> impl Iterator<Item = (PeerId, &PeerStats)> {
        self.peers.iter().map(|(peer, stats)| (*peer, stats))
    }

    /// Counts one message of `bytes` bytes sent to `peer` on `channel`.
    pub fn record_sent(&mut self, peer: PeerId, channel: Channel, bytes: usize) {
        self.total.sent(bytes);
        self.on(peer, channel).sent(bytes);
    }

    /// Counts one message of `bytes` bytes received from `peer` on
    /// `channel`.
    pub fn record_received(&mut self, peer: PeerId, channel: Channel, bytes: usize) {
        self.total.received(bytes);
        self.on(peer, channel).received(bytes);
    }

    /// Counts one message sent to `peer` on `channel` and lost.
    pub fn record_dropped(&mut self, peer: PeerId, channel: Channel) {
        self.total.dropped += 1;
        self.on(peer, channel).dropped += 1;
    }

    /// Counts one message sent to `peer` on `channel` and delivered twice.
    pub fn record_duplicated(&mut self, peer: PeerId, channel: Channel) {
        self.total.duplicated += 1;
        self.on(peer, channel).duplicated += 1;
    }

    /// Drops `peer`'s own counts and round trip, for a peer gone for good:
    /// what it carried stays in the totals. A transport whose peers come
    /// and go keeps only its live ones this way.
    pub fn forget(&mut self, peer: PeerId) {
        self.peers.remove(&peer);
    }

    /// Keeps `round_trip` as `peer`'s last.
    pub fn record_round_trip(&mut self, peer: PeerId, round_trip: RoundTrip) {
        self.peers.entry(peer).or_default().round_trip = Some(round_trip);
    }

    fn on(&mut self, peer: PeerId, channel: Channel) -> &mut Counts {
        self.peers.entry(peer).or_default().channel_mut(channel)
    }
}

/// A length as a count: `usize` is at most 64 bits on every target.
fn widen(len: usize) -> u64 {
    u64::try_from(len).unwrap_or(u64::MAX)
}

/// Bytes a second each way, by peer and channel, over a transport's
/// [`NetStats`] sampled with the time its caller knows: this crate keeps
/// no clock. A screen samples it each frame with its clock in
/// milliseconds (`ctx.clock_ms()`); each time a second or more has passed
/// since the window began, the rates become that window's, and a new
/// window begins.
///
/// ```
/// use shuyi_net::{Channel, NetRates, NetStats, PeerId};
///
/// let mut stats = NetStats::new();
/// let mut rates = NetRates::new();
/// rates.sample(0, &stats);
/// stats.record_sent(PeerId(1), Channel::Reliable, 300);
/// rates.sample(500, &stats); // half a second: the window goes on
/// assert_eq!(rates.rate(PeerId(1), Channel::Reliable).bytes_out(), 0);
/// stats.record_received(PeerId(1), Channel::Reliable, 100);
/// rates.sample(2_000, &stats);
/// let rate = rates.rate(PeerId(1), Channel::Reliable);
/// assert_eq!((rate.bytes_out(), rate.bytes_in()), (150, 50));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct NetRates {
    /// When the window began, in the caller's milliseconds, and the stats
    /// then.
    start: Option<(u64, NetStats)>,
    /// The last sample's time, to find a clock that went back.
    last_ms: u64,
    /// The last whole window's rates.
    rates: BTreeMap<(PeerId, Channel), Rate>,
}

/// One peer's bytes a second on one channel, each way: a [`NetRates`]
/// reading.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Rate {
    bytes_out: u64,
    bytes_in: u64,
}

impl Rate {
    /// Bytes sent a second.
    pub const fn bytes_out(&self) -> u64 {
        self.bytes_out
    }

    /// Bytes received a second.
    pub const fn bytes_in(&self) -> u64 {
        self.bytes_in
    }
}

impl NetRates {
    /// The shortest window, in milliseconds: a second.
    pub const WINDOW_MS: u64 = 1_000;

    /// No sample yet: every rate reads 0.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            start: None,
            last_ms: 0,
            rates: BTreeMap::new(),
        }
    }

    /// Hands in `stats` at `now_ms`, milliseconds on the caller's clock.
    /// The first sample, and one whose clock is behind the last sample's,
    /// begins a window and keeps the rates.
    pub fn sample(&mut self, now_ms: u64, stats: &NetStats) {
        let went_back = now_ms < self.last_ms;
        self.last_ms = now_ms;
        let Some((began, before)) = &self.start else {
            self.start = Some((now_ms, stats.clone()));
            return;
        };
        if went_back {
            self.start = Some((now_ms, stats.clone()));
            return;
        }
        let elapsed = now_ms - began;
        if elapsed < Self::WINDOW_MS {
            return;
        }
        let per_second = |now: u64, then: u64| {
            let bytes = u128::from(now.saturating_sub(then)) * u128::from(Self::WINDOW_MS);
            u64::try_from(bytes / u128::from(elapsed)).unwrap_or(u64::MAX)
        };
        let mut rates = BTreeMap::new();
        for (peer, now) in stats.peers() {
            let then = before.peer(peer).copied().unwrap_or_default();
            for channel in [Channel::Reliable, Channel::Unreliable] {
                let (now, then) = (now.channel(channel), then.channel(channel));
                let rate = Rate {
                    bytes_out: per_second(now.bytes_out, then.bytes_out),
                    bytes_in: per_second(now.bytes_in, then.bytes_in),
                };
                rates.insert((peer, channel), rate);
            }
        }
        self.rates = rates;
        self.start = Some((now_ms, stats.clone()));
    }

    /// `peer`'s bytes a second on `channel` over the last whole window: 0
    /// each way before one.
    pub fn rate(&self, peer: PeerId, channel: Channel) -> Rate {
        self.rates
            .get(&(peer, channel))
            .copied()
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
