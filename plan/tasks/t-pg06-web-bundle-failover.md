<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pg-t-06a"
key = "t-pg06-web-bundle-failover"
kind = "task"
title = "Measure browser <= 2.0 MiB Web bundle and GPUDevice.lost failover"
status = "todo"
priority = "p2"
epic = "e-pg06-web-tv-graduation"
depends_on = ["t-pg03-sn-prereq-3"]

[ext]
milestone = "v0.3.0"
```

# Task: Measure Browser Web Bundle and GPUDevice.lost Failover

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Measure real `wasm32` gzip size (`<= 2.0 MiB`), native DOM `Cmd+F`/IME/ARIA, and `<= 1.5 s` `WebGPU`-to-`Canvas2D` failover across Chromium, Firefox, and Safari.
