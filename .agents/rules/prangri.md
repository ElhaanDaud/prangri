# Prangri Agent Rules

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

1. Read [AGENTS.md](../../AGENTS.md) and [principles/README.md](../../principles/README.md) before making architectural changes.
2. Work strictly in a dedicated Git worktree under `~/Knowledge/worktrees/prangri-<slug>`.
3. Preserve `#![forbid(unsafe_code)]` on all ten pure-Rust runtime crates; isolate future FFI inside `pg-ffi` (`#![deny(unsafe_code)]`).
4. Never add `.js` or `.mjs` files anywhere in the repository.
5. Tag every memory, latency, or bundle-size number as `Target` or `Measured (<hardware>, <command>)`.
6. Run `pg-site check --repo .` after editing any document under `principles/`, `design/`, `features/`, `dossiers/`, `plan/`, `brand/`, `specs/`, or `adr/`.
7. Keep all commits atomic and SSH-signed as `Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>`.
