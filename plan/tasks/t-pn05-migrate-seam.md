<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-05a"
key = "t-pn05-migrate-seam"
kind = "task"
title = "Migrate pn-seam arenas and intent queue into .sn"
status = "in_progress"
priority = "p1"
epic = "e-pn05-sn-core-migration"
depends_on = ["t-pn03-sn-prereq-2", "t-pn04-pn-ffi-leaf"]

[ext]
milestone = "v0.2.0"
```

# Task: Migrate pn-seam Arenas and Intent Queue into Shulni

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** In Progress
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Pass dual-run equivalence on `G11` and `W4`, soak with rollback switch, then delete duplicate Rust logic (`P-06`).

## Progress

* Landed multi-module `wave3/pn_seam` package and opt-in `pn-ffi --features link-wave3` dual-run parity tests (`pn_seam_dual_run_matches_rust_oracle`) covering `G11`, `FrameArena`, and `W4` 50-morph reclamation. Duplicate Rust deletion stays gated on rollback soak.
* Added `SRX_GUI_BACKEND` rollback switch (`crates/pn-ffi/src/rollback.rs`) and `pn-wave3-soak` (`500` iterations, `p99=31 us < 8,333 us`, `0` mismatches in CI).
