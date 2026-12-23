# Changelog Fragments

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9

Parallel workers avoid direct edits to `CHANGELOG.md`. Add one flat fragment file under `CHANGELOG.d/` for each change.

## File Name Rule

Name each fragment `YYYYMMDD-<slug>.md` using lowercase ASCII letters, digits, and hyphens.

## Fragment Format

```markdown
### Added

* Add one concise ASD-STE100 sentence that describes the change.
```

Allowed section headings are `### Added`, `### Changed`, `### Fixed`, `### Removed`, and `### Security`.

## Validation

* Run `cargo xtask changelog check` to verify `CHANGELOG.md`, fragment names, allowed headings, and zero conflict markers.
