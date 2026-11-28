# Acceptance Test Register

This register describes expected behavior and records acceptance outcomes. Add concrete data, edge cases, commands, and evidence per ticket.

| ID | Area | Acceptance expectation | Verification | Status |
|---|---|---|---|---|
| AT-001 | M0 | Tauri app launches and React UI renders on target Windows | Manual + build | Passed — 2026-11-17 |
| AT-002 | M0 | Rust backend integrated and Cargo tests execute | Automated + manual | Passed — 2026-11-17 |
| AT-003 | M0 | Frontend lint/typecheck/test/build scripts documented and work | Automated + inspection | Passed — 2026-11-17 |
| AT-004 | M2 detection | Supported tool shows version and executable location where available | Rust/frontend automated tests + Windows comparison | Automated coverage passed; independent Windows path/version comparison not recorded — see AT-013 |
| AT-005 | M2 result states | Missing, ambiguous, and inspection-error results are represented without crashing | Rust/frontend automated tests + Windows manual | Automated coverage passed; Windows manual coverage partial — see AT-013 |
| AT-006 | M4 switching | Proposed environment change previewed and requires explicit approval | Automated + Windows manual | Not Prepared |
| AT-007 | M4 switching | Machine PATH is not changed without explicit approval | Automated + Windows manual | Not Prepared |
| AT-008 | M4 switching | Result verified; failure reported without trusting exit code alone | Automated + Windows manual | Not Prepared |
| AT-009 | M5 inspector | Metadata parsed safely; requirement cites source file | Unit + integration | Not Prepared |
| AT-010 | M5 compatibility | Satisfied, missing, incompatible, and unknown states distinguished | Unit + integration | Not Prepared |
| AT-011 | Repository inventory | Existing, Planned, Pending Setup, Archived remain distinguishable and user-controlled | UI + integration | Not Prepared |
| AT-012 | M1 | Application shell, primary navigation, honest placeholder states, and responsive layout work | Automated + Windows manual | Passed — 2026-11-17 |
| AT-013 | M2 end-to-end | Supported tools are detected from approved sources with accurate versions/paths and distinct missing, ambiguous, and inspection-error states; scanning is read-only | Rust + frontend tests + Windows manual | Verified in part — 2026-11-19; final independent path/version comparison, Process/User/Machine PATH before/after evidence, and explicit acceptance pending |

## M2 evidence

The M2 implementation and test results are recorded in [M2 Environment Inventory](../milestones/M2_ENVIRONMENT_INVENTORY.md) and [M2 Local Windows Verification](M2_LOCAL_VERIFICATION.md). Automated coverage and native application visual review passed; the remaining Windows acceptance evidence must not be inferred from those results.
