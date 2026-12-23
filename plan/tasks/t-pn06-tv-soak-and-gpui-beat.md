<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-06b"
key = "t-pn06-tv-soak-and-gpui-beat"
kind = "task"
title = "Complete 72 h TV soak and W1-W5 gpui graduation benchmarks"
status = "todo"
priority = "p2"
epic = "e-pn06-web-tv-graduation"
depends_on = ["t-pn05-migrate-widgets", "t-pn06-web-bundle-failover"]

[ext]
milestone = "v0.3.0"
```

# Task: Complete TV Soak and gpui Graduation Benchmarks

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Complete `72 h` TV kiosk soak (`VER-SURF-49`/`50`), publish reproducible head-to-head `W1`–`W5` benchmarks against patched `gpui 0.3.x`, and open the Sharbh `P-12` amendment ADR.
