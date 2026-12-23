# Prangri `StranglerSeam` Boundary Specification

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [Renderer Spec](./renderer.md) | [P-05 Seam](../principles/seam.md) | [ADR-0004](../adr/0004-shulni-evolution.md) | [Gates Ledger](../.srx/gates.yaml)

This specification defines the headless `pg-seam` boundary that decouples domain state and Sharbh hosts from concrete UI backends (`gpui`, `pg-render`, `pg-sbc`, or migrated `.sn` modules).

## 1. Core Contracts

| Component | Bound / Invariant | Gate |
| :--- | :--- | :--- |
| `IntentQueue` | Fixed capacity `MAX_INTENT_QUEUE = 256`; rejects overflow with `SeamError::QueueFull`. | `G11-intent-reentrancy` |
| Non-reentrant drain | Rejects nested drain calls fail-closed with `SeamError::ReentrantDrain` and clears drain flag cleanly. | `G11-intent-reentrancy` |
| `FrameArena` | Resets used bytes to `0` after every committed frame. | `W2-keystroke-isolation` |
| `PaneEpochArena` | Bounds active observers across `50` consecutive workspace morphs (`observers == 4`). | `W4-morph-50-zero-leak` |
| `AtlasSlab` | Strict LRU cap prevents unbounded glyph memory growth. | `W4-morph-50-zero-leak` |
| `RingTelemetrySink` | Scrubs secret values before bytes enter the ring (`K-INV-12`). | `P-02` |

## 2. Backend Switching and Rollback

1. Select the active backend explicitly via `SRX_GUI_BACKEND` (`gpui` or `srx-sbc`, expanding to `prangri` after Track A graduation).
2. Preserve `ui-state.v1.json` layout state, active sessions, and sealed Safety Capsules across backend switches (`VER-SURF-29-ui-state`).
3. Keep rollback cost to `<= 1` process restart during every `.sn` module soak period (`P-06`).
4. Never expose `gpui::Entity`, `wgpu::Device`, or raw C11 pointers inside `ViewModel` or `UiIntent`.

## 3. Graduation Gate for Replacing `gpui 0.3.x`

Prangri replaces `gpui 0.3.x` in Sharbh Track A only after clearing:

* Live Metal, Vulkan, and DX12 `W1`–`W4` benchmarks matching or beating `gpui 0.3.x` ([t-pg06-tv-soak-and-gpui-beat](../plan/tasks/t-pg06-tv-soak-and-gpui-beat.md)).
* `< 200 LOC` native OS CJK IME preedit, `1x`-DPI hinting, and `AccessKit` spike ([t-pg04-ime-dpi-spike](../plan/tasks/t-pg04-ime-dpi-spike.md)).
* Real browser `W5` bundle and failover verification ([t-pg06-web-bundle-failover](../plan/tasks/t-pg06-web-bundle-failover.md)).
