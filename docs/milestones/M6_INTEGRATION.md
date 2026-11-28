# M6 — v1 Integration & UX Refinement

**Status:** Implementation in progress (integration pass) | **Dependencies:** Accepted M1–M5 interfaces and implementations

## Design authority

See [M6 v1 Integration & UX Specification](M6_INTEGRATION_SPECIFICATION.md).

## Scope

Integrate:
- M2 Environment Inventory.
- M3 Runtime Information and multiple installed versions.
- M4 Process/User runtime switching only, under accepted Safety ADR.
- M5 read-only requirement inspection for a manually selected folder.

Standardize loading, ready, empty, missing, ambiguous, unknown, permission, timeout, invalid-target, and failure states. Improve navigation/context, keyboard accessibility, narrow-window behavior, regression coverage, documentation, and release-readiness review.

## Explicit v1 exclusions

- Repository Inventory, automatic discovery, registration, and persistent repository catalog.
- Worklist, planned/pending setup records, and task management.
- Machine-scope switching, project-local activation, runtime installation/provisioning, and automatic switching.
- New runtime ecosystems or metadata formats outside approved earlier milestones.

Deferred features must not remain as misleading active placeholders in the v1 UI.

## Acceptance criteria

- [ ] Accepted M1–M5 capabilities work together against stable contracts.
- [ ] Cross-feature regression checks pass.
- [ ] Shared UX states are consistent and actionable.
- [ ] Machine, Repository Inventory, and Worklist are not presented as v1 features.
- [ ] Keyboard/accessibility and narrow-window checks are complete.
- [ ] No fabricated data or silent environment/repository modifications.
- [ ] Documentation reflects delivered behavior and exclusions.
- [ ] Automated checks and Windows E2E verification pass.
- [ ] User acceptance is recorded.


## Implementation notes

- Overview now describes the v1 capabilities and exclusions rather than M2/M3-era planned placeholders.
- M4 Runtime Switching and M5 Requirements routes are connected in the application shell.
- Removed the obsolete placeholder page containing deferred Repository Inventory and Worklist concepts.
- Cross-feature regression, accessibility, responsive layout, and end-to-end checks remain deferred to the integrated verification phase after code preparation.
