# Six-Surface Proportionality Research Brief

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Brief
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [Catalog](./catalog.yaml) | [Web Spec](../specs/web.md) | [Landscape](../design/landscape.md) | [P-08 Surfaces](../principles/surfaces.md)

This brief grounds Prangri's decision to match rendering technology to each of the six surfaces (`Desktop`, `Web`, `Mobile`, `Tablet`, `TV`, `512 MiB SBC`).

## Key Findings

* **Semantic separation outlives graphics APIs:** [Myers, Hudson & Pausch (2000)](https://doi.org/10.1145/344949.344959) (`T1`) and [Parnas (1972)](https://doi.org/10.1145/361598.361623) (`T1`) validate `StranglerSeam` (`pn-seam`) decoupling domain state from concrete backends.
* **Browser failover requirement:** [W3C WebGPU](https://www.w3.org/TR/webgpu/) (`T2`) specifies explicit `GPUDevice.lost` events, justifying `WebGpuFailoverMachine` latching `Canvas2D` (`W5`).
* **TV kiosk graph safety:** [Tarjan (1972)](https://doi.org/10.1137/0201010) (`T1`) yields linear-time strongly connected component checks (`VER-SURF-50`) preventing D-pad dead ends on `10-foot` grids.
* **Hybrid ADE viability:** [Zed `gpui`](https://github.com/zed-industries/zed) (`T5`) proves permissive Rust `120 Hz` desktop editors work while illustrating why thin Web and SBC need separate backends.

## Operational Limits

Browser bundle compression (`<= 2.0 MiB` gzip target) and `72 h` Smart TV RSS slope checks still require live device runs tracked under `PG-DEF-007` and `PG-DEF-008`.
