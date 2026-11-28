# M5 — v1 Metadata Support Matrix

- **Status:** Proposed baseline for review; implementation not started
- **Input model:** User manually selects a project folder through a folder picker
- **Related:** [Issue #8](https://github.com/imandodo01/devenv-manager/issues/8)

## Product boundary

M5 inspects one folder explicitly selected by the user. It does not discover repositories across disks, maintain a repository registry, or create repository status/worklist records. The selected folder is an inspection target for the current operation; persistent repository inventory is deferred beyond v1.

The inspector is read-only and bounded. It never executes project scripts, package-manager commands, build files, Gradle scripts, or arbitrary project code. It performs no network access, dependency resolution, package installation, or repository modification.

## Proposed initial support matrix

The matrix aligns to ecosystems already detected by M2/M3. It is a proposed v1 parser contract, not a claim that every field is implemented.

| Ecosystem | Metadata source | Requirement extracted | v1 handling |
|---|---|---|---|
| Node.js | package.json | engines.node | Parse supported semver range; unsupported or invalid range is Unknown |
| Node.js | .nvmrc | Requested Node version or alias | Accept explicit version values; aliases or unsupported syntax are Unknown |
| Node.js | .node-version | Requested Node version | Accept explicit version values; unsupported syntax is Unknown |
| PHP | composer.json | require.php | Parse supported Composer constraint subset; preserve raw constraint |
| PHP | composer.json | config.platform.php | Report as simulated platform version, not required PHP runtime; do not conflate with require.php |
| Rust | Cargo.toml | package.rust-version | Parse declared minimum supported Rust version (MSRV) |
| Rust | rust-toolchain.toml | toolchain.channel | Accept explicit stable version/channel; floating or unavailable channel semantics remain Unknown |
| Java | pom.xml | maven.compiler.release/source/target (including static property references only when resolvable) | Parse literal/static values; unresolved property expressions are Unknown |

## Explicitly deferred / unsupported in v1

- Python metadata (pyproject.toml, .python-version): Python is not in the accepted M2/M3 inventory matrix.
- Gradle build files and toolchain DSL: executable/configurable build scripts cannot be safely interpreted in full without running project code. No script execution or heuristic parsing.
- Lockfiles (package-lock.json, composer.lock, Cargo lockfiles): they do not reliably define the runtime requirement for this initial inspector. Revisit only if a concrete acceptance requirement demonstrates a need.
- Package-manager versions, dependency graph resolution, transitive dependency compatibility, and network-based version lookup.
- Arbitrary XML/YAML/TOML/JSON formats beyond the named files and fields.

## Parsing and safety rules

1. Inspect only named files at the selected folder root; do not recurse into subdirectories or follow directory links.
2. Apply explicit file-size and parsing limits; exact numeric limits must be fixed in implementation tests before release.
3. Read files as UTF-8 with explicit malformed-input handling. Do not silently replace invalid bytes and claim a valid requirement.
4. Preserve source filename, field/key, raw value, and parsed interpretation for every finding.
5. If multiple supported sources declare the same ecosystem requirement, retain each source and report conflicts rather than silently selecting one.
6. Distinguish Satisfied, Missing, Incompatible, and Unknown. Missing local inventory is not the same as malformed or unsupported metadata.
7. Never infer requirements from lockfiles or unapproved build scripts.
8. Never execute code, shell commands, package managers, build tools, or scripts from the selected folder.
9. Do not write, format, repair, or otherwise modify project files.

## Comparison semantics

- Compare only understood requirements mapped to an M2/M3 capability.
- Keep minimum versions, exact versions, channels, and ranges semantically distinct; do not flatten them to a guessed version.
- Unsupported range operators, aliases, dynamic properties, or conflicting declarations produce Unknown with source and reason.
- Satisfied requires sufficient trustworthy local inventory evidence.
- Missing means no compatible local installation was detected in the approved local inventory.
- Incompatible means a detected installation is known not to satisfy the understood requirement.
- Unknown means metadata cannot be interpreted safely or local inventory cannot establish compatibility.

## Acceptance criteria

- [ ] User selects one folder explicitly using a native folder picker.
- [ ] Only approved root metadata files are read; no broad discovery or recursion.
- [ ] Initial metadata matrix is approved and documented.
- [ ] Parsing is bounded, UTF-8 aware, read-only, and does not execute project code.
- [ ] Every finding retains source file, field, raw value, and interpretation.
- [ ] Conflicting and unsupported declarations remain visible as Unknown.
- [ ] Satisfied/Missing/Incompatible/Unknown are distinct and correctly explained.
- [ ] Fixtures cover valid, malformed, oversized, missing, conflicting, unsupported, and range cases.
- [ ] No project or machine files are modified.
- [ ] Windows folder-picker and local verification steps are documented and accepted.

## Open review items

- Approve exact metadata fields and supported constraint subsets.
- Set concrete per-file size and parser limits.
- Confirm presentation when no recognized metadata exists.
- Confirm whether inspection target history is retained (default proposal: no persistent registry; current selection only).

No M5 parser implementation should begin until the support matrix and remaining review items are accepted.
