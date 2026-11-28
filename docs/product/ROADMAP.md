# DEM Roadmap

**Status (2026-11-28):** M0 and M1 are accepted. M2 implementation is merged and its automated checks plus native Windows visual verification passed. M2 final read-only acceptance evidence and explicit sign-off remain pending. M3 is next.

| Milestone | Focus                                             | Development                  | Verification                                                                                                                                                                      | Acceptance                                             |
| --------- | ------------------------------------------------- | ---------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------ |
| M0        | Foundation Setup                                  | Completed                    | Windows build and foundation checks passed                                                                                                                                        | Accepted — 2026-11-17                                  |
| M1        | Application Shell                                 | Completed                    | Automated checks and Windows verification passed                                                                                                                                  | Accepted — 2026-11-17                                  |
| M2        | Environment Inventory & Runtime Detection         | Completed; merged via PR #12 | Frontend/Rust checks passed; native Windows launch and visual inventory review passed; independent executable/path comparison and Process/User/Machine PATH equality not recorded | Pending final read-only evidence and explicit sign-off |
| M3        | Runtime Information & Installed-Version Inventory | Not started — next           | Test preparation needed                                                                                                                                                           | Pending                                                |
| M4        | Global Runtime Switching                          | Not started                  | Safety design and Windows verification plan required                                                                                                                              | Pending                                                |
| M5        | Requirement Inspector                             | Not started                  | Repository input and metadata support scope required                                                                                                                              | Pending                                                |
| M6        | Integration & UX Refinement                       | Not started                  | End-to-end regression plan pending                                                                                                                                                | Pending                                                |

## Parallel preparation and test queue

Parallel workstream planning for M2–M6 is documented in [WORKSTREAM_PLAN_M2_M6.md](../development/WORKSTREAM_PLAN_M2_M6.md).

While a milestone is implemented or locally tested, prepare subsequent technical investigations, acceptance criteria, automated test design, and manual Windows verification. Do not implement dependent features against unstable/unapproved interfaces. Keep PRs independently reviewable.

## Track three statuses independently

- **Development:** Not Started / In Progress / Ready for Review / Completed
- **Test Preparation:** Not Prepared / Preparing / Ready
- **Acceptance:** Pending / Passed / Failed

Development completion does not imply acceptance. Milestone acceptance requires relevant tickets to meet Definition of Done and user acceptance to be recorded.

## Estimates

Earlier estimates (M0 3–5h; feature work roughly 26–38h) are rough planning references, not commitments. The original M2–M6 baseline was 22–32h. Following M2 delivery, the current remaining M3–M6 estimate is 17–25h, plus 0.25–0.5h for M2 closeout; see [Project Status](../development/PROJECT_STATUS.md). This excludes separately scoped Repository Inventory work and release packaging/signing.
