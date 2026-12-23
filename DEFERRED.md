# Prangri Deferred Enforcement Register

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Shrink-Only Register
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [Roadmap](./design/roadmap.md) | [Gates Ledger](./.srx/gates.yaml) | [Plan Backlog](./plan/README.md) | [P-04 Determinism](./principles/determinism.md)

This file tracks every enforcement gap between Prangri's live `v0.0.1` pure-Rust oracle gates and full physical hardware, OS leaf, Shulni migration, and graduation gates. Entries move out strictly by deletion once automated evidence passes.

| ID | Surface / Gate | Current `v0.0.1` State | Target Enforcement | Linked Plan Task |
| :--- | :--- | :--- | :--- | :--- |
| `PG-DEF-001` | Physical SBC `G14` | Simulated workload and budget model pass in `srx-sbc`. | Measure `<= 32 MiB` idle `VmRSS`, `<= 5%` CPU at `30 Hz`, and `0` idle timers on Raspberry Pi Zero 2 W. | [t-pg02-pi-zero-g14](./plan/tasks/t-pg02-pi-zero-g14.md) |
| `PG-DEF-002` | Physical KMS/DRM `G13` | Software `RGB565`/`C8` blitter and 44-state contrast math pass. | Run `1,000`-frame zero-tearing KMS/DRM soak and post-LUT contrast capture on physical hardware. | [t-pg02-kms-g13-soak](./plan/tasks/t-pg02-kms-g13-soak.md) |
| `PG-DEF-003` | Shulni Prerequisites (`SN-PREREQ-1..3`) | `probes/sbc` and `wave2/{sbc,runtime,layout}` compile with SHA-pinned `srx-sn`. | Upstream mutable slices, field writes, flat-slab ABI freeze, and native `wasm32` emitter under `2.0 MiB`. | [t-pg03-sn-prereq-1](./plan/tasks/t-pg03-sn-prereq-1.md), [t-pg03-sn-prereq-2](./plan/tasks/t-pg03-sn-prereq-2.md), [t-pg03-sn-prereq-3](./plan/tasks/t-pg03-sn-prereq-3.md) |
| `PG-DEF-004` | Native OS IME, `1x`-DPI, `AccessKit` | Logical `UTF-16` guards, `A11yCoalescer`, and complex line promotion pass. | Complete `< 200 LOC` native spike (`NSTextInputClient`, TSF, Wayland text-input, `AccessKit`). | [t-pg04-ime-dpi-spike](./plan/tasks/t-pg04-ime-dpi-spike.md) |
| `PG-DEF-005` | Isolated `pg-ffi` Leaf Crate | All ten runtime crates remain `#![forbid(unsafe_code)]`. | Introduce one `#![deny(unsafe_code)]` leaf crate with `catch_unwind` and `_Static_assert` checks. | [t-pg04-pg-ffi-leaf](./plan/tasks/t-pg04-pg-ffi-leaf.md) |
| `PG-DEF-006` | Live GPU `W1`–`W4` vs. `gpui 0.3.x` | Software compositor and 20-gate CPU suite pass. | Beat `gpui 0.3.x` on live Metal, Vulkan, and DX12 `W1`–`W4` benchmarks before Sharbh Track A cutover. | [t-pg06-tv-soak-and-gpui-beat](./plan/tasks/t-pg06-tv-soak-and-gpui-beat.md) |
| `PG-DEF-007` | Real Browser `W5` Bundle | Static WGSL contract, CSP split, and failover state machine pass. | Measure `<= 2.0 MiB` gzip Web bundle and live `GPUDevice.lost` failover across real browsers. | [t-pg06-web-bundle-failover](./plan/tasks/t-pg06-web-bundle-failover.md) |
| `PG-DEF-008` | `72 h` TV Soak and `srx-telemetry` | Tarjan SCC (`VER-SURF-50`) and slope guard pass in unit tests. | Execute real `72 h` Smart TV kiosk soak (`<= 1 MiB` RSS slope) and connect downstream `srx-telemetry`. | [t-pg06-tv-soak-and-gpui-beat](./plan/tasks/t-pg06-tv-soak-and-gpui-beat.md) |
