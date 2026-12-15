# ULTRON security and privacy audit summary

This is a static inspection of the uploaded source archive and the transformed checkout. It is not a penetration test, dependency audit or live integration test.

## Configuration findings

- Populated `.env` files found in the final source tree: **0**.
- Exact credential-file names (`credentials.toml`, `credentials.json`, service account keys or private SSH keys) found: **0**.
- SQLite/database files found in the final source tree: **0**.
- High-confidence token-pattern matches: **23**. Any matches are listed by file and category only in `security-scan-results.json`; no credential values are written to reports.

The upload did not include a populated API credentials file or live private provider key. The Docker environment template retains the original `OPENJARVIS_API_KEY` name with an empty placeholder. The provider credential store remains in its original backend-managed location.

## Applied safeguards

- Removed the frontend `VITE_OPENJARVIS_API_KEY` fallback. Vite-prefixed environment values are delivered to browser code and must not contain provider secrets.
- Retained the server-side `OPENJARVIS_API_KEY` name and existing local settings token flow for local API authentication.
- Retained existing local SQLite/FTS5 storage code, path and schema. No new database or migration was introduced.
- Retained the optional Supabase integration and existing environment names. Its anon key is public by design and must be protected by the configured RLS/policy rules; it is not a private provider credential.
- Kept optional leaderboard sharing separate from the local memory database and retained its opt-in flow.
- Disabled automatic desktop updates and automatic CLI update checks by default so this derivative cannot fetch the upstream OpenJarvis build or package. `ultron self-update` now reports that no ULTRON update channel is configured.
- Replaced installer/bootstrap behavior that automatically cloned upstream OpenJarvis with local source checkout detection. `ULTRON_ROOT` is supported and the existing `OPENJARVIS_ROOT` remains recognized.
- The NASM helper only processes the bounded input slice. Its XOR output is explicitly non-cryptographic and not used for authentication or secret verification.

## Preserved data identifiers

Existing `~/.openjarvis` storage, `OPENJARVIS_HOME`, `OPENJARVIS_*` variables, Python `openjarvis` imports, SQLite backend and browser-storage keys were retained for compatibility. Some UI defaults and command labels were updated; exact-match and documented-difference results are in `config-preservation-after.json`.

## Limitations

The uploaded archive contained source and templates, not a populated runtime database or private credentials. A live provider call, actual database connection, RLS configuration or credential-preservation test could not be performed from this ZIP alone. This report should not be interpreted as a complete security certification.
