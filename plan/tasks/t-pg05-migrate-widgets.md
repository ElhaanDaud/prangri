<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pg-t-05c"
key = "t-pg05-migrate-widgets"
kind = "task"
title = "Migrate pg-widgets into .sn and retire Rust duplicates"
status = "todo"
priority = "p1"
epic = "e-pg05-sn-core-migration"
depends_on = ["t-pg05-migrate-layout-core"]

[ext]
milestone = "v0.3.0"
```

# Task: Migrate pg-widgets into Shulni and Retire Duplicates

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Port `VirtualViewport`, `CodeEditor`, `UnifiedDiff`, `CommandPalette`, `SafetyCapsuleCard`, and `TileWallboard` with bit-exact `pg-diff` frame parity, then remove duplicate Rust logic.
