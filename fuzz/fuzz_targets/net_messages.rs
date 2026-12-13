//! Lockstep's messages on libFuzzer's bytes, decoded and read by a session
//! as a peer sent them, twice: `shuyi_net::fuzz::messages` (ticket 1140).
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    shuyi_net::fuzz::messages(data);
});
