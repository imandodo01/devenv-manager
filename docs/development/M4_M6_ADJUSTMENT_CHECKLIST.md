# DevEnv Manager — M4–M6 Adjustment Checklist

- **Status:** Planned — static review and correction pass
- **Target branch:** `feature/m6-v1-integration`
- **Scope:** Consolidated adjustment work before the integrated verification stages
- **Source of truth:** This checklist and the implementation findings log in this repository
- **Related:** [M4–M6 Implementation Findings](M4_M6_IMPLEMENTATION_FINDINGS.md), [M4 Safety ADR](../architecture/ADR-0004-M4-RUNTIME-SWITCHING-SAFETY.md), [M5 milestone](../milestones/M5_ENVIRONMENT_INSPECTOR.md), [M6 integration](../milestones/M6_INTEGRATION.md)

## Purpose and sequencing

This checklist captures the agreed work discovered during the M4–M6 static review. Complete the adjustment packages in order:

1. **A — M4 Runtime Switching correctness and safety**
2. **B — M5 Requirement Inspector parsing and compatibility**
3. **C — M6 integration and user experience**
4. **D — Consolidated verification and acceptance**

Do not begin formal build or test execution until the static review and required code adjustments in A–C are complete, unless a narrowly targeted check is necessary to resolve a material uncertainty or safety concern.

M4–M6 remain implementation-in-progress until the applicable verification evidence and user acceptance are recorded. A code change alone does not make a finding verified or a milestone accepted.

## Status vocabulary

Use these statuses consistently:

- **Open** — identified and not yet addressed.
- **In Progress** — an adjustment is being implemented.
- **Fixed** — code or documentation has been changed; verification is still pending.
- **Verified** — the relevant check or scenario passed and evidence is recorded.
- **Deferred** — explicitly outside the current scope or postponed with rationale.

Do not use **Fixed** and **Verified** interchangeably.

---

## Package A — M4 Runtime Switching

### A1. Source and API correctness

- [ ] **M4-01 — Literal escape sequence in Rust source:** inspect and remove the confirmed literal `\\n` before `normalized_entry` in `runtime_switching.rs`; scan both M4 and M5 Rust files for accidental literal escape sequences.
- [ ] **M4-02 — Windows API types/imports:** verify the `SendMessageTimeoutW` call, required `WPARAM`/`LPARAM` types, imports, feature flags, and target-specific compilation.
- [ ] **M4-03 — Runtime probe contract:** reconcile the implementation with ADR-0004. A zero exit code alone is not sufficient; capture and validate the fixed version-query result, and ensure the probe demonstrates the intended PATH-resolution behavior rather than merely invoking an absolute executable path.
- [ ] **M4-04 — Scope isolation:** ensure Process preview/probe does not depend on User ownership state and does not apply User-scope cleanup or ownership rules to Process PATH.
- [ ] **M4-05 — Backend trust boundary:** validate that the selected executable is an eligible M2/M3 inventory candidate on the backend; do not trust a frontend-supplied arbitrary path.
- [ ] **M4-06 — Registry value handling:** validate registry type and UTF-16 data before parsing/writing; reject malformed or unsupported values instead of silently normalizing or truncating them.
- [ ] **M4-07 — Windows behavior:** verify environment-change notification behavior and correct Windows API usage.

### A2. Ownership, writes, and recovery safety

- [ ] **M4-08 — Apply race protection:** re-read and compare the current User PATH immediately before writing so an external change between preview and apply is not silently overwritten.
- [ ] **M4-09 — Registry/state partial failure:** define and implement safe recovery if the registry write succeeds but ownership-state persistence fails; read back actual state before deciding recovery.
- [ ] **M4-10 — Rollback partial failure:** handle the case where registry restoration succeeds but ownership-state update fails; retain enough evidence to recover safely.
- [ ] **M4-11 — Concurrent operations:** prevent overlapping apply/rollback operations from racing over the ownership record or User PATH; use the smallest adequate single-writer protection.
- [ ] **M4-12 — Ownership integrity semantics:** retain fail-closed behavior for missing/corrupt/inconsistent ownership state. Describe SHA-256 as integrity checking, not protection against a malicious local actor.
- [ ] **M4-13 — Exact rollback guard:** confirm rollback compares both the current User PATH value and registry type against the exact state DEM wrote, and refuses on external modification.
- [ ] **M4-14 — Audit redaction:** remove full executable paths or other unnecessary identifying details from audit records; retain only the approved redacted summary and required runtime identity.
- [ ] **M4-15 — Audit retention:** verify the 20-operation cap and ensure failure paths do not leave unbounded or misleading records.

### A3. Process/User behavior and UI

- [ ] **M4-16 — Process semantics:** make it explicit that Process scope applies only to DEM-launched child processes/fixed probes; it cannot modify the parent terminal or unrelated processes. Do not imply a general-purpose launcher exists if it does not.
- [ ] **M4-17 — Persistence vs effective verification:** report User registry read-back and fresh-process runtime-resolution verification as separate outcomes.
- [ ] **M4-18 — Rollback availability:** show rollback only when a valid eligible User-scope operation exists; keep fresh confirmation and conflict behavior.
- [ ] **M4-19 — Stale UI state:** clear or invalidate old preview/operation results when target, scope, or a new operation changes; show actionable loading and error states.
- [ ] **M4-20 — Failure recovery UX:** communicate partial writes, verification failure, rollback eligibility, and conflicts without implying success.

**Package A exit criteria:** source/API issues are corrected; Process and User scopes are isolated; backend candidate validation, exact preview/apply checks, safe write recovery, conflict-safe rollback, bounded redacted audit, and truthful verification states are implemented and documented.

---

## Package B — M5 Requirement Inspector

### B1. Bounded file inspection

- [ ] **M5-01 — Enforce read bounds:** ensure the 1 MiB per-file and 4 MiB aggregate limits are enforced while reading, not only through a pre-read metadata size check; handle file growth/TOCTOU safely.
- [ ] **M5-02 — UTF-8 and parse failures:** verify invalid UTF-8 and malformed metadata produce the specified conservative status without panics or misleading partial success.
- [ ] **M5-03 — XML safety:** verify DTD, external entity, and network resolution remain disabled for every XML parsing path.
- [ ] **M5-04 — Finding cap:** enforce the maximum of 32 findings deterministically, including duplicate and conflict cases.
- [ ] **M5-05 — Read-only/root-only contract:** confirm only approved metadata files at the manually selected folder root are read; no recursion, scripts, network, dependency resolution, or project writes.

### B2. Ecosystem parsers and compatibility semantics

- [ ] **M5-06 — Node.js sources:** validate `package.json` `engines.node`, `.nvmrc`, and `.node-version`; define behavior for aliases, unsupported range syntax, and conflicting source values.
- [ ] **M5-07 — PHP/Composer semantics:** verify Composer constraint handling against its actual supported syntax. Do not treat Composer constraints as generic semver unless the supported subset is explicitly and correctly mapped; preserve `require.php` and `config.platform.php` as separate requirements.
- [ ] **M5-08 — Rust semantics:** keep `package.rust-version` (MSRV) separate from `rust-toolchain.toml` channel selection; do not compare a channel label as if it were a semver requirement.
- [ ] **M5-09 — Java version semantics:** handle legacy versions such as `1.8` correctly; do not compare Java versions by naïvely extracting only the first numeric component.
- [ ] **M5-10 — Maven XML extraction:** correctly resolve supported `maven.compiler.release`, `maven.compiler.source`, and `maven.compiler.target` properties, including standard XML property structure and dotted property names.
- [ ] **M5-11 — Multiple source conflicts:** when multiple supported files/fields specify the same ecosystem requirement, preserve each source and report conflicts conservatively as Unknown rather than silently selecting one.
- [ ] **M5-12 — Constraint subset:** explicitly define which constraint forms are supported; unsupported or ambiguous syntax must produce Unknown rather than false Satisfied/Missing/Incompatible results.
- [ ] **M5-13 — Status semantics:** verify Empty, Unknown, Satisfied, Missing, and Incompatible are distinct and accurately derived from available inventory evidence. Absence from bounded inventory must not be presented as proof that a runtime is absent from the machine.

### B3. Parser test coverage preparation

- [ ] **M5-14 — Boundary fixtures:** prepare cases for missing files, empty metadata, malformed JSON/TOML/XML, invalid UTF-8, oversized files, aggregate size overflow, too many findings, and unreadable files.
- [ ] **M5-15 — Ecosystem fixtures:** prepare valid, invalid, unsupported, legacy-version, and conflicting-source examples for Node, PHP/Composer, Rust, and Java/Maven.
- [ ] **M5-16 — Conservative outcomes:** verify unsupported/ambiguous requirements never produce a confident compatibility result.

**Package B exit criteria:** bounded reads are enforced; every accepted metadata source has explicit extraction and comparison semantics; unsupported/ambiguous/conflicting inputs remain conservative; parser boundary and ecosystem fixtures are ready for the verification stage.

---

## Package C — M6 Integration and UX

### C1. Shared inventory and feature integration

- [ ] **M6-01 — Inventory consistency:** inspect repeated `get_environment_inventory` calls across Environment, Runtime, and Requirements pages. Prefer a shared app-level/context state or the smallest existing state pattern that avoids duplicate scans and inconsistent snapshots.
- [ ] **M6-02 — Loading/error handling:** provide clear loading, ready, empty, and failure states when inventory is being loaded or refreshed.
- [ ] **M6-03 — Snapshot refresh:** define when inventory is refreshed after operations and ensure dependent pages do not keep stale runtime data.
- [ ] **M6-04 — Command integration:** verify every frontend invoke name and payload matches the registered Tauri command and backend contract.

### C2. Runtime and Requirements UX

- [ ] **M6-05 — Rollback affordance:** do not show an enabled rollback action when no eligible User operation exists.
- [ ] **M6-06 — Operation state reset:** clear stale preview/results/errors at the start of a new operation and when inputs change.
- [ ] **M6-07 — Verification wording:** distinguish configuration persistence, child-process behavior, and effective runtime resolution in UI status messages.
- [ ] **M6-08 — Requirements status presentation:** ensure visual labels and status colors distinguish Satisfied, Missing, Incompatible, Unknown, and Empty; color must not be the only signal.
- [ ] **M6-09 — Partial/ambiguous results:** communicate partial inspection, unsupported metadata, permission errors, invalid targets, and timeouts as actionable states.
- [ ] **M6-10 — Empty/not-found distinction:** do not conflate an empty metadata selection, missing metadata, and a runtime not detected by bounded inventory.

### C3. Navigation, accessibility, and regression

- [ ] **M6-11 — v1 scope boundary:** confirm navigation and Overview contain only accepted v1 capabilities; Repository Inventory and Worklist remain excluded and are not presented as active placeholders.
- [ ] **M6-12 — Keyboard/accessibility:** verify keyboard navigation, visible focus, semantic labels, button states, dialogs, and screen-reader-readable status changes.
- [ ] **M6-13 — Narrow-window behavior:** test the configured minimum window size and practical narrower/resized layouts; prevent clipped controls and unusable tables.
- [ ] **M6-14 — Cross-feature regression:** verify Overview, Environment, Runtime, and Requirements remain consistent when inventory is empty, partial, refreshed, or contains multiple versions.

**Package C exit criteria:** pages use consistent inventory data and command contracts; all meaningful loading/empty/error/partial/verified/rollback states are actionable; v1 navigation boundaries, accessibility, responsive behavior, and cross-feature regression are covered.

---

## Package D — Consolidated Verification and Acceptance

Run these stages only after Packages A–C are complete, except for narrowly targeted checks needed earlier to resolve a material implementation question.

- [ ] **D0 — Preparation/baseline:** record branch, exact commit, clean/known working-tree state, toolchain versions, and relevant environment assumptions. Preserve unrelated local changes.
- [ ] **D1 — Static review:** review the complete M4–M6 diff against accepted specifications, ADRs, project instructions, this checklist, and the implementation findings log. Resolve all material static findings.
- [ ] **D2 — Build/static checks:** run applicable frontend formatting/lint/typecheck/build and Rust formatting/clippy/check commands; record exact commands and outcomes.
- [ ] **D3 — Unit/backend tests:** run frontend and Rust unit tests, including M4 safety and M5 parser boundary fixtures.
- [ ] **D4 — Feature integration tests:** verify Tauri command contracts, shared inventory behavior, Runtime Switching flows, Requirements inspection, and cross-feature regression.
- [ ] **D5 — Windows manual/safety tests:** validate registry types and values, User PATH preservation, preview/apply confirmation, write/read-back, fresh-process runtime resolution, conflict-safe rollback, audit retention/redaction, folder picker cancellation/permissions, and XML/parser edge cases.
- [ ] **D6 — Acceptance/closeout:** update milestone docs and findings with evidence; record verified/deferred items, known risks, exact tested commit/environment, and explicit user acceptance. Do not merge or mark milestones accepted until their required gates are satisfied.

### Evidence recording

For each meaningful check, record:

- Exact commit SHA.
- Command or manual procedure.
- Result (pass/fail/blocked/not run).
- Relevant OS and toolchain versions.
- Failure details or evidence location.
- Remaining risk and follow-up owner/action where applicable.

Keep implementation status, verification status, and user acceptance distinct.

---

## Definition of Done

The M4–M6 adjustment pass is ready to enter formal verification when:

- All material static findings in Packages A–C are fixed or explicitly deferred with rationale.
- Accepted M4 safety and M5 parser contracts are reflected in code and UI.
- The complete branch diff has been reviewed for accidental/unrelated changes.
- Documentation and the implementation findings log agree with the actual code state.
- No formal verification result is claimed before the corresponding check has run.

M4–M6 are ready for acceptance/merge only after the applicable D0–D6 gates pass, evidence is recorded against the exact commit, and user acceptance is obtained.

## Current checkpoint

At the time this checklist was recorded:

- Branch: `feature/m6-v1-integration`.
- M4–M6 implementation exists but has not completed integrated verification.
- A literal `\\n` sequence in `src-tauri/src/runtime_switching.rs` around line 175 was confirmed by a local `Select-String` check and is an open M4 blocker.
- A follow-up scan for literal `\\n` sequences in both `runtime_switching.rs` and `requirements.rs` was requested; its result has not yet been recorded.
- Build, lint, automated tests, and Windows manual checks remain unrun.
- The local `src-tauri/Cargo.lock` modification previously reported by the user must be preserved and reconciled; do not reset or overwrite it.
