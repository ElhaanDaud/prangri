<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-03b"
key = "t-pn03-sn-prereq-2"
kind = "task"
title = "Freeze handle-indexed flat-slab C11 ABI (SN-PREREQ-2)"
status = "todo"
priority = "p1"
epic = "e-pn03-shulni-prereqs"
depends_on = ["t-pn03-sn-prereq-1"]

[ext]
milestone = "v0.2.0"
```

# Task: Freeze Handle-Indexed Flat-Slab C11 ABI (SN-PREREQ-2)

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Define opaque `u32`/`u64` handle tables and contiguous caller-owned flat slabs with C11 `_Static_assert` layout verification and zero per-frame `malloc`.
* Benchmark `120 Hz` marshaling latency before starting Wave 3 migration.
