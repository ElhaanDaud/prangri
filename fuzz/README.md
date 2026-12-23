# Prangri Fuzzing Harnesses

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9

This out-of-workspace crate hosts five `cargo-fuzz` (`libfuzzer-sys`) targets exercising Prangri's hostile-input parsers and policy checks without adding dependencies to the core workspace.

## Targets

| Target | Entry Point | Boundary Exercised |
| :--- | :--- | :--- |
| `clipboard_quarantine` | `fuzz_targets/clipboard_quarantine.rs` | `pn_platform::quarantine_clipboard` (`INV-GUI-02`) |
| `ppm_decode` | `fuzz_targets/ppm_decode.rs` | `pn_diff::decode_ppm` (`P6` PPM parser) |
| `ui_state_json` | `fuzz_targets/ui_state_json.rs` | `pn_platform::decode_ui_state_json` (`VER-SURF-29`) |
| `text_offsets` | `fuzz_targets/text_offsets.rs` | `pn_layout` UTF-8/UTF-16 offsets and line classifier (`VER-SURF-36`) |
| `web_policy` | `fuzz_targets/web_policy.rs` | `pn_web` pairing ticket, relay dial, and Worker CSP (`VER-SURF-67`) |

## Usage

```sh
cargo +nightly fuzz run --fuzz-dir fuzz clipboard_quarantine -- -max_total_time=60
```
