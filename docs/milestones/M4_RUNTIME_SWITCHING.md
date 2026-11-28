# M4 — Process and User Runtime Switching

**Status:** Implementation in progress (code prepared for integrated verification) | **Dependencies:** M2/M3 accepted; ADR-0004 accepted

## Approved product scope

- **Process:** configure the environment of processes launched by DEM only. Does not mutate the parent terminal or unrelated processes.
- **User:** controlled persistent update to the current Windows user's environment for future processes.
- **Machine:** deferred beyond v1; no implementation, elevation, or actionable UI.

## Design authority

See [ADR-0004 — Safe Process and User Runtime Switching](../architecture/ADR-0004-M4-RUNTIME-SWITCHING-SAFETY.md). The decision is accepted and governs the implementation.

## Mandatory safety acceptance

- Preview identifies runtime, version, exact path entries, scope, persistence, permissions, and expected effect.
- Explicit confirmation immediately precedes each modifying User operation; cancellation is a strict no-op.
- Preserve unrelated PATH entries and ordering; remove only positively identified DEM-managed entries.
- Validate the runtime candidate again before applying.
- Verify persistent User configuration and effective child-process runtime behavior separately.
- Explain process inheritance and the impact on already-running processes.
- Capture before/after state; rollback is confirmed, conflict-safe, and verified.
- Record redacted audit evidence without unrelated environment values or secrets.
- No Machine-scope writes, elevation, installation, deletion, or automatic switching.

## Test preparation

Cover preview accuracy, cancellation/no-op, duplicate entries, preservation/order, missing or corrupt ownership metadata, invalid/stale target, permission denial, write failure, partial application, verification mismatch, rollback conflict, and successful fresh-child-process verification.

Real Windows User environment changes require a controlled test plan and explicit user confirmation before execution.


## Implementation notes

- Added a runtime switching backend module with Process preview/probe, User PATH preview/apply, ownership state, integrity checks, bounded audit history, and conflict-safe rollback.
- Added the Runtime Switching page and registered the Tauri commands.
- Process scope currently exposes a fixed-argument runtime probe with a constructed child-process PATH; the application does not yet provide a general-purpose child-process launcher.
- Build, lint, automated tests, and Windows behavior verification are intentionally deferred until M4–M6 implementation batches are complete.
