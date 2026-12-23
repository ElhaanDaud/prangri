# Prangri Literature Verification Protocol

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [Research Corpus](./README.md) | [Catalog](./catalog.yaml) | [P-04 Determinism](../principles/determinism.md)

This protocol defines which evidence tiers may justify normative rules in Prangri specifications, principles, and design documents.

## 1. Evidence Tiers

| Tier | Description | Example |
| :--- | :--- | :--- |
| **`T1`** | Peer-reviewed archival journal or flagship conference paper with DOI. | ACM SIGGRAPH, TOG, TOCHI, CHI, IEEE TVCG, TSE, SIAM. |
| **`T2`** | Published formal technical standard or specification. | W3C WCAG 2.1, W3C WebGPU, Unicode UAX #9 and UAX #29. |
| **`T3`** | Authoritative technical monograph or primary colorimetry/algorithm reference. | Ottosson Oklab specification. |
| **`T4`** | Reproducible benchmark report or vendor engineering whitepaper with stated methodology. | Hardware power and SRAM logs. |
| **`T5`** | Primary upstream open-source repository or official API documentation. | AccessKit, Zed `gpui`. |
| **`T0`** | Unverified model memory, hearsay, or anonymous blog claims. | **Forbidden** for normative citations. |

## 2. Citation Rules

1. Record every cited work inside `research/catalog.yaml` with `id`, `tier`, `title`, `authors`, `year`, `venue`, `identifier`, `url`, and `supports`.
2. Write every arXiv reference as a clickable Markdown link to `https://arxiv.org/abs/<id>`. Never write plain arXiv IDs.
3. Pair supporting literature with counter-evidence or operational limits in every principle citation table.
4. Separate `Target` budgets from `Measured (<hardware>, <command>)` results (`P-04`).
5. Never commit copyrighted PDF files, paywalled text dumps, or official ASD-STE100 dictionary files.
