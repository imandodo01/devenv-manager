# DevEnv Manager — Product Specification

**Status:** v1 scope baseline — M4/M5 design contracts accepted; implementation batch in progress | **Target:** Windows desktop | **Reviewed:** 2026-11-28

## Purpose

DEM is a local developer-environment information and management center. It helps developers understand installed tools/runtimes, their versions and locations, project runtime requirements, environment gaps, and deliberately selected global runtime behavior.

## Accepted v1 product decisions

- Windows desktop using Tauri 2, React, TypeScript, Rust, and Tailwind CSS.
- M2/M3 inventory covers the accepted local tool matrix and remains read-only.
- Runtime switching in v1 is limited to **Process** and **User** scopes. **Machine** scope is deferred and excluded from v1 UI and implementation.
- Process scope applies to processes launched by DEM; it cannot modify the parent terminal or unrelated running processes.
- User scope affects the current Windows user's persistent environment for future processes and requires preview plus explicit confirmation.
- M5 input is one folder manually selected by the user through a folder picker. No automatic disk/repository discovery.
- Repository Inventory (discovery, registration, lifecycle states, persistent catalog) is deferred beyond v1.
- Repository Worklist and planned/pending setup records are excluded from v1.
- M5 inspects approved project metadata read-only and compares it with the local M2/M3 capability inventory.
- DEM informs users; it does not silently take broad control of repositories or the machine.

## v1 capability areas

1. **Environment Inventory:** bounded, read-only detection of the approved M2 tool matrix.
2. **Runtime Information:** M3 metadata, provenance, and multiple locally installed versions without arbitrary default selection.
3. **Controlled Runtime Switching:** Process and User scopes only, gated by an accepted safety ADR, exact preview, confirmation, verification, rollback, and audit behavior.
4. **Requirement Inspector:** explicit folder selection, bounded parsing of the approved M5 metadata matrix, and comparison with local capabilities.
5. **Integration & UX:** consistent navigation, state handling, accessibility, regression coverage, and release-readiness documentation across the above capabilities.

These are v1 scope boundaries, not a promise that every proposed parser or switching behavior is already implemented or accepted.

## Safety requirements

- Separate read-only inspection from modifying operations.
- Preview exact target, scope, affected entries, permissions, and expected effect before any persistent change.
- Require explicit approval immediately before each modifying User-scope operation.
- Preserve unrelated PATH entries and their order; never guess ownership of existing entries.
- Verify persisted configuration and effective runtime behavior separately.
- Explain process inheritance and the effect on already-running processes.
- No Machine-scope writes, elevation, installation, deletion, or automatic switching in v1.
- Validate executable paths and never execute project scripts or metadata.
- Keep traceable, redacted change records; never log unrelated environment values or secrets.

## Explicit v1 exclusions

- Machine runtime switching and system-wide configuration changes.
- Project-local runtime activation.
- Runtime installation, download, update, upgrade, or uninstall.
- Repository Inventory, broad disk discovery, repository registration, and persistent repository lifecycle state.
- Repository Worklist, task management, and automatic task generation.
- Git client, IDE/code editor, general package/dependency manager, Docker/container manager, or general project manager.
- Network catalogs, remote inventory upload, and telemetry.
- Python and other ecosystems outside the accepted M2/M3 matrix.

## Technology direction

Tauri 2; React + TypeScript; Rust; Tailwind CSS; npm and Cargo; Windows desktop initially. Exact supported Windows versions, packaging/signing, update strategy, and release channel remain release-readiness decisions.

## Remaining design approvals

- M4 Safety ADR: Process semantics, User PATH ownership model, conflict-safe rollback, audit retention, and preview/confirmation details.
- M5 metadata matrix: exact field/constraint subsets, parser limits, empty-folder presentation, and whether selection history is retained (default proposal: no persistent history).
- M6 integration specification: detailed UX/regression acceptance.
- Release readiness: supported Windows versions, installer/signing, update strategy, and release channel.

No M4 environment-changing implementation starts before its Safety ADR is accepted. No M5 parser implementation starts before its support matrix is accepted.

## Acceptance principle

Compilation alone is not completion. Features require observable acceptance criteria, relevant automated checks, documented local Windows verification, and explicit user acceptance where applicable.
