# DEM Roadmap

**Status (2026-11-28):** M0–M3 accepted. v1 scope decisions for M4–M6 are approved; detailed M4/M5 designs remain Proposed pending review.

| Milestone | Focus | Development | Verification | Acceptance |
|---|---|---|---|---|
| M0 | Foundation Setup | Completed | Windows build and foundation checks passed | Accepted — 2026-11-17 |
| M1 | Application Shell | Completed | Automated checks and Windows verification passed | Accepted — 2026-11-17 |
| M2 | Environment Inventory & Runtime Detection | Completed; merged via PR #12 | Frontend/Rust checks and Windows inventory/PATH evidence passed | Accepted — 2026-11-28 |
| M3 | Runtime Information & Installed-Version Inventory | Completed; fast-forwarded to main | Rust/frontend checks and native Windows verification passed | Accepted — 2026-11-28 |
| M4 | Process + User Runtime Switching | Design proposed; implementation blocked pending Safety ADR acceptance | Safety/failure tests and controlled Windows verification required | Pending |
| M5 | Requirement Inspector for manually selected folder | Design proposed; implementation blocked pending metadata matrix approval | Parser fixtures, read-only checks, folder-picker Windows verification required | Pending |
| M6 | v1 Integration & UX Refinement | Specification proposed; implementation follows accepted M1–M5 contracts | Cross-feature regression, accessibility, and Windows E2E required | Pending |

## Approved v1 scope decisions

1. **M4:** Process and User scopes only. Machine scope is deferred and excluded from v1.
2. **M5 input:** user manually selects one folder through a folder picker. No automatic disk/repository discovery.
3. **Repository Inventory:** deferred beyond v1; no persistent repository registry or lifecycle states.
4. **Worklist:** excluded from v1; no planned/pending setup records or task-management placeholder.

These are approved product boundaries. They do not imply approval of the detailed technical proposals in the M4 Safety ADR or M5 Metadata Support Matrix.

## Verification evidence boundary

- M2 acceptance evidence is complete: on 2026-11-28 the user independently compared detected executable paths/versions and confirmed Process, User, and Machine PATH values were unchanged by inventory scanning. See [M2 milestone evidence](../milestones/M2_ENVIRONMENT_INVENTORY.md).
- M3 was explicitly accepted on 2026-11-28. Its verification evidence applies to M3 and must not be reused as evidence for M4–M6.
- No M4–M6 implementation or verification is claimed by this roadmap update.

## Milestone readiness sequence

1. Review and accept [ADR-0004 — M4 Runtime Switching Safety](../architecture/ADR-0004-M4-RUNTIME-SWITCHING-SAFETY.md). No environment-changing implementation before acceptance.
2. Review and approve [M5 Metadata Support Matrix](../milestones/M5_METADATA_SUPPORT_MATRIX.md). No parser implementation before approval.
3. Confirm [M6 Integration & UX Specification](../milestones/M6_INTEGRATION_SPECIFICATION.md).
4. Implement M4, then M5, then M6 on isolated branches with docs and verification instructions.
5. Perform final Windows end-to-end verification and resolve release-readiness decisions before tagging v1.

## Track three statuses independently

- **Development:** Not Started / In Progress / Ready for Review / Completed
- **Test Preparation:** Not Prepared / Preparing / Ready
- **Acceptance:** Pending / Passed / Failed

Development completion does not imply verification or acceptance. User acceptance and exact-revision evidence remain required.

## Estimates

Existing issue estimates are planning baselines only. Re-estimate M4–M6 after the detailed designs are approved. Estimates exclude deferred Repository Inventory and release packaging/signing.
