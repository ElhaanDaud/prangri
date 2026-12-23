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
| `PN-DEF-001` | Physical SBC `G14` | Simulated workload and budget model pass in `srx-sbc`. | Measure `<= 32 MiB` idle `VmRSS`, `<= 5%` CPU at `30 Hz`, and `0` idle timers on Raspberry Pi Zero 2 W. | [t-pn02-pi-zero-g14](./plan/tasks/t-pn02-pi-zero-g14.md) |
| `PN-DEF-002` | Physical KMS/DRM `G13` | Software `RGB565`/`C8` blitter and 44-state contrast math pass. | Run `1,000`-frame zero-tearing KMS/DRM soak and post-LUT contrast capture on physical hardware. | [t-pn02-kms-g13-soak](./plan/tasks/t-pn02-kms-g13-soak.md) |
| `PN-DEF-003` | Shulni Prerequisite (`SN-PREREQ-3`) | `SN-PREREQ-1` and `SN-PREREQ-2` are closed (`wave2/slab`, `pn-ffi-bench`, and multi-module `wave3/pn_seam` pass under pinned `srx-sn`). | Upstream native `wasm32` emitter under `2.0 MiB` gzip. | [t-pn03-sn-prereq-3](./plan/tasks/t-pn03-sn-prereq-3.md) |
| `PN-DEF-004` | Native OS IME, `1x`-DPI, `AccessKit` | `< 200 LOC` macOS AppKit/CoreText and cross-OS C11 protocol spikes pass in `probes/os-leaf/{macos_spike.m,protocol_spike.c}` ([ADR-0006](./adr/0006-os-leaf-ime-dpi-a11y.md)). | Wire live Linux Wayland compositor and Windows `TSF` runtime leaf bindings inside `pn-ffi`. | [t-pn04-ime-dpi-spike](./plan/tasks/t-pn04-ime-dpi-spike.md) |
| `PN-DEF-005` | Isolated `pn-ffi` Leaf Crate | `crates/pn-ffi` (`#![deny(unsafe_code)]`) mirrors all ten Wave 2 C11 ABI headers with `size_of`/`offset_of!`, `catch_unwind` guards, opt-in `--features link-wave2` live dual-run parity tests, and `pn-ffi-bench` while ten runtime crates stay `#![forbid(unsafe_code)]`. | Wire live linked OS/host FFI calls once `t-pn04-ime-dpi-spike` lands. | [t-pn04-pn-ffi-leaf](./plan/tasks/t-pn04-pn-ffi-leaf.md) |
| `PN-DEF-006` | Live GPU `W1`–`W4` vs. `gpui 0.3.x` | Software compositor and 20-gate CPU suite pass. | Beat `gpui 0.3.x` on live Metal, Vulkan, and DX12 `W1`–`W4` benchmarks before Sharbh Track A cutover. | [t-pn06-tv-soak-and-gpui-beat](./plan/tasks/t-pn06-tv-soak-and-gpui-beat.md) |
| `PN-DEF-007` | Real Browser `W5` Bundle | Static WGSL contract, CSP split, and failover state machine pass. | Measure `<= 2.0 MiB` gzip Web bundle and live `GPUDevice.lost` failover across real browsers. | [t-pn06-web-bundle-failover](./plan/tasks/t-pn06-web-bundle-failover.md) |
| `PN-DEF-008` | `72 h` TV Soak and `srx-telemetry` | Tarjan SCC (`VER-SURF-50`) and slope guard pass in unit tests. | Execute real `72 h` Smart TV kiosk soak (`<= 1 MiB` RSS slope) and connect downstream `srx-telemetry`. | [t-pn06-tv-soak-and-gpui-beat](./plan/tasks/t-pn06-tv-soak-and-gpui-beat.md) |
