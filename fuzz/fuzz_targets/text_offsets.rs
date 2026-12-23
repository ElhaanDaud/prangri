#![no_main]

use libfuzzer_sys::fuzz_target;
use pn_layout::{
    ByteOffset, Utf16UnitOffset, byte_to_utf16_offset, classify_line, utf16_to_byte_offset,
};

fuzz_target!(|data: &[u8]| {
    let Ok(text) = core::str::from_utf8(data) else {
        return;
    };
    let _ = classify_line(text);
    if let Some(unit) = byte_to_utf16_offset(text, ByteOffset(text.len())) {
        let _ = utf16_to_byte_offset(text, Utf16UnitOffset(unit.0));
    }
    let _ = byte_to_utf16_offset(text, ByteOffset(data.len() / 2));
});
