<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pg-t-00b"
key = "t-pg00-pg-site-verifier"
kind = "task"
title = "Extend pg-site ingestion, DAG/header/token checks, and pin CI"
status = "done"
priority = "p0"
epic = "e-pg00-canon"
depends_on = ["t-pg01-pg-diff-gates"]

[ext]
milestone = "v0.0.1"
```

# Task: Extend pg-site Governance Verifier and Pin Shulni CI

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Ingest `principles/`, `plan/`, `features/`, `brand/{DESIGN,ICONOGRAPHY}.md`, and nested `dossiers/<slug>/README.md` with zero extra Cargo crates.
* Enforce plan-DAG acyclicity, ASD-STE100 headers, and `brand/tokens.toml` hex parity inside `pg-site check`.
* Pin `SharbhDev/shulni` commit SHA with cache in `.github/workflows/ci.yml`.
