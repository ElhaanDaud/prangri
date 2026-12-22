# Prangri Dedicated Static Website (`pg-site`)

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Approved
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-21
* **Scope:** `crates/pg-site`, Cloudflare Pages (`prangri-web`), and `https://prangri.sharbh.dev`

## Overview

**Prangri (`pg`)** operates a dedicated static website at `https://prangri.sharbh.dev`. All site generator code, stylesheets, tests, and deployment workflows stay inside `SharbhDev/prangri`.

The site serves engineers who evaluate Prangri across any screen (`512 MiB` SBCs, mobile, tablet, desktop, web, and TV). Per [ADR-0003](../adr/0003-shulni-exclusive.md), Prangri UI runtime code targets Shulni (`.sn`) exclusively. On each build, `crates/pg-site` runs the pure-CPU bootstrap oracle crates (`pg-sbc`, `pg-diff`, `pg-render`, and `pg-shell`). It emits deterministic PNG framebuffer proofs, quantized palette audits (`RGB565` and indexed `C8`), color-vision deficiency (`CVD`) checks, pixeldiff heatmaps, and live 20-gate verdicts. Every page enforces a permanent `0 B JS`, `0 B WASM`, and `script-src 'none'` policy.

Cloudflare Pages (`prangri-web`) hosts the site. Every canonical URL, sitemap entry, Open Graph tag, and `llms.txt` link reads from the `--origin` CLI flag. A future move to an independent apex domain requires only DNS cutover and a Cloudflare Redirect Rule.

## Architecture Decisions

1. **Workspace isolation:** `Cargo.toml` sets `exclude = ["crates/pg-site"]`. The ten bootstrap Rust oracle crates keep zero external dependencies and a separate `Cargo.lock`. Build tooling (`pg-site`) stays in Rust until Shulni host tooling supports static site builds.
2. **Permissive dependency floor:** `crates/pg-site` uses strictly two external crates:
   * `pulldown-cmark` (`default-features = false`) for Markdown parsing.
   * `flate2` (`default-features = false`, `features = ["rust_backend"]`) for gzip size budgets, PNG `IDAT` compression, and CRC-32 checksums.
3. **Zero-dependency helpers:** A flat TOML parser reads `brand/themes/prangri.toml`. A pure-Rust PNG encoder emits indexed `C8` (`PLTE` color type 3), `RGB8`, and `RGBA8` images with no `tIME` metadata.
4. **Cross-OS determinism:** A constant 256-entry sRGB lookup table replaces `f64::powf` in WCAG contrast math. All maps use `BTreeMap`. A test builds the site twice with a fixed `PG_GIT_SHA` and checks byte equality.
5. **Two-layer module boundary:**
   * `src/core/` holds domain-agnostic code: Markdown, Mermaid flowchart SVG compilation, syntax highlighting, PNG encoding, image header probing, TOML theme parsing, URL resolution, edge headers, and fail-closed verification.
   * `src/prangri/` holds Prangri ingestion, live proof emission, architecture SVG diagrams, route templates, and CLI commands.
6. **Palette single source of truth:** `SbcThemeId::PrangriDark` and `PrangriLight` in `crates/pg-sbc/src/theme.rs` match `brand/themes/prangri.toml` exactly.
7. **Zero-JS interactivity:** Discrete witness states (dark, light, `CVD`, `RGB565`, `C8`, and `INV-GUI-08` modal overlay) switch through native HTML radio inputs and CSS `:checked` rules.

## Routes and Artifacts

| Route | Purpose |
| :--- | :--- |
| `/` | Overview, live verification stage, ships-today matrix, Trinity strip, and featured proof. |
| `/proofs/` | Eight build-time PNG proof specimens, live 20-gate table, and `G13` 44-state theme audit. |
| `/crates/` | Ten bootstrap Rust oracle crates, quickstart snippet, `probes/sbc/main.c` LOC, and `sbc.h` ABI layout. |
| `/docs/` | Filterable documentation hub with rendered `principles/`, `design/`, `specs/`, `adr/`, `features/`, `brand/`, `dossiers/`, `plan/`, and guides. |
| `/brand/` | Live `prangri.toml` swatch studio, contrast proofs, vector marks, and origin story. |
| `/glossary/` | Plain-English index for gates, invariants, tracks, and Trinity prefixes. |
| `/404.html` | Fallback page with navigation links. |

Edge and machine outputs include `_headers`, `_redirects`, `sitemap.xml`, `robots.txt`, `llms.txt`, `llms-full.txt`, `rss.xml`, and `build-manifest.json`.

## Security and Verification Gates

* **Zero client code:** Fail if any `.js`, `.mjs`, or `.wasm` file exists in the output or repository.
* **Strict CSP headers:** Emit `default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'` and `X-Frame-Options: DENY`.
* **Banned HTML checks:** Reject `<script`, `javascript:`, `<iframe`, `<object`, `<embed`, `<applet`, `style="`, and any `on[a-z]+=` attribute.
* **Email protection:** Wrap every `@` in `<!--email_off-->...<!--/email_off-->` across text, inline code, fenced code blocks, and metadata.
* **Governance checks:** Enforce acyclic `plan/` task DAGs, required ASD-STE100 headers in canon directories, and hex anchor parity between `brand/tokens.toml` and `brand/themes/prangri.toml`.
* **Intrinsic image checks:** Read real PNG `IHDR`, JPEG `SOF`, and SVG `viewBox` dimensions. Fail on missing or mismatched `width` and `height` attributes, invalid PNG headers, or single-color blank frames.
* **Asset hygiene:** Copy only `brand/assets/` files. Reject any `brand/drafts/` or `brand/social/` path in the output.
* **Superseded doc policy:** Render `design/gui.md` with a top-of-page banner linking to `/docs/design/renderer/` and `<meta name="robots" content="noindex, follow">`.
* **Byte budgets:** Limit each HTML page to `153,600 B` gzipped, each proof PNG to `100 KiB`, and total output to `12 MiB`.

## Non-Goals

* No client JavaScript, `wasm32` bundles, or external fonts on `prangri.sharbh.dev`.
* No live GPU initialization or hardware timing runs during CI site builds.
* No cross-repo `../../` Cargo dependencies or clones of `SharbhDev/sharbh`.
* No checked-in generated proof PNGs in Git.
* No GitHub Pages mirror in version `0.0.1`.

## Domain Migration Plan

When Prangri moves from `prangri.sharbh.dev` to an independent apex domain:

1. Attach the new domain to Cloudflare Pages project `prangri-web` and verify TLS.
2. Update `--origin` in `.github/workflows/ci.yml`, deploy, and verify canonical URLs.
3. Add a Cloudflare Single Redirect Rule on `sharbh.dev` from `prangri.sharbh.dev` with HTTP `302` for 24 hours, then change to `301`.
4. Omit `includeSubDomains` and `preload` from `Strict-Transport-Security` on `prangri.sharbh.dev`.
