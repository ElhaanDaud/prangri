#![no_main]

use libfuzzer_sys::fuzz_target;
use pn_diff::decode_ppm;

fuzz_target!(|data: &[u8]| {
    let _ = decode_ppm(data);
});
