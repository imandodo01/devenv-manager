# Product Scope and Boundaries

## In scope — v1

- Windows developer-environment inventory and runtime/tool information for the accepted M2/M3 support matrix.
- Controlled global runtime switching limited to Process and User scopes, after acceptance of the M4 Safety ADR.
- Explicit user-selected project folder inspection through a folder picker.
- Read-only parsing of the approved M5 metadata matrix and comparison with local capabilities.
- Cross-feature integration, diagnostics, verification guidance, accessibility, and traceable User-scope change records.

## Deferred beyond v1

- Machine-scope runtime switching and system-wide configuration changes.
- Repository Inventory: automatic disk/repository discovery, registration, persistent repository catalog, and lifecycle states.
- Repository Worklist, planned/pending setup records, and task management.
- Python or other runtime ecosystems outside the accepted M2/M3 matrix.
- Runtime installation/provisioning and project-local activation.
- Release packaging/signing/update strategy until a separate release-readiness decision.

## Out of scope

- Editing source code or replacing an IDE.
- Git operations or PR management as product features.
- General-purpose package/dependency management.
- Container orchestration or VM management.
- Automatic project setup or repository mutation.
- Silent Machine PATH or system configuration changes.
- Network catalogs, telemetry, or remote inventory upload.

## Scope control

Ideas remain exploratory until explicitly accepted. A deferred feature must not be represented by an active placeholder route or UI that implies v1 support. Before adding capability, document the user problem, outcome, safety implications, dependencies, and first-release impact.
