# M4–M6 Implementation Findings Log

- **Status:** Adjustment implementation applied — integrated verification pending
- **Branch:** `feature/m6-v1-integration`
- **Last updated:** 2026-11-29

## Decisions locked for this implementation

- M4 supports Process and current User scopes only; Machine scope/elevation are excluded.
- User PATH changes require exact preview and fresh explicit confirmation.
- DEM may remove only entries represented in a valid integrity-checked ownership record.
- Ownership and audit data live under the DEM-owned `%LOCALAPPDATA%\DevEnvManager` directory; audit is capped at 20 records.
- Rollback compares current User PATH with the exact value DEM wrote and refuses to overwrite external changes.
- M5 reads only approved metadata files at a manually selected folder root; no recursion, scripts, network, dependency resolution, or project writes.
- M5 limits: 1 MiB/file, 4 MiB aggregate, 32 findings, UTF-8 only, safe XML parsing, conservative constraint interpretation.
- M5 does not persist folder history.
- M6 excludes Repository Inventory and Worklist from v1 navigation.

## Adjustment findings

| ID | Finding / adjustment | Current disposition |
|---|---|---|
| A-001 | Process preview/probe must not read or mutate User ownership state. | Fixed in local source; user tests reported, integrated behavior pending. |
| A-002 | Backend must validate selected executable against M2/M3 inventory. | Fixed in local source; Windows verification pending. |
| A-003 | User PATH registry type and UTF-16 structure require strict validation. | Fixed in local source; Windows verification pending. |
| A-004 | Serialize User apply/rollback across processes and protect against races. | In-process lock plus per-session named Windows mutex (30-second wait) implemented; contention and abandoned-mutex tests pending. |
| A-005 | Apply/rollback partial failures require guarded reconciliation. | Fixed in local source; failure-injection tests pending. |
| A-006 | Audit paths must be redacted while retaining schema integrity. | Fixed in local source; migration/retention verification pending. |
| A-007 | Runtime probe must resolve by executable filename through child PATH and validate version output. | Fixed in local source; Windows runtime verification pending. |
| A-008 | Successful recovery writes must broadcast environment-change notification. | Fixed in local source; Windows notification behavior pending. |
| A-009 | Ambiguous multi-runtime selection. | Not implemented by design: ADR-0004 rejects ambiguous candidates; do not weaken this restriction without a deliberate ADR change. |
| B-001 | Enforce bounded streaming reads and safe Windows handle/reparse-point behavior. | Fixed in local source; Windows reparse-point race verification pending. |
| B-002 | Composer constraints must not be treated as generic SemVer. | Fixed conservatively; compatibility remains Unknown where unsupported. |
| B-003 | Maven dotted properties and Java legacy numbering. | Extraction/helper handling implemented, but Java inventory comparison has a remaining defect described below. |
| B-004 | Group conflicts by logical requirement. | Node declarations grouped; Java release/source/target remain distinct. Broader fixtures pending. |
| B-005 | Distinguish Satisfied, Incompatible, Missing-in-bounded-inventory, and Unknown. | Snapshot-based comparison tests reported in local suite; broader ecosystem fixtures pending. |
| C-001 | Avoid inconsistent repeated inventory scans across Environment/Runtime/Requirements. | Shared frontend request cache and backend snapshot invalidation implemented; regression verification pending. |
| C-002 | Rollback affordance must reflect actual eligibility. | Eligibility command/UI gating implemented; conflict explanation remains a UX gap. |

## Open review findings

### P1 — Java legacy inventory comparison

The generic inventory version normalization path may reject Java versions such as `1.8.0_441` before the Java-specific major-version helper is applied. This can yield Unknown even when the inventory contains a compatible Java 8 runtime. Correct the comparison order: apply Java-specific major-version interpretation first, then use generic normalization only where appropriate. Add an integration-level comparison test using an inventory candidate with a legacy version string such as `1.8.0_441`.

### P2 — Rollback conflict explanation

The backend currently exposes rollback availability as a boolean. When external User PATH changes cause rollback to be unavailable, the UI can hide the action without explaining the conflict. Preserve the safety guard; consider a structured, non-sensitive status/reason so the UI can explain that external changes prevent rollback. Do not automatically restore or overwrite PATH.

### Additional coverage gaps

- Full M5 boundary and ecosystem fixture matrix is incomplete, including missing/empty/malformed/unreadable metadata, invalid UTF-8, aggregate limits, 32-finding cap, deterministic concurrent mutation, and all ecosystem conflict combinations.
- Windows-specific behavior has not yet been demonstrated: named mutex contention/abandonment, registry notification, atomic state replacement, COM folder picker lifecycle, User PATH apply/rollback and external conflict, failure recovery, and reparse-point race.
- M6 keyboard/accessibility, narrow-window layout, command integration, and cross-feature regression remain to be verified.

## User-reported local verification — 2026-11-29

The user reports the following commands were run against the local working tree:

- Rust: 40 passed, 0 failed, 2 ignored; doc-tests 0.
- TypeScript typecheck: passed.
- Frontend tests: 3 files passed, 7 tests passed.
- Lint: passed.
- Production build: passed.
- npm audit: 157 packages audited, 0 vulnerabilities.

The ignored Rust helper tests were `nonzero_exit_child_helper` and `timeout_child_helper`. These are local working-tree results, not independently reproduced here and not evidence for the current GitHub branch commit. Re-run affected checks after the Java correction and bind final verification to the exact source SHA.

## Earlier implementation checkpoints

- M4 added backend state/registry operations, Tauri command registration, and Runtime Switching UI.
- M5 added bounded root-only metadata inspection for package.json, .nvmrc, .node-version, composer.json, Cargo.toml, rust-toolchain.toml, and pom.xml, plus a native Windows folder picker.
- M6 connected Runtime and Requirements pages, removed deferred Repository Inventory/Worklist placeholders, and revised Overview v1 messaging.

Do not mark findings Verified without corresponding automated or Windows evidence. Do not merge or close the milestones without explicit user acceptance.
