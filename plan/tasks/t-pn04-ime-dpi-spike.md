<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-04a"
key = "t-pn04-ime-dpi-spike"
kind = "task"
title = "Run OS CJK IME, 1x-DPI, and AccessKit spike"
status = "done"
priority = "p1"
epic = "e-pn04-os-leaf-spike"
depends_on = ["t-pn01-pn-diff-gates"]

[ext]
milestone = "v0.2.0"
```

# Task: Run OS CJK IME, 1x-DPI, and AccessKit Spike

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Execute a `< 200 LOC` spike testing Wayland `zwp_text_input_v3`, macOS `NSTextInputClient`, Windows IMM/TSF, `1x`-DPI hinted glyphs, and editable `AccessKit` (`VER-SURF-36`).
* Stop desktop `gpui` replacement if the spike fails without an explicit OS leaf mitigation ADR.

## Evidence

* `probes/os-leaf/protocol_spike.c` (`197` LOC, ISO C11 + UBSan) passed Wayland `zwp_text_input_v3`, Windows `IMM`/`TSF` UTF-16 guard, macOS `NSTextInputClient` range mapping, `1x`-DPI stem peak (`240/255`), and `AccessKit` throttle (`a11y=3`).
* `probes/os-leaf/macos_spike.m` (`181` LOC, headless AppKit + CoreText + CoreGraphics) passed on Apple Silicon (`ime=ok utf16=5 min_peak_1x=211 a11y=3`).
* Contract recorded in [ADR-0006](../../adr/0006-os-leaf-ime-dpi-a11y.md) and gated in `.github/workflows/ci.yml`.
