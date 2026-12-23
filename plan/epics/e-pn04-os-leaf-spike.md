<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-e-04"
key = "e-pn04-os-leaf-spike"
kind = "epic"
title = "OS CJK IME, 1x-DPI, and AccessKit Spike"
status = "in_progress"
priority = "p1"

[ext]
milestone = "v0.2.0"
wave = "3"
```

# Epic: OS CJK IME, 1x-DPI, and AccessKit Spike

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** In Progress
* **Standard:** ASD-STE100 Issue 9

## Scope

Run the `< 200 LOC` OS integration spike (`zwp_text_input_v3`, `NSTextInputClient`, `1x`-DPI hinted glyphs, editable `AccessKit`) and isolate all FFI/OS unsafe code in `pn-ffi`.
