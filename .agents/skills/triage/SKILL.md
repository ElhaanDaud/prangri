---
name: triage
description: Triage failing Rust, wave2 C11 UBSan, pn-site, or gate checks into plan tasks.
---

Read the exact failing test output, C11 diagnostic, or GitHub Actions workflow log.
Classify the defect as `OracleDrift`, `AbiMismatch`, `SteViolation`, `BudgetExceeded`, `CspLeak`, or `HardwarePending`.
Link each actionable defect to a `plan/tasks/` item and its affected `.srx/gates.yaml` gate ID.
Record deferred items in `DEFERRED.md` with an explicit exit criterion and owner task.
