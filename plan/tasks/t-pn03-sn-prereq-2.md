<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-03b"
key = "t-pn03-sn-prereq-2"
kind = "task"
title = "Freeze handle-indexed flat-slab C11 ABI (SN-PREREQ-2)"
status = "done"
priority = "p1"
epic = "e-pn03-shulni-prereqs"
depends_on = ["t-pn03-sn-prereq-1"]

[ext]
milestone = "v0.2.0"
```

# Task: Freeze Handle-Indexed Flat-Slab C11 ABI (SN-PREREQ-2)

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Define opaque `u32`/`u64` handle tables and contiguous caller-owned flat slabs with C11 `_Static_assert` layout verification and zero per-frame `malloc`.
* Benchmark `120 Hz` marshaling latency before starting Wave 3 migration.

## Verified Evidence

* `wave2/slab/` (`slab.sn`, tracked `abi/slab.h`, `slab_harness.c`) defines generational handle tables, aligned bump arenas, O(1) epoch/frame reset, and `FNV-1a` frame batch sealing under `SRX_ABI_VERSION = 1u`.
* `crates/pn-ffi/src/bin/pn_ffi_bench.rs` measures `12,000` zero-allocation `120 Hz` frames (`64` aligned ops/frame) with `p99_ns = 792` versus the `8,333,000 ns` budget.
