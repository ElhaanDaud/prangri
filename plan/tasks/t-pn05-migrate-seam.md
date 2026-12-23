<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-05a"
key = "t-pn05-migrate-seam"
kind = "task"
title = "Migrate pn-seam arenas and intent queue into .sn"
status = "todo"
priority = "p1"
epic = "e-pn05-sn-core-migration"
depends_on = ["t-pn03-sn-prereq-2", "t-pn04-pn-ffi-leaf"]

[ext]
milestone = "v0.2.0"
```

# Task: Migrate pn-seam Arenas and Intent Queue into Shulni

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Pass dual-run equivalence on `G11` and `W4`, soak with rollback switch, then delete duplicate Rust logic (`P-06`).
