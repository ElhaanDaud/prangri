<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-04b"
key = "t-pn04-pn-ffi-leaf"
kind = "task"
title = "Scaffold isolated deny(unsafe_code) pn-ffi leaf crate"
status = "done"
priority = "p1"
epic = "e-pn04-os-leaf-spike"
depends_on = ["t-pn04-ime-dpi-spike"]

[ext]
milestone = "v0.2.0"
```

# Task: Scaffold Isolated pn-ffi Host Leaf Crate

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Create `crates/pn-ffi` with `#![deny(unsafe_code)]` and `undocumented_unsafe_blocks = "deny"` while keeping all ten pure logic crates under `#![forbid(unsafe_code)]` (`ADR-0004`).

## Verified Evidence

* `crates/pn-ffi` uses `#![deny(unsafe_code)]`, `undocumented_unsafe_blocks = "deny"`, `unwrap_used = "deny"`, `expect_used = "deny"`, and zero third-party dependencies.
* All ten pure logic crates keep `#![forbid(unsafe_code)]`.
* `crates/pn-ffi/tests/abi_parity.rs` verifies every `_Static_assert` across all 10 `wave2/*/abi/*.h` headers and all 3 `wave3/*/abi/*.h` headers (`pn_seam`, `pn_core`, `pn_widgets`).
* Opt-in `--features link-wave2` and `--features link-wave3` (`--all-features`) compile `libprangri_wave2.a` and `libprangri_wave3.a` under strict ISO C11, verify tracked headers byte-for-byte, and pass live dual-run parity tests plus `pn-ffi-bench`.
* `crates/pn-ffi/src/os_leaf.rs` and `crates/pn-ffi/tests/os_leaf_contract.rs` enforce the `ADR-0006` `WaylandTextInputV3`, UTF-16 surrogate guard, `1x`-DPI grid hint, and editable `AccessKit` throttle contracts.
