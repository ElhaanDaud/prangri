#![no_main]

use libfuzzer_sys::fuzz_target;
use pn_web::{validate_pairing_ticket, validate_relay_dial, worker_csp};

fuzz_target!(|data: &[u8]| {
    let Ok(text) = core::str::from_utf8(data) else {
        return;
    };
    let _ = validate_pairing_ticket(u64::from(data.len() as u8), false, false, text);
    let _ = validate_relay_dial(text, &["https://relay.sharbh.dev"], false);
    let _ = worker_csp(&[text]);
});
