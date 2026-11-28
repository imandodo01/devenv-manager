# Changelog

This file records delivered project milestones. It is not a claim that a public release or installer has been published.

## Unreleased

- M2 final acceptance remains open for independent executable/version comparison, Process/User/Machine PATH before/after evidence, and explicit user sign-off.

## Development milestones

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
