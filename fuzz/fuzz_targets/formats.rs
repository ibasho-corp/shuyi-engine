//! Every format of the fuzz registry on libFuzzer's bytes, alone and inside
//! the fixtures, twice: `shuyi_assets::fuzz::formats` (ticket 2020).
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    shuyi_assets::fuzz::formats(data);
});
