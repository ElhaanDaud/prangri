<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pg-t-05a"
key = "t-pg05-migrate-seam"
kind = "task"
title = "Migrate pg-seam arenas and intent queue into .sn"
status = "todo"
priority = "p1"
epic = "e-pg05-sn-core-migration"
depends_on = ["t-pg03-sn-prereq-2", "t-pg04-pg-ffi-leaf"]

[ext]
milestone = "v0.2.0"
```

# Task: Migrate pg-seam Arenas and Intent Queue into Shulni

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Pass dual-run equivalence on `G11` and `W4`, soak with rollback switch, then delete duplicate Rust logic (`P-06`).
