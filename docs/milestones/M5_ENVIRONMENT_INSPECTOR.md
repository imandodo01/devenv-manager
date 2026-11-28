# M5 — Requirement Inspector

**Status:** Implementation in progress (code prepared for integrated verification) | **Dependencies:** M2/M3 local capability contract and approved metadata matrix

## Approved product input decision

The user manually selects one project folder through a folder picker. M5 does not discover repositories across disks, register repositories, or depend on a persistent repository catalog. Repository Inventory is deferred beyond v1.

## Design authority

See [M5 v1 Metadata Support Matrix](M5_METADATA_SUPPORT_MATRIX.md). The metadata matrix and parser limits are accepted.

## Scope

- Inspect only approved metadata files at the selected folder root.
- Parse bounded, read-only metadata without executing project scripts or build files.
- Preserve source file, field, raw value, and parsed interpretation.
- Compare supported requirements with M2/M3 local capabilities.
- Distinguish Satisfied, Missing, Incompatible, and Unknown.
- Report conflicts and unsupported syntax as Unknown rather than guessing.

## Proposed initial ecosystems

Node.js, PHP, Rust, and Java, limited to the exact files/fields in the support matrix. Python is deferred because it is outside the accepted M2/M3 inventory matrix.

## Non-goals

- Automatic disk/repository discovery, repository registration, or persistent repository inventory.
- Worklist or task management.
- Network access, dependency resolution, package installation, or repository modification.
- Executing project scripts, package managers, build tools, or Gradle DSL.
- Claiming compatibility where metadata or local capability is unknown.

## Acceptance criteria

- [ ] Explicit folder selection through a native folder picker.
- [ ] Approved metadata matrix and parser limits.
- [ ] Bounded UTF-8-aware read-only parsing; no code execution.
- [ ] Source attribution and raw values retained.
- [ ] Satisfied/Missing/Incompatible/Unknown are distinct.
- [ ] Tests cover malformed, missing, oversized, unsupported, conflicting, and range cases.
- [ ] No project or machine files modified.
- [ ] Windows verification and user acceptance recorded.


## Implementation notes

- Added bounded root-only metadata inspection for the accepted JSON, TOML, and XML sources.
- Added a native Windows folder picker using the Windows file dialog COM interface; no shell command or project code is executed.
- Added the Requirements page and Tauri command registration.
- The current parser preserves raw declarations and conservative interpretations. Full comparison against M2/M3 installations, parser edge-case coverage, and Windows folder-picker behavior remain part of the integrated adjustment/verification work.
- Automated tests, build, lint, and manual Windows checks are intentionally deferred until M4–M6 code preparation is complete.
