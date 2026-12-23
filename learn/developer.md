# Prangri Developer Engineering Guide

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [Learn Index](./README.md) | [ABI Spec](../specs/abi.md) | [Seam Spec](../specs/seam.md) | [Web Spec](../specs/web.md)

This guide covers daily engineering work across the ten zero-dependency Rust oracle crates, Wave 2 Shulni (`.sn`) modules, `pn-xtask`, and `pn-site`.

## 1. Workspace Boundaries

* All ten runtime crates (`pn-core`, `pn-diff`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, `pn-seam`, `pn-shell`, `pn-web`, `pn-widgets`) enforce `#![forbid(unsafe_code)]` with zero external Cargo dependencies.
* Excluded crates: `pn-site` (static docs portal), `pn-arcade` / `pn-arcade-sys` (scoped WebGL2 arcade), and `pn-xtask` (zero-dependency automation).
* Out-of-workspace `fuzz/` houses `libfuzzer-sys` harnesses for hostile input boundaries.

## 2. Changing a Wave 2 Shulni (`.sn`) Module

1. Edit `wave2/<mod>/<mod>.sn`.
2. Format and type-check with the pinned `srx-sn` compiler from `SharbhDev/shulni`.
3. Regenerate `wave2/<mod>/abi/<mod>.h` and verify `diff -u` is empty in CI.
4. Update `wave2/<mod>/<mod>_harness.c` and run under `-std=c11 -pedantic-errors -Wall -Wextra -Werror -ffp-contract=off -fsanitize=undefined`.

## 3. Verification Loop

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --bin srx-sbc -- workloads --json
cargo run --bin srx-gui -- gates --json
cargo xtask site check
```
