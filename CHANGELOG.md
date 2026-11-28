# Changelog

This file records delivered project milestones. It is not a claim that a public release or installer has been published.

## Unreleased

- M2 final acceptance remains open for independent executable/version comparison, Process/User/Machine PATH before/after evidence, and explicit user sign-off.

## Development milestones

### M3 — Runtime Information & Installed-Version Inventory

- Accepted and fast-forwarded to `main` on 2026-11-28 without a pull request, following explicit user authorization.
- Added typed tool category/ecosystem metadata and allowlisted detection-source provenance, including source merging for canonical duplicate installations.
- Preserved raw version strings and added conservative normalization/comparison for understood formats; Java legacy versions such as `1.8.0_441` remain raw-only.
- Updated TypeScript contracts and Environment UI to show metadata, provenance, and multiple locally discovered installations without implying an active/default version or global availability.
- User-reported verification: Rust formatting check, 20 Rust tests (2 ignored), Clippy with warnings denied; frontend lint, typecheck, 8 tests, and build; native Tauri Windows launch and visual inventory verification. Process/User/Machine PATH outputs were identical before and after the run.
- Detailed commands, limitations, and evidence are recorded in [M3 milestone verification](docs/milestones/M3_VERSION_MANAGEMENT.md).

### M2 — Read-only Environment Inventory

- Merged PR [#12](https://github.com/imandodo01/devenv-manager/pull/12) to `main` (merge commit `f2d53e2`).
- Delivered bounded, read-only discovery for Node.js, PHP, Java, Rust compiler, Cargo, Git, and Composer.
- Preserved multiple installation candidates and distinct detected, not-found, ambiguous, and inspection-error outcomes.
- Added Rust and frontend regression coverage and a Windows local verification guide.
- User-reported Windows checks passed: frontend lint, typecheck, 8 tests, build, Rust formatting, 17 Rust tests (2 ignored), and Clippy with warnings denied. Native Tauri launch and visual inventory review also passed.
- Final acceptance evidence remains pending; see [M2 local verification](docs/testing/M2_LOCAL_VERIFICATION.md).

### M1 — Application Shell

- Delivered the Tauri/React application shell, primary navigation, responsive layout, and honest capability placeholder states.
- User acceptance recorded on 2026-11-17.

### M0 — Foundation Setup

- Established the Tauri 2, React, TypeScript, Rust, Tailwind, npm, and Cargo foundation.
- Committed dependency lockfiles and verified the Windows application build.
- User acceptance recorded on 2026-11-17.
