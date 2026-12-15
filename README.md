<div align="center">
  <img src="assets/ultron-horizontal.png" alt="ULTRON — Intelligence Without Boundaries" width="560" />

  <p><strong>Intelligence Without Boundaries.</strong></p>
  <p>Personal AI orchestration, agents, memory, voice and a native desktop experience.</p>

  <p>
    <img alt="Python" src="https://img.shields.io/badge/Python-3.11--3.13-3776AB?logo=python&logoColor=white" />
    <img alt="Rust" src="https://img.shields.io/badge/Rust-native%20engine-000000?logo=rust&logoColor=white" />
    <img alt="Frontend" src="https://img.shields.io/badge/Frontend-React%20%2B%20TypeScript-3178C6?logo=typescript&logoColor=white" />
    <img alt="License" src="https://img.shields.io/badge/License-Apache--2.0-green" />
  </p>
</div>

---

<p align="center">
  <img src="assets/ultron-hero-banner.jpg" alt="ULTRON interface concept artwork" width="100%" />
</p>

> **Artwork note:** The banner and dashboard preview are original concept illustrations created for ULTRON. They are not screenshots of a running build and do not represent live system metrics.

## 1. Introduction

**ULTRON** is an independently maintained AI assistant derivative built from the uploaded Stanford OpenJarvis open-source codebase. It retains the upstream framework's working backend, provider adapters, local storage, agents, tools and desktop foundations while adding ULTRON branding, a dark graphite/gold/red interface direction, a new `ultron` command alias, a small optional Rust/NASM utility crate and updated project documentation.

The internal Python package and several configuration identifiers intentionally remain named `openjarvis`. These are compatibility boundaries, not the product's user-facing identity. Keeping them avoids breaking imports, saved settings, local memory, credential files, desktop deep links and existing automation.

## 2. Vision and mission

Build a useful personal AI environment that can connect to the models and tools its owner already uses, keep local data under the owner's control, and make agentic workflows understandable and permission-aware. ULTRON does not promise unlimited autonomy, automatic access to every device resource, or that all inference is local: behavior depends on the selected model provider, enabled integrations and permissions.

## 3. Key features

- **Assistant experience:** chat UI, conversation history, model selection, Markdown/code display and streaming where the selected backend supports it.
- **Agents and tools:** existing agent orchestration, tool registries, approvals and execution status from the upstream codebase.
- **Memory:** existing SQLite/FTS5 memory backend and optional memory services; automatic fact extraction remains configuration-controlled.
- **Voice:** existing speech-to-text and text-to-speech integration points, where the relevant local or provider dependencies are installed.
- **Provider connections:** existing local inference engines and supported cloud/provider adapters. Provider credentials continue to be handled by the backend credential/configuration layer.
- **Desktop and diagnostics:** existing Tauri shell, health checks, hardware detection and runtime diagnostics.
- **Optional native helper:** a safe Rust wrapper with a portable fallback and an opt-in NASM x86-64 byte checksum routine. It is a diagnostic utility, not a security primitive.

## 4. Frontend preview

<p align="center"><img src="assets/ultron-dashboard-concept.png" alt="ULTRON dashboard concept illustration, not a live screenshot" width="100%" /></p>

The working UI is in `frontend/`. The visual concept above is illustrative; backend availability, model names, usage metrics and system health are read from the application at runtime and are not hardcoded from the artwork.

## 5. Architecture

<p align="center"><img src="assets/ultron/architecture.svg" alt="ULTRON architecture diagram" width="92%" /></p>

At a high level:

1. The React/TypeScript client communicates with the existing Python API and Tauri bridge.
2. Python coordinates sessions, model routing, agents, tools, connectors and permissions.
3. Existing Rust crates provide core native execution, storage and safety functionality through the PyO3 bridge.
4. The new `ultron-native` Rust crate adds a bounded byte utility and CPU feature reporting; its optional NASM implementation is used only when explicitly enabled and successfully built.
5. Existing SQLite memory and configured provider adapters remain in place. No database migration or replacement is introduced by this transformation.

## 6. Technology stack — nine languages

| Language | Responsibility in ULTRON |
|---|---|
| Python | Backend API, orchestration, agents, model/provider adapters, tools and application services. |
| Rust | Existing native engine and storage/safety crates; new portable `ultron-native` helper crate. |
| x86-64 Assembly (NASM) | Optional, bounded XOR-fold byte checksum routine; disabled by default. |
| TypeScript | React application logic, application state and typed API clients. |
| JavaScript | Runtime tooling, browser interactions and build configuration. |
| HTML5 | Web application document structure and desktop overlay markup. |
| CSS3 | Responsive UI styling and ULTRON graphite/gold/red design tokens. |
| Bash | Existing Unix installation, build and automation scripts. |
| PowerShell | Existing Windows installation and service automation scripts. |

SQLite statements remain embedded in the existing Python/Rust storage implementation; no standalone SQL source language layer was added merely to increase the language count.

## 7. AI engine and model integrations

The existing provider registry, model configuration and model-selection mechanisms are retained. Configure the providers and model choices through the existing configuration file and application settings. ULTRON does not generate or require new paid provider credentials as part of this source transformation.

Streaming, tool use, voice, and agent behavior depends on which provider, model and optional dependencies are configured. An unavailable provider or missing credential is reported as unavailable; it is not simulated as a successful integration.

## 8. Multi-agent architecture

The repository already contains multiple execution styles, including on-demand, scheduled and continuous agents. ULTRON keeps those implementations and exposes the existing agent controls through the frontend. Agent names and capabilities are determined by the enabled backend registry and configuration.

## 9. Voice assistant

<p align="center"><img src="assets/ultron/voice-assistant.svg" alt="ULTRON voice assistant illustration" width="78%" /></p>

Voice capabilities use the existing speech and audio integration points. Microphone access requires the relevant operating-system permission. Speech backends, TTS voices and optional dependencies must be available for the corresponding controls to work.

## 10. Memory system

The default long-term memory backend remains SQLite/FTS5. The default memory database is stored under the existing application configuration directory (normally `~/.openjarvis/memory.db`); the automatic memory-facts service uses its existing configured path and remains disabled unless enabled in configuration. The transformation does not create a new database, rename the existing data directory, change tables, or add a schema migration.

## 11. Security architecture

- Preserve backend credential storage and existing server authentication configuration.
- Keep provider secrets in the backend credential/configuration store; do not put provider secrets in frontend build variables.
- The frontend no longer accepts `VITE_OPENJARVIS_API_KEY` as a build-time secret source because Vite `VITE_` values are compiled into public browser code. A local server access token may still be entered in the app's local settings when the existing API server requires it.
- Preserve the optional Supabase leaderboard wiring and its existing environment-variable names. Its anon key is a public client key by design, not a private provider secret; the leaderboard is a separate optional upstream service, not ULTRON's local memory database.
- The NASM helper is length-bounded and has a portable Rust fallback. Its XOR checksum is not cryptographic.
- The Tauri updater and automatic CLI update checks are disabled by default until ULTRON has its own official release endpoint and published package; set `ULTRON_UPDATE_CHECK=1` only after verifying the official package feed; it must not update this derivative from upstream OpenJarvis releases.

See [SECURITY.md](SECURITY.md) and [docs/PRIVACY.md](docs/PRIVACY.md).

## 12. Installation requirements

| Component | Requirement |
|---|---|
| Python | 3.11–3.13 (per project metadata). |
| Package manager | `uv`. |
| Frontend | Node.js 22.22+ and npm 11.19+ for the checked-in frontend scripts. |
| Rust | Rust 1.89+ for the existing native extension and new Rust crate. |
| NASM | Optional; x86-64 only, required only when `ULTRON_USE_NASM=1`. |
| Hardware | CPU-based backend use is supported where the configured model/provider supports it. Local model memory needs vary; 16 GB RAM is a practical target, not a strict application minimum. |

A GPU is not required for the web shell or for providers that expose inference over an API. Local model size and performance depend on the selected engine and hardware.

## 13. Windows installation

Open PowerShell in the project directory:

```powershell
uv sync --extra desktop --group desktop-native
uv run ultron init
uv run ultron doctor
uv run ultron gui
```

The existing Windows service and installation scripts remain in `deploy/windows/`. Review them before running with elevated privileges. The `jarvis` command remains available as a backward-compatible alias.

## 14. Linux installation

```bash
uv sync --extra desktop --group desktop-native
uv run ultron init
uv run ultron doctor
uv run ultron gui
```

The existing systemd and shell deployment resources remain in `deploy/`. Review their host paths and environment requirements before enabling services.

## 15. macOS installation

```bash
uv sync --extra desktop --group desktop-native
uv run ultron init
uv run ultron doctor
uv run ultron gui
```

Microphone and other protected-resource access may require OS permissions. The existing macOS-specific backend and Tauri configuration remain in place.

## 16. Quick start

```bash
uv sync --extra desktop --group desktop-native
uv run ultron init
uv run ultron doctor
uv run ultron chat
```

To start the browser UI from a source checkout, use two terminals:

```bash
# Terminal 1 — backend API
uv run ultron serve --host 127.0.0.1 --port 8000
```

```bash
# Terminal 2 — frontend dev server
cd frontend
npm ci
npm run dev
```

Open `http://localhost:5173`. The Vite proxy uses the existing `OPENJARVIS_VITE_PROXY_TARGET` / `VITE_API_URL` configuration.

## 17. CLI command reference

The new primary command is `ultron`. The previous `jarvis` executable is retained as an alias to avoid breaking existing scripts and automation.

| Command | Purpose |
|---|---|
| `ultron` | Start the default assistant flow. |
| `ultron init` | Create or update the local configuration using the existing setup flow. |
| `ultron doctor` | Diagnose runtime and provider setup. |
| `ultron chat` | Start an interactive chat. |
| `ultron serve` | Run the existing API server. |
| `ultron gui` | Start the browser/desktop GUI workflow supported by the current checkout. |
| `ultron agents` | Inspect or manage registered agents. |
| `ultron memory` | Manage the existing memory backend. |

The full command list is available with `uv run ultron --help`.

## 18. Frontend startup

The React/Vite application is in `frontend/`:

```bash
cd frontend
npm ci
npm run dev
```

Production build:

```bash
npm run build
```

The frontend continues to use the existing API client and local-storage keys so saved conversations, settings and server URL/token settings are not silently discarded during rebranding.

## 19. Existing API configuration

The project retains its existing configuration and credential paths:

- Main settings: `~/.openjarvis/config.toml` (or the path selected by the existing `OPENJARVIS_HOME` behavior).
- Tool/provider credentials: `~/.openjarvis/credentials.toml` through the existing secure credential store.
- Protected API server variable: `OPENJARVIS_API_KEY`.
- Existing frontend proxy variables: `OPENJARVIS_VITE_PROXY_TARGET` and `VITE_API_URL`.

Do not commit populated `.env` files, credentials files, browser exports or local database files. No key values are embedded in the new documentation. The uploaded archive contains templates and configuration code, not a populated `.env` file or live provider credential set.

## 20. Existing database compatibility

- Local memory continues to use the existing SQLite/FTS5 implementation and configured database path.
- Existing conversation and settings local-storage keys remain unchanged.
- The optional leaderboard integration retains its existing Supabase URL and environment-variable names. It is external to the local memory database and remains opt-in.
- No new external database, database service, table, migration, credential or connection string is introduced by this transformation.

The uploaded source archive does not contain an actual `memory.db`, credentials file, database export or populated Supabase anon-key environment variable. This package therefore cannot verify a live database connection from the archive alone.

## 21. Testing instructions

```bash
# Python
uv sync --extra dev --extra desktop --group desktop-native
uv run pytest tests/ -q

# Rust
cargo test --workspace --manifest-path rust/Cargo.toml

# Frontend
cd frontend
npm ci
npm test
npm run build
```

Optional NASM path on an x86-64 system with NASM and a supported archiver:

```bash
ULTRON_USE_NASM=1 cargo test -p ultron-native --manifest-path rust/Cargo.toml
cargo bench -p ultron-native --bench checksum --manifest-path rust/Cargo.toml
```

The NASM backend is off by default. Do not claim it is faster until the benchmark is run on the target hardware.

## 22. Troubleshooting

- **`ultron` is not found:** run `uv sync` in the project root and invoke it with `uv run ultron`.
- **Native extension import fails:** build the existing native extension with `uv sync --group desktop-native`; verify Rust and maturin are installed.
- **NASM is unavailable:** leave `ULTRON_USE_NASM` unset and use the portable Rust implementation.
- **API requests return 401:** check the existing server auth setting and the local API access token entered in ULTRON settings. Do not place the token in a Vite `VITE_` variable.
- **A cloud provider is unavailable:** check the existing backend credential store and model/provider configuration; the application does not fabricate a connection.
- **The web UI cannot reach the API:** check the API server status and the configured Vite proxy target / API URL.
- **Desktop updater is unavailable:** this is intentional until ULTRON has its own signed release channel.

## 23. Roadmap

- Publish an official ULTRON repository and signed release pipeline before re-enabling automatic updates.
- Validate each supported provider and connector with authorized credentials in a controlled test environment.
- Add end-to-end frontend tests for the branded flows and mobile layouts.
- Run Rust/NASM benchmarks on representative Intel and AMD systems and keep NASM opt-in unless results justify it.
- Add a verified runtime diagnostics page for CPU, memory and native-extension availability without fabricated values.

## 24. Project owner

**B. Mokshith Manikanta**

- GitHub: [github.com/manikanta-67](https://github.com/manikanta-67)
- LinkedIn: [B. Mokshith Manikanta](https://www.linkedin.com/in/b-mokshith-m-1a7993455/)
- Portfolio: [bmanikantaportfolio.netlify.app](https://bmanikantaportfolio.netlify.app/)

## 25. Licence and third-party notices

ULTRON is a derivative of an existing open-source project. The original Apache License 2.0 file is preserved. Original upstream copyright and attribution requirements remain applicable to the inherited code; ULTRON-specific additions are identified separately. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), [LICENSE](LICENSE), and [CHANGELOG.md](CHANGELOG.md). Engineering validation, configuration-preservation, URL and security reports are indexed in [reports/README.md](reports/README.md).

---

<p align="center"><strong>ULTRON — Intelligence Without Boundaries.</strong></p>
