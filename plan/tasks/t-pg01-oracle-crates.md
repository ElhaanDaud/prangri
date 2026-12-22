<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pg-t-01a"
key = "t-pg01-oracle-crates"
kind = "task"
title = "Ship nine zero-dependency pure-Rust oracle crates"
status = "done"
priority = "p0"
epic = "e-pg01-rust-oracle"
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

* Ship `pg-core`, `pg-layout`, `pg-platform`, `pg-render`, `pg-sbc`, `pg-seam`, `pg-shell`, `pg-web`, and `pg-widgets` under `#![forbid(unsafe_code)]`.
