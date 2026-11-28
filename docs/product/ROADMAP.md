# DEM Roadmap

**Status (2026-11-28):** M0–M2 are accepted. M2 was merged via PR #12; the user's final Windows verification confirmed executable/version comparisons and unchanged Process/User/Machine PATH values, followed by explicit acceptance on 2026-11-28. M3 was accepted and fast-forwarded to `main` on 2026-11-28 without a pull request.

| Milestone | Focus | Development | Verification | Acceptance |
|---|---|---|---|---|
| M0 | Foundation Setup | Completed | Windows build and foundation checks passed | Accepted — 2026-11-17 |
| M1 | Application Shell | Completed | Automated checks and Windows verification passed | Accepted — 2026-11-17 |
| M2 | Environment Inventory & Runtime Detection | Completed; merged via PR #12 | Frontend/Rust checks passed; Windows launch, visual inventory, executable/version comparison, and Process/User/Machine PATH equality verified | Accepted — 2026-11-28 |
| M3 | Runtime Information & Installed-Version Inventory | Completed; fast-forwarded to main | Rust/frontend checks and native Windows verification passed | Accepted — 2026-11-28 |
| M4 | Global Runtime Switching | Not started | Safety design and Windows verification plan required | Pending |
| M5 | Requirement Inspector | Not started | Repository input and metadata support scope required | Pending |
| M6 | Integration & UX Refinement | Not started | End-to-end regression plan pending | Pending |

## Verification evidence boundary

- M2 acceptance evidence is complete: on 2026-11-28 the user independently compared detected executable paths/versions and confirmed Process, User, and Machine PATH values were unchanged by the inventory scan. See [M2 milestone evidence](../milestones/M2_ENVIRONMENT_INVENTORY.md).
- These results validate M2 and must not be represented as M3 verification.
- M3 has a source-review follow-up for Java legacy version normalization (`1.8.0_441`): the raw value is preserved and normalized output is now unknown rather than truncated. Regression tests were added, but the updated M3 branch still requires local formatting, automated checks, and Windows verification.

## M3 delivery boundary

M2 already retains multiple installations per supported tool, captures parsed version strings, and displays all candidates without selecting a default. M3 extends that contract; it must not duplicate discovery.

- Add sanitized detection-source provenance for each installation, retaining all approved sources when a canonical candidate is deduplicated.
- Add stable runtime/tool metadata and distinguish runtimes from development tools.
- Add version normalization/comparison only for formats emitted by approved M2 adapters; malformed or unknown values remain unknown.
- Improve the Environment/Runtime Information presentation while preserving M2 status semantics.
- Report locally discovered installations only. External catalogs/provider links are deferred until a trusted provider and freshness policy are explicitly approved.
- No installation, download, update, uninstall, runtime selection, PATH edit, or other environment mutation.

## Parallel preparation and test queue

Parallel workstream planning for M2–M6 is documented in [WORKSTREAM_PLAN_M2_M6.md](../development/WORKSTREAM_PLAN_M2_M6.md). Prepare subsequent technical investigations, acceptance criteria, automated test design, and manual Windows verification without implementing dependent features against unstable or unapproved interfaces.

## Track three statuses independently

- **Development:** Not Started / In Progress / Ready for Review / Completed
- **Test Preparation:** Not Prepared / Preparing / Ready
- **Acceptance:** Pending / Passed / Failed

Development completion does not imply acceptance. Milestone acceptance requires relevant tickets to meet Definition of Done and user acceptance to be recorded.

## Estimates

Earlier estimates are rough planning references, not commitments. The current remaining M3–M6 estimate should be revisited after the M3 implementation boundary is validated. This excludes separately scoped Repository Inventory work and release packaging/signing.
