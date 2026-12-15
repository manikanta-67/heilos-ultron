# Contributing to ULTRON

ULTRON is an independently maintained derivative of the OpenJarvis open-source codebase. Contributions must preserve the upstream licence and notices and must not imply authorship of upstream research or source code.

## Development setup

```bash
uv sync --extra dev --extra desktop --group desktop-native
cd frontend && npm ci
```

## Before submitting changes

1. Keep existing configuration keys, environment variable names, storage paths and localStorage compatibility unless a migration is explicitly designed and tested.
2. Never commit `.env`, credentials, API keys, database files, private logs or personal exports.
3. Add or update focused tests for behavior changes.
4. Run the relevant Python, Rust, frontend and documentation checks. State clearly which checks were not run.
5. Do not add placeholder UI controls that appear functional but have no working action.
6. Do not invent performance claims, model support, release artifacts or deployment URLs.
7. Keep NASM optional and preserve the Rust fallback on unsupported systems.

## Useful checks

```bash
uv run pytest tests/ -q
cargo test --workspace --manifest-path rust/Cargo.toml
cd frontend && npm test && npm run build
```

## Compatibility principle

The `openjarvis` Python import namespace, legacy `jarvis` CLI command, `~/.openjarvis/` data directory, `OPENJARVIS_*` environment variables, existing browser-storage keys and desktop deep-link identifiers are intentionally retained. New product-facing UI and documentation should use ULTRON branding.

## Upstream work

Changes that modify inherited OpenJarvis code should be traceable to the relevant upstream component. Preserve source attribution and required notices when copying, adapting or redistributing code.
