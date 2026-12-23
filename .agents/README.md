# Prangri Agent Automation

This directory is the single source of truth for agent rules, front-door commands, and hook configs across all six supported coding-agent runtimes (`Claude Code`, `Codex`, `Cursor`, `Gemini CLI`, `OpenCode`, and `Antigravity`).

## Layout

* `.agents/rules/prangri.md` — canonical workspace rules projected to `AGENTS.md`, `GEMINI.md`, `.claude/rules/prangri.md`, and `.cursor/rules/prangri.mdc`.
* `.agents/doors/*.md` — thirteen canonical workflow doors (`brainstorm`, `check`, `fix`, `hyperplan`, `land`, `map`, `report`, `review`, `scout`, `ship`, `spec`, `start`, `triage`).
* `.agents/skills/*/SKILL.md` — projected door skills plus three hand-authored skills (`worktree-commit`, `dossier-audit`, `wave2-abi`).
* `.agents/hooks.yaml` — canonical hook declaration mapped to `cargo xtask hook`.

## Sync Commands

```sh
cargo xtask agents render
cargo xtask agents check
```
