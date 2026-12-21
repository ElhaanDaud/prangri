# Changelog

All notable changes to Prangri are documented in this file. This project follows SemVer.

## [0.0.1] - 2026-12-21

### Added

* Initialized repository scaffold for Prangri (`pg`), the pure-Rust GUI toolkit of the Sharbh Trinity.
* Added seven zero-dependency pure-Rust crates: `pg-core`, `pg-layout`, `pg-platform`, `pg-render`, `pg-sbc`, `pg-seam`, and `pg-shell`.
* Added isolated static site generator `crates/pg-site` (`prangri.sharbh.dev`) with build-time PNG proof renders, `G13` palette audit, live 14-gate ledger, Mermaid SVG rendering, and automated Cloudflare Pages CI deployment.
* Added `brand/assets/` artwork, `brand/themes/prangri.toml` OKLCH theme definitions, and archived `brand/drafts/`.
* Added `README.md`, `AGENTS.md`, `LICENSE`, `NOTICE`, community policies, and index docs (`design/`, `specs/`, `adr/`), including `design/portal.md`.

### Changed

* Reconciled `SbcThemeId::PrangriDark` and `PrangriLight` in `crates/pg-sbc/src/theme.rs` with `brand/themes/prangri.toml`.
