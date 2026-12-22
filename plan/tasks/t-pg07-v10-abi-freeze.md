<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pg-t-07b"
key = "t-pg07-v10-abi-freeze"
kind = "task"
title = "Freeze PG_ABI_VERSION 1.0 golden tests and release attestations"
status = "todo"
priority = "p2"
epic = "e-pg07-standalone-ga"
depends_on = ["t-pg07-standalone-docs-gtm"]

[ext]
milestone = "v1.0.0"
```

# Task: Freeze PG_ABI_VERSION 1.0 Golden Tests and Attestations

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Freeze `PG_ABI_VERSION` / `SRX_ABI_VERSION` golden tests, verify cross-OS SSH-signed release tags, and publish reproducible SBOM / `cargo-deny` attestations.
