<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-05c"
key = "t-pn05-migrate-widgets"
kind = "task"
title = "Migrate pn-widgets into .sn and retire Rust duplicates"
status = "todo"
priority = "p1"
epic = "e-pn05-sn-core-migration"
depends_on = ["t-pn05-migrate-layout-core"]

[ext]
milestone = "v0.3.0"
```

# Task: Migrate pn-widgets into Shulni and Retire Duplicates

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Port `VirtualViewport`, `CodeEditor`, `UnifiedDiff`, `CommandPalette`, `SafetyCapsuleCard`, and `TileWallboard` with bit-exact `pn-diff` frame parity, then remove duplicate Rust logic.
