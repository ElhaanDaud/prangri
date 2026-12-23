---
name: fix
description: Diagnose and fix Prangri oracle crate, wave2 ABI, pn-xtask, or pn-site defects cleanly.
---

Reproduce the defect inside a dedicated worktree under `~/Knowledge/worktrees/prangri-<slug>`.
Isolate the root cause in `pn-*` crates, `wave2/`, `pn-xtask`, or `pn-site`.
Add a minimal regression test or C11 UBSan assertion before finishing the patch.
Keep `#![forbid(unsafe_code)]`, zero `.js`/`.mjs` files, and zero external deps in runtime crates.
Run `cargo test --workspace`, `cargo xtask docs check`, and `cargo xtask hook pre-commit`.
