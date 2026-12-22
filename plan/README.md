# Prangri Feature Backlog

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Backlog
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Prangri Vision](../design/prangri.md) | [Roadmap](../design/roadmap.md) | [Feature Freeze](../features/freeze.md) | [Core Principles](../principles/README.md)

This dashboard summarizes the Git-native backlog under `plan/`. `crates/pg-site` parses every `<!-- srx:plan:meta -->` TOML block, verifies unique keys, checks foreign keys, and rejects dependency cycles automatically during `pg-site check`.

## Summary

* **Epics:** 8 (`2` done, `6` todo)
* **Tasks:** 18 (`4` done, `14` todo)

## Epics

| Epic | Status | Priority | Milestone | Title |
| :--- | :--- | :--- | :--- | :--- |
| [`e-pg00-canon`](./epics/e-pg00-canon.md) | `done` | `p0` | `v0.0.1` | Canon, Principles, Brand, Dossiers, GTM, and Site Verifier |
| [`e-pg01-rust-oracle`](./epics/e-pg01-rust-oracle.md) | `done` | `p0` | `v0.0.1` | Ten-Crate Pure-Rust Oracle and 20-Gate Proof Harness |
| [`e-pg02-sbc-hardware`](./epics/e-pg02-sbc-hardware.md) | `todo` | `p0` | `v0.1.0` | Physical `512 MiB` ARM SBC Hardware `G14` and `G13` Validation |
| [`e-pg03-shulni-prereqs`](./epics/e-pg03-shulni-prereqs.md) | `todo` | `p1` | `v0.1.0` | Upstream Shulni Prerequisites (`SN-PREREQ-1..3`) and Flat-Slab ABI |
| [`e-pg04-os-leaf-spike`](./epics/e-pg04-os-leaf-spike.md) | `todo` | `p1` | `v0.2.0` | `< 200 LOC` OS CJK IME, `1x`-DPI, and `AccessKit` Spike |
| [`e-pg05-sn-core-migration`](./epics/e-pg05-sn-core-migration.md) | `todo` | `p1` | `v0.2.0` | Wave 3 Crate-by-Crate `.sn` Core Migration and Rust Retirement |
| [`e-pg06-web-tv-graduation`](./epics/e-pg06-web-tv-graduation.md) | `todo` | `p2` | `v0.3.0` | Web Bundle, TV Soak, and Sharbh `gpui` Beat-Gates |
| [`e-pg07-standalone-ga`](./epics/e-pg07-standalone-ga.md) | `todo` | `p2` | `v1.0.0` | Standalone Shulni + Prangri Ecosystem and `1.0` ABI Freeze |

## Dependency Graph

```mermaid
flowchart TD
    t1["t-pg01-oracle-crates (DONE)"] --> t0["t-pg00-canon-suite (DONE)"]
    t1 --> t1s["t-pg01-pg-diff-gates (DONE)"]
    t1s --> t0v["t-pg00-pg-site-verifier (DONE)"]
    t1s --> t2a["t-pg02-pi-zero-g14"]
    t2a --> t2b["t-pg02-kms-g13-soak"]
    t1 --> t3a["t-pg03-sn-prereq-1"]
    t3a --> t3b["t-pg03-sn-prereq-2"]
    t3a --> t3c["t-pg03-sn-prereq-3"]
    t1s --> t4a["t-pg04-ime-dpi-spike"]
    t4a --> t4b["t-pg04-pg-ffi-leaf"]
    t3b --> t5a["t-pg05-migrate-seam"]
    t4b --> t5a
    t5a --> t5b["t-pg05-migrate-layout-core"]
    t5b --> t5c["t-pg05-migrate-widgets"]
    t3c --> t6a["t-pg06-web-bundle-failover"]
    t5c --> t6b["t-pg06-tv-soak-and-gpui-beat"]
    t6a --> t6b
    t2b --> t7a["t-pg07-standalone-docs-gtm"]
    t6b --> t7a
    t7a --> t7b["t-pg07-v10-abi-freeze"]
```

## Task Board

| Key | Status | Priority | Epic | Milestone | Title |
| :--- | :--- | :--- | :--- | :--- | :--- |
| [`t-pg00-canon-suite`](./tasks/t-pg00-canon-suite.md) | `done` | `p0` | `e-pg00-canon` | `v0.0.1` | Author principles, design, brand, features, dossiers, and ADRs |
| [`t-pg00-pg-site-verifier`](./tasks/t-pg00-pg-site-verifier.md) | `done` | `p0` | `e-pg00-canon` | `v0.0.1` | Extend `pg-site` ingestion, DAG/header/token checks, and pin CI |
| [`t-pg01-oracle-crates`](./tasks/t-pg01-oracle-crates.md) | `done` | `p0` | `e-pg01-rust-oracle` | `v0.0.1` | Ship nine zero-dependency pure-Rust oracle crates |
| [`t-pg01-pg-diff-gates`](./tasks/t-pg01-pg-diff-gates.md) | `done` | `p0` | `e-pg01-rust-oracle` | `v0.0.1` | Add `pg-diff` pixeldiff engine, swatches, and 20-gate suite |
| [`t-pg02-pi-zero-g14`](./tasks/t-pg02-pi-zero-g14.md) | `todo` | `p0` | `e-pg02-sbc-hardware` | `v0.1.0` | Measure `srx-sbc` `G14` RSS and CPU on Pi Zero 2 W |
| [`t-pg02-kms-g13-soak`](./tasks/t-pg02-kms-g13-soak.md) | `todo` | `p0` | `e-pg02-sbc-hardware` | `v0.1.0` | Verify physical `C8`/`RGB565` KMS/DRM `G13` 1,000-frame soak |
| [`t-pg03-sn-prereq-1`](./tasks/t-pg03-sn-prereq-1.md) | `todo` | `p1` | `e-pg03-shulni-prereqs` | `v0.1.0` | Track upstream `SN-PREREQ-1` arrays, writes, strings, modules |
| [`t-pg03-sn-prereq-2`](./tasks/t-pg03-sn-prereq-2.md) | `todo` | `p1` | `e-pg03-shulni-prereqs` | `v0.2.0` | Freeze handle-indexed flat-slab C11 ABI (`SN-PREREQ-2`) |
| [`t-pg03-sn-prereq-3`](./tasks/t-pg03-sn-prereq-3.md) | `todo` | `p1` | `e-pg03-shulni-prereqs` | `v0.3.0` | Gate native `wasm32` `sn-host` emitter under `2.0 MiB` |
| [`t-pg04-ime-dpi-spike`](./tasks/t-pg04-ime-dpi-spike.md) | `todo` | `p1` | `e-pg04-os-leaf-spike` | `v0.2.0` | Run `< 200 LOC` OS CJK IME, `1x`-DPI, and `AccessKit` spike |
| [`t-pg04-pg-ffi-leaf`](./tasks/t-pg04-pg-ffi-leaf.md) | `todo` | `p1` | `e-pg04-os-leaf-spike` | `v0.2.0` | Scaffold isolated `#![deny(unsafe_code)]` `pg-ffi` leaf crate |
| [`t-pg05-migrate-seam`](./tasks/t-pg05-migrate-seam.md) | `todo` | `p1` | `e-pg05-sn-core-migration` | `v0.2.0` | Migrate `pg-seam` arenas and intent queue into `.sn` |
| [`t-pg05-migrate-layout-core`](./tasks/t-pg05-migrate-layout-core.md) | `todo` | `p1` | `e-pg05-sn-core-migration` | `v0.2.0` | Migrate `pg-layout` and `pg-core` IR into `.sn` with parity |
| [`t-pg05-migrate-widgets`](./tasks/t-pg05-migrate-widgets.md) | `todo` | `p1` | `e-pg05-sn-core-migration` | `v0.3.0` | Migrate `pg-widgets` into `.sn` and retire Rust duplicates |
| [`t-pg06-web-bundle-failover`](./tasks/t-pg06-web-bundle-failover.md) | `todo` | `p2` | `e-pg06-web-tv-graduation` | `v0.3.0` | Measure browser `<= 2.0 MiB` Web bundle and `GPUDevice.lost` failover |
| [`t-pg06-tv-soak-and-gpui-beat`](./tasks/t-pg06-tv-soak-and-gpui-beat.md) | `todo` | `p2` | `e-pg06-web-tv-graduation` | `v0.3.0` | Complete `72 h` TV soak and `W1`–`W5` `gpui` graduation benchmarks |
| [`t-pg07-standalone-docs-gtm`](./tasks/t-pg07-standalone-docs-gtm.md) | `todo` | `p2` | `e-pg07-standalone-ga` | `v0.4.0` | Publish standalone Rust/Shulni quickstart and Phase 3 GTM kit |
| [`t-pg07-v10-abi-freeze`](./tasks/t-pg07-v10-abi-freeze.md) | `todo` | `p2` | `e-pg07-standalone-ga` | `v1.0.0` | Freeze `PG_ABI_VERSION` `1.0` golden tests and release attestations |
