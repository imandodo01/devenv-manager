# DevEnv Manager (DEM)

Windows desktop developer-environment information and management center.

**Current milestone:** M3 — Runtime Information & Installed-Version Inventory. M0–M2 are accepted; M2 was merged and passed the final Windows read-only verification, including independent executable/version comparison and Process/User/Machine PATH non-mutation, on 2026-11-28.

## Technology

- Tauri 2
- React 19 + TypeScript 6
- Vite 8
- Tailwind CSS 4
- Rust (stable MSVC toolchain)
- npm

See [Dependency Baseline](docs/development/DEPENDENCY_BASELINE.md) for the initial version baseline and rationale.

## Prerequisites

- Windows 10 version 1803 or later / Windows 11 with WebView2 Runtime
- Microsoft C++ Build Tools with the Desktop development with C++ workload
- Rust stable with the `x86_64-pc-windows-msvc` target
- Node.js >=22.12.0 and npm >=10.9.0

## Setup

```powershell
npm install
```

The first install creates `package-lock.json`. Commit it. Use `npm ci` for subsequent clean dependency installs.

## Development

```powershell
npm run dev
```

Starts the frontend in the browser.

```powershell
npm run tauri dev
```

Starts the native desktop application.

## Quality checks

```powershell
npm run lint
npm run typecheck
npm test
npm run build
npm run format:check
```

Rust checks:

```powershell
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --all-features -- -D warnings
```

## Windows build

```powershell
npm run tauri build
```

M0 established the native application foundation. Installer bundling remains disabled until the project makes an explicit packaging, icon, and signing decision.

## Current milestone verification

M3 was accepted and fast-forwarded to `main` on 2026-11-28. Rust/frontend automated checks and native Windows verification passed; evidence and exact commands are recorded in [M3 milestone status](docs/milestones/M3_VERSION_MANAGEMENT.md). Java legacy versions such as `1.8.0_441` are preserved raw when safe normalization is not supported. See [M3 milestone status](docs/milestones/M3_VERSION_MANAGEMENT.md).

## Current capability boundary

- M2 delivers bounded, read-only inventory for Node.js, PHP, Java, Rust (`rustc` and Cargo), Git, and Composer. Python is deferred.
- M2 does not install, update, uninstall, or switch runtimes and does not modify Process, User, or Machine PATH/environment values.
- Global runtime switching is planned for M4 and requires an approved safety design, preview, explicit approval, and post-change verification.
- Repository inventory and project requirement inspection are not implemented yet. Repository input/discovery scope must be resolved before M5 implementation.
- Detection is intentionally best-effort within approved bounded sources; a tool not found by the scan is not proof that it is absent from the computer.

## Documentation

- [Product specification](docs/product/PRODUCT_SPECIFICATION.md)
- [Scope](docs/product/SCOPE.md)
- [Roadmap](docs/product/ROADMAP.md)
- [Current project status and continuation handoff](docs/development/PROJECT_STATUS.md)
- [Architecture overview](docs/architecture/SYSTEM_OVERVIEW.md)
- [Architecture decisions](docs/architecture/ARCHITECTURE_DECISIONS.md)
- [Development workflow](docs/development/DEVELOPMENT_WORKFLOW.md)
- [Dependency baseline](docs/development/DEPENDENCY_BASELINE.md)
- [Test strategy](docs/testing/TEST_STRATEGY.md)
- [Local verification](docs/testing/LOCAL_VERIFICATION.md)
- [M0 local verification](docs/testing/M0_LOCAL_VERIFICATION.md)
- [M2 local verification](docs/testing/M2_LOCAL_VERIFICATION.md)
- [Acceptance register](docs/testing/ACCEPTANCE_TESTS.md)
- [Changelog](CHANGELOG.md)
