# Contributing to Prangri

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

## Getting Started

Read these files before opening a pull request:

* [README.md](./README.md) for the project overview, honest metrics, and quick start.
* [AGENTS.md](./AGENTS.md) for clean-room rules, namespace boundaries, ASD-STE100 rules, and Git policy.
* [principles/README.md](./principles/README.md) for the ten normative principles.
* [design/workflows.md](./design/workflows.md) for the worktree lifecycle and CI gates.
* [CONDUCT.md](./CONDUCT.md) for community expectations.

## Local Worktree and Hook Setup

1. Create a dedicated worktree outside the primary checkout:

   ```sh
   git worktree add -b feat/<slug> ~/Knowledge/worktrees/prangri-<slug> origin/main
   ```

2. Enable repository Git hooks:

   ```sh
   git config core.hooksPath .githooks
   ```

3. Verify repo-local identity and SSH signing:

   ```sh
   git config user.name
   git config user.email
   git config gpg.format
   git config commit.gpgsign
   ```

## Required Verification Before Commit

Run all checks inside your worktree:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --bin srx-sbc -- workloads --json
cargo run --bin srx-gui -- gates --json
cargo fmt --manifest-path crates/pn-site/Cargo.toml -- --check
cargo clippy --manifest-path crates/pn-site/Cargo.toml --all-targets -- -D warnings
cargo test --release --manifest-path crates/pn-site/Cargo.toml
cargo run --release --manifest-path crates/pn-site/Cargo.toml -- check --repo .
```

## Commit Rules

* Make one atomic SSH-signed commit per logical change (`commit.gpgsign=true`).
* Never pass `--no-gpg-sign` or `--no-verify`.
* Do not commit `.js`, `.mjs`, or generated proof PNG files.
* Write docs, comments, and error messages in ASD-STE100 Issue 9 style.
