# DEM — Project Status and Continuation Handoff

**Last updated:** 2026-11-28
**Repository:** [imandodo01/devenv-manager](https://github.com/imandodo01/devenv-manager)
**Authoritative branch:** `main`
**Current milestone:** M3 — Runtime Information & Installed-Version Inventory

## Executive summary

DEM has completed its foundation, application shell, and M2 read-only environment-inventory implementation. M2 is merged and its automated checks plus native Windows application/visual verification passed based on user-reported evidence. Final M2 acceptance remains open: independent executable/version comparison, Process/User/Machine PATH before/after equality, and explicit user sign-off have not been recorded.

## Repository checkpoint

- Latest `main` commit verified during this documentation refresh: [`e7b3267`](https://github.com/imandodo01/devenv-manager/commit/e7b32673f72343bc4f6d06d76fa157ce4c7c2568) — `docs: record M2 closeout and DEM project progress`.
- The latest local Git output supplied by the user showed `main...origin/main`, no ahead/behind divergence, and a clean working tree at this commit.
- This remote documentation refresh cannot inspect the user's current local working tree. Recheck `git status --short --branch` before the next local session.
- GitHub returned no combined status contexts for commit `e7b3267`. This is not a CI pass; the M2 PR record also states that no GitHub Actions checks were configured.
- The M2 automated test results below are user-run Windows evidence, not CI results.

## Milestone status

| Milestone                     | Development               | Verification                                                                                                                                        | Acceptance                                   |
| ----------------------------- | ------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| M0 — Foundation Setup         | Completed                 | Passed                                                                                                                                              | Accepted 2026-11-17                          |
| M1 — Application Shell        | Completed                 | Passed                                                                                                                                              | Accepted 2026-11-17                          |
| M2 — Environment Inventory    | Merged to main via PR #12 | Automated checks passed; native Windows launch and visual verification passed; independent path/version and PATH before/after evidence not recorded | Pending final evidence and explicit sign-off |
| M3 — Runtime Information      | Not started               | Test preparation needed                                                                                                                             | Pending                                      |
| M4 — Global Runtime Switching | Not started               | Safety design required                                                                                                                              | Pending                                      |
| M5 — Requirement Inspector    | Not started               | Repository input and metadata matrix required                                                                                                       | Pending                                      |
| M6 — Integration & UX         | Not started               | Final E2E plan pending                                                                                                                              | Pending                                      |

## M2 delivery record

- PR [#12 — Read-only Environment Inventory](https://github.com/imandodo01/devenv-manager/pull/12) merged to `main`.
- Merge commit: [`f2d53e2`](https://github.com/imandodo01/devenv-manager/commit/f2d53e2e9c1027f95fdfee074be5a26eb32ed44b).
- Superseded PR #11 was closed; issue #11 was closed by the merged PR.

### Verified on the user's Windows workstation

| Check                                                                                           | Result                                                                           |
| ----------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| `npm run lint`                                                                                  | Passed                                                                           |
| `npm run typecheck`                                                                             | Passed                                                                           |
| `npm test`                                                                                      | 8 passed across 3 files                                                          |
| `npm run build`                                                                                 | Passed                                                                           |
| `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`                               | Passed after follow-up formatting fix                                            |
| `cargo test --manifest-path src-tauri/Cargo.toml`                                               | 17 passed, 0 failed, 2 ignored                                                   |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --all-features -- -D warnings` | Passed                                                                           |
| `npm run tauri dev`                                                                             | Native app launched                                                              |
| Environment UI                                                                                  | Seven tool entries displayed; multiple installations retained; Scan again worked |

### Remaining M2 acceptance evidence

1. Compare displayed paths/versions with independently resolved executable paths and version commands.
2. Run the before/after Process/User/Machine PATH comparison from [M2 Local Verification](../testing/M2_LOCAL_VERIFICATION.md).
3. Record explicit M2 acceptance after reviewing the evidence.

Observed Node.js diagnostic: configured `NVM_HOME` and `NVM_SYMLINK` roots did not exist, so the Node.js entry was marked inspection-incomplete even though Node.js 22.23.4 was detected. This is a diagnostic to review; DEM must not modify those environment settings.

## Approved M2 decisions carried forward

- Supported entries: Node.js, PHP, Java, Rust compiler, Cargo, Git, and Composer. Python is deferred.
- Discovery is bounded and read-only, using current process PATH, approved manager roots, and documented conventional Windows locations.
- No registry scanning, whole-drive scanning, network catalogs, telemetry, or environment mutation.
- Version commands use validated absolute paths, fixed arguments, timeouts, and bounded output.
- Multiple candidates are retained; no arbitrary active/default version is selected.

## Remaining milestones and effort forecast

| Work                     | Baseline remaining effort | Main dependency/risk                                                    |
| ------------------------ | ------------------------: | ----------------------------------------------------------------------- |
| M2 closeout              |                0.25–0.5 h | Independent comparison, PATH evidence, and sign-off                     |
| M3 Runtime Information   |                     4–6 h | Consume stable M2 contract; metadata/provenance model                   |
| M4 Runtime Switching     |                     6–8 h | Safety ADR for scope, elevation, preview, verification, rollback, audit |
| M5 Requirement Inspector |                     4–6 h | Approve repository input and metadata support matrix                    |
| M6 Integration & UX      |                     3–5 h | M1–M5 accepted interfaces and end-to-end regression                     |

**Total current baseline:** approximately **17.25–25.5 focused hours**, excluding separately scoped Repository Inventory work, release packaging/signing, and substantial defects discovered later. These are planning ranges, not commitments.

At 2–3 focused hours per working session, this suggests roughly 6–13 sessions. Calendar time depends on actual availability and review/verification spacing.

### Important scope risk

The Product Specification includes Repository Inventory (discover/register repositories and maintain Existing, Planned, Pending Setup, Archived states), but the M0–M6 roadmap has no dedicated milestone for delivering that capability. M5 currently assumes an explicitly selected or registered repository. Before M5 implementation, decide whether repository selection/registration is a small prerequisite, a separate milestone, or intentionally deferred. Any added work must be estimated separately.

## Next session — recommended sequence

1. Fetch and synchronize `main`; confirm the local working tree is clean before creating a work branch.
2. Close the M2 independent path/version and Process/User/Machine PATH evidence gap, then record explicit acceptance.
3. Start issue [#6 — M3 Runtime Information](https://github.com/imandodo01/devenv-manager/issues/6) on a focused branch.
4. Define metadata/provenance and installed-version grouping before coding.
5. Reuse M2 discovery and typed detection results; do not introduce a second detector.
6. Keep external catalogs, installation, switching, and PATH edits out of M3.
7. Refresh this handoff and roadmap when new evidence or decisions are recorded.

## Known project-level open decisions

- Repository discovery/registration and worklist persistence.
- M4 Process/User/Machine scope, elevation, preview, rollback, and audit retention.
- Whether external trusted provider catalogs are needed for M3.
- Runtime installation/provider integration (not currently in approved scope).
- Supported Windows versions, installer/signing/update channel, final icon/branding.
- Telemetry/privacy policy; default remains no inventory transmission.

## Documentation and verification notes

- Documentation was audited against the current AI Engineering Standard `main` entry point and applicable engineering, development, Git, testing, security, and code-quality policies. The standard's latest verified commit during this refresh was [`3bb6480`](https://github.com/imandodo01/ai-engineering-standard/commit/3bb64807f214f143d0bd3dd19e02efc29004f27d), which adds the risk-based pre-PR verification gate.
- The M2 test results above remain historical user-run evidence. No new application tests or Windows acceptance checks were run as part of this documentation-only update.
