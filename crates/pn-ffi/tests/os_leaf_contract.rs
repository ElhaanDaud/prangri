//! Verification tests for the zero-dependency `ADR-0006` OS leaf contract in `pn_ffi::os_leaf`.

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use pn_ffi::os_leaf::{
    Dpi1xGridHint, EditableA11yThrottle, MAX_WIRE_STRING_BYTES, MIN_1X_STEM_PEAK,
    MIN_STREAM_INTERVAL_MS, OsCaretRect, OsLeafError, WaylandTextInputV3, WaylandTi3WireEvent,
    WindowsTsfComposition, decode_wayland_ti3_frame, nstext_first_rect, utf16_to_utf8_offset,
};

#[test]
fn wayland_text_input_v3_preedit_vim_normal_and_commit() {
    let mut ti = WaylandTextInputV3::new(true, 1);

    // Preedit updates on monotonic done(serial) without mutating buffer_rev.
    ti.set_preedit("にほん");
    assert!(ti.done(2));
    assert_eq!(ti.preedit(), "にほん");
    assert_eq!(ti.buffer_rev(), 0);
    assert_eq!(ti.committed(), "");

    // Stale serial is rejected fail-closed.
    ti.set_commit("stale");
    assert!(!ti.done(1));
    assert_eq!(ti.buffer_rev(), 0);
    assert_eq!(ti.committed(), "");

    // Disabled IME (Vim Normal mode) rejects preedit and clears pending state.
    ti.set_enabled(false);
    assert_eq!(ti.preedit(), "");
    ti.set_preedit("あ");
    assert!(!ti.done(3));
    assert_eq!(ti.preedit(), "");
    assert_eq!(ti.buffer_rev(), 0);

    // Re-enabled IME commits 9 UTF-8 bytes ("日本語") and increments buffer_rev once.
    ti.set_enabled(true);
    ti.set_commit("日本語");
    assert!(ti.done(4));
    assert_eq!(ti.committed(), "日本語");
    assert_eq!(ti.committed().len(), 9);
    assert_eq!(ti.preedit(), "");
    assert_eq!(ti.buffer_rev(), 1);
    assert_eq!(ti.active_serial(), 4);
}

#[test]
fn utf16_surrogate_guard_and_nstext_first_rect() {
    // "A" (1 UTF-16 unit, 1 UTF-8 byte) + "🚀" (2 UTF-16 units, 4 UTF-8 bytes) + "日" (1 unit, 3 bytes)
    let sample = "A🚀日";
    assert_eq!(utf16_to_utf8_offset(sample, 0), Some(0));
    assert_eq!(utf16_to_utf8_offset(sample, 1), Some(1));
    // Mid-surrogate offset 2 must fail closed.
    assert_eq!(utf16_to_utf8_offset(sample, 2), None);
    assert_eq!(utf16_to_utf8_offset(sample, 3), Some(5));
    assert_eq!(utf16_to_utf8_offset(sample, 4), Some(8));
    assert_eq!(utf16_to_utf8_offset(sample, 5), None);

    let bad = nstext_first_rect(sample, 2, 1, 8, 16);
    assert_eq!(bad, OsCaretRect::empty());

    let bad_end = nstext_first_rect(sample, 1, 1, 8, 16);
    assert_eq!(bad_end, OsCaretRect::empty());

    let ok = nstext_first_rect(sample, 3, 1, 8, 16);
    assert_eq!(
        ok,
        OsCaretRect {
            x: 24,
            y: 0,
            w: 8,
            h: 16,
        }
    );

    let caret = nstext_first_rect(sample, 3, 0, 8, 16);
    assert_eq!(caret.w, 2);
    assert_eq!(caret.h, 16);
}

#[test]
fn dpi_1x_grid_hint_and_a11y_throttle_match_adr_0006() {
    assert!(!Dpi1xGridHint::should_smooth_fonts(1.0));
    assert!(Dpi1xGridHint::should_smooth_fonts(2.0));
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(12.4), 12);
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(12.6), 13);
    assert!(!Dpi1xGridHint::validate_stem_peak(MIN_1X_STEM_PEAK - 1));
    assert!(Dpi1xGridHint::validate_stem_peak(MIN_1X_STEM_PEAK));
    assert!(Dpi1xGridHint::validate_stem_peak(240));

    let mut invalid = EditableA11yThrottle::new(0, "editor");
    assert!(!invalid.push_interactive_input(0));
    let mut unnamed = EditableA11yThrottle::new(1, "");
    assert!(!unnamed.push_interactive_input(0));

    let mut a11y = EditableA11yThrottle::new(1, "editor");
    assert!(a11y.push_interactive_input(0));
    assert!(a11y.push_stream_update(10));
    assert!(!a11y.push_stream_update(20));
    assert!(!a11y.push_stream_update(10 + MIN_STREAM_INTERVAL_MS - 1));
    assert!(a11y.push_stream_update(10 + MIN_STREAM_INTERVAL_MS));
    assert_eq!(a11y.commits(), 3);
}

fn encode_wl_frame(opcode: u16, payload: &[u8]) -> Vec<u8> {
    let total_len = (8 + payload.len()) as u16;
    let word1 = u32::from(opcode) | (u32::from(total_len) << 16);
    let mut buf = Vec::with_capacity(total_len as usize);
    buf.extend_from_slice(&1u32.to_le_bytes());
    buf.extend_from_slice(&word1.to_le_bytes());
    buf.extend_from_slice(payload);
    buf
}

fn encode_wl_str(text: &[u8], nul_terminated: bool) -> Vec<u8> {
    let mut raw = text.to_vec();
    if nul_terminated {
        raw.push(0);
    }
    let len = raw.len() as u32;
    let padded = (raw.len() + 3) & !3;
    let mut out = Vec::with_capacity(4 + padded);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&raw);
    out.resize(4 + padded, 0);
    out
}

#[test]
fn wayland_ti3_wire_decoder_valid_and_fail_closed() -> Result<(), Box<dyn std::error::Error>> {
    let mut ti = WaylandTextInputV3::new(true, 1);

    let enter = encode_wl_frame(0, &7u32.to_le_bytes());
    let ev = decode_wayland_ti3_frame(&enter)?;
    assert_eq!(ev, WaylandTi3WireEvent::Enter { surface_id: 7 });
    assert!(!ti.apply_wire_event(&ev));

    let mut pre_payload = encode_wl_str("にほん".as_bytes(), true);
    pre_payload.extend_from_slice(&0i32.to_le_bytes());
    pre_payload.extend_from_slice(&9i32.to_le_bytes());
    let pre = encode_wl_frame(2, &pre_payload);
    let pre_ev = decode_wayland_ti3_frame(&pre)?;
    assert!(!ti.apply_wire_event(&pre_ev));
    assert_eq!(ti.buffer_rev(), 0);

    let done2 = encode_wl_frame(5, &2u32.to_le_bytes());
    assert!(ti.apply_wire_event(&decode_wayland_ti3_frame(&done2)?));
    assert_eq!(ti.preedit(), "にほん");
    assert_eq!(ti.buffer_rev(), 0);

    let commit_payload = encode_wl_str("日本語".as_bytes(), true);
    let commit = encode_wl_frame(3, &commit_payload);
    assert!(!ti.apply_wire_event(&decode_wayland_ti3_frame(&commit)?));
    let done3 = encode_wl_frame(5, &3u32.to_le_bytes());
    assert!(ti.apply_wire_event(&decode_wayland_ti3_frame(&done3)?));
    assert_eq!(ti.committed(), "日本語");
    assert_eq!(ti.buffer_rev(), 1);

    let leave = encode_wl_frame(1, &7u32.to_le_bytes());
    assert!(!ti.apply_wire_event(&decode_wayland_ti3_frame(&leave)?));
    assert_eq!(ti.preedit(), "");

    // Fail-closed malformed frame cases.
    assert_eq!(
        decode_wayland_ti3_frame(&[0u8; 4]),
        Err(OsLeafError::FrameTooShort)
    );
    let mut bad_len = encode_wl_frame(5, &1u32.to_le_bytes());
    bad_len[6] = 20;
    assert_eq!(
        decode_wayland_ti3_frame(&bad_len),
        Err(OsLeafError::DeclaredLengthMismatch)
    );
    assert_eq!(
        decode_wayland_ti3_frame(&encode_wl_frame(9, &0u32.to_le_bytes())),
        Err(OsLeafError::UnknownOpcode(9))
    );
    let missing_nul = encode_wl_frame(3, &encode_wl_str(b"abc", false));
    assert_eq!(
        decode_wayland_ti3_frame(&missing_nul),
        Err(OsLeafError::MissingNulTerminator)
    );
    let invalid_utf8 = encode_wl_frame(3, &encode_wl_str(&[0xFF, 0xFE], true));
    assert_eq!(
        decode_wayland_ti3_frame(&invalid_utf8),
        Err(OsLeafError::InvalidUtf8)
    );
    let mut huge_len = Vec::new();
    huge_len.extend_from_slice(&((MAX_WIRE_STRING_BYTES + 1) as u32).to_le_bytes());
    assert_eq!(
        decode_wayland_ti3_frame(&encode_wl_frame(3, &huge_len)),
        Err(OsLeafError::StringTooLong(MAX_WIRE_STRING_BYTES + 1))
    );
    Ok(())
}

#[test]
fn windows_tsf_utf16_composition_and_vim_normal() -> Result<(), Box<dyn std::error::Error>> {
    let mut tsf = WindowsTsfComposition::new(true);
    let units: Vec<u16> = "日本語🚀".encode_utf16().collect();
    assert_eq!(units.len(), 5);

    assert!(tsf.start_composition());
    tsf.update_composition_utf16(&units, 5)?;
    assert_eq!(tsf.preedit(), "日本語🚀");
    assert_eq!(tsf.buffer_rev(), 0);
    assert_eq!(tsf.caret_rect(8, 16).x, 40);

    // Split surrogate inside 🚀 (UTF-16 index 4) must fail closed.
    assert_eq!(
        tsf.update_composition_utf16(&units, 4),
        Err(OsLeafError::SplitSurrogate(4))
    );
    // Unpaired high surrogate must fail closed.
    assert_eq!(
        tsf.update_composition_utf16(&[0xD83D], 0),
        Err(OsLeafError::InvalidUtf8)
    );

    // Cancel clears preedit without mutating buffer_rev.
    tsf.cancel_composition();
    assert!(!tsf.is_composing());
    assert_eq!(tsf.buffer_rev(), 0);

    // Vim Normal mode rejects composition.
    tsf.set_ime_enabled(false);
    assert!(!tsf.start_composition());
    assert!(tsf.update_composition_utf16(&units, 5).is_err());

    // Re-enable and commit once.
    tsf.set_ime_enabled(true);
    assert!(tsf.start_composition());
    tsf.update_composition_utf16(&units, 5)?;
    assert!(tsf.commit_composition());
    assert_eq!(tsf.committed(), "日本語🚀");
    assert_eq!(tsf.buffer_rev(), 1);
    assert!(!tsf.is_composing());
    Ok(())
}
