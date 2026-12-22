<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pg-t-05b"
key = "t-pg05-migrate-layout-core"
kind = "task"
title = "Migrate pg-layout and pg-core IR into .sn with parity"
status = "todo"
priority = "p1"
epic = "e-pg05-sn-core-migration"
depends_on = ["t-pg05-migrate-seam"]

[ext]
milestone = "v0.2.0"
```

# Task: Migrate pg-layout and pg-core IR into Shulni

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Pass bit-exact dual-run parity on `G12`, `VER-SURF-36`, `VER-SURF-50`, and `INV-GUI-08`, then retire duplicate Rust core modules (`P-06`).
