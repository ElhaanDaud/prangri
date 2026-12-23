<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-01a"
key = "t-pn01-oracle-crates"
kind = "task"
title = "Ship nine zero-dependency pure-Rust oracle crates"
status = "done"
priority = "p0"
epic = "e-pn01-rust-oracle"
depends_on = []

[ext]
milestone = "v0.0.1"
```

# Task: Ship Nine Zero-Dependency Pure-Rust Oracle Crates

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Ship `pn-core`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, `pn-seam`, `pn-shell`, `pn-web`, and `pn-widgets` under `#![forbid(unsafe_code)]`.
