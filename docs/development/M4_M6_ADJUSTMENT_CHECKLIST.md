# DevEnv Manager — M4–M6 Adjustment Checklist

- **Status:** Implementation adjustments applied — integrated verification in progress
- **Target branch:** `feature/m6-v1-integration`
- **Last updated:** 2026-11-29
- **Scope:** Consolidated M4–M6 adjustment and verification tracking
- **Related:** [M4–M6 Implementation Findings](M4_M6_IMPLEMENTATION_FINDINGS.md), [M4 Safety ADR](../architecture/ADR-0004-M4-RUNTIME-SWITCHING-SAFETY.md)

## Status vocabulary

- **Open** — not addressed.
- **Fixed** — implementation/documentation changed; verification pending.
- **Verified** — the stated check passed and evidence is recorded.
- **Deferred** — explicitly outside current scope with rationale.

A checked implementation item is not automatically verified. Local working-tree results are not evidence for the GitHub branch commit until the corresponding source is published and the tested SHA is recorded.

## Package A — M4 Runtime Switching

### Source, API, and scope
- [x] **M4-01** Literal escape sequence corrected; follow-up source scan completed.
- [ ] **M4-02** Windows API types/imports and target-specific compilation — Windows verification pending.
- [x] **M4-03** Fixed runtime probe validates version output and PATH-based resolution.
- [x] **M4-04** Process scope isolated from User ownership state.
- [x] **M4-05** Backend validates selected executable against M2/M3 inventory.
- [x] **M4-06** Registry type and UTF-16 data validation implemented.
- [ ] **M4-07** Windows environment-change notification behavior — manual verification pending.

### Ownership, writes, and recovery
- [x] **M4-08** User PATH re-read immediately before apply.
- [x] **M4-09** Guarded recovery for registry/state partial failure.
- [x] **M4-10** Rollback reconciliation after state-write failure.
- [x] **M4-11** In-process lock plus per-session named Windows mutex; 30-second timeout and abandoned-mutex state revalidation. Windows multi-instance behavior remains unverified.
- [x] **M4-12** Fail-closed ownership integrity semantics; SHA-256 described as corruption detection, not authentication.
- [x] **M4-13** Rollback compares exact written PATH value and registry type; external change blocks rollback.
- [x] **M4-14** Audit path redaction.
- [x] **M4-15** Audit retention capped at 20 records.

### Process/User behavior and UI
- [x] **M4-16** Process scope accurately described as DEM child-process/fixed-probe only.
- [x] **M4-17** Persistent User value read-back separated from effective child-process verification.
- [x] **M4-18** Rollback affordance gated by eligible User operation.
- [x] **M4-19** Stale operation state reset/invalidation implemented.
- [x] **M4-20** Partial failure and verification states communicated separately.

## Package B — M5 Requirement Inspector

### Bounded inspection and parser safety
- [x] **M5-01** Streaming per-file (1 MiB) and aggregate (4 MiB) byte limits; Windows handle/reparse-point checks implemented. Windows race behavior pending.
- [ ] **M5-02** Full malformed/invalid UTF-8/unreadable-file fixture coverage — incomplete.
- [x] **M5-03** XML DTD rejection and non-resolving parser path implemented; Windows/parser verification pending.
- [x] **M5-04** Maximum 32 findings enforced.
- [x] **M5-05** Manual folder selection, approved root-level metadata only, read-only behavior.

### Ecosystem semantics
- [x] **M5-06** Node metadata sources and conflict grouping implemented; broader fixture coverage pending.
- [x] **M5-07** Composer constraints handled conservatively; unsupported compatibility remains Unknown.
- [x] **M5-08** Rust MSRV and toolchain channel kept separate.
- [ ] **M5-09** Java legacy version comparison requires correction/verification: legacy inventory versions such as `1.8.0_441` must be compared using Java-specific major-version handling before generic semver normalization.
- [x] **M5-10** Maven dotted property extraction implemented; broader fixture coverage pending.
- [x] **M5-11** Logical requirement conflict grouping implemented for supported sources.
- [x] **M5-12** Unsupported/ambiguous constraints remain Unknown.
- [x] **M5-13** Empty, Unknown, Satisfied, Missing, and Incompatible semantics use bounded inventory evidence.

### Fixture coverage
- [ ] **M5-14** Boundary fixtures for malformed/empty/missing/invalid UTF-8/oversized/aggregate overflow/32+ findings/unreadable and concurrent mutation — incomplete.
- [ ] **M5-15** Broader valid/invalid/unsupported/legacy/conflicting fixtures across Node, Composer, Rust, Java/Maven — incomplete.
- [ ] **M5-16** Conservative outcome regression coverage across the full source matrix — incomplete.

## Package C — M6 Integration and UX

- [x] **M6-01** Shared frontend inventory request cache for Environment/Runtime; Requirements uses backend inventory snapshot.
- [x] **M6-02** Loading/error/empty states implemented; integrated regression coverage pending.
- [x] **M6-03** Apply/rollback invalidates inventory snapshots and frontend cache.
- [x] **M6-04** Tauri commands registered and frontend invoke wiring implemented; full command integration verification pending.
- [x] **M6-05** Rollback shown only when eligible operation exists.
- [x] **M6-06** Operation state reset implemented.
- [x] **M6-07** Persistence and effective runtime verification wording separated.
- [x] **M6-08** Requirement status tones/labels distinguish outcomes.
- [x] **M6-09** Partial/unsupported states surfaced; full UX regression pending.
- [x] **M6-10** Empty metadata distinguished from bounded-inventory absence.
- [x] **M6-11** Repository Inventory and Worklist remain excluded from v1 navigation.
- [ ] **M6-12** Keyboard/accessibility verification.
- [ ] **M6-13** Minimum/narrow-window layout verification.
- [ ] **M6-14** Cross-feature regression for empty, partial, refreshed, and multi-version inventory.

## Package D — Verification record

### Local working-tree checks reported on 2026-11-29

The user ran these checks against the local working tree (not the GitHub branch commit):

| Check | Result |
|---|---|
| `cargo test --manifest-path .\\src-tauri\\Cargo.toml` | 40 passed, 0 failed, 2 ignored |
| `npm run typecheck` | Passed |
| `npm test` | 3 test files passed; 7 tests passed |
| `npm run lint` | Passed |
| `npm run build` | Passed |
| `npm install` / audit | 157 packages audited; 0 vulnerabilities |

Two Rust helper tests were ignored in the normal run: `nonzero_exit_child_helper` and `timeout_child_helper`. The above results are user-reported local evidence; they are not independently rerun here and are not bound to a published GitHub commit SHA.

### Still required
- [ ] Fix and test Java legacy inventory comparison (M5-09).
- [ ] Complete parser fixture gaps (M5-02, M5-14–M5-16).
- [ ] Run Windows-specific tests: registry values/notifications, mutex contention and abandoned mutex, atomic state replacement, COM picker lifecycle, PATH apply/rollback, external-change conflict, recovery/failure injection, and reparse-point race.
- [ ] Verify M6 command integration, accessibility, narrow-window layout, and cross-feature regression.
- [ ] Review the complete source diff against the accepted specifications and ADRs.
- [ ] Record exact tested source commit SHA after source changes are published; rerun affected checks if that SHA changes.
- [ ] Obtain explicit user acceptance before merge/closeout.

## Definition of Done

M4–M6 are ready for acceptance only when all material findings are fixed or explicitly deferred, required automated and Windows checks pass, evidence is recorded against the exact source SHA, documentation matches implementation, and user acceptance is obtained. No merge is authorized by this checklist.
