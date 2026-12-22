<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pg-t-01b"
key = "t-pg01-pg-diff-gates"
kind = "task"
title = "Add pg-diff pixeldiff engine, swatches, and 20-gate suite"
status = "done"
priority = "p0"
epic = "e-pg01-rust-oracle"
depends_on = ["t-pg01-oracle-crates"]

[ext]
milestone = "v0.0.1"
```

# Task: Add pg-diff Pixeldiff Engine and 20-Gate Suite

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Add `pg-diff` (P6 PPM decoder, pixeldiff, heatmap, 44-state swatch sheets) and expand `srx-gui gates --json` to `20/20` passing gates.
