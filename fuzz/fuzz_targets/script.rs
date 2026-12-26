//! libFuzzer's bytes as a script's text, compiled, run and its `main`
//! called inside the sandbox's limits, twice: `shuyi_script::fuzz::script`
//! (ticket 3552).
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    shuyi_script::fuzz::script(data);
});
