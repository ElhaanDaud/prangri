# Canonical Prangri Agent Instructions (`.agents/`)

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

This directory holds canonical rules, hooks, and task skills for agents working inside `SharbhDev/prangri`.

| Path | Role |
| :--- | :--- |
| [rules/prangri.md](./rules/prangri.md) | Canonical Prangri rules mirror (license, namespace, ASD-STE100, Shulni boundary). |
| [hooks.yaml](./hooks.yaml) | Best-effort `PreToolUse` UX guard configuration. |
| [skills/worktree-commit/SKILL.md](./skills/worktree-commit/SKILL.md) | Dedicated worktree, SSH-signed commit, verify, push, and cleanup procedure. |
| [skills/dossier-audit/SKILL.md](./skills/dossier-audit/SKILL.md) | Procedure for auditing or adding contemporary GUI toolkit dossiers. |

All deterministic checks (`cargo test`, `clippy`, `UBSan`, `pg-diff`, `pg-site check`, `cargo-deny`) govern advisory cold-context review.
