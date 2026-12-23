<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-05b"
key = "t-pn05-migrate-layout-core"
kind = "task"
title = "Migrate pn-layout and pn-core IR into .sn with parity"
status = "todo"
priority = "p1"
epic = "e-pn05-sn-core-migration"
depends_on = ["t-pn05-migrate-seam"]

[ext]
milestone = "v0.2.0"
```

# Task: Migrate pn-layout and pn-core IR into Shulni

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Pass bit-exact dual-run parity on `G12`, `VER-SURF-36`, `VER-SURF-50`, and `INV-GUI-08`, then retire duplicate Rust core modules (`P-06`).
