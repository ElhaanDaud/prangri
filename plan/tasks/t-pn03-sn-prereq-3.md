<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-03c"
key = "t-pn03-sn-prereq-3"
kind = "task"
title = "Gate native wasm32 sn-host emitter under 2.0 MiB"
status = "done"
priority = "p1"
epic = "e-pn03-shulni-prereqs"
depends_on = ["t-pn03-sn-prereq-1"]

[ext]
milestone = "v0.3.0"
```

# Task: Gate Native wasm32 sn-host Emitter Under 2.0 MiB

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Verify native `wasm32` `sn-host` emitter compiles shared core logic without linking C11 glue, `wgpu`, or `naga`, staying at or below `2.0 MiB` gzip (`Target`).

## Verified Evidence

* Pinned `srx-sn` at `SHULNI_SHA=314bb166b7ccda0c841f2da3c9320a77baa86ee5` compiled all 10 `wave2/*/*.sn` modules and all 3 `wave3/*` packages (`pn_seam`, `pn_core`, `pn_widgets`) with `emit-wasm` and `pkg-emit-wasm --locked`.
* Total emitted `.wasm` payload measured `193,147` raw bytes and `65,339` `gzip -9` bytes (`3.12%` of the `2,097,152`-byte limit).
* Every `.wasm` output began with magic header `0061736d01000000` and contained zero `wgpu` or `naga` references.
* `.github/workflows/ci.yml` (`sbc-parity`) enforces this gate on every push and pull request.
