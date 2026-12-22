<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pg-t-04a"
key = "t-pg04-ime-dpi-spike"
kind = "task"
title = "Run OS CJK IME, 1x-DPI, and AccessKit spike"
status = "todo"
priority = "p1"
epic = "e-pg04-os-leaf-spike"
depends_on = ["t-pg01-pg-diff-gates"]

[ext]
milestone = "v0.2.0"
```

# Task: Run OS CJK IME, 1x-DPI, and AccessKit Spike

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Execute a `< 200 LOC` spike testing Wayland `zwp_text_input_v3`, macOS `NSTextInputClient`, Windows IMM/TSF, `1x`-DPI hinted glyphs, and editable `AccessKit` (`VER-SURF-36`).
* Stop desktop `gpui` replacement if the spike fails without an explicit OS leaf mitigation ADR.
