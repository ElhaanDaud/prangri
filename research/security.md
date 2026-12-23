# Hostile-Boundary UI Security Research Brief

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Brief
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [Catalog](./catalog.yaml) | [P-02 Confinement](../principles/confinement.md) | [P-03 Capsules](../principles/capsules.md) | [Web Spec](../specs/web.md)

This brief grounds Prangri's fail-closed input quarantine, overlay occlusion, and Web CSP airlock rules across `pn-platform`, `pn-core`, and `pn-web`.

## Key Findings

* **Complete mediation and least privilege:** [Saltzer & Schroeder (1975)](https://doi.org/10.1109/PROC.1975.9939) (`T1`) anchor `INV-GUI-02` clipboard quarantine, `INV-GUI-08` unoccludable `SafetyModal` dominance, and strict `#![forbid(unsafe_code)]` crate isolation.
* **Bidirectional text spoofing:** [Unicode UAX #9](https://unicode.org/reports/tr9/) (`T2`) shows how override characters reorder displayed code visually, motivating sanitization before widgets render untrusted text.
* **Direct human control:** [Shneiderman (1983)](https://doi.org/10.1109/MC.1983.1654471) (`T1`) supports unambiguous, non-color risk sigils (`[LOW]`, `[MED]`, `[HIGH]`, `[BLKD]`) and explicit confirmation actions.
* **Web origin isolation:** [W3C WebGPU](https://www.w3.org/TR/webgpu/) (`T2`) pairs with `COOP`/`COEP` headers (`SRX-WEB-E01`..`E05`) and Document/Worker CSP separation (`VER-SURF-67`).

## Operational Limits

Unit tests cover known attack classes (SVG paste, bracketed paste escapes, CSP drift), while continuous property fuzzing starts with the new `fuzz/` harness targets.
