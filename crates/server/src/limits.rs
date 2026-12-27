//! The caps on sockets: all of them, and those from one address.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv6Addr};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// The time in which an address gains `per_ip` more new links.
const GAIN_TIME: Duration = Duration::from_secs(40);

/// Why a socket was turned away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refused {
    /// The server holds its most sockets.
    Full,
    /// Its address holds its most sockets.
    PerAddress,
}

/// The sockets open, all of them and by address: each held by a [`Slot`].
#[derive(Debug)]
pub(crate) struct Admission {
    max_conns: usize,
    per_ip: u32,
    open: Mutex<Open>,
}

#[derive(Debug, Default)]
struct Open {
    all: usize,
    by_addr: HashMap<IpAddr, u32>,
    /// Each address whose allowance of new links isn't full, with when it
    /// is full again.
    links: HashMap<IpAddr, Instant>,
}

impl Open {
    /// Counts one more socket from `addr`, unless it holds its most.
    fn take(&mut self, addr: IpAddr, per_ip: u32) -> bool {
        let count = self.by_addr.entry(group(addr)).or_insert(0);
        if *count >= per_ip {
            return false;
        }
        *count += 1;
        true
    }

    /// Takes one new link from `addr`'s allowance, unless none is left: it
    /// holds `2 * per_ip`, and gains `per_ip` each [`GAIN_TIME`].
    fn take_link(&mut self, addr: IpAddr, per_ip: u32, now: Instant) -> bool {
        self.forget_full(now);
        let one = GAIN_TIME / per_ip.max(1);
        let most = one * per_ip.saturating_mul(2);
        let key = group(addr);
        let full_at = self.links.get(&key).copied().unwrap_or(now) + one;
        if per_ip == 0 || full_at.duration_since(now) > most {
            return false;
        }
        self.links.insert(key, full_at);
        true
    }

    /// Forgets each address whose allowance of new links is full at `now`.
    fn forget_full(&mut self, now: Instant) {
        self.links.retain(|_, full_at| *full_at > now);
    }

    fn give_back(&mut self, addr: IpAddr) {
        let key = group(addr);
        if let Some(count) = self.by_addr.get_mut(&key) {
            *count -= 1;
            if *count == 0 {
                self.by_addr.remove(&key);
            }
        }
    }
}

/// The address a socket counts under: an IPv4 address as it is, an IPv6
/// address as its /64, which one home or one phone holds whole.
pub(crate) fn group(addr: IpAddr) -> IpAddr {
    match addr.to_canonical() {
        IpAddr::V6(v6) => {
            let network = u128::from(v6) & !u128::from(u64::MAX);
            IpAddr::V6(Ipv6Addr::from(network))
        }
        v4 @ IpAddr::V4(_) => v4,
    }
}

impl Admission {
    /// At most `max_conns` sockets, `per_ip` from one address.
    pub(crate) fn new(max_conns: u32, per_ip: u32) -> Arc<Self> {
        Arc::new(Self {
            max_conns: usize::try_from(max_conns).unwrap_or(usize::MAX),
            per_ip,
            open: Mutex::new(Open::default()),
        })
    }

    /// Takes one new player's link from `addr`'s allowance at `now`; false
    /// when `addr` has opened too many lately.
    pub(crate) fn link(&self, addr: IpAddr, now: Instant) -> bool {
        self.lock().take_link(addr, self.per_ip, now)
    }

    /// Forgets the addresses whose allowance of new links is full at `now`.
    pub(crate) fn forget_full(&self, now: Instant) {
        self.lock().forget_full(now);
    }

    /// The sockets open.
    pub(crate) fn open(&self) -> usize {
        self.lock().all
    }

    /// A slot for one more socket, counted under `addr` too when it is
    /// known; refused past either cap.
    pub(crate) fn admit(self: &Arc<Self>, addr: Option<IpAddr>) -> Result<Slot, Refused> {
        let mut open = self.lock();
        if open.all >= self.max_conns {
            return Err(Refused::Full);
        }
        if let Some(addr) = addr
            && !open.take(addr, self.per_ip)
        {
            return Err(Refused::PerAddress);
        }
        open.all += 1;
        Ok(Slot {
            admission: Arc::clone(self),
            addr,
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Open> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// One socket's place, given back when it drops.
#[derive(Debug)]
pub(crate) struct Slot {
    admission: Arc<Admission>,
    addr: Option<IpAddr>,
}

impl Slot {
    /// Counts the socket under `addr` too, for a slot taken before its
    /// address was known (a proxy's); false when `addr` holds its most.
    pub(crate) fn count_as(&mut self, addr: IpAddr) -> bool {
        if self.addr.is_some() {
            return true;
        }
        let counted = self.admission.lock().take(addr, self.admission.per_ip);
        if counted {
            self.addr = Some(addr);
        }
        counted
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut open = self.admission.lock();
        open.all -= 1;
        if let Some(addr) = self.addr {
            open.give_back(addr);
        }
    }
}

#[cfg(test)]
mod tests;
