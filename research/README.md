# Prangri Research Corpus

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Corpus
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [Protocol](./protocol.md) | [Synthesis](./synthesis.md) | [Catalog](./catalog.yaml) | [Core Principles](../principles/README.md)

This directory stores verified literature records, source-class verification rules, and synthesis notes that ground **Prangri (`pn`)** architecture, rendering, colorimetry, layout, text handling, and security decisions.

## Contents

| File | Role |
| :--- | :--- |
| [protocol.md](./protocol.md) | Source-class tier rules (`T1`–`T5`), `T0` prohibition, and citation standards. |
| [synthesis.md](./synthesis.md) | Structured summary of the 20 verified literature records mapped to Prangri principles. |
| [catalog.yaml](./catalog.yaml) | Machine-readable YAML catalog of verified DOIs, standards, and upstream repos. |
| [references.bib](./references.bib) | Valid BibTeX entries matching every record in `catalog.yaml`. |
| [receipts.jsonl](./receipts.jsonl) | PRISMA-S verification receipts for papers, standards, and dossier audits. |
| [rendering.md](./rendering.md) | Rendering pipeline brief covering curves, SDF atlases, latency, and ropes. |
| [surfaces.md](./surfaces.md) | Six-surface proportionality brief covering Web failover and TV reachability. |
| [accessibility.md](./accessibility.md) | Accessibility and colorimetry brief covering WCAG, CVD, Oklab, and AccessKit. |
| [security.md](./security.md) | Hostile-boundary UI security brief covering quarantine, BiDi, and CSP. |
| [shulni-abi.md](./shulni-abi.md) | Shulni flat-slab ABI brief covering region arenas and constrained grammars. |

## Core Rule

Never cite unverified memory (`T0`) or commit copyrighted third-party PDF files into Git. Keep local reading caches outside version control in `.srx/research-cache/`.
