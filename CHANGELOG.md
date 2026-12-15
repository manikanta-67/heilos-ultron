# Changelog

## ULTRON derivative — 2026-12-15

### Added
- ULTRON product identity, dark graphite/gold/red theme, new mark, wordmark and concept/architecture illustrations.
- `ultron` and `ultron-eval` command entry points while retaining the original `jarvis` and `openjarvis-eval` aliases.
- `ultron-native` Rust crate with CPU capability reporting, a portable byte-checksum fallback, optional NASM x86-64 implementation, tests and a local benchmark harness.
- ULTRON-specific configuration compatibility, privacy, security and contributor documentation.

### Changed
- Frontend title, PWA metadata, application labels and Tauri product/window names now use ULTRON.
- New installations default to the dark graphite/gold/red theme; existing saved theme choices remain intact.
- Removed the frontend build-time `VITE_OPENJARVIS_API_KEY` secret fallback so secret values are not bundled into browser code. The existing local settings token and server-side `OPENJARVIS_API_KEY` behavior remain.
- Disabled the inherited upstream desktop updater until ULTRON has its own signed release endpoint and key.

### Preserved
- Original Apache-2.0 licence and upstream notices.
- Existing provider adapters, API configuration structure, SQLite/FTS5 memory implementation, credential paths, database schema, localStorage keys, environment-variable names, Tauri bundle identifier and deep-link scheme.
- Existing `openjarvis` import namespace and `jarvis` CLI compatibility alias.

### Validation status
- Build and test results are recorded in `reports/quality-assurance.md`. Checks that could not run due to missing toolchains/dependencies are explicitly marked as not run.
