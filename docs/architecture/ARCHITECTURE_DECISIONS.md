# Architecture Decision Records

## ADR-0001 — Windows desktop with Tauri 2
- **Status:** Accepted direction
- **Decision:** Tauri 2, React, TypeScript, Rust, and Tailwind CSS.
- **Consequences:** Rust/Tauri commands are the controlled boundary for local OS interaction; Windows behavior must be verified on Windows.
- **Open:** Exact versions, command structure, permissions, and packaging await release-readiness review.

## ADR-0002 — Global runtime switching differs from project-scoped activation
- **Status:** Accepted product direction; implementation design pending ADR-0004
- **Decision:** Deliberate global runtime selection is a core product concept, but v1 is limited to Process and User scopes.
- **Consequences:** Process scope applies only to DEM-launched child processes. User scope affects persistent current-user configuration and future processes. Already-running processes retain inherited values.
- **Safety:** Machine scope is deferred beyond v1. No persistent mutation before exact preview and explicit confirmation.

## ADR-0003 — DEM is an environment information center, not a project IDE
- **Status:** Accepted product boundary; narrowed for v1 by approved scope decisions
- **Decision:** DEM may inspect an explicitly selected project folder and explain runtime requirements. Persistent Repository Inventory and Worklist are deferred beyond v1.
- **Consequences:** No automatic disk discovery, repository registration/lifecycle catalog, or task/worklist capability in v1.

## ADR-0004 — Safe Process and User Runtime Switching
- **Status:** Accepted
- **Decision:** Process and User scopes only; Machine excluded. Preview and explicit confirmation are mandatory for User writes. DEM-owned PATH entries are tracked in an integrity-checked record under `%LOCALAPPDATA%`; audit is capped at 20 operations; rollback refuses to overwrite external changes. See [full ADR](ADR-0004-M4-RUNTIME-SWITCHING-SAFETY.md).
