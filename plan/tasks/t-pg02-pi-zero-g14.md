<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pg-t-02a"
key = "t-pg02-pi-zero-g14"
kind = "task"
title = "Measure srx-sbc G14 RSS and CPU on Pi Zero 2 W"
status = "todo"
priority = "p0"
epic = "e-pg02-sbc-hardware"
depends_on = ["t-pg01-pg-diff-gates"]

[ext]
milestone = "v0.1.0"
```

# Task: Measure srx-sbc G14 RSS and CPU on Pi Zero 2 W

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Planned
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Capture `Measured` idle `VmRSS <= 32 MiB` (`<= 24 MiB` probe), `0` periodic idle timers over `60 s`, `< 0.5%` dormant CPU, and `<= 5%` CPU at `30 Hz` flood on a physical `512 MiB` Raspberry Pi Zero 2 W.
