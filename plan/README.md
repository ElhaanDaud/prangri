# Prangri Feature Backlog

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Backlog
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Prangri Vision](../design/prangri.md) | [Roadmap](../design/roadmap.md) | [Feature Freeze](../features/freeze.md) | [Core Principles](../principles/README.md)

This dashboard summarizes the Git-native backlog under `plan/`. Both `cargo xtask plan check` and `crates/pg-site` parse every `<!-- srx:plan:meta -->` TOML block, verify unique keys, check foreign keys, and reject dependency cycles.

## Summary

<!-- srx:plan:start:summary -->
* **Epics:** 8 | **Tasks:** 18 (`4` done, `0` in progress, `0` in review, `0` blocked, `14` todo, `0` backlog, `0` cancelled)
* **Next Ready Task:** `t-pg02-pi-zero-g14` (Measure srx-sbc G14 RSS and CPU on Pi Zero 2 W)
<!-- srx:plan:end:summary -->

## Epics

<!-- srx:plan:start:epics -->
| Epic | Status | Priority | Milestone | Progress | Title |
| :--- | :--- | :--- | :--- | :--- | :--- |
| [`e-pg00-canon`](./epics/e-pg00-canon.md) | `done` | `p0` | `v0.0.1` | `2/2` | Canon, Principles, Brand, Dossiers, GTM, and Site Verifier |
| [`e-pg01-rust-oracle`](./epics/e-pg01-rust-oracle.md) | `done` | `p0` | `v0.0.1` | `2/2` | Ten-Crate Pure-Rust Oracle and 20-Gate Proof Harness |
| [`e-pg02-sbc-hardware`](./epics/e-pg02-sbc-hardware.md) | `todo` | `p0` | `v0.1.0` | `0/2` | Physical 512 MiB ARM SBC Hardware G14 and G13 Validation |
| [`e-pg03-shulni-prereqs`](./epics/e-pg03-shulni-prereqs.md) | `todo` | `p1` | `v0.1.0` | `0/3` | Upstream Shulni Prerequisites and Flat-Slab C11 ABI |
| [`e-pg04-os-leaf-spike`](./epics/e-pg04-os-leaf-spike.md) | `todo` | `p1` | `v0.2.0` | `0/2` | OS CJK IME, 1x-DPI, and AccessKit Spike |
| [`e-pg05-sn-core-migration`](./epics/e-pg05-sn-core-migration.md) | `todo` | `p1` | `v0.2.0` | `0/3` | Wave 3 Crate-by-Crate Shulni Core Migration |
| [`e-pg06-web-tv-graduation`](./epics/e-pg06-web-tv-graduation.md) | `todo` | `p2` | `v0.3.0` | `0/2` | Web Bundle, TV Soak, and Sharbh gpui Beat-Gates |
| [`e-pg07-standalone-ga`](./epics/e-pg07-standalone-ga.md) | `todo` | `p2` | `v1.0.0` | `0/2` | Standalone Shulni and Prangri Ecosystem and 1.0 ABI Freeze |
<!-- srx:plan:end:epics -->

## Dependency Graph

<!-- srx:plan:start:dag -->
```mermaid
flowchart TD
    n_t_pg00_canon_suite["[DONE] t-pg00-canon-suite"]
    n_t_pg00_pg_site_verifier["[DONE] t-pg00-pg-site-verifier"]
    n_t_pg01_oracle_crates["[DONE] t-pg01-oracle-crates"]
    n_t_pg01_pg_diff_gates["[DONE] t-pg01-pg-diff-gates"]
    n_t_pg02_kms_g13_soak["[TODO] t-pg02-kms-g13-soak"]
    n_t_pg02_pi_zero_g14["[TODO] t-pg02-pi-zero-g14"]
    n_t_pg03_sn_prereq_1["[TODO] t-pg03-sn-prereq-1"]
    n_t_pg03_sn_prereq_2["[TODO] t-pg03-sn-prereq-2"]
    n_t_pg03_sn_prereq_3["[TODO] t-pg03-sn-prereq-3"]
    n_t_pg04_ime_dpi_spike["[TODO] t-pg04-ime-dpi-spike"]
    n_t_pg04_pg_ffi_leaf["[TODO] t-pg04-pg-ffi-leaf"]
    n_t_pg05_migrate_layout_core["[TODO] t-pg05-migrate-layout-core"]
    n_t_pg05_migrate_seam["[TODO] t-pg05-migrate-seam"]
    n_t_pg05_migrate_widgets["[TODO] t-pg05-migrate-widgets"]
    n_t_pg06_tv_soak_and_gpui_beat["[TODO] t-pg06-tv-soak-and-gpui-beat"]
    n_t_pg06_web_bundle_failover["[TODO] t-pg06-web-bundle-failover"]
    n_t_pg07_standalone_docs_gtm["[TODO] t-pg07-standalone-docs-gtm"]
    n_t_pg07_v10_abi_freeze["[TODO] t-pg07-v10-abi-freeze"]
    n_t_pg01_oracle_crates --> n_t_pg00_canon_suite
    n_t_pg01_pg_diff_gates --> n_t_pg00_pg_site_verifier
    n_t_pg01_oracle_crates --> n_t_pg01_pg_diff_gates
    n_t_pg02_pi_zero_g14 --> n_t_pg02_kms_g13_soak
    n_t_pg01_pg_diff_gates --> n_t_pg02_pi_zero_g14
    n_t_pg01_oracle_crates --> n_t_pg03_sn_prereq_1
    n_t_pg03_sn_prereq_1 --> n_t_pg03_sn_prereq_2
    n_t_pg03_sn_prereq_1 --> n_t_pg03_sn_prereq_3
    n_t_pg01_pg_diff_gates --> n_t_pg04_ime_dpi_spike
    n_t_pg04_ime_dpi_spike --> n_t_pg04_pg_ffi_leaf
    n_t_pg05_migrate_seam --> n_t_pg05_migrate_layout_core
    n_t_pg03_sn_prereq_2 --> n_t_pg05_migrate_seam
    n_t_pg04_pg_ffi_leaf --> n_t_pg05_migrate_seam
    n_t_pg05_migrate_layout_core --> n_t_pg05_migrate_widgets
    n_t_pg05_migrate_widgets --> n_t_pg06_tv_soak_and_gpui_beat
    n_t_pg06_web_bundle_failover --> n_t_pg06_tv_soak_and_gpui_beat
    n_t_pg03_sn_prereq_3 --> n_t_pg06_web_bundle_failover
    n_t_pg02_kms_g13_soak --> n_t_pg07_standalone_docs_gtm
    n_t_pg06_tv_soak_and_gpui_beat --> n_t_pg07_standalone_docs_gtm
    n_t_pg07_standalone_docs_gtm --> n_t_pg07_v10_abi_freeze
```
<!-- srx:plan:end:dag -->

## Task Board

<!-- srx:plan:start:kanban -->
| Key | Status | Priority | Epic | Milestone | Gates | Depends On | Title |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| [`t-pg00-canon-suite`](./tasks/t-pg00-canon-suite.md) | `done` | `p0` | `e-pg00-canon` | `v0.0.1` | - | t-pg01-oracle-crates | Author principles, design, brand, features, dossiers, and ADRs |
| [`t-pg00-pg-site-verifier`](./tasks/t-pg00-pg-site-verifier.md) | `done` | `p0` | `e-pg00-canon` | `v0.0.1` | - | t-pg01-pg-diff-gates | Extend pg-site ingestion, DAG/header/token checks, and pin CI |
| [`t-pg01-oracle-crates`](./tasks/t-pg01-oracle-crates.md) | `done` | `p0` | `e-pg01-rust-oracle` | `v0.0.1` | - | - | Ship nine zero-dependency pure-Rust oracle crates |
| [`t-pg01-pg-diff-gates`](./tasks/t-pg01-pg-diff-gates.md) | `done` | `p0` | `e-pg01-rust-oracle` | `v0.0.1` | - | t-pg01-oracle-crates | Add pg-diff pixeldiff engine, swatches, and 20-gate suite |
| [`t-pg02-kms-g13-soak`](./tasks/t-pg02-kms-g13-soak.md) | `todo` | `p0` | `e-pg02-sbc-hardware` | `v0.1.0` | - | t-pg02-pi-zero-g14 | Verify physical C8/RGB565 KMS/DRM G13 1,000-frame soak |
| [`t-pg02-pi-zero-g14`](./tasks/t-pg02-pi-zero-g14.md) | `todo` | `p0` | `e-pg02-sbc-hardware` | `v0.1.0` | - | t-pg01-pg-diff-gates | Measure srx-sbc G14 RSS and CPU on Pi Zero 2 W |
| [`t-pg03-sn-prereq-1`](./tasks/t-pg03-sn-prereq-1.md) | `todo` | `p1` | `e-pg03-shulni-prereqs` | `v0.1.0` | - | t-pg01-oracle-crates | Track upstream SN-PREREQ-1 arrays, writes, strings, modules |
| [`t-pg03-sn-prereq-2`](./tasks/t-pg03-sn-prereq-2.md) | `todo` | `p1` | `e-pg03-shulni-prereqs` | `v0.2.0` | - | t-pg03-sn-prereq-1 | Freeze handle-indexed flat-slab C11 ABI (SN-PREREQ-2) |
| [`t-pg03-sn-prereq-3`](./tasks/t-pg03-sn-prereq-3.md) | `todo` | `p1` | `e-pg03-shulni-prereqs` | `v0.3.0` | - | t-pg03-sn-prereq-1 | Gate native wasm32 sn-host emitter under 2.0 MiB |
| [`t-pg04-ime-dpi-spike`](./tasks/t-pg04-ime-dpi-spike.md) | `todo` | `p1` | `e-pg04-os-leaf-spike` | `v0.2.0` | - | t-pg01-pg-diff-gates | Run OS CJK IME, 1x-DPI, and AccessKit spike |
| [`t-pg04-pg-ffi-leaf`](./tasks/t-pg04-pg-ffi-leaf.md) | `todo` | `p1` | `e-pg04-os-leaf-spike` | `v0.2.0` | - | t-pg04-ime-dpi-spike | Scaffold isolated deny(unsafe_code) pg-ffi leaf crate |
| [`t-pg05-migrate-layout-core`](./tasks/t-pg05-migrate-layout-core.md) | `todo` | `p1` | `e-pg05-sn-core-migration` | `v0.2.0` | - | t-pg05-migrate-seam | Migrate pg-layout and pg-core IR into .sn with parity |
| [`t-pg05-migrate-seam`](./tasks/t-pg05-migrate-seam.md) | `todo` | `p1` | `e-pg05-sn-core-migration` | `v0.2.0` | - | t-pg03-sn-prereq-2, t-pg04-pg-ffi-leaf | Migrate pg-seam arenas and intent queue into .sn |
| [`t-pg05-migrate-widgets`](./tasks/t-pg05-migrate-widgets.md) | `todo` | `p1` | `e-pg05-sn-core-migration` | `v0.3.0` | - | t-pg05-migrate-layout-core | Migrate pg-widgets into .sn and retire Rust duplicates |
| [`t-pg06-tv-soak-and-gpui-beat`](./tasks/t-pg06-tv-soak-and-gpui-beat.md) | `todo` | `p2` | `e-pg06-web-tv-graduation` | `v0.3.0` | - | t-pg05-migrate-widgets, t-pg06-web-bundle-failover | Complete 72 h TV soak and W1-W5 gpui graduation benchmarks |
| [`t-pg06-web-bundle-failover`](./tasks/t-pg06-web-bundle-failover.md) | `todo` | `p2` | `e-pg06-web-tv-graduation` | `v0.3.0` | - | t-pg03-sn-prereq-3 | Measure browser <= 2.0 MiB Web bundle and GPUDevice.lost failover |
| [`t-pg07-standalone-docs-gtm`](./tasks/t-pg07-standalone-docs-gtm.md) | `todo` | `p2` | `e-pg07-standalone-ga` | `v0.4.0` | - | t-pg02-kms-g13-soak, t-pg06-tv-soak-and-gpui-beat | Publish standalone Rust/Shulni quickstart and Phase 3 GTM kit |
| [`t-pg07-v10-abi-freeze`](./tasks/t-pg07-v10-abi-freeze.md) | `todo` | `p2` | `e-pg07-standalone-ga` | `v1.0.0` | - | t-pg07-standalone-docs-gtm | Freeze PG_ABI_VERSION 1.0 golden tests and release attestations |
<!-- srx:plan:end:kanban -->
