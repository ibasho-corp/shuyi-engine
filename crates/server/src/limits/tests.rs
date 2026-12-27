use std::net::IpAddr;

use super::*;

fn ip(text: &str) -> IpAddr {
    text.parse().expect("an address")
}

#[test]
fn the_cap_per_address_counts_open_sockets() {
    let admission = Admission::new(200, 4);
    let held: Vec<Slot> = (0..4)
        .map(|_| {
            admission
                .admit(Some(ip("198.51.100.1")))
                .expect("under the cap")
        })
        .collect();
    assert_eq!(
        admission.admit(Some(ip("198.51.100.1"))).err(),
        Some(Refused::PerAddress)
    );
    // Another address, and a socket counted by no address yet, still come in.
    let other = admission
        .admit(Some(ip("198.51.100.2")))
        .expect("another address");
    let unknown = admission.admit(None).expect("no address yet");
    assert_eq!(admission.open(), 6);
    drop(held);
    assert_eq!(admission.open(), 2);
    let again: Vec<Slot> = (0..4)
        .map(|_| {
            admission
                .admit(Some(ip("198.51.100.1")))
                .expect("given back")
        })
        .collect();
    drop((other, unknown, again));
    assert_eq!(admission.open(), 0);
}

#[test]
fn the_cap_on_every_socket_holds() {
    let admission = Admission::new(3, 4);
    let held: Vec<Slot> = (1..=3_u8)
        .map(|n| {
            admission
                .admit(Some(IpAddr::from([198, 51, 100, n])))
                .expect("under")
        })
        .collect();
    assert_eq!(admission.admit(None).err(), Some(Refused::Full));
    assert_eq!(
        admission.admit(Some(ip("198.51.100.9"))).err(),
        Some(Refused::Full)
    );
    drop(held);
    assert!(admission.admit(None).is_ok());
}

#[test]
fn a_socket_of_the_proxy_counts_by_the_address_it_names() {
    let admission = Admission::new(200, 2);
    let mut first = admission.admit(None).expect("in");
    let mut second = admission.admit(None).expect("in");
    let mut third = admission.admit(None).expect("in");
    assert!(first.count_as(ip("203.0.113.7")));
    assert!(second.count_as(ip("203.0.113.7")));
    assert!(!third.count_as(ip("203.0.113.7")));
    assert!(third.count_as(ip("203.0.113.8")));
    // Counted once only.
    assert!(third.count_as(ip("203.0.113.7")));
    drop(first);
    let mut fourth = admission.admit(None).expect("in");
    assert!(fourth.count_as(ip("203.0.113.7")));
}

#[test]
fn an_address_opens_twice_its_cap_at_once_and_its_cap_each_40_seconds() {
    let admission = Admission::new(200, 4);
    let start = Instant::now();
    let at = |seconds| start + Duration::from_secs(seconds);
    let one = ip("198.51.100.1");
    for n in 0..8 {
        assert!(admission.link(one, start), "link {n}");
    }
    assert!(!admission.link(one, start));
    assert!(admission.link(ip("198.51.100.2"), start), "another address");
    assert!(!admission.link(one, at(9)));
    assert!(admission.link(one, at(10)), "one each 10 seconds");
    assert!(!admission.link(one, at(10)));
    // Full again 80 seconds after its last link, and then forgotten.
    admission.forget_full(at(89));
    assert_eq!(admission.lock().links.len(), 1);
    admission.forget_full(at(90));
    assert!(admission.lock().links.is_empty());
    for n in 0..8 {
        assert!(admission.link(one, at(1_000)), "link {n}: full, no more");
    }
    assert!(!admission.link(one, at(1_000)));
}

#[test]
fn an_ipv6_address_counts_as_its_64() {
    assert_eq!(group(ip("2001:db8:1:2:aaaa::1")), ip("2001:db8:1:2::"));
    assert_eq!(group(ip("203.0.113.7")), ip("203.0.113.7"));
    assert_eq!(group(ip("::ffff:203.0.113.7")), ip("203.0.113.7"));
    let admission = Admission::new(200, 2);
    let _a = admission.admit(Some(ip("2001:db8:1:2::1"))).expect("in");
    let _b = admission
        .admit(Some(ip("2001:db8:1:2:ffff::9")))
        .expect("in");
    assert_eq!(
        admission.admit(Some(ip("2001:db8:1:2::77"))).err(),
        Some(Refused::PerAddress)
    );
    assert!(admission.admit(Some(ip("2001:db8:1:3::1"))).is_ok());
}
