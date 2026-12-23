#![no_main]

use libfuzzer_sys::fuzz_target;
use pn_platform::decode_ui_state_json;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = core::str::from_utf8(data) {
        let _ = decode_ui_state_json(text);
    }
});
