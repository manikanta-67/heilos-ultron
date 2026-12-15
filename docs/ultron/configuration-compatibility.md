# ULTRON configuration and data compatibility

ULTRON is rebranded at the product/UI layer. The following identifiers are intentionally retained because changing them would risk breaking installations or losing access to existing user data:

| Existing identifier | Why it remains |
|---|---|
| Python package `openjarvis` | Existing imports, CLI entry point and third-party integrations depend on it. |
| Rust crates under `openjarvis-*` | Existing workspace and PyO3 extension dependencies use these crate names. |
| `~/.openjarvis/` data/config directory | Preserves existing config, credentials, memory and user files. |
| `OPENJARVIS_*` environment variables | Preserves deployment, auth and proxy configuration. |
| `openjarvis-*` localStorage keys | Preserves saved conversations, settings and optional opt-in state. |
| `openjarvis://` deep-link scheme and Tauri bundle ID | Preserves existing desktop registrations and deep links. |
| `jarvis` CLI | Remains an alias; `ultron` is the new primary command. |

## Files protected during this transformation

The configuration manifest in `reports/config-preservation-before.json` records SHA-256 hashes and byte sizes for protected files before edits. `reports/config-preservation-after.json` records the post-edit values and equality checks. Secret values are deliberately not copied into either report.

## What was found in the uploaded archive

- No populated `.env` file was present.
- `deploy/docker/.env.example` contains an empty `OPENJARVIS_API_KEY` placeholder.
- Provider credentials are expected at runtime in the existing config directory; no populated `credentials.toml` was included.
- The default SQLite memory database is runtime state and was not included in the source ZIP.
- The frontend's Supabase integration includes its existing public project URL and an optional `VITE_SUPABASE_ANON_KEY` variable, but the uploaded source contains no populated anon-key value.

Consequently, file-level configuration compatibility can be checked, but a live provider or database connection cannot be confirmed from this archive.
