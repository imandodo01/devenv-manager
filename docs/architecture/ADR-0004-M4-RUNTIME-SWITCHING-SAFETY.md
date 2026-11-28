# ADR-0004 — Safe Process and User Runtime Switching

- **Status:** Proposed — requires user review before M4 implementation
- **Date:** 2026-11-28
- **Decision owner:** Product owner
- **Related:** [Issue #7](https://github.com/imandodo01/devenv-manager/issues/7), [M4 milestone](../milestones/M4_RUNTIME_SWITCHING.md)

## Context

M2/M3 provide a read-only local inventory and preserve multiple installations without choosing a default. Switching is a mutating capability and must have explicit scope, preview, permissions, verification, and recovery behavior.

The v1 product decision is Process and User scopes only. Machine scope is deferred and excluded from v1 implementation and UI.

Windows process environments are inherited. A process cannot rewrite the environment of its parent or unrelated already-running processes. Updating persistent User environment configuration does not retroactively update already-running terminals or applications.

## Decision proposal

### 1. Supported scopes

| Scope | Intended effect | Persistence | v1 |
|---|---|---|---|
| Process | Construct an explicit environment for processes launched by DEM (and their descendants) so the selected runtime resolves first. Does not modify the caller's terminal or parent process. | In-memory for the DEM session / launch operation | Proposed |
| User | Update the current Windows user's persistent environment configuration for future processes, subject to preview and confirmation. | Current-user environment configuration | Proposed |
| Machine | System-wide environment configuration | Machine environment configuration | Deferred; excluded |

The UI must explain that Process scope applies only to DEM-launched child processes. It cannot change an independently launched terminal.

### 2. Preview and confirmation

Before any write, show selected runtime identity/version/path, current and proposed values, scope and persistence, exact PATH entries to add/retain/remove and their order, affected configuration location, expected behavior for new and existing processes, and any blocking validation warning.

Require fresh explicit confirmation immediately before every modifying User operation. Cancel is a strict no-op. Process-scope launch configuration requires an explicit user action but does not write OS configuration.

### 3. PATH ownership and preservation

- Preserve unrelated entries and their relative order.
- Never rewrite PATH from a lossy parse or silently normalize unrelated entries.
- Compare candidate entries using Windows-appropriate case-insensitive path comparison after safe normalization, while preserving original text for entries not owned by DEM.
- DEM may remove or replace only entries positively identified as previously added and managed by DEM. Never infer ownership from a directory name alone.
- Persist the minimal ownership record needed to identify DEM-managed entries. If ownership state is missing, corrupt, or inconsistent, stop and explain recovery without mutating configuration.
- A no-op selection must not rewrite the environment.
- Exact ownership-record storage and atomic update mechanics must be validated before implementation.

### 4. Validation and application

- Accept only a runtime installation already present in the M2/M3 inventory; do not install, download, update, or delete runtimes.
- Revalidate the selected absolute executable and expected identity immediately before applying.
- Reject missing, stale, inaccessible, ambiguous, or unsupported candidates.
- Process scope builds a child-process environment without shell interpolation or arbitrary command execution.
- User scope writes only the current user's approved environment value. It does not request elevation and must not touch Machine configuration.
- Do not write if the preview cannot be reproduced exactly at apply time.

### 5. Verification and process inheritance

- Read back the persistent User value after a write.
- Verify effective behavior by launching a fresh child process with a fixed safe version query against the selected executable/path.
- Treat persistence verification and runtime-resolution verification as separate results.
- Explain that already-running processes retain inherited values. A new terminal/application is required to observe the updated User setting; the DEM process may also retain its original inherited environment.
- A successful write or zero exit code alone is insufficient evidence.

### 6. Failure handling, rollback, and audit

- Capture exact pre-change and intended post-change values before a User write.
- If a write fails, read back state before deciding whether recovery is needed.
- If the write succeeds but verification fails, retain before/after evidence and offer rollback to the captured prior value after a new explicit confirmation.
- Rollback must verify the restored value and must not overwrite a subsequent external change. Compare current state with the value DEM wrote and stop if it no longer matches.
- Record timestamp, runtime identity/path, scope, redacted before/after entry summary, operation result, verification result, and rollback result. Never log unrelated environment values or secrets.
- Audit retention, storage location, and exact rollback UI remain to be specified before implementation.

### 7. Permissions and security

- v1 performs no Machine-scope changes or elevation.
- User-scope changes require explicit confirmation and least-privilege current-user access.
- Do not invoke shells, wrappers, project scripts, or commands constructed from metadata.
- Keep Tauri capabilities minimal; expose only narrowly scoped commands needed for preview/apply/verify/rollback.
- Treat repository metadata and detected paths as untrusted input; validate path boundaries and executable identity.

## Consequences

- v1 avoids elevated system-wide mutation and limits changes to a child process or current user's environment.
- User changes persist for future processes but cannot update already-running processes.
- Safe cleanup depends on durable, trustworthy ownership metadata. If unavailable, switching must refuse to guess.
- Machine-wide switching, project-local activation, installation/provisioning, and automatic switching remain out of scope.

## Required review before M4 implementation

The product owner must accept this ADR, especially Process semantics, PATH ownership/recovery, rollback conflict handling/audit retention, and preview/confirmation content. No environment-changing M4 implementation may begin while this ADR is Proposed.

## Revisit trigger

Revisit only if Windows behavior, user testing, or a concrete safety defect demonstrates that the Process/User model cannot meet requirements. Machine scope requires a separate explicit product decision and ADR amendment.
