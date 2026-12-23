# Rendering Pipeline Research Brief

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Brief
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [Catalog](./catalog.yaml) | [BibTeX](./references.bib) | [Renderer Spec](../specs/renderer.md) | [P-07 Frugality](../principles/frugality.md)

This brief maps verified computer-graphics literature to **Prangri (`pn`)** rendering choices across `pn-render`, `pn-sbc`, and `wave2/render/`.

## Key Findings

* **Closed vector primitives:** [Loop & Blinn (2005)](https://doi.org/10.1145/1073204.1073303) (`T1`) show that quadratic and cubic curves render directly inside fragment shaders without heavy CPU tessellation.
* **Compact glyph atlases:** [Green (2007)](https://doi.org/10.1145/1281500.1281665) (`T1`) establishes signed distance fields for crisp scaled shapes and monochrome glyph caches (`AtlasSlab`).
* **Interactive latency budgets:** [Engelbart & English (1968)](https://doi.org/10.1145/1476589.1476628) (`T1`) and [Card et al. (1991)](https://doi.org/10.1145/108844.108874) (`T1`) ground Prangri's `W2` dirty-pane isolation and sub-`100 ms` feedback targets.
* **Rope-backed virtual viewports:** [Boehm, Atkinson & Plass (1995)](https://doi.org/10.1002/spe.4380251203) (`T1`) justify pull-based `50k`-line scrolling (`W3`) instead of pushing full buffers into layout trees.

## Operational Limits

Pure-CPU software proofs (`pn-diff`, `srx-sbc`) verify pixel correctness and dirty-rect bounds, not live GPU shader timing. Real Metal, Vulkan, and DX12 `W1`–`W4` numbers stay tagged `Target` in [DEFERRED.md](../DEFERRED.md).
