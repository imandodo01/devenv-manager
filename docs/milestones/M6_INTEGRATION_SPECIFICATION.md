# M6 — v1 Integration & UX Specification

- **Status:** Accepted v1 integration contract
- **Dependencies:** Accepted M1–M5 contracts and implementations
- **Related:** [Issue #9](https://github.com/imandodo01/devenv-manager/issues/9)

## v1 integration outcome

Deliver a coherent Windows desktop workflow across accepted environment inventory, installed runtime information, controlled Process/User runtime switching, and read-only requirements inspection of a manually selected project folder.

M6 integrates capabilities; it does not introduce a new product domain or silently expand earlier milestones.

## Included workflows

1. **Environment inventory:** display M2 read-only inventory and preserve detected, not-found, ambiguous, and inspection-error distinctions.
2. **Runtime information:** show M3 metadata, approved detection provenance, multiple installed candidates, and local-only discovery limitations.
3. **Runtime switching:** expose only Process and User scopes accepted for v1, after M4 Safety ADR approval. Machine scope must not appear as an actionable option.
4. **Requirement inspection:** let the user select a folder explicitly, inspect only approved M5 root metadata, and compare declarations with M2/M3 local capabilities.
5. **Navigation and context:** provide clear entry/return paths between Environment, Runtime Information/Switching, and Requirements. The selected folder is an inspection context, not a registered repository record.

## Explicit exclusions

- Repository Inventory, automatic disk/repository discovery, registration, repository lifecycle states, and persistent repository catalog.
- Worklist, planned/pending setup records, task management, or automatic task generation.
- Machine-scope switching, elevation, project-local runtime activation, installation/provisioning, or automatic switching.
- Git client, IDE, general project manager, package/dependency manager, network catalog, or telemetry.
- New runtime ecosystems or metadata formats beyond approved M2/M3/M5 matrices.

These exclusions are deliberate v1 scope decisions, not unimplemented placeholders to expose in the UI.

## Shared UX states

Every workflow must present appropriate actionable states for loading/scanning/inspecting; ready with results; empty/no recognized metadata; not found in approved local sources; ambiguous installations; unknown/unsupported/conflicting metadata; permission denied/access restricted; timeout/bounded-inspection limit; stale path/invalid target; and operation failed, partially applied, verified, or rolled back (switching only).

Do not collapse materially different states into generic empty content. Explain the next safe action without suggesting unsupported automation.

## Safety and accessibility

- Inspection remains read-only and bounded.
- Switching is previewed and explicitly confirmed; cancellation is a no-op.
- Machine and repository files are never modified by v1 flows.
- Do not fabricate installed versions or requirement compatibility.
- Keyboard navigation, visible focus, semantic labels, readable error descriptions, and narrow-window behavior are part of acceptance.
- Error messages must not expose secrets or unrelated environment values.

## Integration acceptance criteria

- [ ] Accepted M1–M5 interfaces work together without duplicated detection or competing state.
- [ ] Environment and Runtime Information remain consistent for the same installation identity.
- [ ] Process/User switching is clearly distinguished; Machine scope is absent from actionable UI.
- [ ] Folder selection and requirement inspection are read-only and scoped to the selected folder.
- [ ] Shared loading, empty, missing, ambiguous, unknown, permission, timeout, and failure states are consistent.
- [ ] No Repository Inventory or Worklist placeholder/route is presented as a v1 feature.
- [ ] Keyboard/accessibility and narrow-window checks are complete.
- [ ] Regression checks cover cross-feature navigation and state consistency.
- [ ] User-facing docs explain v1 capabilities and exclusions.
- [ ] Automated checks and Windows end-to-end verification pass; user acceptance is recorded.

## Release-readiness boundary

M6 completion does not authorize release. Supported Windows versions, packaging/signing, update strategy, release channel, and final versioning require a separate release-readiness decision.
