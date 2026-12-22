<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pg-e-05"
key = "e-pg05-sn-core-migration"
kind = "epic"
title = "Wave 3 Crate-by-Crate Shulni Core Migration"
status = "todo"
priority = "p1"

[ext]
milestone = "v0.2.0"
wave = "3"
```

# Epic: Wave 3 Crate-by-Crate Shulni Core Migration

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Scope

Port pure logic from `pg-seam`, `pg-layout`, `pg-core`, and `pg-widgets` into Shulni (`.sn`) behind the flat-slab C11 ABI. Delete duplicate Rust core logic after bit-exact dual-run parity passes (`P-06`).
