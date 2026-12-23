# Prangri Intern Onboarding Guide

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [Learn Index](./README.md) | [CONTRIBUTING.md](../CONTRIBUTING.md) | [AGENTS.md](../AGENTS.md)

This guide walks new contributors from a fresh checkout to a verified SSH-signed commit inside Prangri.

## 1. Create a Dedicated Worktree

1. Never edit the primary `main` checkout directly.
2. Create an isolated worktree under `~/Knowledge/worktrees/prangri-<slug>`:

   ```sh
   git worktree add -b feat/<slug> ~/Knowledge/worktrees/prangri-<slug> origin/main
   ```

3. Verify your SSH-signed Git identity:

   ```sh
   git config user.name
   git config user.email
   git config commit.gpgsign
   ```

## 2. Run Your First Checks

```sh
cargo test --workspace
cargo run --bin srx-gui -- gates --json
cargo xtask docs check
cargo xtask plan check
cargo xtask agents check
cargo xtask gates check
```

## 3. Safe First Contributions

* Pick an open task from [plan/README.md](../plan/README.md).
* Read a small pure-Rust module under `crates/pn-layout` or a `.sn` module under `wave2/layout/`.
* Run `cargo xtask hook pre-commit` before every atomic commit.
* Never pass `--no-verify` or `--no-gpg-sign`, and never commit `.js` or `.mjs` files.
