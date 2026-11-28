# M4–M6 Implementation Findings Log

- **Status:** Active — implementation phase
- **Branch:** `feature/m6-v1-integration` (sequential M4–M6 implementation); integration branch remains `feature/v1-design-finalization`
- **Verification policy:** Do not run formal tests until M4, M5, and M6 implementation batches are complete. Record findings here; resolve them in the adjustment pass after full verification.

## Decisions locked for this implementation

- M4 supports Process and current User scopes only. Machine scope and elevation are excluded.
- User PATH changes require an exact preview and fresh explicit confirmation.
- DEM may remove only PATH entries represented in a valid, integrity-checked ownership record.
- Ownership and audit data live under the DEM-owned `%LOCALAPPDATA%` directory. Audit is capped at 20 operations.
- Rollback must compare the current User PATH to the exact value written by DEM and refuse to overwrite external changes.
- M5 reads only named metadata files at the manually selected folder root. No recursion, scripts, network, dependency resolution, or project writes.
- M5 limits: 1 MiB/file, 4 MiB total, 32 findings, UTF-8 only, safe XML parsing, conservative constraint interpretation.
- M5 does not persist folder history.
- M6 removes Repository Inventory and Worklist from the v1 navigation.

## Findings

| ID | Area | Finding | Action | Status |
|---|---|---|---|---|
| F-001 | M4 / Process scope | Current app has no general child-process launcher. | Runtime page uses a fixed-argument probe with a constructed child PATH and explicitly states that parent/unrelated processes are unchanged. A general-purpose launcher remains outside current UI capability. | Partially addressed |
| F-002 | M4 / User scope | PATH registry value may be REG_SZ or REG_EXPAND_SZ. | Raw registry value read/write preserves the returned type and verifies read-back; Windows verification remains pending. | Implemented in code; unverified |
| F-003 | M4 / Ownership | Ownership state must fail closed. | Versioned JSON envelope and SHA-256 integrity checks added; missing state is accepted only as first-use state. Corruption cases remain untested. | Implemented in code; unverified |
| F-004 | M4 / Atomic state | Windows replacement semantics differ from POSIX rename semantics. | State replacement uses MoveFileExW with replace-existing and write-through flags. Windows behavior remains unverified. | Implemented in code; unverified |
| F-005 | M5 / Folder picker | Current Tauri app has no dialog plugin or native folder-picker command. | Added a Windows COM IFileOpenDialog picker configured for folders and filesystem paths. Runtime behavior and cancellation handling remain unverified. | Implemented in code; unverified |
| F-006 | M5 / Parsers | The accepted source matrix includes JSON, TOML, and XML with conservative range interpretation. | Added bounded JSON/TOML/XML extraction, basic semver comparison against M2/M3 inventory, static Maven property lookup, and parser boundary unit cases. Constraint edge cases and full source matrix remain unverified. | Partially implemented; unverified |
| F-007 | M6 / Navigation | Runtime and Requirements routes needed functional pages and command wiring. | Added both pages, registered Tauri commands, and connected them in App routing. | Implemented in code; unverified |
| F-008 | M6 / UX | Existing placeholder component still referenced deferred Repository Inventory and Worklist concepts. | Removed the obsolete placeholder page and revised Overview and README v1 messaging. | Addressed in code; unverified |

## Adjustment pass

To be populated after the complete M4–M6 verification run. Do not mark findings resolved without a code change or evidence-backed disposition.


## M4 code preparation checkpoint

- Branch: `feature/m4-runtime-switching`
- Added backend state/registry operations, Tauri command registration, and Runtime Switching UI.
- No tests, build, lint, or manual Windows checks have been run by design; the verification phase is deferred until M4–M6 code preparation is complete.
- Remaining M4 work includes reviewing state-write failure recovery, registry type conversion, environment-change notification behavior, and the exact Process-scope launch contract during the integrated adjustment pass.


## M5 code preparation checkpoint

- Added bounded root-only metadata reads for package.json, .nvmrc, .node-version, composer.json, Cargo.toml, rust-toolchain.toml, and pom.xml.
- Added a native Windows folder picker via COM and a Requirements page.
- Added initial compatibility comparison against M2/M3 inventory and parser boundary unit cases. Remaining work includes range/parser edge cases, duplicate/conflict behavior across all supported ecosystems, and integration corrections.
- No build, lint, automated tests, or Windows manual checks have been run; these remain deferred until M4–M6 implementation is complete.


## M6 integration checkpoint

- Created the sequential `feature/m6-v1-integration` branch from the M5 implementation branch.
- Updated Overview to describe the v1 workflows and explicit exclusions.
- Removed the obsolete placeholder page containing deferred Repository Inventory and Worklist concepts.
- Registered M4 and M5 commands and connected their pages through the existing application routes.
- M4–M6 automated tests, frontend checks, Rust checks, and Windows end-to-end verification remain intentionally unrun until code preparation is complete.
