//! Integration contract tests for `pn-platform`.

use std::fs;
use std::io;

use pn_core::{GpuBackend, RingTelemetrySink};
use pn_platform::{
    Builtin8x16Rasterizer, ClipboardPayload, GlyphKey, GlyphRasterizer, GpuRecoveryController,
    HostCapabilities, KeyAction, KeyChord, KeyContext, KeybindingResolver, MAX_SEQLOCK_RETRIES,
    PACKED_VIEWPORT_MAGIC, PACKED_VIEWPORT_VERSION, PackedViewportFrameV1, PackedViewportReader,
    QuarantineError, RecoveryOutcome, SanitizedClipboard, ShmError, StateDecodeError,
    UI_STATE_SCHEMA_VERSION, UiStateRecord, UiStateStore, decode_ui_state_json,
    encode_ui_state_json, quarantine_clipboard, viewport_fnv1a64,
};
use pn_sbc::{KeyEvent, WorkspaceKind};

#[test]
fn clipboard_quarantine_strips_html_blocks_svg_and_validates_magic_bytes() {
    assert_eq!(
        quarantine_clipboard(ClipboardPayload::PlainText(b"ok\r\nline\t2".to_vec())),
        Ok(SanitizedClipboard::Text("ok\nline\t2".to_owned()))
    );
    assert_eq!(
        quarantine_clipboard(ClipboardPayload::PlainText(b"x\x1b[200~y".to_vec())),
        Err(QuarantineError::BracketedPasteEscape)
    );
    assert_eq!(
        quarantine_clipboard(ClipboardPayload::PlainText(b"x\x1b[31my".to_vec())),
        Err(QuarantineError::ControlInjection)
    );

    let html = b"<!--evil--><script>alert(1)</script><style>body{}</style><p>Hello &amp; &lt;b&gt;world&#39;s&lt;/b&gt;</p>";
    assert_eq!(
        quarantine_clipboard(ClipboardPayload::Html(html.to_vec())),
        Ok(SanitizedClipboard::Text(
            "Hello & <b>world's</b>".to_owned()
        ))
    );

    assert_eq!(
        quarantine_clipboard(ClipboardPayload::Image {
            mime: "image/svg+xml".to_owned(),
            bytes: b"<svg></svg>".to_vec(),
        }),
        Err(QuarantineError::BlockedMime)
    );
    assert_eq!(
        quarantine_clipboard(ClipboardPayload::Image {
            mime: "image/png".to_owned(),
            bytes: b"not-a-png".to_vec(),
        }),
        Err(QuarantineError::MagicBytesMismatch)
    );
    assert!(matches!(
        quarantine_clipboard(ClipboardPayload::Image {
            mime: "image/png".to_owned(),
            bytes: b"\x89PNG\r\n\x1a\n1234".to_vec(),
        }),
        Ok(SanitizedClipboard::Image { mime, .. }) if mime == "image/png"
    ));
    assert!(matches!(
        quarantine_clipboard(ClipboardPayload::Image {
            mime: "image/jpeg".to_owned(),
            bytes: vec![0xFF, 0xD8, 0xFF, 0xE0],
        }),
        Ok(SanitizedClipboard::Image { mime, .. }) if mime == "image/jpeg"
    ));
    assert!(matches!(
        quarantine_clipboard(ClipboardPayload::Image {
            mime: "image/webp".to_owned(),
            bytes: b"RIFF\x10\x00\x00\x00WEBPVP8 ".to_vec(),
        }),
        Ok(SanitizedClipboard::Image { mime, .. }) if mime == "image/webp"
    ));
}

#[test]
fn packed_viewport_seqlock_retries_4_times_and_retains_last_good_frame() -> Result<(), ShmError> {
    let mut reader = PackedViewportReader::new();
    let payload = b"HELLO PTY".to_vec();
    let hash = viewport_fnv1a64(80, 24, &payload);
    let good_frame = PackedViewportFrameV1 {
        magic: PACKED_VIEWPORT_MAGIC,
        version: PACKED_VIEWPORT_VERSION,
        generation: 4,
        cols: 80,
        rows: 24,
        payload: payload.clone(),
        fnv1a64: hash,
    };

    // Stabilizes on retry #2.
    let read = reader.read_consistent(64, |attempt| {
        if attempt < 2 {
            (3, 4, good_frame.clone())
        } else {
            (4, 4, good_frame.clone())
        }
    })?;
    assert_eq!(read.generation, 4);
    assert_eq!(read.payload, payload);

    // Torn reads exhaust MAX_SEQLOCK_RETRIES while preserving last_good frame.
    let mut attempts = 0u32;
    let err = reader.read_consistent(64, |_| {
        attempts += 1;
        (5, 6, good_frame.clone())
    });
    assert_eq!(
        err,
        Err(ShmError::SeqlockExhausted {
            retries: MAX_SEQLOCK_RETRIES
        })
    );
    assert_eq!(attempts, MAX_SEQLOCK_RETRIES);
    assert_eq!(reader.dropped_stale_frames(), 1);
    assert_eq!(reader.last_good().map(|f| f.generation), Some(4));

    // Corrupt checksum, size overflow, and bad magic fail closed.
    let mut bad_crc = good_frame.clone();
    bad_crc.fnv1a64 ^= 1;
    assert_eq!(
        reader.read_consistent(64, |_| (4, 4, bad_crc.clone())),
        Err(ShmError::ChecksumMismatch)
    );
    assert_eq!(
        reader.read_consistent(2, |_| (4, 4, good_frame.clone())),
        Err(ShmError::SizeMismatch)
    );
    let mut bad_magic = good_frame;
    bad_magic.magic = 0;
    assert_eq!(
        reader.read_consistent(64, |_| (4, 4, bad_magic.clone())),
        Err(ShmError::InvalidMagic)
    );
    Ok(())
}

#[test]
fn ui_state_store_roundtrips_json_and_rotates_corrupt_or_future_schema_to_bak()
-> Result<(), io::Error> {
    let base = std::env::temp_dir().join(format!("pn_platform_state_{}.json", std::process::id()));
    let bak = std::path::PathBuf::from(format!("{}.bak", base.display()));
    let _ = fs::remove_file(&base);
    let _ = fs::remove_file(&bak);

    // Missing file returns defaults with rotated == false.
    let (def, rotated) = UiStateStore::load_or_rotate(&base)?;
    assert!(!rotated);
    assert_eq!(def.schema_ver, UI_STATE_SCHEMA_VERSION);

    let saved = UiStateRecord {
        schema_ver: UI_STATE_SCHEMA_VERSION,
        repo_root_hash: "sha256:abc123".to_owned(),
        mode: WorkspaceKind::ThreadFirst,
        left_rail_open: false,
        split_ratios: vec![0.25, 0.75],
    };
    UiStateStore::save_atomic(&base, &saved)?;
    let (loaded, rotated2) = UiStateStore::load_or_rotate(&base)?;
    assert!(!rotated2);
    assert_eq!(loaded, saved);

    // Unknown future field inside v1 still decodes cleanly.
    let with_extra = encode_ui_state_json(&saved).replace('}', ",\"extra\":{\"k\":1}}");
    assert_eq!(decode_ui_state_json(&with_extra), Ok(saved));

    // Future schema_ver is rejected and rotated to .bak.
    let future = r#"{"schema_ver":99,"repo_root_hash":"x","mode":"ide_full","left_rail_open":true,"split_ratios":[0.5]}"#;
    assert_eq!(
        decode_ui_state_json(future),
        Err(StateDecodeError::UnsupportedSchemaVersion(99))
    );
    fs::write(&base, future)?;
    let (fallback, rotated3) = UiStateStore::load_or_rotate(&base)?;
    assert!(rotated3);
    assert_eq!(fallback.schema_ver, UI_STATE_SCHEMA_VERSION);
    assert!(bak.exists());

    // Corrupt JSON rotates cleanly as well.
    fs::write(&base, "{not json")?;
    let (_, rotated4) = UiStateStore::load_or_rotate(&base)?;
    assert!(rotated4);
    assert!(bak.exists());

    let _ = fs::remove_file(&base);
    let _ = fs::remove_file(&bak);
    Ok(())
}

#[test]
fn gpu_recovery_controller_enforces_3_in_60s_and_all_cuj2_outcomes() {
    let mut sink = RingTelemetrySink::new(64 * 1024);

    // Linux with display + software fallback switches to VulkanLavapipe on reset #3.
    let mut ctrl = GpuRecoveryController::new("sess-1", GpuBackend::Vulkan);
    let linux_sw = HostCapabilities {
        has_display: true,
        has_tty: true,
        software_fallback_ok: true,
        is_windows: false,
    };
    assert_eq!(
        ctrl.on_device_lost(10_000, linux_sw, &mut sink),
        RecoveryOutcome::ContinueHardware
    );
    assert_eq!(
        ctrl.on_device_lost(20_000, linux_sw, &mut sink),
        RecoveryOutcome::ContinueHardware
    );
    assert_eq!(
        ctrl.on_device_lost(30_000, linux_sw, &mut sink),
        RecoveryOutcome::SwitchSoftware(GpuBackend::VulkanLavapipe)
    );
    assert_eq!(ctrl.wal_flushes(), 3);
    assert_eq!(ctrl.active_backend(), GpuBackend::VulkanLavapipe);

    // Windows switches to WARP.
    let mut win_ctrl = GpuRecoveryController::new("sess-w", GpuBackend::DirectX);
    let win_sw = HostCapabilities {
        has_display: true,
        has_tty: false,
        software_fallback_ok: true,
        is_windows: true,
    };
    let _ = win_ctrl.on_device_lost(1_000, win_sw, &mut sink);
    let _ = win_ctrl.on_device_lost(2_000, win_sw, &mut sink);
    assert_eq!(
        win_ctrl.on_device_lost(3_000, win_sw, &mut sink),
        RecoveryOutcome::SwitchSoftware(GpuBackend::Warp)
    );

    // No display + TTY launches srx-tui.
    let mut tty_ctrl = GpuRecoveryController::new("sess-t", GpuBackend::Vulkan);
    let tty_caps = HostCapabilities {
        has_display: false,
        has_tty: true,
        software_fallback_ok: false,
        is_windows: false,
    };
    let _ = tty_ctrl.on_device_lost(1_000, tty_caps, &mut sink);
    let _ = tty_ctrl.on_device_lost(2_000, tty_caps, &mut sink);
    assert_eq!(
        tty_ctrl.on_device_lost(3_000, tty_caps, &mut sink),
        RecoveryOutcome::LaunchTui {
            attach_cmd: "srx tui --attach sess-t".to_owned()
        }
    );

    // No display + no TTY exits non-zero with exact attach command.
    let mut headless_ctrl = GpuRecoveryController::new("sess-h", GpuBackend::Vulkan);
    let headless_caps = HostCapabilities {
        has_display: false,
        has_tty: false,
        software_fallback_ok: false,
        is_windows: false,
    };
    let _ = headless_ctrl.on_device_lost(1_000, headless_caps, &mut sink);
    let _ = headless_ctrl.on_device_lost(2_000, headless_caps, &mut sink);
    assert_eq!(
        headless_ctrl.on_device_lost(3_000, headless_caps, &mut sink),
        RecoveryOutcome::ExitNonZeroWithAttachLog {
            exit_code: 75,
            attach_cmd: "srx tui --attach sess-h".to_owned()
        }
    );

    // Display exists + failed SW fallback shows crash-safe dialog.
    let mut dlg_ctrl = GpuRecoveryController::new("sess-d", GpuBackend::Vulkan);
    let dlg_caps = HostCapabilities {
        has_display: true,
        has_tty: false,
        software_fallback_ok: false,
        is_windows: false,
    };
    let _ = dlg_ctrl.on_device_lost(1_000, dlg_caps, &mut sink);
    let _ = dlg_ctrl.on_device_lost(2_000, dlg_caps, &mut sink);
    assert_eq!(
        dlg_ctrl.on_device_lost(3_000, dlg_caps, &mut sink),
        RecoveryOutcome::ShowCrashSafeDialog {
            attach_cmd: "srx tui --attach sess-d".to_owned()
        }
    );

    // Resets spaced > 60 s apart stay in ContinueHardware.
    let mut slow_ctrl = GpuRecoveryController::new("sess-s", GpuBackend::Metal);
    assert_eq!(
        slow_ctrl.on_device_lost(0, linux_sw, &mut sink),
        RecoveryOutcome::ContinueHardware
    );
    assert_eq!(
        slow_ctrl.on_device_lost(70_000, linux_sw, &mut sink),
        RecoveryOutcome::ContinueHardware
    );
    assert_eq!(
        slow_ctrl.on_device_lost(140_000, linux_sw, &mut sink),
        RecoveryOutcome::ContinueHardware
    );
    assert_eq!(slow_ctrl.recent_reset_count(), 1);
}

#[test]
fn keybinding_resolver_isolates_safety_modal_and_rasterizer_scales_8x16_glyphs() {
    let resolver = KeybindingResolver::with_defaults();
    let ctrl_p = KeyChord::ctrl(KeyEvent::Char('p'));
    let enter = KeyChord::plain(KeyEvent::Enter);
    let esc = KeyChord::plain(KeyEvent::Escape);

    assert_eq!(
        resolver.resolve(KeyContext::Editor, ctrl_p),
        Some(KeyAction::OpenCommandPalette)
    );
    // Global shortcuts must NOT leak through when SafetyModal owns focus.
    assert_eq!(resolver.resolve(KeyContext::SafetyModal, ctrl_p), None);
    assert_eq!(
        resolver.resolve(KeyContext::SafetyModal, enter),
        Some(KeyAction::ConfirmSafetyModal)
    );
    assert_eq!(
        resolver.resolve(KeyContext::SafetyModal, esc),
        Some(KeyAction::DismissOverlay)
    );

    let mut raster = Builtin8x16Rasterizer;
    let g1 = raster.rasterize(GlyphKey { ch: 'A', scale: 1 });
    assert_eq!(g1.as_ref().map(|g| (g.width, g.height)), Some((8, 16)));
    assert!(g1.as_ref().is_some_and(|g| g.coverage.contains(&0xFF)));

    let g2 = raster.rasterize(GlyphKey { ch: 'A', scale: 2 });
    assert_eq!(g2.as_ref().map(|g| (g.width, g.height)), Some((16, 32)));
    assert_eq!(g2.as_ref().map(|g| g.coverage.len()), Some(16 * 32));
}
