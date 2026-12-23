#![no_main]

use libfuzzer_sys::fuzz_target;
use pn_platform::{ClipboardPayload, quarantine_clipboard};

fuzz_target!(|data: &[u8]| {
    let Some((&tag, body)) = data.split_first() else {
        return;
    };
    let payload = match tag % 3 {
        0 => ClipboardPayload::PlainText(body.to_vec()),
        1 => ClipboardPayload::Html(body.to_vec()),
        _ => ClipboardPayload::Image {
            mime: "image/svg+xml".to_owned(),
            bytes: body.to_vec(),
        },
    };
    let _ = quarantine_clipboard(payload);
});
