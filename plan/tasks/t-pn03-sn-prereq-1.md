<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-03a"
key = "t-pn03-sn-prereq-1"
kind = "task"
title = "Track upstream SN-PREREQ-1 arrays, writes, strings, modules"
status = "todo"
priority = "p1"
epic = "e-pn03-shulni-prereqs"
depends_on = ["t-pn01-oracle-crates"]

[ext]
milestone = "v0.1.0"
```

# Task: Track Upstream SN-PREREQ-1 Arrays, Writes, Strings, and Modules

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Confirm `SharbhDev/shulni` replaces `0u` / `uint64_t` stubs in `c11.rs` and `ir.rs` with real mutable arrays/slices, struct field writes, string byte emission, and multi-module imports.
* Update the pinned `shulni` commit SHA in `.github/workflows/ci.yml`.
