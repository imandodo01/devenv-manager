# M4 — Process and User Runtime Switching

**Status:** Design proposed; implementation not started | **Dependencies:** M2/M3 accepted; ADR-0004 accepted before implementation

## Approved product scope

- **Process:** configure the environment of processes launched by DEM only. Does not mutate the parent terminal or unrelated processes.
- **User:** controlled persistent update to the current Windows user's environment for future processes.
- **Machine:** deferred beyond v1; no implementation, elevation, or actionable UI.

## Design authority

See [ADR-0004 — Safe Process and User Runtime Switching](../architecture/ADR-0004-M4-RUNTIME-SWITCHING-SAFETY.md). It is Proposed and requires user review. No environment-changing implementation may begin until it is accepted.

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
