# Prangri Layered Architecture and Shulni Module Seam

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Architecture
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Prangri Vision](./prangri.md) | [Renderer Design](./renderer.md) | [SBC Design](./sbc.md) | [ADR-0003](../adr/0003-shulni-exclusive.md) | [ADR-0004](../adr/0004-shulni-evolution.md) | [ADR-0005](../adr/0005-namespace-and-governance.md) | [Renderer Spec](../specs/renderer.md) | [SBC Spec](../specs/sbc.md)

This document defines the cross-crate topology, layered Rust-to-Shulni (`.sn`) ownership model, and isolated FFI boundary for **Prangri (`pg`)**. Detailed GPU/Web compositor rules live in [renderer.md](./renderer.md). Low-memory KMS/DRM rules live in [sbc.md](./sbc.md).

---

## 1. Target Layered Topology

Prangri separates pure, deterministic toolkit logic (migrating into Shulni `.sn` once prerequisites pass) from thin unsafe OS/GPU leaves:

```mermaid
flowchart TD
    Host["Host ADE (Sharbh or App)"] --> Seam["StranglerSeam (ViewModel/UiIntent)"]
    Seam --> Pure["Pure Core (Rust -> Shulni .sn)"]
    Pure --> IR["SrxDisplayList (10 Primitives)"]
    IR --> Leaf["pg-ffi Leaf (deny unsafe)"]
    Leaf --> Desk["Desktop GPU or SW Fallback"]
    Leaf --> Web["Web DOM + WGSL + Canvas2D"]
    Leaf --> Sbc["SBC KMS/DRM (C8 or RGB565)"]
    Leaf --> Mob["Mobile / Tablet C-ABI"]
    Leaf --> Tv["TV Kiosk (NormalizedTileGrid)"]
```

* **Host boundary (`StranglerSeam`):** Consumes logical `ViewModel` snapshots and emits bounded `UiIntent` commands (`MAX_INTENT_QUEUE = 256`).
* **Pure core (`#![forbid(unsafe_code)]` today -> `.sn` Waves 2–4):** Owns display list IR, integer layout, reactive signals, typed text offsets, widgets, Safety Capsules, pixel-diff logic, and SBC dirty-row blitter.
* **Thin host leaf (`pg-ffi`, future `#![deny(unsafe_code)]`):** Owns `.sn`-emitted C11 `extern "C"` calls, OS windowing, CJK IME, `AccessKit` OS bridges, GPU drivers, `PROT_READ` SHM maps, and KMS/DRM `ioctl` calls.

---

## 2. Current Ten-Crate Pure-Rust Oracle Topology

All ten workspace crates compile with zero external dependencies and `#![forbid(unsafe_code)]`:

| Layer | Crate | Binary | Migration Target |
| :--- | :--- | :--- | :--- |
| Seam | `pg-seam` | — | Pure logic -> `.sn` (Wave 3, after `SN-PREREQ-2`) |
| Core IR | `pg-core` | — | Pure logic -> `.sn` (Wave 3, after `SN-PREREQ-1..2`) |
| Layout & Signals | `pg-layout` | — | Pure logic -> `.sn` (Wave 3, after `SN-PREREQ-1..2`) |
| Widgets | `pg-widgets` | — | Pure logic -> `.sn` (Wave 3, after `SN-PREREQ-1..2`) |
| SBC Engine | `pg-sbc` | `srx-sbc` | Core POD logic already in `wave2/sbc/sbc.sn`; KMS leaf stays C11/Rust |
| Render & Pacer | `pg-render` | — | Pacer/failover logic -> `.sn`; GPU drivers stay host leaf |
| Platform Boundary | `pg-platform` | — | Pure sanitizer/policy -> `.sn`; OS SHM/IME/clipboard move to `pg-ffi` |
| Web Adapter | `pg-web` | — | Stays Rust/DOM/WGSL until `SN-PREREQ-3` proves `<= 2.0 MiB` gzip |
| Visual Diff | `pg-diff` | — | Stays pure-Rust CI/dev oracle (no runtime shipping weight) |
| Workbench & Gates | `pg-shell` | `srx-gui` | Host runner verifying both Rust oracle and `.sn` backends |
| Static Portal | `pg-site` *(excluded)* | `pg-site` | Stays pure-Rust (`pulldown-cmark` + `flate2`) |

---

## 3. Handle-Indexed Flat-Slab C11 ABI (`SN-PREREQ-2`)

Pointer-rich cyclic trees perform poorly across a C11 FFI boundary and create aliasing risk. When Prangri migrates non-POD modules beyond `wave2/sbc/sbc.sn`, it uses a **handle-indexed flat-slab ABI**:

1. **Integer handles only:** Cross the seam with opaque `u32` / `u64` slot IDs (`NodeId`, `SignalId`, `AtlasSlotId`), never raw C pointers into Rust heaps.
2. **Contiguous linear slabs:** Pack `SrxDisplayList` ops (`10` flat primitives), `DamageRect` arrays, and `GlyphInstance` (`32 B`) buffers into caller-owned flat arenas.
3. **Versioned headers:** Track every generated `.h` file in Git (`SRX_ABI_VERSION = 1u` for `sbc.h`) and assert struct sizes and offsets with C11 `_Static_assert`.
4. **Zero heap inside frame draw:** Reset per-frame arenas to `0` after submit (`FrameArena` contract). Pass `0` dynamic allocations across the `120 Hz` render hot path.

---

## 4. Three-Band Compositor & Fail-Closed Overlay Model

Both `pg-render` (RGBA software/GPU) and `pg-sbc` (KMS/DRM quantized) share one three-band z-order contract:

* **Band 0 (Chrome):** Cached backgrounds, rails, split dividers, and static chrome tiles.
* **Band 1 (Viewports):** High-frequency instanced monospace `GlyphGrid`, editor buffers, unified diff panes, and PTY outputs.
* **Band 2 (Safety & Overlays):** Unoccludable `SafetyModal` capsules (`INV-GUI-08`), command palette, IME preedit underline, and focus rings.

---

## 5. Verification Boundary

Every architectural invariant is verified by `srx-gui gates --json` (`20` gates), `srx-sbc workloads --json`, and `pg-site check --repo .` (including plan-DAG and token-parity governance checks). See [specs/renderer.md](../specs/renderer.md) and [specs/sbc.md](../specs/sbc.md) for normative thresholds.
