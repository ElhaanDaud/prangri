<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-04b"
key = "t-pn04-pn-ffi-leaf"
kind = "task"
title = "Scaffold isolated deny(unsafe_code) pn-ffi leaf crate"
status = "todo"
priority = "p1"
epic = "e-pn04-os-leaf-spike"
depends_on = ["t-pn04-ime-dpi-spike"]

[ext]
milestone = "v0.2.0"
```

# Task: Scaffold Isolated pn-ffi Host Leaf Crate

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Create `crates/pn-ffi` with `#![deny(unsafe_code)]` and `undocumented_unsafe_blocks = "deny"` while keeping all ten pure logic crates under `#![forbid(unsafe_code)]` (`ADR-0004`).
