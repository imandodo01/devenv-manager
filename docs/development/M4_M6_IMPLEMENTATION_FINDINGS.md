# M4–M6 Implementation Findings Log

- **Status:** Active — implementation phase
- **Branch:** `feature/v1-design-finalization`
- **Verification policy:** Do not run formal tests until M4, M5, and M6 implementation batches are complete. Record findings here; resolve them in the adjustment pass after full verification.

## Decisions locked for this implementation

- M4 supports Process and current User scopes only. Machine scope and elevation are excluded.
- User PATH changes require an exact preview and fresh explicit confirmation.
- DEM may remove only PATH entries represented in a valid, integrity-checked ownership record.
- Ownership and audit data live under the DEM-owned `%LOCALAPPDATA%` directory. Audit is capped at 20 operations.
- Rollback must compare the current User PATH to the exact value written by DEM and refuse to overwrite external changes.
- M5 reads only named metadata files at the manually selected folder root. No recursion, scripts, network, dependency resolution, or project writes.
- M5 limits: 1 MiB/file, 4 MiB total, 32 findings, UTF-8 only, safe XML parsing, conservative constraint interpretation.
- M5 does not persist folder history.
- M6 removes Repository Inventory and Worklist from the v1 navigation.

## Findings

| ID | Area | Finding | Action | Status |
|---|---|---|---|---|
| F-001 | M4 / Process scope | Current app has no general child-process launcher. Process selection must not be represented as changing the parent terminal or arbitrary unrelated processes. | Implement a narrowly scoped DEM child-process environment contract and make UI semantics explicit. | Open |
| F-002 | M4 / User scope | PATH registry value may be REG_SZ or REG_EXPAND_SZ; preserve existing registry type and unrelated raw entries. | Use raw registry value read/write and verify read-back. | Open |
| F-003 | M4 / Ownership | Missing, malformed, or integrity-invalid ownership state must fail closed before any User PATH mutation. | Add schema/version and integrity validation; test corrupted/missing state. | Open |
| F-004 | M4 / Atomic state | Windows replacement semantics differ from POSIX rename semantics. | Use a Windows atomic replace operation; do not delete the existing state file before replacement. | Open |
| F-005 | M5 / Folder picker | Current Tauri app has no dialog plugin or native folder-picker command. | Implement a native Windows folder picker without executing shell commands or project code. | Open |
| F-006 | M5 / Parsers | The accepted source matrix includes JSON, TOML, and XML with conservative range interpretation. | Reuse locked parser crates where available; reject unsupported syntax as Unknown. | Open |
| F-007 | M6 / Navigation | Runtime and Requirements routes have been introduced but their functional page implementations are pending. | Complete page/API integration before the integrated test phase. | Open |
| F-008 | M6 / UX | Existing placeholder component still references deferred Repository Inventory and Worklist concepts. | Remove stale placeholder routes/content and update user-facing docs. | Open |

## Adjustment pass

To be populated after the complete M4–M6 verification run. Do not mark findings resolved without a code change or evidence-backed disposition.
