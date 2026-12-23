# Prangri Agent Automation

This directory is the single source of truth for agent rules, front-door commands, and hook configs across all six supported coding-agent runtimes (`Claude Code`, `Codex`, `Cursor`, `Gemini CLI`, `OpenCode`, and `Antigravity`).

## Layout

* `.agents/rules/prangri.md` — canonical workspace rules projected to `AGENTS.md`, `GEMINI.md`, `.claude/rules/prangri.md`, and `.cursor/rules/prangri.mdc`.
* `.agents/doors/*.md` — eight canonical workflow doors (`brainstorm`, `check`, `land`, `review`, `scout`, `ship`, `spec`, `start`).
* `.agents/skills/*/SKILL.md` — projected door skills plus hand-authored `worktree-commit` and `dossier-audit` skills.
* `.agents/hooks.yaml` — canonical hook declaration mapped to `cargo xtask hook`.

## Sync Commands

```sh
cargo xtask agents render
cargo xtask agents check
```
