# M3 — Runtime Information & Installed-Version Inventory

**Development:** Completed | **Verification:** Passed | **Acceptance:** Accepted — 2026-11-28  
**Issue:** [#6 — Runtime information and installed-version inventory](https://github.com/imandodo01/devenv-manager/issues/6)  
**Delivery:** Fast-forwarded to `main` on 2026-11-28 without a pull request, as explicitly approved by the user.  
**Dependency:** M2 accepted on 2026-11-28

## Goal

Extend the M2 read-only inventory contract with explicit runtime/tool metadata, trustworthy detection provenance, and clear presentation of multiple locally installed versions. Reuse the existing detection pipeline; do not create a parallel scanner or infer installations that were not discovered.

## Existing M2 capability (confirmed by source inspection)

- Supported tools already have stable IDs, display labels, detection statuses, installation paths, optional artifact paths, and parsed version strings.
- Multiple candidates are retained and displayed; no arbitrary installation is selected.
- Detection is bounded to approved local sources and does not use network catalogs.
- Missing, ambiguous, and inspection-error states remain distinct.

M3 must preserve these behaviors and the serialized Rust/TypeScript contract unless a coordinated, tested extension is required.

## Approved M3 implementation boundary

1. **Metadata identity:** preserve existing M2 tool IDs and add explicit ecosystem/category metadata. Keep runtimes distinct from development tools (Git and Composer). Do not misclassify Rust compiler and Cargo as unrelated runtime ecosystems; they are independently reported tools in the Rust toolchain.
2. **Detection provenance:** record which approved source(s) produced each candidate. Source identifiers must be allowlisted and sanitized; do not expose arbitrary environment-variable values or unrelated environment contents. If the same canonical executable is found through multiple approved sources, merge the source identifiers rather than duplicating the installation.
3. **Version representation:** preserve the original detected version string and expose a normalized/comparable representation only where the supported adapter format is understood. Do not guess unknown formats. Do not compare unrelated ecosystems using one universal ordering rule.
4. **Multiple installations:** retain and present every validated installation returned by M2. No preferred/default version or active selection is implied.
5. **UI:** show installed/local state and detection provenance. Explain that “not found” means not found in approved local sources, not unavailable globally.

## External availability decision

M2's approved policy explicitly excludes network lookup and telemetry. The Product Specification leaves provider/catalog behavior open, and no trusted provider or freshness policy is approved. Therefore this M3 slice reports **locally discovered installations only**.

External catalog entries, provider links, “latest” claims, and remote availability status are deferred. They may be considered later as a separate provider-backed capability with an explicit source, retrieval date/freshness policy, failure behavior, and user-approved scope. Local absence must never be presented as global unavailability.

This is a scope boundary for M3, not a permanent rejection of external catalogs. See the discovery rationale in [issue #6](https://github.com/imandodo01/devenv-manager/issues/6).

## Explicit non-goals

- Installing, downloading, updating, upgrading, uninstalling, or switching runtimes.
- Changing Process, User, or Machine PATH/environment values.
- Selecting or implying an active/default version.
- Network requests, external catalogs, telemetry, or remote inventory upload.
- Registry discovery, whole-drive scanning, recursive search, or new unapproved detection roots.
- Duplicating M2 discovery logic.

## Implementation progress — 2026-11-28

### First implementation slice committed to the feature branch

- Rust inventory contract now includes typed tool category (`runtime`, `toolchain`, `developmentTool`) and ecosystem metadata.
- Each installation carries sanitized source identifiers from the approved M2 discovery roots. If canonical-path deduplication finds the same installation through multiple roots, source identifiers are merged and sorted rather than creating duplicate entries.
- The raw detected version remains authoritative and unchanged. An additional normalized numeric prefix is exposed only when it can be parsed without guessing; vendor suffixes remain in the raw value.
- A conservative comparison helper is covered by Rust tests: it compares numeric components only when suffixes match, and returns unknown for differing suffixes or unrecognized formats. It is not used to imply a preferred/default installation.
- TypeScript types and Environment UI now show category, ecosystem, and human-readable provenance. The page explicitly describes local inventory and does not imply external catalog coverage.
- Existing M2 discovery roots, executable validation, fixed version commands, status semantics, and read-only behavior remain the source of inventory truth.

**Verification state:** Candidate commit `0f757523296739c68ad346bbf1eb0aca19a5dbf6` was verified locally on Windows. Rust formatting check passed; Rust tests passed (20 passed, 0 failed, 2 ignored); Clippy passed with `-D warnings`. Frontend lint, typecheck, tests (8 passed), and build passed on the immediately preceding candidate; the subsequent commit changed only a Rust test assertion. The user launched the native Tauri application with `npm run tauri dev`, confirmed the Environment inventory UI and multiple installations, and reran Scan again. Process PATH, User PATH, and Machine PATH values shown before and after the application run were identical. The working tree was clean and `git diff --check` passed after reverting local formatter-only changes. The user reviewed the evidence and explicitly accepted M3 on 2026-11-28. The feature branch was fast-forwarded to `main` at `007235db55d8ec54a299e17118f1e90520b21fc9`; no pull request was created.

## Acceptance criteria

- [x] M2 detection contract is reused; no duplicate scanner or regression in status semantics.
- [ ] Metadata schema and provenance identifiers are documented and typed in Rust and TypeScript.
- [ ] Each installation identifies its approved detection source(s); canonical duplicates merge provenance.
- [ ] Runtime and development-tool categories are accurately distinguished.
- [ ] Version normalization/comparison tests cover supported adapter formats, prerelease/vendor suffixes where supported, and malformed/unknown values.
- [ ] Multiple installed versions remain visible without arbitrary selection.
- [ ] UI clearly labels local installed inventory and explains local-only discovery.
- [ ] No external catalog claims or environment mutations are introduced.
- [ ] Focused Rust/frontend tests, lint, typecheck, formatting, and builds pass.
- [ ] Windows local verification is documented and performed against the exact candidate commit.
- [ ] User acceptance is recorded before merge.

## Verification plan

### Automated
- Rust: source attribution, canonical-path deduplication with merged sources, deterministic ordering, metadata serialization, version parsing/normalization/comparison, malformed/unknown inputs, and existing M2 state behavior.
- Frontend: metadata labels, provenance display, multiple versions, local-only wording, and existing loading/error/missing/ambiguous states.
- Run project-standard npm and Cargo checks; record exact command and result.

### Manual Windows
- Check out the exact candidate branch/commit after confirming the local working tree is safe.
- Run the existing M2 inventory scenarios and compare paths/versions with independently invoked executables.
- Confirm provenance labels correspond to the approved discovery roots without exposing raw environment values.
- Confirm Process/User/Machine PATH and environment values remain unchanged.
- Verify multiple versions remain visible and no default/active version is implied.
- Record Windows version, toolchain versions, exact commit SHA, commands/scenarios, outcomes, and screenshots as appropriate.

## Safety and compatibility

- Read-only inventory only. Executing existing fixed version commands remains subject to M2's validated paths, fixed arguments, timeout, and output limits.
- No new Tauri filesystem/process permissions or broad frontend capabilities.
- Treat paths and command output as untrusted data.
- Preserve the M2 wire contract additively where practical; coordinate Rust and TypeScript changes and test serialization.
- Do not claim Windows behavior based only on static inspection or remote checks.

## Progress log

### 2026-11-28 — Candidate verification and acceptance
- Verified candidate commit `0f757523296739c68ad346bbf1eb0aca19a5dbf6` on Windows.
- `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`: passed.
- `cargo test --manifest-path src-tauri/Cargo.toml`: 20 passed, 0 failed, 2 ignored.
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --all-features -- -D warnings`: passed.
- Frontend `npm run lint`, `npm run typecheck`, `npm test` (8 passed), and `npm run build` passed on the immediately preceding candidate; the later commit changed only a Rust test assertion.
- `npm run tauri dev` launched the native Windows application successfully. Visual verification confirmed metadata, provenance, multiple installations, and local-only wording. Scan again completed and the inventory remained visible.
- Process PATH, User PATH, and Machine PATH outputs before and after the application run were identical. This is manual before/after evidence, not a machine-generated snapshot comparison.
- `git status --short --branch` showed a clean feature branch tracking origin; `git diff --check` passed. A local formatter-only diff was reviewed and reverted. The pre-sync stash remains preserved.
- User-provided screenshots and terminal output are the evidence source. The user accepted M3 and authorized a direct fast-forward merge without a PR; `main` now points to `007235db55d8ec54a299e17118f1e90520b21fc9`.

### 2026-11-28 — Discovery, implementation, and review follow-up
- Confirmed M2 already provides multiple installations, parsed version strings, and a UI that lists each installation.
- Recorded the M3 delivery boundary and external-catalog deferral rationale in issue #6.
- Created `feature/m3-runtime-information` from the current `main` commit.
- Implemented typed tool metadata, allowlisted detection provenance, provenance merging on canonical-path deduplication, conservative version representation, and corresponding UI presentation/tests.
- Static review found that Java legacy versions containing an underscore (for example, `1.8.0_441`) were being truncated by generic numeric-prefix normalization. The normalizer now returns unknown for underscore components, preserving the original raw version; regression tests were added for Java 8 update strings.
- M2 Windows acceptance evidence is complete and recorded in `M2_ENVIRONMENT_INVENTORY.md`: independent executable/version comparisons and unchanged Process/User/Machine PATH values were confirmed by the user on 2026-11-28. This is M2 evidence, not M3 verification.
- M3 automated and native Windows verification completed as recorded above. The user accepted M3 on 2026-11-28; the feature branch was fast-forwarded to `main` without a PR.
