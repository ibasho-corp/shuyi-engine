//! libFuzzer's bytes opened as a pack, then read as a plan for one that is
//! written, changed and opened: `shuyi_assets::fuzz::pack` (ticket 3552).
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    shuyi_assets::fuzz::pack(data);
});
