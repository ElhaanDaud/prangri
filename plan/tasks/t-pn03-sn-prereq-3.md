<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-03c"
key = "t-pn03-sn-prereq-3"
kind = "task"
title = "Gate native wasm32 sn-host emitter under 2.0 MiB"
status = "todo"
priority = "p1"
epic = "e-pn03-shulni-prereqs"
depends_on = ["t-pn03-sn-prereq-1"]

[ext]
milestone = "v0.3.0"
```

# Task: Gate Native wasm32 sn-host Emitter Under 2.0 MiB

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Verify native `wasm32` `sn-host` emitter compiles shared core logic without linking C11 glue, `wgpu`, or `naga`, staying at or below `2.0 MiB` gzip (`Target`).
