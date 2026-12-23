<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-05c"
key = "t-pn05-migrate-widgets"
kind = "task"
title = "Migrate pn-widgets into .sn and retire Rust duplicates"
status = "in_progress"
priority = "p1"
epic = "e-pn05-sn-core-migration"
depends_on = ["t-pn05-migrate-layout-core"]

[ext]
milestone = "v0.3.0"
```

# Task: Migrate pn-widgets into Shulni and Retire Duplicates

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** In Progress
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Port `VirtualViewport`, `CodeEditor`, `UnifiedDiff`, `CommandPalette`, `SafetyCapsuleCard`, and `TileWallboard` with bit-exact `pn-diff` frame parity, then remove duplicate Rust logic.

## Progress

* Landed `wave3/pn_widgets` (`VirtualViewport128`, `UnifiedDiff64`, `Palette32`) linked in `crates/pn-ffi --features link-wave3` and verified by `pn-wave3-soak` (`500` iterations, `0` mismatches).
* Remaining widgets (`CodeEditor`, `SafetyCapsuleCard`, `TileWallboard`) and duplicate Rust deletion stay gated on completion and soak.
